use crate::ecs::*;
use hecs::{Entity, World};

/// Pistão com biela. O pistão é posicionado pelo mecanismo biela-manivela.
pub struct PistonSpec {
    pub rod_length: f32,
}

impl PistonSpec {
    pub fn spawn(&self, world: &mut World, cylinder: Entity, pin: Entity) -> (Entity, Entity) {
        let piston = world.spawn((Piston {
            cylinder,
            height: 0.0,
        },));
        let rod = world.spawn((ConRod {
            piston,
            pin,
            length: self.rod_length,
        },));
        (piston, rod)
    }
}
