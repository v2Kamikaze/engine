//! Peças reaproveitáveis. Cada uma tem uma `struct` de especificação (dados que a descrevem)
//! e um `spawn` que cria as entidades no mundo. Peças só se conhecem por `Entity`, então qualquer
//! combinação compatível pode ser encaixada pelas estações de `assembly/`.
//!
//! Só entra aqui o que mais de um motor usa. Uma peça exclusiva de um motor (como o cabeçote
//! compartilhado do VR/W) mora no módulo desse motor, em `engines/`.
//!
//! Tudo é reexportado: `use crate::parts::{Geometry, Direct2ValveHead}`.

mod block;
mod crank;
mod cylinder;
mod geometry;
mod head;
mod piston;

pub use block::BlockSpec;
pub use crank::{CrankSpec, CrankcaseSpec};
pub use cylinder::CylinderSpec;
pub use geometry::{Geometry, PIN_SPACING};
pub use head::{spawn_camshaft, Direct2ValveHead, HeadPart, ValveTiming, Valvetrain};
pub use piston::PistonSpec;
