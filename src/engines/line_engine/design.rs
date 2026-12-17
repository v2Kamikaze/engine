use super::line_engine;
use crate::{
    engines::common::{cylinders_param, reciprocating_args, reciprocating_params, Reciprocating},
    assembly::{AssemblyLine, BuildError, EngineDesign, ParamSpec, Params},
    data::EngineTable,
};

/// O tipo de motor, para o registro.
pub struct LineEngine;

impl Reciprocating for LineEngine {
    /// As contagens com ordem de ignição publicada (Wikipedia, "Firing order"): 3, 4, 5 e 6 cilindros,
    /// mais o monocilíndrico e o de 2 cilindros (ver `data/engines/line.toml`).
    const CYLINDERS: ParamSpec = cylinders_param(&[1, 2, 3, 4, 5, 6], 4);

    fn table() -> Result<EngineTable, BuildError> {
        EngineTable::line()
    }
}

impl EngineDesign for LineEngine {
    fn id(&self) -> &'static str {
        "line"
    }
    fn label(&self) -> &'static str {
        "Inline"
    }
    fn describe(&self) -> &'static str {
        "Cylinders in one plane, one crankpin each. With 1 cylinder it is the single. Firing can always be even."
    }
    fn params(&self) -> Vec<ParamSpec> {
        reciprocating_params(Self::CYLINDERS)
    }
    fn build(&self, params: &Params) -> Result<AssemblyLine, BuildError> {
        let (cylinders, geometry) = reciprocating_args("inline", params)?;
        line_engine(cylinders, geometry)
    }
}
