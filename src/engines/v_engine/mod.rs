//! Motor em **V**: duas bancadas inclinadas, cada moente recebe um cilindro de cada bancada.
//!
//! Para as duas bielas caberem lado a lado no mesmo moente, as bancadas ficam deslocadas
//! `BANK_STAGGER` ao longo do eixo do virabrequim (é por isso que os cabeçotes de um V não ficam
//! alinhados; a alternativa real, biela em garfo, não está modelada). Cabeçote: o individual de
//! 2 válvulas, como no em linha.
//!
//! Ignição: o virabrequim de cada V é declarado em `firing_spec`, com moentes compartilhados e sem
//! dividir. Por isso o V2 e o V6 a 90° disparam de forma irregular (270°/450° e 90°/150°), como os
//! motores reais descritos nas fontes.


mod builder;
mod design;
#[cfg(test)]
mod tests;


pub use builder::v_engine;
pub use design::VEngine;
