//! Os motores. Cada tipo mora na própria pasta e leva **tudo** dele: parâmetros, *builder*, planta
//! dos cilindros, regra de ignição, peças exclusivas e testes.
//!
//! ```text
//! engines/
//!   catalog.rs       `registry()`: a lista de motores
//!   common.rs        parâmetros e geometria que os motores alternativos compartilham
//!   line_engine/     em linha (inclui o monocilíndrico)
//!   rotary_engine/   rotativo (Wankel): estações e componentes próprios
//!   v_engine/        V
//!   vr_engine/       VR, com o cabeçote compartilhado
//!   w_engine/        W = dois blocos VR (reaproveita a planta e o cabeçote do VR)
//! ```
//!
//! Para um motor novo: crie a pasta, implemente [`assembly::EngineDesign`] e registre em
//! [`registry`]. Nenhum outro motor muda. Um rotativo, por exemplo, não usaria
//! `CrankshaftStation` nem `Direct2ValveHead`: teria as próprias estações e peças.
//!
//! Os cilindros são numerados na ordem em que a planta de cada motor os lista. Só a geometria dos
//! blocos VR/W foi conferida em fontes (ver `docs/levantamento-motores.md`).

mod catalog;
mod common;
mod line_engine;
mod rotary_engine;
mod v_engine;
mod vr_engine;
mod w_engine;

pub use catalog::registry;
pub use line_engine::{line_engine, LineEngine};
pub use rotary_engine::{rotary_engine, RotaryEngine};
pub use v_engine::{v_engine, VEngine};
pub use vr_engine::{vr_engine, SharedVrHead, VrEngine};
pub use w_engine::{w_engine, WEngine};

#[cfg(test)]
mod gas_tests;
#[cfg(test)]
mod tests;
