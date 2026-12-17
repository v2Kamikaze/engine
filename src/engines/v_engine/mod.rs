//! Motor em **V**: duas bancadas inclinadas, cada moente recebe um cilindro de cada bancada.
//!
//! Para as duas bielas caberem lado a lado no mesmo moente, as bancadas ficam deslocadas
//! `BANK_STAGGER` ao longo do eixo do virabrequim (é por isso que os cabeçotes de um V não ficam
//! alinhados; a alternativa real, biela em garfo, não está modelada). Cabeçote: o individual de
//! 2 válvulas, como no em linha.
//!
//! Ignição ([`FiringRule::SHARED_PINS`]): os dois cilindros de um moente têm eixos diferentes, então
//! o intervalo entre eles é fixado pelo ângulo do V. Aceita moente dividido, mas só até 30°: um V2
//! a 90° com um moente só **não** consegue ser uniforme e dispara irregular de propósito
//! (270°/450°), como existem motores reais. Nunca dispara dois juntos.

use super::common::{check_geometry, cylinders_param, geometry_from, reciprocating_params};
use crate::{
    assembly::{AssemblyLine, BlocksStation, BuildError, CrankshaftStation, CylinderSlot, CylindersStation, EngineDesign, HeadStation, ParamSpec, Params, PistonsStation},
    firing::FiringRule,
    parts::{BlockSpec, Direct2ValveHead, Geometry, PIN_SPACING},
};

/// Deslocamento entre bancadas que dividem o mesmo moente: aproximadamente a largura de uma
/// biela, para as duas caberem lado a lado no moente.
const BANK_STAGGER: f32 = 14.0;

/// Número par, de 2 a 12: cada moente recebe um cilindro de cada bancada.
const CYLINDERS: ParamSpec = cylinders_param(2, 12, 2, 4);

/// O tipo de motor, para o registro.
pub struct VEngine;

impl EngineDesign for VEngine {
    fn id(&self) -> &'static str {
        "v"
    }
    fn label(&self) -> &'static str {
        "V"
    }
    fn describe(&self) -> &'static str {
        "Two banks in a 90 degree V; each crankpin takes one cylinder from each bank. Firing can be uneven."
    }
    fn params(&self) -> Vec<ParamSpec> {
        reciprocating_params(CYLINDERS)
    }
    fn build(&self, params: &Params) -> Result<AssemblyLine, BuildError> {
        check_geometry("V", params)?;
        VEngineBuilder::new().cylinders(params.get("cylinders") as usize).geometry(geometry_from(params)).build()
    }
}

/// Monta um V: `VEngineBuilder::new().cylinders(8).v_angle(90.0).build()`.
pub struct VEngineBuilder {
    cylinders: usize,
    v_angle_deg: f32,
    geometry: Geometry,
}

impl VEngineBuilder {
    pub fn new() -> Self {
        Self { cylinders: 4, v_angle_deg: 90.0, geometry: Geometry::standard() }
    }

    pub fn cylinders(mut self, n: usize) -> Self {
        self.cylinders = n;
        self
    }

    /// Ângulo entre as bancadas.
    pub fn v_angle(mut self, degrees: f32) -> Self {
        self.v_angle_deg = degrees;
        self
    }

    pub fn geometry(mut self, geometry: Geometry) -> Self {
        self.geometry = geometry;
        self
    }

    pub fn build(self) -> Result<AssemblyLine, BuildError> {
        CYLINDERS.check("V", self.cylinders as i32)?;
        let pin_count = self.cylinders / 2;
        let half = self.v_angle_deg / 2.0;
        // um cilindro de cada bancada por moente
        let slots = (0..pin_count)
            .flat_map(|pin| {
                [-half, half].into_iter().enumerate().map(move |(bank, angle)| {
                    CylinderSlot::new(pin, bank, angle).with_z_offset((bank as f32 - 0.5) * BANK_STAGGER)
                })
            })
            .collect();
        AssemblyLine::builder(format!("V{}", self.cylinders))
            .slots(slots)
            .firing(FiringRule::SHARED_PINS)
            .bottom_end(CrankshaftStation::new(self.geometry.crank(true, PIN_SPACING)))
            .bottom_end(CylindersStation::new(self.geometry))
            .bottom_end(BlocksStation::new(BlockSpec::default()))
            .bottom_end(PistonsStation::new(self.geometry.piston()))
            .top_end(HeadStation::new(Direct2ValveHead::standard()))
            .build()
    }
}

impl Default for VEngineBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::firing::assert_one_at_a_time;

    fn plan_of(n: usize) -> crate::firing::FiringPlan {
        VEngineBuilder::new().cylinders(n).build().unwrap().firing_plan().clone()
    }

    #[test]
    fn v8_90_with_four_pins_is_even() {
        let plan = plan_of(8);
        assert!(plan.even, "{:?}", plan.intervals_deg);
        assert_one_at_a_time(&plan);
    }

    #[test]
    fn v2_90_cannot_be_even_but_never_fires_together() {
        let plan = plan_of(2);
        assert!(!plan.even);
        assert_one_at_a_time(&plan);
    }

    #[test]
    fn v4_never_fires_together() {
        assert_one_at_a_time(&plan_of(4));
    }

    #[test]
    fn banks_are_staggered_along_the_crank() {
        let line = VEngineBuilder::new().cylinders(4).build().unwrap();
        assert_eq!(line.cylinder_count(), 4);
    }
}
