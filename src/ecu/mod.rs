//! ECU: tudo o que uma central eletrônica de carro calcula, separado da física e do desenho.
//! Não depende de raylib nem de hecs: entra ângulo e RPM, sai decisão.
//!
//! * `firing`: ordem e intervalos de ignição (o plano de ignição de cada motor).
//! * `cycle`: em que tempo do ciclo (admissão, compressão, expansão, escape) está cada câmara.
//! * `ignition`: quando a vela faísca.
//! * `specs`: cilindrada, volume da câmara, relação de compressão e velocidade do pistão, a partir das medidas.
//! * `tune`: a calibração empírica (eficiência volumétrica, atrito, coletor), de `data/ecu/tune.toml`.
//! * `throttle`: a borboleta.
//! * `performance`: pressão do coletor, vazão de ar, mistura, torque e potência.
//! * `revs`: RPM: marcha lenta, corte na linha vermelha e a escala de RPM da animação.
//!
//! Não modelados: avanço de ignição, detonação, turbo, sensores de verdade.

pub mod cycle;
pub mod firing;
pub mod ignition;
pub mod performance;
pub mod revs;
pub mod specs;
pub mod throttle;
pub mod tune;

pub use cycle::{Cycle, Stroke};
pub use performance::{curve, operating_point, peaks, Operating};
pub use revs::Revs;
pub use specs::{PistonSpecs, RotarySpecs, Specs};
pub use throttle::Throttle;
pub use tune::Tune;
