//! Converte as entidades do mundo numa malha 3D. Só lê; não altera o mundo.

use super::mesh::{Caps, Dot, Facing, Mesh};
use crate::ecs::components::*;
use crate::view::flat::{DARK, EXHAUST, GAS_BURNING, GAS_FRESH, GAS_SPENT, GREY, INTAKE, ORANGE, PISTON};
use crate::ecs::systems::kinematics::bump;
use hecs::{Entity, World};
use raylib::prelude::*;
use std::collections::{HashMap, HashSet};
use std::f32::consts::{PI, TAU};

const SHAFT: Color = Color::new(90, 102, 104, 255);
const COPPER: Color = Color::new(196, 112, 72, 255);
const INTAKE_PIPE: Color = Color::new(96, 140, 150, 255);
const COVER_INSIDE: Color = Color::new(110, 48, 36, 255);
const SPRING: Color = Color::new(176, 182, 182, 255);

/// Ponto do plano do motor (tela, y para baixo) para o mundo 3D (y para cima).
fn p3(p: Vector2, z: f32) -> Vector3 {
    Vector3::new(p.x, -p.y, z)
}

fn flip(p: Vector2) -> Vector2 {
    Vector2::new(p.x, -p.y)
}

struct Cyl {
    f: Frame,
    bore: f32,
    deck: f32,
    z: f32,
}

fn cyl_of(world: &World, e: Entity) -> Option<Cyl> {
    let f = *world.get::<&Frame>(e).ok()?;
    let c = world.get::<&Cylinder>(e).ok()?;
    Some(Cyl { f, bore: c.bore, deck: c.deck_h, z: c.z })
}

