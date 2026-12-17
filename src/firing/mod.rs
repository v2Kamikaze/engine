//! Regra de ignição.
//!
//! Num 4 tempos o ciclo dura 720° de virabrequim. Quando o motor dispara de forma uniforme, os
//! disparos ficam `720° / N` um do outro e **um cilindro dispara por vez**.
//!
//! A geometria só deixa duas coisas livres: a fase de cada moente e, por cilindro, em qual das
//! duas voltas do ciclo ele está (o deslocamento de ciclo, 0° ou 360°). Dois cilindros que
//! sobem e descem juntos (como o 1 e o 4 de um em linha 4) disparam assim com 360° de diferença.
//!
//! ## Quem decide o quê
//!
//! * [`solver`] é genérico: não conhece "em linha", "V" ou "W". Só recebe eixos, moentes e uma regra.
//! * Cada **motor** (`engines/line_engine`, `v_engine`, `vr_engine`, `w_engine`) declara a sua [`FiringRule`]:
//!   se aceita moente dividido, até quantos graus, se prefere arranjo simétrico. Assim a regra de
//!   ignição fica junto da geometria a que pertence, e um motor novo não mexe nos outros.
//! * O resultado é um [`FiringPlan`], calculado uma vez por `AssemblyLine` e consumido pelas estações (fases dos moentes e
//!   deslocamentos de ciclo) e mostrado na interface (`summary`).

pub mod solver;

pub use solver::plan;

/// Política de ignição de um motor (em linha, V, VR, W...).
#[derive(Clone, Copy, Debug)]
pub struct FiringRule {
    /// Aceita **moente dividido**: cilindros do mesmo moente com uma pequena diferença de ângulo
    /// para uniformizar os disparos. Só faz sentido onde há moentes compartilhados (V, W).
    pub allow_split: bool,
    /// Maior diferença de ângulo, em graus, aceita entre cilindros que dividem um moente.
    pub max_split_deg: f64,
    /// Entre as soluções uniformes, escolhe a de manivelas simétricas (ex.: no em linha 4, o 1 e
    /// o 4 na mesma manivela) em vez da primeira encontrada.
    pub prefer_symmetric: bool,
    /// Limite de combinações de fases examinadas na busca por aproximação (controla o tempo
    /// de abertura do programa nos motores grandes).
    pub search_limit: usize,
}

impl FiringRule {
    /// Cada cilindro tem o seu moente: nada a dividir.
    pub const OWN_PINS: Self = Self { allow_split: false, max_split_deg: 0.0, prefer_symmetric: true, search_limit: 2000 };
    /// Cilindros de bancadas diferentes dividem moentes: pode dividir o moente até 30°.
    pub const SHARED_PINS: Self = Self { allow_split: true, max_split_deg: 30.0, prefer_symmetric: true, search_limit: 2000 };
}

/// Resultado da regra: o que a esteira precisa para que o motor dispare na ordem calculada.
#[derive(Clone, Debug)]
pub struct FiringPlan {
    /// Fase do moente de cada cilindro, em graus. Difere da manivela quando o moente é dividido.
    pub cylinder_phases_deg: Vec<f64>,
    /// Algum moente foi dividido para uniformizar a ignição.
    pub split: bool,
    /// Maior diferença, em graus, entre a fase de um cilindro e a da manivela que ele divide.
    pub max_split_deg: f64,
    /// Deslocamento de ciclo de cada cilindro, em graus (múltiplo de 360).
    pub cycle_offsets_deg: Vec<f64>,
    /// Ângulo do virabrequim (0..período) em que cada cilindro dispara. Usado nos testes.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fire_deg: Vec<f64>,
    /// Cilindros (índice) na ordem de ignição, começando pelo primeiro.
    pub order: Vec<usize>,
    /// Intervalo, em graus, entre cada disparo e o seguinte (na ordem de ignição).
    pub intervals_deg: Vec<f64>,
    /// Todos os intervalos iguais a `período / N`.
    pub even: bool,
}

impl FiringPlan {
    /// Ordem de ignição, ex.: `1-3-4-2`.
    pub fn order_text(&self) -> String {
        self.order.iter().map(|i| (i + 1).to_string()).collect::<Vec<_>>().join("-")
    }

    /// Ritmo dos disparos, ex.: `uniforme, 180 graus entre disparos` ou `irregular: 90/270 graus`.
    pub fn rhythm_text(&self) -> String {
        if self.even {
            format!("even, {} deg between firings", self.intervals_deg.first().map_or(0.0, |v| v.round()))
        } else {
            let mut uniq: Vec<i32> = self.intervals_deg.iter().map(|v| v.round() as i32).collect();
            uniq.sort_unstable();
            uniq.dedup();
            format!("uneven: {} deg", uniq.iter().map(|v| v.to_string()).collect::<Vec<_>>().join("/"))
        }
    }

    /// Tamanho da divisão do moente, quando houve.
    pub fn split_text(&self) -> Option<String> {
        self.split.then(|| format!("split crankpin up to {} deg", self.max_split_deg.round()))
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
        assert!(w[1] - w[0] > 1e-6, "dois cilindros disparam juntos: {:?}", plan.fire_deg);
    }
}
