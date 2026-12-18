//! As estações da esteira. Cada uma recebe, na construção, a peça (ou a especificação) que vai
//! montar: é assim que cada motor usa as peças dele.

mod blocks;
mod crankshaft;
mod cylinders;
mod eccentric_shaft;
mod head;
mod pistons;
mod rotors;
mod supercharger;
mod turbocharger;

pub use blocks::BlocksStation;
pub use crankshaft::CrankshaftStation;
pub use cylinders::CylindersStation;
pub use eccentric_shaft::EccentricShaftStation;
pub use head::HeadStation;
pub use pistons::PistonsStation;
pub use rotors::RotorsStation;
pub use supercharger::SuperchargerStation;
pub use turbocharger::TurbochargerStation;
