//! Configurador de motores: painel da HUD para escolher o tipo de motor (em linha, V, VR, W...)
//! e o número de cilindros dentro da regra do contexto. O motor na tela muda na hora e o painel
//! mostra a ignição resultante, com a linha do tempo dos disparos.
//!
//! O painel não conhece nenhum motor: lê rótulo, descrição e limites do `Context` por `Kind`.
//! Teclado: `T` troca o tipo, esquerda/direita mudam o número de cilindros. Mouse: clicar nos
//! botões.

use super::widgets::{button, contains, panel, rect, wrapped, GOLD, RED, TEAL};
use crate::layouts::catalog::Kind;
use crate::layouts::Layout;
use crate::library::Loaded;
use raylib::prelude::*;

const PANEL: (i32, i32, i32, i32) = (16, 16, 264, 500);
const TIMELINE: (i32, i32, i32, i32) = (300, 674, 510, 70);

/// Áreas ocupadas pelo configurador (para `ui::over_ui`).
pub fn rects() -> Vec<Rectangle> {
    vec![rect(PANEL.0, PANEL.1, PANEL.2, PANEL.3), rect(TIMELINE.0, TIMELINE.1, TIMELINE.2, TIMELINE.3)]
}

fn kind_button(i: usize) -> Rectangle {
    rect(PANEL.0 + 14, 56 + 40 * i as i32, PANEL.2 - 28, 34)
}

const COUNT_Y: i32 = 340;

fn minus() -> Rectangle {
    rect(PANEL.0 + 14, COUNT_Y, 44, 36)
}

fn plus() -> Rectangle {
    rect(PANEL.0 + PANEL.2 - 14 - 44, COUNT_Y, 44, 36)
}

fn step_kind(layout: &mut Layout) {
    let i = Kind::ALL.iter().position(|&k| k == layout.kind).unwrap_or(0);
    *layout = Kind::ALL[(i + 1) % Kind::ALL.len()].default_layout();
}

/// Lê teclado e mouse e altera `layout`. Devolve `true` se o motor mudou.
pub fn update(rl: &RaylibHandle, layout: &mut Layout) -> bool {
    let before = *layout;
    if rl.is_key_pressed(KeyboardKey::KEY_T) {
        step_kind(layout);
    }
    for (key, up) in [(KeyboardKey::KEY_RIGHT, true), (KeyboardKey::KEY_LEFT, false)] {
        if rl.is_key_pressed(key)
            && let Some(next) = layout.step_cylinders(up)
        {
            *layout = next;
        }
    }
    if rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) {
        let m = rl.get_mouse_position();
        if let Some(i) = (0..Kind::ALL.len()).find(|&i| contains(kind_button(i), m)) {
            if Kind::ALL[i] != layout.kind {
                *layout = Kind::ALL[i].default_layout();
            }
        } else if contains(minus(), m) {
            if let Some(next) = layout.step_cylinders(false) {
                *layout = next;
            }
        } else if contains(plus(), m)
            && let Some(next) = layout.step_cylinders(true)
        {
            *layout = next;
        }
    }
    *layout != before
}

/// Desenha o painel e a linha do tempo. `engine` é o motor de `layout`, vindo da biblioteca.
pub fn draw(d: &mut RaylibDrawHandle, layout: Layout, engine: &Loaded) {
    let (x, _, w, _) = PANEL;
    panel(d, rect(PANEL.0, PANEL.1, PANEL.2, PANEL.3), Some("CONFIGURADOR"));

    // tipo
    for (i, kind) in Kind::ALL.iter().enumerate() {
        button(d, kind_button(i), kind.label(), *kind == layout.kind, true);
    }
    let inner = w - 28;
    let mut cy = 56 + 40 * Kind::ALL.len() as i32 + 4;
    cy += wrapped(d, layout.kind.describe(), x + 14, cy, inner, 13, Color::GRAY) + 6;

    // cilindros
    debug_assert!(cy <= COUNT_Y - 22, "o texto do tipo invadiu a linha de cilindros");
    d.draw_text("CILINDROS", x + 14, COUNT_Y - 22, 14, GOLD);
    let can_down = layout.step_cylinders(false).is_some();
    let can_up = layout.step_cylinders(true).is_some();
    button(d, minus(), "-", false, can_down);
    button(d, plus(), "+", false, can_up);
    let count = layout.cylinders.to_string();
    let cw = d.measure_text(&count, 28);
    d.draw_text(&count, x + w / 2 - cw / 2, COUNT_Y + 5, 28, Color::WHITE);
    let hint = match layout.limits() {
        None => "numero fixo neste motor".to_string(),
        Some(l) if l.step == 1 => format!("de {} a {}", l.min, l.max),
        Some(l) => format!("de {} a {}, de {} em {}", l.min, l.max, l.step, l.step),
    };
    d.draw_text(&hint, x + 14, COUNT_Y + 42, 13, Color::GRAY);

    // ignição
    let mut iy = COUNT_Y + 70;
    d.draw_text("IGNICAO", x + 14, iy, 14, GOLD);
    iy += 20;
    iy += wrapped(d, &format!("ordem {}", engine.plan.order_text()), x + 14, iy, inner, 14, Color::WHITE);
    let rhythm = if engine.plan.even { TEAL } else { RED };
    iy += wrapped(d, &engine.plan.rhythm_text(), x + 14, iy, inner, 14, rhythm);
    if let Some(split) = engine.plan.split_text() {
        wrapped(d, &split, x + 14, iy, inner, 13, Color::LIGHTGRAY);
    }
    d.draw_text("t: trocar tipo   esq/dir: cilindros", x + 14, PANEL.1 + PANEL.3 - 22, 12, Color::GRAY);

    timeline(d, engine);
}

/// Linha do tempo do ciclo de 720 graus com o instante de ignição de cada cilindro.
fn timeline(d: &mut RaylibDrawHandle, engine: &Loaded) {
    let (px, py, pw, ph) = TIMELINE;
    panel(d, rect(px, py, pw, ph), None);
    d.draw_text("DISPAROS EM 720 GRAUS", px + 10, py + 5, 11, Color::GRAY);
    let (x, w, y) = (px + 24, pw - 48, py + ph - 18);
    d.draw_line(x, y, x + w, y, Color::GRAY);
    for deg in [0, 180, 360, 540, 720] {
        let tx = x + (w as f32 * deg as f32 / 720.0) as i32;
        d.draw_line(tx, y - 3, tx, y + 3, Color::GRAY);
        let label = deg.to_string();
        let lw = d.measure_text(&label, 10);
        d.draw_text(&label, tx - lw / 2, y + 5, 10, Color::GRAY);
    }
    for (i, &fire) in engine.plan.fire_deg.iter().enumerate() {
        let mx = x + (w as f32 * (fire / 720.0) as f32) as i32;
        // os números alternam de altura para não se sobrepor quando os disparos são próximos
        let up = 8 + 10 * (i as i32 % 2);
        d.draw_line(mx, y, mx, y - up, GOLD);
        d.draw_circle(mx, y, 3.0, GOLD);
        let label = (i + 1).to_string();
        let lw = d.measure_text(&label, 11);
        d.draw_text(&label, mx - lw / 2, y - up - 12, 11, Color::WHITE);
    }
}
