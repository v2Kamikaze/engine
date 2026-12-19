//! O cabeçote **compartilhado** do VR/W: um só para as duas colunas de um bloco. As cames ficam no
//! referencial do bloco (não no do cilindro) e um balancim liga cada came à válvula da sua coluna.
//! Por isso ele não serve a um motor em linha, e o em linha não serve ao VR/W.

use crate::{
    ecs::Frame,
    parts::{HeadPart, Valvetrain},
};
use hecs::{Entity, World};

#[derive(Clone, Copy, Debug)]
pub struct SharedVrHead {
    pub valvetrain: Valvetrain,
    /// Inclinação do centro do bloco, em graus da vertical.
    pub block_angle_deg: f32,
}

impl SharedVrHead {
    pub fn standard(block_angle_deg: f32) -> Self {
        Self {
            valvetrain: Valvetrain::standard(),
            block_angle_deg,
        }
    }
}

impl HeadPart for SharedVrHead {
    fn spawn(&self, world: &mut World, cylinder: Entity, camshaft: Entity) -> Entity {
        let (cyl_frame, deck_h) = {
            let frame = *world.get::<&Frame>(cylinder).expect("cilindro sem Frame");
            let deck = world
                .get::<&crate::ecs::Cylinder>(cylinder)
                .expect("cilindro inexistente")
                .deck_h;
            (frame, deck)
        };
        let block_frame = Frame::new(cyl_frame.origin, self.block_angle_deg);
        // quanto a coluna se afasta do centro do bloco na altura do cabeçote
        let tilt = (cyl_frame.axis_angle() - block_frame.axis_angle()).sin() as f32;
        let cover = Valvetrain::cover_half_width(world, cylinder) + deck_h * tilt.abs();
        self.valvetrain
            .spawn(world, cylinder, camshaft, block_frame, true, cover)
    }
}
