//! Desempenho: de RPM e borboleta a pressão do coletor, vazão de ar, torque e potência.
//!
//! O caminho do cálculo:
//! 0. supercharger (opcional, em série depois do turbo): multiplica a pressão por `(atm + P_sc) / atm` desde
//!    a marcha lenta, mas gasta `m · cp · T · (PR^((γ-1)/γ) - 1) / (η_s · η_t)` do eixo;
//! 1. coletor: `MAP` entre o da borboleta fechada e o da toda aberta. Fechada, o ar vem de uma
//!    passagem fixa (a marcha lenta), então o coletor cai com o RPM: `MAP = idle · RPM_marcha_lenta / RPM`,
//!    com piso;
//!    Com turbo, a borboleta toda aberta leva o coletor de `wot` até `atmosfera + pressão pedida`
//!    entre `spool_start` e `spool_full` (curva suave);
//!    acima da atmosfera o ar sai do compressor aquecido (`T2 = T1 · (1 + (PR^((γ-1)/γ) - 1) / η_c)`) e o
//!    intercooler tira parte desse aquecimento;
//! 2. ar por ciclo: `m_ar = ρ · VE · V`, com `ρ = MAP / (R · T_carga)` e `V` a cilindrada de um ciclo;
//! 3. combustível: `m_comb = m_ar / (AFR_estequiométrica · λ)`;
//! 4. trabalho indicado: `W = η · m_comb · PCI`, com `η = fator · (1 - CR^(1-γ))` (Otto) e, com turbo,
//!    uma perda por detonação `1 - slope · CR · (PR - 1)`;
//! 5. pressões médias: `IMEP = W / V`; `BMEP = IMEP - PMEP - FMEP - SCMEP` (bombeamento, atrito e o
//!    que o supercharger gasta); o escape com turbo tem contrapressão: `PMEP = P_escape - MAP`;
//! 6. `torque = BMEP · V / (2π · voltas por ciclo)`; `potência = torque · ω`.
//!
//! Só as fórmulas de 2, 3 e 6 são identidades; VE, η, atrito, λ e MAP vêm da calibração
//! (`tune`) e são escolhas do modelo, não medidas de um motor real.

use super::{
    specs::Specs,
    tune::{Kind, Shared, Tune},
};
use std::f32::consts::TAU;

/// Watts em um cavalo mecânico (hp).
const WATTS_PER_HP: f32 = 745.7;

/// O estado do motor em um RPM e uma abertura da borboleta.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Operating {
    pub rpm: f32,
    pub throttle: f32,
    /// Eficiência volumétrica (0 a 1).
    pub ve: f32,
    /// Pressão do coletor, kPa.
    pub map_kpa: f32,
    /// Pressão acima da atmosfera, kPa (0 sem turbo ou com o turbo ainda sem soprar).
    pub boost_kpa: f32,
    /// A parte da pressão que vem do turbo, kPa.
    pub turbo_boost_kpa: f32,
    /// Temperatura do ar que entra no cilindro, K.
    pub charge_temp_k: f32,
    /// Potência que o supercharger tira do eixo, kW (já descontada do torque e da potência).
    pub sc_power_kw: f32,
    /// Vazão de ar e de combustível, g/s.
    pub air_g_s: f32,
    pub fuel_g_s: f32,
    pub lambda: f32,
    /// Pressões médias, kPa: indicada bruta, perda de bombeamento, atrito e efetiva.
    pub imep_kpa: f32,
    pub pmep_kpa: f32,
    pub fmep_kpa: f32,
    pub bmep_kpa: f32,
    pub torque_nm: f32,
    pub power_kw: f32,
}

impl Operating {
    pub fn power_hp(&self) -> f32 {
        self.power_kw * 1000.0 / WATTS_PER_HP
    }

    /// Consumo específico, g/kWh. Não existe sem potência positiva.
    pub fn bsfc_g_kwh(&self) -> Option<f32> {
        (self.power_kw > 0.0).then(|| self.fuel_g_s * 3600.0 / self.power_kw)
    }
}

