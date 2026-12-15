//! Contextos de motor: cada arquitetura (em linha, V, VR, W...) vive no seu módulo e leva
//! **junto** a sua geometria e a sua regra de ignição.
//!
//! ```text
//! layouts/
//!   single.rs   monocilíndrico e "só cabeçote"
//!   inline.rs   cilindros em linha, um moente por cilindro
//!   v.rs        duas bancadas num V, cilindros opostos dividem o moente
//!   vr.rs       um bloco estreito com duas colunas a 15° e um cabeçote compartilhado
//!   w.rs        W = dois blocos VR no mesmo virabrequim (existe no contexto do VR)
//! ```
//!
//! Cada contexto expõe funções que devolvem um [`EngineSpec`] e escolhem a [`FiringRule`]
//! apropriada. O resto do programa (ECS, peças, vistas) não sabe qual contexto montou o motor.
//! Para uma arquitetura nova: crie o módulo, declare-o aqui e acrescente-o em [`catalog`].
//!
//! Os cilindros são numerados na ordem em que cada contexto os cria. Só a geometria dos blocos
//! VR/W foi conferida em fontes (ver `docs/levantamento-motores.md`).

pub mod inline;
pub mod single;
pub mod v;
pub mod vr;
pub mod w;

use crate::assembly::{CylinderAssembly, EngineSpec};
use crate::parts::{
    block::BlockSpec, crank::{CrankSpec, CrankcaseSpec}, cylinder::CylinderSpec, head::HeadSpec,
    piston::PistonSpec,
};

// Medidas comuns a todos os contextos, para os motores serem comparáveis lado a lado.
const THROW: f32 = 38.0;
const ROD: f32 = 130.0;
const BORE: f32 = 78.0;
const CLEARANCE: f32 = 26.0;
/// Distância entre moentes ao longo do eixo (vista isométrica).
const PIN_SPACING: f32 = 100.0;

/// Virabrequim com `pin_count` moentes; `disc` desenha discos e cárter.
fn crank(pin_count: usize, disc: bool, pin_spacing: f32) -> CrankSpec {
    CrankSpec {
        throw_radius: THROW,
        pin_count,
        disc_radius: disc.then_some(62.0),
        pin_spacing,
        case: disc.then_some(CrankcaseSpec { radius: 80.0, wall: 12.0 }),
    }
}

fn cylinder(angle_deg: f32) -> CylinderSpec {
    CylinderSpec::new(angle_deg, BORE, THROW, ROD, CLEARANCE)
}

/// Cilindro com bloco, pistão e cabeçote individual.
fn complete(pin: usize, bank: usize, spec: CylinderSpec) -> CylinderAssembly {
    CylinderAssembly {
        pin,
        bank,
        cylinder: spec,
        block: Some(BlockSpec::default()),
        piston: Some(PistonSpec { rod_length: ROD }),
        head: Some(HeadSpec::direct_2v()),
    }
}

/// Todos os motores da demonstração, na ordem das teclas `1`..`8`.
pub fn catalog() -> Vec<EngineSpec> {
    vec![
        single::single(),
        single::head_only(),
        v::v_twin(),
        inline::inline4(),
        v::v4(),
        vr::vr6(),
        w::w8(),
        w::w12(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assembly;
    use crate::ecs::components::Cylinder;
    use crate::ecs::systems::kinematics;
    use crate::firing::assert_one_at_a_time;
    use hecs::{Entity, World};
    use raylib::prelude::Vector2;

    /// Em todo motor do catálogo, nenhum par de cilindros dispara no mesmo instante.
    #[test]
    fn catalog_fires_one_cylinder_at_a_time() {
        for spec in catalog() {
            let plan = spec.firing_plan();
            println!("{:16} {}", spec.name, plan.summary());
            assert_one_at_a_time(&plan);
        }
    }

    /// Roda a simulação e mede o ângulo do virabrequim em que cada cilindro realmente entra na
    /// expansão. Precisa bater com o plano: confere que os deslocamentos de ciclo foram aplicados.
    #[test]
    fn simulated_firing_matches_plan() {
        for spec in catalog() {
            let plan = spec.firing_plan();
            let mut world = World::new();
            // 60 rpm e passos de 1/720 s: o virabrequim avança 0,5° por passo
            assembly::spawn(&mut world, &spec, &plan, Vector2::zero(), 60.0);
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
                assert_eq!(ev.len(), 2, "{}: cilindro {} deveria disparar uma vez a cada 720°: {:?}", spec.name, i + 1, ev);
                let expected = plan.fire_deg[i];
                let err = (ev[0] - expected).abs().min(720.0 - (ev[0] - expected).abs());
                assert!(err < 1.0, "{}: cilindro {} dispara em {:.1}°, o plano diz {:.1}°", spec.name, i + 1, ev[0], expected);
            }
            let mut all_fires: Vec<f64> = events.iter().map(|e| e[0]).collect();
            all_fires.sort_by(|a, b| a.total_cmp(b));
            for w in all_fires.windows(2) {
                assert!(w[1] - w[0] > 0.9, "{}: disparos simultâneos na simulação: {:?}", spec.name, all_fires);
            }
        }
    }
}
