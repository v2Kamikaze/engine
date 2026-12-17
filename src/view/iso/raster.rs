//! Rasterizador por software com buffer de profundidade (z-buffer). Desenha na resolução baixa da
//! cena (um pixel aqui = um "pixel de arte"), então a oclusão é exata por pixel e o custo depende da
//! área coberta, não de quantos polígonos há na cena.

use raylib::prelude::Color;

/// Vértice já projetado: x, y em pixels do buffer e z de profundidade (maior = mais perto).
pub type Vertex = [f32; 3];

pub struct Framebuffer {
    width: usize,
    height: usize,
    /// RGBA, linha 0 em cima.
    color: Vec<u8>,
    depth: Vec<f32>,
}

impl Framebuffer {
    pub fn new(width: usize, height: usize) -> Self {
        Self { width, height, color: vec![0; width * height * 4], depth: vec![f32::MIN; width * height] }
    }

    pub fn pixels(&self) -> &[u8] {
        &self.color
    }

    pub fn clear(&mut self, bg: Color) {
        let (pixels, _) = self.color.as_chunks_mut::<4>();
        pixels.fill([bg.r, bg.g, bg.b, 255]);
        self.depth.fill(f32::MIN);
    }

    /// Um pixel, com teste de profundidade.
    pub fn dot(&mut self, x: f32, y: f32, z: f32, col: Color) {
        if x < 0.0 || y < 0.0 {
            return;
        }
        let (xi, yi) = (x as usize, y as usize);
        if xi < self.width && yi < self.height {
            self.put(yi * self.width + xi, z, col);
        }
    }

    #[inline]
    fn put(&mut self, i: usize, z: f32, col: Color) {
        // `>=`: entre superfícies coincidentes vence a desenhada depois, sempre a mesma (sem tremer)
        if z >= self.depth[i] {
            self.depth[i] = z;
            self.color[i * 4..i * 4 + 4].copy_from_slice(&[col.r, col.g, col.b, 255]);
        }
    }

    /// Triângulo preenchido, em qualquer sentido de enrolamento. As amostras ficam no centro do
    /// pixel. Varre linha a linha: acha o trecho coberto pelas arestas e interpola a profundidade
    /// pelo plano do triângulo (projeção ortográfica, então é exato).
    pub fn triangle(&mut self, a: Vertex, b: Vertex, c: Vertex, col: Color) {
        let det = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
        if det.abs() < 1e-6 {
            return;
        }
        let dzdx = ((b[2] - a[2]) * (c[1] - a[1]) - (c[2] - a[2]) * (b[1] - a[1])) / det;
        let dzdy = ((c[2] - a[2]) * (b[0] - a[0]) - (b[2] - a[2]) * (c[0] - a[0])) / det;

        // ordena de cima para baixo
        let mut v = [a, b, c];
        v.sort_by(|p, q| p[1].total_cmp(&q[1]));
        let [top, mid, bot] = v;

        let y0 = (top[1] - 0.5).ceil().max(0.0) as i32;
        let y1 = ((bot[1] - 0.5).floor() as i32).min(self.height as i32 - 1);
        let x_at = |p: Vertex, q: Vertex, y: f32| if q[1] == p[1] { p[0] } else { p[0] + (y - p[1]) * (q[0] - p[0]) / (q[1] - p[1]) };
        // tolerância para não abrir frestas entre polígonos vizinhos
        const EPS: f32 = 1e-3;
        let last_col = self.width as i32 - 1;
        for y in y0..=y1 {
            let yc = y as f32 + 0.5;
            let long = x_at(top, bot, yc);
            let short = if yc < mid[1] { x_at(top, mid, yc) } else { x_at(mid, bot, yc) };
            let (lo, hi) = if long < short { (long, short) } else { (short, long) };
            let x0 = ((lo - 0.5 - EPS).ceil() as i32).max(0);
            let x1 = ((hi - 0.5 + EPS).floor() as i32).min(last_col);
            if x0 > x1 {
                continue;
            }
            let mut z = a[2] + dzdx * (x0 as f32 + 0.5 - a[0]) + dzdy * (yc - a[1]);
            let row = y as usize * self.width;
            for x in x0..=x1 {
                self.put(row + x as usize, z, col);
                z += dzdx;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(fb: &Framebuffer, x: usize, y: usize) -> [u8; 3] {
        let i = (y * fb.width + x) * 4;
        [fb.color[i], fb.color[i + 1], fb.color[i + 2]]
    }

    #[test]
    fn nearer_triangle_wins_regardless_of_draw_order() {
        let red = Color::new(255, 0, 0, 255);
        let blue = Color::new(0, 0, 255, 255);
        for near_first in [true, false] {
            let mut fb = Framebuffer::new(8, 8);
            fb.clear(Color::BLACK);
            let draw_near = |fb: &mut Framebuffer| fb.triangle([0.0, 0.0, 5.0], [8.0, 0.0, 5.0], [0.0, 8.0, 5.0], red);
            let draw_far = |fb: &mut Framebuffer| fb.triangle([0.0, 0.0, 1.0], [8.0, 0.0, 1.0], [0.0, 8.0, 1.0], blue);
            if near_first {
                draw_near(&mut fb);
                draw_far(&mut fb);
            } else {
                draw_far(&mut fb);
                draw_near(&mut fb);
            }
            assert_eq!(at(&fb, 1, 1), [255, 0, 0]);
        }
    }

    #[test]
    fn both_windings_fill_and_outside_stays_background() {
        let mut fb = Framebuffer::new(8, 8);
        fb.clear(Color::BLACK);
        fb.triangle([0.0, 0.0, 0.0], [0.0, 8.0, 0.0], [8.0, 0.0, 0.0], Color::WHITE);
        assert_eq!(at(&fb, 1, 1), [255, 255, 255]);
        assert_eq!(at(&fb, 7, 7), [0, 0, 0]);
    }

    #[test]
    fn adjacent_triangles_leave_no_gap() {
        let mut fb = Framebuffer::new(16, 16);
        fb.clear(Color::BLACK);
        // quadrado partido na diagonal
        fb.triangle([1.0, 1.0, 0.0], [15.0, 1.0, 0.0], [15.0, 15.0, 0.0], Color::WHITE);
        fb.triangle([1.0, 1.0, 0.0], [15.0, 15.0, 0.0], [1.0, 15.0, 0.0], Color::WHITE);
        for y in 1..15 {
            for x in 1..15 {
                assert_eq!(at(&fb, x, y), [255, 255, 255], "furo em {x},{y}");
            }
        }
    }
}
