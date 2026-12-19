use super::v_engine;
use crate::{
    assembly::{AssemblyLine, BuildError, EngineDesign, ParamSpec, Params},
    data::EngineTable,
    engines::common::{Reciprocating, cylinders_param, reciprocating_args, reciprocating_params},
};

/// Deslocamento entre bancadas que dividem o mesmo moente: aproximadamente a largura de uma
/// biela, para as duas caberem lado a lado no moente.
pub(super) const BANK_STAGGER: f32 = 14.0;

/// O tipo de motor, para o registro.
pub struct VEngine;

impl Reciprocating for VEngine {
    /// Os V com virabrequim documentado nas fontes consultadas (90°): V2, V6 e V8.
    const CYLINDERS: ParamSpec = cylinders_param(&[2, 6, 8], 8);

    /// Virabrequim de cada V a 90°: um moente para cada par de cilindros (um de cada bancada), as fases
    /// dos moentes e a volta do ciclo de cada cilindro (a escolha do comando). Ver `data/engines/v.toml`.
    fn table() -> Result<EngineTable, BuildError> {
        EngineTable::v()
    }
}

impl EngineDesign for VEngine {
    fn id(&self) -> &'static str {
        "v"
    }
    fn label(&self) -> &'static str {
        "V"
    }
    fn describe(&self) -> &'static str {
        "Two banks in a 90 degree V; each crankpin takes one cylinder from each bank. Firing can be uneven."
    }
    fn params(&self) -> Vec<ParamSpec> {
        reciprocating_params(Self::CYLINDERS)
    }
    fn build(&self, params: &Params) -> Result<AssemblyLine, BuildError> {
        let (cylinders, geometry) = reciprocating_args("V", params)?;
        v_engine(cylinders, geometry)
    }
}
