//! Simulador de motores: ECS (`hecs`) + `raylib`. Veja `docs/arquitetura.md` para o mapa das
//! pastas.
//!
//! O motor é montado pelo configurador (painel à esquerda): `T` troca o tipo, `P` escolhe o
//! parâmetro e esquerda/direita mudam o valor, ou clique nos botões. Também: `V` troca a vista, `espaco` pausa,
//! cima/baixo mudam o RPM (da marcha lenta à linha vermelha; a animação gira bem mais devagar que o real), `R` reseta a câmera, `Esc` sai.
//!
//! Linha de comando (opcional): `cargo run -- [line|v|vr|w|rotary] [cilindros ou rotores] [2d]`.

pub mod assembly;
pub mod ecs;
pub mod engines;
pub mod firing;
pub mod library;
pub mod parts;
pub mod revs;
pub mod ui;
pub mod view;
