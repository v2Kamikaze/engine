use super::{configurator, hud, widgets};
use raylib::prelude::*;

/// O ponteiro está sobre algum painel? Usado para o mouse não girar a câmera ao clicar na interface.
pub fn over_ui(p: Vector2) -> bool {
    configurator::rects().into_iter().chain(hud::rects()).any(|r| widgets::contains(r, p))
}
