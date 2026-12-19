//! A **esteira de montagem**: cria um motor como uma entidade independente, peça por peça.
//!
//! ```text
//!   EngineDesign ──build(params)──▶ AssemblyLine ──assemble(world)──▶ entidade Engine
//!   (um por tipo)                   (estações em ordem)               + peças com PartOf
//! ```
//!
//! * Um [`EngineDesign`] é um tipo de motor (em linha, V, VR, W...). Declara os seus parâmetros
//!   ([`ParamSpec`]) e, dados os valores ([`Params`]), monta uma [`AssemblyLine`] com o seu
//!   *builder* tipado.
//! * A [`AssemblyLine`] tem duas seções, na ordem: **parte de baixo** (virabrequim, cilindros,
//!   bloco, pistões) e **parte de cima** (cabeçotes, válvulas, comandos). Cada seção é uma lista de
//!   [`Station`]s; cada estação cria um tipo de peça e declara o que precisa já estar montado
//!   ([`Product`]). A ordem é validada ao construir a linha, não ao rodar.
//! * A ignição (fases dos moentes e voltas do ciclo) é calculada uma vez por linha, com a
//!   `FiringSpec` que o motor declara, e as estações a consomem.
//! * O [`Registry`] reúne os designs; a interface o percorre sem conhecer nenhum motor.
//!
//! Peças exclusivas de um motor vêm como uma estação configurada com a peça dele: o W entrega à
//! [`HeadStation`] o cabeçote do VR, o em linha entrega o cabeçote individual.
//!
//! Para um motor novo, veja `docs/arquitetura.md`.

mod context;
mod design;
mod engine;
mod error;
mod line;
mod registry;
mod slot;
mod station;
mod stations;

pub use context::BuildContext;
pub use design::{Domain, EngineConfig, EngineDesign, ParamSpec, Params};
pub use engine::despawn_engine;
pub use error::BuildError;
pub use line::{AssemblyLine, AssemblyLineBuilder};
pub use registry::Registry;
pub use slot::CylinderSlot;
pub use station::{Product, Station};
pub use stations::{
    BlocksStation, CrankshaftStation, CylindersStation, EccentricShaftStation, HeadStation,
    PistonsStation, RotorsStation, SuperchargerStation, TurbochargerStation,
};
