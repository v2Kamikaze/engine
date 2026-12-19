//! Janela e laço principal do simulador. A biblioteca (`lib.rs`) tem o resto; veja `docs/arquitetura.md`.

use engine::{
    assembly::{AssemblyLine, EngineConfig, despawn_engine},
    ecs,
    ecu::{self, Revs, Throttle, Tune},
    engines,
    library::Library,
    ui::{self, configurator::Configurator},
    view,
};
use hecs::World;
use raylib::prelude::*;
use std::rc::Rc;

const WIN_W: i32 = 1000;
const WIN_H: i32 = 760;

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WIN_W, WIN_H)
        .title("Engine")
        .resizable()
        .build();
    rl.set_window_min_size(ui::MIN_WINDOW.0, ui::MIN_WINDOW.1);
    rl.set_target_fps(60);
    // o Esc é tratado no laço (o padrão do raylib fecharia a janela de qualquer jeito)
    rl.set_exit_key(None);

    let mut iso = view::iso::Iso::new(&mut rl, &thread)
        .expect("falha ao carregar os modelos e o shader (assets/)");
    let args: Vec<String> = std::env::args().skip(1).collect();

    let center = Vector2::new(500.0, 620.0);
    let mut world = World::new();
    // a busca da ignição pode demorar nos motores grandes: guarda o resultado de cada configuração
    let mut library = Library::new(engines::registry());
    let mut config = initial_config(&library, &args);
    let mut configurator = Configurator::default();
    let mut line: Rc<AssemblyLine> = library.get(&config);
    let mut revs = Revs::default();
    let mut throttle = Throttle::default();
    let tune: Tune = engine::data::TuneData::standard()
        .expect("a calibracao da ECU esta embutida e valida")
        .tune;
    let mut paused = false;
    let mut rng = ecs::Rng::new(0x9E37_79B9);
    // o clique que começou fora da interface é que gira a câmera (clicar nos botões não gira)
    let mut dragging = false;
    let mut engine = line
        .assemble(&mut world, center, revs.visual_rpm())
        .expect("a linha foi validada ao ser construida");

    while !rl.window_should_close() {
        let dt = rl.get_frame_time();

        if rl.is_key_pressed(KeyboardKey::KEY_ESCAPE) {
            break;
        }

        // a interface acompanha o tamanho da janela
        let layout = ui::Layout::new(rl.get_screen_width() as f32, rl.get_screen_height() as f32);

        // entrada
        if configurator.update(&rl, &layout, library.registry(), &mut config) {
            // o motor mudou: remove o antigo e monta o novo; a câmera continua onde estava
            iso.reset();
            despawn_engine(&mut world, engine);
            line = library.get(&config);
            engine = line
                .assemble(&mut world, center, revs.visual_rpm())
                .expect("a linha foi validada ao ser construida");
        }
        if rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) {
            dragging = !ui::over_ui(&layout, rl.get_mouse_position());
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
        if rl.is_key_pressed(KeyboardKey::KEY_SPACE) {
            paused = !paused;
        }
        if rl.is_key_down(KeyboardKey::KEY_UP) {
            revs.raise(dt);
        }
        if rl.is_key_down(KeyboardKey::KEY_DOWN) {
            revs.lower(dt);
        }
        if rl.is_key_down(KeyboardKey::KEY_W) {
            throttle.open(dt);
        }
        if rl.is_key_down(KeyboardKey::KEY_S) {
            throttle.close(dt);
        }
        // a cena gira no RPM da animação, não no real
        for s in world.query_mut::<&mut ecs::Spin>() {
            s.rpm = revs.visual_rpm();
        }

        // a roda do turbo gira mais rápido quanto mais pressão ele faz (animação, não o RPM real do turbo)
        let boost = line.specs().boost_kpa();
        let fill = if boost > 0.0 {
            ecu::operating_point(line.specs(), &tune, revs.rpm(), throttle.opening())
                .turbo_boost_kpa
                / boost
        } else {
            0.0
        };
        for t in world.query_mut::<&mut ecs::Turbocharger>() {
            t.speed_rpm = 30.0 + 210.0 * fill.clamp(0.0, 1.0);
        }

        // a polia do supercharger é movida por correia pelo virabrequim (animação)
        for sc in world.query_mut::<&mut ecs::Supercharger>() {
            // gira em proporção à polia do virabrequim; limitado para a animação não se confundir com o quadro a quadro
            sc.speed_rpm = (revs.visual_rpm() * ecs::SUPERCHARGER_DRIVE_RATIO).min(500.0);
        }

        // simulação
        let sim_dt = if paused { 0.0 } else { dt };
        ecs::kinematics::step(&mut world, sim_dt);
        ecs::spark::step(&mut world, sim_dt);
        let dcrank = sim_dt * revs.visual_rpm() / 60.0 * std::f32::consts::TAU;
        ecs::gas::step(&mut world, sim_dt, dcrank, &mut rng);

        // desenho
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(view::palette::BG);
        iso.render(
            &mut d,
            &world,
            layout.window.x,
            layout.window.y,
            layout.engine_origin,
            layout.engine_fit,
        );
        view::gauge::rpm_gauge(
            revs.rpm(),
            &mut d,
            layout.gauge_center,
            layout.gauge_radius,
            view::gauge::LINE,
        );

        let fps = d.get_fps();
        ui::hud::draw(&mut d, &layout, &line, &revs, &throttle, &tune, paused, fps);
        configurator.draw(&mut d, &layout, library.registry(), &config, &line);
    }
}

/// Motor inicial: `[line|v|vr|w|rotary] [cilindros ou rotores]` da linha de comando; o que não valer cai no padrão.
fn initial_config(library: &Library, args: &[String]) -> EngineConfig {
    let registry = library.registry();
    let id = args
        .iter()
        .find_map(|a| registry.designs().iter().map(|d| d.id()).find(|id| id == a))
        .unwrap_or("line");
    let mut config = registry.default_config(id).expect("design do registro");
    if let Some(n) = args.iter().find_map(|a| a.parse::<i32>().ok()) {
        let mut wanted = config.clone();
        // o primeiro parâmetro de cada motor é a contagem (cilindros, rotores)
        let count = registry
            .designs()
            .iter()
            .find(|d| d.id() == id)
            .and_then(|d| d.params().first().map(|s| s.key));
        let Some(key) = count else { return config };
        wanted.params.set(key, n);
        if registry.build(&wanted).is_ok() {
            config = wanted;
        }
    }
    config
}
