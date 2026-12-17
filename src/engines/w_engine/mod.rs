//! Motor **W**: dois blocos [VR](super::vr_engine) formando um V de 72° sobre um mesmo virabrequim
//! (W8 = 2 × VR4, W12 = 2 × VR6, como nos motores do grupo Volkswagen, segundo as fontes
//! consultadas). O W só existe a partir do VR: a planta de cada bloco vem de
//! [`vr_engine::block_slots`] e o cabeçote compartilhado é o [`SharedVrHead`] do VR.
//!
//! Ignição: o cilindro `k` de cada bloco divide o moente `k` com o do outro bloco, e o moente é
//! dividido onde a ordem exige (ver `firing_spec`). As fontes dizem que os W reais fazem isso, mas
//! não dão os ângulos.


mod builder;
mod design;
#[cfg(test)]
mod tests;


pub use builder::w_engine;
pub use design::WEngine;
