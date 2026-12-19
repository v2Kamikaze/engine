//! O supercharger, do lado oposto ao do turbo e movido pelo virabrequim: uma polia no nariz do
//! virabrequim, a correia até a polia do supercharger (`supercharger_pulley.vox`) e o corpo dele
//! (`supercharger.vox`). Não há tubo até o bloco: ele só se liga ao motor pela correia. O tamanho vem do
//! diâmetro do cilindro e a posição da caixa que envolve o resto do motor.

use super::{
    assets::Part,
    matrix::Mat4,
    painter::{Painter, to3d},
    turbo::extent,
};
use crate::ecs::{Cylinder, Position, Rotor, SUPERCHARGER_DRIVE_RATIO, Spin, Supercharger};
use hecs::World;
use raylib::prelude::*;
use std::f32::consts::FRAC_PI_2;

const BODY: Color = Color::new(176, 182, 190, 255);
const PULLEY: Color = Color::new(225, 190, 90, 255);
const CRANK_PULLEY: Color = Color::new(160, 170, 175, 255);
const SHAFT: Color = Color::new(90, 102, 104, 255);
const BELT: Color = Color::new(38, 40, 44, 255);
/// Medidas do modelo, em voxels: largura, altura e comprimento (o eixo, em z do voxel).
const WIDTH: f32 = 36.0;
const HEIGHT: f32 = 28.0;
const LENGTH: f32 = 32.0;
const PULLEY_SIZE: (f32, f32) = (14.0, 4.0);
/// Tamanho de um voxel em relação ao diâmetro do cilindro.
const UNIT: f32 = 0.05;
/// Onde o virabrequim termina nos motores de pistão, depois do último moente (a vista do virabrequim usa 8 + 70).
const PISTON_SHAFT_END: f32 = 78.0;
/// A ponta do virabrequim passa da frente do motor até a polia (centro) e um pouco além.
const NOSE_TO_PULLEY: f32 = 30.0;

/// Onde ficam as peças: o corpo ao lado do motor (-x), na altura de 40%, com a polia no mesmo plano
/// da polia do virabrequim (a correia é reta, de um plano só).
struct Layout {
    /// Centro do corpo do supercharger, no mundo 3D.
    center: Vector3,
    u: f32,
    /// Centro da polia do virabrequim, no mundo 3D.
    crank: Vector3,
    /// A ponta do virabrequim (onde o motor termina).
    front_z: f32,
}

fn layout(world: &World, scale: f32, gap: f32, base: &[Vector3]) -> Option<Layout> {
    let (lo, hi) = extent(base)?;
    let u = scale * UNIT;
    // o virabrequim é o eixo que gira sozinho
    let crank = world
        .query::<(&Position, &Spin)>()
        .iter()
        .next()
        .map(|(p, _)| p.0)?;
    // no pistão o virabrequim sai da frente do último moente; no rotativo, da placa da ponta
    let front_z = match world
        .query::<&Cylinder>()
        .iter()
        .map(|c| c.z)
        .reduce(f32::max)
    {
        Some(z) => z + PISTON_SHAFT_END,
        None => hi.z,
    };
    let pulley_z = front_z + NOSE_TO_PULLEY;
    let body_z = pulley_z - (LENGTH / 2.0 + PULLEY_SIZE.1 / 2.0) * u;
    Some(Layout {
        center: Vector3::new(
            lo.x - gap - WIDTH * u * 0.5,
            lo.y + (hi.y - lo.y) * 0.4,
            body_z,
        ),
        u,
        crank: to3d(crank, pulley_z),
        front_z,
    })
}

/// Raio da polia do supercharger e da do virabrequim.
fn radii(u: f32) -> (f32, f32) {
    let r = PULLEY_SIZE.0 / 2.0 * u;
    (r, r * SUPERCHARGER_DRIVE_RATIO)
}

