//! Calibração da ECU (`data/ecu/tune.toml`) e a proveniência de cada número.

use crate::{assembly::BuildError, ecu::tune::Tune};
use serde::Deserialize;
use std::collections::BTreeMap;

const TUNE: &str = include_str!("../../data/ecu/tune.toml");

#[derive(Debug, Deserialize)]
pub struct TuneData {
    #[serde(flatten)]
    pub tune: Tune,
    /// Para cada número (como `piston.ve_peak`): `source: ...`, `model: ...` ou `memory: ...`.
    pub provenance: BTreeMap<String, String>,
}

impl TuneData {
    pub fn parse(text: &str) -> Result<Self, BuildError> {
        toml::from_str(text).map_err(|e| BuildError::Data(e.to_string()))
    }

    pub fn standard() -> Result<Self, BuildError> {
        Self::parse(TUNE)
    }
}
