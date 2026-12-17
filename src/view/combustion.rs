//! Cores da combustão do rotativo (câmara, clarão da ignição, gás), usadas pela vista 3D.

use super::palette::{GAS_BURNING, GAS_FRESH, GAS_SPENT};
use crate::ecs::*;
use hecs::World;
use raylib::prelude::*;

const CHAMBER: Color = Color::new(8, 18, 22, 255);
const FLASH: Color = Color::new(255, 245, 170, 255);
const GAS_HOT: Color = Color::new(255, 240, 150, 255);
/// A faísca e a chama do começo da expansão, em graus de eixo depois da ignição.
const FLASH_DEG: f32 = 40.0;

/// Fundo da câmara: escuro como o interior de um cilindro; quem mostra o tempo do ciclo é o gás.
/// Só o clarão da ignição pinta a câmara.
pub fn chamber_color(chamber: &Chamber) -> Color {
    let phase = chamber.phase.to_degrees();
    if chamber.cycle.stroke(chamber.phase) == Stroke::Power && phase < 540.0 + FLASH_DEG {
        // o clarão enfraquece até o fim do intervalo
        let k = 0.9 - 0.6 * (phase - 540.0) / FLASH_DEG;
        Color::new((FLASH.r as f32 * k) as u8, (FLASH.g as f32 * k) as u8, (FLASH.b as f32 * k) as u8, 255)
    } else {
        CHAMBER
    }
}

/// Alguma câmara está no clarão da ignição (a vela faísca).
pub fn sparking(world: &World) -> bool {
    world.query::<&Chamber>().iter().any(|c| {
        let phase = c.phase.to_degrees();
        c.cycle.stroke(c.phase) == Stroke::Power && phase < 540.0 + FLASH_DEG
    })
}

/// Cor de uma partícula de gás.
pub fn gas_color(kind: GasKind, flicker: bool) -> Color {
    match kind {
        GasKind::Fresh => GAS_FRESH,
        GasKind::Burning if flicker => GAS_BURNING,
        GasKind::Burning => GAS_HOT,
        GasKind::Spent => GAS_SPENT,
    }
}
