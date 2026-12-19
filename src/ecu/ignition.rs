//! Centelha: o instante em que a ECU manda a vela faiscar. É o começo da expansão de cada câmara
//! (`Cycle::fire_phase_deg`); a faísca e a chama inicial duram `SPARK_WINDOW_DEG` de eixo.
//! Não há avanço de ignição: a centelha sai exatamente no começo da expansão.

use super::cycle::Cycle;

/// Quanto dura a faísca com a chama inicial, em graus de eixo depois da ignição.
pub const SPARK_WINDOW_DEG: f32 = 40.0;
/// Quantos graus de eixo depois da centelha a chama começa: o núcleo leva um tempo para se formar e só então a
/// mistura explode (valor do modelo, não medido).
pub const IGNITION_DELAY_DEG: f32 = 20.0;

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

/// A centelha saiu entre duas fases do ciclo (`prev` exclusiva, `cur` inclusiva)? Serve para quem amostra o
/// motor quadro a quadro: na animação rápida a janela de `SPARK_WINDOW_DEG` cabe inteira entre dois quadros e
/// `spark` sozinha a perderia. Vale para o motor girando para frente; parado (`prev == cur`) não dispara.
pub fn fired_between(cycle: Cycle, prev: f32, cur: f32) -> bool {
    let period = cycle.period() as f32;
    let advance = (cur - prev).rem_euclid(period);
    if advance == 0.0 {
        return false;
    }
    let to_fire = (cycle.fire_phase_deg().to_radians() as f32 - prev).rem_euclid(period);
    to_fire > 0.0 && to_fire <= advance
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

    #[test]
    fn firing_is_detected_when_the_fire_phase_is_crossed() {
        for cycle in [Cycle::FourStroke, Cycle::Rotary] {
            let fire = cycle.fire_phase_deg() as f32;
            let at = |deg: f32| deg.to_radians();
            assert!(
                fired_between(cycle, at(fire - 1.0), at(fire + 1.0)),
                "{cycle:?}: cruzou"
            );
            assert!(
                fired_between(cycle, at(fire - 1.0), at(fire)),
                "{cycle:?}: terminou no ponto"
            );
            assert!(
                !fired_between(cycle, at(fire), at(fire + 1.0)),
                "{cycle:?}: já tinha disparado"
            );
            assert!(!fired_between(cycle, at(fire + 1.0), at(fire + 2.0)));
            assert!(!fired_between(cycle, at(fire - 2.0), at(fire - 1.0)));
            assert!(
                !fired_between(cycle, at(fire), at(fire)),
                "parado não dispara"
            );
        }
    }

    /// Girando em passos de qualquer tamanho (até 170°, mais que a janela da faísca), cada volta do ciclo dá
    /// exatamente um disparo, inclusive na virada do ciclo.
    #[test]
    fn each_cycle_fires_exactly_once_whatever_the_step() {
        for cycle in [Cycle::FourStroke, Cycle::Rotary] {
            let period = cycle.period() as f32;
            for step_deg in [0.5f32, 7.0, 40.0, 41.0, 90.0, 170.0] {
                let step = step_deg.to_radians();
                let (mut prev, mut fires) = (0.3f32, 0);
                let mut cur = prev;
                let mut turned = 0.0;
                while turned < 5.0 * period {
                    cur = (cur + step).rem_euclid(period);
                    turned += step;
                    if fired_between(cycle, prev, cur) {
                        fires += 1;
                    }
                    prev = cur;
                }
                let expected = (turned / period).floor() as i32;
                assert!(
                    (fires - expected).abs() <= 1,
                    "{cycle:?} passo {step_deg}°: {fires} disparos em {:.2} ciclos",
                    turned / period
                );
            }
        }
    }
}
