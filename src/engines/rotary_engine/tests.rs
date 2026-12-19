use super::*;
use crate::{
    data::RotorData,
    ecs::{Chamber, RotorShape, WankelRotor, kinematics},
    ecu::RotarySpecs,
    ecu::firing::assert_one_at_a_time,
};
use hecs::{Entity, World};
use raylib::prelude::Vector2;

#[test]
fn firing_is_even_one_per_rotor_per_shaft_turn() {
    for rotors in [2, 3] {
        let line = rotary_engine(rotors).unwrap();
        let plan = line.firing_plan();
        println!("{:20} {}", line.name(), plan.summary());
        assert_eq!(plan.period_deg, 1080.0);
        assert_eq!(plan.fire_deg.len(), 3 * rotors);
        assert!(plan.even, "{:?}", plan.intervals_deg);
        assert!((plan.intervals_deg[0] - 360.0 / rotors as f64).abs() < 1e-6);
        assert!(!plan.split);
        assert_one_at_a_time(plan);
    }
}

#[test]
fn rejects_other_rotor_counts() {
    for n in [0, 1, 4] {
        assert!(rotary_engine(n).is_err());
    }
}

/// Roda a simulação e mede em que ângulo do eixo cada câmara começa a expansão (`phase` cruza 540°):
/// precisa bater com o plano, e nesse instante o meio da face tem de estar no estreitamento da
/// carcaça (ângulo 90°, a vela).
#[test]
fn chamber_fires_at_the_waist() {
    let line = rotary_engine(2).unwrap();
    let plan = line.firing_plan();
    let mut world = World::new();
    line.assemble(&mut world, Vector2::zero(), 60.0).unwrap();
    kinematics::step(&mut world, 0.0);
    let mut chambers: Vec<Entity> = world
        .query::<(Entity, &Chamber)>()
        .iter()
        .map(|(e, _)| e)
        .collect();
    chambers.sort_by_key(|e| e.id());
    let phase = |w: &World, e: Entity| w.get::<&Chamber>(e).unwrap().phase.to_degrees() as f64;
    let mut prev: Vec<f64> = chambers.iter().map(|&e| phase(&world, e)).collect();
    let mut fired = vec![Vec::new(); chambers.len()];
    for step in 1..=2160 {
        kinematics::step(&mut world, 1.0 / 720.0); // 0,5° de eixo por passo
        for (i, &e) in chambers.iter().enumerate() {
            let p = phase(&world, e);
            if prev[i] < 540.0 && p >= 540.0 {
                fired[i].push(step as f64 * 0.5);
                // o meio da face aponta para +90° (o estreitamento da vela)
                let c = world.get::<&Chamber>(e).unwrap();
                let r = world.get::<&WankelRotor>(c.rotor).unwrap();
                let mid = (r.angle + std::f64::consts::TAU / 3.0 * (c.face as f64 + 0.5))
                    .to_degrees()
                    .rem_euclid(360.0);
                assert!(
                    (mid - 90.0).abs() < 1.0,
                    "chamber {i}: face midpoint at {mid} deg when firing"
                );
            }
            prev[i] = p;
        }
    }
    for (i, f) in fired.iter().enumerate() {
        assert_eq!(f.len(), 1, "chamber {i} fires once per 1080 deg: {f:?}");
        let expected = plan.fire_deg[i];
        let first = f[0].rem_euclid(1080.0);
        assert!(
            (first - expected).abs() < 1.0,
            "chamber {i}: fired at {first}, plan says {expected}"
        );
    }
}

/// Menor folga entre a face do rotor e a carcaça em todo o giro (negativa se a atravessa).
fn worst_clearance(shape: &RotorShape, step_deg: usize, points: usize) -> f32 {
    let housing = shape.housing_outline(1440);
    let inside = |p: Vector2| {
        let mut c = false;
        for i in 0..housing.len() {
            let (a, b) = (housing[i], housing[(i + 1) % housing.len()]);
            if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
                c = !c;
            }
        }
        c
    };
    let mut worst = f32::MAX;
    for deg in (0..1080).step_by(step_deg) {
        let theta = (deg as f32).to_radians();
        let center = Vector2::new(theta.cos(), theta.sin()) * shape.e;
        for k in 0..3 {
            let flank = shape.flank(center, theta / 3.0, k, points);
            for p in &flank[1..flank.len() - 1] {
                let d = housing
                    .iter()
                    .map(|h| (*h - *p).length())
                    .fold(f32::MAX, f32::min);
                worst = worst.min(if inside(*p) { d } else { -d });
            }
        }
    }
    worst
}