/// Quantas voltas do eixo dura um ciclo e a velocidade usada no atrito, por tipo de motor.
fn cycle_revs(specs: &Specs) -> f32 {
    match specs {
        Specs::Piston(_) => 2.0,
        Specs::Rotary(_) => 1.0,
    }
}

fn kind<'a>(specs: &Specs, tune: &'a Tune) -> &'a Kind {
    match specs {
        Specs::Piston(_) => &tune.piston,
        Specs::Rotary(_) => &tune.rotary,
    }
}

/// Velocidade média do pistão (ou do curso da excêntrica do rotativo, `2 · 2e`), em m/s.
fn friction_speed(specs: &Specs, rpm: f32) -> f32 {
    match specs {
        Specs::Piston(p) => p.mean_piston_speed(rpm),
        Specs::Rotary(r) => 2.0 * (2.0 * r.e) * rpm / 60.0 / 1000.0,
    }
}

fn volumetric_efficiency(k: &Kind, rpm: f32) -> f32 {
    let off = (rpm - k.ve_peak_rpm) / 1000.0;
    (k.ve_peak - k.ve_droop * off * off).clamp(0.3, 1.0)
}

/// Mistura: estequiométrica até 70% da borboleta e enriquecendo suavemente até `lambda_wot`.
fn lambda(s: &Shared, throttle: f32) -> f32 {
    let t = ((throttle - 0.7) / 0.3).clamp(0.0, 1.0);
    let smooth = t * t * (3.0 - 2.0 * t);
    1.0 - (1.0 - s.lambda_wot) * smooth
}

