use super::design::RotaryEngine;
use crate::{
    assembly::{AssemblyLine, BuildError, CylinderSlot, EccentricShaftStation, RotorsStation},
    data::RotorData,
    ecu::Cycle,
    ecu::firing::{Basis, FiringSpec},
};

/// O eixo sobe tanto em relação à origem da janela: o rotativo é baixo, e a origem é a de um
/// virabrequim embaixo de um motor de pistão.
const SHAFT_RISE: f32 = 150.0;
/// Distância entre rotores ao longo do eixo (a largura do rotor mais a placa intermediária).
const ROTOR_SPACING: f32 = 110.0;

/// Monta um rotativo de `rotors` rotores: `rotary_engine(2)`.
pub fn rotary_engine(rotors: usize) -> Result<AssemblyLine, BuildError> {
    RotaryEngine::ROTORS.check("rotary", rotors as i32)?;
    let shape = RotorData::mazda_13b()?.shape;
    // cada rotor tem 3 câmaras (a planta); câmara `f` do rotor `r` é a posição `3r + f`
    let slots = (0..rotors).flat_map(|r| (0..3).map(move |_| CylinderSlot::new(r, 0, 90.0))).collect();
    // as excêntricas ficam igualmente espaçadas no eixo; as 3 câmaras de um rotor estão a 0, 1 e
    // 2 voltas do eixo uma da outra no ciclo de 1080°
    let phases: Vec<f64> = (0..rotors).map(|r| 360.0 * r as f64 / rotors as f64).collect();
    let turns: Vec<usize> = (0..rotors).flat_map(|_| 0..3).collect();
    AssemblyLine::builder(format!("rotary {rotors}-rotor"))
        .cycle(Cycle::Rotary)
        .units("rotor", rotors)
        .slots(slots)
        .firing(FiringSpec::crank(phases, turns, Basis::Model))
        .bottom_end(EccentricShaftStation::new(SHAFT_RISE))
        .bottom_end(RotorsStation::new(shape, ROTOR_SPACING))
        .build()
}
