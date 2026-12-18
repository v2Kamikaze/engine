//! Borboleta: de 0 (fechada) a 1 (toda aberta). Controla a pressão do coletor e, com ela, a carga.

/// Quanto a abertura muda por segundo ao segurar a tecla.
const RATE: f32 = 0.8;

#[derive(Clone, Copy, Debug)]
pub struct Throttle {
    opening: f32,
}

impl Default for Throttle {
    /// Começa toda aberta, que é o que mostra a curva de torque máximo.
    fn default() -> Self {
        Self { opening: 1.0 }
    }
}

impl Throttle {
    pub fn opening(&self) -> f32 {
        self.opening
    }

    pub fn open(&mut self, dt: f32) {
        self.opening = (self.opening + RATE * dt).min(1.0);
    }

    pub fn close(&mut self, dt: f32) {
        self.opening = (self.opening - RATE * dt).max(0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_stays_between_zero_and_one() {
        let mut t = Throttle::default();
        assert_eq!(t.opening(), 1.0);
        t.close(100.0);
        assert_eq!(t.opening(), 0.0);
        t.open(100.0);
        assert_eq!(t.opening(), 1.0);
    }
}
