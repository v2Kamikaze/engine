use super::{Basis, FiringGeometry};

/// Resultado: o que a esteira precisa para que o motor dispare como declarado.
#[derive(Clone, Debug)]
pub struct FiringPlan {
    /// Fase do moente de cada cilindro, em graus. Difere da manivela quando o moente é dividido.
    pub cylinder_phases_deg: Vec<f64>,
    /// Algum moente foi dividido (cilindros do mesmo moente com fases diferentes).
    pub split: bool,
    /// Maior diferença, em graus, entre a fase de um cilindro e a da manivela que ele divide.
    pub max_split_deg: f64,
    /// Deslocamento de ciclo de cada cilindro, em graus (múltiplo de 360).
    pub cycle_offsets_deg: Vec<f64>,
    /// Ângulo do virabrequim (0..período) em que cada cilindro dispara.
    pub fire_deg: Vec<f64>,
    /// Cilindros (índice) na ordem de ignição, começando pelo primeiro.
    pub order: Vec<usize>,
    /// Intervalo, em graus, entre cada disparo e o seguinte (na ordem de ignição).
    pub intervals_deg: Vec<f64>,
    /// Todos os intervalos iguais a `período / N`.
    pub even: bool,
    /// Duração do ciclo, em graus de eixo (720 nos de 4 tempos, 1080 na câmara do rotativo).
    pub period_deg: f64,
    pub basis: Basis,
}

impl FiringPlan {
    /// Deriva ordem, intervalos e divisão de moente a partir das fases e voltas de cada cilindro.
    pub(super) fn derive(
        g: &FiringGeometry,
        phases: Vec<f64>,
        turns: Vec<usize>,
        basis: Basis,
    ) -> FiringPlan {
        let n = phases.len();
        let period = g.period_deg;
        let fires: Vec<f64> = (0..n)
            .map(|i| {
                (g.axes_deg[i] - phases[i] + g.fire_phase_deg - 360.0 * turns[i] as f64)
                    .rem_euclid(period)
            })
            .collect();
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|&a, &b| fires[a].total_cmp(&fires[b]));
        // a lista começa pelo cilindro 1
        let start = order.iter().position(|&i| i == 0).unwrap_or(0);
        order.rotate_left(start);
        let intervals: Vec<f64> = (0..n)
            .map(|k| (fires[order[(k + 1) % n]] - fires[order[k]]).rem_euclid(period))
            .map(|d| if n == 1 { period } else { d })
            .collect();
        let step = period / n as f64;
        let even = intervals.iter().all(|d| (d - step).abs() < 1e-3);
        // divisão: diferença entre cada cilindro e o primeiro cilindro do mesmo moente
        let max_split_deg = (0..n)
            .map(|i| {
                let first = g.pins.iter().position(|&p| p == g.pins[i]).unwrap_or(i);
                let d = (phases[i] - phases[first]).rem_euclid(360.0);
                d.min(360.0 - d)
            })
            .fold(0.0, f64::max);
        FiringPlan {
            cylinder_phases_deg: phases,
            split: max_split_deg > 1e-6,
            max_split_deg,
            cycle_offsets_deg: turns.iter().map(|&t| 360.0 * t as f64).collect(),
            fire_deg: fires,
            order,
            intervals_deg: intervals,
            even,
            period_deg: period,
            basis,
        }
    }

    /// Ordem de ignição, ex.: `1-3-4-2`.
    pub fn order_text(&self) -> String {
        self.order
            .iter()
            .map(|i| (i + 1).to_string())
            .collect::<Vec<_>>()
            .join("-")
    }

    /// Ritmo dos disparos, ex.: `even, 180 deg between firings` ou `uneven: 270/450 deg`.
    pub fn rhythm_text(&self) -> String {
        if self.even {
            format!(
                "even, {} deg between firings",
                self.intervals_deg.first().map_or(0.0, |v| v.round())
            )
        } else {
            let mut uniq: Vec<i32> = self
                .intervals_deg
                .iter()
                .map(|v| v.round() as i32)
                .collect();
            uniq.sort_unstable();
            uniq.dedup();
            format!(
                "uneven: {} deg",
                uniq.iter()
                    .map(|v| v.to_string())
                    .collect::<Vec<_>>()
                    .join("/")
            )
        }
    }

    /// Tamanho da divisão do moente, quando houve.
    pub fn split_text(&self) -> Option<String> {
        self.split
            .then(|| format!("split crankpin up to {} deg", self.max_split_deg.round()))
    }

    /// De onde vem a ignição, para a interface.
    pub fn basis_text(&self) -> &'static str {
        match self.basis {
            Basis::Reference => "matches published data",
            Basis::Model => "model choice, not checked",
        }
    }

    /// Resumo numa linha (usado nos testes, que o imprimem).
    #[cfg(test)]
    pub fn summary(&self) -> String {
        let mut text = format!("firing {}  |  {}", self.order_text(), self.rhythm_text());
        if let Some(split) = self.split_text() {
            text.push_str("  |  ");
            text.push_str(&split);
        }
        text
    }
}

/// Confere que nenhum par de cilindros dispara no mesmo ângulo do virabrequim.
#[cfg(test)]
pub fn assert_one_at_a_time(plan: &FiringPlan) {
    let mut f = plan.fire_deg.clone();
    f.sort_by(|a, b| a.total_cmp(b));
    for w in f.windows(2) {
        assert!(
            w[1] - w[0] > 1e-6,
            "dois cilindros disparam juntos: {:?}",
            plan.fire_deg
        );
    }
}
