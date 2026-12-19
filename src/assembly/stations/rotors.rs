use crate::{
    assembly::{BuildContext, BuildError, Product, Station},
    ecs::{Chamber, RotorPlug, RotorShape, WankelRotor},
};
use raylib::prelude::Vector2;

/// Os rotores e suas câmaras. Cada rotor é um moente da planta (`slot.pin`); cada câmara é uma
/// posição da planta, e a volta do ciclo dela (`cycle_offsets_deg`) diz qual face do rotor ela é.
pub struct RotorsStation {
    shape: RotorShape,
    /// Distância entre rotores ao longo do eixo.
    spacing: f32,
}

impl RotorsStation {
    pub fn new(shape: RotorShape, spacing: f32) -> Self {
        Self { shape, spacing }
    }
}

impl Station for RotorsStation {
    fn name(&self) -> &'static str {
        "rotors"
    }

    fn needs(&self) -> &'static [Product] {
        &[Product::Crankshaft]
    }

    fn provides(&self) -> &'static [Product] {
        &[Product::Rotors]
    }

    fn run(&self, ctx: &mut BuildContext) -> Result<(), BuildError> {
        let shaft = ctx.crankshaft()?;
        let count = ctx.pin_count();
        let mut rotors = Vec::with_capacity(count);
        for r in 0..count {
            // a fase da excêntrica é a do plano de ignição dos cilindros deste rotor
            let first = ctx
                .slots
                .iter()
                .position(|s| s.pin == r)
                .ok_or_else(|| BuildError::InvalidParam(format!("rotor {r} has no chamber")))?;
            let z = (r as f32 - (count as f32 - 1.0) / 2.0) * self.spacing;
            rotors.push(ctx.world.spawn((WankelRotor {
                shaft,
                shape: self.shape,
                z,
                phase: ctx.plan.cylinder_phases_deg[first].to_radians(),
                center: Vector2::zero(),
                angle: 0.0,
            },)));
        }
        // duas velas por rotor, nos ângulos da carcaça
        for &rotor in &rotors {
            for deg in self.shape.ports.plug_degs {
                ctx.world.spawn((RotorPlug {
                    rotor,
                    deg,
                    glow: 0.0,
                    last_phases: [None; 3],
                },));
            }
        }
        for (i, slot) in ctx.slots.iter().enumerate() {
            // `t` voltas de deslocamento: a face é `(t + 1) mod 3` (ver `GEOMETRY_OFFSET_DEG`)
            let turn = (ctx.plan.cycle_offsets_deg[i] / 360.0).round() as usize;
            ctx.world.spawn((Chamber {
                rotor: rotors[slot.pin],
                face: (turn + 1) % 3,
                cycle: ctx.cycle,
                cycle_offset: ctx.plan.cycle_offsets_deg[i].to_radians() as f32,
                phase: 0.0,
            },));
        }
        Ok(())
    }
}
