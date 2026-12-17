//! Interface 2D sobre a simulação, sem regra de motor. Tudo fica na mesma tela: o motor roda ao
//! fundo e muda na hora conforme o configurador.
//!
//! * `widgets`: caixas, botões e texto reutilizáveis.
//! * `configurator`: painel para escolher o tipo de motor e o número de cilindros, com a ignição
//!   resultante e a linha do tempo dos disparos.
//! * `layout`: posição de cada painel, calculada do tamanho da janela (a interface é responsiva).
//! * `hud`: título do motor, controles, legenda e RPM.
//!
//! Os textos são só ASCII porque a fonte padrão do raylib não tem acentos.

pub mod configurator;
mod hit;
pub mod hud;
pub mod layout;
pub mod widgets;

pub use hit::over_ui;
pub use layout::{Layout, MIN_WINDOW};
