//! Som dos motores, sintetizado a partir da ignição e do RPM **real** (não o da animação).
//!
//! * `synth`: a síntese, sem raylib (testável): pulsos de escapamento nos instantes do plano de ignição.
//! * `output`: a saída de som do raylib.

pub mod output;
pub mod synth;

pub use output::EngineSound;
pub use synth::{EngineSynth, Timbre, SAMPLE_RATE};

#[cfg(test)]
mod tests;
