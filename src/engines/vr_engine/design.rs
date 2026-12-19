use super::vr_engine;
use crate::{
    assembly::{AssemblyLine, BuildError, CylinderSlot, EngineDesign, ParamSpec, Params},
    data::EngineTable,
    engines::common::{Reciprocating, cylinders_param, reciprocating_args, reciprocating_params},
};

/// Distância entre moentes ao longo do eixo. Menor que num em linha: os cilindros se alternam
/// em duas colunas, então cabem mais juntos.
pub const BLOCK_PIN_SPACING: f32 = 76.0;

/// O tipo de motor, para o registro.
pub struct VrEngine;

impl Reciprocating for VrEngine {
    /// Os VR que existiram nas fontes consultadas: VR5 e VR6 (Volkswagen).
    const CYLINDERS: ParamSpec = cylinders_param(&[5, 6], 6);

    /// Ignição de cada VR (ver `data/engines/vr.toml`): o VR6 usa a ordem publicada; o VR5 não tem
    /// ordem nas fontes e é escolha do modelo.
    fn table() -> Result<EngineTable, BuildError> {
        EngineTable::vr()
    }
}

impl VrEngine {
    /// A planta de um bloco VR de `cylinders` cilindros, com o centro do bloco inclinado `center_deg`
    /// da vertical. O cilindro `k` usa o moente `k` e a coluna `k % 2`; `bank` identifica o bloco (os
    /// cilindros dele dividem os comandos de válvulas).
    pub fn block_slots(
        center_deg: f32,
        bank: usize,
        cylinders: usize,
        column_angle_deg: f32,
    ) -> Vec<CylinderSlot> {
        (0..cylinders)
            .map(|k| {
                let offset = if k % 2 == 0 {
                    -column_angle_deg / 2.0
                } else {
                    column_angle_deg / 2.0
                };
                CylinderSlot::new(k, bank, center_deg + offset)
            })
            .collect()
    }
}

impl EngineDesign for VrEngine {
    fn id(&self) -> &'static str {
        "vr"
    }
    fn label(&self) -> &'static str {
        "VR"
    }
    fn describe(&self) -> &'static str {
        "Narrow block with two cylinder columns 15 degrees apart under one shared head."
    }
    fn params(&self) -> Vec<ParamSpec> {
        reciprocating_params(Self::CYLINDERS)
    }
    fn build(&self, params: &Params) -> Result<AssemblyLine, BuildError> {
        let (cylinders, geometry) = reciprocating_args("VR", params)?;
        vr_engine(cylinders, geometry)
    }
}
