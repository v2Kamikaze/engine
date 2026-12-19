//! A faísca das velas: acende no instante da ignição de cada cilindro e apaga logo depois.

use crate::{
    ecs::*,
    ecu::{Cycle, ignition},
};
use hecs::{Entity, World};

/// Quanto tempo (s) a faísca leva para apagar. É tempo de tela, não de ciclo: na animação rápida os
/// `SPARK_WINDOW_DEG` graus passam em menos de um quadro e a faísca não se veria; assim ela dura alguns quadros.
pub const AFTERGLOW_S: f32 = 0.05;

/// Avança as faíscas em `dt` segundos: quem teve a fase da ignição cruzada desde o quadro anterior acende
/// (`glow` = 1); as outras apagam.
pub fn step(world: &mut World, dt: f32) {
    let plugs: Vec<(Entity, Entity)> = world
        .query::<(Entity, &SparkPlug)>()
        .iter()
        .map(|(e, p)| (e, p.cylinder))
        .collect();
    for (plug, cylinder) in plugs {
        let Ok((cycle, phase)) = world.get::<&Cylinder>(cylinder).map(|c| (c.cycle, c.phase))
        else {
            continue;
        };
        let Ok(mut p) = world.get::<&mut SparkPlug>(plug) else {
            continue;
        };
        let fired = p
            .last_phase
            .is_some_and(|prev| ignition::fired_between(cycle, prev, phase));
        p.glow = next_glow(p.glow, fired, dt);
        p.last_phase = Some(phase);
    }
    step_rotary(world, dt);
}

/// As velas do rotativo: faíscam quando qualquer câmara do rotor delas cruza a fase da ignição.
fn step_rotary(world: &mut World, dt: f32) {
    let chambers: Vec<(Entity, usize, Cycle, f32)> = world
        .query::<&Chamber>()
        .iter()
        .map(|c| (c.rotor, c.face, c.cycle, c.phase))
        .collect();
    for plug in world.query_mut::<&mut RotorPlug>() {
        let mut fired = false;
        for &(_, face, cycle, phase) in chambers.iter().filter(|c| c.0 == plug.rotor) {
            fired |= plug.last_phases[face]
                .is_some_and(|prev| ignition::fired_between(cycle, prev, phase));
            plug.last_phases[face] = Some(phase);
        }
        plug.glow = next_glow(plug.glow, fired, dt);
    }
}

/// 1 no instante da ignição; senão apaga com o tempo.
fn next_glow(glow: f32, fired: bool, dt: f32) -> f32 {
    if fired {
        1.0
    } else {
        (glow - dt / AFTERGLOW_S).max(0.0)
    }
}
