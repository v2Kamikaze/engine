//! Converte as entidades do mundo em peças de voxel. Só lê; não altera o mundo.

use super::{
    assets::Part,
    painter::{Painter, aim, at, axis_rot, to3d},
};
use crate::{
    ecs::*,
    view::palette::{
        DARK, EXHAUST, GAS_BURNING, GAS_FRESH, GAS_SPENT, GREY, INTAKE, ORANGE, PISTON,
    },
};
use hecs::{Entity, World};
use raylib::prelude::*;
use std::collections::{HashMap, HashSet};
use std::f32::consts::FRAC_PI_2;

const SHAFT: Color = Color::new(90, 102, 104, 255);
const COPPER: Color = Color::new(196, 112, 72, 255);
const INTAKE_PIPE: Color = Color::new(96, 140, 150, 255);
const COVER_INSIDE: Color = Color::new(110, 48, 36, 255);
const SPRING: Color = Color::new(176, 182, 182, 255);
/// O meio tubo do asset tem a parede interna a esta fração do raio externo.
const TUBE_INNER: f32 = 0.85;
/// Distância entre as nervuras do cárter.
const RIB_SPACING: f32 = 45.0;
/// Os coletores ficam a esta distância do centro, por unidade de posição da válvula, e passam das pontas do cabeçote.
const MANIFOLD_SPREAD: f32 = 3.4;
const MANIFOLD_OVERHANG: f32 = 24.0;
/// Só uma em cada tantas partículas de gás é desenhada (cada uma é um cubo): o gás ainda se vê, mas
/// são milhares por quadro.
const GAS_STRIDE: u32 = 4;

struct Cyl {
    f: Frame,
    bore: f32,
    deck: f32,
    z: f32,
}

fn cyl_of(world: &World, e: Entity) -> Option<Cyl> {
    let f = *world.get::<&Frame>(e).ok()?;
    let c = world.get::<&Cylinder>(e).ok()?;
    Some(Cyl {
        f,
        bore: c.bore,
        deck: c.deck_h,
        z: c.z,
    })
}

/// Os pontos que delimitam o motor, para enquadrar a câmera.
pub fn bounds(world: &World) -> impl Iterator<Item = Vector3> {
    let mut points = engine_points(world);
    let extra: Vec<Vector3> = super::turbo::bounds(world, &points)
        .into_iter()
        .chain(super::supercharger::bounds(world, &points))
        .collect();
    points.extend(extra);
    points.into_iter()
}

/// As pontas dos coletores na frente do motor, onde os tubos do turbo e do supercharger se ligam.
pub struct Ends {
    pub exhaust: Vec<Vector3>,
    pub intake: Vec<Vector3>,
    /// A altura (mundo 3D) do topo das tampas de válvulas: os tubos passam acima dela.
    pub top: f32,
}

/// Escape (cobre) e admissão de cada bancada de cabeçote; no rotativo, os canais de cada rotor.
pub fn manifold_ends(world: &World) -> Ends {
    let heads: HashSet<Entity> = world.query::<&Head>().iter().map(|h| h.cylinder).collect();
    let kinds: HashMap<(Entity, u32), ValveKind> = world
        .query::<&Valve>()
        .iter()
        .map(|v| ((v.cylinder, v.x.to_bits()), v.kind))
        .collect();
    let (banks, _) = banks_and_shafts(world, &heads, &kinds);
    let mut ends = Ends {
        exhaust: Vec::new(),
        intake: Vec::new(),
        top: f32::MIN,
    };
    for b in banks.values() {
        let z = b.zmax + b.half_w + MANIFOLD_OVERHANG;
        ends.exhaust
            .push(at(&b.f, b.exhaust_x * MANIFOLD_SPREAD, b.deck + 12.0, z));
        ends.intake
            .push(at(&b.f, b.intake_x * MANIFOLD_SPREAD, b.deck + 12.0, z));
        // o topo da tampa de válvulas (os cantos de cima da moldura)
        let cover = b.center_h + b.reach + 10.0;
        for side in [-b.half_w, b.half_w] {
            ends.top = ends.top.max(at(&b.f, side, cover, z).y);
        }
    }
    let (intake, exhaust) = super::rotary::port_ends(world);
    ends.intake.extend(intake);
    ends.exhaust.extend(exhaust);
    ends
}

