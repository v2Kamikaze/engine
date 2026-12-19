use super::*;
use crate::{
    assembly::{EngineConfig, ParamSpec, Registry, despawn_engine},
    ecs::{Cylinder, Engine, PartOf, SparkPlug, kinematics},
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
        let Some(cyl) = specs.iter().find(|s| s.key == "cylinders").copied() else {
            continue;
        };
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
    for (id, n) in [
        ("line", 0),
        ("line", 13),
        ("v", 3),
        ("v", 22),
        ("vr", 1),
        ("w", 5),
        ("w", 34),
    ] {
        let mut config = reg.default_config(id).unwrap();
        config.params.set("cylinders", n);
        let err = reg
            .build(&config)
            .err()
            .unwrap_or_else(|| panic!("{id} with {n} should be rejected"));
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
        assert!(
            took.as_secs_f64() < 1.0,
            "{}: a montagem levou {:?}",
            line.name(),
            took
        );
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
        let mut cyls: Vec<Entity> = world
            .query::<(Entity, &Cylinder)>()
            .iter()
            .map(|(e, _)| e)
            .collect();
        cyls.sort_by_key(|e| e.id());
        let phase =
            |world: &World, e: Entity| world.get::<&Cylinder>(e).unwrap().phase.to_degrees() as f64;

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
            assert_eq!(
                ev.len(),
                2,
                "{}: cilindro {} deveria disparar uma vez a cada 720°: {:?}",
                line.name(),
                i + 1,
                ev
            );
            let expected = plan.fire_deg[i];
            let err = (ev[0] - expected)
                .abs()
                .min(720.0 - (ev[0] - expected).abs());
            assert!(
                err < 1.0,
                "{}: cilindro {} dispara em {:.1}°, o plano diz {:.1}°",
                line.name(),
                i + 1,
                ev[0],
                expected
            );
        }
        let mut fires: Vec<f64> = events.iter().map(|e| e[0]).collect();
        fires.sort_by(|a, b| a.total_cmp(b));
        for w in fires.windows(2) {
            assert!(
                w[1] - w[0] > 0.9,
                "{}: disparos simultâneos na simulação: {:?}",
                line.name(),
                fires
            );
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
            let in_power = world
                .query::<&Cylinder>()
                .iter()
                .filter(|c| c.cycle.stroke(c.phase) == Stroke::Power)
                .count();
            lo = lo.min(in_power);
            hi = hi.max(in_power);
        }
        let (floor, ceil) = (n / 4, n.div_ceil(4));
        assert!(
            lo >= floor && hi <= ceil,
            "{}: de {lo} a {hi} em expansao, esperado {floor} a {ceil}",
            line.name()
        );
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
    let a = w
        .assemble(&mut world, Vector2::new(0.0, 0.0), 60.0)
        .unwrap();
    let b = l
        .assemble(&mut world, Vector2::new(500.0, 0.0), 60.0)
        .unwrap();
    let count = |world: &World, engine: Entity| {
        world
            .query::<&PartOf>()
            .iter()
            .filter(|p| p.0 == engine)
            .count()
    };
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
        for (bore, stroke, rod, compression) in
            [(78, 76, 130, 100), (64, 90, 180, 140), (86, 60, 100, 80)]
        {
            let mut config = config.clone();
            for (key, value) in [
                ("bore", bore),
                ("stroke", stroke),
                ("rod", rod),
                ("compression", compression),
            ] {
                config.params.set(key, value);
            }
            let line = design.build(&config.params).unwrap();
            let Specs::Piston(p) = line.specs() else {
                panic!("{}: not a piston engine", config.design)
            };
            let by_hand =
                cylinders * std::f64::consts::PI / 4.0 * (bore as f64).powi(2) * stroke as f64
                    / 1000.0;
            assert!(
                (p.displacement_cc() as f64 - by_hand).abs() < by_hand * 1e-5,
                "{} x{cylinders} {bore}x{stroke}: {} vs {by_hand}",
                config.design,
                p.displacement_cc()
            );
            assert_eq!(
                (p.cylinders as f64, p.rod, p.compression),
                (cylinders, rod as f32, compression as f32 / 10.0)
            );
        }
    }
}

#[test]
fn the_rotary_reports_its_dimensions() {
    use crate::ecu::Specs;
    let reg = registry();
    let mut config = reg.default_config("rotary").unwrap();
    for (key, value) in [
        ("rotors", 3),
        ("radius", 120),
        ("eccentricity", 14),
        ("width", 90),
        ("compression", 95),
    ] {
        config.params.set(key, value);
    }
    let line = reg.get("rotary").unwrap().build(&config.params).unwrap();
    let Specs::Rotary(r) = line.specs() else {
        panic!("not a rotary")
    };
    assert_eq!(
        (r.rotors, r.r, r.e, r.width, r.compression),
        (3, 120.0, 14.0, 90.0, 9.5)
    );
    let by_hand = 3.0 * 3.0 * 3f64.sqrt() * 120.0 * 14.0 * 90.0 / 1000.0;
    assert!((r.displacement_cc() as f64 - by_hand).abs() < by_hand * 1e-5);
}

