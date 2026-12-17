//! Ciclo termodinâmico/mecânico do motor. Por enquanto só o de 4 tempos;
//! novos ciclos entram como variantes (e o compilador aponta tudo que precisa tratá-las).

use std::f32::consts::PI;
use std::f64::consts::TAU;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cycle {
    FourStroke,
    /// Câmara do motor rotativo: os mesmos quatro tempos, de 270° de eixo cada, numa volta do rotor.
    Rotary,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stroke {
    Intake,
    Compression,
    Power,
    Exhaust,
}

impl Cycle {
    /// Quantos radianos de virabrequim dura um ciclo completo.
    pub fn period(self) -> f64 {
        match self {
            Cycle::FourStroke => 2.0 * TAU,
            Cycle::Rotary => 3.0 * TAU,
        }
    }

    /// Fase do ciclo, em graus, em que o cilindro dispara (começo do tempo de expansão).
    pub fn fire_phase_deg(self) -> f64 {
        match self {
            Cycle::FourStroke => 360.0,
            Cycle::Rotary => 540.0,
        }
    }

    /// Voltas do comando de válvulas por volta do virabrequim.
    pub fn cam_ratio(self) -> f64 {
        match self {
            Cycle::FourStroke => 0.5,
            Cycle::Rotary => 0.0,
        }
    }

    /// Tempo atual a partir da fase (0 = PMS no início da admissão).
    pub fn stroke(self, phase: f32) -> Stroke {
        match self {
            Cycle::FourStroke => match (phase / PI) as usize {
                0 => Stroke::Intake,
                1 => Stroke::Compression,
                2 => Stroke::Power,
                _ => Stroke::Exhaust,
            },
            Cycle::Rotary => match (phase / (1.5 * PI)) as usize {
                0 => Stroke::Intake,
                1 => Stroke::Compression,
                2 => Stroke::Power,
                _ => Stroke::Exhaust,
            },
        }
    }
}
