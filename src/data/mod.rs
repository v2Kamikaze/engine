//! Os números dos motores, em arquivos de dados (`data/`) embutidos no binário. De onde vem cada número
//! (fonte, escolha do modelo ou memória não conferida) está em `docs/origem-dos-dados.md`, e um teste exige
//! uma origem para cada um.
//!
//! * `engines`: ordem de ignição e ângulos de cada tipo de motor de pistão.
//! * `rotors`: forma, portas, velas e engrenagens de um rotor.
//! * `tune`: calibração empírica da ECU (eficiência volumétrica, atrito, coletor...).

pub mod engines;
#[cfg(test)]
mod provenance;
pub mod rotors;
pub mod tune;

pub use engines::{EngineTable, FiringEntry};
#[cfg(test)]
pub(crate) use provenance::documented;
pub use rotors::RotorData;
pub use tune::TuneData;

#[cfg(test)]
mod tests;
