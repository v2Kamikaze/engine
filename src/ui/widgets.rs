//! Peças de interface reutilizáveis: caixas, texto e botões no estilo pixel art do projeto.

use raylib::prelude::*;

pub const PANEL_BG: Color = Color::new(8, 16, 20, 255);
pub const BORDER: Color = Color::new(230, 235, 235, 255);
pub const GOLD: Color = Color::new(250, 200, 70, 255);
pub const RED: Color = Color::new(240, 120, 90, 255);
pub const TEAL: Color = Color::new(100, 215, 215, 255);

pub fn rect(x: i32, y: i32, w: i32, h: i32) -> Rectangle {
    Rectangle::new(x as f32, y as f32, w as f32, h as f32)
}

pub fn contains(r: Rectangle, p: Vector2) -> bool {
    p.x >= r.x && p.x <= r.x + r.width && p.y >= r.y && p.y <= r.y + r.height
}

/// Texto centralizado horizontalmente em `cx`.
pub fn centered(d: &mut RaylibDrawHandle, text: &str, cx: i32, y: i32, size: i32, col: Color) {
    let w = d.measure_text(text, size);
    d.draw_text(text, cx - w / 2, y, size, col);
}

/// Caixa com borda e, opcionalmente, um título no topo.
pub fn panel(d: &mut RaylibDrawHandle, r: Rectangle, title: Option<&str>) {
    d.draw_rectangle_rec(r, PANEL_BG);
    d.draw_rectangle_lines_ex(r, 3.0, BORDER);
    if let Some(t) = title {
        d.draw_text(t, r.x as i32 + 14, r.y as i32 + 10, 16, GOLD);
        d.draw_line(
            r.x as i32 + 14,
            r.y as i32 + 30,
            (r.x + r.width) as i32 - 14,
            r.y as i32 + 30,
            Color::new(60, 80, 90, 255),
        );
    }
}

/// Texto com quebra de linha em `max_w` pixels. Devolve a altura ocupada.
pub fn wrapped(
    d: &mut RaylibDrawHandle,
    text: &str,
    x: i32,
    y: i32,
    max_w: i32,
    size: i32,
    col: Color,
) -> i32 {
    let mut line = String::new();
    let mut cy = y;
    for word in text.split_whitespace() {
        let candidate = if line.is_empty() {
            word.to_string()
        } else {
            format!("{line} {word}")
        };
        if d.measure_text(&candidate, size) > max_w && !line.is_empty() {
            d.draw_text(&line, x, cy, size, col);
            cy += size + 4;
            line = word.to_string();
        } else {
            line = candidate;
        }
    }
    if !line.is_empty() {
        d.draw_text(&line, x, cy, size, col);
        cy += size + 4;
    }
    cy - y
}

/// Botão. `selected` destaca (item escolhido), `enabled = false` apaga. Devolve se o mouse está sobre ele.
pub fn button(
    d: &mut RaylibDrawHandle,
    r: Rectangle,
    label: &str,
    selected: bool,
    enabled: bool,
) -> bool {
    let hover = enabled && contains(r, d.get_mouse_position());
    let (bg, fg, border) = match (enabled, selected, hover) {
        (false, _, _) => (
            Color::new(14, 22, 26, 255),
            Color::new(80, 90, 95, 255),
            Color::new(60, 70, 75, 255),
        ),
        (_, true, _) => (Color::new(60, 48, 16, 255), GOLD, GOLD),
        (_, _, true) => (Color::new(26, 44, 52, 255), Color::WHITE, BORDER),
        _ => (PANEL_BG, Color::LIGHTGRAY, Color::new(110, 125, 130, 255)),
    };
    d.draw_rectangle_rec(r, bg);
    d.draw_rectangle_lines_ex(r, 2.0, border);
    let size = 20;
    let w = d.measure_text(label, size);
    d.draw_text(
        label,
        (r.x + r.width / 2.0) as i32 - w / 2,
        (r.y + r.height / 2.0) as i32 - size / 2,
        size,
        fg,
    );
    hover
}
