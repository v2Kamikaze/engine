//! Contexto **em linha**: todos os cilindros no mesmo plano, um moente para cada.
//!
//! Regra de ignição ([`FiringRule::OWN_PINS`]): como cada cilindro tem o seu moente, as fases são
//! livres e o disparo é sempre uniforme (`720° / N`). O solucionador prefere o arranjo simétrico,
//! que no em linha 4 faz o 1 e o 4 compartilharem a posição da manivela (disparam com 360° de
//! diferença) e dá a ordem 1-3-4-2.

use super::{complete, crank, cylinder, PIN_SPACING};
use crate::assembly::EngineSpec;
use crate::ecs::cycle::Cycle;
use crate::firing::FiringRule;

/// `n` cilindros em linha, aspirados, 4 tempos.
pub fn inline(name: &'static str, n: usize) -> EngineSpec {
    EngineSpec {
        name,
        cycle: Cycle::FourStroke,
        crank: crank(n, true, PIN_SPACING),
        cylinders: (0..n).map(|k| complete(k, 0, cylinder(0.0))).collect(),
        firing: FiringRule::OWN_PINS,
    }
}

/// Quatro cilindros em linha.
pub fn inline4() -> EngineSpec {
    inline("em linha 4", 4)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::firing::assert_one_at_a_time;

    #[test]
    fn inline4_fires_evenly_and_1_4_are_360_apart() {
        let plan = inline4().firing_plan();
        assert!(plan.even, "{:?}", plan.intervals_deg);
        assert_one_at_a_time(&plan);
        assert!(plan.intervals_deg.iter().all(|g| (g - 180.0).abs() < 1e-6));
        let gap = (plan.fire_deg[0] - plan.fire_deg[3]).rem_euclid(720.0);
        assert!((gap - 360.0).abs() < 1e-6, "1 e 4 deveriam disparar a 360°: {gap}");
    }

    #[test]
    fn inline6_is_even() {
        let plan = inline("em linha 6", 6).firing_plan();
        assert!(plan.even);
        assert_one_at_a_time(&plan);
    }
}
