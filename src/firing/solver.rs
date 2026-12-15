//! Solucionador genérico da ignição: não conhece nenhum tipo de motor.
//!
//! Recebe a geometria (eixo de cada cilindro, a qual moente pertence) e a [`FiringRule`] do
//! contexto, e devolve o [`FiringPlan`]. Etapas, nesta ordem:
//!
//! 1. ignição uniforme com moentes compartilhados (preferindo arranjo simétrico, se a regra pedir);
//! 2. se a regra permite, **moente dividido**: cilindros do mesmo moente com pequena diferença de
//!    ângulo (até `max_split_deg`) para uniformizar os disparos;
//! 3. senão, a aproximação mais uniforme possível (`even = false`).

use super::{FiringPlan, FiringRule};

/// (pontuação, fases das manivelas, volta de cada cilindro, ângulos de disparo)
type Candidate = (f64, Vec<f64>, Vec<usize>, Vec<f64>);
/// (desvio, fases das manivelas, fase por cilindro, voltas, ângulos de disparo)
type SplitCandidate = (f64, Vec<f64>, Vec<f64>, Vec<usize>, Vec<f64>);
/// (fase por cilindro, voltas, ângulos de disparo, pior desvio)
type SplitResult = (Vec<f64>, Vec<usize>, Vec<f64>, f64);

const EPS: f64 = 1e-6;

struct Problem<'a> {
    axes: &'a [f64],
    pins: &'a [usize],
    period: f64,
    /// Fase do ciclo em que ocorre a ignição (período/2 num 4 tempos).
    fire: f64,
    revs: usize,
    /// Maior diferença de ângulo aceita entre cilindros que dividem um moente.
    max_split: f64,
}

impl Problem<'_> {
    fn n(&self) -> usize {
        self.axes.len()
    }
    fn step(&self) -> f64 {
        self.period / self.n() as f64
    }
    /// Ângulo do virabrequim em que o cilindro `i` dispara, dada a fase do moente e a volta `m`.
    fn fire_angle(&self, i: usize, phase: f64, m: usize) -> f64 {
        (self.axes[i] - phase + self.fire - 360.0 * m as f64).rem_euclid(self.period)
    }

    /// Procura uma atribuição de voltas `m` com disparos uniformes.
    fn match_even(&self, phases: &[f64]) -> Option<(Vec<usize>, Vec<f64>)> {
        let n = self.n();
        let step = self.step();
        for m0 in 0..self.revs {
            let base = self.fire_angle(0, phases[self.pins[0]], m0);
            // para cada cilindro, as posições (slots) possíveis e a volta que leva a cada uma
            let mut options: Vec<Vec<(usize, usize)>> = Vec::with_capacity(n);
            for i in 0..n {
                let mut o = Vec::new();
                for m in 0..self.revs {
                    let x = (self.fire_angle(i, phases[self.pins[i]], m) - base).rem_euclid(self.period);
                    let s = (x / step).round();
                    if (x - s * step).abs() < EPS || (x - s * step - self.period).abs() < EPS {
                        o.push((s as usize % n, m));
                    }
                }
                if o.is_empty() {
                    return None;
                }
                options.push(o);
            }
            let mut used = vec![false; n];
            let mut ms = vec![0usize; n];
            if assign(0, &options, &mut used, &mut ms) {
                let fires = (0..n).map(|i| self.fire_angle(i, phases[self.pins[i]], ms[i])).collect();
                return Some((ms, fires));
            }
        }
        None
    }

    /// Fases candidatas para o moente `pin`, a partir de qual slot o seu primeiro cilindro ocupa.
    fn candidates(&self, pin: usize, base: f64) -> Vec<f64> {
        let Some(i) = self.pins.iter().position(|&p| p == pin) else { return vec![0.0] };
        let mut out: Vec<f64> = Vec::new();
        for s in 0..self.n() {
            for m in 0..self.revs {
                let ph = (self.axes[i] + self.fire - 360.0 * m as f64 - base - s as f64 * self.step()).rem_euclid(360.0);
                if !out.iter().any(|&o| (o - ph).abs() < EPS || (o - ph).abs() > 360.0 - EPS) {
                    out.push(ph);
                }
            }
        }
        out
    }
}

