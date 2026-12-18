use super::*;
use crate::{
    data::TuneData,
    ecu::{PistonSpecs, RotarySpecs},
};

fn tune() -> Tune {
    TuneData::standard().unwrap().tune
}

fn piston(cylinders: usize) -> Specs {
    Specs::Piston(PistonSpecs { cylinders, bore: 86.0, stroke: 86.0, rod: 140.0, compression: 10.0, boost_kpa: 0.0 })
}

fn rotary(rotors: usize) -> Specs {
    Specs::Rotary(RotarySpecs { rotors, r: 105.0, e: 15.0, width: 80.0, compression: 9.0, boost_kpa: 0.0 })
}

/// Calibração sem perdas, para conferir as fórmulas contra contas à mão.
fn ideal() -> Tune {
    let mut t = tune();
    t.shared.idle_map_kpa = 100.0;
    t.shared.min_map_kpa = 100.0;
    t.shared.wot_map_kpa = 100.0;
    t.shared.ambient_kpa = 100.0;
    t.shared.lambda_wot = 1.0;
    for k in [&mut t.piston, &mut t.rotary] {
        k.ve_peak = 1.0;
        k.ve_droop = 0.0;
        k.efficiency_factor = 1.0;
        k.friction_a = 0.0;
        k.friction_b = 0.0;
        k.friction_c = 0.0;
    }
    t
}

/// Ar: ρ = 100000 / (287,05 · 300) = 1,16124 kg/m3; com 2 L e VE 1 a 6000 RPM entram
/// 1,16124 · 0,002 · 50 ciclos/s = 0,116124 kg/s.
#[test]
fn airflow_matches_the_hand_calculation() {
    let specs = Specs::Piston(PistonSpecs { cylinders: 4, bore: 100.0, stroke: 63.66198, rod: 140.0, compression: 10.0, boost_kpa: 0.0 });
    assert!((specs.displacement_cc() - 2000.0).abs() < 0.5);
    let o = operating_point(&specs, &ideal(), 6000.0, 1.0);
    assert!((o.air_g_s - 116.124).abs() < 0.2, "{}", o.air_g_s);
    // lambda 1: combustível = ar / 14,7
    assert!((o.fuel_g_s - o.air_g_s / 14.7).abs() < 1e-3);
}

/// Sem perdas e com η de Otto: BMEP = IMEP = η · m_comb · PCI / V. Conta à mão para CR 10, γ 1,3:
/// η = 1 - 10^-0,3 = 0,49881; m_ar/V = 1,16124 kg/m3; m_comb/V = 0,078996 kg/m3;
/// IMEP = 0,49881 · 0,078996 · 44e6 = 1,7338e6 Pa. Torque = IMEP · V / 4π.
#[test]
fn ideal_torque_matches_the_hand_calculation() {
    let specs = piston(4);
    let o = operating_point(&specs, &ideal(), 3000.0, 1.0);
    assert!((o.imep_kpa - 1733.8).abs() < 1.5, "{}", o.imep_kpa);
    assert_eq!(o.pmep_kpa, 0.0);
    assert_eq!(o.fmep_kpa, 0.0);
    let v = specs.displacement_cc() * 1e-6;
    let expected = o.imep_kpa * 1000.0 * v / (4.0 * std::f32::consts::PI);
    assert!((o.torque_nm - expected).abs() < 0.01);
    // potência = torque · ω
    let expected_kw = o.torque_nm * 2.0 * std::f32::consts::PI * 3000.0 / 60.0 / 1000.0;
    assert!((o.power_kw - expected_kw).abs() < 0.01);
}

/// No rotativo há uma combustão por rotor a cada volta: o torque usa 2π, não 4π.
#[test]
fn the_rotary_fires_once_per_revolution() {
    let specs = rotary(2);
    let o = operating_point(&specs, &ideal(), 3000.0, 1.0);
    let v = specs.displacement_cc() * 1e-6;
    assert!((o.torque_nm - o.bmep_kpa * 1000.0 * v / (2.0 * std::f32::consts::PI)).abs() < 0.01);
    // e o ar por volta é o da cilindrada geométrica
    let per_rev = o.air_g_s / (3000.0 / 60.0);
    let rho = 100_000.0 / (287.05 * 300.0);
    assert!((per_rev - rho * v * 1000.0).abs() < 1e-3, "{per_rev}");
}

#[test]
fn one_horsepower_is_745_7_watts() {
    let mut o = operating_point(&piston(4), &tune(), 5000.0, 1.0);
    o.power_kw = 0.7457;
    assert!((o.power_hp() - 1.0).abs() < 1e-4);
}

/// Dobrar os cilindros (mesma medida) dobra torque e potência: tudo é proporcional ao volume.
#[test]
fn torque_scales_with_the_number_of_cylinders() {
    let (a, b) = (operating_point(&piston(4), &tune(), 4500.0, 1.0), operating_point(&piston(8), &tune(), 4500.0, 1.0));
    assert!((b.torque_nm / a.torque_nm - 2.0).abs() < 1e-4);
    assert!((b.power_kw / a.power_kw - 2.0).abs() < 1e-4);
    assert!((b.air_g_s / a.air_g_s - 2.0).abs() < 1e-4);
}

