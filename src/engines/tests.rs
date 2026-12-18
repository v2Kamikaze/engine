use super::*;
use crate::{
    assembly::{EngineConfig, ParamSpec, Registry, despawn_engine},
    ecs::{Cylinder, Engine, PartOf, kinematics},
    ecu::firing::assert_one_at_a_time,
};
use hecs::{Entity, World};
use raylib::prelude::Vector2;

/// Todo valor válido de `cylinders` de cada motor, com o resto no padrão.
fn all_configs(reg: &Registry) -> Vec<EngineConfig> {
    let mut out = Vec::new();
    for design in reg.designs() {
        let specs = design.params();
        // o rotativo não tem cilindros: tem testes próprios
        let Some(cyl) = specs.iter().find(|s| s.key == "cylinders").copied() else { continue };
        let cyl: ParamSpec = cyl;
        for n in cyl.values() {
            let mut config = reg.default_config(design.id()).unwrap();
            config.params.set("cylinders", n);
            out.push(config);
        }
    }
    out
}

#[test]
fn values_outside_the_rule_are_rejected() {
    let reg = registry();
    for (id, n) in [("line", 0), ("line", 13), ("v", 3), ("v", 22), ("vr", 1), ("w", 5), ("w", 34)] {
        let mut config = reg.default_config(id).unwrap();
        config.params.set("cylinders", n);
        let err = reg.build(&config).err().unwrap_or_else(|| panic!("{id} with {n} should be rejected"));
        println!("{id} {n}: {err}");
    }
}

#[test]
fn every_valid_config_builds_and_fires_one_at_a_time() {
    let reg = registry();
    for config in all_configs(&reg) {
        let t = std::time::Instant::now();
        let line = reg.build(&config).unwrap();
        let took = t.elapsed();
        let plan = line.firing_plan();
        println!("{:18} {}  [{:?}]", line.name(), plan.summary(), took);
        // a busca roda ao mudar o motor: não pode travar a janela
        assert!(took.as_secs_f64() < 1.0, "{}: a montagem levou {:?}", line.name(), took);
        assert_one_at_a_time(plan);
    }
}

/// Monta cada motor, roda a simulação e mede o ângulo do virabrequim em que cada cilindro
/// realmente entra na expansão: precisa bater com o plano de ignição.
#[test]
fn simulated_firing_matches_plan() {
    let reg = registry();
    for config in all_configs(&reg) {
        let line = reg.build(&config).unwrap();
        let plan = line.firing_plan();
        let mut world = World::new();
        // 60 rpm e passos de 1/720 s: o virabrequim avança 0,5° por passo
        line.assemble(&mut world, Vector2::zero(), 60.0).unwrap();
        kinematics::step(&mut world, 0.0); // calcula as fases iniciais sem avançar
        let mut cyls: Vec<Entity> = world.query::<(Entity, &Cylinder)>().iter().map(|(e, _)| e).collect();
        cyls.sort_by_key(|e| e.id());
        let phase = |world: &World, e: Entity| world.get::<&Cylinder>(e).unwrap().phase.to_degrees() as f64;

        let mut prev: Vec<f64> = cyls.iter().map(|&e| phase(&world, e)).collect();
        let mut events: Vec<Vec<f64>> = vec![Vec::new(); cyls.len()];
        for step in 1..=2880 {
            kinematics::step(&mut world, 1.0 / 720.0);
            let shaft_deg = step as f64 * 0.5;
            for (i, &e) in cyls.iter().enumerate() {
                let cur = phase(&world, e);
                if prev[i] < 360.0 && cur >= 360.0 {
                    events[i].push(shaft_deg.rem_euclid(720.0));
                }
                prev[i] = cur;
            }
        }
        for (i, ev) in events.iter().enumerate() {
            assert_eq!(ev.len(), 2, "{}: cilindro {} deveria disparar uma vez a cada 720°: {:?}", line.name(), i + 1, ev);
            let expected = plan.fire_deg[i];
            let err = (ev[0] - expected).abs().min(720.0 - (ev[0] - expected).abs());
            assert!(err < 1.0, "{}: cilindro {} dispara em {:.1}°, o plano diz {:.1}°", line.name(), i + 1, ev[0], expected);
        }
        let mut fires: Vec<f64> = events.iter().map(|e| e[0]).collect();
        fires.sort_by(|a, b| a.total_cmp(b));
        for w in fires.windows(2) {
            assert!(w[1] - w[0] > 0.9, "{}: disparos simultâneos na simulação: {:?}", line.name(), fires);
        }
    }
}

