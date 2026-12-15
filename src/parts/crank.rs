use crate::components::*;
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
    /// Fase de cada moente em graus. Um moente por entrada.
    pub pin_phases_deg: Vec<f64>,
    /// `Some` desenha um contrapeso; `None` deixa o eixo invisível.
    pub disc_radius: Option<f32>,
    /// Distância entre moentes consecutivos ao longo do eixo (vista isométrica).
    pub pin_spacing: f32,
    pub case: Option<CrankcaseSpec>,
}

pub struct Crank {
    pub shaft: Entity,
    pub pins: Vec<Entity>,
}

impl CrankSpec {
    pub fn spawn(&self, world: &mut World, pos: Vector2, rpm: f32) -> Crank {
        let shaft = world.spawn((Rotor { angle: 0.0 }, Spin { rpm }, Position(pos)));
        if let Some(radius) = self.disc_radius {
            world.insert_one(shaft, CrankDisc { radius }).unwrap();
        }
        if let Some(case) = &self.case {
            world.spawn((Crankcase { shaft, radius: case.radius, wall: case.wall },));
        }
        let n = self.pin_phases_deg.len();
        let pins = self
            .pin_phases_deg
            .iter()
            .enumerate()
            .map(|(i, deg)| {
                world.spawn((CrankPin {
                    shaft,
                    radius: self.throw_radius,
                    phase: deg.to_radians(),
                    z: (i as f32 - (n as f32 - 1.0) / 2.0) * self.pin_spacing,
                    pos: Vector2::zero(),
                    angle: 0.0,
                },))
            })
            .collect();
        Crank { shaft, pins }
    }
}
