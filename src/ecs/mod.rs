//! Núcleo ECS: dados (`components`), ciclo, e sistemas que os transformam (`systems`).
//!
//! Nada aqui sabe de tipos de motor (em linha, V, VR, W...): isso fica em `engines/`. Componentes
//! são só dados; as peças se ligam por `Entity`, então o mesmo sistema serve a qualquer motor.
//!
//! Tudo o que se usa de fora está reexportado aqui: `use crate::ecs::{Frame, Cycle, kinematics}`.

mod components;
mod cycle;
mod systems;

pub use components::*;
pub use cycle::{Cycle, Stroke};
pub use systems::kinematics::{self, bump};
pub use systems::particles::{self, Rng};
