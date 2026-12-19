//! A vela de ignição e a faísca. A vela é um modelo de voxel (`assets/models/spark_plug.vox`, gerado por
//! `tools/make_models.py`) ao lado das cames, com a base dentro da câmara: eletrodo de massa (em L) e central, porca,
//! isolante de cerâmica com anéis, capa de borracha e a bobina em cima.
//! Quando a ECU manda a centelha (`SparkPlug::glow`), um arco azul-branco salta entre os eletrodos e, ao apagar,
//! fica o núcleo da chama, que cresce.
//!
//! Dois passos: [`draw`] desenha a vela e o núcleo da chama junto com o resto do motor; o arco ([`draw_sparks`]) vem
//! depois das peças, com o teste de profundidade ligado: o cabeçote e o bloco o tapam como tapam o resto.
//!
//! As medidas são só de desenho (escala do motor, não de uma vela real): o vão entre os eletrodos é exagerado para o arco
//! aparecer.

use super::{
    assets::Part,
    painter::{Painter, at, axis_rot, to3d},
};
use crate::{
    ecs::{Cylinder, Frame, SparkPlug},
    view::palette::GAS_BURNING,
};
use hecs::{Entity, World};
use raylib::prelude::*;

const ARC_CORE: Color = Color::new(255, 255, 238, 255);
const ARC_EDGE: Color = Color::new(140, 205, 255, 255);

/// O modelo `spark_plug.vox`: 10 x 48 x 10 voxels de 2 unidades; a base fica `tip_depth` abaixo do plano do cabeçote.
const WIDTH: f32 = 20.0;
const LENGTH: f32 = 96.0;
/// Do vão entre os eletrodos: a ponta do eletrodo central (a 6 unidades da base) e o topo do de massa (a 2).
pub const ARC_TOP: f32 = 6.0;
pub const ARC_BOTTOM: f32 = 2.0;
/// O modelo inteiro e a largura dele, em unidades do mundo da vela dos pistões (para o rotativo reduzir).
pub const MODEL_LENGTH: f32 = LENGTH;
pub const MODEL_WIDTH: f32 = WIDTH;

/// Número pseudo-aleatório em -1..1 a partir de uma semente: o arco muda de forma a cada quadro, sem estado.
fn jitter(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B1) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 32767.5 - 1.0
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color::new(l(a.r, b.r), l(a.g, b.g), l(a.b, b.b), 255)
}

/// A vela (modelo de voxel, com as cores da própria paleta) e o núcleo da chama no fim da faísca.
pub fn draw<D: RaylibDraw3D>(world: &World, p: &mut Painter<D>) {
    for plug in world.query::<&SparkPlug>().iter() {
        let (Ok(f), Ok(c)) = (
            world.get::<&Frame>(plug.cylinder).map(|f| *f),
            world.get::<&Cylinder>(plug.cylinder),
        ) else {
            continue;
        };
        let (deck, z, x) = (c.deck_h, c.z + plug.z_offset, plug.x);
        let base = deck - plug.tip_depth;
        p.part(
            Part::SparkPlug,
            at(&f, x, base + LENGTH / 2.0, z),
            axis_rot(&f),
            Vector3::new(WIDTH, LENGTH, WIDTH),
            Color::WHITE,
        );

        // no fim da faísca fica o núcleo da chama, que cresce
        let glow = plug.glow;
        if glow > 0.0 && glow < 0.85 {
            let kernel = 3.0 + 9.0 * (1.0 - glow);
            let center = to3d(f.p(x, plug.gap_height(deck)), z);
            p.d.draw_cube(
                center,
                kernel,
                kernel,
                kernel,
                mix(GAS_BURNING, ARC_CORE, glow),
            );
        }
    }
}

/// O arco de cada vela acesa. Chamar depois de desenhar as peças (e do `flush`), para elas o taparem.
pub fn draw_sparks<D: RaylibDraw3D>(world: &World, d: &mut D) {
    if !world.query::<&SparkPlug>().iter().any(|p| p.glow > 0.0) {
        return;
    }
    for (e, plug) in world.query::<(Entity, &SparkPlug)>().iter() {
        let glow = plug.glow;
        if glow <= 0.0 {
            continue;
        }
        let (Ok(f), Ok(c)) = (
            world.get::<&Frame>(plug.cylinder).map(|f| *f),
            world.get::<&Cylinder>(plug.cylinder),
        ) else {
            continue;
        };
        let (deck, z, x) = (c.deck_h, c.z + plug.z_offset, plug.x);
        let seed = e
            .id()
            .wrapping_mul(0x045D_9F3B)
            .wrapping_add(glow.to_bits());
        let base = deck - plug.tip_depth;
        let end = |h: f32| to3d(f.p(x, h), z);
        arc(
            d,
            end(base + ARC_TOP),
            end(base + ARC_BOTTOM),
            glow,
            seed,
            1.0,
        );
    }
}

/// O arco entre as pontas dos eletrodos (`top` e `bottom`, no mundo 3D): um zigue-zague de cubos com o contorno azul
/// por fora do núcleo branco, e um ramo a mais quando a faísca está forte. `seed` muda a forma a cada quadro e
/// `scale` ajusta o tamanho à vela (1 = a dos pistões).
pub fn arc<D: RaylibDraw3D>(
    d: &mut D,
    top: Vector3,
    bottom: Vector3,
    glow: f32,
    seed: u32,
    scale: f32,
) {
    let steps = 5;
    let mut points = Vec::new();
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let wobble = if i == 0 || i == steps {
            0.0
        } else {
            2.6 * scale
        };
        let off = Vector3::new(
            jitter(seed.wrapping_add(i)),
            jitter(seed.wrapping_add(25 + i)),
            jitter(seed.wrapping_add(50 + i)),
        ) * wobble;
        points.push(top + (bottom - top) * t + off);
    }
    let size = (1.6 + 1.6 * glow) * scale;
    for w in points.windows(2) {
        let n = 3;
        for k in 0..n {
            let q = w[0] + (w[1] - w[0]) * (k as f32 / n as f32);
            d.draw_cube(
                q,
                size + 1.6 * scale,
                size + 1.6 * scale,
                size + 1.6 * scale,
                ARC_EDGE,
            );
            d.draw_cube(q, size, size, size, ARC_CORE);
        }
    }
    if glow > 0.6 {
        let mid = points[points.len() / 2];
        let side = Vector3::new(
            jitter(seed ^ 0x77) * 7.0,
            jitter(seed ^ 0x99) * 3.0,
            jitter(seed ^ 0x55) * 7.0,
        ) * scale;
        for k in 1..=3 {
            d.draw_cube(mid + side * (k as f32 / 3.0), size, size, size, ARC_CORE);
        }
    }
}
