//! Simulador de motores: ECS (`hecs`) + `raylib`. Veja `docs/arquitetura.md` para o mapa das
//! pastas. Teclas: `1`..`8` escolhem o motor, esquerda/direita mudam o número de cilindros, `V` troca a vista,
//! `espaco` pausa, cima/baixo mudam o RPM.

mod assembly;
mod ecs;
mod firing;
mod layouts;
mod parts;
mod view;

use hecs::World;
use std::collections::HashMap;
use std::rc::Rc;
use raylib::prelude::*;

const WIN_W: i32 = 1000;
const WIN_H: i32 = 760;

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WIN_W, WIN_H)
        .title("Engine - simulador de motores (ECS)")
        .msaa_4x()
        .build();
    rl.set_target_fps(60);

    // A cena é desenhada numa textura pequena e ampliada sem suavização: efeito pixel art.
    let (low_w, low_h) = ((WIN_W / view::flat::PIXEL) as u32, (WIN_H / view::flat::PIXEL) as u32);
    let mut scene = rl.load_render_texture(&thread, low_w, low_h).expect("falha ao criar a textura da cena");
    scene.set_texture_filter(&thread, TextureFilter::TEXTURE_FILTER_POINT);
    let camera = view::flat::camera(low_w, low_h);
    // vista isométrica: coordenadas da janela, ampliadas só pelo pixel
    let iso_camera = Camera2D { offset: Vector2::zero(), target: Vector2::zero(), rotation: 0.0, zoom: 1.0 / view::flat::PIXEL as f32 };
    let mut iso = view::iso::Iso::default();
    let mut isometric = std::env::args().nth(2).as_deref() != Some("2d");

    let center = Vector2::new(500.0, 620.0);
    let mut world = World::new();
    // menu: um motor por tecla; esquerda/direita mudam o número de cilindros do selecionado
    let mut menu = layouts::Layout::catalog();
    // a busca da ignição pode demorar nos motores grandes: guarda o resultado de cada configuração
    let mut cache: HashMap<layouts::Layout, Rc<Loaded>> = HashMap::new();
    let mut preset: usize = std::env::args()
        .nth(1)
        .and_then(|a| a.parse::<usize>().ok())
        .map_or(0, |n| n.clamp(1, menu.len()) - 1);
    let mut engine = load(&mut cache, menu[preset]);
    let mut rpm: f32 = 40.0;
    let mut paused = false;
    let mut rng = ecs::systems::particles::Rng::new(0x9E37_79B9);
    assembly::spawn(&mut world, &engine.spec, &engine.plan, center, rpm);

    while !rl.window_should_close() {
        let dt = rl.get_frame_time();

        // entrada
        let keys = [KeyboardKey::KEY_ONE, KeyboardKey::KEY_TWO, KeyboardKey::KEY_THREE, KeyboardKey::KEY_FOUR, KeyboardKey::KEY_FIVE, KeyboardKey::KEY_SIX, KeyboardKey::KEY_SEVEN, KeyboardKey::KEY_EIGHT];
        if rl.is_key_pressed(KeyboardKey::KEY_V) {
            isometric = !isometric;
        }
        if isometric {
            if rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT) {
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
        let mut reload = false;
        for (i, key) in keys.into_iter().take(menu.len()).enumerate() {
            if rl.is_key_pressed(key) {
                preset = i;
                reload = true;
            }
        }
        for (key, up) in [(KeyboardKey::KEY_RIGHT, true), (KeyboardKey::KEY_LEFT, false)] {
            if rl.is_key_pressed(key)
                && let Some(next) = menu[preset].step_cylinders(up)
            {
                menu[preset] = next;
                reload = true;
            }
        }
        if reload {
            iso.reset();
            world.clear();
            engine = load(&mut cache, menu[preset]);
            assembly::spawn(&mut world, &engine.spec, &engine.plan, center, rpm);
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
                iso.draw(&world, &mut cam, WIN_W as f32, WIN_H as f32, view::flat::PIXEL as f32);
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

        hud(&mut d, &menu, &engine, preset, rpm, paused);
    }
}

/// Texto centralizado horizontalmente em `cx`.
fn centered(d: &mut RaylibDrawHandle, text: &str, cx: i32, y: i32, size: i32, col: Color) {
    let w = d.measure_text(text, size);
    d.draw_text(text, cx - w / 2, y, size, col);
}

/// Caixa com borda, no estilo dos títulos das referências.
fn framed(d: &mut RaylibDrawHandle, x: i32, y: i32, w: i32, h: i32) {
    d.draw_rectangle(x, y, w, h, Color::new(8, 16, 20, 255));
    d.draw_rectangle_lines_ex(Rectangle::new(x as f32, y as f32, w as f32, h as f32), 3.0, Color::new(230, 235, 235, 255));
}

/// Motor montado e o plano de ignição, com o texto da interface.
struct Loaded {
    spec: assembly::EngineSpec,
    plan: firing::FiringPlan,
    firing_text: String,
}

/// Monta (ou reaproveita) o motor de uma configuração do menu.
fn load(cache: &mut HashMap<layouts::Layout, Rc<Loaded>>, layout: layouts::Layout) -> Rc<Loaded> {
    cache
        .entry(layout)
        .or_insert_with(|| {
            let spec = layout.spec().expect("configuracao do menu respeita os limites do contexto");
            let plan = spec.firing_plan();
            let firing_text = plan.summary();
            Rc::new(Loaded { spec, plan, firing_text })
        })
        .clone()
}

fn hud(d: &mut RaylibDrawHandle, menu: &[layouts::Layout], engine: &Loaded, preset: usize, rpm: f32, paused: bool) {
    // título
    let spec = &engine.spec;
    let firing = engine.firing_text.as_str();
    let (bw, bh) = (500, 108);
    let bx = WIN_W / 2 - bw / 2;
    framed(d, bx, 18, bw, bh);
    centered(d, "COMO FUNCIONA", WIN_W / 2, 28, 20, Color::WHITE);
    centered(d, &spec.name.to_uppercase(), WIN_W / 2, 52, 34, Color::new(250, 200, 70, 255));
    centered(d, firing, WIN_W / 2, 90, 12, Color::LIGHTGRAY);

    // menu de motores
    framed(d, 16, 16, 236, 28 + 24 * menu.len() as i32 + 92);
    for (i, e) in menu.iter().enumerate() {
        let col = if i == preset { Color::new(250, 200, 70, 255) } else { Color::GRAY };
        d.draw_text(&format!("{} {}", i + 1, e.name()), 30, 28 + 24 * i as i32, 20, col);
    }
    let y = 28 + 24 * menu.len() as i32 + 6;
    d.draw_rectangle(30, y + 4, 12, 12, Color::new(100, 215, 215, 255));
    d.draw_text("admissao", 50, y, 16, Color::LIGHTGRAY);
    d.draw_rectangle(140, y + 4, 12, 12, Color::new(250, 200, 70, 255));
    d.draw_text("escape", 160, y, 16, Color::LIGHTGRAY);
    d.draw_text("setas: RPM   espaco: pausa   v: vista", 30, y + 24, 14, Color::GRAY);
    d.draw_text("mouse: girar   roda: zoom   r: reset", 30, y + 42, 14, Color::GRAY);
    d.draw_text("esq/dir: numero de cilindros", 30, y + 60, 14, Color::GRAY);

    // RPM numérico, embaixo do medidor
    framed(d, 826, 706, 148, 38);
    let label = if paused { "PAUSA".to_string() } else { format!("{:.0} RPM", rpm) };
    centered(d, &label, 900, 714, 24, Color::new(240, 120, 90, 255));
}
