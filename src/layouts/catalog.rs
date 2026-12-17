//! Catálogo: escolhe um contexto e o número de cilindros. Não conhece geometria nenhuma, só
//! encaminha para o [`Context`] certo.

use super::context::{Context, InvalidCount, Limits};
use super::{line_engine, v_engine, vr_engine, w_engine};
use crate::assembly::EngineSpec;

/// Qual contexto de motor.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Kind {
    Line,
    V,
    Vr,
    W,
}

impl Kind {
    /// Todos os contextos, na ordem da tela de configuração.
    pub const ALL: [Kind; 4] = [Kind::Line, Kind::V, Kind::Vr, Kind::W];

    pub fn label(self) -> &'static str {
        self.context().label()
    }

    pub fn describe(self) -> &'static str {
        self.context().describe()
    }

    /// Limites de cilindros do contexto; `None` quando não é configurável.
    pub fn limits(self) -> Option<Limits> {
        self.context().limits()
    }

    /// Motor com o número de cilindros padrão do contexto.
    pub fn default_layout(self) -> Layout {
        Layout::new(self, self.context().default_cylinders())
    }

    /// O contexto correspondente. Contexto novo = uma variante em [`Kind`] e uma linha aqui.
    fn context(self) -> &'static dyn Context {
        match self {
            Kind::Line => &line_engine::LineEngine,
            Kind::V => &v_engine::VEngine,
            Kind::Vr => &vr_engine::VrEngine,
            Kind::W => &w_engine::WEngine,
        }
    }
}

/// Um motor do catálogo: contexto + número **total** de cilindros. É o que o usuário escolhe;
/// [`Layout::spec`] monta o `EngineSpec` aplicando a regra do contexto.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Layout {
    pub kind: Kind,
    pub cylinders: usize,
}

impl Layout {
    pub fn new(kind: Kind, cylinders: usize) -> Self {
        Self { kind, cylinders }
    }

    /// Limites do contexto; `None` quando o número de cilindros não é configurável.
    pub fn limits(&self) -> Option<Limits> {
        self.kind.limits()
    }

    /// Mesmo contexto com o número de cilindros no passo seguinte da regra, se existir.
    pub fn step_cylinders(&self, up: bool) -> Option<Layout> {
        let n = self.limits()?.next(self.cylinders, up)?;
        Some(Layout::new(self.kind, n))
    }

    /// Monta o motor, validando o número de cilindros contra a regra do contexto.
    pub fn spec(&self) -> Result<EngineSpec, InvalidCount> {
        self.kind.context().spec(self.cylinders)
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

    /// Toda contagem de cilindros que cada contexto aceita.
    fn all_specs() -> Vec<EngineSpec> {
        let mut layouts: Vec<Layout> = Kind::ALL.iter().map(|k| k.default_layout()).collect();
        for l in layouts.clone() {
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
        for bad in [(Kind::Line, 0), (Kind::Line, 9), (Kind::V, 3), (Kind::V, 14), (Kind::Vr, 1), (Kind::W, 5), (Kind::W, 18)].map(|(k, n)| Layout::new(k, n)) {
            let err = bad.spec().err().unwrap_or_else(|| panic!("{bad:?} deveria ser recusado"));
            println!("{bad:?}: {err}");
        }
    }

    #[test]
    fn stepping_stays_inside_the_limits() {
        assert_eq!(Layout::new(Kind::V, 4).step_cylinders(true), Some(Layout::new(Kind::V, 6)));
        assert_eq!(Layout::new(Kind::V, 2).step_cylinders(false), None);
        assert_eq!(Layout::new(Kind::W, 16).step_cylinders(true), None);
        assert_eq!(Layout::new(Kind::Line, 8).step_cylinders(true), None);
        assert_eq!(Layout::new(Kind::Line, 1).step_cylinders(false), None);
        assert_eq!(Layout::new(Kind::Line, 1).step_cylinders(true), Some(Layout::new(Kind::Line, 2)));
    }

    /// Em todo motor configurável, nenhum par de cilindros dispara no mesmo instante.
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
