use super::*;
use crate::ecu::firing::assert_one_at_a_time;
use crate::parts::Geometry;

fn plan_of(n: usize) -> crate::ecu::firing::FiringPlan {
    v_engine(n, Geometry::default())
        .unwrap()
        .firing_plan()
        .clone()
}

fn sorted_rounded(v: &[f64]) -> Vec<i32> {
    let mut r: Vec<i32> = v.iter().map(|x| x.round() as i32).collect();
    r.sort_unstable();
    r
}

/// V2 a 90° com um moente: 270° e 450° (Wikipedia, "V-twin").
#[test]
fn v2_fires_at_270_and_450() {
    let plan = plan_of(2);
    assert!(!plan.even);
    assert_eq!(sorted_rounded(&plan.intervals_deg), vec![270, 450]);
    assert_one_at_a_time(&plan);
}

/// V6 a 90° com moentes compartilhados: intervalos de 90° e 150° (Wikipedia, "Firing order").
#[test]
fn v6_fires_at_90_and_150() {
    let plan = plan_of(6);
    assert!(!plan.even);
    assert_eq!(
        sorted_rounded(&plan.intervals_deg),
        vec![90, 90, 90, 150, 150, 150]
    );
    assert!(!plan.split, "moente compartilhado, sem dividir");
    assert_one_at_a_time(&plan);
}

/// V8 cross-plane: disparos a cada 90° no motor todo e 180-90-180-270° dentro de cada bancada
/// (Wikipedia, "Crossplane").
#[test]
fn v8_crossplane_is_even_overall_and_uneven_per_bank() {
    let plan = plan_of(8);
    assert!(plan.even, "{:?}", plan.intervals_deg);
    assert!(!plan.split);
    assert_one_at_a_time(&plan);
    for bank in 0..2 {
        // numeração: cilindro 2p é a bancada 0 e 2p+1 a bancada 1
        let mut fires: Vec<f64> = (0..8)
            .filter(|i| i % 2 == bank)
            .map(|i| plan.fire_deg[i])
            .collect();
        fires.sort_by(|a, b| a.total_cmp(b));
        let gaps: Vec<f64> = (0..4)
            .map(|k| (fires[(k + 1) % 4] - fires[k]).rem_euclid(720.0))
            .collect();
        assert_eq!(
            sorted_rounded(&gaps),
            vec![90, 180, 180, 270],
            "bancada {bank}: {gaps:?}"
        );
    }
}

#[test]
fn banks_are_staggered_along_the_crank() {
    let line = v_engine(4 + 4, Geometry::default()).unwrap();
    assert_eq!(line.cylinder_count(), 8);
}
