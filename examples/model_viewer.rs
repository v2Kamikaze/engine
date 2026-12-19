//! Visualizador de modelos de voxel: `cargo run --example model_viewer -- assets/models/piston.vox`.
//! Gira o modelo no centro de uma grade, para conferir tamanho e cores de um `.vox` novo.
use raylib::prelude::*;

fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "assets/models/piston.vox".into());
    let (mut rl, thread) = raylib::init().size(800, 600).title("model viewer").build();
    rl.set_target_fps(60);
    let model = rl
        .load_model(&thread, &path)
        .unwrap_or_else(|e| panic!("{path}: {e:?}"));
    let mut angle = 0.0f32;
    while !rl.window_should_close() {
        angle += 1.0;
        let camera = Camera3D::perspective(
            Vector3::new(40.0, 30.0, 40.0),
            Vector3::zero(),
            Vector3::new(0.0, 1.0, 0.0),
            45.0,
        );
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::new(13, 29, 33, 255));
        let mut d3 = d.begin_mode3D(camera);
        d3.draw_model_ex(
            &model,
            Vector3::zero(),
            Vector3::new(0.0, 1.0, 0.0),
            angle,
            Vector3::one(),
            Color::WHITE,
        );
        d3.draw_grid(10, 5.0);
    }
}
