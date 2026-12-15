//! Montagem de um motor a partir de uma especificação.
//!
//! `EngineSpec` = ciclo + virabrequim + lista de cilindros + regra de ignição do contexto. Cada cilindro recebe, opcionalmente,
//! bloco, pistão e cabeçote: `None` omite a peça (ex.: só o cabeçote para estudar as válvulas).

use crate::ecs::cycle::Cycle;
use crate::firing::{self, FiringPlan, FiringRule};
use crate::parts::{
    block::BlockSpec,
    crank::CrankSpec,
    cylinder::CylinderSpec,
    head::{spawn_camshaft, HeadSpec},
    piston::PistonSpec,
    standard,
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

impl CylinderAssembly {
    /// Cilindro completo com as peças padrão: bloco, pistão e cabeçote individual de 2 válvulas.
    /// Quem precisar de outro cabeçote troca `head` depois (ex.: o VR usa um compartilhado).
    pub fn standard(pin: usize, bank: usize, cylinder: CylinderSpec) -> Self {
        Self {
            pin,
            bank,
            cylinder,
            block: Some(BlockSpec::default()),
            piston: Some(PistonSpec { rod_length: standard::ROD }),
            head: Some(HeadSpec::direct_2v()),
        }
    }
}

pub struct EngineSpec {
    pub name: String,
    pub cycle: Cycle,
    pub crank: CrankSpec,
    pub cylinders: Vec<CylinderAssembly>,
    /// Política de ignição do contexto que montou o motor (em linha, V, VR, W...).
    pub firing: FiringRule,
}

impl EngineSpec {
    /// Fases dos moentes e deslocamentos de ciclo que dão a ignição mais uniforme possível.
    pub fn firing_plan(&self) -> FiringPlan {
        // `Frame::axis_angle` = inclinação - 90° (coordenadas de tela)
        let axes: Vec<f64> = self.cylinders.iter().map(|c| c.cylinder.angle_deg as f64 - 90.0).collect();
        let pins: Vec<usize> = self.cylinders.iter().map(|c| c.pin).collect();
        firing::plan(&axes, &pins, self.crank.pin_count, self.cycle.period().to_degrees(), self.cycle.fire_phase_deg(), &self.firing)
    }
}

/// Cria as entidades do motor em `world`, com o virabrequim em `center`.
/// `plan` vem de `spec.firing_plan()` (guardado pelo chamador, porque a busca pode demorar).
pub fn spawn(world: &mut World, spec: &EngineSpec, plan: &FiringPlan, center: Vector2, rpm: f32) {
    let crank = spec.crank.spawn(world, center, rpm);
    let mut camshafts: HashMap<usize, Entity> = HashMap::new();
    // um moente por (manivela, fase): cilindros com a mesma fase dividem o moente
    let mut pins: HashMap<(usize, i64), Entity> = HashMap::new();
    for (i, a) in spec.cylinders.iter().enumerate() {
        let phase = plan.cylinder_phases_deg[i];
        let pin = *pins
            .entry((a.pin, (phase * 1000.0).round() as i64))
            .or_insert_with(|| spec.crank.spawn_pin(world, &crank, a.pin, phase));
        let cyl = a.cylinder.spawn(world, center, pin, spec.cycle, plan.cycle_offsets_deg[i]);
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
