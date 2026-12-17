use super::{mesh::{Facing, Mesh}, raster::{Framebuffer, Vertex}, scene};
use crate::view::flat::BG;
use raylib::prelude::*;

const DEFAULT_YAW: f32 = -32.0;
const DEFAULT_PITCH: f32 = 26.0;
/// As faces de dentro (cortes) vencem as de fora que ficam no mesmo plano, como o piso da tampa de
/// válvulas sobre o topo do cabeçote. É pequeno perto das folgas reais entre as peças (2 ou mais).
const INTERIOR_BIAS: f32 = 0.3;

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
    /// Tamanho de um pixel de arte, em pixels da janela.
    pixel: f32,
    frame: Framebuffer,
    /// Vértices projetados do polígono em curso (reaproveitado para não alocar por polígono).
    scratch: Vec<Vertex>,
}

fn rotate(p: Vector3, yaw: f32, pitch: f32) -> Vector3 {
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    let (x, z) = (p.x * cy + p.z * sy, -p.x * sy + p.z * cy);
    Vector3::new(x, p.y * cp - z * sp, p.y * sp + z * cp)
}

impl Iso {
    /// `width` x `height` em pixels de arte; `pixel` é o tamanho de cada um na janela.
    pub fn new(width: usize, height: usize, pixel: f32) -> Self {
        Self {
            fit: None,
            yaw: DEFAULT_YAW.to_radians(),
            pitch: DEFAULT_PITCH.to_radians(),
            zoom: 1.0,
            pixel,
            frame: Framebuffer::new(width, height),
            scratch: Vec::new(),
        }
    }

    /// Recalcula o enquadramento (chame ao trocar de motor). Mantém o ângulo da câmera.
    pub fn reset(&mut self) {
        self.fit = None;
    }

    /// Volta a câmera ao ângulo e zoom iniciais.
    pub fn reset_camera(&mut self) {
        self.yaw = DEFAULT_YAW.to_radians();
        self.pitch = DEFAULT_PITCH.to_radians();
        self.zoom = 1.0;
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

    /// O quadro pronto, RGBA, para enviar à textura da cena.
    pub fn pixels(&self) -> &[u8] {
        self.frame.pixels()
    }

    /// Rasteriza o motor. `origin` é o ponto da janela onde fica o centro do motor (a interface
    /// ocupa as bordas); `win_w` e `win_h` só servem ao enquadramento.
    pub fn render(&mut self, world: &hecs::World, win_w: f32, win_h: f32, origin: Vector2) {
        let (yaw, pitch, pixel) = (self.yaw, self.pitch, self.pixel);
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
        // da câmera para o buffer: y da tela cresce para baixo; z é a profundidade
        let project = |r: Vector3, bias: f32| -> Vertex { [(origin.x + r.x * scale) / pixel, (origin.y - r.y * scale) / pixel, r.z + bias] };

        let light = Vector3::new(-0.45, 0.75, 0.55).normalize();
        self.frame.clear(BG);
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
            let shade_n = if poly.facing == Facing::Back { -n } else { n };
            // 4 tons discretos (estilo pixel art) a partir da luz fixa em espaço de câmera
            let q = (shade_n.dot(light).clamp(0.0, 1.0) * 3.0).round() / 3.0;
            let k = 0.45 + 0.55 * q;
            let c = poly.color;
            let col = Color::new((c.r as f32 * k) as u8, (c.g as f32 * k) as u8, (c.b as f32 * k) as u8, c.a);

            let bias = if poly.facing == Facing::Back { INTERIOR_BIAS } else { 0.0 };
            self.scratch.clear();
            self.scratch.extend(poly.pts.iter().map(|&p| project(rot(p), bias)));
            let pts = &self.scratch;
            if pts.len() == 4 {
                // quadriláteros (laterais de cilindros e prismas) são convexos: 2 triângulos bastam
                self.frame.triangle(pts[0], pts[1], pts[2], col);
                self.frame.triangle(pts[0], pts[2], pts[3], col);
            } else {
                // contornos maiores (tampas, cames): leque a partir do centro
                let inv = 1.0 / pts.len() as f32;
                let sum = pts.iter().fold([0.0; 3], |a, v| [a[0] + v[0], a[1] + v[1], a[2] + v[2]]);
                let center = [sum[0] * inv, sum[1] * inv, sum[2] * inv];
                for i in 0..pts.len() {
                    self.frame.triangle(center, pts[i], pts[(i + 1) % pts.len()], col);
                }
            }
        }
        for dot in &mesh.dots {
            let v = project(rot(dot.pos), 0.0);
            self.frame.dot(v[0], v[1], v[2], dot.color);
        }
    }
}
