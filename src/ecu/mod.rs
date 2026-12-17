//! ECU: tudo o que uma central eletrônica de carro calcula, separado da física e do desenho.
//! Não depende de raylib nem de hecs: entra ângulo e RPM, sai decisão.
//!
//! * `firing`: ordem e intervalos de ignição (o plano de ignição de cada motor).
//! * `cycle`: em que tempo do ciclo (admissão, compressão, expansão, escape) está cada câmara.
//! * `ignition`: quando a vela faísca.
//! * `revs`: RPM: marcha lenta, corte na linha vermelha e a escala de RPM da animação.
//!
//! Não modelados: injeção de combustível, mistura, sensores (lambda, MAP), controle de detonação.

pub mod cycle;
pub mod firing;
pub mod ignition;
pub mod revs;

pub use cycle::{Cycle, Stroke};
pub use revs::Revs;
