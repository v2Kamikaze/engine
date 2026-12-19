use raylib::ffi::Matrix;

/// Matriz 4x4 em coluna (`m[coluna * 4 + linha]`), para posicionar cada modelo: o que se escreve
/// `a.then(b)` aplica `a` primeiro e `b` depois.
#[derive(Clone, Copy)]
pub struct Mat4([f32; 16]);

impl Mat4 {
    pub const IDENTITY: Self = Self([
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]);

    pub fn translate(x: f32, y: f32, z: f32) -> Self {
        let mut m = Self::IDENTITY;
        m.0[12] = x;
        m.0[13] = y;
        m.0[14] = z;
        m
    }

    pub fn scale(x: f32, y: f32, z: f32) -> Self {
        let mut m = Self::IDENTITY;
        m.0[0] = x;
        m.0[5] = y;
        m.0[10] = z;
        m
    }

    /// Giro em torno de z (anti-horário, y para cima), em radianos.
    pub fn rot_z(a: f32) -> Self {
        let (s, c) = a.sin_cos();
        let mut m = Self::IDENTITY;
        m.0[0] = c;
        m.0[1] = s;
        m.0[4] = -s;
        m.0[5] = c;
        m
    }

    /// Giro em torno de y, em radianos.
    pub fn rot_y(a: f32) -> Self {
        let (s, c) = a.sin_cos();
        let mut m = Self::IDENTITY;
        m.0[0] = c;
        m.0[2] = -s;
        m.0[8] = s;
        m.0[10] = c;
        m
    }

    /// Giro em torno de x, em radianos.
    pub fn rot_x(a: f32) -> Self {
        let (s, c) = a.sin_cos();
        let mut m = Self::IDENTITY;
        m.0[5] = c;
        m.0[6] = s;
        m.0[9] = -s;
        m.0[10] = c;
        m
    }

    pub fn then(self, next: Self) -> Self {
        let mut out = [0.0; 16];
        for col in 0..4 {
            for row in 0..4 {
                out[col * 4 + row] = (0..4)
                    .map(|k| next.0[k * 4 + row] * self.0[col * 4 + k])
                    .sum();
            }
        }
        Self(out)
    }

    pub fn to_raylib(self) -> Matrix {
        let m = self.0;
        Matrix {
            m0: m[0],
            m1: m[1],
            m2: m[2],
            m3: m[3],
            m4: m[4],
            m5: m[5],
            m6: m[6],
            m7: m[7],
            m8: m[8],
            m9: m[9],
            m10: m[10],
            m11: m[11],
            m12: m[12],
            m13: m[13],
            m14: m[14],
            m15: m[15],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apply(m: Mat4, v: [f32; 3]) -> [f32; 3] {
        let a = m.0;
        [0, 1, 2].map(|r| a[r] * v[0] + a[4 + r] * v[1] + a[8 + r] * v[2] + a[12 + r])
    }

    fn close(a: [f32; 3], b: [f32; 3]) -> bool {
        a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-5)
    }

    #[test]
    fn rotations_and_order() {
        use std::f32::consts::FRAC_PI_2;
        assert!(close(
            apply(Mat4::rot_z(FRAC_PI_2), [1.0, 0.0, 0.0]),
            [0.0, 1.0, 0.0]
        ));
        assert!(close(
            apply(Mat4::rot_x(FRAC_PI_2), [0.0, 1.0, 0.0]),
            [0.0, 0.0, 1.0]
        ));
        assert!(close(
            apply(Mat4::rot_y(FRAC_PI_2), [0.0, 0.0, 1.0]),
            [1.0, 0.0, 0.0]
        ));
        // escala primeiro, depois translada
        let m = Mat4::scale(2.0, 2.0, 2.0).then(Mat4::translate(1.0, 0.0, 0.0));
        assert!(close(apply(m, [1.0, 1.0, 1.0]), [3.0, 2.0, 2.0]));
    }
}
