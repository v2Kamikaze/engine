//! Gás dos cilindros: entra pela válvula de admissão e sai pela de escape. As regras comuns estão em
//! `gas`; aqui só o que é da forma do cilindro (`x` ao longo do furo, `r` do pistão ao cabeçote).

use super::{
    gas::{ChamberSpace, Fate, Gas, damping, inflow},
    rng::Rng,
};
use crate::{
    ecs::*,
    ecu::{
        Stroke,
        ignition::{IGNITION_DELAY_DEG, SPARK_WINDOW_DEG},
    },
};
use hecs::{Entity, World};
use std::collections::HashMap;

impl Gas for Particle {
    fn chamber(&self) -> Entity {
        self.cylinder
    }
    fn kind(&self) -> GasKind {
        self.kind
    }
    fn set_kind(&mut self, kind: GasKind) {
        self.kind = kind;
    }
}

/// Os cilindros como espaço do gás.
pub struct PistonSpace;

/// Até onde a frente de chama chega depois de `SPARK_WINDOW_DEG` de crescimento: cobre a câmara toda (furo de ~78 e a altura
/// no fim da expansão), então ao fim dele todo o gás fresco já queimou.
const FLAME_REACH: f32 = 110.0;

pub struct PistonChamber {
    bore: f32,
    deck: f32,
    piston_h: f32,
    stroke: Stroke,
    intake: Option<(f32, f32)>,  // (x, lift)
    exhaust: Option<(f32, f32)>, // (x, lift)
    /// A frente de chama: (x e altura da vela, raio atingido). Sem vela, queima tudo de uma vez.
    flame: Option<(f32, f32, f32)>,
}

impl PistonChamber {
    /// O gás de altura `h` e posição `x` já foi tocado pela frente de chama?
    fn burned(&self, x: f32, r: f32) -> bool {
        let Some((px, ph, radius)) = self.flame else {
            return true;
        };
        let h = self.piston_h + r * (self.deck - self.piston_h).max(12.0);
        ((x - px).powi(2) + (h - ph).powi(2)).sqrt() <= radius
    }
}

impl ChamberSpace for PistonSpace {
    type Gas = Particle;
    type Chamber = PistonChamber;
    const CAPACITY: usize = 600;

    fn chambers(world: &World) -> HashMap<Entity, PistonChamber> {
        let mut chambers: HashMap<Entity, PistonChamber> = world
            .query::<(Entity, &Cylinder)>()
            .iter()
            .map(|(e, c)| {
                (
                    e,
                    PistonChamber {
                        bore: c.bore,
                        deck: c.deck_h,
                        piston_h: c.piston_h,
                        stroke: c.cycle.stroke(c.phase),
                        intake: None,
                        exhaust: None,
                        flame: None,
                    },
                )
            })
            .collect();
        // a chama nasce na ponta da vela, na fase da ignição, e cresce até cobrir a câmara no fim da janela
        for plug in world.query::<&SparkPlug>().iter() {
            let (Some(ch), Ok(c)) = (
                chambers.get_mut(&plug.cylinder),
                world.get::<&Cylinder>(plug.cylinder),
            ) else {
                continue;
            };
            // a centelha salta na fase de ignição; a chama só começa `IGNITION_DELAY_DEG` depois (raio negativo:
            // ainda nada queima) e então cresce durante `SPARK_WINDOW_DEG`
            let since = c.phase.to_degrees() - c.cycle.fire_phase_deg() as f32 - IGNITION_DELAY_DEG;
            let radius = match since {
                s if s < 0.0 => -1.0,
                s if s >= SPARK_WINDOW_DEG => f32::INFINITY,
                s => s / SPARK_WINDOW_DEG * FLAME_REACH,
            };
            ch.flame = Some((plug.x, plug.gap_height(c.deck_h), radius));
        }
        for (v,) in world.query::<(&Valve,)>().iter() {
            if let Some(ch) = chambers.get_mut(&v.cylinder) {
                match v.kind {
                    ValveKind::Intake => ch.intake = Some((v.x, v.lift)),
                    ValveKind::Exhaust => ch.exhaust = Some((v.x, v.lift)),
                }
            }
        }
        chambers
    }

    fn stroke(chamber: &PistonChamber) -> Stroke {
        chamber.stroke
    }

    fn flame_reaches(ch: &PistonChamber, p: &Particle) -> bool {
        ch.burned(p.x, p.r)
    }

    fn advance(ch: &PistonChamber, p: &mut Particle, dt: f32, dcrank: f32, rng: &mut Rng) -> Fate {
        // agitação térmica (mais forte queimando)
        let heat = if p.kind == GasKind::Burning {
            420.0
        } else {
            170.0
        };
        let chamber_h = (ch.deck - ch.piston_h).max(12.0);
        let h = ch.piston_h + p.r * chamber_h;
        p.vx += rng.signed() * heat * dt;
        p.vh += rng.signed() * heat * dt;
        let damp = damping(dt);
        p.vx *= damp;
        p.vh *= damp;
        // escape aberto: o gás é puxado para a válvula
        if let Some((ex, lift)) = ch.exhaust.filter(|&(_, lift)| lift > 0.5) {
            let (dx, dh) = (ex - p.x, ch.deck - h);
            let dist = (dx * dx + dh * dh).sqrt().max(1.0);
            p.vx += dx / dist * 700.0 * dt;
            p.vh += dh / dist * 700.0 * dt;
            if dist < 9.0 || rng.next_f32() < (lift * dcrank * 0.35).min(1.0) {
                return Fate::Vanish;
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
        Fate::Stay
    }

    fn inlet(
        cylinder: Entity,
        ch: &PistonChamber,
        dcrank: f32,
        room: usize,
        rng: &mut Rng,
    ) -> Vec<Particle> {
        let Some((vx, lift)) = ch.intake else {
            return Vec::new();
        };
        if lift < 0.3 {
            return Vec::new();
        }
        let n = inflow(lift * dcrank * 34.0, room, rng);
        (0..n)
            .map(|_| Particle {
                cylinder,
                x: vx + rng.signed() * 9.0,
                r: 0.97,
                vx: rng.signed() * 40.0,
                vh: -60.0 - rng.next_f32() * 340.0,
                kind: GasKind::Fresh,
            })
            .collect()
    }
}
