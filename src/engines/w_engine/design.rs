use super::w_engine;
use crate::{
    engines::common::{cylinders_param, reciprocating_args, reciprocating_params, Reciprocating},
    assembly::{AssemblyLine, BuildError, EngineDesign, ParamSpec, Params},
    ecu::firing::{Basis, FiringSpec},
};

/// O tipo de motor, para o registro.
pub struct WEngine;

impl Reciprocating for WEngine {
    /// Os W que existiram nas fontes consultadas: W8 (2 x VR4), W12 (2 x VR6) e W16 (2 x VR8).
    const CYLINDERS: ParamSpec = cylinders_param(&[8, 12, 16], 12);

    /// Ignição de cada W: uniforme, com a ordem escolhida pelo modelo. As fontes consultadas dizem que
    /// os moentes são divididos ou deslocados para uniformizar a ignição, mas não dão a ordem nem o
    /// ângulo. A divisão que sai daqui (até 18° entre os dois cilindros de um moente no W8, 12° no W12, nenhuma
    /// no W16) não foi conferida.
    fn firing_spec(cylinders: usize) -> FiringSpec {
        match cylinders {
            8 => FiringSpec::order([0, 4, 1, 5, 2, 6, 3, 7], Basis::Model),
            12 => FiringSpec::order([0, 6, 1, 7, 2, 8, 3, 9, 4, 10, 5, 11], Basis::Model),
            16 => FiringSpec::order([0, 1, 8, 9, 2, 3, 10, 11, 4, 5, 12, 13, 6, 7, 14, 15], Basis::Model),
            _ => unreachable!("contagem validada em `build`"),
        }
    }
}

impl WEngine {
    /// Ângulo entre os dois blocos VR: 72° no W8 e no W12, 90° no W16 (Wikipedia: W8, W12 e W16).
    pub(super) fn block_angle_deg(cylinders: usize) -> f32 {
        if cylinders == 16 { 90.0 } else { 72.0 }
    }
}

impl EngineDesign for WEngine {
    fn id(&self) -> &'static str {
        "w"
    }
    fn label(&self) -> &'static str {
        "W"
    }
    fn describe(&self) -> &'static str {
        "Two VR blocks in a 72 degree V on one crankshaft. Even cylinder total."
    }
    fn params(&self) -> Vec<ParamSpec> {
        reciprocating_params(Self::CYLINDERS)
    }
    fn build(&self, params: &Params) -> Result<AssemblyLine, BuildError> {
        let (cylinders, geometry) = reciprocating_args("W", params)?;
        w_engine(cylinders, geometry)
    }
}
