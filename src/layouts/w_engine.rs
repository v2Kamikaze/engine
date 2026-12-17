//! Contexto **W**: dois blocos [VR](super::vr_engine) formando um V de 72° sobre um mesmo virabrequim
//! (W8 = 2 × VR4, W12 = 2 × VR6, como nos motores do grupo Volkswagen, segundo as fontes
//! consultadas). O W só existe a partir do VR: a geometria de cada bloco vem de [`vr_engine::block`],
//! inclusive o cabeçote compartilhado, que por isso é diferente do cabeçote do em linha e do V.
//!
//! Regra de ignição ([`FiringRule::SHARED_PINS`]): o cilindro `k` de cada bloco divide o moente
//! `k` com o do outro bloco. Para os disparos ficarem uniformes (`720° / N`) o solucionador divide
//! os moentes em até 30° entre os dois cilindros. É uma escolha de modelagem: não foi verificado
//! como os W reais resolvem isso no virabrequim.

use super::context::{Context, InvalidCount, Limits};
use super::vr_engine;
use crate::assembly::EngineSpec;
use crate::ecs::cycle::Cycle;
use crate::firing::FiringRule;
use crate::parts::standard;

/// Ângulo do V entre os dois blocos VR.
const BLOCK_ANGLE: f32 = 72.0;

/// Total par, de 4 (2 × VR2) a 16 (2 × VR8): dois blocos VR iguais. O W8, o W12 e o W16 aparecem
/// nas fontes consultadas; as demais contagens são extrapolação do modelo.
pub const LIMITS: Limits = Limits { min: 4, max: 16, step: 2 };

pub fn name(n: usize) -> String {
    format!("W{n} (2 x VR{})", n / 2)
}

/// W de `n` cilindros no total: dois blocos VR de `n / 2`.
pub fn spec(n: usize) -> Result<EngineSpec, InvalidCount> {
    LIMITS.check("W", n)?;
    let cylinders_per_vr = n / 2;
    let mut cylinders = Vec::new();
    for (bank, sign) in [-1.0f32, 1.0].into_iter().enumerate() {
        cylinders.extend(vr_engine::block(sign * BLOCK_ANGLE / 2.0, bank, cylinders_per_vr));
    }
    Ok(EngineSpec {
        name: name(n),
        cycle: Cycle::FourStroke,
        crank: standard::crank(cylinders_per_vr, true, vr_engine::PIN_SPACING),
        cylinders,
        firing: FiringRule::SHARED_PINS,
    })
}

/// Contexto W, para o catálogo.
pub struct WEngine;

impl Context for WEngine {
    fn label(&self) -> &'static str {
        "W"
    }
    fn describe(&self) -> &'static str {
        "Dois blocos VR em V de 72 graus sobre o mesmo virabrequim. Total par de cilindros."
    }
    fn default_cylinders(&self) -> usize {
        8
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
    fn w12_is_even_and_one_at_a_time() {
        let plan = spec(12).unwrap().firing_plan();
        assert!(plan.even, "{:?}", plan.intervals_deg);
        assert_one_at_a_time(&plan);
    }

    #[test]
    fn w8_is_even_and_one_at_a_time() {
        let plan = spec(8).unwrap().firing_plan();
        assert!(plan.even, "{:?}", plan.intervals_deg);
        assert_one_at_a_time(&plan);
    }

    #[test]
    fn blocks_are_vr_blocks() {
        let s = spec(12).unwrap();
        assert_eq!(s.cylinders.len(), 12);
        assert!(s.cylinders.iter().all(|c| matches!(c.head.as_ref().map(|h| h.kind), Some(crate::parts::head::HeadKind::SharedVr { .. }))));
    }
}
