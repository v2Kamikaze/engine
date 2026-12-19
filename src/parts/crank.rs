use crate::ecs::*;
use hecs::{Entity, World};
use raylib::prelude::Vector2;

/// Carcaça (cárter) em volta do virabrequim. Só visual por enquanto.
pub struct CrankcaseSpec {
    pub radius: f32,
    pub wall: f32,
}

/// Virabrequim: um eixo e um ou mais moentes (um por manivela).
pub struct CrankSpec {
    pub throw_radius: f32,
    /// `Some` desenha um contrapeso; `None` deixa o eixo invisível.
    pub disc_radius: Option<f32>,
    /// Distância entre moentes consecutivos ao longo do eixo (vista isométrica).
    pub pin_spacing: f32,
    pub case: Option<CrankcaseSpec>,
}

impl CrankSpec {
    /// Cria o eixo (com contrapesos e cárter, se houver). Os moentes vêm de `spawn_pin`, já com as
    /// fases da regra de ignição.
    pub fn spawn_shaft(&self, world: &mut World, pos: Vector2, rpm: f32) -> Entity {
        let shaft = world.spawn((Rotor { angle: 0.0 }, Spin { rpm }, Position(pos)));
        if let Some(radius) = self.disc_radius {
            world.insert_one(shaft, CrankDisc { radius }).unwrap();
        }
        if let Some(case) = &self.case {
            world.spawn((Crankcase {
                shaft,
                radius: case.radius,
                wall: case.wall,
            },));
        }
        shaft
    }

    /// Moente na manivela `throw` (posição ao longo do eixo, entre `pin_count`), com a fase dada.
    pub fn spawn_pin(
        &self,
        world: &mut World,
        shaft: Entity,
        throw: usize,
        pin_count: usize,
        phase_deg: f64,
    ) -> Entity {
        let z = (throw as f32 - (pin_count as f32 - 1.0) / 2.0) * self.pin_spacing;
        world.spawn((CrankPin {
            shaft,
            radius: self.throw_radius,
            phase: phase_deg.to_radians(),
            z,
            pos: Vector2::zero(),
            angle: 0.0,
        },))
    }
}
