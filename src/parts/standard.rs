//! Peças e medidas **padrão**, compartilhadas por todos os contextos de motor.
//!
//! Servem para os motores do catálogo serem comparáveis lado a lado (mesmo curso, biela, diâmetro
//! e folga). Um contexto só define o que é dele (quantos cilindros, em que ângulo, quais moentes);
//! o virabrequim e o cilindro comuns vêm daqui. Para um motor com outras medidas, monte as
//! `*Spec` de `parts/` direto, sem passar por este módulo.

use super::{
    crank::{CrankSpec, CrankcaseSpec},
    cylinder::CylinderSpec,
};

/// Raio da manivela (meio curso).
pub const THROW: f32 = 38.0;
/// Comprimento da biela.
pub const ROD: f32 = 130.0;
/// Diâmetro do cilindro.
pub const BORE: f32 = 78.0;
/// Folga entre o pistão no PMS e o plano do cabeçote.
pub const CLEARANCE: f32 = 26.0;
/// Distância entre moentes ao longo do eixo (vista isométrica).
pub const PIN_SPACING: f32 = 100.0;

/// Virabrequim com `pin_count` moentes; `disc` desenha discos e cárter.
pub fn crank(pin_count: usize, disc: bool, pin_spacing: f32) -> CrankSpec {
    CrankSpec {
        throw_radius: THROW,
        pin_count,
        disc_radius: disc.then_some(62.0),
        pin_spacing,
        case: disc.then_some(CrankcaseSpec { radius: 80.0, wall: 12.0 }),
    }
}

/// Cilindro padrão inclinado `angle_deg` da vertical.
pub fn cylinder(angle_deg: f32) -> CylinderSpec {
    CylinderSpec::new(angle_deg, BORE, THROW, ROD, CLEARANCE)
}
