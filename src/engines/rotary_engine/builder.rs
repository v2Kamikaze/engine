use super::design::RotaryEngine;
use crate::{
    assembly::{AssemblyLine, BuildError, CylinderSlot, EccentricShaftStation, RotorsStation},
    data::RotorData,
    ecu::firing::{Basis, FiringSpec},
    ecu::{Cycle, RotarySpecs},
};

/// Quanto o eixo fica acima da carcaça, além do raio dela (`R + e`): o rotativo é baixo, e a
/// origem é a de um virabrequim embaixo de um motor de pistão.
const SHAFT_CLEARANCE: f32 = 30.0;
/// Placa intermediária entre dois rotores, somada à largura do rotor.
const PLATE: f32 = 30.0;

/// As medidas do 13B de `rotors` rotores (as dos parâmetros padrão).
fn default_specs(rotors: usize) -> RotarySpecs {
    RotarySpecs {
        rotors,
        r: RotaryEngine::RADIUS.default as f32,
        e: RotaryEngine::ECCENTRICITY.default as f32,
        width: RotaryEngine::WIDTH.default as f32,
        compression: RotaryEngine::COMPRESSION.real(RotaryEngine::COMPRESSION.default),
        boost_kpa: 0.0,
        sc_kpa: 0.0,
    }
}

/// Monta um rotativo padrão (13B) de `rotors` rotores: `rotary_engine(2)`.
pub fn rotary_engine(rotors: usize) -> Result<AssemblyLine, BuildError> {
    rotary_engine_from(default_specs(rotors))
}

/// Monta um rotativo com as medidas de `specs`.
pub fn rotary_engine_from(specs: RotarySpecs) -> Result<AssemblyLine, BuildError> {
    let rotors = specs.rotors;
    RotaryEngine::ROTORS.check("rotary", rotors as i32)?;
    let shape = RotorData::mazda_13b()?
        .shape
        .with_dimensions(specs.r, specs.e, specs.width);
    // cada rotor tem 3 câmaras (a planta); câmara `f` do rotor `r` é a posição `3r + f`
    let slots = (0..rotors)
        .flat_map(|r| (0..3).map(move |_| CylinderSlot::new(r, 0, 90.0)))
        .collect();
    // as excêntricas ficam igualmente espaçadas no eixo; as 3 câmaras de um rotor estão a 0, 1 e
    // 2 voltas do eixo uma da outra no ciclo de 1080°
    let phases: Vec<f64> = (0..rotors)
        .map(|r| 360.0 * r as f64 / rotors as f64)
        .collect();
    let turns: Vec<usize> = (0..rotors).flat_map(|_| 0..3).collect();
    AssemblyLine::builder(format!("rotary {rotors}-rotor"))
        .cycle(Cycle::Rotary)
        .units("rotor", rotors)
        .slots(slots)
        .firing(FiringSpec::crank(phases, turns, Basis::Model))
        .rotary(specs)
        .bottom_end(EccentricShaftStation::new(
            specs.r + specs.e + SHAFT_CLEARANCE,
        ))
        .bottom_end(RotorsStation::new(shape, specs.width + PLATE))
        .build()
}
