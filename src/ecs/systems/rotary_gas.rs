//! Gás das câmaras do rotativo: entra pela porta de admissão e sai pela de escape. As regras comuns
//! estão em `gas`; aqui só o que é da forma da câmara (`s` de um apex ao outro, `t` da carcaça à
//! face do rotor) e a posição das portas, que vem da forma do rotor.

use super::{
    gas::{damping, inflow, ChamberSpace, Fate, Gas},
    rng::Rng,
};
use crate::{ecs::*, ecu::Stroke};
use hecs::{Entity, World};
use std::collections::HashMap;

/// Partículas novas por radiano de eixo com a porta aberta.
const SPAWN_PER_RAD: f32 = 90.0;

impl Gas for RotaryGas {
    fn chamber(&self) -> Entity {
        self.chamber
    }
    fn kind(&self) -> GasKind {
        self.kind
    }
    fn set_kind(&mut self, kind: GasKind) {
        self.kind = kind;
    }
}

/// As câmaras do rotor como espaço do gás.
pub struct RotarySpace;

pub struct RotaryChamber {
    stroke: Stroke,
    intake_s: Option<f32>,
    exhaust_s: Option<f32>,
}

impl ChamberSpace for RotarySpace {
    type Gas = RotaryGas;
    type Chamber = RotaryChamber;
    const CAPACITY: usize = 420;

    fn chambers(world: &World) -> HashMap<Entity, RotaryChamber> {
        world
            .query::<(Entity, &Chamber)>()
            .iter()
            .filter_map(|(e, c)| {
                let ports = world.get::<&WankelRotor>(c.rotor).ok()?.shape.ports;
                let state = RotaryChamber {
                    stroke: c.cycle.stroke(c.phase),
                    intake_s: c.port_position(ports.intake_deg),
                    exhaust_s: c.port_position(ports.exhaust_deg),
                };
                Some((e, state))
            })
            .collect()
    }

    fn stroke(chamber: &RotaryChamber) -> Stroke {
        chamber.stroke
    }

    fn advance(st: &RotaryChamber, p: &mut RotaryGas, dt: f32, dcrank: f32, rng: &mut Rng) -> Fate {
        let heat = if p.kind == GasKind::Burning { 3.0 } else { 1.2 };
        p.vs += rng.signed() * heat * dt;
        p.vt += rng.signed() * heat * dt;
        let damp = damping(dt);
        p.vs *= damp;
        p.vt *= damp;
        // escape aberto: o gás é puxado para a porta, que fica na carcaça (t = 0)
        if let Some(port) = st.exhaust_s {
            let (ds, dt_) = (port - p.s, -p.t);
            let dist = (ds * ds + dt_ * dt_).sqrt().max(0.02);
            p.vs += ds / dist * 5.0 * dt;
            p.vt += dt_ / dist * 5.0 * dt;
            if dist < 0.1 || rng.next_f32() < 0.35 * dcrank {
                return Fate::Vanish;
            }
        }
        p.s = (p.s + p.vs * dt).clamp(0.04, 0.96);
        p.t = (p.t + p.vt * dt).clamp(0.05, 0.95);
        Fate::Stay
    }

    fn inlet(chamber: Entity, st: &RotaryChamber, dcrank: f32, room: usize, rng: &mut Rng) -> Vec<RotaryGas> {
        let (Some(port), Stroke::Intake) = (st.intake_s, st.stroke) else { return Vec::new() };
        (0..inflow(dcrank * SPAWN_PER_RAD, room, rng))
            .map(|_| RotaryGas {
                chamber,
                s: (port + rng.signed() * 0.04).clamp(0.04, 0.96),
                t: 0.06,
                vs: rng.signed() * 0.3,
                vt: 0.4 + rng.next_f32() * 1.6,
                kind: GasKind::Fresh,
            })
            .collect()
    }
}
