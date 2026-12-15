//! Montagem de um motor a partir de uma especificação.
//!
//! `EngineSpec` = ciclo + virabrequim + lista de cilindros. Cada cilindro recebe, opcionalmente,
//! bloco, pistão e cabeçote: `None` omite a peça (ex.: só o cabeçote para estudar as válvulas).

use crate::cycle::Cycle;
use crate::parts::{
    block::BlockSpec,
    crank::CrankSpec,
    cylinder::CylinderSpec,
    head::{spawn_camshaft, HeadSpec},
    piston::PistonSpec,
};
use hecs::{Entity, World};
use std::collections::HashMap;
use raylib::prelude::Vector2;

pub struct CylinderAssembly {
    /// Índice do moente em `CrankSpec::pin_phases_deg`.
    pub pin: usize,
    /// Cilindros com o mesmo número de bancada dividem o comando de válvulas.
    pub bank: usize,
    pub cylinder: CylinderSpec,
    pub block: Option<BlockSpec>,
    pub piston: Option<PistonSpec>,
    pub head: Option<HeadSpec>,
}

pub struct EngineSpec {
    pub name: &'static str,
    pub cycle: Cycle,
    pub crank: CrankSpec,
    pub cylinders: Vec<CylinderAssembly>,
}

/// Cria as entidades do motor em `world`, com o virabrequim em `center`.
pub fn spawn(world: &mut World, spec: &EngineSpec, center: Vector2, rpm: f32) {
    let crank = spec.crank.spawn(world, center, rpm);
    let mut camshafts: HashMap<usize, Entity> = HashMap::new();
    for a in &spec.cylinders {
        let pin = crank.pins[a.pin];
        let cyl = a.cylinder.spawn(world, center, pin, spec.cycle);
        if let Some(block) = &a.block {
            block.spawn(world, cyl);
        }
        if let Some(piston) = &a.piston {
            piston.spawn(world, cyl, pin);
        }
        if let Some(head) = &a.head {
            let cam = *camshafts
                .entry(a.bank)
                .or_insert_with(|| spawn_camshaft(world, crank.shaft, spec.cycle.cam_ratio()));
            head.spawn(world, cyl, cam);
        }
    }
}