/// O rotor não pode atravessar a carcaça: a folga do contorno do rotor até a carcaça é positiva
/// em todo o giro.
#[test]
fn rotor_stays_inside_the_housing() {
    let worst = worst_clearance(&RotorData::mazda_13b().unwrap().shape, 5, 24);
    println!("worst clearance: {worst:.2} mm");
    assert!(worst > 0.0);
}

/// Em todas as combinações de raio e excentricidade que a interface permite, o rotor fica dentro da
/// carcaça com ao menos 1 mm de folga.
#[test]
fn every_allowed_size_keeps_the_rotor_inside_the_housing() {
    let base = RotorData::mazda_13b().unwrap().shape;
    for r in RotaryEngine::RADIUS.values() {
        for e in RotaryEngine::ECCENTRICITY.values() {
            let shape = base.with_dimensions(r as f32, e as f32, 80.0);
            let worst = worst_clearance(&shape, 15, 12);
            assert!(worst > 1.0, "R={r} e={e}: clearance {worst:.2} mm");
        }
    }
}

/// A cilindrada do rotor vem da geometria: a área da câmara (entre a carcaça e a face) ao longo do
/// giro, vezes a largura, varia entre um mínimo e um máximo, e a diferença é `3√3 · R · e · b`.
#[test]
fn chamber_area_swing_matches_the_displacement_formula() {
    let base = RotorData::mazda_13b().unwrap().shape;
    for (r, e, width) in [
        (105.0, 15.0, 80.0),
        (100.0, 12.0, 60.0),
        (125.0, 16.0, 100.0),
        (115.0, 14.0, 70.0),
    ] {
        let shape = base.with_dimensions(r, e, width);
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for deg in 0..1080 {
            let alpha = (deg as f32).to_radians() / 3.0;
            let center = Vector2::new((alpha * 3.0).cos(), (alpha * 3.0).sin()) * e;
            let (housing, flank) = shape.chamber_sides(Vector2::zero(), center, alpha, 0, 720);
            // polígono: o arco da carcaça de um apex ao outro e a volta pela face do rotor
            let polygon: Vec<Vector2> = housing
                .iter()
                .copied()
                .chain(flank.iter().rev().copied())
                .collect();
            let area = (0..polygon.len())
                .map(|i| {
                    let (a, b) = (polygon[i], polygon[(i + 1) % polygon.len()]);
                    a.x * b.y - b.x * a.y
                })
                .sum::<f32>()
                .abs()
                / 2.0;
            (lo, hi) = (lo.min(area), hi.max(area));
        }
        let from_geometry = (hi - lo) * width;
        let formula = RotarySpecs {
            rotors: 1,
            r,
            e,
            width,
            compression: 9.0,
            boost_kpa: 0.0,
            sc_kpa: 0.0,
        }
        .chamber_volume();
        assert!(
            (from_geometry - formula).abs() / formula < 2e-3,
            "R={r} e={e} b={width}: geometry {from_geometry} vs formula {formula}"
        );
    }
}

/// Cada apex fica sobre a carcaça (é o que a vedação toca).
#[test]
fn apexes_ride_on_the_housing() {
    let shape = RotorData::mazda_13b().unwrap().shape;
    for deg in (0..1080).step_by(37) {
        let theta = (deg as f32).to_radians();
        let center = Vector2::new(theta.cos(), theta.sin()) * shape.e;
        for j in 0..3 {
            let apex = shape.apex(center, theta / 3.0, j);
            let u = theta / 3.0 + std::f32::consts::TAU / 3.0 * j as f32;
            assert!((apex - shape.housing_point(u)).length() < 1e-3);
        }
    }
}
