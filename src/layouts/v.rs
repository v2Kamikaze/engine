//! Contexto **V**: duas bancadas inclinadas, cada moente recebe um cilindro de cada bancada.
//!
//! Para as duas bielas caberem lado a lado no mesmo moente, as bancadas ficam deslocadas
//! `BANK_STAGGER` ao longo do eixo do virabrequim (é por isso que os cabeçotes de um V não ficam
//! alinhados; a alternativa real, biela em garfo, não está modelada).
//!
//! Regra de ignição ([`FiringRule::SHARED_PINS`]): os dois cilindros de um moente têm eixos
//! diferentes, então o intervalo entre eles é fixado pelo ângulo do V. Aceita moente dividido,
//! mas só até 30°: um V2 a 90° com um moente só **não** consegue ser uniforme e dispara
//! irregular de propósito (270°/450°), como existem motores reais. Nunca dispara dois juntos.

use super::{complete, crank, cylinder, PIN_SPACING};
use crate::assembly::EngineSpec;
use crate::ecs::cycle::Cycle;
use crate::firing::FiringRule;

/// Deslocamento entre bancadas que dividem o mesmo moente: aproximadamente a largura de uma
/// biela, para as duas caberem lado a lado no moente.
const BANK_STAGGER: f32 = 14.0;

/// V com `pin_count` moentes e ângulo `v_angle_deg` entre as bancadas (2 × `pin_count` cilindros).
pub fn v(name: &'static str, pin_count: usize, v_angle_deg: f32) -> EngineSpec {
    let half = v_angle_deg / 2.0;
    let mut cylinders = Vec::new();
    for pin in 0..pin_count {
        for (bank, angle) in [-half, half].into_iter().enumerate() {
            let z = (bank as f32 - 0.5) * BANK_STAGGER;
            cylinders.push(complete(pin, bank, cylinder(angle).with_z_offset(z)));
        }
    }
    EngineSpec {
        name,
        cycle: Cycle::FourStroke,
        crank: crank(pin_count, true, PIN_SPACING),
        cylinders,
        firing: FiringRule::SHARED_PINS,
    }
}

/// V2 a 90° com um moente compartilhado.
pub fn v_twin() -> EngineSpec {
    v("V2", 1, 90.0)
}

/// V4 a 90°, dois moentes.
pub fn v4() -> EngineSpec {
    v("V4", 2, 90.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::firing::assert_one_at_a_time;

    #[test]
    fn v8_90_with_four_pins_is_even() {
        let plan = v("V8", 4, 90.0).firing_plan();
        assert!(plan.even, "{:?}", plan.intervals_deg);
        assert_one_at_a_time(&plan);
    }

    #[test]
    fn v2_90_cannot_be_even_but_never_fires_together() {
        let plan = v_twin().firing_plan();
        assert!(!plan.even);
        assert_one_at_a_time(&plan);
    }

    #[test]
    fn v4_never_fires_together() {
        assert_one_at_a_time(&v4().firing_plan());
    }
}
