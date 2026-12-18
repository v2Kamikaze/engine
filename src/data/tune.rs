//! Calibração da ECU (`data/ecu/tune.toml`).

use crate::{assembly::BuildError, ecu::tune::Tune};
use serde::Deserialize;

const TUNE: &str = include_str!("../../data/ecu/tune.toml");

#[derive(Debug, Deserialize)]
pub struct TuneData {
    #[serde(flatten)]
    pub tune: Tune,
}

impl TuneData {
    pub fn parse(text: &str) -> Result<Self, BuildError> {
        toml::from_str(text).map_err(|e| BuildError::Data(e.to_string()))
    }

    pub fn standard() -> Result<Self, BuildError> {
        Self::parse(TUNE)
    }
}
