use super::rotary_engine;
use crate::assembly::{AssemblyLine, BuildError, Domain, EngineDesign, ParamSpec, Params};

/// O tipo de motor, para o registro.
pub struct RotaryEngine;

impl RotaryEngine {
    /// Quantos rotores: 2 é o 13B (medidas e disparo conferidos); 3 é o 20B (de memória: não
    /// conferi a fonte nesta sessão, mas o disparo segue a mesma regra).
    pub const ROTORS: ParamSpec = ParamSpec { key: "rotors", label: "rotors", unit: "", domain: Domain::Values(&[2, 3]), default: 2 };
}

impl EngineDesign for RotaryEngine {
    fn id(&self) -> &'static str {
        "rotary"
    }
    fn label(&self) -> &'static str {
        "Rotary"
    }
    fn describe(&self) -> &'static str {
        "Wankel: a triangular rotor on an eccentric shaft. Each rotor fires once per shaft turn."
    }
    fn params(&self) -> Vec<ParamSpec> {
        vec![Self::ROTORS]
    }
    fn build(&self, params: &Params) -> Result<AssemblyLine, BuildError> {
        rotary_engine(params.get("rotors") as usize)
    }
}