/// Os tempos de cada cilindro têm de respeitar o ciclo: a expansão dura 180° e, com disparo
/// uniforme, quantos cilindros estão em expansão ao mesmo tempo é `N / 4` (arredondado para
/// cima ou para baixo). Acima de 4 cilindros a sobreposição é inevitável e correta.
#[test]
fn power_strokes_overlap_as_the_cycle_requires() {
    use crate::ecu::Stroke;
    let reg = registry();
    for config in all_configs(&reg) {
        let line = reg.build(&config).unwrap();
        if !line.firing_plan().even {
            continue;
        }
        let n = line.cylinder_count();
        let mut world = World::new();
        line.assemble(&mut world, Vector2::zero(), 60.0).unwrap();
        kinematics::step(&mut world, 0.0);
        let (mut lo, mut hi) = (usize::MAX, 0);
        for _ in 0..1440 {
            kinematics::step(&mut world, 1.0 / 720.0);
            let in_power = world.query::<&Cylinder>().iter().filter(|c| c.cycle.stroke(c.phase) == Stroke::Power).count();
            lo = lo.min(in_power);
            hi = hi.max(in_power);
        }
        let (floor, ceil) = (n / 4, n.div_ceil(4));
        assert!(lo >= floor && hi <= ceil, "{}: de {lo} a {hi} em expansao, esperado {floor} a {ceil}", line.name());
        println!("{:18} em expansao ao mesmo tempo: {lo} a {hi}", line.name());
    }
}

/// Cada motor é uma entidade independente: dois no mesmo mundo, removendo um o outro fica.
#[test]
fn engines_are_independent_entities() {
    let reg = registry();
    let w = reg.build(&reg.default_config("w").unwrap()).unwrap();
    let l = reg.build(&reg.default_config("line").unwrap()).unwrap();
    let mut world = World::new();
    let a = w.assemble(&mut world, Vector2::new(0.0, 0.0), 60.0).unwrap();
    let b = l.assemble(&mut world, Vector2::new(500.0, 0.0), 60.0).unwrap();
    let count = |world: &World, engine: Entity| world.query::<&PartOf>().iter().filter(|p| p.0 == engine).count();
    let (parts_a, parts_b) = (count(&world, a), count(&world, b));
    assert!(parts_a > 0 && parts_b > 0 && parts_a != parts_b);
    assert_eq!(world.query::<&Engine>().iter().count(), 2);

    despawn_engine(&mut world, a);
    assert_eq!(world.query::<&Engine>().iter().count(), 1);
    assert_eq!(count(&world, a), 0);
    assert_eq!(count(&world, b), parts_b);
    // nada de peça solta do motor removido
    assert!(world.query::<&Cylinder>().iter().count() == l.cylinder_count());
}

/// A ordem das estações é validada ao montar a linha, não ao rodar.
#[test]
fn station_order_is_validated() {
    use crate::{
        assembly::{AssemblyLine, BuildError, CylinderSlot, CylindersStation},
        parts::Geometry,
    };
    let line = AssemblyLine::builder("no crankshaft")
        .slots(vec![CylinderSlot::new(0, 0, 0.0)])
        .bottom_end(CylindersStation::new(Geometry::standard()))
        .build();
    assert!(matches!(line, Err(BuildError::MissingProduct { .. })));
}

/// A litragem acompanha os parâmetros: em todo motor de pistão, a cilindrada que a linha informa
/// é `π/4 · diâmetro² · curso · cilindros` (calculada aqui à parte), e a biela e a compressão não a mudam.
#[test]
fn displacement_follows_the_parameters_of_every_piston_engine() {
    use crate::ecu::Specs;
    let reg = registry();
    for config in all_configs(&reg) {
        let design = reg.get(config.design).unwrap();
        let cylinders = config.params.get("cylinders") as f64;
        for (bore, stroke, rod, compression) in [(78, 76, 130, 100), (64, 90, 180, 140), (86, 60, 100, 80)] {
            let mut config = config.clone();
            for (key, value) in [("bore", bore), ("stroke", stroke), ("rod", rod), ("compression", compression)] {
                config.params.set(key, value);
            }
            let line = design.build(&config.params).unwrap();
            let Specs::Piston(p) = line.specs() else { panic!("{}: not a piston engine", config.design) };
            let by_hand = cylinders * std::f64::consts::PI / 4.0 * (bore as f64).powi(2) * stroke as f64 / 1000.0;
            assert!((p.displacement_cc() as f64 - by_hand).abs() < by_hand * 1e-5, "{} x{cylinders} {bore}x{stroke}: {} vs {by_hand}", config.design, p.displacement_cc());
            assert_eq!((p.cylinders as f64, p.rod, p.compression), (cylinders, rod as f32, compression as f32 / 10.0));
        }
    }
}

