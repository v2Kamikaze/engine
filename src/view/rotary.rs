//! Vista 2D do rotativo: carcaça, câmaras coloridas pelo tempo em que estão, rotor e eixo.
//! Só o primeiro rotor aparece (os outros estão atrás dele no mesmo plano); a vista
//! isométrica mostra todos.

use super::flat::{BG, EXHAUST, GAS_BURNING, GAS_FRESH, GAS_SPENT, GREY, INTAKE, ORANGE, ORANGE_DARK, PISTON};
use crate::ecs::*;
use hecs::{Entity, World};
use std::{collections::HashMap, f32::consts::TAU};
use raylib::prelude::*;

const CHAMBER: Color = Color::new(8, 18, 22, 255);
const GEAR: Color = Color::new(60, 70, 72, 255);
const WALL: f32 = 12.0;
const SEGMENTS: usize = 18;

const FLASH: Color = Color::new(255, 245, 170, 255);
const GAS_HOT: Color = Color::new(255, 240, 150, 255);
const PLUG: Color = Color::new(200, 205, 205, 255);
/// A faísca e a chama do começo da expansão, em graus de eixo depois da ignição.
const FLASH_DEG: f32 = 40.0;
/// Quanto os canais de admissão e escape saem da carcaça.
const PORT_LENGTH: f32 = 44.0;

/// Fundo da câmara: escuro como o interior de um cilindro; quem mostra o tempo do ciclo é o gás.
/// Só o clarão da ignição pinta a câmara.
pub fn chamber_color(chamber: &Chamber) -> Color {
    let phase = chamber.phase.to_degrees();
    if chamber.cycle.stroke(chamber.phase) == Stroke::Power && phase < 540.0 + FLASH_DEG {
        // o clarão enfraquece até o fim do intervalo
        let k = 0.9 - 0.6 * (phase - 540.0) / FLASH_DEG;
        Color::new((FLASH.r as f32 * k) as u8, (FLASH.g as f32 * k) as u8, (FLASH.b as f32 * k) as u8, 255)
    } else {
        CHAMBER
    }
}

/// Alguma câmara está no clarão da ignição (a vela faísca).
pub fn sparking(world: &World) -> bool {
    world.query::<&Chamber>().iter().any(|c| {
        let phase = c.phase.to_degrees();
        c.cycle.stroke(c.phase) == Stroke::Power && phase < 540.0 + FLASH_DEG
    })
}

/// Cor de uma partícula de gás.
pub fn gas_color(kind: GasKind, flicker: bool) -> Color {
    match kind {
        GasKind::Fresh => GAS_FRESH,
        GasKind::Burning if flicker => GAS_BURNING,
        GasKind::Burning => GAS_HOT,
        GasKind::Spent => GAS_SPENT,
    }
}

fn tri(d: &mut RaylibDrawHandle, a: Vector2, b: Vector2, c: Vector2, col: Color) {
    // nas duas orientações, para não depender do sentido dos vértices
    d.draw_triangle(a, b, c, col);
    d.draw_triangle(a, c, b, col);
}

/// Preenche um polígono em estrela em volta de `center`.
fn fan(d: &mut RaylibDrawHandle, center: Vector2, ring: &[Vector2], col: Color) {
    for i in 0..ring.len() {
        tri(d, center, ring[i], ring[(i + 1) % ring.len()], col);
    }
}

