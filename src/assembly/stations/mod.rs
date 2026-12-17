//! As estações da esteira. Cada uma recebe, na construção, a peça (ou a especificação) que vai
//! montar: é assim que cada motor usa as peças dele.

mod blocks;
mod crankshaft;
mod cylinders;
mod head;
mod pistons;

pub use blocks::BlocksStation;
pub use crankshaft::CrankshaftStation;
pub use cylinders::CylindersStation;
pub use head::HeadStation;
pub use pistons::PistonsStation;