/// Os pontos do motor sem o turbo, que se posiciona em volta deles.
fn engine_points(world: &World) -> Vec<Vector3> {
    let mut points = Vec::new();
    for (f, c) in world.query::<(&Frame, &Cylinder)>().iter() {
        for h in [0.0, c.deck_h + 80.0] {
            points.push(at(f, 0.0, h, c.z - c.bore));
            points.push(at(f, 0.0, h, c.z + c.bore));
        }
    }
    // o cárter passa do virabrequim para todos os lados
    let (zmin, zmax) = points.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| {
        (lo.min(p.z), hi.max(p.z))
    });
    for (case, pos) in world.query::<(&Crankcase, &Position)>().iter() {
        for (dx, dy) in [(-1.0, -1.0), (1.0, 1.0)] {
            for z in [zmin, zmax] {
                points.push(to3d(
                    pos.0 + Vector2::new(dx, dy) * (case.radius + case.wall),
                    z,
                ));
            }
        }
    }
    points.extend(super::rotary::bounds(world));
    points
}

pub fn draw<D: RaylibDraw3D>(world: &World, p: &mut Painter<D>) {
    let walls: HashMap<Entity, f32> = world
        .query::<&Block>()
        .iter()
        .map(|b| (b.cylinder, b.wall))
        .collect();
    let heads: HashSet<Entity> = world.query::<&Head>().iter().map(|h| h.cylinder).collect();
    let kinds: HashMap<(Entity, u32), ValveKind> = world
        .query::<&Valve>()
        .iter()
        .map(|v| ((v.cylinder, v.x.to_bits()), v.kind))
        .collect();

    // Faixa de Z coberta pelos cilindros de cada moente.
    let mut pin_span: HashMap<Entity, (f32, f32)> = HashMap::new();
    for c in world.query::<&Cylinder>().iter() {
        let s = pin_span.entry(c.pin).or_insert((c.z, c.z));
        s.0 = s.0.min(c.z);
        s.1 = s.1.max(c.z);
    }

    super::rotary::draw(world, p);
    let engine = engine_points(world);
    super::turbo::draw(world, p, &engine);
    super::supercharger::draw(world, p, &engine);
    super::plumbing::draw(world, p, &engine, &manifold_ends(world));
    cylinders(world, p, &walls);
    pistons_and_rods(world, p);
    heads_and_valves(world, p, &heads, &kinds);
    super::spark_plug::draw(world, p);
    crankshaft(world, p, &pin_span);
    gas(world, p);
}

/// Cilindros em corte (aberto para +z) com aletas, quando há bloco.
fn cylinders<D: RaylibDraw3D>(world: &World, p: &mut Painter<D>, walls: &HashMap<Entity, f32>) {
    for (e, c) in world.query::<(Entity, &Cylinder)>().iter() {
        let Some(cy) = cyl_of(world, e) else { continue };
        let r = c.bore / 2.0;
        let tube = |p: &mut Painter<D>, inner_r: f32, h: (f32, f32), tint: Color| {
            let d = inner_r / TUBE_INNER * 2.0;
            p.cutaway(&cy.f, h, c.z, d, tint);
        };
        match walls.get(&e) {
            Some(&wall) => {
                tube(p, r, (40.0, cy.deck), ORANGE);
                let mut h = 56.0;
                while h < cy.deck - 8.0 {
                    tube(p, r + wall + 3.0, (h, h + 4.0), ORANGE);
                    h += 20.0;
                }
            }
            None => tube(p, r, (40.0, cy.deck), DARK),
        }
    }
}

