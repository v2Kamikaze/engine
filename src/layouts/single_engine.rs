//! Contexto **monocilíndrico**: um cilindro, um moente, nada com que "combinar" a ignição.
//!
//! Regra de ignição: um disparo a cada 720° (a cada duas voltas), trivialmente um por vez.

use super::context::{Context, InvalidCount, Limits};
use crate::assembly::{CylinderAssembly, EngineSpec};
use crate::ecs::cycle::Cycle;
use crate::firing::FiringRule;
use crate::parts::{head::HeadSpec, standard};

/// Monocilíndrico aspirado, 4 tempos.
pub fn single() -> EngineSpec {
    EngineSpec {
        name: "monocilindrico".into(),
        cycle: Cycle::FourStroke,
        crank: standard::crank(1, true, standard::PIN_SPACING),
        cylinders: vec![CylinderAssembly::standard(0, 0, standard::cylinder(0.0))],
        firing: FiringRule::OWN_PINS,
    }
}

/// Só o cabeçote, movido por um virabrequim invisível (para estudar as válvulas).
pub fn head_only() -> EngineSpec {
    EngineSpec {
        name: "so cabecote".into(),
        cycle: Cycle::FourStroke,
        crank: standard::crank(1, false, standard::PIN_SPACING),
        cylinders: vec![CylinderAssembly {
            pin: 0,
            bank: 0,
            cylinder: standard::cylinder(0.0),
            block: None,
            piston: None,
            head: Some(HeadSpec::direct_2v()),
        }],
        firing: FiringRule::OWN_PINS,
    }
}

/// Monocilíndrico completo: não configurável.
pub struct SingleEngine;

impl Context for SingleEngine {
    fn limits(&self) -> Option<Limits> {
        None
    }
    fn name(&self, _: usize) -> String {
        single().name
    }
    fn spec(&self, _: usize) -> Result<EngineSpec, InvalidCount> {
        Ok(single())
    }
}

/// Só o cabeçote: não configurável.
pub struct HeadOnlyEngine;

impl Context for HeadOnlyEngine {
    fn limits(&self) -> Option<Limits> {
        None
    }
    fn name(&self, _: usize) -> String {
        head_only().name
    }
    fn spec(&self, _: usize) -> Result<EngineSpec, InvalidCount> {
        Ok(head_only())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::firing::assert_one_at_a_time;

    #[test]
    fn fires_once_per_cycle() {
        let plan = single().firing_plan();
        assert_eq!(plan.order, vec![0]);
        assert!(plan.even);
        assert_one_at_a_time(&plan);
    }
}
