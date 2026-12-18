//! Núcleo ECS: dados (`components`) e sistemas que os transformam (`systems`).
//!
//! Nada aqui sabe de tipos de motor (em linha, V, VR, W...): isso fica em `engines/`. Componentes
//! são só dados; as peças se ligam por `Entity`, então o mesmo sistema serve a qualquer motor.
//!
//! Tudo o que se usa de fora está reexportado aqui: `use crate::ecs::{Frame, Cycle, kinematics}`.

mod components;
#[cfg(test)]
mod tests;
mod systems;
mod wankel;

pub use components::*;
pub use systems::kinematics::{self, bump};
pub use systems::gas;
pub use systems::spark;
pub use systems::rng::Rng;
pub use systems::rotary::geometry_angle;
pub use wankel::{
    Chamber, Gears, Ports, RotaryGas, RotorPlug, RotorShape, WankelRotor, CHAMBER_SPAN_DEG, GEOMETRY_OFFSET_DEG,
};
