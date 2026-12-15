//! Sistemas de desenho: leem componentes e desenham. Não alteram o mundo.

use crate::ecs::components::*;
use crate::ecs::cycle::Stroke;
use crate::ecs::systems::kinematics::bump;
use hecs::{Entity, World};
use raylib::prelude::*;
use std::f32::consts::{PI, TAU};

// Paleta curta, no estilo pixel art.
pub const BG: Color = Color::new(13, 29, 33, 255);
pub const ORANGE: Color = Color::new(214, 92, 56, 255);
pub const ORANGE_DARK: Color = Color::new(150, 56, 40, 255);
pub const INTAKE: Color = Color::new(100, 215, 215, 255);
pub const EXHAUST: Color = Color::new(250, 200, 70, 255);
pub const PISTON: Color = Color::new(205, 210, 210, 255);
pub const GREY: Color = Color::new(140, 150, 150, 255);
pub const DARK: Color = Color::new(30, 66, 68, 255);
const OUTLINE: Color = Color::new(8, 16, 20, 255);
const PISTON_SHADE: Color = Color::new(150, 160, 162, 255);
const CASE_FILL: Color = DARK;
pub const GAS_FRESH: Color = Color::new(130, 240, 225, 255);
pub const GAS_BURNING: Color = Color::new(255, 190, 70, 255);
const GAS_BURNING_HOT: Color = Color::new(255, 240, 150, 255);
pub const GAS_SPENT: Color = Color::new(120, 135, 135, 255);

// ---- Visão ----
// A cena é desenhada numa textura pequena e ampliada sem suavização (efeito pixel art).
// Escolha PIXEL e VIEW_SCALE de modo que PX = PIXEL / VIEW_SCALE seja um inteiro: assim os
// elementos desenhados "no grid" caem exatamente em pixels da textura.
/// Lado de cada "pixel" do visual, em pixels reais da janela.
pub const PIXEL: i32 = 3;
/// Ampliação do mundo na tela.
pub const VIEW_SCALE: f32 = 1.5;
/// Ponto do mundo que fica no centro da janela.
const VIEW_CENTER: Vector2 = Vector2 { x: 500.0, y: 480.0 };
/// Tamanho de um pixel da textura, em unidades de mundo.
const PX: f32 = PIXEL as f32 / VIEW_SCALE;
pub const MAX_RPM: f32 = 600.0;

pub fn camera(low_w: u32, low_h: u32) -> Camera2D {
    Camera2D {
        offset: Vector2::new((low_w / 2) as f32, (low_h / 2) as f32),
        target: VIEW_CENTER,
        rotation: 0.0,
        zoom: VIEW_SCALE / PIXEL as f32,
    }
}

/// Converte uma posição da janela (pixels reais) em unidades de mundo.
fn screen_to_world(low_w: u32, low_h: u32, sx: f32, sy: f32) -> Vector2 {
    let cam = camera(low_w, low_h);
    Vector2::new(
        cam.target.x + (sx / PIXEL as f32 - cam.offset.x) / cam.zoom,
        cam.target.y + (sy / PIXEL as f32 - cam.offset.y) / cam.zoom,
    )
}

fn tri(d: &mut RaylibDrawHandle, a: Vector2, b: Vector2, c: Vector2, col: Color) {
    // nas duas orientações, para não depender do sentido dos vértices
    d.draw_triangle(a, b, c, col);
    d.draw_triangle(a, c, b, col);
}

fn quad(d: &mut RaylibDrawHandle, a: Vector2, b: Vector2, c: Vector2, e: Vector2, col: Color) {
    tri(d, a, b, c, col);
    tri(d, a, c, e, col);
}

fn rect(d: &mut RaylibDrawHandle, f: &Frame, x0: f32, h0: f32, x1: f32, h1: f32, col: Color) {
    quad(d, f.p(x0, h0), f.p(x1, h0), f.p(x1, h1), f.p(x0, h1), col);
}

