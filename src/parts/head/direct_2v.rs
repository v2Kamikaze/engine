//! Cabeçote individual de 2 válvulas (uma de admissão e uma de escape) com as cames direto sobre
//! as válvulas, no referencial do próprio cilindro. Usado pelos motores em linha e em V.

use super::{HeadPart, Valvetrain};
use crate::ecs::*;
use hecs::{Entity, World};

#[derive(Clone, Copy, Debug)]
pub struct Direct2ValveHead {
    pub valvetrain: Valvetrain,
}

impl Direct2ValveHead {
    pub fn standard() -> Self {
        Self {
            valvetrain: Valvetrain::standard(),
        }
    }
}

impl HeadPart for Direct2ValveHead {
    fn spawn(&self, world: &mut World, cylinder: Entity, camshaft: Entity) -> Entity {
        let frame = *world.get::<&Frame>(cylinder).expect("cilindro sem Frame");
        let cover = Valvetrain::cover_half_width(world, cylinder);
        self.valvetrain
            .spawn(world, cylinder, camshaft, frame, false, cover)
    }
}
