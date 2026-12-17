use super::vr_engine;
use crate::{
    engines::common::{cylinders_param, reciprocating_args, reciprocating_params, Reciprocating},
    assembly::{AssemblyLine, BuildError, CylinderSlot, EngineDesign, ParamSpec, Params},
    ecu::firing::{Basis, FiringSpec},
};

/// Ângulo entre as duas colunas de um bloco VR.
pub const COLUMN_ANGLE: f32 = 15.0;
/// Distância entre moentes ao longo do eixo. Menor que num em linha: os cilindros se alternam
/// em duas colunas, então cabem mais juntos.
pub const BLOCK_PIN_SPACING: f32 = 76.0;

/// O tipo de motor, para o registro.
pub struct VrEngine;

impl Reciprocating for VrEngine {
    /// Os VR que existiram nas fontes consultadas: VR5 e VR6 (Volkswagen).
    const CYLINDERS: ParamSpec = cylinders_param(&[5, 6], 6);

    /// Ignição de cada VR. O VR6 usa a ordem publicada (1-5-3-6-2-4, intervalo de 120°); a página não
    /// diz como os cilindros são numerados, então a numeração aqui (alternando as colunas) é nossa e
    /// a ordem não foi conferida contra ela. O VR5 não tem ordem nas fontes: é escolha do modelo.
    fn firing_spec(cylinders: usize) -> FiringSpec {
        match cylinders {
            6 => FiringSpec::order([0, 4, 2, 5, 1, 3], Basis::Reference),
            5 => FiringSpec::order([0, 1, 3, 4, 2], Basis::Model),
            _ => unreachable!("contagem validada em `build`"),
        }
    }
}

impl VrEngine {
    /// A planta de um bloco VR de `cylinders` cilindros, com o centro do bloco inclinado `center_deg`
    /// da vertical. O cilindro `k` usa o moente `k` e a coluna `k % 2`; `bank` identifica o bloco (os
    /// cilindros dele dividem os comandos de válvulas).
    pub fn block_slots(center_deg: f32, bank: usize, cylinders: usize) -> Vec<CylinderSlot> {
        (0..cylinders)
            .map(|k| {
                let offset = if k % 2 == 0 { -COLUMN_ANGLE / 2.0 } else { COLUMN_ANGLE / 2.0 };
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
