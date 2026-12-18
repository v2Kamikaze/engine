//! Motor **rotativo** (Wankel): um rotor triangular gira num eixo excêntrico dentro de uma
//! carcaça em epitrocoide. Cada face do rotor forma uma câmara que faz admissão, compressão,
//! expansão e escape a cada volta do rotor, e o rotor gira 1/3 do eixo; então cada rotor dispara
//! uma vez por volta do eixo, e os rotores ficam defasados de `360° / rotores`.
//!
//! Não usa cilindros, pistões, bielas nem cabeçotes: tem as próprias estações
//! ([`assembly::EccentricShaftStation`] e [`assembly::RotorsStation`]) e componentes
//! ([`ecs::WankelRotor`], [`ecs::Chamber`]).
//!
//! Fontes: Wikipedia ("Wankel engine", "Mazda Wankel engine"): medidas do 13B e disparo por volta
//! do eixo. A defasagem entre rotores (uniforme) e a forma exata da face são do modelo.

mod builder;
mod design;
#[cfg(test)]
mod tests;

pub use builder::{rotary_engine, rotary_engine_from};
pub use design::RotaryEngine;