/// Os pontos das peças, para a câmera enquadrar tudo.
pub fn bounds(world: &World, base: &[Vector3]) -> Vec<Vector3> {
    let mut out = Vec::new();
    for s in world.query::<&Supercharger>().iter() {
        let Some(l) = layout(world, s.scale, s.gap, base) else {
            continue;
        };
        let half = Vector3::new(WIDTH, HEIGHT, LENGTH + 2.0 * PULLEY_SIZE.1) * (l.u * 0.5);
        out.extend([l.center + half, l.center - half]);
        let r = radii(l.u).1;
        out.extend([
            l.crank + Vector3::new(r, r, 10.0),
            l.crank - Vector3::new(r, r, 10.0),
        ]);
    }
    out
}

pub fn draw<D: RaylibDraw3D>(world: &World, p: &mut Painter<D>, base: &[Vector3]) {
    for s in world.query::<&Supercharger>().iter() {
        let Some(l) = layout(world, s.scale, s.gap, base) else {
            continue;
        };
        let (c, u) = (l.center, l.u);
        // a frente (a polia) fica para +z, para a câmera: o -y local do modelo vira +z
        let lay = Mat4::rot_x(-FRAC_PI_2);
        p.part(
            Part::Supercharger,
            c,
            lay,
            Vector3::new(WIDTH * u, LENGTH * u, HEIGHT * u),
            BODY,
        );
        let pulley = Vector3::new(c.x, c.y, l.crank.z);
        p.part(
            Part::SuperchargerPulley,
            pulley,
            Mat4::rot_y(s.angle).then(lay),
            Vector3::new(PULLEY_SIZE.0 * u, PULLEY_SIZE.1 * u, PULLEY_SIZE.0 * u),
            PULLEY,
        );

        // a ponta do virabrequim e a polia dele
        let (r_sc, r_crank) = radii(u);
        let crank_plane = Vector2::new(l.crank.x, -l.crank.y);
        p.axle(
            Part::Cylinder,
            crank_plane,
            (l.front_z - 2.0, l.crank.z + PULLEY_SIZE.1 * u),
            30.0,
            SHAFT,
        );
        // a polia do virabrequim é a mesma peça (com raios) girando com o virabrequim: um disco liso não mostraria o giro
        let crank_angle = world
            .query::<(&Rotor, &Spin)>()
            .iter()
            .next()
            .map_or(0.0, |(r, _)| (r.angle % std::f64::consts::TAU) as f32);
        p.part(
            Part::SuperchargerPulley,
            l.crank,
            Mat4::rot_y(crank_angle).then(lay),
            Vector3::new(r_crank * 2.0, PULLEY_SIZE.1 * u, r_crank * 2.0),
            CRANK_PULLEY,
        );

        // a correia: as duas tangentes externas entre as polias
        let d = Vector3::new(pulley.x - l.crank.x, pulley.y - l.crank.y, 0.0);
        let len = d.length();
        if len > r_crank {
            let e = d * (1.0 / len);
            let perp = Vector3::new(-e.y, e.x, 0.0);
            let a = (r_crank - r_sc) / len;
            let b = (1.0 - a * a).sqrt();
            for side in [-1.0, 1.0] {
                let n = e * a + perp * (side * b);
                p.bar(
                    Part::Cube,
                    l.crank + n * r_crank,
                    pulley + n * r_sc,
                    0.5 * u,
                    PULLEY_SIZE.1 * u * 0.8,
                    BELT,
                );
            }
        }
    }
}

/// Os pontos onde os dutos de ar se ligam ao supercharger: entrada em cima (o ar chega por cima do motor) e saída no lado do motor.
pub struct Ports {
    pub air_in: Vector3,
    pub air_out: Vector3,
    pub u: f32,
}

pub fn ports(world: &World, base: &[Vector3]) -> Option<Ports> {
    let (scale, gap) = world
        .query::<&Supercharger>()
        .iter()
        .next()
        .map(|s| (s.scale, s.gap))?;
    let l = layout(world, scale, gap, base)?;
    let half = HEIGHT / 2.0 * l.u;
    Some(Ports {
        air_in: l.center + Vector3::new(0.0, half, 0.0),
        air_out: l.center + Vector3::new(WIDTH * 0.5 * l.u, 0.0, 0.0),
        u: l.u,
    })
}
