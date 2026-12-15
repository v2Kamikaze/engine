//! Núcleo ECS: dados (`components`), ciclo, e sistemas que os transformam (`systems`).
//!
//! Nada aqui sabe de tipos de motor (em linha, V, VR, W...): isso fica em `layouts/`. Componentes
//! são só dados; as peças se ligam por `Entity`, então o mesmo sistema serve a qualquer motor.

pub mod components;
pub mod cycle;
pub mod systems;
