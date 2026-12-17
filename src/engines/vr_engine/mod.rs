//! Motor **VR**: um bloco estreito em que os cilindros se alternam em duas colunas a 15° uma da
//! outra, sob **um cabeçote só** ([`SharedVrHead`], exclusivo do VR e do W).
//!
//! No cabeçote compartilhado um comando serve à admissão das duas colunas e outro ao escape, por
//! balancins (segundo as fontes consultadas; os detalhes divergem entre elas). Cada cilindro tem o
//! seu moente, como num em linha.
//!
//! Ignição ([`FiringRule::OWN_PINS`]): moentes próprios, logo disparo uniforme sem precisar dividir
//! moente.
//!
//! [`block_slots`] e [`BLOCK_PIN_SPACING`] são reaproveitados pelo W, que é feito de dois blocos VR.

mod shared_head;

pub use shared_head::SharedVrHead;

use super::common::{check_geometry, cylinders_param, geometry_from, reciprocating_params};
use crate::{
    assembly::{AssemblyLine, BlocksStation, BuildError, CrankshaftStation, CylinderSlot, CylindersStation, EngineDesign, HeadStation, ParamSpec, Params, PistonsStation},
    firing::FiringRule,
    parts::{BlockSpec, Geometry},
};

/// Ângulo entre as duas colunas de um bloco VR.
pub const COLUMN_ANGLE: f32 = 15.0;
/// Distância entre moentes ao longo do eixo. Menor que num em linha: os cilindros se alternam
/// em duas colunas, então cabem mais juntos.
pub const BLOCK_PIN_SPACING: f32 = 76.0;

/// De 2 a 8 cilindros (limite do modelo; as fontes consultadas citam VR4, VR6 e VR8 em blocos de
/// W, mas não foi verificado quais VR existem isolados).
const CYLINDERS: ParamSpec = cylinders_param(2, 8, 1, 6);

/// A planta de um bloco VR de `cylinders` cilindros, com o centro do bloco inclinado `center_deg`
/// da vertical. O cilindro `k` usa o moente `k` e a coluna `k % 2`; `bank` identifica o bloco (os
/// cilindros dele dividem os comandos de válvulas).
pub fn block_slots(center_deg: f32, bank: usize, cylinders: usize) -> Vec<CylinderSlot> {
    (0..cylinders)
        .map(|k| {
            let offset = if k % 2 == 0 { -COLUMN_ANGLE / 2.0 } else { COLUMN_ANGLE / 2.0 };
            CylinderSlot::new(k, bank, center_deg + offset)
        })
        .collect()
}

/// O tipo de motor, para o registro.
pub struct VrEngine;

impl EngineDesign for VrEngine {
    fn id(&self) -> &'static str {
        "vr"
    }
    fn label(&self) -> &'static str {
        "VR"
    }
    fn describe(&self) -> &'static str {
        "Narrow block with two cylinder columns 15 degrees apart under one shared head."
    }
    fn params(&self) -> Vec<ParamSpec> {
        reciprocating_params(CYLINDERS)
    }
    fn build(&self, params: &Params) -> Result<AssemblyLine, BuildError> {
        check_geometry("VR", params)?;
        VrEngineBuilder::new().cylinders(params.get("cylinders") as usize).geometry(geometry_from(params)).build()
    }
}

/// Monta um VR: `VrEngineBuilder::new().cylinders(6).build()`.
pub struct VrEngineBuilder {
    cylinders: usize,
    geometry: Geometry,
}

impl VrEngineBuilder {
    pub fn new() -> Self {
        Self { cylinders: 6, geometry: Geometry::standard() }
    }

    pub fn cylinders(mut self, n: usize) -> Self {
        self.cylinders = n;
        self
    }

    pub fn geometry(mut self, geometry: Geometry) -> Self {
        self.geometry = geometry;
        self
    }

    pub fn build(self) -> Result<AssemblyLine, BuildError> {
        CYLINDERS.check("VR", self.cylinders as i32)?;
        AssemblyLine::builder(format!("VR{}", self.cylinders))
            .slots(block_slots(0.0, 0, self.cylinders))
            .firing(FiringRule::OWN_PINS)
            .bottom_end(CrankshaftStation::new(self.geometry.crank(true, BLOCK_PIN_SPACING)))
            .bottom_end(CylindersStation::new(self.geometry))
            .bottom_end(BlocksStation::new(BlockSpec::default()))
            .bottom_end(PistonsStation::new(self.geometry.piston()))
            .top_end(HeadStation::new(SharedVrHead::standard(0.0)))
            .build()
    }
}

impl Default for VrEngineBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::firing::assert_one_at_a_time;

    #[test]
    fn vr6_is_even_without_splitting() {
        let line = VrEngineBuilder::new().build().unwrap();
        let plan = line.firing_plan();
        assert!(plan.even, "{:?}", plan.intervals_deg);
        assert!(!plan.split);
        assert_one_at_a_time(plan);
    }

    #[test]
    fn columns_alternate() {
        let angles: Vec<f32> = block_slots(0.0, 0, 4).iter().map(|s| s.angle_deg).collect();
        assert_eq!(angles, vec![-7.5, 7.5, -7.5, 7.5]);
    }
}
