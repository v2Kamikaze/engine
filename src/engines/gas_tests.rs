//! O gás de cada tipo de câmara, rodando com a simulação inteira: limites, estados e escape.

use super::*;
use crate::{
    ecs::{Chamber, Cylinder, GasKind, Particle, Rng, RotaryGas, gas, gas::Gas, kinematics},
    ecu::Stroke,
};
use hecs::{Entity, World};
use raylib::prelude::Vector2;

const DT: f32 = 1.0 / 60.0;
const RPM: f32 = 200.0;

fn stroke_of(world: &World, e: Entity) -> Stroke {
    if let Ok(c) = world.get::<&Cylinder>(e) {
        return c.cycle.stroke(c.phase);
    }
    let c = world
        .get::<&Chamber>(e)
        .expect("a câmara tem Cylinder ou Chamber");
    c.cycle.stroke(c.phase)
}

fn count<G: Gas>(world: &World, chamber: Entity) -> usize {
    world
        .query::<&G>()
        .iter()
        .filter(|g| g.chamber() == chamber)
        .count()
}

/// Roda a simulação com o gás; `check` olha o mundo depois de cada quadro.
fn simulate(line: &crate::assembly::AssemblyLine, frames: usize, mut check: impl FnMut(&World)) {
    let mut world = World::new();
    line.assemble(&mut world, Vector2::zero(), RPM).unwrap();
    let mut rng = Rng::new(0x1234_5678);
    let dcrank = DT * RPM / 60.0 * std::f32::consts::TAU;
    for _ in 0..frames {
        kinematics::step(&mut world, DT);
        gas::step(&mut world, DT, dcrank, &mut rng);
        check(&world);
    }
}

/// Mistura fresca não existe na expansão (queima ao chegar nela). No escape pode haver, pela
/// sobreposição das válvulas de admissão e escape dos motores de pistão. Nos pistões a chama sai da vela e
/// leva o atraso mais a janela da centelha para cobrir a câmara: só depois dela a regra vale.
fn no_fresh_gas_in_the_power_stroke<G: Gas>(world: &World, chambers: &[Entity]) {
    for &c in chambers {
        let since_fire = |phase: f32, fire: f64| phase.to_degrees() - fire as f32;
        let spreading =
            crate::ecu::ignition::IGNITION_DELAY_DEG + crate::ecu::ignition::SPARK_WINDOW_DEG;
        let flame_spreading = world
            .get::<&Cylinder>(c)
            .map(|cy| since_fire(cy.phase, cy.cycle.fire_phase_deg()))
            .or_else(|_| {
                world
                    .get::<&Chamber>(c)
                    .map(|ch| since_fire(ch.phase, ch.cycle.fire_phase_deg()))
            })
            .is_ok_and(|since| since <= spreading);
        if stroke_of(world, c) == Stroke::Power && !flame_spreading {
            let fresh = world
                .query::<&G>()
                .iter()
                .filter(|g| g.chamber() == c && g.kind() == GasKind::Fresh)
                .count();
            assert_eq!(fresh, 0, "fresh gas in a {:?} stroke", stroke_of(world, c));
        }
    }
}

#[test]
fn piston_gas_stays_inside_the_cylinder_and_under_the_limit() {
    for line in [
        line_engine(4, Default::default()).unwrap(),
        v_engine(6, Default::default()).unwrap(),
    ] {
        let mut seen = 0;
        let mut world_chambers: Vec<Entity> = Vec::new();
        simulate(&line, 400, |world| {
            if world_chambers.is_empty() {
                world_chambers = world
                    .query::<(Entity, &Cylinder)>()
                    .iter()
                    .map(|(e, _)| e)
                    .collect();
            }
            for &c in &world_chambers {
                let n = count::<Particle>(world, c);
                assert!(n <= 600, "{}: {n} particles in one cylinder", line.name());
                seen = seen.max(n);
            }
            for p in world.query::<&Particle>().iter() {
                let bore = world.get::<&Cylinder>(p.cylinder).unwrap().bore;
                assert!(
                    p.x.abs() <= bore / 2.0 - 3.0 + 1e-3,
                    "x {} outside the bore {bore}",
                    p.x
                );
                assert!((0.0..=1.0).contains(&p.r), "r {}", p.r);
            }
            no_fresh_gas_in_the_power_stroke::<Particle>(world, &world_chambers);
        });
        assert!(
            seen > 20,
            "{}: the intake never filled the cylinders (max {seen})",
            line.name()
        );
    }
}

