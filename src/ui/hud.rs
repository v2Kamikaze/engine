//! HUD da simulação: título do motor, controles, legenda e RPM. O configurador fica em
//! `configurator.rs`.

use super::widgets::{centered, panel, rect, GOLD, RED, TEAL};
use crate::{assembly::AssemblyLine, revs::Revs};
use raylib::prelude::*;

const TITLE: (i32, i32, i32, i32) = (330, 16, 440, 84);
const CONTROLS: (i32, i32, i32, i32) = (780, 16, 204, 182);
const RPM_BOX: (i32, i32, i32, i32) = (826, 704, 148, 50);

fn r(t: (i32, i32, i32, i32)) -> Rectangle {
    rect(t.0, t.1, t.2, t.3)
}

/// Áreas ocupadas por este módulo (para `ui::over_ui`).
pub fn rects() -> Vec<Rectangle> {
    vec![r(TITLE), r(CONTROLS), r(RPM_BOX)]
}

/// Desenha o HUD por cima da cena.
pub fn draw(d: &mut RaylibDrawHandle, line: &AssemblyLine, revs: &Revs, paused: bool) {
    title(d, line);
    controls(d);
    rpm_box(d, revs, paused);
}

/// Título: nome e número de cilindros (a ignição fica no configurador).
fn title(d: &mut RaylibDrawHandle, line: &AssemblyLine) {
    panel(d, r(TITLE), None);
    let cx = TITLE.0 + TITLE.2 / 2;
    centered(d, &line.name().to_uppercase(), cx, TITLE.1 + 12, 34, GOLD);
    let n = line.cylinder_count();
    let plural = if n == 1 { "cylinder" } else { "cylinders" };
    centered(d, &format!("{n} {plural}"), cx, TITLE.1 + 54, 16, Color::WHITE);
}

fn controls(d: &mut RaylibDrawHandle) {
    let lines = [
        ("up/down", "RPM (real)"),
        ("space", "pause"),
        ("v", "2D/iso view"),
        ("mouse", "orbit, zoom"),
        ("r", "camera"),
        ("esc", "quit"),
    ];
    let (x, y, w, _) = CONTROLS;
    panel(d, r(CONTROLS), Some("CONTROLS"));
    for (i, (key, what)) in lines.iter().enumerate() {
        let ly = y + 40 + 18 * i as i32;
        d.draw_text(key, x + 14, ly, 14, GOLD);
        d.draw_text(what, x + 100, ly, 14, Color::GRAY);
    }
    // legenda das cores das válvulas
    let ly = y + 40 + 18 * lines.len() as i32 + 8;
    d.draw_rectangle(x + 14, ly + 2, 12, 12, TEAL);
    d.draw_text("intake", x + 32, ly, 14, Color::LIGHTGRAY);
    d.draw_rectangle(x + w / 2 + 6, ly + 2, 12, 12, GOLD);
    d.draw_text("exhaust", x + w / 2 + 24, ly, 14, Color::LIGHTGRAY);
}

/// RPM numérico, embaixo do medidor.
fn rpm_box(d: &mut RaylibDrawHandle, revs: &Revs, paused: bool) {
    panel(d, r(RPM_BOX), None);
    let label = if paused { "PAUSED".to_string() } else { format!("{:.0} RPM", revs.rpm()) };
    let cx = RPM_BOX.0 + RPM_BOX.2 / 2;
    centered(d, &label, cx, RPM_BOX.1 + 5, 22, RED);
    // a animação não acompanha o giro real
    centered(d, &format!("animation x1/{:.0}", revs.slowdown()), cx, RPM_BOX.1 + 31, 12, Color::LIGHTGRAY);
}
