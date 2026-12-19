//! Cinemática do rotativo: onde estão o rotor e a fase do ciclo de cada câmara.

use crate::ecs::*;
use hecs::{Entity, World};
use raylib::prelude::Vector2;

/// Ângulo do eixo de um rotor na geometria, em rad: o do eixo, mais a fase da excêntrica deste
/// rotor, mais o ajuste fixo que alinha o ciclo (ver `GEOMETRY_OFFSET_DEG`).
pub fn geometry_angle(shaft_angle: f64, phase: f64) -> f64 {
    shaft_angle + phase + GEOMETRY_OFFSET_DEG.to_radians()
}

/// O centro do rotor anda num círculo de raio `e` em volta do eixo, e o rotor gira 1/3 do eixo.
pub fn rotors(world: &mut World) {
    let all: Vec<(Entity, Entity)> = world
        .query::<(Entity, &WankelRotor)>()
        .iter()
        .map(|(e, r)| (e, r.shaft))
        .collect();
    for (e, shaft) in all {
        let (Ok(rot), Ok(pos)) = (
            world.get::<&Rotor>(shaft).map(|r| r.angle),
            world.get::<&Position>(shaft).map(|p| p.0),
        ) else {
            continue;
        };
        if let Ok(mut r) = world.get::<&mut WankelRotor>(e) {
            let theta = geometry_angle(rot, r.phase);
            r.center = pos + Vector2::new(theta.cos() as f32, theta.sin() as f32) * r.shape.e;
            r.angle = theta / 3.0;
        }
    }
}

/// Fase do ciclo de cada câmara: o ângulo do eixo deste rotor mais a volta em que a câmara está.
pub fn chambers(world: &mut World) {
    let all: Vec<(Entity, Entity, f64, f64)> = world
        .query::<(Entity, &Chamber)>()
        .iter()
        .map(|(e, c)| (e, c.rotor, c.cycle_offset as f64, c.cycle.period()))
        .collect();
    for (e, rotor, offset, period) in all {
        let Ok(shaft) = world.get::<&WankelRotor>(rotor).map(|r| (r.shaft, r.phase)) else {
            continue;
        };
        let Ok(angle) = world.get::<&Rotor>(shaft.0).map(|r| r.angle) else {
            continue;
        };
        if let Ok(mut c) = world.get::<&mut Chamber>(e) {
            c.phase = (angle + shaft.1 + offset).rem_euclid(period) as f32;
        }
    }
}