/// Retângulo laranja com hachura diagonal (como o bloco cortado nas referências).
fn hatched(d: &mut RaylibDrawHandle, f: &Frame, x0: f32, h0: f32, x1: f32, h1: f32) {
    rect(d, f, x0 - PX, h0 - PX, x1 + PX, h1 + PX, OUTLINE);
    rect(d, f, x0, h0, x1, h1, ORANGE);
    let w = x1 - x0;
    let mut h = h0 - w;
    while h < h1 {
        // diagonal de (x0, h) a (x1, h + w), cortada para ficar dentro do retângulo
        let (a, b) = ((h).max(h0), (h + w).min(h1));
        if b > a {
            d.draw_line_ex(f.p(x0 + (a - h), a), f.p(x0 + (b - h), b), PX, ORANGE_DARK);
        }
        h += PX * 3.0;
    }
}

fn kind_color(k: ValveKind) -> Color {
    if k == ValveKind::Intake { INTAKE } else { EXHAUST }
}

/// Ordem de desenho = ordem de camadas.
pub fn draw(world: &World, d: &mut RaylibDrawHandle, low_w: u32, low_h: u32) {
    block_fill(world, d);
    block_walls(world, d);
    crankcases(world, d);
    block_openings(world, d);
    chamber(world, d);
    particles(world, d);
    head_cap(world, d);
    rods(world, d);
    pistons(world, d);
    cam_lobes(world, d);
    valves(world, d);
    crank_discs(world, d);
    rpm_gauge(world, d, screen_to_world(low_w, low_h, 900.0, 650.0), 52.0 / VIEW_SCALE, PX);
}

fn cyl_frame(world: &World, cylinder: Entity) -> Option<(Frame, f32, f32)> {
    let f = *world.get::<&Frame>(cylinder).ok()?;
    let c = world.get::<&Cylinder>(cylinder).ok()?;
    Some((f, c.bore, c.deck_h))
}

fn block_fill(world: &World, d: &mut RaylibDrawHandle) {
    for b in world.query::<&Block>().iter() {
        if let Some((f, bore, deck)) = cyl_frame(world, b.cylinder) {
            rect(d, &f, -bore / 2.0, 0.0, bore / 2.0, deck, DARK);
        }
    }
}

/// Gás da câmara: entre a coroa do pistão e o cabeçote, colorido conforme o tempo.
fn chamber(world: &World, d: &mut RaylibDrawHandle) {
    for (c, f) in world.query::<(&Cylinder, &Frame)>().iter() {
        let stroke = c.cycle.stroke(c.phase);
        let gas = match stroke {
            Stroke::Intake => Color::new(100, 215, 215, 22),
            Stroke::Compression => Color::new(100, 215, 215, 40),
            Stroke::Power => Color::new(255, 150, 60, 70),
            Stroke::Exhaust => Color::new(130, 140, 140, 35),
        };
        rect(d, f, -c.bore / 2.0, c.piston_h, c.bore / 2.0, c.deck_h, gas);
        if stroke == Stroke::Power {
            // clarão da combustão enfraquece ao longo do tempo de expansão
            let t = ((c.phase - 2.0 * PI) / PI).clamp(0.0, 1.0);
            let a = ((1.0 - t) * 110.0) as u8;
            rect(d, f, -c.bore / 2.0, c.piston_h, c.bore / 2.0, c.deck_h, Color::new(255, 230, 120, a));
        }
    }
}

fn block_walls(world: &World, d: &mut RaylibDrawHandle) {
    for b in world.query::<&Block>().iter() {
        if let Some((f, bore, deck)) = cyl_frame(world, b.cylinder) {
            for s in [-1.0, 1.0] {
                let (x0, x1) = if s < 0.0 { (-bore / 2.0 - b.wall, -bore / 2.0) } else { (bore / 2.0, bore / 2.0 + b.wall) };
                hatched(d, &f, x0, 10.0, x1, deck + 8.0);
            }
        }
    }
}

fn head_cap(world: &World, d: &mut RaylibDrawHandle) {
    for h in world.query::<&Head>().iter() {
        if let Some((f, bore, deck)) = cyl_frame(world, h.cylinder) {
            hatched(d, &f, -bore / 2.0 - 10.0, deck, bore / 2.0 + 10.0, deck + 8.0);
        }
    }
}

fn rods(world: &World, d: &mut RaylibDrawHandle) {
    for rod in world.query::<&ConRod>().iter() {
        let Ok(pin) = world.get::<&CrankPin>(rod.pin).map(|p| p.pos) else { continue };
        let Ok(piston) = world.get::<&Piston>(rod.piston) else { continue };
        let Ok(f) = world.get::<&Frame>(piston.cylinder) else { continue };
        let end = f.p(0.0, piston.height - 14.0);
        d.draw_line_ex(pin, end, 9.0 + 2.0 * PX, OUTLINE);
        d.draw_line_ex(pin, end, 9.0, GREY);
    }
}

