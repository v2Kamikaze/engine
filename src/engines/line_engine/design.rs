use super::line_engine;
use crate::{
    engines::common::{cylinders_param, reciprocating_args, reciprocating_params, Reciprocating},
    assembly::{AssemblyLine, BuildError, EngineDesign, ParamSpec, Params},
    ecu::firing::{Basis, FiringSpec},
};

/// O tipo de motor, para o registro.
pub struct LineEngine;

impl Reciprocating for LineEngine {
    /// As contagens com ordem de ignição publicada (Wikipedia, "Firing order"): 3, 4, 5 e 6 cilindros,
    /// mais o monocilíndrico e o de 2 cilindros. Para o de 2 a página só diz que existem as versões de
    /// disparo uniforme (manivelas a 180°) e irregular; aqui está a uniforme, 1-2 a 360°.
    const CYLINDERS: ParamSpec = cylinders_param(&[1, 2, 3, 4, 5, 6], 4);

    /// Ordem de ignição publicada, com cilindros numerados a partir de 1 da frente para trás.
    fn firing_spec(cylinders: usize) -> FiringSpec {
        let order: &[usize] = match cylinders {
            1 => &[0],
            2 => &[0, 1],
            3 => &[0, 1, 2],
            4 => &[0, 2, 3, 1],
            5 => &[0, 1, 3, 4, 2],
            6 => &[0, 4, 2, 5, 1, 3],
            _ => unreachable!("contagem validada em `build`"),
        };
        FiringSpec::order(order, Basis::Reference)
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
