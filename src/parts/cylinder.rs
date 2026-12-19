use crate::{ecs::*, ecu::Cycle};
use hecs::{Entity, World};
use raylib::prelude::Vector2;

/// Geometria do cilindro (a "câmara"). Bloco, pistão e cabeçote se encaixam nele.
pub struct CylinderSpec {
    /// Inclinação do eixo em graus em relação à vertical (0 = para cima).
    pub angle_deg: f32,
    pub bore: f32,
    /// Altura do plano do cabeçote medida a partir do centro do virabrequim.
    pub deck_h: f32,
    /// Deslocamento ao longo do eixo do virabrequim em relação ao moente (vista isométrica).
    pub z_offset: f32,
}

impl CylinderSpec {
    /// `deck_h` = curso/2 + biela + folga no PMS.
    pub fn new(
        angle_deg: f32,
        bore: f32,
        throw_radius: f32,
        rod_length: f32,
        clearance: f32,
    ) -> Self {
        Self {
            angle_deg,
            bore,
            deck_h: throw_radius + rod_length + clearance,
            z_offset: 0.0,
        }
    }

    pub fn with_z_offset(mut self, z_offset: f32) -> Self {
        self.z_offset = z_offset;
        self
    }

    /// `cycle_offset_deg`: 0 ou uma volta inteira, definido pela regra de ignição (`firing/`).
    pub fn spawn(
        &self,
        world: &mut World,
        origin: Vector2,
        pin: Entity,
        cycle: Cycle,
        cycle_offset_deg: f64,
    ) -> Entity {
        let z = world.get::<&CrankPin>(pin).map(|p| p.z).unwrap_or(0.0) + self.z_offset;
        world.spawn((
            Frame::new(origin, self.angle_deg),
            Cylinder {
                pin,
                cycle,
                cycle_offset: cycle_offset_deg.to_radians() as f32,
                bore: self.bore,
                deck_h: self.deck_h,
                // sem pistão, a câmara fica como um pequeno volume junto ao cabeçote
                piston_h: self.deck_h - 18.0,
                z,
                phase: 0.0,
            },
        ))
    }
}
