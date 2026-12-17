//! Simulador de motores: ECS (`hecs`) + `raylib`. Veja `docs/arquitetura.md` para o mapa das
//! pastas.
//!
//! O motor é montado pelo configurador (painel à esquerda): `T` troca o tipo, esquerda/direita
//! mudam o número de cilindros, ou clique nos botões. Também: `V` troca a vista, `espaco` pausa,
//! cima/baixo mudam o RPM, `R` reseta a câmera, `Esc` sai.
//!
//! Linha de comando (opcional): `cargo run -- [linha|v|vr|w] [cilindros] [2d]`.

mod assembly;
mod ecs;
mod firing;
mod layouts;
mod library;
mod parts;
mod ui;
mod view;

use hecs::World;
use library::{Library, Loaded};
use std::rc::Rc;
use raylib::prelude::*;

const WIN_W: i32 = 1000;
const WIN_H: i32 = 760;
/// Centro do motor na vista isométrica: a área livre à direita do configurador.
const ENGINE_ORIGIN: Vector2 = Vector2 { x: 640.0, y: 400.0 };

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WIN_W, WIN_H)
        .title("Engine - simulador de motores (ECS)")
        .msaa_4x()
        .build();
    rl.set_target_fps(60);
    // o Esc é tratado no laço (o padrão do raylib fecharia a janela de qualquer jeito)
    rl.set_exit_key(None);

    // A cena é desenhada numa textura pequena e ampliada sem suavização: efeito pixel art.
    let (low_w, low_h) = ((WIN_W / view::flat::PIXEL) as u32, (WIN_H / view::flat::PIXEL) as u32);
    let mut scene = rl.load_render_texture(&thread, low_w, low_h).expect("falha ao criar a textura da cena");
    scene.set_texture_filter(&thread, TextureFilter::TEXTURE_FILTER_POINT);
    let camera = view::flat::camera(low_w, low_h);
    // vista isométrica: coordenadas da janela, ampliadas só pelo pixel
    let iso_camera = Camera2D { offset: Vector2::zero(), target: Vector2::zero(), rotation: 0.0, zoom: 1.0 / view::flat::PIXEL as f32 };
    let mut iso = view::iso::Iso::default();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut isometric = !args.iter().any(|a| a == "2d");

    let center = Vector2::new(500.0, 620.0);
    let mut world = World::new();
    // a busca da ignição pode demorar nos motores grandes: guarda o resultado de cada configuração
    let mut library = Library::default();
    let mut layout = initial_layout(&args);
    let mut engine: Rc<Loaded> = library.get(layout);
    // o clique que começou fora da interface é que gira a câmera (clicar nos botões não gira)
    let mut dragging = false;
    let mut rpm: f32 = 40.0;
    let mut paused = false;
    let mut rng = ecs::systems::particles::Rng::new(0x9E37_79B9);
    assembly::spawn(&mut world, &engine.spec, &engine.plan, center, rpm);

    while !rl.window_should_close() {
        let dt = rl.get_frame_time();

        if rl.is_key_pressed(KeyboardKey::KEY_ESCAPE) {
            break;
        }

        // entrada
        if ui::configurator::update(&rl, &mut layout) {
            // o motor mudou: recria as entidades; a câmera continua onde estava
            iso.reset();
            world.clear();
            engine = library.get(layout);
            assembly::spawn(&mut world, &engine.spec, &engine.plan, center, rpm);
        }
        if rl.is_key_pressed(KeyboardKey::KEY_V) {
            isometric = !isometric;
        }
        if isometric {
            if rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) {
                dragging = !ui::over_ui(rl.get_mouse_position());
            }
            if !rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT) {
                dragging = false;
            }
            if dragging {
                let delta = rl.get_mouse_delta();
                iso.orbit(delta.x, delta.y);
            }
            let wheel = rl.get_mouse_wheel_move();
            if wheel != 0.0 {
                iso.zoom_by(wheel);
            }
            if rl.is_key_pressed(KeyboardKey::KEY_R) {
                iso.reset_camera();
            }
        }
        if rl.is_key_pressed(KeyboardKey::KEY_SPACE) {
            paused = !paused;
        }
        let mut changed = false;
        if rl.is_key_down(KeyboardKey::KEY_UP) {
            rpm = (rpm + 60.0 * dt).min(view::flat::MAX_RPM);
            changed = true;
        }
        if rl.is_key_down(KeyboardKey::KEY_DOWN) {
            rpm = (rpm - 60.0 * dt).max(1.0);
            changed = true;
        }
        if changed {
            for s in world.query_mut::<&mut ecs::components::Spin>() {
                s.rpm = rpm;
            }
        }

        // simulação
        let sim_dt = if paused { 0.0 } else { dt };
        ecs::systems::kinematics::step(&mut world, sim_dt);
        let dcrank = sim_dt * rpm / 60.0 * std::f32::consts::TAU;
        ecs::systems::particles::step(&mut world, sim_dt, dcrank, &mut rng);

        // desenho
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(view::flat::BG);
        {
            let mut tm = d.begin_texture_mode(&thread, &mut scene);
            tm.clear_background(view::flat::BG);
            if isometric {
                let mut cam = tm.begin_mode2D(iso_camera);
                iso.draw(&world, &mut cam, WIN_W as f32, WIN_H as f32, ENGINE_ORIGIN, view::flat::PIXEL as f32);
                view::flat::rpm_gauge(&world, &mut cam, Vector2::new(900.0, 650.0), 52.0, view::flat::PIXEL as f32);
            } else {
                let mut cam = tm.begin_mode2D(camera);
                view::flat::draw(&world, &mut cam, low_w, low_h);
            }
        }
        d.draw_texture_pro(
            &scene,
            Rectangle::new(0.0, 0.0, low_w as f32, -(low_h as f32)), // textura de render vem invertida em Y
            Rectangle::new(0.0, 0.0, (low_w as i32 * view::flat::PIXEL) as f32, (low_h as i32 * view::flat::PIXEL) as f32),
            Vector2::zero(),
            0.0,
            Color::WHITE,
        );

        ui::hud::draw(&mut d, &engine, rpm, paused);
        ui::configurator::draw(&mut d, layout, &engine);
    }
}

/// Motor inicial: `[linha|v|vr|w] [cilindros]` da linha de comando; o que não valer cai no padrão.
fn initial_layout(args: &[String]) -> layouts::Layout {
    use layouts::catalog::Kind;
    let kind = args
        .iter()
        .find_map(|a| match a.as_str() {
            "linha" | "line" => Some(Kind::Line),
            "v" => Some(Kind::V),
            "vr" => Some(Kind::Vr),
            "w" => Some(Kind::W),
            _ => None,
        })
        .unwrap_or(Kind::Line);
    let wanted = args.iter().find_map(|a| a.parse::<usize>().ok());
    wanted
        .map(|n| layouts::Layout::new(kind, n))
        .filter(|l| l.spec().is_ok())
        .unwrap_or_else(|| kind.default_layout())
}
