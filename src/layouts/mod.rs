//! Contextos de motor: cada arquitetura (em linha, V, VR, W...) vive no seu módulo e leva
//! **tudo** dela: nome, quantos cilindros aceita, geometria, regra de ignição e testes.
//!
//! ```text
//! layouts/
//!   context.rs  interface `Context`, `Limits` e `InvalidCount` (o que todo contexto compartilha)
//!   catalog.rs  `Layout` = contexto + nº de cilindros; teclas 1..8; testes de todo o catálogo
//!   single.rs   monocilíndrico e "só cabeçote"
//!   line.rs     cilindros em linha, um moente por cilindro
//!   v.rs        duas bancadas num V, cilindros opostos dividem o moente
//!   vr.rs       um bloco estreito com duas colunas a 15° e um cabeçote compartilhado
//!   w.rs        W = dois blocos VR no mesmo virabrequim (reaproveita `vr::block`)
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
pub mod line;
pub mod single;
pub mod v;
pub mod vr;
pub mod w;

pub use catalog::Layout;