fn pistons_and_rods<D: RaylibDraw3D>(world: &World, p: &mut Painter<D>) {
    for pis in world.query::<&Piston>().iter() {
        let Some(cy) = cyl_of(world, pis.cylinder) else {
            continue;
        };
        let d = cy.bore - 4.0;
        p.along(
            Part::Piston,
            &cy.f,
            0.0,
            (pis.height - 30.0, pis.height),
            cy.z,
            (d, d),
            PISTON,
        );
    }
    for rod in world.query::<&ConRod>().iter() {
        let Ok(pin) = world.get::<&CrankPin>(rod.pin).map(|p| p.pos) else {
            continue;
        };
        let Ok((cylinder, height)) = world
            .get::<&Piston>(rod.piston)
            .map(|p| (p.cylinder, p.height))
        else {
            continue;
        };
        let Some(cy) = cyl_of(world, cylinder) else {
            continue;
        };
        let small = cy.f.p(0.0, height - 14.0);
        p.bar(
            Part::Cube,
            to3d(pin, cy.z),
            to3d(small, cy.z),
            9.0,
            8.0,
            GREY,
        );
        p.axle(Part::Cylinder, pin, (cy.z - 6.0, cy.z + 6.0), 16.0, GREY);
        p.axle(Part::Cylinder, small, (cy.z - 6.0, cy.z + 6.0), 12.0, DARK);
    }
}

/// Uma bancada de cabeçote: o que as cames de um mesmo comando cobrem.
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

/// Um eixo de comando: por (comando, posição lateral).
struct Shaft {
    f: Frame,
    x: f32,
    center_h: f32,
    zmin: f32,
    zmax: f32,
    kind: ValveKind,
}

