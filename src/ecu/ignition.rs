//! Centelha: o instante em que a ECU manda a vela faiscar. É o começo da expansão de cada câmara
//! (`Cycle::fire_phase_deg`); a faísca e a chama inicial duram `SPARK_WINDOW_DEG` de eixo.
//! Não há avanço de ignição: a centelha sai exatamente no começo da expansão.

use super::cycle::Cycle;

/// Quanto dura a faísca com a chama inicial, em graus de eixo depois da ignição.
pub const SPARK_WINDOW_DEG: f32 = 40.0;

/// Intensidade da centelha numa câmara com a fase de ciclo dada (em rad): 1 na ignição, caindo
/// linearmente a 0 no fim da janela; 0 fora dela.
pub fn spark(cycle: Cycle, phase: f32) -> f32 {
    let since = phase.to_degrees() - cycle.fire_phase_deg() as f32;
    if (0.0..SPARK_WINDOW_DEG).contains(&since) {
        1.0 - since / SPARK_WINDOW_DEG
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spark_starts_at_the_fire_phase_and_fades() {
        for cycle in [Cycle::FourStroke, Cycle::Rotary] {
            let fire = cycle.fire_phase_deg() as f32;
            assert_eq!(spark(cycle, (fire - 1.0).to_radians()), 0.0);
            assert!((spark(cycle, fire.to_radians()) - 1.0).abs() < 1e-5);
            let mid = spark(cycle, (fire + SPARK_WINDOW_DEG / 2.0).to_radians());
            assert!((mid - 0.5).abs() < 1e-4);
            assert_eq!(spark(cycle, (fire + SPARK_WINDOW_DEG).to_radians()), 0.0);
        }
    }
}