fn pistons(world: &World, d: &mut RaylibDrawHandle) {
    for p in world.query::<&Piston>().iter() {
        let Some((f, bore, _)) = cyl_frame(world, p.cylinder) else { continue };
        let h = p.height;
        let (x0, x1) = (-bore / 2.0 + 2.0, bore / 2.0 - 2.0);
        rect(d, &f, x0 - PX, h - 30.0 - PX, x1 + PX, h + PX, OUTLINE);
        rect(d, &f, x0, h - 30.0, x1, h, PISTON);
        rect(d, &f, x0 + (x1 - x0) * 0.68, h - 30.0, x1, h, PISTON_SHADE); // lado sombreado
        rect(d, &f, x0, h - 8.0, x1, h - 8.0 + PX, GREY);
        rect(d, &f, x0, h - 14.0, x1, h - 14.0 + PX, GREY);
        d.draw_circle_v(f.p(0.0, h - 14.0), 6.0, DARK);
    }
}

fn cam_lobes(world: &World, d: &mut RaylibDrawHandle) {
    for (lobe_e, lobe) in world.query::<(Entity, &CamLobe)>().iter() {
        let f = lobe.frame;
        let kind_col = world
            .query::<&Valve>()
            .iter()
            .find(|v| v.x == lobe.x && v.cylinder == lobe.cylinder)
            .map(|v| kind_color(v.kind))
            .unwrap_or(GREY);
        let center = f.p(lobe.x, lobe.center_h);
        let n = 72;
        let pt = |i: usize| {
            let psi = TAU * i as f32 / n as f32;
            let r = lobe.base + lobe.lift_max * bump(psi as f64, lobe.half_width as f64) as f32;
            let a = psi - lobe.delta - PI / 2.0; // o seguidor fica a -90° (para baixo, no frame local)
            f.p(lobe.x + r * a.cos(), lobe.center_h + r * a.sin())
        };
        let outline_pt = |i: usize| {
            let p = pt(i);
            let v = p - center;
            center + v + v.normalize() * PX
        };
        for i in 0..n {
            tri(d, center, outline_pt(i), outline_pt(i + 1), OUTLINE);
        }
        for i in 0..n {
            tri(d, center, pt(i), pt(i + 1), kind_col);
        }
        d.draw_circle_v(center, 3.5, BG);
        // balancim: liga o fundo da came ao topo da haste da válvula
        let mut valves_q = world.query::<&Valve>();
        let valve = valves_q.iter().find(|v| lobe.linked && v.lobe == lobe_e);
        if let Some(v) = valve
            && let Some((cf, _, deck)) = cyl_frame(world, v.cylinder)
        {
            let stem_top = cf.p(v.x, deck - v.lift + 6.0 + v.stem_len);
            let follower = f.p(lobe.x, lobe.center_h - lobe.base);
            d.draw_line_ex(follower, stem_top, 3.0 + 2.0 * PX, OUTLINE);
            d.draw_line_ex(follower, stem_top, 3.0, GREY);
        }
    }
}

fn valves(world: &World, d: &mut RaylibDrawHandle) {
    for v in world.query::<&Valve>().iter() {
        let Some((f, _, deck)) = cyl_frame(world, v.cylinder) else { continue };
        let col = kind_color(v.kind);
        let head = deck - v.lift; // a válvula abre para dentro do cilindro
        let top = head + 6.0 + v.stem_len;
        d.draw_line_ex(f.p(v.x, head), f.p(v.x, top), 4.0 + 2.0 * PX, OUTLINE);
        quad(d, f.p(v.x - 12.0 - PX, head - 3.0 - PX), f.p(v.x + 12.0 + PX, head - 3.0 - PX), f.p(v.x + 7.0 + PX, head + 3.0 + PX), f.p(v.x - 7.0 - PX, head + 3.0 + PX), OUTLINE);
        d.draw_line_ex(f.p(v.x, head), f.p(v.x, top), 4.0, col);
        quad(d, f.p(v.x - 12.0, head - 3.0), f.p(v.x + 12.0, head - 3.0), f.p(v.x + 7.0, head + 3.0), f.p(v.x - 7.0, head + 3.0), col);
        d.draw_circle_v(f.p(v.x, top), 3.5, col);
    }
}

