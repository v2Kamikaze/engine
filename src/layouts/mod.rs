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
//! Cada contexto também declara os seus [`Limits`] de cilindros (`LIMITS`) e valida o pedido em
//! `spec(n)`. Para uma arquitetura nova: crie o módulo, declare-o aqui, acrescente uma variante em
//! [`Layout`] e inclua-a em [`Layout::catalog`].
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

/// Quantos cilindros um contexto aceita: de `min` a `max`, de `step` em `step`.
///
/// É a regra de configuração do contexto (ex.: um V precisa de número par de cilindros, porque
/// cada moente recebe um cilindro de cada bancada). Os limites são do **modelo**, não de motores
/// reais: não foi verificado quais contagens existem em produção.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub min: usize,
    pub max: usize,
    pub step: usize,
}

impl Limits {
    pub fn contains(&self, n: usize) -> bool {
        (self.min..=self.max).contains(&n) && (n - self.min).is_multiple_of(self.step)
    }

    /// Valida `n` para o contexto `what`, com mensagem que diz a regra.
    pub fn check(&self, what: &str, n: usize) -> Result<(), InvalidCount> {
        if self.contains(n) {
            return Ok(());
        }
        let rule = if self.step == 1 { String::new() } else { format!(", de {} em {}", self.step, self.step) };
        Err(InvalidCount(format!("{what} aceita de {} a {} cilindros{rule} (recebeu {n})", self.min, self.max)))
    }

    /// Próxima contagem válida, subindo (`up`) ou descendo; `None` no limite.
    pub fn next(&self, n: usize, up: bool) -> Option<usize> {
        let m = if up { n.checked_add(self.step)? } else { n.checked_sub(self.step)? };
        self.contains(m).then_some(m)
    }
}

/// Número de cilindros fora da regra do contexto.
#[derive(Debug)]
pub struct InvalidCount(pub String);

impl std::fmt::Display for InvalidCount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Um motor do catálogo: o contexto e, quando configurável, o número **total** de cilindros.
/// É o que o usuário escolhe; [`Layout::spec`] monta o `EngineSpec` aplicando a regra do contexto.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Layout {
    Single,
    HeadOnly,
    Inline(usize),
    V(usize),
    Vr(usize),
    W(usize),
}

impl Layout {
    /// Os motores da demonstração, na ordem das teclas `1`..`8`.
    pub fn catalog() -> Vec<Layout> {
        vec![Layout::Single, Layout::HeadOnly, Layout::V(2), Layout::Inline(4), Layout::V(4), Layout::Vr(6), Layout::W(8), Layout::W(12)]
    }

    pub fn name(&self) -> String {
        match *self {
            Layout::Single => "monocilindrico".into(),
            Layout::HeadOnly => "so cabecote".into(),
            Layout::Inline(n) => inline::name(n),
            Layout::V(n) => v::name(n),
            Layout::Vr(n) => vr::name(n),
            Layout::W(n) => w::name(n),
        }
    }

    /// Número de cilindros e os limites do contexto; `None` quando não é configurável.
    pub fn cylinders(&self) -> Option<(usize, Limits)> {
        match *self {
            Layout::Single | Layout::HeadOnly => None,
            Layout::Inline(n) => Some((n, inline::LIMITS)),
            Layout::V(n) => Some((n, v::LIMITS)),
            Layout::Vr(n) => Some((n, vr::LIMITS)),
            Layout::W(n) => Some((n, w::LIMITS)),
        }
    }

    /// Mesmo contexto com o número de cilindros no passo seguinte da regra, se existir.
    pub fn step_cylinders(&self, up: bool) -> Option<Layout> {
        let (n, limits) = self.cylinders()?;
        let m = limits.next(n, up)?;
        Some(match self {
            Layout::Inline(_) => Layout::Inline(m),
            Layout::V(_) => Layout::V(m),
            Layout::Vr(_) => Layout::Vr(m),
            Layout::W(_) => Layout::W(m),
            Layout::Single | Layout::HeadOnly => return None,
        })
    }

    /// Monta o motor, validando o número de cilindros contra a regra do contexto.
    pub fn spec(&self) -> Result<EngineSpec, InvalidCount> {
        match *self {
            Layout::Single => Ok(single::single()),
            Layout::HeadOnly => Ok(single::head_only()),
            Layout::Inline(n) => inline::spec(n),
            Layout::V(n) => v::spec(n),
            Layout::Vr(n) => vr::spec(n),
            Layout::W(n) => w::spec(n),
        }
    }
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

    /// Todo motor do catálogo e toda contagem de cilindros que cada contexto aceita.
    fn all_specs() -> Vec<EngineSpec> {
        let mut layouts = Layout::catalog();
        for l in Layout::catalog() {
            let mut cur = l;
            while let Some(next) = cur.step_cylinders(true) {
                layouts.push(next);
                cur = next;
            }
            let mut cur = l;
            while let Some(next) = cur.step_cylinders(false) {
                layouts.push(next);
                cur = next;
            }
        }
        layouts.sort_by_key(|l| format!("{l:?}"));
        layouts.dedup();
        layouts.iter().map(|l| l.spec().unwrap()).collect()
    }

    #[test]
    fn counts_outside_the_rule_are_rejected() {
        for bad in [Layout::Inline(0), Layout::Inline(9), Layout::V(3), Layout::V(14), Layout::Vr(1), Layout::W(5), Layout::W(18)] {
            let err = bad.spec().err().unwrap_or_else(|| panic!("{bad:?} deveria ser recusado"));
            println!("{bad:?}: {err}");
        }
    }

    #[test]
    fn stepping_stays_inside_the_limits() {
        assert_eq!(Layout::V(4).step_cylinders(true), Some(Layout::V(6)));
        assert_eq!(Layout::V(2).step_cylinders(false), None);
        assert_eq!(Layout::W(16).step_cylinders(true), None);
        assert_eq!(Layout::Single.step_cylinders(true), None);
    }

    /// Em todo motor do catálogo, nenhum par de cilindros dispara no mesmo instante.
    #[test]
    fn catalog_fires_one_cylinder_at_a_time() {
        for spec in all_specs() {
            let t = std::time::Instant::now();
            let plan = spec.firing_plan();
            let took = t.elapsed();
            println!("{:18} {}  [{:?}]", spec.name, plan.summary(), took);
            // a busca roda ao trocar de motor: não pode travar a janela
            assert!(took.as_secs_f64() < 1.0, "{}: ignição levou {:?}", spec.name, took);
            assert_one_at_a_time(&plan);
        }
    }

    /// Roda a simulação e mede o ângulo do virabrequim em que cada cilindro realmente entra na
    /// expansão. Precisa bater com o plano: confere que os deslocamentos de ciclo foram aplicados.
    #[test]
    fn simulated_firing_matches_plan() {
        for spec in all_specs() {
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