fn assign(i: usize, options: &[Vec<(usize, usize)>], used: &mut [bool], ms: &mut [usize]) -> bool {
    if i == options.len() {
        return true;
    }
    for &(slot, m) in &options[i] {
        if !used[slot] {
            used[slot] = true;
            ms[i] = m;
            if assign(i + 1, options, used, ms) {
                return true;
            }
            used[slot] = false;
        }
    }
    false
}

/// Quão longe de uniforme estão os disparos (0 = perfeito). `INFINITY` se dois coincidem.
fn unevenness(fires: &[f64], period: f64) -> f64 {
    let mut s = fires.to_vec();
    s.sort_by(|a, b| a.total_cmp(b));
    let step = period / s.len() as f64;
    let mut worst = 0.0f64;
    for k in 0..s.len() {
        let gap = if k + 1 < s.len() { s[k + 1] - s[k] } else { s[0] + period - s[k] };
        if gap < EPS && s.len() > 1 {
            return f64::INFINITY;
        }
        worst = worst.max((gap - step).abs());
    }
    worst
}

impl Problem<'_> {
    /// Todo cilindro cujo moente já tem fase consegue cair num slot uniforme (dado `base`)?
    fn partial_ok(&self, phases: &[f64], up_to_pin: usize, base: f64) -> bool {
        let step = self.step();
        (0..self.n()).filter(|&i| self.pins[i] <= up_to_pin).all(|i| {
            (0..self.revs).any(|m| {
                let x = (self.fire_angle(i, phases[self.pins[i]], m) - base).rem_euclid(self.period);
                let s = (x / step).round();
                (x - s * step).abs() < EPS || (x - s * step - self.period).abs() < EPS
            })
        })
    }
}

/// Visita as combinações de fases candidatas (moente 0 fixo em 0°). Com `prune`, descarta cedo
/// as combinações em que algum cilindro já não cabe num intervalo uniforme. `f` devolve `true`
/// para parar.
fn for_each_phases(p: &Problem, pin_count: usize, base: f64, prune: bool, f: &mut dyn FnMut(&[f64]) -> bool) -> bool {
    fn rec(p: &Problem, pin: usize, pin_count: usize, base: f64, prune: bool, phases: &mut Vec<f64>, f: &mut dyn FnMut(&[f64]) -> bool) -> bool {
        if pin == pin_count {
            return f(phases);
        }
        for c in p.candidates(pin, base) {
            phases[pin] = c;
            if prune && !p.partial_ok(phases, pin, base) {
                continue;
            }
            if rec(p, pin + 1, pin_count, base, prune, phases, f) {
                return true;
            }
        }
        false
    }
    let mut phases = vec![0.0; pin_count];
    if prune && !p.partial_ok(&phases, 0, base) {
        return false;
    }
    rec(p, 1, pin_count, base, prune, &mut phases, f)
}

/// Quão longe de simétrico (em torno do centro do virabrequim) está o arranjo de moentes.
/// 0 = palindrômico (ex.: 1-4 e 2-3 juntos num em linha 4).
fn asymmetry(phases: &[f64]) -> f64 {
    let n = phases.len();
    (0..n)
        .map(|j| {
            let d = (phases[j] - phases[n - 1 - j]).rem_euclid(360.0);
            d.min(360.0 - d)
        })
        .sum()
}