/// Agrupa as cames em bancadas de cabeçote e em eixos de comando.
fn banks_and_shafts(
    world: &World,
    heads: &HashSet<Entity>,
    kinds: &HashMap<(Entity, u32), ValveKind>,
) -> (HashMap<Entity, Bank>, HashMap<(Entity, u32), Shaft>) {
    let mut banks: HashMap<Entity, Bank> = HashMap::new();
    let mut shafts: HashMap<(Entity, u32), Shaft> = HashMap::new();
    for lobe in world.query::<&CamLobe>().iter() {
        let Some(cy) = cyl_of(world, lobe.cylinder) else {
            continue;
        };
        if !heads.contains(&lobe.cylinder) {
            continue;
        }
        let cy = Cyl {
            f: lobe.frame,
            bore: cy.bore,
            deck: cy.deck,
            z: lobe.z,
        };
        let kind = kinds
            .get(&(lobe.cylinder, lobe.x.to_bits()))
            .copied()
            .unwrap_or(ValveKind::Intake);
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
        if kind == ValveKind::Intake {
            b.intake_x = lobe.x
        } else {
            b.exhaust_x = lobe.x
        }
        let s = shafts
            .entry((lobe.camshaft, lobe.x.to_bits()))
            .or_insert(Shaft {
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
    (banks, shafts)
}

fn heads_and_valves<D: RaylibDraw3D>(
    world: &World,
    p: &mut Painter<D>,
    heads: &HashSet<Entity>,
    kinds: &HashMap<(Entity, u32), ValveKind>,
) {
    let (banks, shafts) = banks_and_shafts(world, heads, kinds);
    for b in banks.values() {
        bank(p, b);
    }
    for sh in shafts.values() {
        let col = if sh.kind == ValveKind::Intake {
            INTAKE
        } else {
            EXHAUST
        };
        let c = sh.f.p(sh.x, sh.center_h);
        let (z0, z1) = (sh.zmin - 63.0 - 20.0, sh.zmax + 63.0 + 20.0);
        p.axle(Part::Cylinder, c, (z0, z1), 8.0, GREY);
        // roda dentada na ponta
        p.axle(Part::Cylinder, c, (z0 - 8.0, z0), 28.0, GREY);
        p.axle(Part::Cylinder, c, (z0 - 11.0, z0 - 8.0), 22.0, col);
    }
    for (lobe_e, lobe) in world.query::<(Entity, &CamLobe)>().iter() {
        if !heads.contains(&lobe.cylinder) {
            continue;
        }
        let col = match kinds.get(&(lobe.cylinder, lobe.x.to_bits())) {
            Some(ValveKind::Intake) => INTAKE,
            Some(ValveKind::Exhaust) => EXHAUST,
            None => GREY,
        };
        // o bico do lóbulo aponta para (perp, u) girado em `-delta - 90°`
        let f = lobe.frame;
        let phi = -lobe.delta - FRAC_PI_2;
        let nose = f.perp * phi.cos() + f.u * phi.sin();
        let nose = Vector2::new(nose.x, -nose.y);
        let s = lobe.base / 7.0;
        // o asset tem o centro do círculo 3 voxels antes do centro do modelo
        let center =
            at(&f, lobe.x, lobe.center_h, lobe.z) + Vector3::new(nose.x, nose.y, 0.0) * (3.0 * s);
        p.part(
            Part::Lobe,
            center,
            aim(nose),
            Vector3::new(14.0 * s, 20.0 * s, 14.0),
            col,
        );
        // balancim: do fundo da came ao topo da haste da válvula (cabeçote compartilhado)
        let mut valves_q = world.query::<&Valve>();
        let valve = valves_q.iter().find(|v| lobe.linked && v.lobe == lobe_e);
        if let Some(v) = valve
            && let Some(vc) = cyl_of(world, v.cylinder)
        {
            let stem_top = at(&vc.f, v.x, vc.deck - v.lift + 6.0 + v.stem_len, lobe.z);
            p.bar(
                Part::Cube,
                at(&f, lobe.x, lobe.center_h - lobe.base, lobe.z),
                stem_top,
                4.4,
                4.4,
                GREY,
            );
        }
    }
    for v in world.query::<&Valve>().iter() {
        let Some(cy) = cyl_of(world, v.cylinder) else {
            continue;
        };
        let col = if v.kind == ValveKind::Intake {
            INTAKE
        } else {
            EXHAUST
        };
        let head = cy.deck - v.lift;
        let top = head + 6.0 + v.stem_len;
        let f = cy.f;
        p.along(Part::Cylinder, &f, v.x, (head, top), cy.z, (4.0, 4.0), col);
        p.along(
            Part::Cylinder,
            &f,
            v.x,
            (head - 3.0, head + 3.0),
            cy.z,
            (22.0, 22.0),
            col,
        );
        p.along(
            Part::Cylinder,
            &f,
            v.x,
            (top - 2.0, top + 2.0),
            cy.z,
            (10.0, 10.0),
            col,
        );
        // mola: anéis finos em volta da haste, do cabeçote até o tucho
        let mut h = cy.deck + 20.0;
        while h < top - 8.0 {
            p.along(
                Part::Cylinder,
                &f,
                v.x,
                (h, h + 2.5),
                cy.z,
                (11.0, 11.0),
                SPRING,
            );
            h += 9.0;
        }
    }
}

/// Corpo do cabeçote, tampa de válvulas em corte (só moldura e o fundo) e coletores.
fn bank<D: RaylibDraw3D>(p: &mut Painter<D>, b: &Bank) {
    let f = &b.f;
    let w = b.half_w;
    let (z0, z1) = (b.zmin - w, b.zmax + w);
    let zc = (z0 + z1) / 2.0;
    let top = b.center_h + b.reach + 10.0;
    let rot = axis_rot(f);
    p.part(
        Part::Cube,
        at(f, 0.0, b.deck + 9.0, zc),
        rot,
        Vector3::new(2.0 * w, 18.0, z1 - z0),
        ORANGE,
    );
    // o fundo da tampa, atrás das cames
    let cover_h = top - (b.deck + 18.0);
    p.part(
        Part::Cube,
        at(f, 0.0, b.deck + 18.0 + cover_h / 2.0, z0 + 1.5),
        rot,
        Vector3::new(2.0 * w, cover_h, 3.0),
        COVER_INSIDE,
    );
    // moldura: barras nas arestas (as faces ficam abertas para mostrar as cames)
    let corners = [(-w, b.deck + 18.0), (w, b.deck + 18.0), (w, top), (-w, top)];
    for i in 0..4 {
        let ((px, ph), (qx, qh)) = (corners[i], corners[(i + 1) % 4]);
        p.part(
            Part::Cube,
            at(f, px, ph, zc),
            rot,
            Vector3::new(4.8, 4.8, z1 - z0),
            ORANGE,
        );
        for z in [z0, z1] {
            p.bar(
                Part::Cube,
                at(f, px, ph, z),
                at(f, qx, qh, z),
                4.8,
                4.8,
                ORANGE,
            );
        }
    }
    // dutos e coletores: escape (cobre) e admissão
    for (x, color) in [(b.exhaust_x, COPPER), (b.intake_x, INTAKE_PIPE)] {
        p.axle(
            Part::Cylinder,
            f.p(x * MANIFOLD_SPREAD, b.deck + 12.0),
            (z0 - MANIFOLD_OVERHANG, z1 + MANIFOLD_OVERHANG),
            22.0,
            color,
        );
    }
}

fn crankshaft<D: RaylibDraw3D>(
    world: &World,
    p: &mut Painter<D>,
    pin_span: &HashMap<Entity, (f32, f32)>,
) {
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
            p.axle(Part::Cylinder, ppos, (jl, jh), 24.0, PISTON);
            for span in [(jl - 10.0, jl - 2.0), (jh + 2.0, jh + 10.0)] {
                p.axle(Part::Cylinder, pos.0, span, disc.radius * 1.6, GREY);
            }
        }
        let span = (zmin - 70.0, zmax + 70.0);
        p.axle(Part::Cylinder, pos.0, span, 28.0, SHAFT);
        // o cárter é um tubo cortado ao meio; em nervuras, para o virabrequim aparecer entre elas
        for case in world
            .query::<&Crankcase>()
            .iter()
            .filter(|c| c.shaft == shaft)
        {
            let n = ((span.1 - span.0) / RIB_SPACING).ceil().max(1.0) as usize;
            for i in 0..=n {
                let z = span.0 + (span.1 - span.0) * i as f32 / n as f32;
                p.axle(
                    Part::HalfTube,
                    pos.0,
                    (z - 3.0, z + 3.0),
                    case.radius / TUBE_INNER * 2.0,
                    DARK,
                );
            }
        }
    }
}

fn gas<D: RaylibDraw3D>(world: &World, p: &mut Painter<D>) {
    for (e, part) in world.query::<(Entity, &Particle)>().iter() {
        if e.id() % GAS_STRIDE != 0 {
            continue;
        }
        let Some(cy) = cyl_of(world, part.cylinder) else {
            continue;
        };
        let Ok(piston_h) = world.get::<&Cylinder>(part.cylinder).map(|c| c.piston_h) else {
            continue;
        };
        let zoff = ((e.id() as f32 * 0.618034).fract() - 0.5) * cy.bore * 0.7;
        let pos = cy.f.p(part.x, piston_h + part.r * (cy.deck - piston_h));
        let color = match part.kind {
            GasKind::Fresh => GAS_FRESH,
            GasKind::Burning => GAS_BURNING,
            GasKind::Spent => GAS_SPENT,
        };
        p.d.draw_cube(to3d(pos, cy.z + zoff), 4.0, 4.0, 4.0, color);
    }
}
