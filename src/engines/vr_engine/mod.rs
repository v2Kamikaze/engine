//! Motor **VR**: um bloco estreito em que os cilindros se alternam em duas colunas a 15° uma da
//! outra, sob **um cabeçote só** ([`SharedVrHead`], exclusivo do VR e do W).
//!
//! No cabeçote compartilhado um comando serve à admissão das duas colunas e outro ao escape, por
//! balancins (segundo as fontes consultadas; os detalhes divergem entre elas). Cada cilindro tem o
//! seu moente, como num em linha.
//!
//! Ignição: moentes próprios e disparo uniforme (120° no VR6, 144° no VR5); ver `firing_spec`.
//!
//! [`VrEngine::block_slots`] e [`BLOCK_PIN_SPACING`] são reaproveitados pelo W, que é feito de dois blocos VR.

mod shared_head;
mod builder;
mod design;
#[cfg(test)]
mod tests;

pub use shared_head::SharedVrHead;
pub use builder::vr_engine;
pub use design::VrEngine;

pub use design::BLOCK_PIN_SPACING;