pub fn build(world: &World) -> Mesh {
    let mut m = Mesh::default();
    let walls: HashMap<Entity, f32> = world.query::<&Block>().iter().map(|b| (b.cylinder, b.wall)).collect();
    let heads: HashSet<Entity> = world.query::<&Head>().iter().map(|h| h.cylinder).collect();
    let kinds: HashMap<(Entity, u32), ValveKind> =
        world.query::<&Valve>().iter().map(|v| ((v.cylinder, v.x.to_bits()), v.kind)).collect();

    // Faixa de Z coberta pelos cilindros de cada moente.
    let mut pin_span: HashMap<Entity, (f32, f32)> = HashMap::new();
    for c in world.query::<&Cylinder>().iter() {
        let s = pin_span.entry(c.pin).or_insert((c.z, c.z));
        s.0 = s.0.min(c.z);
        s.1 = s.1.max(c.z);
    }

    // ---- Cilindros: interior (corte), aletas e cabeçote ----
    for (e, c) in world.query::<(Entity, &Cylinder)>().iter() {
        let Some(cy) = cyl_of(world, e) else { continue };
        let (f, z, r) = (cy.f, c.z, c.bore / 2.0);
        m.cylinder(p3(f.p(0.0, 40.0), z), p3(f.p(0.0, cy.deck), z), r, DARK, Facing::Back, Caps::None);
        if let Some(&wall) = walls.get(&e) {
            // parede em corte: só as bordas laterais aparecem, o interior fica visível
            m.cylinder(p3(f.p(0.0, 40.0), z), p3(f.p(0.0, cy.deck), z), r + wall, ORANGE, Facing::Rim(0.5), Caps::None);
            let mut h = 56.0;
            while h < cy.deck - 8.0 {
                m.cylinder(p3(f.p(0.0, h), z), p3(f.p(0.0, h + 4.0), z), r + wall + 3.0, ORANGE, Facing::Rim(0.5), Caps::None);
                h += 20.0;
            }
        }
    }

    // ---- Pistões e bielas ----
    for p in world.query::<&Piston>().iter() {
        let Some(cy) = cyl_of(world, p.cylinder) else { continue };
        let (f, h, r) = (cy.f, p.height, cy.bore / 2.0 - 2.0);
        m.cylinder(p3(f.p(0.0, h - 30.0), cy.z), p3(f.p(0.0, h), cy.z), r, PISTON, Facing::Front, Caps::Both);
        for ring_h in [h - 8.0, h - 14.0] {
            m.cylinder(p3(f.p(0.0, ring_h), cy.z), p3(f.p(0.0, ring_h + 3.0), cy.z), r + 1.0, GREY, Facing::Front, Caps::Both);
        }
    }
    for rod in world.query::<&ConRod>().iter() {
        let Ok(pin) = world.get::<&CrankPin>(rod.pin).map(|p| p.pos) else { continue };
        let Ok(cyl) = world.get::<&Piston>(rod.piston).map(|p| (p.cylinder, p.height)) else { continue };
        let Some(cy) = cyl_of(world, cyl.0) else { continue };
        let end = cy.f.p(0.0, cyl.1 - 14.0);
        let dir = (end - pin).normalize();
        let nrm = Vector2::new(-dir.y, dir.x) * 4.5;
        let outline = [pin + nrm, end + nrm, end - nrm, pin - nrm].map(flip);
        m.prism(&outline, cy.z - 4.0, cy.z + 4.0, GREY);
        m.cylinder(p3(pin, cy.z - 6.0), p3(pin, cy.z + 6.0), 8.0, GREY, Facing::Front, Caps::Both);
        m.cylinder(p3(end, cy.z - 6.0), p3(end, cy.z + 6.0), 6.0, DARK, Facing::Front, Caps::Both);
    }

    // ---- Cabeçote: agrupa por comando de válvulas (uma bancada) ----
    struct Bank {
        f: Frame,
        deck: f32,
        half_w: f32,
        zmin: f32,
        zmax: f32,
        center_h: f32,
        reach: f32,
        intake_x: f32,
        exhaust_x: f32,
    }
    let mut banks: HashMap<Entity, Bank> = HashMap::new();
    // Um eixo de comando por (comando, posição lateral); percorre os cilindros da bancada.
    struct Shaft {
        f: Frame,
        x: f32,
        center_h: f32,
        zmin: f32,
        zmax: f32,
        kind: ValveKind,
    }
    let mut shafts: HashMap<(Entity, u32), Shaft> = HashMap::new();
    for lobe in world.query::<&CamLobe>().iter() {
        let Some(cy) = cyl_of(world, lobe.cylinder) else { continue };
        if !heads.contains(&lobe.cylinder) {
            continue;
        }
        let cy = Cyl { f: lobe.frame, bore: cy.bore, deck: cy.deck, z: lobe.z };
        let kind = kinds.get(&(lobe.cylinder, lobe.x.to_bits())).copied().unwrap_or(ValveKind::Intake);
        let b = banks.entry(lobe.camshaft).or_insert(Bank {
            f: cy.f,
            deck: cy.deck,
            half_w: lobe.cover_half_w,
            zmin: cy.z,
            zmax: cy.z,
            center_h: lobe.center_h,
            reach: lobe.base + lobe.lift_max,
            intake_x: 0.0,
            exhaust_x: 0.0,
        });
        b.zmin = b.zmin.min(cy.z);
        b.zmax = b.zmax.max(cy.z);
        b.half_w = b.half_w.max(lobe.cover_half_w);
        if kind == ValveKind::Intake { b.intake_x = lobe.x } else { b.exhaust_x = lobe.x }
        let s = shafts.entry((lobe.camshaft, lobe.x.to_bits())).or_insert(Shaft {
            f: cy.f,
            x: lobe.x,
            center_h: lobe.center_h,
            zmin: cy.z,
            zmax: cy.z,
            kind,
        });
        s.zmin = s.zmin.min(cy.z);
        s.zmax = s.zmax.max(cy.z);
    }
    for b in banks.values() {
        let f = b.f;
        let w = b.half_w;
        let (z0, z1) = (b.zmin - w, b.zmax + w);
        // corpo do cabeçote
        let body = [f.p(-w, b.deck), f.p(w, b.deck), f.p(w, b.deck + 18.0), f.p(-w, b.deck + 18.0)].map(flip);
        m.prism(&body, z0, z1, ORANGE);
        // tampa de válvulas em corte: interior escuro + só as bordas por fora
        let top = b.center_h + b.reach + 10.0;
        let cover = [f.p(-w, b.deck + 18.0), f.p(w, b.deck + 18.0), f.p(w, top), f.p(-w, top)].map(flip);
        m.prism_facing(&cover, z0, z1, COVER_INSIDE, Facing::Back);
        // moldura: barras nas arestas (as faces ficam abertas para mostrar as cames)
        let corners = [f.p(-w, b.deck + 18.0), f.p(w, b.deck + 18.0), f.p(w, top), f.p(-w, top)];
        for i in 0..4 {
            let (p, q) = (corners[i], corners[(i + 1) % 4]);
            m.cylinder(p3(p, z0), p3(p, z1), 2.4, ORANGE, Facing::Front, Caps::Both);
            for z in [z0, z1] {
                m.cylinder(p3(p, z), p3(q, z), 2.4, ORANGE, Facing::Front, Caps::Both);
            }
        }
        // dutos e coletores: escape (cobre) e admissão
        for (x, color) in [(b.exhaust_x, COPPER), (b.intake_x, INTAKE_PIPE)] {
            let out = x * 3.4;
            let collector = f.p(out, b.deck + 12.0);
            m.cylinder(p3(collector, z0 - 24.0), p3(collector, z1 + 24.0), 11.0, color, Facing::Front, Caps::Both);
        }
    }
    for sh in shafts.values() {
        let col = if sh.kind == ValveKind::Intake { INTAKE } else { EXHAUST };
        let c = sh.f.p(sh.x, sh.center_h);
        let w = 63.0;
        let (z0, z1) = (sh.zmin - w - 20.0, sh.zmax + w + 20.0);
        m.cylinder(p3(c, z0), p3(c, z1), 4.0, GREY, Facing::Front, Caps::Both);
        // roda dentada na ponta
        m.cylinder(p3(c, z0 - 8.0), p3(c, z0), 14.0, GREY, Facing::Front, Caps::Both);
        m.cylinder(p3(c, z0 - 11.0), p3(c, z0 - 8.0), 11.0, col, Facing::Front, Caps::Both);
    }
    for (lobe_e, lobe) in world.query::<(Entity, &CamLobe)>().iter() {
        let Some(cy) = cyl_of(world, lobe.cylinder) else { continue };
        if !heads.contains(&lobe.cylinder) {
            continue;
        }
        let cy = Cyl { f: lobe.frame, bore: cy.bore, deck: cy.deck, z: lobe.z };
        let col = match kinds.get(&(lobe.cylinder, lobe.x.to_bits())) {
            Some(ValveKind::Intake) => INTAKE,
            Some(ValveKind::Exhaust) => EXHAUST,
            None => GREY,
        };
        let n = 28;
        let outline: Vec<Vector2> = (0..n)
            .map(|i| {
                let psi = TAU * i as f32 / n as f32;
                let r = lobe.base + lobe.lift_max * bump(psi as f64, lobe.half_width as f64) as f32;
                let a = psi - lobe.delta - PI / 2.0;
                flip(cy.f.p(lobe.x + r * a.cos(), lobe.center_h + r * a.sin()))
            })
            .collect();
        m.prism(&outline, cy.z - 7.0, cy.z + 7.0, col);
        // balancim: do fundo da came ao topo da haste da válvula (cabeçote compartilhado)
        let mut valves_q = world.query::<&Valve>();
        let valve = valves_q.iter().find(|v| lobe.linked && v.lobe == lobe_e);
        if let Some(v) = valve
            && let Some(vc) = cyl_of(world, v.cylinder)
        {
            let stem_top = vc.f.p(v.x, vc.deck - v.lift + 6.0 + v.stem_len);
            let follower = lobe.frame.p(lobe.x, lobe.center_h - lobe.base);
            m.cylinder(p3(follower, lobe.z), p3(stem_top, lobe.z), 2.2, GREY, Facing::Front, Caps::Both);
        }
    }
    for v in world.query::<&Valve>().iter() {
        let Some(cy) = cyl_of(world, v.cylinder) else { continue };
        let col = if v.kind == ValveKind::Intake { INTAKE } else { EXHAUST };
        let head = cy.deck - v.lift;
        let top = head + 6.0 + v.stem_len;
        let f = cy.f;
        m.cylinder(p3(f.p(v.x, head), cy.z), p3(f.p(v.x, top), cy.z), 2.0, col, Facing::Front, Caps::Both);
        m.cylinder(p3(f.p(v.x, head - 3.0), cy.z), p3(f.p(v.x, head + 3.0), cy.z), 11.0, col, Facing::Front, Caps::Both);
        m.cylinder(p3(f.p(v.x, top - 2.0), cy.z), p3(f.p(v.x, top + 2.0), cy.z), 5.0, col, Facing::Front, Caps::Both);
        // mola: anéis finos em volta da haste, do cabeçote até o tucho
        let mut h = cy.deck + 20.0;
        while h < top - 8.0 {
            m.cylinder(p3(f.p(v.x, h), cy.z), p3(f.p(v.x, h + 1.6), cy.z), 5.5, SPRING, Facing::Front, Caps::Both);
            h += 4.5;
        }
    }

    // ---- Virabrequim e cárter ----
    for (shaft, disc, pos) in world.query::<(Entity, &CrankDisc, &Position)>().iter() {
        let pins: Vec<(Entity, Vector2, f32)> = world
            .query::<(Entity, &CrankPin)>()
            .iter()
            .filter(|(_, p)| p.shaft == shaft)
            .map(|(e, p)| (e, p.pos, p.z))
            .collect();
        if pins.is_empty() {
            continue;
        }
        let (mut zmin, mut zmax) = (f32::MAX, f32::MIN);
        for &(e, ppos, pz) in &pins {
            let (lo, hi) = pin_span.get(&e).copied().unwrap_or((pz, pz));
            let (jl, jh) = (lo - 8.0, hi + 8.0);
            zmin = zmin.min(jl);
            zmax = zmax.max(jh);
            m.cylinder(p3(ppos, jl), p3(ppos, jh), 12.0, PISTON, Facing::Front, Caps::Both);
            for (a, b) in [(jl - 10.0, jl - 2.0), (jh + 2.0, jh + 10.0)] {
                m.cylinder(p3(pos.0, a), p3(pos.0, b), disc.radius * 0.8, GREY, Facing::Front, Caps::Both);
            }
        }
        m.cylinder(p3(pos.0, zmin - 70.0), p3(pos.0, zmax + 70.0), 14.0, SHAFT, Facing::Front, Caps::Both);
        for case in world.query::<&Crankcase>().iter().filter(|c| c.shaft == shaft) {
            let (z0, z1) = (zmin - 70.0, zmax + 70.0);
            m.cylinder(p3(pos.0, z0), p3(pos.0, z1), case.radius, DARK, Facing::Back, Caps::None);
        }
    }

    // ---- Gás ----
    for (e, p) in world.query::<(Entity, &Particle)>().iter() {
        let Some(cy) = cyl_of(world, p.cylinder) else { continue };
        let Ok(piston_h) = world.get::<&Cylinder>(p.cylinder).map(|c| c.piston_h) else { continue };
        let zoff = ((e.id() as f32 * 0.618034).fract() - 0.5) * cy.bore * 0.7;
        let pos = cy.f.p(p.x, piston_h + p.r * (cy.deck - piston_h));
        let color = match p.kind {
            GasKind::Fresh => GAS_FRESH,
            GasKind::Burning => GAS_BURNING,
            GasKind::Spent => GAS_SPENT,
        };
        m.dots.push(Dot { pos: p3(pos, cy.z + zoff), color });
    }
    m
}
