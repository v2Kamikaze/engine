//! Núcleo ECS: dados (`components`) e sistemas que os transformam (`systems`).
//!
//! Nada aqui sabe de tipos de motor (em linha, V, VR, W...): isso fica em `engines/`. Componentes
//! são só dados; as peças se ligam por `Entity`, então o mesmo sistema serve a qualquer motor.
//!
//! Tudo o que se usa de fora está reexportado aqui: `use crate::ecs::{Frame, Cycle, kinematics}`.

mod components;
mod systems;
#[cfg(test)]
mod tests;
mod wankel;

pub use components::*;
pub use systems::gas;
pub use systems::kinematics::{self, bump};
pub use systems::rng::Rng;
pub use systems::rotary::geometry_angle;
pub use systems::spark;
pub use wankel::{
    CHAMBER_SPAN_DEG, Chamber, GEOMETRY_OFFSET_DEG, Gears, Ports, RotaryGas, RotorPlug, RotorShape,
    WankelRotor,
};
