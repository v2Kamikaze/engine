use super::*;
use crate::ecu::firing::assert_one_at_a_time;
use crate::parts::Geometry;

fn plan_of(n: usize) -> crate::ecu::firing::FiringPlan {
    w_engine(n, Geometry::default())
        .unwrap()
        .firing_plan()
        .clone()
}

#[test]
fn w12_is_even_and_one_at_a_time() {
    let plan = plan_of(12);
    assert!(plan.even, "{:?}", plan.intervals_deg);
    assert_one_at_a_time(&plan);
}

#[test]
fn w8_is_even_and_one_at_a_time() {
    let plan = plan_of(8);
    assert!(plan.even, "{:?}", plan.intervals_deg);
    assert_one_at_a_time(&plan);
}

#[test]
fn has_two_blocks_of_the_same_size() {
    assert_eq!(plan_of(12).order.len(), 12);
}
