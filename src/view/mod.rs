//! Visualização, sem regra de motor: lê os componentes do `World` e desenha.
//!
//! * `flat`: vista 2D em pixel art (também define a paleta e a escala de pixel).
//! * `iso`: vista isométrica com câmera orbital, sobre uma malha 3D própria.

pub mod flat;
pub mod iso;
pub mod rotary;
