//! Medidas de um motor alternativo (pistão e biela) e as peças comuns derivadas delas.
//!
//! É um *builder*: `Geometry::standard().with_bore(80.0).with_stroke(70.0)`. Os motores do
//! catálogo partem da geometria padrão para serem comparáveis lado a lado. Um motor com outro
//! tipo de mecanismo (rotativo, por exemplo) não usa isto: monta as próprias peças.

use super::{CrankSpec, CrankcaseSpec, CylinderSpec, PistonSpec};
use crate::ecu::PistonSpecs;

/// Distância entre moentes ao longo do eixo (vista isométrica), em um motor em linha.
pub const PIN_SPACING: f32 = 100.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geometry {
    /// Diâmetro do cilindro.
    pub bore: f32,
    /// Raio da manivela (meio curso).
    pub throw_radius: f32,
    /// Comprimento da biela.
    pub rod: f32,
    /// Folga entre o pistão no PMS e o plano do cabeçote.
    pub clearance: f32,
    /// Relação de compressão (termodinâmica: não muda o desenho, só a ECU).
    pub compression: f32,
    /// Pressão de turbo desejada, kPa acima da atmosfera (0 = aspirado).
    pub boost_kpa: f32,
    /// Pressão do supercharger, kPa (0 = sem).
    pub sc_kpa: f32,
}

impl Geometry {
    pub const fn standard() -> Self {
        Self {
            bore: 78.0,
            throw_radius: 38.0,
            rod: 130.0,
            clearance: 26.0,
            compression: 10.0,
            boost_kpa: 0.0,
            sc_kpa: 0.0,
        }
    }

    pub fn with_bore(mut self, bore: f32) -> Self {
        self.bore = bore;
        self
    }

    /// Curso total (o dobro do raio da manivela).
    pub fn with_stroke(mut self, stroke: f32) -> Self {
        self.throw_radius = stroke / 2.0;
        self
    }

    pub fn with_rod(mut self, rod: f32) -> Self {
        self.rod = rod;
        self
    }

    pub fn with_boost(mut self, boost_kpa: f32) -> Self {
        self.boost_kpa = boost_kpa;
        self
    }

    pub fn with_supercharger(mut self, sc_kpa: f32) -> Self {
        self.sc_kpa = sc_kpa;
        self
    }

    pub fn with_compression(mut self, compression: f32) -> Self {
        self.compression = compression;
        self
    }

    /// As medidas que a ECU usa, para `cylinders` cilindros.
    pub fn specs(&self, cylinders: usize) -> PistonSpecs {
        PistonSpecs {
            cylinders,
            bore: self.bore,
            stroke: self.stroke(),
            rod: self.rod,
            compression: self.compression,
            boost_kpa: self.boost_kpa,
            sc_kpa: self.sc_kpa,
        }
    }

    pub fn stroke(&self) -> f32 {
        self.throw_radius * 2.0
    }

    /// Cilindro inclinado `angle_deg` da vertical.
    pub fn cylinder(&self, angle_deg: f32) -> CylinderSpec {
        CylinderSpec::new(
            angle_deg,
            self.bore,
            self.throw_radius,
            self.rod,
            self.clearance,
        )
    }

    /// Virabrequim com discos e cárter (`disc`) ou eixo invisível.
    pub fn crank(&self, disc: bool, pin_spacing: f32) -> CrankSpec {
        CrankSpec {
            throw_radius: self.throw_radius,
            disc_radius: disc.then_some(62.0),
            pin_spacing,
            case: disc.then_some(CrankcaseSpec {
                radius: 80.0,
                wall: 12.0,
            }),
        }
    }

    pub fn piston(&self) -> PistonSpec {
        PistonSpec {
            rod_length: self.rod,
        }
    }
}

impl Default for Geometry {
    fn default() -> Self {
        Self::standard()
    }
}
