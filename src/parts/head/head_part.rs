use hecs::{Entity, World};

/// Um cabeçote que a estação de cabeçotes sabe montar sobre um cilindro, com um comando de válvulas.
pub trait HeadPart {
    fn spawn(&self, world: &mut World, cylinder: Entity, camshaft: Entity) -> Entity;
}
