//! Rotação do motor: o RPM **real** (o que o medidor mostra, de marcha lenta até a linha
//! vermelha) e o RPM **da animação**, que é muito menor.
//!
//! A 7000 RPM são mais de 100 voltas por segundo: nenhuma tela acompanha, e simular cada passo
//! custaria uma volta inteira por quadro. Então o virabrequim da cena gira num RPM comprimido
//! (de `VISUAL_MIN` a `VISUAL_MAX`) que cresce junto com o real. Abaixo da marcha lenta (que dá para
//! alcançar descendo, até o motor parado) a animação segue proporcional, até parar em 0. Os valores de marcha lenta e
//! linha vermelha são uma escolha do modelo, iguais para todos os motores por enquanto.

/// Marcha lenta.
pub const IDLE: f32 = 800.0;
/// Motor parado: o menor RPM que se alcança descendo.
pub const STOPPED: f32 = 0.0;
/// Limite de giro (corte de ignição).
pub const REDLINE: f32 = 7000.0;
/// Fundo de escala do medidor.
pub const GAUGE_MAX: f32 = 8000.0;
/// RPM da animação na marcha lenta e na linha vermelha.
pub const VISUAL_MIN: f32 = 200.0;
pub const VISUAL_MAX: f32 = 1200.0;
/// Quanto o RPM real sobe ou desce por segundo ao segurar cima/baixo, acima da marcha lenta e abaixo dela
/// (mais devagar, para dar para parar num valor baixo).
const RATE: f32 = 2000.0;
const RATE_BELOW_IDLE: f32 = 200.0;

#[derive(Clone, Copy, Debug)]
pub struct Revs {
    rpm: f32,
}

impl Default for Revs {
    fn default() -> Self {
        Self { rpm: IDLE }
    }
}

impl Revs {
    /// O RPM real.
    pub fn rpm(&self) -> f32 {
        self.rpm
    }

    pub fn raise(&mut self, dt: f32) {
        let rate = if self.rpm < IDLE {
            RATE_BELOW_IDLE
        } else {
            RATE
        };
        self.rpm = (self.rpm + rate * dt).min(REDLINE);
    }

    pub fn lower(&mut self, dt: f32) {
        let rate = if self.rpm <= IDLE {
            RATE_BELOW_IDLE
        } else {
            RATE
        };
        self.rpm = (self.rpm - rate * dt).max(STOPPED);
    }

    /// O RPM com que a animação gira: linear entre `VISUAL_MIN` (marcha lenta) e `VISUAL_MAX`
    /// (linha vermelha), e proporcional ao real abaixo da marcha lenta (0 com o motor parado).
    pub fn visual_rpm(&self) -> f32 {
        if self.rpm < IDLE {
            return VISUAL_MIN * self.rpm / IDLE;
        }
        let t = (self.rpm - IDLE) / (REDLINE - IDLE);
        VISUAL_MIN + (VISUAL_MAX - VISUAL_MIN) * t.clamp(0.0, 1.0)
    }

    /// Quantas vezes mais devagar que o real a animação gira (>= 1).
    pub fn slowdown(&self) -> f32 {
        if self.rpm < IDLE {
            IDLE / VISUAL_MIN
        } else {
            self.rpm / self.visual_rpm()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_rpm_stays_between_stopped_and_redline() {
        let mut revs = Revs::default();
        assert_eq!(revs.rpm(), IDLE);
        revs.lower(100.0);
        assert_eq!(revs.rpm(), STOPPED);
        revs.raise(1000.0);
        assert_eq!(revs.rpm(), REDLINE);
    }

    /// Abaixo da marcha lenta dá para descer devagar até 1 rpm e até parar, e a animação acompanha sem inverter.
    #[test]
    fn below_idle_the_engine_slows_to_a_stop() {
        let mut revs = Revs::default();
        let mut last = revs.visual_rpm();
        let mut seen_one = false;
        for _ in 0..1000 {
            revs.lower(0.005);
            assert!(revs.visual_rpm() <= last);
            assert!(revs.slowdown().is_finite() && revs.slowdown() >= 1.0);
            last = revs.visual_rpm();
            seen_one |= revs.rpm() <= 1.0;
        }
        assert!(seen_one, "passou perto de 1 rpm");
        assert_eq!((revs.rpm(), revs.visual_rpm()), (0.0, 0.0));
        assert_eq!(revs.slowdown(), IDLE / VISUAL_MIN);
    }

    #[test]
    fn animation_is_slower_than_real_and_grows_with_it() {
        let mut revs = Revs::default();
        assert_eq!(revs.visual_rpm(), VISUAL_MIN);
        let mut last = revs.visual_rpm();
        for _ in 0..100 {
            revs.raise(0.05);
            assert!(revs.visual_rpm() >= last);
            assert!(revs.visual_rpm() < revs.rpm());
            last = revs.visual_rpm();
        }
        assert_eq!(revs.visual_rpm(), VISUAL_MAX);
    }
}