pub fn draw(world: &World, d: &mut RaylibDrawHandle) {
    let Some((rotor_e, rotor)) = world
        .query::<(Entity, &WankelRotor)>()
        .iter()
        .min_by(|a, b| a.1.z.total_cmp(&b.1.z))
        .map(|(e, r)| (e, (r.shaft, r.shape, r.center, r.angle)))
    else {
        return;
    };
    let (shaft, shape, center, alpha) = rotor;
    let Ok(origin) = world.get::<&Position>(shaft).map(|p| p.0) else { return };
    let alpha = alpha as f32;

    // carcaça: parede laranja por fora, interior escuro
    let outline: Vec<Vector2> = shape.housing_outline(96).into_iter().map(|p| origin + p).collect();
    let outer: Vec<Vector2> = outline.iter().map(|&p| origin + (p - origin) * (1.0 + WALL / (p - origin).length())).collect();
    fan(d, origin, &outer, ORANGE);
    for i in 0..outer.len() {
        d.draw_line_ex(outer[i], outer[(i + 1) % outer.len()], 2.0, ORANGE_DARK);
    }
    // aletas de refrigeração
    for i in (0..outline.len()).step_by(2) {
        let dir = (outer[i] - origin).normalize();
        d.draw_line_ex(outer[i], outer[i] + dir * 7.0, 2.0, ORANGE_DARK);
    }
    fan(d, origin, &outline, BG);

    ports(d, &shape, origin, sparking(world));

    // câmaras
    for chamber in world.query::<&Chamber>().iter().filter(|c| c.rotor == rotor_e) {
        let (housing, flank) = shape.chamber_sides(origin, center - origin, alpha, chamber.face, SEGMENTS);
        let col = chamber_color(chamber);
        for i in 0..SEGMENTS {
            tri(d, housing[i], housing[i + 1], flank[i + 1], col);
            tri(d, housing[i], flank[i + 1], flank[i], col);
        }
    }

    // rotor, com o rebaixo de combustão em cada face
    let rel = center - origin;
    let ring: Vec<Vector2> = shape.rotor_outline(rel, alpha, SEGMENTS).into_iter().map(|p| origin + p).collect();
    fan(d, center, &ring, GREY);
    for k in 0..3 {
        pocket(d, &shape, origin, rel, alpha, k);
    }
    for i in 0..ring.len() {
        d.draw_line_ex(ring[i], ring[(i + 1) % ring.len()], 2.0, PISTON);
    }
    // vedações nos apexes (e uma linha de vedação em cada ponta, vista de frente)
    for j in 0..3 {
        d.draw_circle_v(origin + shape.apex(rel, alpha, j), 4.5, PISTON);
        d.draw_circle_v(origin + shape.apex(rel, alpha, j), 2.0, ORANGE_DARK);
    }
    // furo do rotor com a engrenagem interna (gira com o rotor)
    d.draw_circle_v(center, ROTOR_GEAR_R + 3.0, BG);
    teeth(d, center, ROTOR_GEAR_R - 3.0, ROTOR_GEAR_R + 2.0, ROTOR_GEAR_TEETH, alpha, GEAR);
    // a excêntrica no eixo, a engrenagem fixa da carcaça por cima e o eixo no centro
    d.draw_circle_v(center, 37.0, GREY);
    d.draw_circle_v(center, 6.0, ORANGE_DARK);
    d.draw_circle_v(origin, FIXED_GEAR_R - 3.0, GEAR);
    teeth(d, origin, FIXED_GEAR_R - 3.0, FIXED_GEAR_R + 2.0, FIXED_GEAR_TEETH, 0.0, PISTON);
    // gás: acompanha a câmara em que está
    let faces: HashMap<Entity, usize> = world.query::<(Entity, &Chamber)>().iter().filter(|(_, c)| c.rotor == rotor_e).map(|(e, c)| (e, c.face)).collect();
    for g in world.query::<&RotaryGas>().iter() {
        let Some(&face) = faces.get(&g.chamber) else { continue };
        let at = shape.chamber_point(origin, rel, alpha, face, g.s, g.t);
        let (x, y) = ((at.x / 2.0).floor() * 2.0, (at.y / 2.0).floor() * 2.0);
        d.draw_rectangle(x as i32, y as i32, 2, 2, gas_color(g.kind, ((x + y) / 2.0) as i32 % 2 == 0));
    }
    // eixo: o centro da carcaça, e o raio da excêntrica
    d.draw_line_ex(origin, center, 4.0, ORANGE_DARK);
    d.draw_circle_v(origin, 9.0, PISTON);
}

/// Rebaixo de combustão: um recuo raso no meio de cada face do rotor.
fn pocket(d: &mut RaylibDrawHandle, shape: &RotorShape, origin: Vector2, rel: Vector2, alpha: f32, k: usize) {
    const STEPS: usize = 10;
    let point = |s: f32| {
        let on = shape.flank_point(rel, alpha, k, s);
        let inward = (rel - on).normalize();
        // o recuo é mais fundo no meio da face
        let depth = 3.0 + 8.0 * (std::f32::consts::PI * (s - 0.2) / 0.6).sin().max(0.0);
        (origin + on + inward * 2.0, origin + on + inward * depth)
    };
    for i in 0..STEPS {
        let (s0, s1) = (0.2 + 0.6 * i as f32 / STEPS as f32, 0.2 + 0.6 * (i + 1) as f32 / STEPS as f32);
        let ((a0, b0), (a1, b1)) = (point(s0), point(s1));
        tri(d, a0, a1, b1, GEAR);
        tri(d, a0, b1, b0, GEAR);
    }
}

/// Dentes de uma engrenagem: traços entre os raios `r0` e `r1`, girados `angle`.
fn teeth(d: &mut RaylibDrawHandle, center: Vector2, r0: f32, r1: f32, count: usize, angle: f32, color: Color) {
    for i in 0..count {
        let a = angle + TAU * i as f32 / count as f32;
        let dir = Vector2::new(a.cos(), a.sin());
        d.draw_line_ex(center + dir * r0, center + dir * r1, 2.0, color);
    }
}

/// Os canais de admissão e escape e a vela, na carcaça.
fn ports(d: &mut RaylibDrawHandle, shape: &RotorShape, origin: Vector2, spark: bool) {
    let out = |deg: f32| {
        let p = origin + shape.housing_point(deg.to_radians());
        (p, (p - origin).normalize())
    };
    for (deg, color) in [(INTAKE_PORT_DEG, INTAKE), (EXHAUST_PORT_DEG, EXHAUST)] {
        let (p, dir) = out(deg);
        d.draw_line_ex(p - dir * 3.0, p + dir * WALL, 20.0, BG);
        d.draw_line_ex(p + dir * WALL, p + dir * (WALL + PORT_LENGTH), 24.0, ORANGE_DARK);
        d.draw_line_ex(p + dir * WALL, p + dir * (WALL + PORT_LENGTH), 18.0, color);
    }
    for deg in PLUG_DEGS {
        let (p, dir) = out(deg);
        d.draw_line_ex(p + dir * WALL * 0.5, p + dir * (WALL + 20.0), 7.0, PLUG);
        if spark {
            d.draw_circle_v(p - dir * 4.0, 7.0, FLASH);
        }
    }
}
