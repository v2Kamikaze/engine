use super::*;
use crate::{
    data::RotorData,
    ecs::{kinematics, Chamber, WankelRotor},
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
    let mut chambers: Vec<Entity> = world.query::<(Entity, &Chamber)>().iter().map(|(e, _)| e).collect();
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
                let mid = (r.angle + std::f64::consts::TAU / 3.0 * (c.face as f64 + 0.5)).to_degrees().rem_euclid(360.0);
                assert!((mid - 90.0).abs() < 1.0, "chamber {i}: face midpoint at {mid} deg when firing");
            }
            prev[i] = p;
        }
    }
    for (i, f) in fired.iter().enumerate() {
        assert_eq!(f.len(), 1, "chamber {i} fires once per 1080 deg: {f:?}");
        let expected = plan.fire_deg[i];
        let first = f[0].rem_euclid(1080.0);
        assert!((first - expected).abs() < 1.0, "chamber {i}: fired at {first}, plan says {expected}");
    }
}

/// O rotor não pode atravessar a carcaça: a folga do contorno do rotor até a carcaça é positiva
/// em todo o giro.
#[test]
fn rotor_stays_inside_the_housing() {
    let shape = RotorData::mazda_13b().unwrap().shape;
    let housing = shape.housing_outline(2880);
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
    for deg in (0..1080).step_by(5) {
        let theta = (deg as f32).to_radians();
        let center = Vector2::new(theta.cos(), theta.sin()) * shape.e;
        for k in 0..3 {
            let flank = shape.flank(center, theta / 3.0, k, 24);
            for p in &flank[1..flank.len() - 1] {
                let d = housing.iter().map(|h| (*h - *p).length()).fold(f32::MAX, f32::min);
                worst = worst.min(if inside(*p) { d } else { -d });
            }
        }
    }
    println!("worst clearance: {worst:.2} mm");
    assert!(worst > 0.0);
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
