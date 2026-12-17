//! Vista isométrica: projeta a malha 3D em ortográfica, sombreia em poucos tons e
//! desenha de trás para frente. Usa a mesma textura pixelada da vista em corte.

mod mesh;
mod scene;

use mesh::{Facing, Mesh};
use raylib::prelude::*;

const DEFAULT_YAW: f32 = -32.0;
const DEFAULT_PITCH: f32 = 26.0;

/// Centro e raio do motor, para enquadrar sem depender do ângulo da câmera.
struct Fit {
    center: Vector3,
    scale: f32,
}

pub struct Iso {
    fit: Option<Fit>,
    /// Ângulos da câmera em radianos e ampliação extra (zoom).
    yaw: f32,
    pitch: f32,
    zoom: f32,
}

impl Default for Iso {
    fn default() -> Self {
        Self { fit: None, yaw: DEFAULT_YAW.to_radians(), pitch: DEFAULT_PITCH.to_radians(), zoom: 1.0 }
    }
}

fn rotate(p: Vector3, yaw: f32, pitch: f32) -> Vector3 {
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    let (x, z) = (p.x * cy + p.z * sy, -p.x * sy + p.z * cy);
    Vector3::new(x, p.y * cp - z * sp, p.y * sp + z * cp)
}

fn tri(d: &mut RaylibDrawHandle, a: Vector2, b: Vector2, c: Vector2, col: Color) {
    d.draw_triangle(a, b, c, col);
    d.draw_triangle(a, c, b, col);
}

impl Iso {
    /// Recalcula o enquadramento (chame ao trocar de motor). Mantém o ângulo da câmera.
    pub fn reset(&mut self) {
        self.fit = None;
    }

    /// Volta a câmera ao ângulo e zoom iniciais.
    pub fn reset_camera(&mut self) {
        *self = Self { fit: self.fit.take(), ..Self::default() };
    }

    /// Gira a câmera a partir do movimento do mouse (em pixels).
    pub fn orbit(&mut self, dx: f32, dy: f32) {
        self.yaw += dx * 0.008;
        self.pitch = (self.pitch + dy * 0.008).clamp(-1.4, 1.4);
    }

    /// Zoom pela roda do mouse.
    pub fn zoom_by(&mut self, wheel: f32) {
        self.zoom = (self.zoom * (1.0 + wheel * 0.1)).clamp(0.3, 4.0);
    }

    /// Desenha em coordenadas da janela (a câmera do chamador faz a ampliação do pixel).
    /// `origin` é o ponto da tela onde fica o centro do motor (a interface ocupa as bordas).
    pub fn draw(&mut self, world: &hecs::World, d: &mut RaylibDrawHandle, win_w: f32, win_h: f32, origin: Vector2, pixel: f32) {
        let (yaw, pitch) = (self.yaw, self.pitch);
        let mesh: Mesh = scene::build(world);

        if self.fit.is_none() {
            let (mut lo, mut hi) = (Vector3::new(f32::MAX, f32::MAX, f32::MAX), Vector3::new(f32::MIN, f32::MIN, f32::MIN));
            for p in mesh.polys.iter().flat_map(|p| p.pts.iter()) {
                lo = Vector3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
                hi = Vector3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
            }
            let center = (lo + hi) * 0.5;
            let radius = ((hi - lo) * 0.5).length().max(1.0);
            self.fit = Some(Fit { center, scale: win_w.min(win_h) * 0.46 / radius });
        }
        let fit = self.fit.as_ref().unwrap();
        let (center3, scale) = (fit.center, fit.scale * self.zoom);
        let rot = |p: Vector3| rotate(p - center3, yaw, pitch);
        let snap = |v: f32| (v / pixel).round() * pixel;
        let to_screen = |r: Vector3| Vector2::new(snap(origin.x + r.x * scale), snap(origin.y - r.y * scale));

        enum Item<'a> {
            Poly(&'a mesh::Poly, Vector3, Vec<Vector3>),
            Dot(&'a mesh::Dot, Vector3),
        }
        let light = Vector3::new(-0.45, 0.75, 0.55).normalize();
        let mut items: Vec<(f32, Item)> = Vec::new();
        for poly in &mesh.polys {
            let n = rotate(poly.normal, yaw, pitch);
            let visible = match poly.facing {
                Facing::Front => n.z > 0.0,
                Facing::Back => n.z < 0.0,
                Facing::Rim(t) => n.z > 0.0 && n.z < t,
            };
            if !visible {
                continue;
            }
            let rp: Vec<Vector3> = poly.pts.iter().map(|&p| rot(p)).collect();
            let depth = rp.iter().map(|p| p.z).sum::<f32>() / rp.len() as f32;
            let shade_n = if poly.facing == Facing::Back { -n } else { n };
            items.push((depth, Item::Poly(poly, shade_n, rp)));
        }
        for dot in &mesh.dots {
            let r = rot(dot.pos);
            items.push((r.z, Item::Dot(dot, r)));
        }
        items.sort_by(|a, b| a.0.total_cmp(&b.0));

        for (_, item) in items {
            match item {
                Item::Poly(poly, n, rotated) => {
                    // 4 tons discretos (estilo pixel art) a partir da luz fixa em espaço de câmera
                    let q = (n.dot(light).clamp(0.0, 1.0) * 3.0).round() / 3.0;
                    let k = 0.45 + 0.55 * q;
                    let c = poly.color;
                    let col = Color::new((c.r as f32 * k) as u8, (c.g as f32 * k) as u8, (c.b as f32 * k) as u8, c.a);
                    let pts: Vec<Vector2> = rotated.iter().map(|&p| to_screen(p)).collect();
                    let center = pts.iter().fold(Vector2::zero(), |a, &b| a + b) * (1.0 / pts.len() as f32);
                    for i in 0..pts.len() {
                        tri(d, center, pts[i], pts[(i + 1) % pts.len()], col);
                    }
                }
                Item::Dot(dot, r) => {
                    let p = to_screen(r);
                    d.draw_rectangle(p.x as i32, p.y as i32, pixel as i32, pixel as i32, dot.color);
                }
            }
        }
    }
}
