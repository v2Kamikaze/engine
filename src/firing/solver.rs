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
/// Divisão construída: (fase de cada manivela, fase por cilindro, volta por cilindro, ângulos de disparo)
type Constructed = (Vec<f64>, Vec<f64>, Vec<usize>, Vec<f64>);

const EPS: f64 = 1e-6;

struct Problem<'a> {
    axes: &'a [f64],
    pins: &'a [usize],
    period: f64,
    /// Fase do ciclo em que ocorre a ignição (período/2 num 4 tempos).
    fire: f64,
    revs: usize,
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
    let p = Problem { axes: axes_deg, pins, period: period_deg, fire: fire_phase_deg, revs };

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
        let max_split_deg = cyl_phases
            .iter()
            .enumerate()
            .map(|(i, ph)| {
                let d = (ph - phases[pins[i]]).rem_euclid(360.0);
                d.min(360.0 - d)
            })
            .fold(0.0, f64::max);
        let split = max_split_deg > 1e-6;
        FiringPlan {
            cylinder_phases_deg: cyl_phases,
            split,
            max_split_deg,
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
                return !rule.prefer_symmetric || n > 6; // acima de 6 a busca exaustiva fica lenta
            }
            false
        });
    }
    if let Some((_, ph, ms, fires)) = best_even {
        let cyl = (0..n).map(|i| ph[pins[i]]).collect();
        return finish(ph, cyl, ms, fires);
    }

    // 2) moente dividido: atribui os cilindros aos instantes de disparo uniformes e deixa a fase
    //    de cada cilindro ser a que o instante exige. Procura o menor afastamento (em passos de
    //    6°) dentro do limite da regra, para o desenho ficar o mais próximo do moente comum.
    if rule.allow_split {
        let mut limit = 0.0;
        while limit <= rule.max_split_deg + 1e-9 {
            if let Some((ph, cyl, ms, fires)) = p.construct_split(pin_count, limit) {
                return finish(ph, cyl, ms, fires);
            }
            limit += 6.0;
        }
    }

    // 3) sem solução uniforme: a aproximação mais uniforme com moentes compartilhados.
    let mut best_shared: Option<Candidate> = None;
    let mut leaves = 0usize;
    let mut consider = |ph: &[f64], ms: Vec<usize>| {
        let fires: Vec<f64> = (0..n).map(|i| p.fire_angle(i, ph[pins[i]], ms[i])).collect();
        let score = unevenness(&fires, period_deg);
        if best_shared.as_ref().is_none_or(|b| score < b.0) {
            best_shared = Some((score, ph.to_vec(), ms, fires));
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
    // 4) garantia: se a aproximação ainda tem disparos coincidentes e a regra permite dividir,
    //    divide sem limite. Um motor assim é pouco realista, e `max_split_deg` mostra o quanto.
    let coincident = best_shared.as_ref().is_some_and(|(_, _, _, f)| {
        let mut f = f.clone();
        f.sort_by(|a, b| a.total_cmp(b));
        f.windows(2).any(|w| w[1] - w[0] < EPS)
    });
    if rule.allow_split
        && coincident
        && let Some((ph, cyl, ms, fires)) = p.construct_split(pin_count, 360.0)
    {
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
    /// Fase que o cilindro `i` precisa ter para disparar no instante do `slot`.
    fn required_phase(&self, i: usize, slot: usize) -> f64 {
        (self.axes[i] + self.fire - slot as f64 * self.step()).rem_euclid(360.0)
    }

    /// Constrói disparos uniformes dando a cada cilindro um instante (slot) e a fase que ele
    /// exige. Os cilindros de um moente só podem se afastar da fase comum (o ponto médio) por
    /// `limit` graus. Devolve `None` se nenhuma atribuição serve.
    fn construct_split(&self, pin_count: usize, limit: f64) -> Option<Constructed> {
        let n = self.n();
        let groups: Vec<Vec<usize>> = (0..pin_count).map(|k| (0..n).filter(|&i| self.pins[i] == k).collect()).collect();
        let mut slot_of = vec![0usize; n];
        let mut used = vec![false; n];
        let mut mids = vec![0.0; pin_count];
        if !self.place_pin(0, 0, &groups, limit, &mut slot_of, &mut used, &mut mids) {
            return None;
        }
        let mut cyl = vec![0.0; n];
        let mut ms = vec![0usize; n];
        let mut fires = vec![0.0; n];
        for i in 0..n {
            let t = slot_of[i] as f64 * self.step();
            cyl[i] = self.required_phase(i, slot_of[i]);
            ms[i] = (0..self.revs).find(|&m| {
                let e = (self.fire_angle(i, cyl[i], m) - t).rem_euclid(self.period);
                e < EPS || e > self.period - EPS
            })?;
            fires[i] = t;
        }
        Some((mids, cyl, ms, fires))
    }

    /// Recursão da busca: escolhe os instantes dos cilindros do moente `pin` (o `idx`-ésimo da
    /// lista) entre os ainda livres, mantendo o afastamento dentro de `limit`.
    #[allow(clippy::too_many_arguments)]
    fn place_pin(&self, pin: usize, idx: usize, groups: &[Vec<usize>], limit: f64, slot_of: &mut [usize], used: &mut [bool], mids: &mut [f64]) -> bool {
        if pin == groups.len() {
            return true;
        }
        let group = &groups[pin];
        if idx == group.len() {
            // moente completo: a fase comum é o ponto médio do menor arco que cobre as fases exigidas
            let phases: Vec<f64> = group.iter().map(|&i| self.required_phase(i, slot_of[i])).collect();
            let (half, mid) = covering_arc(&phases);
            if half > limit + EPS {
                return false;
            }
            mids[pin] = mid;
            return self.place_pin(pin + 1, 0, groups, limit, slot_of, used, mids);
        }
        for slot in 0..self.n() {
            if used[slot] {
                continue;
            }
            used[slot] = true;
            slot_of[group[idx]] = slot;
            if self.place_pin(pin, idx + 1, groups, limit, slot_of, used, mids) {
                return true;
            }
            used[slot] = false;
        }
        false
    }
}

/// Menor arco (em graus) que contém todos os ângulos: devolve (metade da largura, ponto médio).
fn covering_arc(phases: &[f64]) -> (f64, f64) {
    let mut best = (f64::MAX, 0.0);
    for &r in phases {
        let width = phases.iter().map(|&p| (p - r).rem_euclid(360.0)).fold(0.0, f64::max);
        if width < best.0 {
            best = (width, r);
        }
    }
    (best.0 / 2.0, (best.1 + best.0 / 2.0).rem_euclid(360.0))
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
