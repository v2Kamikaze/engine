//! Motores prontos. Para uma variação, copie uma função e mude as especificações.
//!
//! As fases dos moentes dos motores de vários cilindros (em linha, V4, W) são suposições
//! visuais, ainda não validadas contra ordem de ignição de motores reais. O mesmo vale para a
//! disposição dos moentes dos W: só a geometria dos blocos foi conferida em fontes.

use crate::cycle::Cycle;
use crate::engine::{CylinderAssembly, EngineSpec};
use crate::parts::{
    block::BlockSpec, crank::{CrankSpec, CrankcaseSpec}, cylinder::CylinderSpec, head::HeadSpec,
    piston::PistonSpec,
};

const THROW: f32 = 38.0;
const ROD: f32 = 130.0;
const BORE: f32 = 78.0;
const CLEARANCE: f32 = 26.0;
/// Distância entre moentes ao longo do eixo (vista isométrica).
const PIN_SPACING: f32 = 100.0;
/// Espaçamento entre moentes nos W (os cilindros se alternam em duas colunas, então cabem mais juntos).
const W_PIN_SPACING: f32 = 76.0;
/// Deslocamento entre bancadas que dividem o mesmo moente.
const BANK_STAGGER: f32 = 28.0;

fn crank(phases_deg: Vec<f64>, disc: bool) -> CrankSpec {
    CrankSpec {
        throw_radius: THROW,
        pin_phases_deg: phases_deg,
        disc_radius: disc.then_some(62.0),
        pin_spacing: PIN_SPACING,
        case: disc.then_some(CrankcaseSpec { radius: 80.0, wall: 12.0 }),
    }
}

fn cylinder(angle_deg: f32) -> CylinderSpec {
    CylinderSpec::new(angle_deg, BORE, THROW, ROD, CLEARANCE)
}

fn complete(pin: usize, bank: usize, spec: CylinderSpec) -> CylinderAssembly {
    CylinderAssembly {
        pin,
        bank,
        cylinder: spec,
        block: Some(BlockSpec::default()),
        piston: Some(PistonSpec { rod_length: ROD }),
        head: Some(HeadSpec::direct_2v()),
    }
}

/// Um cilindro por (bancada, moente). Bancadas que dividem um moente ficam levemente
/// deslocadas ao longo do eixo.
fn banks(name: &'static str, bank_angles: &[f32], pin_phases_deg: Vec<f64>) -> EngineSpec {
    let nb = bank_angles.len() as f32;
    let mut cylinders = Vec::new();
    for pin in 0..pin_phases_deg.len() {
        for (b, &angle) in bank_angles.iter().enumerate() {
            let z = if nb > 1.0 { (b as f32 - (nb - 1.0) / 2.0) * BANK_STAGGER } else { 0.0 };
            cylinders.push(complete(pin, b, cylinder(angle).with_z_offset(z)));
        }
    }
    EngineSpec { name, cycle: Cycle::FourStroke, crank: crank(pin_phases_deg, true), cylinders }
}

/// W de dois blocos VR num mesmo virabrequim (como nos W8/W12 do grupo Volkswagen, segundo
/// as fontes consultadas): os blocos formam um V de 72° e, dentro de cada bloco, os
/// cilindros se alternam em duas colunas a 15° uma da outra. `cylinders_per_vr` = 4 (W8) ou 6 (W12).
fn w_of_vr(name: &'static str, cylinders_per_vr: usize, pin_phases_deg: Vec<f64>) -> EngineSpec {
    const VR_BANK_ANGLE: f32 = 72.0;
    const VR_COLUMN_ANGLE: f32 = 15.0;
    let mut cylinders = Vec::new();
    for (side, sign) in [-1.0f32, 1.0].into_iter().enumerate() {
        for k in 0..cylinders_per_vr {
            let column = k % 2;
            let offset = if column == 0 { -VR_COLUMN_ANGLE / 2.0 } else { VR_COLUMN_ANGLE / 2.0 };
            let angle = sign * (VR_BANK_ANGLE / 2.0 + offset);
            cylinders.push(complete(k, side * 2 + column, cylinder(angle)));
        }
    }
    let mut crank_spec = crank(pin_phases_deg, true);
    crank_spec.pin_spacing = W_PIN_SPACING;
    EngineSpec { name, cycle: Cycle::FourStroke, crank: crank_spec, cylinders }
}

/// Só o cabeçote, movido por um virabrequim invisível.
pub fn head_only() -> EngineSpec {
    EngineSpec {
        name: "so cabecote",
        cycle: Cycle::FourStroke,
        crank: crank(vec![0.0], false),
        cylinders: vec![CylinderAssembly {
            pin: 0,
            bank: 0,
            cylinder: cylinder(0.0),
            block: None,
            piston: None,
            head: Some(HeadSpec::direct_2v()),
        }],
    }
}

/// Monocilíndrico aspirado, 4 tempos.
pub fn single() -> EngineSpec {
    banks("monocilindrico", &[0.0], vec![0.0])
}

/// V2 a 90° com um moente compartilhado.
pub fn v_twin() -> EngineSpec {
    banks("V2", &[-45.0, 45.0], vec![0.0])
}

/// Quatro cilindros em linha.
pub fn inline4() -> EngineSpec {
    banks("em linha 4", &[0.0], vec![0.0, 180.0, 180.0, 0.0])
}

/// V4 a 90°, dois moentes.
pub fn v4() -> EngineSpec {
    banks("V4", &[-45.0, 45.0], vec![0.0, 180.0])
}

/// W8: dois blocos VR4. Fases dos moentes: suposição visual.
pub fn w8() -> EngineSpec {
    w_of_vr("W8 (2 x VR4)", 4, vec![0.0, 180.0, 180.0, 0.0])
}

/// W12: dois blocos VR6. Fases dos moentes: suposição visual.
pub fn w12() -> EngineSpec {
    w_of_vr("W12 (2 x VR6)", 6, vec![0.0, 120.0, 240.0, 240.0, 120.0, 0.0])
}

pub fn all() -> Vec<EngineSpec> {
    vec![single(), head_only(), v_twin(), inline4(), v4(), w8(), w12()]
}
