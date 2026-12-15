//! Gás da câmara como partículas: entra pela válvula de admissão, queima na explosão
//! e sai pela válvula de escape. É só visual; não alimenta a cinemática.

use crate::ecs::components::*;
use crate::ecs::cycle::Stroke;
use hecs::{Entity, World};
use std::collections::HashMap;

const MAX_PER_CYLINDER: usize = 600;

/// Gerador pseudoaleatório pequeno (xorshift32), para não depender de crate externa.
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Self(seed.max(1))
    }
    /// Número em [0, 1).
    pub fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
    /// Número em [-1, 1).
    pub fn signed(&mut self) -> f32 {
        self.next() * 2.0 - 1.0
    }
}

struct Chamber {
    bore: f32,
    deck: f32,
    piston_h: f32,
    stroke: Stroke,
    intake: Option<(f32, f32)>,  // (x, lift)
    exhaust: Option<(f32, f32)>, // (x, lift)
}

/// `dt`: segundos de simulação neste frame. `dcrank`: quanto o virabrequim girou (rad).
pub fn step(world: &mut World, dt: f32, dcrank: f32, rng: &mut Rng) {
    if dt <= 0.0 {
        return;
    }
    // 1. Estado de cada câmara
    let mut chambers: HashMap<Entity, Chamber> = world
        .query::<(Entity, &Cylinder)>()
        .iter()
        .map(|(e, c)| {
            (
                e,
                Chamber {
                    bore: c.bore,
                    deck: c.deck_h,
                    piston_h: c.piston_h,
                    stroke: c.cycle.stroke(c.phase),
                    intake: None,
                    exhaust: None,
                },
            )
        })
        .collect();
    for (v,) in world.query::<(&Valve,)>().iter() {
        if let Some(ch) = chambers.get_mut(&v.cylinder) {
            match v.kind {
                ValveKind::Intake => ch.intake = Some((v.x, v.lift)),
                ValveKind::Exhaust => ch.exhaust = Some((v.x, v.lift)),
            }
        }
    }

    // 2. Atualiza as partículas existentes
    let mut counts: HashMap<Entity, usize> = HashMap::new();
    let mut dead: Vec<Entity> = Vec::new();
    for (e, p) in world.query_mut::<(Entity, &mut Particle)>() {
        let Some(ch) = chambers.get(&p.cylinder) else {
            dead.push(e);
            continue;
        };
        // o tempo atual muda a "cor" do gás
        match (ch.stroke, p.kind) {
            (Stroke::Power, GasKind::Fresh) => p.kind = GasKind::Burning,
            (Stroke::Exhaust, GasKind::Burning) => p.kind = GasKind::Spent,
            _ => {}
        }
        // sobras do ciclo anterior somem durante a admissão
        if ch.stroke == Stroke::Intake && p.kind != GasKind::Fresh && rng.next() < 4.0 * dt {
            dead.push(e);
            continue;
        }
        // agitação térmica (mais forte queimando)
        let heat = if p.kind == GasKind::Burning { 420.0 } else { 170.0 };
        let chamber_h = (ch.deck - ch.piston_h).max(12.0);
        let h = ch.piston_h + p.r * chamber_h;
        p.vx += rng.signed() * heat * dt;
        p.vh += rng.signed() * heat * dt;
        let damp = (1.0 - 2.0 * dt).max(0.0);
        p.vx *= damp;
        p.vh *= damp;
        // escape aberto: o gás é puxado para a válvula
        if let Some((ex, lift)) = ch.exhaust.filter(|&(_, lift)| lift > 0.5) {
            let (dx, dh) = (ex - p.x, ch.deck - h);
            let dist = (dx * dx + dh * dh).sqrt().max(1.0);
            p.vx += dx / dist * 700.0 * dt;
            p.vh += dh / dist * 700.0 * dt;
            if dist < 9.0 || rng.next() < (lift * dcrank * 0.35).min(1.0) {
                dead.push(e);
                continue;
            }
        }
        p.x += p.vx * dt;
        p.r += p.vh / chamber_h * dt;
        // paredes, cabeçote e pistão
        let half = ch.bore / 2.0 - 3.0;
        if p.x.abs() > half {
            p.x = p.x.clamp(-half, half);
            p.vx = -p.vx * 0.5;
        }
        let (lo, hi) = (2.0 / chamber_h, 1.0 - 2.0 / chamber_h);
        if p.r > hi {
            p.r = hi;
            p.vh = -p.vh * 0.5;
        }
        if p.r < lo {
            p.r = lo;
            p.vh = p.vh.abs() * 0.5;
        }
        *counts.entry(p.cylinder).or_insert(0) += 1;
    }
    for e in dead {
        let _ = world.despawn(e);
    }

    // 3. Admissão aberta: entra mistura fresca
    let mut fresh: Vec<Particle> = Vec::new();
    for (&cyl, ch) in &chambers {
        let Some((vx, lift)) = ch.intake else { continue };
        if lift < 0.3 {
            continue;
        }
        let have = counts.get(&cyl).copied().unwrap_or(0);
        let expected = lift * dcrank * 34.0;
        let mut n = expected as usize + usize::from(rng.next() < expected.fract());
        n = n.min(MAX_PER_CYLINDER.saturating_sub(have));
        for _ in 0..n {
            fresh.push(Particle {
                cylinder: cyl,
                x: vx + rng.signed() * 9.0,
                r: 0.97,
                vx: rng.signed() * 40.0,
                vh: -60.0 - rng.next() * 340.0,
                kind: GasKind::Fresh,
            });
        }
    }
    for p in fresh {
        world.spawn((p,));
    }
}
