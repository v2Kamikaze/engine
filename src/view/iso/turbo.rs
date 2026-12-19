//! O turbo, ao lado do motor: o modelo `turbo.vox` (compressor, cubo e turbina), a roda do
//! compressor (`turbo_wheel.vox`) girando dentro da boca e dois tubos até o motor. O tamanho vem do
//! diâmetro do cilindro e a posição da caixa que envolve o resto do motor.

use super::{assets::Part, matrix::Mat4, painter::Painter};
use crate::ecs::Turbocharger;
use hecs::World;
use raylib::prelude::*;
use std::f32::consts::FRAC_PI_2;

const BODY: Color = Color::new(200, 170, 140, 255);
const WHEEL: Color = Color::new(220, 225, 225, 255);
/// Medidas do modelo, em voxels.
const WIDTH: f32 = 28.0;
const LENGTH: f32 = 40.0;
const WHEEL_SIZE: (f32, f32) = (12.0, 4.0);
/// Altura do centro da roda, contada da boca (z = 0 do voxel).
const WHEEL_DEPTH: f32 = 2.0;
/// Onde as carcaças do compressor e da turbina ficam, contado da boca, em voxels (é onde os tubos entram e saem).
const COMPRESSOR_Z: f32 = 11.0;
const TURBINE_Z: f32 = 30.0;
/// Tamanho de um voxel em relação ao diâmetro do cilindro.
const UNIT: f32 = 0.05;

/// Onde fica o turbo: ao lado do motor (+x), a 40% da altura, na frente do motor (perto das pontas dos coletores).
struct Layout {
    /// Centro do eixo do turbo, no mundo 3D.
    center: Vector3,
    /// Tamanho de um voxel.
    u: f32,
}

/// A caixa (mínimo, máximo) que envolve os pontos, ou `None` se não há nenhum.
pub(super) fn extent(base: &[Vector3]) -> Option<(Vector3, Vector3)> {
    if base.is_empty() {
        return None;
    }
    Some(base.iter().fold(
        (
            Vector3::new(f32::MAX, f32::MAX, f32::MAX),
            Vector3::new(f32::MIN, f32::MIN, f32::MIN),
        ),
        |(lo, hi), p| {
            (
                Vector3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z)),
                Vector3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z)),
            )
        },
    ))
}

fn layout(scale: f32, gap: f32, base: &[Vector3]) -> Option<Layout> {
    let (lo, hi) = extent(base)?;
    let u = scale * UNIT;
    Some(Layout {
        center: Vector3::new(
            hi.x + gap + WIDTH * u * 0.5,
            lo.y + (hi.y - lo.y) * 0.4,
            hi.z + 6.0 * u,
        ),
        u,
    })
}

/// Os pontos do turbo, para a câmera enquadrar também ele.
pub fn bounds(world: &World, base: &[Vector3]) -> Vec<Vector3> {
    let mut out = Vec::new();
    for t in world.query::<&Turbocharger>().iter() {
        let Some(l) = layout(t.scale, t.gap, base) else {
            continue;
        };
        let half = Vector3::new(WIDTH, WIDTH, LENGTH) * (l.u * 0.5);
        out.extend([l.center + half, l.center - half]);
    }
    out
}

pub fn draw<D: RaylibDraw3D>(world: &World, p: &mut Painter<D>, base: &[Vector3]) {
    for t in world.query::<&Turbocharger>().iter() {
        let Some(l) = layout(t.scale, t.gap, base) else {
            continue;
        };
        let (c, u) = (l.center, l.u);
        // a boca do compressor fica para +z (a câmera): o -y local do modelo vira +z
        let lay = Mat4::rot_x(-FRAC_PI_2);
        p.part(
            Part::Turbo,
            c,
            lay,
            Vector3::new(WIDTH * u, LENGTH * u, WIDTH * u),
            BODY,
        );
        // a roda, dentro da boca
        let wheel_z = c.z + (LENGTH / 2.0 - WHEEL_DEPTH) * u;
        p.part(
            Part::TurboWheel,
            Vector3::new(c.x, c.y, wheel_z),
            Mat4::rot_y(t.angle).then(lay),
            Vector3::new(WHEEL_SIZE.0 * u, WHEEL_SIZE.1 * u, WHEEL_SIZE.0 * u),
            WHEEL,
        );
    }
}

/// Os pontos onde os tubos se ligam ao turbo, no mundo 3D: o escape entra na turbina por cima e sai por
/// trás; o ar entra pela boca do compressor (na frente) e sai dele por cima.
pub struct Ports {
    pub turbine_in: Vector3,
    pub turbine_out: Vector3,
    pub air_in: Vector3,
    pub air_out: Vector3,
    /// Tamanho de um voxel.
    pub u: f32,
}

pub fn ports(world: &World, base: &[Vector3]) -> Option<Ports> {
    let (scale, gap) = world
        .query::<&Turbocharger>()
        .iter()
        .next()
        .map(|t| (t.scale, t.gap))?;
    let l = layout(scale, gap, base)?;
    let (c, u) = (l.center, l.u);
    let top = WIDTH * 0.5 * u; // o topo das carcaças: os tubos chegam por cima
    let at =
        |dy: f32, z_voxel: f32| Vector3::new(c.x, c.y + dy, c.z + (LENGTH / 2.0 - z_voxel) * u);
    Some(Ports {
        turbine_in: at(top, TURBINE_Z),
        turbine_out: at(0.0, LENGTH),
        air_in: at(0.0, 0.0),
        air_out: at(top, COMPRESSOR_Z),
        u,
    })
}
