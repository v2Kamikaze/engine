use raylib::prelude::*;

const DEFAULT_YAW: f32 = -32.0;
const DEFAULT_PITCH: f32 = 26.0;

/// Câmera ortográfica que gira em volta do motor. O enquadramento (centro e tamanho do motor) é
/// recalculado ao trocar de motor; o ângulo e o zoom ficam.
pub struct OrbitCamera {
    yaw: f32,
    pitch: f32,
    zoom: f32,
    fit: Option<Fit>,
}

/// Centro e raio do motor, para enquadrar sem depender do ângulo.
struct Fit {
    center: Vector3,
    radius: f32,
}

impl OrbitCamera {
    pub fn new() -> Self {
        Self {
            yaw: DEFAULT_YAW.to_radians(),
            pitch: DEFAULT_PITCH.to_radians(),
            zoom: 1.0,
            fit: None,
        }
    }

    /// Recalcula o enquadramento no próximo quadro (chame ao trocar de motor).
    pub fn refit(&mut self) {
        self.fit = None;
    }

    /// Volta ao ângulo e ao zoom iniciais.
    pub fn reset(&mut self) {
        *self = Self {
            fit: self.fit.take(),
            ..Self::new()
        };
    }

    /// Gira a partir do movimento do mouse, em pixels.
    pub fn orbit(&mut self, dx: f32, dy: f32) {
        // arrastar "empurra" a cena: a frente do motor acompanha o mouse
        self.yaw -= dx * 0.008;
        self.pitch = (self.pitch + dy * 0.008).clamp(-1.4, 1.4);
    }

    pub fn zoom_by(&mut self, wheel: f32) {
        self.zoom = (self.zoom * (1.0 + wheel * 0.1)).clamp(0.3, 4.0);
    }

    /// Guarda o enquadramento a partir dos pontos do motor, se ainda não houver um.
    pub fn fit_once(&mut self, points: impl Iterator<Item = Vector3>) {
        if self.fit.is_some() {
            return;
        }
        let (mut lo, mut hi) = (
            Vector3::new(f32::MAX, f32::MAX, f32::MAX),
            Vector3::new(f32::MIN, f32::MIN, f32::MIN),
        );
        for p in points {
            lo = Vector3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
            hi = Vector3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
        }
        if lo.x > hi.x {
            return;
        }
        self.fit = Some(Fit {
            center: (lo + hi) * 0.5,
            radius: ((hi - lo) * 0.5).length().max(1.0),
        });
    }

    /// A câmera do raylib. `origin` é o ponto da janela onde o centro do motor deve ficar.
    pub fn camera(&self, win_w: f32, win_h: f32, origin: Vector2, fit_px: f32) -> Camera3D {
        let Some(fit) = &self.fit else {
            return Camera3D::orthographic(
                Vector3::new(0.0, 0.0, 100.0),
                Vector3::zero(),
                Vector3::new(0.0, 1.0, 0.0),
                100.0,
            );
        };
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        let dir = Vector3::new(sy * cp, sp, cy * cp);
        let right = Vector3::new(cy, 0.0, -sy);
        let up = Vector3::new(-sy * sp, cp, -cy * sp);
        // pixels da janela por unidade do mundo
        let scale = fit_px * 0.46 / fit.radius * self.zoom;
        // o motor fica em `origin`, não no centro da janela
        let shift =
            right * (-(origin.x - win_w / 2.0) / scale) + up * ((origin.y - win_h / 2.0) / scale);
        let target = fit.center + shift;
        Camera3D::orthographic(
            target + dir * (fit.radius * 3.0 + 200.0),
            target,
            Vector3::new(0.0, 1.0, 0.0),
            win_h / scale,
        )
    }
}
