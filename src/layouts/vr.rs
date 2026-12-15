//! Contexto **VR**: um bloco estreito em que os cilindros se alternam em duas colunas a
//! 15° uma da outra, sob **um cabeçote só** (`HeadSpec::shared_vr`).
//!
//! No cabeçote compartilhado um comando serve à admissão das duas colunas e outro ao escape, por
//! balancins (segundo as fontes consultadas; os detalhes divergem entre elas). Cada cilindro tem o
//! seu moente, como num em linha.
//!
//! Regra de ignição ([`FiringRule::OWN_PINS`]): moentes próprios, logo disparo uniforme sem
//! precisar dividir moente.
//!
//! [`block`] é reaproveitado pelo contexto W, que é composto de dois blocos VR.

use super::{complete, crank, cylinder};
use crate::assembly::{CylinderAssembly, EngineSpec};
use crate::ecs::cycle::Cycle;
use crate::firing::FiringRule;
use crate::parts::head::HeadSpec;

/// Ângulo entre as duas colunas de um bloco VR.
pub const COLUMN_ANGLE: f32 = 15.0;
/// Distância entre moentes ao longo do eixo. Menor que num em linha: os cilindros se alternam
/// em duas colunas, então cabem mais juntos.
pub const PIN_SPACING: f32 = 76.0;

/// Cilindros de um bloco VR de `cylinders` cilindros, com o centro do bloco inclinado
/// `center_deg` da vertical. O cilindro `k` usa o moente `k` e a coluna `k % 2`; `bank` identifica
/// o bloco (os cilindros dele dividem os comandos de válvulas).
pub fn block(center_deg: f32, bank: usize, cylinders: usize) -> Vec<CylinderAssembly> {
    (0..cylinders)
        .map(|k| {
            let offset = if k % 2 == 0 { -COLUMN_ANGLE / 2.0 } else { COLUMN_ANGLE / 2.0 };
            let mut asm = complete(k, bank, cylinder(center_deg + offset));
            asm.head = Some(HeadSpec::shared_vr(center_deg));
            asm
        })
        .collect()
}

/// VR de `cylinders` cilindros, na vertical.
pub fn vr(name: &'static str, cylinders: usize) -> EngineSpec {
    EngineSpec {
        name,
        cycle: Cycle::FourStroke,
        crank: crank(cylinders, true, PIN_SPACING),
        cylinders: block(0.0, 0, cylinders),
        firing: FiringRule::OWN_PINS,
    }
}

/// VR6.
pub fn vr6() -> EngineSpec {
    vr("VR6", 6)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::firing::assert_one_at_a_time;

    #[test]
    fn vr6_is_even_without_splitting() {
        let plan = vr6().firing_plan();
        assert!(plan.even, "{:?}", plan.intervals_deg);
        assert!(!plan.split);
        assert_one_at_a_time(&plan);
    }

    #[test]
    fn columns_alternate() {
        let angles: Vec<f32> = block(0.0, 0, 4).iter().map(|c| c.cylinder.angle_deg).collect();
        assert_eq!(angles, vec![-7.5, 7.5, -7.5, 7.5]);
    }
}
