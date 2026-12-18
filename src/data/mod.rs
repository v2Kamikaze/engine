//! Os números dos motores, em arquivos de dados (`data/`) embutidos no binário. Cada número diz de
//! onde vem: fonte, escolha do modelo ou memória não conferida.
//!
//! * `engines`: ordem de ignição e ângulos de cada tipo de motor de pistão.
//! * `rotors`: forma, portas, velas e engrenagens de um rotor.
//! * `tune`: calibração empírica da ECU (eficiência volumétrica, atrito, coletor...).

pub mod engines;
pub mod rotors;
pub mod tune;

pub use engines::{EngineTable, FiringEntry};
pub use rotors::RotorData;
pub use tune::TuneData;

#[cfg(test)]
mod tests;
