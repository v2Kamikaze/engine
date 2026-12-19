//! Tabela de ignição de um tipo de motor de pistão (`data/engines/*.toml`).

use crate::{
    assembly::BuildError,
    ecu::firing::{Basis, FiringSpec},
};
use serde::Deserialize;

const LINE: &str = include_str!("../../data/engines/line.toml");
const V: &str = include_str!("../../data/engines/v.toml");
const VR: &str = include_str!("../../data/engines/vr.toml");
const W: &str = include_str!("../../data/engines/w.toml");

/// A declaração de ignição de uma contagem de cilindros. Tem `order` (ordem publicada, disparos
/// uniformes) ou `pin_phases_deg` com `turns` (o virabrequim dado).
#[derive(Debug, Deserialize)]
pub struct FiringEntry {
    pub cylinders: usize,
    pub order: Option<Vec<usize>>,
    pub pin_phases_deg: Option<Vec<f64>>,
    pub turns: Option<Vec<usize>>,
    pub basis: Basis,
    /// De onde vem (texto livre; começa com `model:` quando é escolha do modelo).
    pub source: String,
    /// Sobrepõe o `angle_deg` da tabela, para esta contagem.
    pub angle_deg: Option<f32>,
}

#[derive(Debug, Deserialize)]
pub struct EngineTable {
    pub name: String,
    /// Ângulo característico do tipo (entre bancadas, colunas ou blocos), em graus.
    pub angle_deg: Option<f32>,
    pub firing: Vec<FiringEntry>,
}

impl EngineTable {
    pub fn parse(text: &str) -> Result<Self, BuildError> {
        toml::from_str(text).map_err(|e| BuildError::Data(e.to_string()))
    }

    pub fn line() -> Result<Self, BuildError> {
        Self::parse(LINE)
    }

    pub fn v() -> Result<Self, BuildError> {
        Self::parse(V)
    }

    pub fn vr() -> Result<Self, BuildError> {
        Self::parse(VR)
    }

    pub fn w() -> Result<Self, BuildError> {
        Self::parse(W)
    }

    pub fn entry(&self, cylinders: usize) -> Result<&FiringEntry, BuildError> {
        self.firing
            .iter()
            .find(|e| e.cylinders == cylinders)
            .ok_or_else(|| {
                BuildError::Data(format!("{}: no data for {cylinders} cylinders", self.name))
            })
    }

    /// A ignição declarada para `cylinders`.
    pub fn firing_spec(&self, cylinders: usize) -> Result<FiringSpec, BuildError> {
        let e = self.entry(cylinders)?;
        match (&e.order, &e.pin_phases_deg, &e.turns) {
            (Some(order), None, None) => Ok(FiringSpec::order(order.clone(), e.basis)),
            (None, Some(phases), Some(turns)) => {
                Ok(FiringSpec::crank(phases.clone(), turns.clone(), e.basis))
            }
            _ => Err(BuildError::Data(format!(
                "{}, {cylinders} cylinders: use either `order` or `pin_phases_deg` with `turns`",
                self.name
            ))),
        }
    }

    /// O ângulo do tipo, igual para todas as contagens (a entrada não o sobrepõe).
    pub fn type_angle_deg(&self) -> Result<f32, BuildError> {
        self.angle_deg
            .ok_or_else(|| BuildError::Data(format!("{}: no angle_deg", self.name)))
    }

    /// O ângulo para `cylinders`: o da contagem, se tiver, senão o do tipo.
    pub fn angle_deg(&self, cylinders: usize) -> Result<f32, BuildError> {
        let e = self.entry(cylinders)?;
        e.angle_deg
            .or(self.angle_deg)
            .ok_or_else(|| BuildError::Data(format!("{}: no angle_deg", self.name)))
    }
}
