//! A faísca das velas: acende no instante da ignição de cada cilindro e apaga logo depois.

use crate::{ecs::*, ecu::ignition};
use hecs::{Entity, World};

/// Quanto tempo (s) a faísca leva para apagar. É tempo de tela, não de ciclo: na animação rápida os
/// `SPARK_WINDOW_DEG` graus passam em menos de um quadro e a faísca não se veria; assim ela dura alguns quadros.
pub const AFTERGLOW_S: f32 = 0.05;

/// Avança as faíscas em `dt` segundos: quem teve a fase da ignição cruzada desde o quadro anterior acende
/// (`glow` = 1); as outras apagam.
pub fn step(world: &mut World, dt: f32) {
    let plugs: Vec<(Entity, Entity)> = world.query::<(Entity, &SparkPlug)>().iter().map(|(e, p)| (e, p.cylinder)).collect();
    for (plug, cylinder) in plugs {
        let Ok((cycle, phase)) = world.get::<&Cylinder>(cylinder).map(|c| (c.cycle, c.phase)) else { continue };
        let Ok(mut p) = world.get::<&mut SparkPlug>(plug) else { continue };
        let fired = p.last_phase.is_some_and(|prev| ignition::fired_between(cycle, prev, phase));
        p.glow = if fired { 1.0 } else { (p.glow - dt / AFTERGLOW_S).max(0.0) };
        p.last_phase = Some(phase);
    }
}
