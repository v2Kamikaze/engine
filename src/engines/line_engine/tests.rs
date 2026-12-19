use super::*;
use crate::ecu::firing::assert_one_at_a_time;
use crate::parts::Geometry;

fn plan_of(n: usize) -> crate::ecu::firing::FiringPlan {
    line_engine(n, Geometry::default())
        .unwrap()
        .firing_plan()
        .clone()
}

#[test]
fn line4_fires_evenly_and_1_4_are_360_apart() {
    let plan = plan_of(4);
    assert!(plan.even, "{:?}", plan.intervals_deg);
    assert_one_at_a_time(&plan);
    assert!(plan.intervals_deg.iter().all(|g| (g - 180.0).abs() < 1e-6));
    let gap = (plan.fire_deg[0] - plan.fire_deg[3]).rem_euclid(720.0);
    assert!(
        (gap - 360.0).abs() < 1e-6,
        "1 e 4 deveriam disparar a 360°: {gap}"
    );
}

/// Todas as ordens publicadas saem uniformes e na ordem declarada.
#[test]
fn published_orders_are_kept() {
    for (n, text) in [
        (1, "1"),
        (2, "1-2"),
        (3, "1-2-3"),
        (4, "1-3-4-2"),
        (5, "1-2-4-5-3"),
        (6, "1-5-3-6-2-4"),
    ] {
        let plan = plan_of(n);
        assert!(plan.even, "{n}: {:?}", plan.intervals_deg);
        assert_eq!(plan.order_text(), text);
        assert!(!plan.split);
        assert_one_at_a_time(&plan);
    }
}

#[test]
fn one_cylinder_is_the_single() {
    let line = line_engine(1, Geometry::default()).unwrap();
    assert_eq!(line.name(), "single");
    assert_eq!(line.firing_plan().order, vec![0]);
}

#[test]
fn uses_the_individual_head_station() {
    let line = line_engine(4, Geometry::default()).unwrap();
    assert_eq!(
        line.station_names(),
        vec!["crankshaft", "cylinders", "block", "pistons", "heads"]
    );
}
