//! Cabeçotes. [`Valvetrain`] é o mecanismo comum (válvulas, comandos, lóbulos); cada tipo de
//! cabeçote decide **onde** monta esse mecanismo, e implementa [`HeadPart`].
//!
//! * [`Direct2ValveHead`]: cabeçote individual, cames direto sobre as válvulas (em linha e V).
//! * O cabeçote compartilhado do VR/W é exclusivo deles e mora em `engines/vr_engine`.

mod direct_2v;
mod head_part;
mod valvetrain;

pub use direct_2v::Direct2ValveHead;
pub use head_part::HeadPart;
pub use valvetrain::{spawn_camshaft, ValveTiming, Valvetrain};
