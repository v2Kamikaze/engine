//! HUD da simulação: título do motor, controles, legenda e RPM. O configurador fica em
//! `configurator.rs`.

use super::widgets::{centered, panel, rect, GOLD, RED, TEAL};
use crate::library::Loaded;
use raylib::prelude::*;

const TITLE: (i32, i32, i32, i32) = (330, 16, 440, 84);
const CONTROLS: (i32, i32, i32, i32) = (16, 524, 264, 196);
const RPM_BOX: (i32, i32, i32, i32) = (826, 706, 148, 38);

fn r(t: (i32, i32, i32, i32)) -> Rectangle {
    rect(t.0, t.1, t.2, t.3)
}

/// Áreas ocupadas por este módulo (para `ui::over_ui`).
pub fn rects() -> Vec<Rectangle> {
    vec![r(TITLE), r(CONTROLS), r(RPM_BOX)]
}

/// Desenha o HUD por cima da cena.
pub fn draw(d: &mut RaylibDrawHandle, engine: &Loaded, rpm: f32, paused: bool) {
    title(d, engine);
    controls(d);
    rpm_box(d, rpm, paused);
}

/// Título: nome e número de cilindros (a ignição fica no configurador).
fn title(d: &mut RaylibDrawHandle, engine: &Loaded) {
    panel(d, r(TITLE), None);
    let cx = TITLE.0 + TITLE.2 / 2;
    centered(d, &engine.spec.name.to_uppercase(), cx, TITLE.1 + 12, 34, GOLD);
    let n = engine.spec.cylinders.len();
    let plural = if n == 1 { "cilindro" } else { "cilindros" };
    centered(d, &format!("{n} {plural}"), cx, TITLE.1 + 54, 16, Color::WHITE);
}

fn controls(d: &mut RaylibDrawHandle) {
    let lines = [
        ("cima/baixo", "RPM"),
        ("espaco", "pausa"),
        ("v", "vista 2D / iso"),
        ("mouse", "girar; roda: zoom"),
        ("r", "resetar camera"),
        ("esc", "sair"),
    ];
    let (x, y, w, _) = CONTROLS;
    panel(d, r(CONTROLS), Some("CONTROLES"));
    for (i, (key, what)) in lines.iter().enumerate() {
        let ly = y + 40 + 18 * i as i32;
        d.draw_text(key, x + 14, ly, 14, GOLD);
        d.draw_text(what, x + 110, ly, 14, Color::GRAY);
    }
    // legenda das cores das válvulas
    let ly = y + 40 + 18 * lines.len() as i32 + 8;
    d.draw_rectangle(x + 14, ly + 2, 12, 12, TEAL);
    d.draw_text("admissao", x + 32, ly, 14, Color::LIGHTGRAY);
    d.draw_rectangle(x + w / 2 + 6, ly + 2, 12, 12, GOLD);
    d.draw_text("escape", x + w / 2 + 24, ly, 14, Color::LIGHTGRAY);
}

/// RPM numérico, embaixo do medidor.
fn rpm_box(d: &mut RaylibDrawHandle, rpm: f32, paused: bool) {
    panel(d, r(RPM_BOX), None);
    let label = if paused { "PAUSA".to_string() } else { format!("{rpm:.0} RPM") };
    centered(d, &label, RPM_BOX.0 + RPM_BOX.2 / 2, RPM_BOX.1 + 8, 24, RED);
}
