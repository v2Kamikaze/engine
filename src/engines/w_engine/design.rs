use super::w_engine;
use crate::{
    assembly::{AssemblyLine, BuildError, EngineDesign, ParamSpec, Params},
    data::EngineTable,
    engines::common::{Reciprocating, cylinders_param, reciprocating_args, reciprocating_params},
};

/// O tipo de motor, para o registro.
pub struct WEngine;

impl Reciprocating for WEngine {
    /// Os W que existiram nas fontes consultadas: W8 (2 x VR4), W12 (2 x VR6) e W16 (2 x VR8).
    const CYLINDERS: ParamSpec = cylinders_param(&[8, 12, 16], 12);

    /// Ignição de cada W: uniforme, com a ordem escolhida pelo modelo (ver `data/engines/w.toml`).
    fn table() -> Result<EngineTable, BuildError> {
        EngineTable::w()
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
