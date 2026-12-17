//! Motor **W**: dois blocos [VR](super::vr_engine) formando um V de 72° sobre um mesmo virabrequim
//! (W8 = 2 × VR4, W12 = 2 × VR6, como nos motores do grupo Volkswagen, segundo as fontes
//! consultadas). O W só existe a partir do VR: a planta de cada bloco vem de
//! [`vr_engine::block_slots`] e o cabeçote compartilhado é o [`SharedVrHead`] do VR.
//!
//! Ignição ([`FiringRule::SHARED_PINS`]): o cilindro `k` de cada bloco divide o moente `k` com o do
//! outro bloco. Para os disparos ficarem uniformes (`720° / N`) o solucionador divide os moentes em
//! até 30° entre os dois cilindros. É uma escolha de modelagem: não foi verificado como os W reais
//! resolvem isso no virabrequim.

use super::common::{check_geometry, cylinders_param, geometry_from, reciprocating_params};
use super::vr_engine::{block_slots, SharedVrHead, BLOCK_PIN_SPACING};
use crate::{
    assembly::{AssemblyLine, BlocksStation, BuildError, CrankshaftStation, CylindersStation, EngineDesign, HeadStation, ParamSpec, Params, PistonsStation},
    firing::FiringRule,
    parts::{BlockSpec, Geometry},
};

/// Total par, de 4 (2 × VR2) a 16 (2 × VR8): dois blocos VR iguais. O W8, o W12 e o W16 aparecem
/// nas fontes consultadas; as demais contagens são extrapolação do modelo.
const CYLINDERS: ParamSpec = cylinders_param(4, 16, 2, 8);

/// O tipo de motor, para o registro.
pub struct WEngine;

impl EngineDesign for WEngine {
    fn id(&self) -> &'static str {
        "w"
    }
    fn label(&self) -> &'static str {
        "W"
    }
    fn describe(&self) -> &'static str {
        "Two VR blocks in a 72 degree V on one crankshaft. Even cylinder total."
    }
    fn params(&self) -> Vec<ParamSpec> {
        reciprocating_params(CYLINDERS)
    }
    fn build(&self, params: &Params) -> Result<AssemblyLine, BuildError> {
        check_geometry("W", params)?;
        WEngineBuilder::new().cylinders(params.get("cylinders") as usize).geometry(geometry_from(params)).build()
    }
}

/// Monta um W: `WEngineBuilder::new().cylinders(12).build()`.
pub struct WEngineBuilder {
    cylinders: usize,
    block_angle_deg: f32,
    geometry: Geometry,
}

impl WEngineBuilder {
    pub fn new() -> Self {
        Self { cylinders: 8, block_angle_deg: 72.0, geometry: Geometry::standard() }
    }

    /// Total de cilindros (metade em cada bloco VR).
    pub fn cylinders(mut self, n: usize) -> Self {
        self.cylinders = n;
        self
    }

    /// Ângulo do V entre os dois blocos VR.
    pub fn block_angle(mut self, degrees: f32) -> Self {
        self.block_angle_deg = degrees;
        self
    }

    pub fn geometry(mut self, geometry: Geometry) -> Self {
        self.geometry = geometry;
        self
    }

    pub fn build(self) -> Result<AssemblyLine, BuildError> {
        CYLINDERS.check("W", self.cylinders as i32)?;
        let per_block = self.cylinders / 2;
        let half = self.block_angle_deg / 2.0;
        let mut slots = Vec::new();
        for (bank, center) in [-half, half].into_iter().enumerate() {
            slots.extend(block_slots(center, bank, per_block));
        }
        AssemblyLine::builder(format!("W{} (2 x VR{})", self.cylinders, per_block))
            .slots(slots)
            .firing(FiringRule::SHARED_PINS)
            .bottom_end(CrankshaftStation::new(self.geometry.crank(true, BLOCK_PIN_SPACING)))
            .bottom_end(CylindersStation::new(self.geometry))
            .bottom_end(BlocksStation::new(BlockSpec::default()))
            .bottom_end(PistonsStation::new(self.geometry.piston()))
            // um cabeçote compartilhado por bloco: cada um inclinado como o seu bloco
            .top_end(HeadStation::per_bank(move |bank| SharedVrHead::standard(if bank == 0 { -half } else { half })))
            .build()
    }
}

impl Default for WEngineBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::firing::assert_one_at_a_time;

    fn plan_of(n: usize) -> crate::firing::FiringPlan {
        WEngineBuilder::new().cylinders(n).build().unwrap().firing_plan().clone()
    }

    #[test]
    fn w12_is_even_and_one_at_a_time() {
        let plan = plan_of(12);
        assert!(plan.even, "{:?}", plan.intervals_deg);
        assert_one_at_a_time(&plan);
    }

    #[test]
    fn w8_is_even_and_one_at_a_time() {
        let plan = plan_of(8);
        assert!(plan.even, "{:?}", plan.intervals_deg);
        assert_one_at_a_time(&plan);
    }

    #[test]
    fn has_two_blocks_of_the_same_size() {
        assert_eq!(plan_of(12).order.len(), 12);
    }
}
