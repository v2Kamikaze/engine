//! Motor **em linha**: todos os cilindros no mesmo plano, um moente para cada. Com 1 cilindro é o
//! monocilíndrico.
//!
//! Peças: virabrequim de uma manivela por cilindro, cabeçote individual de 2 válvulas
//! ([`Direct2ValveHead`]). Ignição: cada cilindro tem o seu moente e a ordem é a publicada
//! (`firing_order`); o virabrequim sai dela. No em linha 4, por exemplo, 1-3-4-2 põe o 1 e o 4 na
//! mesma posição de manivela, com 360° de diferença.


mod builder;
mod design;
#[cfg(test)]
mod tests;


pub use builder::line_engine;
pub use design::LineEngine;
