//! Visualização, sem regra de motor: lê os componentes do `World` e desenha.
//!
//! * `iso`: vista isométrica com câmera orbital, sobre uma malha 3D própria.
//! * `palette`: cores compartilhadas.
//! * `gauge`: medidor de RPM.
//! * `combustion`: cores da combustão do rotativo.

pub mod combustion;
pub mod gauge;
pub mod iso;
pub mod palette;
