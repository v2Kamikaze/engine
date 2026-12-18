//! Dados de um rotor (`data/rotors/*.toml`): a forma, as portas, as velas e as engrenagens.

use crate::{assembly::BuildError, ecs::RotorShape};
use serde::Deserialize;

const MAZDA_13B: &str = include_str!("../../data/rotors/mazda_13b.toml");

#[derive(Debug, Deserialize)]
pub struct RotorData {
    pub name: String,
    pub shape: RotorShape,
}

impl RotorData {
    pub fn parse(text: &str) -> Result<Self, BuildError> {
        toml::from_str(text).map_err(|e| BuildError::Data(e.to_string()))
    }

    pub fn mazda_13b() -> Result<Self, BuildError> {
        Self::parse(MAZDA_13B)
    }
}