/// Calcula fases de moente e deslocamentos de ciclo.
///
/// * `axes_deg`: ângulo do eixo de cada cilindro (em graus, como em `Frame::axis_angle`).
/// * `pins`: moente de cada cilindro.
/// * `period_deg` e `fire_phase_deg`: duração do ciclo e fase em que ocorre a ignição.
pub fn plan(axes_deg: &[f64], pins: &[usize], pin_count: usize, period_deg: f64, fire_phase_deg: f64, rule: &FiringRule) -> FiringPlan {
    let n = axes_deg.len();
    let revs = ((period_deg / 360.0).round() as usize).max(1);
    let p = Problem { axes: axes_deg, pins, period: period_deg, fire: fire_phase_deg, revs, max_split: rule.max_split_deg };

    let finish = |phases: Vec<f64>, cyl_phases: Vec<f64>, ms: Vec<usize>, fires: Vec<f64>| {
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|&a, &b| fires[a].total_cmp(&fires[b]));
        // a lista começa pelo cilindro 1
        let start = order.iter().position(|&i| i == 0).unwrap_or(0);
        order.rotate_left(start);
        let intervals: Vec<f64> = (0..n)
            .map(|k| (fires[order[(k + 1) % n]] - fires[order[k]]).rem_euclid(period_deg))
            .map(|g| if n == 1 { period_deg } else { g })
            .collect();
        let step = period_deg / n as f64;
        let even = unevenness(&fires, period_deg) < 1e-3 && intervals.iter().all(|g| (g - step).abs() < 1e-3);
        let split = cyl_phases.iter().enumerate().any(|(i, ph)| (ph - phases[pins[i]]).abs() > 1e-6);
        FiringPlan {
            cylinder_phases_deg: cyl_phases,
            split,
            cycle_offsets_deg: ms.iter().map(|&m| 360.0 * m as f64).collect(),
            fire_deg: fires,
            order,
            intervals_deg: intervals,
            even,
        }
    };

    // 1) ignição uniforme com moentes compartilhados. Entre as soluções, prefere o arranjo
    //    simétrico (num em linha 4 real, o 1 e o 4 compartilham a manivela).
    let mut best_even: Option<Candidate> = None;
    for m0 in 0..revs {
        let base = p.fire_angle(0, 0.0, m0);
        for_each_phases(&p, pin_count, base, true, &mut |ph| {
            if let Some((ms, fires)) = p.match_even(ph) {
                let asym = asymmetry(ph);
                if best_even.as_ref().is_none_or(|b| asym < b.0 - 1e-9) {
                    best_even = Some((asym, ph.to_vec(), ms, fires));
                }
                return !rule.prefer_symmetric;
            }
            false
        });
    }
    if let Some((_, ph, ms, fires)) = best_even {
        let cyl = (0..n).map(|i| ph[pins[i]]).collect();
        return finish(ph, cyl, ms, fires);
    }

    // 2) sem solução uniforme: o moente dividido que menos se afasta do compartilhado, senão a
    //    aproximação mais uniforme com moentes compartilhados.
    let mut best_split: Option<SplitCandidate> = None;
    let mut best_shared: Option<Candidate> = None;
    let mut leaves = 0usize;
    let mut consider = |ph: &[f64], ms: Vec<usize>| {
        let fires: Vec<f64> = (0..n).map(|i| p.fire_angle(i, ph[pins[i]], ms[i])).collect();
        let score = unevenness(&fires, period_deg);
        if best_shared.as_ref().is_none_or(|b| score < b.0) {
            best_shared = Some((score, ph.to_vec(), ms.clone(), fires.clone()));
        }
        if rule.allow_split
            && let Some((cyl, ms2, out, worst)) = p.split_even(ph, &fires)
            && best_split.as_ref().is_none_or(|b| worst < b.0)
        {
            best_split = Some((worst, ph.to_vec(), cyl, ms2, out));
        }
    };
    for m0 in 0..revs {
        let base = p.fire_angle(0, 0.0, m0);
        for_each_phases(&p, pin_count, base, false, &mut |ph| {
            leaves += 1;
            if n <= 10 {
                let mut ms = vec![0usize; n];
                loop {
                    consider(ph, ms.clone());
                    let mut k = 0;
                    while k < n {
                        ms[k] += 1;
                        if ms[k] < revs {
                            break;
                        }
                        ms[k] = 0;
                        k += 1;
                    }
                    if k == n {
                        break;
                    }
                }
            } else {
                // escalada: troca a volta de um cilindro por vez enquanto melhorar
                let mut ms = vec![0usize; n];
                let score_of = |ms: &[usize]| {
                    let f: Vec<f64> = (0..n).map(|i| p.fire_angle(i, ph[pins[i]], ms[i])).collect();
                    unevenness(&f, period_deg)
                };
                let mut cur = score_of(&ms);
                for _ in 0..4 {
                    for i in 0..n {
                        let keep = ms[i];
                        for m in 0..revs {
                            ms[i] = m;
                            let sc = score_of(&ms);
                            if sc < cur {
                                cur = sc;
                            } else {
                                ms[i] = keep;
                            }
                        }
                    }
                }
                consider(ph, ms);
            }
            leaves >= rule.search_limit
        });
    }
    if let Some((_, ph, cyl, ms, fires)) = best_split {
        return finish(ph, cyl, ms, fires);
    }
    match best_shared {
        Some((_, ph, ms, fires)) => {
            let cyl = (0..n).map(|i| ph[pins[i]]).collect();
            finish(ph, cyl, ms, fires)
        }
        None => {
            let ph = vec![0.0; pin_count];
            let fires = (0..n).map(|i| p.fire_angle(i, 0.0, 0)).collect();
            finish(ph, vec![0.0; n], vec![0; n], fires)
        }
    }
}

