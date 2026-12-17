//! Os motores. Cada tipo mora na própria pasta e leva **tudo** dele: parâmetros, *builder*, planta
//! dos cilindros, regra de ignição, peças exclusivas e testes.
//!
//! ```text
//! engines/
//!   common.rs        parâmetros e geometria que os motores alternativos compartilham
//!   line_engine/     em linha (inclui o monocilíndrico)
//!   v_engine/        V
//!   vr_engine/       VR, com o cabeçote compartilhado
//!   w_engine/        W = dois blocos VR (reaproveita a planta e o cabeçote do VR)
//! ```
//!
//! Para um motor novo: crie a pasta, implemente [`assembly::EngineDesign`] e registre em
//! [`registry`]. Nenhum outro motor muda. Um rotativo, por exemplo, não usaria
//! `CrankshaftStation` nem `Direct2ValveHead`: teria as próprias estações e peças.
//!
//! Os cilindros são numerados na ordem em que a planta de cada motor os lista. Só a geometria dos
//! blocos VR/W foi conferida em fontes (ver `docs/levantamento-motores.md`).

mod common;
mod line_engine;
mod v_engine;
mod vr_engine;
mod w_engine;

pub use line_engine::{LineEngine, LineEngineBuilder};
pub use v_engine::{VEngine, VEngineBuilder};
pub use vr_engine::{SharedVrHead, VrEngine, VrEngineBuilder};
pub use w_engine::{WEngine, WEngineBuilder};

use crate::assembly::Registry;

/// Todos os motores disponíveis, na ordem em que a interface os mostra.
pub fn registry() -> Registry {
    Registry::new().with(LineEngine).with(VEngine).with(VrEngine).with(WEngine)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        assembly::{EngineConfig, ParamSpec, despawn_engine},
        ecs::{Cylinder, Engine, PartOf, kinematics},
        firing::assert_one_at_a_time,
    };
    use hecs::{Entity, World};
    use raylib::prelude::Vector2;

    /// Todo valor válido de `cylinders` de cada motor, com o resto no padrão.
    fn all_configs(reg: &Registry) -> Vec<EngineConfig> {
        let mut out = Vec::new();
        for design in reg.designs() {
            let specs = design.params();
            let cyl: ParamSpec = *specs.iter().find(|s| s.key == "cylinders").unwrap();
            let mut n = cyl.min;
            while n <= cyl.max {
                let mut config = reg.default_config(design.id()).unwrap();
                config.params.set("cylinders", n);
                out.push(config);
                n += cyl.step;
            }
        }
        out
    }

    #[test]
    fn values_outside_the_rule_are_rejected() {
        let reg = registry();
        for (id, n) in [("line", 0), ("line", 9), ("v", 3), ("v", 14), ("vr", 1), ("w", 5), ("w", 18)] {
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
}
