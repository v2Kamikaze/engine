use super::{
    assets::{Assets, Part},
    matrix::Mat4,
};
use crate::ecs::Frame;
use raylib::prelude::*;

/// Põe peças de voxel no mundo 3D. As coordenadas do motor são as da tela (y para baixo) mais o
/// `z` ao longo do virabrequim; aqui o y sobe, então toda conversão passa por `to3d`.
pub struct Painter<'a, D: RaylibDraw3D> {
    pub assets: &'a mut Assets,
    pub d: &'a mut D,
    /// Do alvo para a câmera: os cortes abrem para este lado.
    pub view: Vector3,
}

/// Ponto do plano do motor (tela) mais a posição ao longo do virabrequim, no mundo 3D.
pub fn to3d(p: Vector2, z: f32) -> Vector3 {
    Vector3::new(p.x, -p.y, z)
}

/// Ponto de um cilindro (largura `x`, altura `h` ao longo do eixo, posição `z`) no mundo 3D.
pub fn at(f: &Frame, x: f32, h: f32, z: f32) -> Vector3 {
    to3d(f.p(x, h), z)
}

/// Giro em torno de z que leva o +y do modelo para a direção `dir` (no plano xy do mundo).
pub fn aim(dir: Vector2) -> Mat4 {
    Mat4::rot_z((-dir.x).atan2(dir.y))
}

/// Giro que alinha o +y do modelo com o eixo de um cilindro.
pub fn axis_rot(f: &Frame) -> Mat4 {
    aim(Vector2::new(f.u.x, -f.u.y))
}

/// Giro que leva o +y do modelo para a direção `d` no espaço (para peças compridas em qualquer sentido):
/// primeiro inclina em torno de x para a componente z, depois gira em torno de z para o plano xy.
pub fn aim3(d: Vector3) -> Mat4 {
    let len = d.length();
    if len < 1e-6 {
        return Mat4::IDENTITY;
    }
    let tilt = (d.z / len).clamp(-1.0, 1.0).asin();
    let turn = if d.x.abs() + d.y.abs() < 1e-6 {
        0.0
    } else {
        (-d.x).atan2(d.y)
    };
    Mat4::rot_x(tilt).then(Mat4::rot_z(turn))
}

impl<D: RaylibDraw3D> Painter<'_, D> {
    /// Tubo redondo de `a` a `b`, em qualquer direção.
    pub fn pipe(&mut self, a: Vector3, b: Vector3, diameter: f32, tint: Color) {
        let length = (b - a).length();
        if length < 1e-3 {
            return;
        }
        self.part(
            Part::Cylinder,
            (a + b) * 0.5,
            aim3(b - a),
            Vector3::new(diameter, length, diameter),
            tint,
        );
    }

    pub fn part(&mut self, part: Part, center: Vector3, rot: Mat4, size: Vector3, tint: Color) {
        self.assets.draw(self.d, part, center, rot, size, tint);
    }

    /// Peça esticada de `a` a `b`, no mesmo `z`; `width` e `depth` são as outras duas medidas.
    pub fn bar(&mut self, part: Part, a: Vector3, b: Vector3, width: f32, depth: f32, tint: Color) {
        let d = b - a;
        let length = Vector2::new(d.x, d.y).length();
        if length < 1e-3 {
            return;
        }
        self.part(
            part,
            (a + b) * 0.5,
            aim(Vector2::new(d.x, d.y)),
            Vector3::new(width, length, depth),
            tint,
        );
    }

    /// Peça ao longo do eixo de um cilindro, de `h0` a `h1`, deslocada `x` para o lado.
    #[allow(clippy::too_many_arguments)]
    pub fn along(
        &mut self,
        part: Part,
        f: &Frame,
        x: f32,
        (h0, h1): (f32, f32),
        z: f32,
        (width, depth): (f32, f32),
        tint: Color,
    ) {
        self.bar(part, at(f, x, h0, z), at(f, x, h1, z), width, depth, tint);
    }

    /// Meio tubo ao longo do eixo de um cilindro, girado em torno dele para a abertura ficar
    /// virada para a câmera: o interior aparece de qualquer lado.
    pub fn cutaway(&mut self, f: &Frame, (h0, h1): (f32, f32), z: f32, diameter: f32, tint: Color) {
        let axis = Vector2::new(f.u.x, -f.u.y);
        let to_axis = Vector3::new(axis.x, axis.y, 0.0);
        // a componente da vista perpendicular ao eixo, em (largura local, profundidade local)
        let across = self.view - to_axis * self.view.dot(to_axis);
        let width = Vector3::new(axis.y, -axis.x, 0.0);
        let turn = across.dot(width).atan2(across.z);
        let (a, b) = (at(f, 0.0, h0, z), at(f, 0.0, h1, z));
        let d = b - a;
        let length = Vector2::new(d.x, d.y).length();
        self.part(
            Part::HalfTube,
            (a + b) * 0.5,
            Mat4::rot_y(turn).then(aim(axis)),
            Vector3::new(diameter, length, diameter),
            tint,
        );
    }

    /// Peça redonda ao longo do virabrequim, de `z0` a `z1`, centrada em `c` (ponto do plano).
    pub fn axle(
        &mut self,
        part: Part,
        c: Vector2,
        (z0, z1): (f32, f32),
        diameter: f32,
        tint: Color,
    ) {
        let center = to3d(c, (z0 + z1) * 0.5);
        // -90°: o +y local vira -z e o +z local (a abertura do meio tubo) vira +y, para cima
        self.part(
            part,
            center,
            Mat4::rot_x(-std::f32::consts::FRAC_PI_2),
            Vector3::new(diameter, (z1 - z0).abs(), diameter),
            tint,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// O +y do modelo vai parar na direção pedida, para qualquer direção.
    #[test]
    fn aim3_points_the_model_axis_along_the_direction() {
        for d in [
            (0.0, 1.0, 0.0),
            (1.0, 0.0, 0.0),
            (0.0, 0.0, 1.0),
            (0.0, 0.0, -1.0),
            (1.0, 2.0, 3.0),
            (-3.0, 1.0, -2.0),
            (0.5, -4.0, 1.0),
        ] {
            let d = Vector3::new(d.0, d.1, d.2);
            let m = aim3(d).to_raylib();
            let out = Vector3::new(m.m4, m.m5, m.m6); // a imagem de (0, 1, 0)
            let want = d.normalize();
            assert!((out - want).length() < 1e-5, "{d:?}: {out:?} vs {want:?}");
        }
    }
}