/// O turbo é um parâmetro de todos os motores: o valor em bar vira kPa nas medidas, e o padrão é aspirado.
#[test]
fn every_engine_takes_a_turbo_boost() {
    let reg = registry();
    for design in reg.designs() {
        let mut config = reg.default_config(design.id()).unwrap();
        assert_eq!(
            design.build(&config.params).unwrap().specs().boost_kpa(),
            0.0,
            "{}: not naturally aspirated by default",
            design.id()
        );
        config.params.set("boost", 12);
        let boost = design.build(&config.params).unwrap().specs().boost_kpa();
        assert!((boost - 120.0).abs() < 1e-3, "{}: {boost}", design.id());
        config.params.set("boost", 21);
        assert!(
            design.build(&config.params).is_err(),
            "{}: 2.1 bar accepted",
            design.id()
        );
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
            let engine = line
                .assemble(&mut world, raylib::prelude::Vector2::zero(), 200.0)
                .unwrap();
            assert_eq!(
                world.query::<&Turbocharger>().iter().count(),
                expected,
                "{} boost {boost}",
                design.id()
            );
            crate::assembly::despawn_engine(&mut world, engine);
            assert_eq!(
                world.query::<&Turbocharger>().iter().count(),
                0,
                "{}: the turbo outlives the engine",
                design.id()
            );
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
        assert_eq!(
            design.build(&config.params).unwrap().specs().sc_kpa(),
            0.0,
            "{}",
            design.id()
        );
        config.params.set("supercharger", 6);
        let line = design.build(&config.params).unwrap();
        assert!(
            (line.specs().sc_kpa() - 60.0).abs() < 1e-3,
            "{}",
            design.id()
        );
        // o turbo é independente: os dois podem estar juntos
        config.params.set("boost", 8);
        let both = design.build(&config.params).unwrap();
        assert!(
            (both.specs().sc_kpa() - 60.0).abs() < 1e-3
                && (both.specs().boost_kpa() - 80.0).abs() < 1e-3,
            "{}",
            design.id()
        );
        let mut world = hecs::World::new();
        let engine = both
            .assemble(&mut world, raylib::prelude::Vector2::zero(), 200.0)
            .unwrap();
        assert_eq!(
            world.query::<&Supercharger>().iter().count(),
            1,
            "{}",
            design.id()
        );
        assert_eq!(
            world.query::<&crate::ecs::Turbocharger>().iter().count(),
            1,
            "{}",
            design.id()
        );
        crate::assembly::despawn_engine(&mut world, engine);
        assert_eq!(
            world.query::<&Supercharger>().iter().count(),
            0,
            "{}: the supercharger outlives the engine",
            design.id()
        );
        config.params.set("supercharger", 11);
        assert!(
            design.build(&config.params).is_err(),
            "{}: 1.1 bar accepted",
            design.id()
        );
    }
}

/// Todo cilindro de pistão (em linha, V, VR, W) tem uma vela (o rotativo não entra em `all_configs`: as velas
/// dele são desenhadas junto da carcaça).
#[test]
fn every_piston_cylinder_gets_one_spark_plug() {
    let reg = registry();
    for config in all_configs(&reg) {
        let line = reg.build(&config).unwrap();
        let mut world = World::new();
        line.assemble(&mut world, Vector2::zero(), 60.0).unwrap();
        let cylinders: Vec<Entity> = world
            .query::<(Entity, &Cylinder)>()
            .iter()
            .map(|(e, _)| e)
            .collect();
        let mut per_cylinder: std::collections::HashMap<Entity, usize> =
            std::collections::HashMap::new();
        for p in world.query::<&SparkPlug>().iter() {
            *per_cylinder.entry(p.cylinder).or_default() += 1;
        }
        for &e in &cylinders {
            assert_eq!(
                per_cylinder.get(&e),
                Some(&1),
                "{config:?}: cilindro sem vela única"
            );
        }
    }
}

/// A ponta da vela fica dentro da câmara (abaixo do plano do cabeçote) e acima da coroa do pistão no PMS, e a vela
/// fica longe das válvulas.
#[test]
fn the_plug_tip_is_inside_the_chamber_above_the_piston() {
    let reg = registry();
    for config in all_configs(&reg) {
        let line = reg.build(&config).unwrap();
        let mut world = World::new();
        line.assemble(&mut world, Vector2::zero(), 60.0).unwrap();
        for (p, c) in world
            .query::<&SparkPlug>()
            .iter()
            .filter_map(|p| world.get::<&Cylinder>(p.cylinder).ok().map(|c| (p, c)))
        {
            let tip = c.deck_h - p.tip_depth;
            let crown_at_tdc = c.deck_h - crate::parts::Geometry::standard().clearance;
            assert!(
                p.tip_depth > 0.0 && tip > crown_at_tdc,
                "{config:?}: ponta em {tip}, coroa no PMS em {crown_at_tdc}"
            );
            assert!(p.x.abs() < c.bore / 2.0);
        }
    }
}

