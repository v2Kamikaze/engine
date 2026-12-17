//! Núcleo ECS: dados (`components`), ciclo, e sistemas que os transformam (`systems`).
//!
//! Nada aqui sabe de tipos de motor (em linha, V, VR, W...): isso fica em `engines/`. Componentes
//! são só dados; as peças se ligam por `Entity`, então o mesmo sistema serve a qualquer motor.
//!
//! Tudo o que se usa de fora está reexportado aqui: `use crate::ecs::{Frame, Cycle, kinematics}`.

mod components;
mod cycle;
mod systems;
mod wankel;

pub use components::*;
pub use cycle::{Cycle, Stroke};
pub use systems::kinematics::{self, bump};
pub use systems::particles::{self, Rng};
pub use systems::rotary::geometry_angle;
pub use systems::rotary_gas;
pub use wankel::{
    Chamber, RotaryGas, RotorShape, WankelRotor, CHAMBER_SPAN_DEG, EXHAUST_PORT_DEG, FIXED_GEAR_R, FIXED_GEAR_TEETH, GEOMETRY_OFFSET_DEG,
    INTAKE_PORT_DEG, PLUG_DEGS, ROTOR_GEAR_R, ROTOR_GEAR_TEETH, SPARK_DEG,
};