#[test]
fn the_rotary_reports_its_dimensions() {
    use crate::ecu::Specs;
    let reg = registry();
    let mut config = reg.default_config("rotary").unwrap();
    for (key, value) in [("rotors", 3), ("radius", 120), ("eccentricity", 14), ("width", 90), ("compression", 95)] {
        config.params.set(key, value);
    }
    let line = reg.get("rotary").unwrap().build(&config.params).unwrap();
    let Specs::Rotary(r) = line.specs() else { panic!("not a rotary") };
    assert_eq!((r.rotors, r.r, r.e, r.width, r.compression), (3, 120.0, 14.0, 90.0, 9.5));
    let by_hand = 3.0 * 3.0 * 3f64.sqrt() * 120.0 * 14.0 * 90.0 / 1000.0;
    assert!((r.displacement_cc() as f64 - by_hand).abs() < by_hand * 1e-5);
}

/// O turbo é um parâmetro de todos os motores: o valor em bar vira kPa nas medidas, e o padrão é aspirado.
#[test]
fn every_engine_takes_a_turbo_boost() {
    let reg = registry();
    for design in reg.designs() {
        let mut config = reg.default_config(design.id()).unwrap();
        assert_eq!(design.build(&config.params).unwrap().specs().boost_kpa(), 0.0, "{}: not naturally aspirated by default", design.id());
        config.params.set("boost", 12);
        let boost = design.build(&config.params).unwrap().specs().boost_kpa();
        assert!((boost - 120.0).abs() < 1e-3, "{}: {boost}", design.id());
        config.params.set("boost", 21);
        assert!(design.build(&config.params).is_err(), "{}: 2.1 bar accepted", design.id());
    }
}

/// O motor com turbo ganha a peça do turbo na montagem; o aspirado não.
#[test]
fn only_a_turbo_engine_gets_a_turbocharger() {
    use crate::ecs::Turbocharger;
    let reg = registry();
    for design in reg.designs() {
        for (boost, expected) in [(0, 0), (10, 1)] {
            let mut config = reg.default_config(design.id()).unwrap();
            config.params.set("boost", boost);
            let line = design.build(&config.params).unwrap();
            let mut world = hecs::World::new();
            let engine = line.assemble(&mut world, raylib::prelude::Vector2::zero(), 200.0).unwrap();
            assert_eq!(world.query::<&Turbocharger>().iter().count(), expected, "{} boost {boost}", design.id());
            crate::assembly::despawn_engine(&mut world, engine);
            assert_eq!(world.query::<&Turbocharger>().iter().count(), 0, "{}: the turbo outlives the engine", design.id());
        }
    }
}

/// O supercharger é um parâmetro de todos os motores, em bar, e o padrão é sem ele.
#[test]
fn every_engine_takes_a_supercharger() {
    use crate::ecs::Supercharger;
    let reg = registry();
    for design in reg.designs() {
        let mut config = reg.default_config(design.id()).unwrap();
        assert_eq!(design.build(&config.params).unwrap().specs().sc_kpa(), 0.0, "{}", design.id());
        config.params.set("supercharger", 6);
        let line = design.build(&config.params).unwrap();
        assert!((line.specs().sc_kpa() - 60.0).abs() < 1e-3, "{}", design.id());
        // o turbo é independente: os dois podem estar juntos
        config.params.set("boost", 8);
        let both = design.build(&config.params).unwrap();
        assert!((both.specs().sc_kpa() - 60.0).abs() < 1e-3 && (both.specs().boost_kpa() - 80.0).abs() < 1e-3, "{}", design.id());
        let mut world = hecs::World::new();
        let engine = both.assemble(&mut world, raylib::prelude::Vector2::zero(), 200.0).unwrap();
        assert_eq!(world.query::<&Supercharger>().iter().count(), 1, "{}", design.id());
        assert_eq!(world.query::<&crate::ecs::Turbocharger>().iter().count(), 1, "{}", design.id());
        crate::assembly::despawn_engine(&mut world, engine);
        assert_eq!(world.query::<&Supercharger>().iter().count(), 0, "{}: the supercharger outlives the engine", design.id());
        config.params.set("supercharger", 11);
        assert!(design.build(&config.params).is_err(), "{}: 1.1 bar accepted", design.id());
    }
}