impl Problem<'_> {
    /// Redistribui os disparos de modo uniforme, mantendo a ordem de ignição, e calcula a fase
    /// do moente de cada cilindro. Aceita só se nenhum cilindro precisar se afastar da fase do
    /// seu moente em mais que `max_split`.
    fn split_even(&self, phases: &[f64], fires: &[f64]) -> Option<SplitResult> {
        let n = self.n();
        let step = self.step();
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|&a, &b| fires[a].total_cmp(&fires[b]));
        // a posição 0 fica onde o primeiro disparo já está
        let base = fires[order[0]];
        let mut cyl = vec![0.0; n];
        let mut ms = vec![0usize; n];
        let mut out = vec![0.0; n];
        let mut worst = 0.0f64;
        for (k, &i) in order.iter().enumerate() {
            let target = (base + k as f64 * step).rem_euclid(self.period);
            let shared = phases[self.pins[i]];
            let mut best: Option<(f64, f64, usize)> = None;
            for m in 0..self.revs {
                let ph = (self.axes[i] + self.fire - 360.0 * m as f64 - target).rem_euclid(360.0);
                let mut d = (ph - shared).rem_euclid(360.0);
                if d > 180.0 {
                    d -= 360.0;
                }
                if best.is_none_or(|b| d.abs() < b.0.abs()) {
                    best = Some((d, ph, m));
                }
            }
            let (d, ph, _) = best?;
            if d.abs() > self.max_split {
                return None;
            }
            // a fase foi reduzida a 0..360°, então recalcula a volta que leva exatamente ao alvo
            let m = (0..self.revs).find(|&m| {
                let e = (self.fire_angle(i, ph, m) - target).rem_euclid(self.period);
                e < EPS || e > self.period - EPS
            })?;
            worst = worst.max(d.abs());
            cyl[i] = ph;
            ms[i] = m;
            out[i] = target;
        }
        Some((cyl, ms, out, worst))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::firing::assert_one_at_a_time;

    #[test]
    fn single_cylinder() {
        let p = plan(&[0.0 - 90.0], &[0], 1, 720.0, 360.0, &FiringRule::OWN_PINS);
        assert_eq!(p.order, vec![0]);
        assert_one_at_a_time(&p);
    }

    /// Sem moente dividido permitido, o resultado nunca marca `split`.
    #[test]
    fn rule_without_split_never_splits() {
        let axes = [-45.0 - 90.0, 45.0 - 90.0];
        let p = plan(&axes, &[0, 0], 1, 720.0, 360.0, &FiringRule::OWN_PINS);
        assert!(!p.split);
        assert_one_at_a_time(&p);
    }
}
