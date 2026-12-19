//! HUD da simulação: título do motor, controles, legenda e RPM. O configurador fica em
//! `configurator.rs`.

use super::{
    Layout,
    widgets::{GOLD, RED, TEAL, centered, panel},
};
use crate::{
    assembly::AssemblyLine,
    ecu::{self, Operating, Specs, Throttle, Tune, revs::Revs},
};
use raylib::prelude::*;

/// Desenha o HUD por cima da cena.
#[allow(clippy::too_many_arguments)]
pub fn draw(
    d: &mut RaylibDrawHandle,
    layout: &Layout,
    line: &AssemblyLine,
    revs: &Revs,
    throttle: &Throttle,
    tune: &Tune,
    paused: bool,
    fps: u32,
) {
    title(d, layout.title, line);
    fps_label(d, layout.title, fps);
    controls(d, layout.controls);
    specs(d, layout.specs, line, revs);
    performance(d, layout.perf, line, revs, throttle, tune);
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
    centered(
        d,
        &name,
        cx,
        area.y as i32 + 12 + (34 - size) / 2,
        size,
        GOLD,
    );
    centered(
        d,
        &line.units_text(),
        cx,
        area.y as i32 + 54,
        16,
        Color::WHITE,
    );
}

fn controls(d: &mut RaylibDrawHandle, area: Rectangle) {
    let lines = [
        ("up/down", "RPM (real)"),
        ("space", "pause"),
        ("mouse", "orbit, zoom"),
        ("w / s", "throttle"),
        ("r", "camera"),
        ("t / p", "engine, param"),
        ("< / >", "change value"),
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
    centered(
        d,
        &format!("{fps} FPS"),
        (title.x + title.width / 2.0) as i32,
        (title.y + title.height) as i32 + 6,
        14,
        color,
    );
}

fn rpm_box(d: &mut RaylibDrawHandle, area: Rectangle, revs: &Revs, paused: bool) {
    panel(d, area, None);
    let label = if paused {
        "PAUSED".to_string()
    } else {
        format!("{:.0} RPM", revs.rpm())
    };
    let (cx, y) = ((area.x + area.width / 2.0) as i32, area.y as i32);
    centered(d, &label, cx, y + 5, 22, RED);
    // a animação não acompanha o giro real
    centered(
        d,
        &format!("animation x1/{:.0}", revs.slowdown()),
        cx,
        y + 31,
        12,
        Color::LIGHTGRAY,
    );
}

/// Cilindrada e medidas derivadas (`ecu::specs`), com a velocidade do pistão no RPM de agora.
fn specs(d: &mut RaylibDrawHandle, area: Rectangle, line: &AssemblyLine, revs: &Revs) {
    panel(d, area, Some("SPECS"));
    let rows: Vec<(String, String)> = match line.specs() {
        Specs::Piston(p) => vec![
            (
                "displacement".into(),
                format!("{:.0} cc", p.displacement_cc()),
            ),
            ("".into(), format!("{:.2} L", p.displacement_cc() / 1000.0)),
            (
                "per cylinder".into(),
                format!("{:.0} cc", p.swept_volume() / 1000.0),
            ),
            (
                "bore x stroke".into(),
                format!("{:.0} x {:.0}", p.bore, p.stroke),
            ),
            (
                "bore / stroke".into(),
                format!("{:.2}", p.bore_stroke_ratio()),
            ),
            ("rod / crank r".into(), format!("{:.2}", p.rod_ratio())),
            ("compression".into(), format!("{:.1} : 1", p.compression)),
            (
                "chamber".into(),
                format!("{:.1} cc", p.clearance_volume() / 1000.0),
            ),
            (
                "piston speed".into(),
                format!("{:.1} m/s", p.mean_piston_speed(revs.rpm())),
            ),
            ("turbo".into(), charger_text(p.boost_kpa)),
            ("supercharger".into(), charger_text(p.sc_kpa)),
        ],
        Specs::Rotary(r) => vec![
            ("geometric".into(), format!("{:.0} cc", r.displacement_cc())),
            ("rated x2".into(), format!("{:.0} cc", r.equivalent_cc())),
            (
                "thermodyn. x3".into(),
                format!("{:.0} cc", r.thermodynamic_cc()),
            ),
            (
                "per chamber".into(),
                format!("{:.0} cc", r.chamber_volume() / 1000.0),
            ),
            ("R / e".into(), format!("{:.2}", r.k_ratio())),
            ("compression".into(), format!("{:.1} : 1", r.compression)),
            (
                "chamber".into(),
                format!("{:.1} cc", r.clearance_volume() / 1000.0),
            ),
            ("turbo".into(), charger_text(r.boost_kpa)),
            ("supercharger".into(), charger_text(r.sc_kpa)),
        ],
    };
    let (x, y, w) = (area.x as i32, area.y as i32, area.width as i32);
    for (i, (label, value)) in rows.iter().enumerate() {
        let ly = y + 40 + 18 * i as i32;
        d.draw_text(label, x + 14, ly, 14, Color::GRAY);
        let vw = d.measure_text(value, 14);
        d.draw_text(value, x + w - 14 - vw, ly, 14, Color::WHITE);
    }
}

/// Torque, potência e o resto do desempenho no RPM e na borboleta de agora (`ecu::performance`), com
/// as curvas de torque e potência de marcha lenta à linha vermelha. Cada curva é normalizada pelo
/// próprio máximo; o texto embaixo diz os picos.
fn performance(
    d: &mut RaylibDrawHandle,
    area: Rectangle,
    line: &AssemblyLine,
    revs: &Revs,
    throttle: &Throttle,
    tune: &Tune,
) {
    let specs = line.specs();
    let now = ecu::operating_point(specs, tune, revs.rpm(), throttle.opening());
    panel(d, area, Some("PERFORMANCE"));
    let (x, y, w, h) = (
        area.x as i32,
        area.y as i32,
        area.width as i32,
        area.height as i32,
    );
    let thr = format!("throttle {:.0}%", throttle.opening() * 100.0);
    d.draw_text(
        &thr,
        x + w - 14 - d.measure_text(&thr, 14),
        y + 10,
        14,
        Color::LIGHTGRAY,
    );

    let bsfc = now
        .bsfc_g_kwh()
        .map_or("-".to_string(), |b| format!("{b:.0} g/kWh"));
    let mut rows = vec![
        ("torque", format!("{:.0} Nm", now.torque_nm), GOLD),
        (
            "power",
            format!("{:.0} hp  {:.0} kW", now.power_hp(), now.power_kw),
            TEAL,
        ),
        (
            "BMEP",
            format!("{:.1} bar", now.bmep_kpa / 100.0),
            Color::WHITE,
        ),
        (
            "MAP",
            if now.boost_kpa > 0.5 {
                format!("{:.0} kPa  +{:.2} bar", now.map_kpa, now.boost_kpa / 100.0)
            } else {
                format!("{:.0} kPa", now.map_kpa)
            },
            if now.boost_kpa > 0.5 {
                GOLD
            } else {
                Color::WHITE
            },
        ),
        (
            "air/fuel",
            format!("{:.0} / {:.1} g/s", now.air_g_s, now.fuel_g_s),
            Color::WHITE,
        ),
        (
            "charge air",
            format!("{:.0} C", now.charge_temp_k - 273.15),
            Color::WHITE,
        ),
        ("lambda", format!("{:.2}", now.lambda), Color::WHITE),
        ("BSFC", bsfc, Color::WHITE),
    ];
    if specs.sc_kpa() > 0.0 {
        rows.push(("blower drag", format!("{:.1} kW", now.sc_power_kw), RED));
    }
    let col = 214.min(w / 2);
    for (i, (label, value, color)) in rows.iter().enumerate() {
        let ly = y + 38 + 15 * i as i32;
        d.draw_text(label, x + 14, ly, 14, Color::GRAY);
        d.draw_text(
            value,
            x + col - 10 - d.measure_text(value, 14),
            ly,
            14,
            *color,
        );
    }
    curves(
        d,
        Rectangle::new(
            (x + col + 4) as f32,
            (y + 40) as f32,
            (w - col - 18) as f32,
            (h - 40 - 32) as f32,
        ),
        specs,
        throttle,
        tune,
        &now,
    );
}

/// As curvas de torque (dourada) e potência (azul) com o RPM de agora marcado.
fn curves(
    d: &mut RaylibDrawHandle,
    g: Rectangle,
    specs: &Specs,
    throttle: &Throttle,
    tune: &Tune,
    now: &Operating,
) {
    use ecu::revs::{IDLE, REDLINE};
    let points = ecu::curve(specs, tune, throttle.opening(), IDLE, REDLINE, 48);
    let Some((tq, pw)) = ecu::peaks(&points) else {
        return;
    };
    d.draw_rectangle_lines_ex(g, 1.0, Color::new(60, 80, 90, 255));
    let (t_max, p_max) = (tq.torque_nm.max(1e-3), pw.power_kw.max(1e-3));
    let at = |rpm: f32, v: f32| {
        let (fx, fy) = ((rpm - IDLE) / (REDLINE - IDLE), (v.clamp(0.0, 1.0)));
        Vector2::new(
            g.x + fx * g.width,
            g.y + g.height - fy * (g.height - 4.0) - 2.0,
        )
    };
    for pair in points.windows(2) {
        d.draw_line_ex(
            at(pair[0].rpm, pair[0].torque_nm / t_max),
            at(pair[1].rpm, pair[1].torque_nm / t_max),
            2.0,
            GOLD,
        );
        d.draw_line_ex(
            at(pair[0].rpm, pair[0].power_kw / p_max),
            at(pair[1].rpm, pair[1].power_kw / p_max),
            2.0,
            TEAL,
        );
    }
    // o RPM de agora
    // abaixo da marcha lenta o RPM sai do gráfico: a marca fica na borda
    let marked = now.rpm.clamp(IDLE, REDLINE);
    let (top, bottom) = (at(marked, 1.0), at(marked, 0.0));
    d.draw_line_ex(top, bottom, 1.0, RED);
    d.draw_circle_v(at(marked, now.torque_nm / t_max), 3.0, GOLD);
    d.draw_circle_v(at(marked, now.power_kw / p_max), 3.0, TEAL);
    let (tx, ty) = (g.x as i32, (g.y + g.height) as i32 + 3);
    d.draw_text(
        &format!("peak torque {:.0} Nm @ {:.0}", tq.torque_nm, tq.rpm),
        tx,
        ty,
        12,
        GOLD,
    );
    d.draw_text(
        &format!("peak power {:.0} hp @ {:.0}", pw.power_hp(), pw.rpm),
        tx,
        ty + 14,
        12,
        TEAL,
    );
}

fn charger_text(boost_kpa: f32) -> String {
    if boost_kpa > 0.0 {
        format!("{:.1} bar", boost_kpa / 100.0)
    } else {
        "none".into()
    }
}
