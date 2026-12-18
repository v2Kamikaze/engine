//! Vista isométrica: o motor é montado com peças de voxel (`assets/models/*.vox`), esticadas ao
//! tamanho de cada peça do mundo, e desenhado pela câmera 3D ortográfica do raylib, com
//! profundidade de verdade e luz de um shader (`assets/shaders`).
//!
//! * `assets`: carrega os modelos e o shader, e desenha uma peça numa posição e tamanho.
//! * `painter`: atalhos para peças ao longo de um cilindro, de um eixo ou entre dois pontos.
//! * `scene`: converte os componentes do motor em peças. É o único que conhece o motor.
//! * `spark_plug`: a vela de ignição e a faísca de cada cilindro de pistão.
//! * `plumbing`: os tubos de escape e de ar entre o motor, o turbo e o supercharger.
//! * `turbo`, `supercharger`: o turbo (à direita do motor) e o supercharger (à esquerda), quando há.
//! * `camera`: câmera orbital e enquadramento.
//! * `matrix`: a matriz de posição de cada peça.
//!
//! Trocar o visual é trocar os arquivos `.vox` (ver `tools/make_models.py`), sem mexer no código.

mod assets;
mod camera;
mod matrix;
mod painter;
mod plumbing;
mod renderer;
mod rotary;
mod scene;
mod spark_plug;
mod supercharger;
mod turbo;
mod voxel_mesh;

pub use renderer::Iso;
