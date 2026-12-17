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

use super::context::{Context, InvalidCount, Limits};
use crate::assembly::{CylinderAssembly, EngineSpec};
use crate::ecs::cycle::Cycle;
use crate::firing::FiringRule;
use crate::parts::standard;

/// Deslocamento entre bancadas que dividem o mesmo moente: aproximadamente a largura de uma
/// biela, para as duas caberem lado a lado no moente.
const BANK_STAGGER: f32 = 14.0;

/// Ângulo entre as bancadas dos motores do catálogo.
const V_ANGLE: f32 = 90.0;

/// Número par, de 2 a 12: cada moente recebe um cilindro de cada bancada.
pub const LIMITS: Limits = Limits { min: 2, max: 12, step: 2 };

pub fn name(n: usize) -> String {
    format!("V{n}")
}

/// V de `n` cilindros no ângulo padrão.
pub fn spec(n: usize) -> Result<EngineSpec, InvalidCount> {
    LIMITS.check("V", n)?;
    Ok(with_angle(name(n), n / 2, V_ANGLE))
}

/// V com `pin_count` moentes e ângulo `v_angle_deg` entre as bancadas (2 × `pin_count` cilindros).
pub fn with_angle(name: String, pin_count: usize, v_angle_deg: f32) -> EngineSpec {
    let half = v_angle_deg / 2.0;
    let mut cylinders = Vec::new();
    for pin in 0..pin_count {
        for (bank, angle) in [-half, half].into_iter().enumerate() {
            let z = (bank as f32 - 0.5) * BANK_STAGGER;
            cylinders.push(CylinderAssembly::standard(pin, bank, standard::cylinder(angle).with_z_offset(z)));
        }
    }
    EngineSpec {
        name,
        cycle: Cycle::FourStroke,
        crank: standard::crank(pin_count, true, standard::PIN_SPACING),
        cylinders,
        firing: FiringRule::SHARED_PINS,
    }
}

/// Contexto V, para o catálogo.
pub struct VEngine;

impl Context for VEngine {
    fn label(&self) -> &'static str {
        "V"
    }
    fn describe(&self) -> &'static str {
        "Duas bancadas em V a 90 graus; cada moente recebe um cilindro de cada bancada. Pode ficar irregular."
    }
    fn default_cylinders(&self) -> usize {
        4
    }
    fn limits(&self) -> Option<Limits> {
        Some(LIMITS)
    }
    fn spec(&self, n: usize) -> Result<EngineSpec, InvalidCount> {
        spec(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::firing::assert_one_at_a_time;

    #[test]
    fn v8_90_with_four_pins_is_even() {
        let plan = spec(8).unwrap().firing_plan();
        assert!(plan.even, "{:?}", plan.intervals_deg);
        assert_one_at_a_time(&plan);
    }

    #[test]
    fn v2_90_cannot_be_even_but_never_fires_together() {
        let plan = spec(2).unwrap().firing_plan();
        assert!(!plan.even);
        assert_one_at_a_time(&plan);
    }

    #[test]
    fn v4_never_fires_together() {
        assert_one_at_a_time(&spec(4).unwrap().firing_plan());
    }
}
