//! Medidor de RPM circular, desenhado por cima da cena.

use super::palette::{BG, GREY, ORANGE, PISTON};
use crate::ecu::revs::{GAUGE_MAX, REDLINE};
use raylib::prelude::*;
use std::f32::consts::TAU;

/// Espessura dos traços do medidor, em pixels da janela.
pub const LINE: f32 = 3.0;

/// Medidor de RPM circular. `c` e `radius` na unidade do desenho atual; `px` = espessura de 1 pixel.
pub fn rpm_gauge(rpm: f32, d: &mut RaylibDrawHandle, c: Vector2, radius: f32, px: f32) {
    let pt = |a: f32, k: f32| Vector2::new(c.x + a.cos() * radius * k, c.y + a.sin() * radius * k);
    // arco de 270° (de 135° a 405°, em coordenadas de tela, y para baixo)
    let (a0, sweep) = (135f32.to_radians(), 270f32.to_radians());
    d.draw_circle_v(c, radius + px, BG);
    let n = 48;
    for i in 0..n {
        let (a, b) = (TAU * i as f32 / n as f32, TAU * (i + 1) as f32 / n as f32);
        d.draw_line_ex(pt(a, 1.0), pt(b, 1.0), px, GREY);
    }
    for i in 0..=10 {
        let a = a0 + sweep * i as f32 / 10.0;
        d.draw_line_ex(
            pt(a, 0.82),
            pt(a, 0.95),
            px,
            if i as f32 / 10.0 >= REDLINE / GAUGE_MAX {
                ORANGE
            } else {
                PISTON
            },
        );
    }
    let a = a0 + sweep * (rpm / GAUGE_MAX).clamp(0.0, 1.0);
    d.draw_line_ex(c, pt(a, 0.78), px, Color::new(240, 120, 170, 255));
    d.draw_circle_v(c, px * 1.5, PISTON);
}
