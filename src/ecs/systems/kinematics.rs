//! Sistemas de cinemática: atualizam o estado das peças a cada frame, em ordem.
//! Cada um lê só o que o anterior já calculou.

use crate::ecs::*;
use hecs::{Entity, World};
use raylib::prelude::Vector2;
use std::f64::consts::{PI, TAU};

pub fn wrap_pi(a: f64) -> f64 {
    let a = a.rem_euclid(TAU);
    if a > PI { a - TAU } else { a }
}

/// Perfil do lóbulo: 0 fora dele, 1 no pico.
pub fn bump(psi: f64, half_width: f64) -> f64 {
    let p = wrap_pi(psi);
    if p.abs() >= half_width {
        0.0
    } else {
        0.5 * (1.0 + (PI * p / half_width).cos())
    }
}

pub fn step(world: &mut World, dt: f32) {
    spin(world, dt);
    gears(world);
    crank_pins(world);
    pistons(world);
    cycle(world);
    super::rotary::rotors(world);
    super::rotary::chambers(world);
    cam_lobes(world);
    valves(world);
}

fn spin(world: &mut World, dt: f32) {
    for (r, s) in world.query_mut::<(&mut Rotor, &Spin)>() {
        r.angle += (s.rpm / 60.0 * std::f32::consts::TAU * dt) as f64;
    }
    for sc in world.query_mut::<&mut Supercharger>() {
        sc.angle =
            (sc.angle + sc.speed_rpm / 60.0 * std::f32::consts::TAU * dt) % std::f32::consts::TAU;
    }
    for t in world.query_mut::<&mut Turbocharger>() {
        t.angle =
            (t.angle + t.speed_rpm / 60.0 * std::f32::consts::TAU * dt) % std::f32::consts::TAU;
    }
}

// Nota: resolve um nível de engrenagem (fonte -> seguidor). Para correntes de engrenagens
// (seguidor de seguidor), basta ordenar por profundidade aqui.
fn gears(world: &mut World) {
    let gs: Vec<(Entity, Entity, f64, f64)> = world
        .query::<(Entity, &Geared)>()
        .iter()
        .map(|(e, g)| (e, g.source, g.ratio, g.offset))
        .collect();
    for (e, src, ratio, offset) in gs {
        let a = world.get::<&Rotor>(src).map(|r| r.angle).unwrap_or(0.0);
        if let Ok(mut r) = world.get::<&mut Rotor>(e) {
            r.angle = a * ratio + offset;
        }
    }
}

fn crank_pins(world: &mut World) {
    let pins: Vec<(Entity, Entity, f32, f64)> = world
        .query::<(Entity, &CrankPin)>()
        .iter()
        .map(|(e, p)| (e, p.shaft, p.radius, p.phase))
        .collect();
    for (e, shaft, radius, phase) in pins {
        let (Ok(rot), Ok(pos)) = (world.get::<&Rotor>(shaft), world.get::<&Position>(shaft)) else {
            continue;
        };
        let angle = rot.angle + phase;
        let center = pos.0;
        drop((rot, pos));
        if let Ok(mut p) = world.get::<&mut CrankPin>(e) {
            p.angle = angle;
            p.pos = center + Vector2::new(angle.cos() as f32, angle.sin() as f32) * radius;
        }
    }
}

/// A biela impõe onde o pistão está (mecanismo biela-manivela).
fn pistons(world: &mut World) {
    let rods: Vec<ConRod> = world
        .query::<&ConRod>()
        .iter()
        .map(|r| ConRod {
            piston: r.piston,
            pin: r.pin,
            length: r.length,
        })
        .collect();
    for rod in rods {
        let Ok(pin) = world.get::<&CrankPin>(rod.pin).map(|p| p.pos) else {
            continue;
        };
        let Ok(cyl) = world.get::<&Piston>(rod.piston).map(|p| p.cylinder) else {
            continue;
        };
        let Ok(f) = world.get::<&Frame>(cyl).map(|f| *f) else {
            continue;
        };
        let rel = pin - f.origin;
        let along = rel.x * f.u.x + rel.y * f.u.y;
        let across = rel.x * f.perp.x + rel.y * f.perp.y;
        let h = along + (rod.length * rod.length - across * across).max(0.0).sqrt();
        if let Ok(mut p) = world.get::<&mut Piston>(rod.piston) {
            p.height = h;
        }
        if let Ok(mut c) = world.get::<&mut Cylinder>(cyl) {
            c.piston_h = h;
        }
    }
}

/// Fase do ciclo de cada cilindro, a partir do seu moente.
fn cycle(world: &mut World) {
    let cyls: Vec<(Entity, Entity, f64, f64, f64)> = world
        .query::<(Entity, &Cylinder, &Frame)>()
        .iter()
        .map(|(e, c, f)| {
            (
                e,
                c.pin,
                f.axis_angle(),
                c.cycle.period(),
                c.cycle_offset as f64,
            )
        })
        .collect();
    for (e, pin, axis, period, offset) in cyls {
        let Ok(pin_angle) = world.get::<&CrankPin>(pin).map(|p| p.angle) else {
            continue;
        };
        if let Ok(mut c) = world.get::<&mut Cylinder>(e) {
            c.phase = (pin_angle - axis + offset).rem_euclid(period) as f32;
        }
    }
}

fn cam_lobes(world: &mut World) {
    let lobes: Vec<(Entity, Entity, f64)> = world
        .query::<(Entity, &CamLobe)>()
        .iter()
        .map(|(e, l)| (e, l.camshaft, l.tip_at))
        .collect();
    for (e, cam, tip_at) in lobes {
        let Ok(angle) = world.get::<&Rotor>(cam).map(|r| r.angle) else {
            continue;
        };
        if let Ok(mut l) = world.get::<&mut CamLobe>(e) {
            let delta = wrap_pi(angle - tip_at);
            l.delta = delta as f32;
            l.lift = l.lift_max * bump(delta, l.half_width as f64) as f32;
        }
    }
}

fn valves(world: &mut World) {
    let vs: Vec<(Entity, Entity)> = world
        .query::<(Entity, &Valve)>()
        .iter()
        .map(|(e, v)| (e, v.lobe))
        .collect();
    for (e, lobe) in vs {
        let Ok(lift) = world.get::<&CamLobe>(lobe).map(|l| l.lift) else {
            continue;
        };
        if let Ok(mut v) = world.get::<&mut Valve>(e) {
            v.lift = lift;
        }
    }
}
