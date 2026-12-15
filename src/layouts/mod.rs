//! Contextos de motor: cada arquitetura (em linha, V, VR, W...) vive no seu módulo e leva
//! **tudo** dela: nome, quantos cilindros aceita, geometria, regra de ignição e testes.
//!
//! ```text
//! layouts/
//!   context.rs  interface `Context`, `Limits` e `InvalidCount` (o que todo contexto compartilha)
//!   catalog.rs  `Layout` = contexto + nº de cilindros; teclas 1..8; testes de todo o catálogo
//!   single_engine.rs  monocilíndrico e "só cabeçote"
//!   line_engine.rs    cilindros em linha, um moente por cilindro
//!   v_engine.rs       duas bancadas num V, cilindros opostos dividem o moente
//!   vr_engine.rs      um bloco estreito com duas colunas a 15° e um cabeçote compartilhado
//!   w_engine.rs       W = dois blocos VR no mesmo virabrequim (reaproveita `vr_engine::block`)
//! ```
//!
//! Medidas e peças comuns (curso, biela, virabrequim, cilindro padrão) **não** ficam aqui: vêm de
//! `parts::standard` e `CylinderAssembly::standard`, para qualquer contexto reaproveitá-las.
//!
//! Para uma arquitetura nova: crie o módulo implementando [`context::Context`], declare-o aqui e
//! acrescente uma variante em [`catalog::Kind`]. Os contextos não se conhecem, exceto o W, que é
//! feito de blocos VR.
//!
//! Os cilindros são numerados na ordem em que cada contexto os cria. Só a geometria dos blocos
//! VR/W foi conferida em fontes (ver `docs/levantamento-motores.md`).

pub mod catalog;
pub mod context;
pub mod line_engine;
pub mod single_engine;
pub mod v_engine;
pub mod vr_engine;
pub mod w_engine;

pub use catalog::Layout;