#[test]
fn rotary_gas_stays_inside_the_chamber_and_under_the_limit() {
    for rotors in [2, 3] {
        let line = rotary_engine(rotors).unwrap();
        let mut seen = 0;
        let mut chambers: Vec<Entity> = Vec::new();
        simulate(&line, 600, |world| {
            if chambers.is_empty() {
                chambers = world
                    .query::<(Entity, &Chamber)>()
                    .iter()
                    .map(|(e, _)| e)
                    .collect();
            }
            for &c in &chambers {
                let n = count::<RotaryGas>(world, c);
                assert!(n <= 420, "{n} particles in one chamber");
                seen = seen.max(n);
            }
            for g in world.query::<&RotaryGas>().iter() {
                assert!(
                    (0.04..=0.96).contains(&g.s) && (0.05..=0.95).contains(&g.t),
                    "gas at s {} t {}",
                    g.s,
                    g.t
                );
            }
            no_fresh_gas_in_the_power_stroke::<RotaryGas>(world, &chambers);
        });
        assert!(
            seen > 20,
            "{rotors} rotors: the intake never filled the chambers (max {seen})"
        );
    }
}

/// O gás sai pelo escape: entre o pico da expansão e o fim do escape, cada câmara esvazia. (As
/// válvulas e a porta de escape abrem antes do fim da expansão, então já sai gás nela.)
fn drains_by_the_end_of_the_exhaust<G: Gas>(line: &crate::assembly::AssemblyLine) {
    let mut world = World::new();
    line.assemble(&mut world, Vector2::zero(), RPM).unwrap();
    let mut rng = Rng::new(99);
    let dcrank = DT * RPM / 60.0 * std::f32::consts::TAU;
    let first = world
        .query::<(Entity, &Chamber)>()
        .iter()
        .map(|(e, _)| e)
        .chain(world.query::<(Entity, &Cylinder)>().iter().map(|(e, _)| e))
        .min_by_key(|e| e.id())
        .unwrap();
    let mut history: Vec<(Stroke, usize)> = Vec::new();
    for _ in 0..1500 {
        kinematics::step(&mut world, DT);
        gas::step(&mut world, DT, dcrank, &mut rng);
        history.push((stroke_of(&world, first), count::<G>(&world, first)));
    }
    // cada fim de escape que vem depois de uma expansão inteira dentro do histórico
    let mut checked = 0;
    for end in 1..history.len() - 1 {
        if history[end].0 != Stroke::Exhaust || history[end + 1].0 == Stroke::Exhaust {
            continue;
        }
        let mut start = end;
        while start > 0 && matches!(history[start - 1].0, Stroke::Power | Stroke::Exhaust) {
            start -= 1;
        }
        if start == 0 {
            continue;
        }
        let peak = history[start..=end].iter().map(|h| h.1).max().unwrap();
        let left = history[end].1;
        println!("expansion peak {peak} -> end of the exhaust {left}");
        assert!(peak > 20, "almost no gas to exhaust ({peak})");
        assert!(
            left * 2 <= peak,
            "the exhaust left {left} of {peak} particles"
        );
        checked += 1;
    }
    assert!(
        checked >= 2,
        "only {checked} complete expansion+exhaust in the run"
    );
}

#[test]
fn piston_gas_leaves_through_the_exhaust() {
    drains_by_the_end_of_the_exhaust::<Particle>(&line_engine(4, Default::default()).unwrap());
}

#[test]
fn rotary_gas_leaves_through_the_exhaust_port() {
    drains_by_the_end_of_the_exhaust::<RotaryGas>(&rotary_engine(2).unwrap());
}