#[test]
fn a_larger_bore_or_stroke_gives_more_torque() {
    let t = tune();
    let base = operating_point(&piston(4), &t, 4500.0, 1.0).torque_nm;
    let Specs::Piston(p) = piston(4) else { unreachable!() };
    let wide = operating_point(&Specs::Piston(PistonSpecs { bore: 90.0, ..p }), &t, 4500.0, 1.0).torque_nm;
    let long = operating_point(&Specs::Piston(PistonSpecs { stroke: 90.0, ..p }), &t, 4500.0, 1.0).torque_nm;
    assert!(wide > base && long > base);
}

/// A biela não entra na cilindrada, então não muda o torque neste modelo.
#[test]
fn the_rod_length_does_not_change_torque() {
    let t = tune();
    let Specs::Piston(p) = piston(4) else { unreachable!() };
    let a = operating_point(&Specs::Piston(p), &t, 4500.0, 1.0);
    let b = operating_point(&Specs::Piston(PistonSpecs { rod: 170.0, ..p }), &t, 4500.0, 1.0);
    assert_eq!(a.torque_nm, b.torque_nm);
}

#[test]
fn higher_compression_gives_more_torque() {
    let t = tune();
    let Specs::Piston(p) = piston(4) else { unreachable!() };
    let torque = |cr| operating_point(&Specs::Piston(PistonSpecs { compression: cr, ..p }), &t, 4500.0, 1.0).torque_nm;
    assert!(torque(8.0) < torque(10.0) && torque(10.0) < torque(14.0));
}

/// Borboleta fechando: o coletor cai, entra menos ar, o torque cai e o bombeamento cresce.
#[test]
fn closing_the_throttle_lowers_manifold_pressure_and_torque() {
    let t = tune();
    let specs = piston(4);
    let mut last = operating_point(&specs, &t, 3000.0, 1.0);
    for step in (0..10).rev() {
        let o = operating_point(&specs, &t, 3000.0, step as f32 / 10.0);
        assert!(o.map_kpa < last.map_kpa && o.air_g_s < last.air_g_s && o.torque_nm < last.torque_nm && o.pmep_kpa > last.pmep_kpa);
        last = o;
    }
    // sem borboleta, o motor freia (torque negativo)
    assert!(last.torque_nm < 0.0);
    assert!(last.bsfc_g_kwh().is_none());
}

/// A curva de torque sobe e depois cai, com o pico de potência acima do de torque, no meio da faixa.
#[test]
fn the_curve_has_interior_peaks() {
    let t = tune();
    for specs in [piston(4), piston(8), rotary(2)] {
        let c = curve(&specs, &t, 1.0, 800.0, 7000.0, 63);
        let (tq, pw) = peaks(&c).unwrap();
        assert!(tq.rpm > 800.0 && tq.rpm < 7000.0, "{specs:?}: torque peak at {}", tq.rpm);
        assert!(pw.rpm > tq.rpm, "{specs:?}: power peak {} before torque peak {}", pw.rpm, tq.rpm);
        assert!(c.iter().all(|o| o.torque_nm > 0.0), "{specs:?}: negative torque at WOT");
    }
}

/// Plausibilidade do MODELO (não é comparação com motor real): um 2 L aspirado em torno de
/// 40 a 100 hp por litro, e um BSFC de 220 a 340 g/kWh.
#[test]
fn the_default_model_stays_in_a_plausible_range() {
    let t = tune();
    let specs = piston(4);
    let (_, pw) = peaks(&curve(&specs, &t, 1.0, 800.0, 7000.0, 63)).unwrap();
    let hp_per_l = pw.power_hp() / (specs.displacement_cc() / 1000.0);
    assert!((40.0..100.0).contains(&hp_per_l), "{hp_per_l} hp/L");
    let bsfc = pw.bsfc_g_kwh().unwrap();
    assert!((220.0..340.0).contains(&bsfc), "{bsfc} g/kWh");
}

fn leaf_keys(prefix: &str, value: &toml::Value, out: &mut Vec<String>) {
    match value {
        toml::Value::Table(t) => t.iter().for_each(|(k, v)| leaf_keys(&format!("{prefix}.{k}"), v, out)),
        _ => out.push(prefix.to_string()),
    }
}

/// Cada número da calibração tem proveniência, e só as três formas conhecidas.
#[test]
fn every_tune_number_has_a_provenance() {
    let raw: toml::Value = toml::from_str(include_str!("../../../data/ecu/tune.toml")).unwrap();
    let mut keys = Vec::new();
    for section in ["shared", "turbo", "piston", "rotary"] {
        leaf_keys(section, &raw[section], &mut keys);
    }
    let data = TuneData::standard().unwrap();
    for key in &keys {
        let why = data.provenance.get(key).unwrap_or_else(|| panic!("{key} has no provenance"));
        assert!(["source:", "model:", "memory:"].iter().any(|p| why.starts_with(p)), "{key}: '{why}'");
    }
    for key in data.provenance.keys() {
        assert!(keys.contains(key), "provenance for {key}, which is not in the tune");
    }
}

