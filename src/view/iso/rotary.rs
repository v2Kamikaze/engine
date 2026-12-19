//! O rotativo em peças de voxel: carcaça em anéis (o rotor aparece entre eles), rotor, eixo e as
//! câmaras como placas coloridas pelo tempo do ciclo.

use super::{
    assets::Part,
    painter::{Painter, aim, to3d},
    spark_plug,
};
use crate::{
    ecs::*,
    view::{
        combustion::{chamber_color, gas_color},
        palette::{EXHAUST, GREY, INTAKE, ORANGE, PISTON},
    },
};
use hecs::{Entity, World};
use raylib::prelude::*;
use std::collections::HashMap;

const SHAFT: Color = Color::new(90, 102, 104, 255);
/// A parede da carcaça no modelo (`tools/make_models.py`), para fora da epitrocoide.
const HOUSING_WALL: f32 = 9.0;
const SEGMENTS: usize = 14;
/// A placa da carcaça de cada ponta do rotor e as nervuras do meio.
const END_PLATE: f32 = 8.0;
const RIB: f32 = 5.0;
/// Folga entre o rotor e as placas das pontas.
const GAP: f32 = 4.0;
/// A vela do rotativo é a dos pistões nesta fração do tamanho, e a base entra tanto na câmara.
const PLUG_SCALE: f32 = 0.6;
const PLUG_SINK: f32 = 3.0;
/// Quanto os canais saem da carcaça.
const PORT_LENGTH: f32 = 28.0;
/// Só uma em cada tantas partículas é desenhada (cada uma é um cubo).
const GAS_STRIDE: u32 = 2;

struct RotorView {
    shape: RotorShape,
    origin: Vector2,
    center: Vector2,
    angle: f32,
    z: f32,
}

fn rotors(world: &World) -> Vec<(Entity, RotorView)> {
    let mut out = Vec::new();
    for (e, r) in world.query::<(Entity, &WankelRotor)>().iter() {
        let Ok(origin) = world.get::<&Position>(r.shaft).map(|p| p.0) else {
            continue;
        };
        out.push((
            e,
            RotorView {
                shape: r.shape,
                origin,
                center: r.center,
                angle: r.angle as f32,
                z: r.z,
            },
        ));
    }
    out
}

/// Pontos que delimitam o motor, para enquadrar a câmera.
pub fn bounds(world: &World) -> Vec<Vector3> {
    let mut points = Vec::new();
    for (_, r) in rotors(world) {
        let (rx, ry) = (
            r.shape.r + r.shape.e + HOUSING_WALL,
            r.shape.r - r.shape.e + HOUSING_WALL,
        );
        for (sx, sy) in [(-1.0, -1.0), (1.0, 1.0)] {
            for dz in [-1.0, 1.0] {
                points.push(to3d(
                    r.origin + Vector2::new(sx * rx, sy * ry),
                    r.z + dz * (r.shape.width / 2.0 + END_PLATE),
                ));
            }
        }
    }
    points
}

pub fn draw<D: RaylibDraw3D>(world: &World, p: &mut Painter<D>) {
    let rotors = rotors(world);
    for (e, r) in &rotors {
        housing(p, r);
        rotor(p, r);
        chambers(world, p, *e, r);
        ports(p, r);
        plugs(world, p, *e, r);
        gas(world, p, *e, r);
    }
}

/// As pontas dos canais de admissão e de escape de cada rotor (admissão, escape), onde os tubos do turbo
/// e do supercharger se ligam.
pub fn port_ends(world: &World) -> (Vec<Vector3>, Vec<Vector3>) {
    let (mut intake, mut exhaust) = (Vec::new(), Vec::new());
    for (_, r) in rotors(world) {
        let s = &r.shape;
        for (deg, list) in [
            (s.ports.intake_deg, &mut intake),
            (s.ports.exhaust_deg, &mut exhaust),
        ] {
            let at = r.origin + s.housing_point(deg.to_radians());
            let dir = (at - r.origin).normalize();
            list.push(to3d(at + dir * (HOUSING_WALL + PORT_LENGTH), r.z));
        }
    }
    (intake, exhaust)
}

