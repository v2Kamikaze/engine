//! Simulador de motores: ECS (`hecs`) + `raylib`. Veja `docs/arquitetura.md` para o mapa das
//! pastas. Os cálculos de ECU (ignição, ciclo, RPM) ficam em `ecu`.
//!
//! O motor é montado pelo configurador (painel à esquerda): `T` troca o tipo, `P` escolhe o
//! parâmetro e esquerda/direita mudam o valor, ou clique nos botões. Também: `espaco` pausa, `M` liga e desliga o som,
//! cima/baixo mudam o RPM (da marcha lenta à linha vermelha; a animação gira bem mais devagar que o real), `R` reseta a câmera, `Esc` sai.
//!
//! Linha de comando (opcional): `cargo run -- [line|v|vr|w|rotary] [cilindros ou rotores]`.

pub mod assembly;
pub mod audio;
pub mod data;
pub mod ecs;
pub mod ecu;
pub mod engines;
pub mod library;
pub mod parts;
pub mod ui;
pub mod view;
