//! Peças do motor. Cada uma tem uma `struct` de especificação (dados que a descrevem)
//! e um `spawn` que cria as entidades no mundo. Peças só se conhecem por `Entity`,
//! então qualquer combinação compatível pode ser encaixada (ver `assembly.rs`).
//!
//! `standard` reúne as medidas e peças comuns que os contextos de `layouts/` reaproveitam.

pub mod block;
pub mod crank;
pub mod cylinder;
pub mod head;
pub mod piston;
pub mod standard;