/// Os canais de admissão e escape, na carcaça de cada rotor.
fn ports<D: RaylibDraw3D>(p: &mut Painter<D>, r: &RotorView) {
    let s = &r.shape;
    let out = |deg: f32| {
        let at = r.origin + s.housing_point(deg.to_radians());
        (at, (at - r.origin).normalize())
    };
    let depth = s.width * 0.5;
    for (deg, color) in [(s.ports.intake_deg, INTAKE), (s.ports.exhaust_deg, EXHAUST)] {
        let (at, dir) = out(deg);
        p.bar(
            Part::Cube,
            to3d(at + dir * HOUSING_WALL, r.z),
            to3d(at + dir * (HOUSING_WALL + PORT_LENGTH), r.z),
            22.0,
            depth,
            color,
        );
    }
}

/// As velas (o modelo de voxel dos pistões, menor) fincadas na carcaça, com a base rente à superfície de dentro, e o arco
/// quando faíscam.
fn plugs<D: RaylibDraw3D>(world: &World, p: &mut Painter<D>, rotor: Entity, r: &RotorView) {
    let s = &r.shape;
    let scale = PLUG_SCALE;
    let (length, width) = (
        spark_plug::MODEL_LENGTH * scale,
        spark_plug::MODEL_WIDTH * scale,
    );
    for (e, plug) in world
        .query::<(Entity, &RotorPlug)>()
        .iter()
        .filter(|(_, g)| g.rotor == rotor)
    {
        let at = r.origin + s.housing_point(plug.deg.to_radians());
        let dir = (at - r.origin).normalize();
        let z = r.z;
        // a base fica um pouco dentro da câmara para os eletrodos ficarem à vista
        let base = to3d(at - dir * PLUG_SINK, z);
        let along = to3d(dir, 0.0);
        let top = base + along * length;
        let d = top - base;
        p.part(
            Part::SparkPlug,
            (base + top) * 0.5,
            aim(Vector2::new(d.x, d.y)),
            Vector3::new(width, length, width),
            Color::WHITE,
        );
        if plug.glow > 0.0 {
            let seed = e
                .id()
                .wrapping_mul(0x045D_9F3B)
                .wrapping_add(plug.glow.to_bits());
            let at_h = |h: f32| base + along * (h * scale);
            spark_plug::arc(
                p.d,
                at_h(spark_plug::ARC_TOP),
                at_h(spark_plug::ARC_BOTTOM),
                plug.glow,
                seed,
                scale,
            );
        }
    }
}

/// O gás de cada câmara, em cubos: uma em cada tantas partículas, como nos motores de pistão.
fn gas<D: RaylibDraw3D>(world: &World, p: &mut Painter<D>, rotor: Entity, r: &RotorView) {
    let rel = r.center - r.origin;
    let faces: HashMap<Entity, usize> = world
        .query::<(Entity, &Chamber)>()
        .iter()
        .filter(|(_, c)| c.rotor == rotor)
        .map(|(e, c)| (e, c.face))
        .collect();
    for (e, g) in world.query::<(Entity, &RotaryGas)>().iter() {
        if e.id() % GAS_STRIDE != 0 {
            continue;
        }
        let Some(&face) = faces.get(&g.chamber) else {
            continue;
        };
        let at = r
            .shape
            .chamber_point(r.origin, rel, r.angle, face, g.s, g.t);
        let zoff = ((e.id() as f32 * 0.618034).fract() - 0.5) * (r.shape.width - 14.0);
        p.d.draw_cube(
            to3d(at, r.z + zoff),
            4.0,
            4.0,
            4.0,
            gas_color(g.kind, e.id() % 2 == 0),
        );
    }
}

