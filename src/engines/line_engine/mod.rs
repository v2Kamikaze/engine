//! Motor **em linha**: todos os cilindros no mesmo plano, um moente para cada. Com 1 cilindro é o
//! monocilíndrico.
//!
//! Peças: virabrequim de uma manivela por cilindro, cabeçote individual de 2 válvulas
//! ([`Direct2ValveHead`]). Ignição ([`FiringRule::OWN_PINS`]): cada cilindro tem o seu moente, então
//! as fases são livres e o disparo é uniforme (`720° / N`). O solucionador prefere o arranjo
//! simétrico, que no em linha 4 faz o 1 e o 4 compartilharem a posição da manivela (disparam com
//! 360° de diferença) e dá a ordem 1-3-4-2.

use super::common::{check_geometry, cylinders_param, geometry_from, reciprocating_params};
use crate::{
    assembly::{AssemblyLine, BlocksStation, BuildError, CrankshaftStation, CylinderSlot, CylindersStation, EngineDesign, HeadStation, ParamSpec, Params, PistonsStation},
    firing::FiringRule,
    parts::{BlockSpec, Direct2ValveHead, Geometry, PIN_SPACING},
};

/// De 1 a 8 cilindros, de um em um (limite do modelo).
const CYLINDERS: ParamSpec = cylinders_param(1, 8, 1, 4);

/// O tipo de motor, para o registro.
pub struct LineEngine;

impl EngineDesign for LineEngine {
    fn id(&self) -> &'static str {
        "line"
    }
    fn label(&self) -> &'static str {
        "Inline"
    }
    fn describe(&self) -> &'static str {
        "Cylinders in one plane, one crankpin each. With 1 cylinder it is the single. Firing can always be even."
    }
    fn params(&self) -> Vec<ParamSpec> {
        reciprocating_params(CYLINDERS)
    }
    fn build(&self, params: &Params) -> Result<AssemblyLine, BuildError> {
        check_geometry("inline", params)?;
        LineEngineBuilder::new().cylinders(params.get("cylinders") as usize).geometry(geometry_from(params)).build()
    }
}

/// Monta um motor em linha: `LineEngineBuilder::new().cylinders(6).build()`.
pub struct LineEngineBuilder {
    cylinders: usize,
    geometry: Geometry,
}

impl LineEngineBuilder {
    pub fn new() -> Self {
        Self { cylinders: 4, geometry: Geometry::standard() }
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
        CYLINDERS.check("inline", self.cylinders as i32)?;
        let n = self.cylinders;
        let name = if n == 1 { "single".to_string() } else { format!("inline {n}") };
        AssemblyLine::builder(name)
            .slots((0..n).map(|k| CylinderSlot::new(k, 0, 0.0)).collect())
            .firing(FiringRule::OWN_PINS)
            .bottom_end(CrankshaftStation::new(self.geometry.crank(true, PIN_SPACING)))
            .bottom_end(CylindersStation::new(self.geometry))
            .bottom_end(BlocksStation::new(BlockSpec::default()))
            .bottom_end(PistonsStation::new(self.geometry.piston()))
            .top_end(HeadStation::new(Direct2ValveHead::standard()))
            .build()
    }
}

impl Default for LineEngineBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::firing::assert_one_at_a_time;

    fn plan_of(n: usize) -> crate::firing::FiringPlan {
        LineEngineBuilder::new().cylinders(n).build().unwrap().firing_plan().clone()
    }

    #[test]
    fn line4_fires_evenly_and_1_4_are_360_apart() {
        let plan = plan_of(4);
        assert!(plan.even, "{:?}", plan.intervals_deg);
        assert_one_at_a_time(&plan);
        assert!(plan.intervals_deg.iter().all(|g| (g - 180.0).abs() < 1e-6));
        let gap = (plan.fire_deg[0] - plan.fire_deg[3]).rem_euclid(720.0);
        assert!((gap - 360.0).abs() < 1e-6, "1 e 4 deveriam disparar a 360°: {gap}");
    }

    #[test]
    fn line6_is_even() {
        let plan = plan_of(6);
        assert!(plan.even);
        assert_one_at_a_time(&plan);
    }

    #[test]
    fn one_cylinder_is_the_single() {
        let line = LineEngineBuilder::new().cylinders(1).build().unwrap();
        assert_eq!(line.name(), "single");
        assert_eq!(line.firing_plan().order, vec![0]);
    }

    #[test]
    fn uses_the_individual_head_station() {
        let line = LineEngineBuilder::new().build().unwrap();
        assert_eq!(line.station_names(), vec!["crankshaft", "cylinders", "block", "pistons", "heads"]);
    }
}
