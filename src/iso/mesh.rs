//! Malha 3D mínima: polígonos com normal e cor. Eixos do mundo: X para a direita,
//! Y para cima, Z ao longo do eixo do virabrequim (em direção a quem olha).

use raylib::prelude::*;
use std::f32::consts::TAU;

const SEGMENTS: usize = 20;

#[derive(Clone, Copy, PartialEq)]
pub enum Facing {
    /// Desenha a face quando ela aponta para a câmera (superfície externa).
    Front,
    /// Desenha a face quando ela aponta para longe da câmera (interior de um corte).
    Back,
    /// Só as faces quase de perfil (de 0 até esse valor de normal·câmera): deixa uma "janela"
    /// de corte e mostra apenas a borda da parede.
    Rim(f32),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Caps {
    None,
    Both,
}

pub struct Poly {
    pub pts: Vec<Vector3>,
    pub normal: Vector3,
    pub color: Color,
    pub facing: Facing,
}

pub struct Dot {
    pub pos: Vector3,
    pub color: Color,
}

#[derive(Default)]
pub struct Mesh {
    pub polys: Vec<Poly>,
    pub dots: Vec<Dot>,
}

impl Mesh {
    /// Cilindro de `a` até `b`, com eixo em qualquer direção.
    pub fn cylinder(&mut self, a: Vector3, b: Vector3, r: f32, color: Color, facing: Facing, caps: Caps) {
        let d = (b - a).normalize();
        let helper = if d.z.abs() < 0.9 { Vector3::new(0.0, 0.0, 1.0) } else { Vector3::new(1.0, 0.0, 0.0) };
        let e1 = d.cross(helper).normalize();
        let e2 = d.cross(e1);
        let dir = |t: f32| e1 * t.cos() + e2 * t.sin();
        for i in 0..SEGMENTS {
            let t0 = TAU * i as f32 / SEGMENTS as f32;
            let t1 = TAU * (i + 1) as f32 / SEGMENTS as f32;
            self.polys.push(Poly {
                pts: vec![a + dir(t0) * r, a + dir(t1) * r, b + dir(t1) * r, b + dir(t0) * r],
                normal: dir((t0 + t1) / 2.0),
                color,
                facing,
            });
        }
        let ring = |c: Vector3| (0..SEGMENTS).map(|i| c + dir(TAU * i as f32 / SEGMENTS as f32) * r).collect::<Vec<_>>();
        if caps == Caps::Both {
            self.polys.push(Poly { pts: ring(a), normal: -d, color, facing });
            self.polys.push(Poly { pts: ring(b), normal: d, color, facing });
        }
    }

    /// Prisma: contorno plano em XY (Y para cima) extrudado de `z0` a `z1`.
    pub fn prism(&mut self, outline: &[Vector2], z0: f32, z1: f32, color: Color) {
        self.prism_facing(outline, z0, z1, color, Facing::Front);
    }

    /// Como `prism`, escolhendo quais faces desenhar (ex.: só o interior, para um corte).
    pub fn prism_facing(&mut self, outline: &[Vector2], z0: f32, z1: f32, color: Color, facing: Facing) {
        let n = outline.len();
        let area: f32 = (0..n).map(|i| {
            let (p, q) = (outline[i], outline[(i + 1) % n]);
            p.x * q.y - q.x * p.y
        }).sum();
        let ccw = area > 0.0;
        let at = |p: Vector2, z: f32| Vector3::new(p.x, p.y, z);
        for i in 0..n {
            let (p, q) = (outline[i], outline[(i + 1) % n]);
            let e = q - p;
            let len = e.length().max(1e-4);
            let (nx, ny) = if ccw { (e.y / len, -e.x / len) } else { (-e.y / len, e.x / len) };
            self.polys.push(Poly {
                pts: vec![at(p, z0), at(q, z0), at(q, z1), at(p, z1)],
                normal: Vector3::new(nx, ny, 0.0),
                color,
                facing,
            });
        }
        self.polys.push(Poly { pts: outline.iter().map(|&p| at(p, z1)).collect(), normal: Vector3::new(0.0, 0.0, 1.0), color, facing });
        self.polys.push(Poly { pts: outline.iter().map(|&p| at(p, z0)).collect(), normal: Vector3::new(0.0, 0.0, -1.0), color, facing });
    }
}