/// Dois anéis nas pontas e duas nervuras no meio: o rotor se vê por entre eles.
fn housing<D: RaylibDraw3D>(p: &mut Painter<D>, r: &RotorView) {
    let s = &r.shape;
    let size = |thick| {
        Vector3::new(
            2.0 * (s.r + s.e + HOUSING_WALL),
            2.0 * (s.r - s.e + HOUSING_WALL),
            thick,
        )
    };
    let half = s.width / 2.0;
    for (dz, thick) in [
        (-(half + GAP + END_PLATE / 2.0), END_PLATE),
        (half + GAP + END_PLATE / 2.0, END_PLATE),
        (-half / 3.0, RIB),
        (half / 3.0, RIB),
    ] {
        p.part(
            Part::Housing,
            to3d(r.origin, r.z + dz),
            super::matrix::Mat4::IDENTITY,
            size(thick),
            ORANGE,
        );
    }
}

fn rotor<D: RaylibDraw3D>(p: &mut Painter<D>, r: &RotorView) {
    let s = &r.shape;
    // o modelo tem o apex 0 para +y; o ângulo da tela (y para baixo) vira o do mundo (y para cima)
    let dir = Vector2::new(r.angle.cos(), -r.angle.sin());
    let (offset, size) = s.local_bounds();
    let center = to3d(r.center, r.z) + Vector3::new(dir.x, dir.y, 0.0) * offset.y;
    p.part(
        Part::Rotor,
        center,
        aim(dir),
        Vector3::new(size.x, size.y, s.width - 2.0 * GAP),
        GREY,
    );
    // eixo, a excêntrica dentro do furo do rotor e o braço entre os dois
    let span = (
        r.z - s.width / 2.0 - GAP - END_PLATE,
        r.z + s.width / 2.0 + GAP + END_PLATE,
    );
    p.axle(Part::Cylinder, r.origin, span, 34.0, SHAFT);
    // a excêntrica dentro do furo da engrenagem interna, e a engrenagem fixa em cada ponta
    p.axle(
        Part::Cylinder,
        r.center,
        (r.z - s.width / 2.0 + 2.0, r.z + s.width / 2.0 - 2.0),
        74.0,
        PISTON,
    );
    for dz in [-1.0, 1.0] {
        let z = r.z + dz * (s.width / 2.0 + GAP + END_PLATE / 2.0);
        p.axle(
            Part::Cylinder,
            r.origin,
            (z - 3.0, z + 3.0),
            s.gears.fixed_r * 2.0 + 6.0,
            GREY,
        );
    }
    // vedações dos apexes, de ponta a ponta do rotor
    for j in 0..3 {
        let apex = r.origin + s.apex(r.center - r.origin, r.angle, j);
        p.axle(
            Part::Cylinder,
            apex,
            (r.z - s.width / 2.0 + 3.0, r.z + s.width / 2.0 - 3.0),
            7.0,
            PISTON,
        );
    }
}

/// O fundo da câmara: uma placa escura (ou o clarão da ignição) no lado do rotor oposto à câmera,
/// para o gás aparecer na frente dela de qualquer ângulo.
fn chambers<D: RaylibDraw3D>(world: &World, p: &mut Painter<D>, rotor: Entity, r: &RotorView) {
    let rel = r.center - r.origin;
    let inset = r.shape.width / 2.0 - 3.0;
    let dz = if p.view.z > 0.0 { -inset } else { inset };
    for chamber in world
        .query::<&Chamber>()
        .iter()
        .filter(|c| c.rotor == rotor)
    {
        let (housing, flank) =
            r.shape
                .chamber_sides(r.origin, rel, r.angle, chamber.face, SEGMENTS);
        let color = chamber_color(chamber);
        let at = |v: Vector2| to3d(v, r.z + dz);
        for i in 0..SEGMENTS {
            for (a, b, c) in [
                (housing[i], housing[i + 1], flank[i + 1]),
                (housing[i], flank[i + 1], flank[i]),
            ] {
                // as duas orientações: o raylib descarta a face de trás
                p.d.draw_triangle3D(at(a), at(b), at(c), color);
                p.d.draw_triangle3D(at(a), at(c), at(b), color);
            }
        }
    }
}
