//! Gás das câmaras do rotativo: entra pela porta de admissão, queima na expansão e sai pela porta
//! de escape. É só visual, como o gás dos motores de pistão.

use super::particles::Rng;
use crate::{ecs::*, ecu::Stroke};
use hecs::{Entity, World};
use std::collections::HashMap;

const MAX_PER_CHAMBER: usize = 420;
/// Partículas novas por radiano de eixo com a porta aberta.
const SPAWN_PER_RAD: f32 = 90.0;

struct State {
    stroke: Stroke,
    intake_s: Option<f32>,
    exhaust_s: Option<f32>,
}

/// `dt`: segundos de simulação; `dcrank`: quanto o eixo girou (rad).
pub fn step(world: &mut World, dt: f32, dcrank: f32, rng: &mut Rng) {
    if dt <= 0.0 {
        return;
    }
    let states: HashMap<Entity, State> = world
        .query::<(Entity, &Chamber)>()
        .iter()
        .map(|(e, c)| {
            let (intake_s, exhaust_s) = (c.port_position(INTAKE_PORT_DEG), c.port_position(EXHAUST_PORT_DEG));
            (e, State { stroke: c.cycle.stroke(c.phase), intake_s, exhaust_s })
        })
        .collect();

    let mut counts: HashMap<Entity, usize> = HashMap::new();
    let mut dead = Vec::new();
    for (e, p) in world.query_mut::<(Entity, &mut RotaryGas)>() {
        let Some(st) = states.get(&p.chamber) else {
            dead.push(e);
            continue;
        };
        match (st.stroke, p.kind) {
            (Stroke::Power, GasKind::Fresh) => p.kind = GasKind::Burning,
            (Stroke::Exhaust, GasKind::Burning) => p.kind = GasKind::Spent,
            _ => {}
        }
        if st.stroke == Stroke::Intake && p.kind != GasKind::Fresh && rng.next_f32() < 4.0 * dt {
            dead.push(e);
            continue;
        }
        let heat = if p.kind == GasKind::Burning { 3.0 } else { 1.2 };
        p.vs += rng.signed() * heat * dt;
        p.vt += rng.signed() * heat * dt;
        let damp = (1.0 - 2.0 * dt).max(0.0);
        p.vs *= damp;
        p.vt *= damp;
        // escape aberto: o gás é puxado para a porta, que fica na carcaça (t = 0)
        if let Some(port) = st.exhaust_s {
            let (ds, dt_) = (port - p.s, -p.t);
            let dist = (ds * ds + dt_ * dt_).sqrt().max(0.02);
            p.vs += ds / dist * 5.0 * dt;
            p.vt += dt_ / dist * 5.0 * dt;
            if dist < 0.1 || rng.next_f32() < 0.35 * dcrank {
                dead.push(e);
                continue;
            }
        }
        p.s = (p.s + p.vs * dt).clamp(0.04, 0.96);
        p.t = (p.t + p.vt * dt).clamp(0.05, 0.95);
        *counts.entry(p.chamber).or_insert(0) += 1;
    }
    for e in dead {
        let _ = world.despawn(e);
    }

    // admissão aberta: entra mistura fresca pela porta
    let mut fresh = Vec::new();
    for (&chamber, st) in &states {
        let (Some(port), Stroke::Intake) = (st.intake_s, st.stroke) else { continue };
        let have = counts.get(&chamber).copied().unwrap_or(0);
        let expected = dcrank * SPAWN_PER_RAD;
        let n = (expected as usize + usize::from(rng.next_f32() < expected.fract())).min(MAX_PER_CHAMBER.saturating_sub(have));
        for _ in 0..n {
            fresh.push(RotaryGas {
                chamber,
                s: (port + rng.signed() * 0.04).clamp(0.04, 0.96),
                t: 0.06,
                vs: rng.signed() * 0.3,
                vt: 0.4 + rng.next_f32() * 1.6,
                kind: GasKind::Fresh,
            });
        }
    }
    for g in fresh {
        world.spawn((g,));
    }
}
