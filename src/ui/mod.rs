//! Interface 2D sobre a simulação, sem regra de motor. Tudo fica na mesma tela: o motor roda ao
//! fundo e muda na hora conforme o configurador.
//!
//! * `widgets`: caixas, botões e texto reutilizáveis.
//! * `configurator`: painel para escolher o tipo de motor e o número de cilindros, com a ignição
//!   resultante e a linha do tempo dos disparos.
//! * `hud`: título do motor, controles, legenda e RPM.
//!
//! Os textos são só ASCII porque a fonte padrão do raylib não tem acentos.

pub mod configurator;
pub mod hud;
pub mod widgets;

use raylib::prelude::*;

/// O ponteiro está sobre algum painel? Usado para o mouse não girar a câmera ao clicar na interface.
pub fn over_ui(p: Vector2) -> bool {
    configurator::rects().into_iter().chain(hud::rects()).any(|r| widgets::contains(r, p))
}
