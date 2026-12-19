use super::*;
use crate::ecu::firing::assert_one_at_a_time;
use crate::engines::common::Reciprocating;
use crate::parts::Geometry;

#[test]
fn vr6_is_even_without_splitting() {
    let line = vr_engine(6, Geometry::default()).unwrap();
    let plan = line.firing_plan();
    assert!(plan.even, "{:?}", plan.intervals_deg);
    assert!(!plan.split);
    assert_one_at_a_time(plan);
}

#[test]
fn columns_alternate() {
    let angles: Vec<f32> = VrEngine::block_slots(
        0.0,
        0,
        4,
        VrEngine::table().unwrap().type_angle_deg().unwrap(),
    )
    .iter()
    .map(|s| s.angle_deg)
    .collect();
    assert_eq!(angles, vec![-7.5, 7.5, -7.5, 7.5]);
}