fn turbo(specs: Specs, boost_kpa: f32) -> Specs {
    match specs {
        Specs::Piston(p) => Specs::Piston(PistonSpecs { boost_kpa, ..p }),
        Specs::Rotary(r) => Specs::Rotary(RotarySpecs { boost_kpa, ..r }),
    }
}

/// Turbo sem perdas, para conferir à mão: PR = 200/100 = 2 e rendimento 1 dão
/// T2 = 300 · 2^(2/7) = 300 · 1,219014 = 365,70 K; ρ = 200000 / (287,05 · 365,70) = 1,9053 kg/m3.
#[test]
fn boost_matches_the_hand_calculation() {
    let mut t = ideal();
    t.turbo.compressor_efficiency = 1.0;
    t.turbo.intercooler_effectiveness = 0.0;
    t.turbo.knock_slope = 0.0;
    t.turbo.backpressure_ratio = 1.0;
    t.turbo.spool_start_rpm = 1000.0;
    t.turbo.spool_full_rpm = 2000.0;
    let specs = turbo(piston(4), 100.0);
    let o = operating_point(&specs, &t, 6000.0, 1.0);
    assert!((o.map_kpa - 200.0).abs() < 1e-3 && (o.boost_kpa - 100.0).abs() < 1e-3);
    assert!((o.charge_temp_k - 365.70).abs() < 0.05, "{}", o.charge_temp_k);
    let v = specs.displacement_cc() * 1e-6;
    assert!((o.air_g_s - 1.9053 * v * 50.0 * 1000.0).abs() < 0.2, "{}", o.air_g_s);
    // sem perdas de contrapressão
    assert!(o.pmep_kpa.abs() < 1e-3);
}

#[test]
fn the_turbo_spools_up_with_rpm_and_closes_with_the_throttle() {
    let t = tune();
    let specs = turbo(piston(4), 100.0);
    let (start, full) = (t.turbo.spool_start_rpm, t.turbo.spool_full_rpm);
    assert_eq!(operating_point(&specs, &t, start - 100.0, 1.0).boost_kpa, 0.0);
    let at_full = operating_point(&specs, &t, full + 100.0, 1.0);
    assert!((at_full.boost_kpa - 100.0).abs() < 1e-2, "{}", at_full.boost_kpa);
    let mut last = 0.0;
    for rpm in (800..=7000).step_by(100) {
        let b = operating_point(&specs, &t, rpm as f32, 1.0).boost_kpa;
        assert!(b >= last - 1e-4, "boost fell at {rpm}");
        last = b;
    }
    // sem acelerar não há pressão
    assert_eq!(operating_point(&specs, &t, 6000.0, 0.0).boost_kpa, 0.0);
}

#[test]
fn the_turbo_adds_torque_only_once_it_blows() {
    let t = tune();
    let (na, boosted) = (piston(4), turbo(piston(4), 100.0));
    let torque = |s: &Specs, rpm| operating_point(s, &t, rpm, 1.0).torque_nm;
    assert_eq!(torque(&na, 2000.0), torque(&boosted, 2000.0), "no boost below the spool-up speed");
    assert!(torque(&boosted, 5000.0) > 1.3 * torque(&na, 5000.0));
    // mais pressão, mais torque, e o ar fica mais quente que o ambiente
    assert!(torque(&turbo(piston(4), 150.0), 5000.0) > torque(&boosted, 5000.0));
    assert!(operating_point(&boosted, &t, 5000.0, 1.0).charge_temp_k > t.shared.intake_temp_k);
    // a contrapressão do escape cobra uma perda de bombeamento
    assert!(operating_point(&boosted, &t, 5000.0, 1.0).pmep_kpa > 0.0);
}

/// A detonação cobra mais de quem tem mais compressão sob a mesma pressão.
#[test]
fn boost_costs_more_efficiency_at_higher_compression() {
    let t = tune();
    let Specs::Piston(p) = piston(4) else { unreachable!() };
    let gain = |cr| {
        let na = operating_point(&Specs::Piston(PistonSpecs { compression: cr, ..p }), &t, 5000.0, 1.0);
        let tb = operating_point(&Specs::Piston(PistonSpecs { compression: cr, boost_kpa: 100.0, ..p }), &t, 5000.0, 1.0);
        tb.imep_kpa / na.imep_kpa
    };
    assert!(gain(14.0) < gain(8.0));
}

#[test]
fn the_rotary_takes_a_turbo_too() {
    let t = tune();
    let (na, boosted) = (rotary(2), turbo(rotary(2), 80.0));
    let (a, b) = (operating_point(&na, &t, 6000.0, 1.0), operating_point(&boosted, &t, 6000.0, 1.0));
    assert!(b.torque_nm > 1.3 * a.torque_nm && (b.boost_kpa - 80.0).abs() < 1e-2);
}