/// Em qualquer rotação visual, cada cilindro acende a faísca uma vez por ciclo de 720°, mesmo quando a janela de
/// ignição passa inteira entre dois quadros.
#[test]
fn each_plug_sparks_once_per_cycle_at_any_speed() {
    use crate::ecs::spark;
    let reg = registry();
    let config = all_configs(&reg).into_iter().next().unwrap();
    let line = reg.build(&config).unwrap();
    for rpm in [60.0f32, 200.0, 1200.0, 6000.0] {
        let mut world = World::new();
        line.assemble(&mut world, Vector2::zero(), rpm).unwrap();
        let dt = 1.0 / 60.0;
        kinematics::step(&mut world, 0.0);
        spark::step(&mut world, 0.0);
        let cycles = 5.0;
        let frames = (cycles * 120.0 / rpm as f64 / dt as f64).ceil() as usize; // 1 ciclo = 2 voltas = 120/rpm s
        let mut count = 0;
        for _ in 0..frames {
            kinematics::step(&mut world, dt);
            spark::step(&mut world, dt);
            count += world
                .query::<&SparkPlug>()
                .iter()
                .filter(|p| p.glow >= 1.0)
                .count();
        }
        let cyls = world.query::<&SparkPlug>().iter().count();
        let expected = cyls as f64 * cycles;
        assert!(
            (count as f64 - expected).abs() <= cyls as f64,
            "{rpm} rpm: {count} faíscas, esperava ~{expected}"
        );
    }
}

/// A faísca apaga com o tempo, e parada (dt = 0) fica como está.
#[test]
fn the_spark_fades_and_holds_when_paused() {
    use crate::ecs::spark;
    let mut world = World::new();
    let cylinder = world.spawn((Cylinder {
        pin: Entity::DANGLING,
        cycle: crate::ecu::Cycle::FourStroke,
        bore: 78.0,
        deck_h: 200.0,
        piston_h: 0.0,
        z: 0.0,
        cycle_offset: 0.0,
        phase: 0.0,
    },));
    let plug = world.spawn((SparkPlug {
        cylinder,
        x: 0.0,
        z_offset: 0.0,
        tip_depth: 5.0,
        glow: 1.0,
        last_phase: Some(0.0),
    },));
    spark::step(&mut world, 0.0);
    assert_eq!(world.get::<&SparkPlug>(plug).unwrap().glow, 1.0);
    spark::step(&mut world, spark::AFTERGLOW_S / 2.0);
    let half = world.get::<&SparkPlug>(plug).unwrap().glow;
    assert!((half - 0.5).abs() < 1e-5, "{half}");
    spark::step(&mut world, spark::AFTERGLOW_S);
    assert_eq!(world.get::<&SparkPlug>(plug).unwrap().glow, 0.0);
}

/// A chama nasce na vela, um pouco depois da centelha: antes disso nada queima; depois só queima o gás perto da
/// ponta, e no fim do crescimento da chama queima o resto.
#[test]
fn the_flame_spreads_from_the_spark_plug() {
    use crate::ecs::{GasKind, Particle, Rng, gas};
    let burning =
        |world: &World, e: Entity| world.get::<&Particle>(e).unwrap().kind == GasKind::Burning;
    let run = |phase_deg: f32| {
        let mut world = World::new();
        let cylinder = world.spawn((Cylinder {
            pin: Entity::DANGLING,
            cycle: crate::ecu::Cycle::FourStroke,
            bore: 78.0,
            deck_h: 200.0,
            piston_h: 100.0,
            z: 0.0,
            cycle_offset: 0.0,
            phase: phase_deg.to_radians(),
        },));
        world.spawn((SparkPlug {
            cylinder,
            x: 0.0,
            z_offset: 0.0,
            tip_depth: 5.0,
            glow: 0.0,
            last_phase: None,
        },));
        let particle = |x: f32, r: f32| Particle {
            cylinder,
            x,
            r,
            vx: 0.0,
            vh: 0.0,
            kind: GasKind::Fresh,
        };
        let near = world.spawn((particle(0.0, 0.93),)); // ~ 7 do eletrodo
        let far = world.spawn((particle(30.0, 0.05),)); // ~ 90 do eletrodo
        gas::step(&mut world, 1e-6, 0.0, &mut Rng::new(1));
        (burning(&world, near), burning(&world, far))
    };
    assert_eq!(run(359.0), (false, false), "antes da ignição");
    assert_eq!(
        run(370.0),
        (false, false),
        "10° depois da centelha: o núcleo ainda se forma, nada explodiu"
    );
    assert_eq!(
        run(385.0),
        (true, false),
        "5° depois do atraso: só perto da vela"
    );
    assert_eq!(
        run(450.0),
        (true, true),
        "depois do atraso e da janela: tudo queimado"
    );
}

