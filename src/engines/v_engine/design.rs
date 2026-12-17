use super::v_engine;
use crate::{
    engines::common::{cylinders_param, reciprocating_args, reciprocating_params, Reciprocating},
    assembly::{AssemblyLine, BuildError, EngineDesign, ParamSpec, Params},
    ecu::firing::{Basis, FiringSpec},
};

/// Ângulo entre as bancadas: os virabrequins de `firing_spec` são para 90°.
pub(super) const V_ANGLE_DEG: f32 = 90.0;

/// Deslocamento entre bancadas que dividem o mesmo moente: aproximadamente a largura de uma
/// biela, para as duas caberem lado a lado no moente.
pub(super) const BANK_STAGGER: f32 = 14.0;

// Voltas do ciclo (0 ou 1) de cada cilindro, na numeração do motor. Achadas testando todas as
// combinações e ficando com uma que cumpre os intervalos das fontes: V2 tem 2 soluções, V6 tem 2
// (a outra é o espelho) e V8 tem 8. Os testes abaixo conferem os intervalos.
pub(super) const TURNS_V2: [usize; 2] = [0, 1];
pub(super) const TURNS_V6: [usize; 6] = [0, 0, 1, 1, 0, 0];
pub(super) const TURNS_V8: [usize; 8] = [0, 0, 1, 1, 0, 1, 0, 0];

/// O tipo de motor, para o registro.
pub struct VEngine;

impl Reciprocating for VEngine {
    /// Os V com virabrequim documentado nas fontes consultadas (90°): V2, V6 e V8.
    const CYLINDERS: ParamSpec = cylinders_param(&[2, 6, 8], 8);

    /// Virabrequim de cada V a 90°: um moente para cada par de cilindros (um de cada bancada), as fases
    /// dos moentes e a volta do ciclo de cada cilindro (a escolha do comando).
    ///
    /// * V2: um moente só. Dispara a 270° e 450° (Wikipedia, "V-twin").
    /// * V6: três moentes a 120°, compartilhados. Dispara a 90°/150° (Wikipedia, "Firing order").
    /// * V8: virabrequim cross-plane (moentes a 0°, 90°, 270° e 180°). Dispara a cada 90°, com
    ///   180-90-180-270° dentro de cada bancada (Wikipedia, "Crossplane"). As fases dos moentes e a
    ///   ordem exata são do modelo.
    fn firing_spec(cylinders: usize) -> FiringSpec {
        match cylinders {
            2 => FiringSpec::crank([0.0], TURNS_V2, Basis::Reference),
            6 => FiringSpec::crank([0.0, 120.0, 240.0], TURNS_V6, Basis::Reference),
            8 => FiringSpec::crank([0.0, 90.0, 270.0, 180.0], TURNS_V8, Basis::Reference),
            _ => unreachable!("contagem validada em `build`"),
        }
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
