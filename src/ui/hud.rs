//! HUD da simulação: título do motor, controles, legenda e RPM. O configurador fica em
//! `configurator.rs`.

use super::{
    widgets::{centered, panel, GOLD, RED, TEAL},
    Layout,
};
use crate::{assembly::AssemblyLine, ecu::revs::Revs};
use raylib::prelude::*;

/// Desenha o HUD por cima da cena.
pub fn draw(d: &mut RaylibDrawHandle, layout: &Layout, line: &AssemblyLine, revs: &Revs, paused: bool, fps: u32) {
    title(d, layout.title, line);
    fps_label(d, layout.title, fps);
    controls(d, layout.controls);
    rpm_box(d, layout.rpm_box, revs, paused);
}

/// Título: nome e número de cilindros (a ignição fica no configurador).
fn title(d: &mut RaylibDrawHandle, area: Rectangle, line: &AssemblyLine) {
    panel(d, area, None);
    let cx = (area.x + area.width / 2.0) as i32;
    let name = line.name().to_uppercase();
    // o nome encolhe até caber no painel
    let mut size = 34;
    while size > 16 && d.measure_text(&name, size) as f32 > area.width - 24.0 {
        size -= 2;
    }
    centered(d, &name, cx, area.y as i32 + 12 + (34 - size) / 2, size, GOLD);
    centered(d, &line.units_text(), cx, area.y as i32 + 54, 16, Color::WHITE);
}

fn controls(d: &mut RaylibDrawHandle, area: Rectangle) {
    let lines = [
        ("up/down", "RPM (real)"),
        ("space", "pause"),
        ("mouse", "orbit, zoom"),
        ("r", "camera"),
        ("esc", "quit"),
    ];
    let (x, y, w) = (area.x as i32, area.y as i32, area.width as i32);
    panel(d, area, Some("CONTROLS"));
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
/// Quadros por segundo, embaixo do título: verde a 55 ou mais, amarelo a 30 ou mais, vermelho abaixo.
fn fps_label(d: &mut RaylibDrawHandle, title: Rectangle, fps: u32) {
    let color = match fps {
        55.. => TEAL,
        30..=54 => GOLD,
        _ => RED,
    };
    centered(d, &format!("{fps} FPS"), (title.x + title.width / 2.0) as i32, (title.y + title.height) as i32 + 6, 14, color);
}

fn rpm_box(d: &mut RaylibDrawHandle, area: Rectangle, revs: &Revs, paused: bool) {
    panel(d, area, None);
    let label = if paused { "PAUSED".to_string() } else { format!("{:.0} RPM", revs.rpm()) };
    let (cx, y) = ((area.x + area.width / 2.0) as i32, area.y as i32);
    centered(d, &label, cx, y + 5, 22, RED);
    // a animação não acompanha o giro real
    centered(d, &format!("animation x1/{:.0}", revs.slowdown()), cx, y + 31, 12, Color::LIGHTGRAY);
}
