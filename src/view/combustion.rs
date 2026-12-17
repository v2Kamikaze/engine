//! Cores da combustão do rotativo (câmara, clarão da ignição, gás), usadas pela vista 3D.

use super::palette::{GAS_BURNING, GAS_FRESH, GAS_SPENT};
use crate::{ecs::*, ecu::ignition};
use hecs::World;
use raylib::prelude::*;

const CHAMBER: Color = Color::new(8, 18, 22, 255);
const FLASH: Color = Color::new(255, 245, 170, 255);
const GAS_HOT: Color = Color::new(255, 240, 150, 255);

/// Fundo da câmara: escuro como o interior de um cilindro; quem mostra o tempo do ciclo é o gás.
/// Só o clarão da ignição pinta a câmara.
pub fn chamber_color(chamber: &Chamber) -> Color {
    let spark = ignition::spark(chamber.cycle, chamber.phase);
    if spark > 0.0 {
        // o clarão enfraquece até o fim do intervalo
        let k = 0.3 + 0.6 * spark;
        Color::new((FLASH.r as f32 * k) as u8, (FLASH.g as f32 * k) as u8, (FLASH.b as f32 * k) as u8, 255)
    } else {
        CHAMBER
    }
}

/// Alguma câmara está no clarão da ignição (a vela faísca).
pub fn sparking(world: &World) -> bool {
    world.query::<&Chamber>().iter().any(|c| ignition::spark(c.cycle, c.phase) > 0.0)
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
