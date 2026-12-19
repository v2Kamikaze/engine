use crate::ecs::{Engine, PartOf, Particle};
use hecs::{Entity, World};
use std::collections::HashSet;

/// Remove um motor: a raiz, todas as peças (`PartOf`) e as partículas de gás dos cilindros dele.
pub fn despawn_engine(world: &mut World, engine: Entity) {
    let parts: HashSet<Entity> = world
        .query::<(Entity, &PartOf)>()
        .iter()
        .filter(|(_, p)| p.0 == engine)
        .map(|(e, _)| e)
        .collect();
    let gas: Vec<Entity> = world
        .query::<(Entity, &Particle)>()
        .iter()
        .filter(|(_, p)| parts.contains(&p.cylinder))
        .map(|(e, _)| e)
        .collect();
    for e in parts.into_iter().chain(gas) {
        let _ = world.despawn(e);
    }
    if world.get::<&Engine>(engine).is_ok() {
        let _ = world.despawn(engine);
    }
}
