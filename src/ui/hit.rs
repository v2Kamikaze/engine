use super::{widgets, Layout};
use raylib::prelude::*;

/// O ponteiro está sobre algum painel? Usado para o mouse não girar a câmera ao clicar na interface.
pub fn over_ui(layout: &Layout, p: Vector2) -> bool {
    layout.panels().into_iter().any(|r| widgets::contains(r, p))
}