/// O rotativo tem duas velas por rotor (uma em cada ângulo de `plug_degs`), e cada uma faísca uma vez por ignição de qualquer câmara do rotor, em qualquer rotação visual.
#[test]
fn the_rotary_has_spark_plugs_that_fire_with_its_chambers() {
    use crate::ecs::{Chamber, RotorPlug, spark};
    let reg = registry();
    for rotors in [2, 3] {
        let mut config = reg.default_config("rotary").unwrap();
        config.params.set("rotors", rotors);
        let line = reg.get("rotary").unwrap().build(&config.params).unwrap();
        for rpm in [60.0f32, 200.0, 1200.0] {
            let mut world = World::new();
            line.assemble(&mut world, Vector2::zero(), rpm).unwrap();
            let plugs = world.query::<&RotorPlug>().iter().count();
            assert_eq!(plugs, 2 * rotors as usize, "{rotors} rotores");
            let chambers = world.query::<&Chamber>().iter().count();
            let dt = 1.0 / 60.0;
            kinematics::step(&mut world, 0.0);
            spark::step(&mut world, 0.0);
            // 1 ciclo do rotativo = 3 voltas do eixo = 180/rpm s
            let cycles = 4.0;
            let frames = (cycles * 180.0 / rpm as f64 / dt as f64).ceil() as usize;
            let mut count = 0;
            for _ in 0..frames {
                kinematics::step(&mut world, dt);
                spark::step(&mut world, dt);
                count += world
                    .query::<&RotorPlug>()
                    .iter()
                    .filter(|p| p.glow >= 1.0)
                    .count();
            }
            // cada ignição acende as 2 velas do rotor dela
            let expected = (chambers as f64 * cycles * 2.0).round();
            assert!(
                (count as f64 - expected).abs() <= 2.0 * chambers as f64,
                "{rotors} rotores a {rpm} rpm: {count} faíscas, esperava ~{expected}"
            );
        }
    }
}

/// No rotativo a chama também nasce nas velas, um pouco depois da centelha: antes disso nada queima; depois só queima o
/// gás perto delas, e no fim do crescimento queima o resto.
#[test]
fn the_rotary_flame_spreads_from_its_spark_plugs() {
    use crate::ecs::{Chamber, GasKind, Rng, RotaryGas, gas};
    let reg = registry();
    let config = reg.default_config("rotary").unwrap();
    let line = reg.get("rotary").unwrap().build(&config.params).unwrap();
    let run = |phase_deg: f32| {
        let mut world = World::new();
        line.assemble(&mut world, Vector2::zero(), 60.0).unwrap();
        let chamber = world
            .query::<(Entity, &Chamber)>()
            .iter()
            .next()
            .map(|(e, _)| e)
            .unwrap();
        world.get::<&mut Chamber>(chamber).unwrap().phase = phase_deg.to_radians();
        // `s` da primeira vela nesta câmara (a fase pode deixá-la fora; aí a chama sai do meio)
        let plug_s = {
            let c = world.get::<&Chamber>(chamber).unwrap();
            let rotor = world.get::<&crate::ecs::WankelRotor>(c.rotor).unwrap();
            rotor
                .shape
                .ports
                .plug_degs
                .iter()
                .find_map(|&d| c.port_position(d))
                .unwrap_or(0.5)
        };
        let particle = |s: f32, t: f32| RotaryGas {
            chamber,
            s,
            t,
            vs: 0.0,
            vt: 0.0,
            kind: GasKind::Fresh,
        };
        let near = world.spawn((particle(plug_s, 0.08),));
        let far = world.spawn((particle((plug_s + 0.45).min(0.95), 0.9),));
        gas::step(&mut world, 1e-6, 0.0, &mut Rng::new(1));
        let burning = |e: Entity| world.get::<&RotaryGas>(e).unwrap().kind == GasKind::Burning;
        (burning(near), burning(far))
    };
    assert_eq!(run(539.0), (false, false), "antes da ignição");
    assert_eq!(
        run(550.0),
        (false, false),
        "10° depois da centelha: o núcleo ainda se forma"
    );
    assert_eq!(
        run(565.0),
        (true, false),
        "5° depois do atraso: só perto da vela"
    );
    assert_eq!(
        run(640.0),
        (true, true),
        "depois do atraso e da janela: tudo queimado"
    );
}