fn crank_discs(world: &World, d: &mut RaylibDrawHandle) {
    for (shaft, disc, pos) in world.query::<(Entity, &CrankDisc, &Position)>().iter() {
        d.draw_circle_v(pos.0, disc.radius + PX, OUTLINE);
        d.draw_circle_v(pos.0, disc.radius, Color::new(190, 190, 190, 255));
        d.draw_circle_v(pos.0, disc.radius * 0.6, Color::new(120, 120, 120, 255));
        for p in world.query::<&CrankPin>().iter() {
            if p.shaft == shaft {
                d.draw_circle_v(p.pos, 12.0 + PX, OUTLINE);
                d.draw_circle_v(p.pos, 12.0, Color::new(220, 220, 220, 255));
            }
        }
        d.draw_circle_v(pos.0, 12.0, DARK);
    }
}

/// Partículas de gás, desenhadas como quadrados de 1 "pixel" alinhados à grade.
fn particles(world: &World, d: &mut RaylibDrawHandle) {
    for p in world.query::<&Particle>().iter() {
        let Ok(f) = world.get::<&Frame>(p.cylinder) else { continue };
        let Ok(c) = world.get::<&Cylinder>(p.cylinder) else { continue };
        let pos = f.p(p.x, c.piston_h + p.r * (c.deck_h - c.piston_h));
        let (x, y) = ((pos.x / PX).floor() * PX, (pos.y / PX).floor() * PX);
        let col = match p.kind {
            GasKind::Fresh => GAS_FRESH,
            GasKind::Burning => {
                // alterna entre dois tons conforme a posição, para cintilar
                if ((x + y) / PX) as i32 % 2 == 0 { GAS_BURNING } else { GAS_BURNING_HOT }
            }
            GasKind::Spent => GAS_SPENT,
        };
        d.draw_rectangle(x as i32, y as i32, PX as i32, PX as i32, col);
    }
}

/// Medidor de RPM circular. `c` e `radius` na unidade do desenho atual; `px` = espessura de 1 pixel.
pub fn rpm_gauge(world: &World, d: &mut RaylibDrawHandle, c: Vector2, radius: f32, px: f32) {
    let Some(rpm) = world.query::<&Spin>().iter().next().map(|s| s.rpm) else { return };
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
        d.draw_line_ex(pt(a, 0.82), pt(a, 0.95), px, if i >= 9 { ORANGE } else { PISTON });
    }
    let a = a0 + sweep * (rpm / MAX_RPM).clamp(0.0, 1.0);
    d.draw_line_ex(c, pt(a, 0.78), px, Color::new(240, 120, 170, 255));
    d.draw_circle_v(c, px * 1.5, PISTON);
}

/// Cárter: anel laranja hachurado em volta do virabrequim, com o interior escuro.
fn crankcases(world: &World, d: &mut RaylibDrawHandle) {
    for case in world.query::<&Crankcase>().iter() {
        let Ok(c) = world.get::<&Position>(case.shaft).map(|p| p.0) else { continue };
        let outer = case.radius + case.wall;
        d.draw_circle_v(c, outer + PX, OUTLINE);
        d.draw_circle_v(c, outer, ORANGE);
        // hachura: cordas diagonais do círculo externo
        let (dir, n) = (Vector2::new(1.0, 1.0).normalize(), Vector2::new(-1.0, 1.0).normalize());
        let mut off = -outer + PX;
        while off < outer {
            let half = (outer * outer - off * off).sqrt();
            d.draw_line_ex(c + n * off - dir * half, c + n * off + dir * half, PX, ORANGE_DARK);
            off += PX * 3.0;
        }
        d.draw_circle_v(c, case.radius + PX, OUTLINE);
        d.draw_circle_v(c, case.radius, CASE_FILL);
    }
}

/// Abre o cárter para dentro do cilindro (o anel não fecha a boca do cilindro).
fn block_openings(world: &World, d: &mut RaylibDrawHandle) {
    for b in world.query::<&Block>().iter() {
        let Some((f, bore, _)) = cyl_frame(world, b.cylinder) else { continue };
        if world.query::<&Crankcase>().iter().next().is_some() {
            rect(d, &f, -bore / 2.0, 40.0, bore / 2.0, 100.0, CASE_FILL);
        }
    }
}