/// Calcula o ponto de operação. `throttle` de 0 a 1.
pub fn operating_point(specs: &Specs, tune: &Tune, rpm: f32, throttle: f32) -> Operating {
    // com o motor parado `cycles_per_s` é 0 e a potência do supercharger por ciclo daria 0/0
    let rpm = rpm.max(1.0);
    let (s, k) = (&tune.shared, kind(specs, tune));
    let throttle = throttle.clamp(0.0, 1.0);
    let volume = specs.displacement_cc() * 1e-6; // m3 consumidos em um ciclo
    let revs = cycle_revs(specs);
    let cycles_per_s = rpm / 60.0 / revs;

    let (t, sc) = (&tune.turbo, &tune.supercharger);
    let closed_kpa =
        (s.idle_map_kpa * super::revs::IDLE / rpm.max(1.0)).clamp(s.min_map_kpa, s.idle_map_kpa);
    // com turbo, a borboleta toda aberta sobe do coletor aspirado até a pressão pedida, conforme o turbo gira
    let spool = {
        let x =
            ((rpm - t.spool_start_rpm) / (t.spool_full_rpm - t.spool_start_rpm)).clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let turbo_wot_kpa = if specs.boost_kpa() > 0.0 {
        s.wot_map_kpa + (s.ambient_kpa + specs.boost_kpa() - s.wot_map_kpa) * spool
    } else {
        s.wot_map_kpa
    };
    // o supercharger vem depois do turbo (em série) e multiplica a pressão que recebe; é do eixo, então não tem atraso
    let sc_ratio = if specs.sc_kpa() > 0.0 {
        (s.ambient_kpa + specs.sc_kpa()) / s.ambient_kpa
    } else {
        1.0
    };
    let wot_kpa = turbo_wot_kpa * sc_ratio;
    let map_kpa = closed_kpa + (wot_kpa - closed_kpa) * throttle;
    let pressure_ratio = (map_kpa / s.ambient_kpa).max(1.0);
    // com a borboleta fechando, o ar volta por um desvio e o supercharger deixa de comprimir
    let sc_pr = (1.0 + (sc_ratio - 1.0) * throttle).min(pressure_ratio);
    let turbo_pr = pressure_ratio / sc_pr;
    // cada compressor aquece o ar na sua vez; o intercooler devolve parte do total
    let exponent = (t.air_gamma - 1.0) / t.air_gamma;
    let turbo_hot_k =
        s.intake_temp_k * (1.0 + (turbo_pr.powf(exponent) - 1.0) / t.compressor_efficiency);
    let hot_k = turbo_hot_k * (1.0 + (sc_pr.powf(exponent) - 1.0) / sc.isentropic_efficiency);
    let charge_temp_k = hot_k - t.intercooler_effectiveness * (hot_k - s.intake_temp_k);
    let ve = volumetric_efficiency(k, rpm);
    let density = map_kpa * 1000.0 / (s.gas_constant * charge_temp_k);
    let air_per_cycle = density * ve * volume; // kg
    let lambda = lambda(s, throttle);
    let fuel_per_cycle = air_per_cycle / (s.stoich_afr * lambda);

    // a detonação tira rendimento quanto mais a pressão no fim da compressão passa da do aspirado
    let knock =
        (1.0 - t.knock_slope * specs.compression() * (pressure_ratio - 1.0)).max(t.knock_floor);
    let otto = 1.0 - specs.compression().powf(1.0 - s.gamma);
    let work = k.efficiency_factor * knock * otto * fuel_per_cycle * s.lhv_mj_per_kg * 1e6; // J por ciclo
    let imep_kpa = work / volume / 1000.0;
    // o escape tem a contrapressão do turbo (só do turbo: o supercharger não passa pelo escape)
    let exhaust_kpa = s.ambient_kpa * (1.0 + t.backpressure_ratio * (turbo_pr - 1.0));
    let pmep_kpa = exhaust_kpa - map_kpa;
    // o supercharger gasta potência do eixo: `m · cp · T_entrada · (PR^((γ-1)/γ) - 1) / (η_s · η_transmissão)`
    let cp = s.gas_constant * t.air_gamma / (t.air_gamma - 1.0);
    let sc_shaft_w = air_per_cycle * cycles_per_s * cp * turbo_hot_k * (sc_pr.powf(exponent) - 1.0)
        / sc.isentropic_efficiency
        / sc.drive_efficiency;
    let sc_mep_kpa = sc_shaft_w / cycles_per_s / volume / 1000.0;
    let v = friction_speed(specs, rpm);
    let fmep_kpa = k.friction_a + k.friction_b * v + k.friction_c * v * v;
    let bmep_kpa = imep_kpa - pmep_kpa - fmep_kpa - sc_mep_kpa;

    let torque_nm = bmep_kpa * 1000.0 * volume / (TAU * revs);
    let power_kw = torque_nm * TAU * rpm / 60.0 / 1000.0;
    Operating {
        rpm,
        throttle,
        ve,
        map_kpa,
        boost_kpa: (map_kpa - s.ambient_kpa).max(0.0),
        turbo_boost_kpa: s.ambient_kpa * (turbo_pr - 1.0),
        charge_temp_k,
        sc_power_kw: sc_shaft_w / 1000.0,
        air_g_s: air_per_cycle * cycles_per_s * 1000.0,
        fuel_g_s: fuel_per_cycle * cycles_per_s * 1000.0,
        lambda,
        imep_kpa,
        pmep_kpa,
        fmep_kpa,
        bmep_kpa,
        torque_nm,
        power_kw,
    }
}

/// A curva de `from` a `to` RPM em `n` pontos (n >= 2).
pub fn curve(
    specs: &Specs,
    tune: &Tune,
    throttle: f32,
    from: f32,
    to: f32,
    n: usize,
) -> Vec<Operating> {
    let n = n.max(2);
    (0..n)
        .map(|i| {
            operating_point(
                specs,
                tune,
                from + (to - from) * i as f32 / (n - 1) as f32,
                throttle,
            )
        })
        .collect()
}

/// Os pontos de torque máximo e de potência máxima de uma curva.
pub fn peaks(curve: &[Operating]) -> Option<(Operating, Operating)> {
    let by = |f: fn(&Operating) -> f32| curve.iter().copied().max_by(|a, b| f(a).total_cmp(&f(b)));
    Some((by(|o| o.torque_nm)?, by(|o| o.power_kw)?))
}

#[cfg(test)]
mod tests;
