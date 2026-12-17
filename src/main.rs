//! Janela e laço principal do simulador. A biblioteca (`lib.rs`) tem o resto; veja `docs/arquitetura.md`.

use engine::{
    assembly::{despawn_engine, AssemblyLine, EngineConfig},
    ecs, engines,
    library::Library,
    ui::{self, configurator::Configurator},
    view,
};
use hecs::World;
use raylib::prelude::*;
use std::rc::Rc;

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
    let mut iso = view::iso::Iso::new(low_w as usize, low_h as usize, view::flat::PIXEL as f32);
    let mut iso_tex = {
        let blank = Image::gen_image_color(low_w as i32, low_h as i32, view::flat::BG);
        let t = rl.load_texture_from_image(&thread, &blank).expect("falha ao criar a textura da vista isometrica");
        t.set_texture_filter(&thread, TextureFilter::TEXTURE_FILTER_POINT);
        t
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut isometric = !args.iter().any(|a| a == "2d");

    let center = Vector2::new(500.0, 620.0);
    let mut world = World::new();
    // a busca da ignição pode demorar nos motores grandes: guarda o resultado de cada configuração
    let mut library = Library::new(engines::registry());
    let mut config = initial_config(&library, &args);
    let mut configurator = Configurator::default();
    let mut line: Rc<AssemblyLine> = library.get(&config);
    let mut rpm: f32 = 40.0;
    let mut paused = false;
    let mut rng = ecs::Rng::new(0x9E37_79B9);
    // o clique que começou fora da interface é que gira a câmera (clicar nos botões não gira)
    let mut dragging = false;
    let mut engine = line.assemble(&mut world, center, rpm).expect("a linha foi validada ao ser construida");

    while !rl.window_should_close() {
        let dt = rl.get_frame_time();

        if rl.is_key_pressed(KeyboardKey::KEY_ESCAPE) {
            break;
        }

        // entrada
        if configurator.update(&rl, library.registry(), &mut config) {
            // o motor mudou: remove o antigo e monta o novo; a câmera continua onde estava
            iso.reset();
            despawn_engine(&mut world, engine);
            line = library.get(&config);
            engine = line.assemble(&mut world, center, rpm).expect("a linha foi validada ao ser construida");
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
            for s in world.query_mut::<&mut ecs::Spin>() {
                s.rpm = rpm;
            }
        }

        // simulação
        let sim_dt = if paused { 0.0 } else { dt };
        ecs::kinematics::step(&mut world, sim_dt);
        let dcrank = sim_dt * rpm / 60.0 * std::f32::consts::TAU;
        ecs::particles::step(&mut world, sim_dt, dcrank, &mut rng);

        // desenho
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(view::flat::BG);
        {
            let mut tm = d.begin_texture_mode(&thread, &mut scene);
            tm.clear_background(view::flat::BG);
            if isometric {
                iso.render(&world, WIN_W as f32, WIN_H as f32, ENGINE_ORIGIN);
                iso_tex.update_texture(iso.pixels()).expect("o quadro isometrico tem o tamanho da textura");
                tm.draw_texture(&iso_tex, 0, 0, Color::WHITE);
                let mut cam = tm.begin_mode2D(iso_camera);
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

        ui::hud::draw(&mut d, &line, rpm, paused);
        configurator.draw(&mut d, library.registry(), &config, &line);
    }
}

/// Motor inicial: `[line|v|vr|w] [cilindros]` da linha de comando; o que não valer cai no padrão.
fn initial_config(library: &Library, args: &[String]) -> EngineConfig {
    let registry = library.registry();
    let id = args
        .iter()
        .find_map(|a| registry.designs().iter().map(|d| d.id()).find(|id| id == a ))
        .unwrap_or("line");
    let mut config = registry.default_config(id).expect("design do registro");
    if let Some(n) = args.iter().find_map(|a| a.parse::<i32>().ok()) {
        let mut wanted = config.clone();
        wanted.params.set("cylinders", n);
        if registry.build(&wanted).is_ok() {
            config = wanted;
        }
    }
    config
}
