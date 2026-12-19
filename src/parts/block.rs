use crate::ecs::*;
use hecs::{Entity, World};

/// Paredes do cilindro.
pub struct BlockSpec {
    pub wall: f32,
}

impl Default for BlockSpec {
    fn default() -> Self {
        Self { wall: 12.0 }
    }
}

impl BlockSpec {
    pub fn spawn(&self, world: &mut World, cylinder: Entity) -> Entity {
        world.spawn((Block {
            cylinder,
            wall: self.wall,
        },))
    }
}
