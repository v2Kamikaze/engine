use crate::{
    assembly::{BuildContext, BuildError, Product, Station},
    parts::CrankSpec,
};
use std::collections::HashMap;

/// Parte de baixo: o virabrequim com os moentes. Cilindros com a mesma manivela e a mesma fase
/// dividem o moente; fases diferentes (moente dividido) geram moentes separados.
pub struct CrankshaftStation {
    crank: CrankSpec,
}

impl CrankshaftStation {
    pub fn new(crank: CrankSpec) -> Self {
        Self { crank }
    }
}

impl Station for CrankshaftStation {
    fn name(&self) -> &'static str {
        "crankshaft"
    }

    fn provides(&self) -> &'static [Product] {
        &[Product::Crankshaft, Product::CrankPins]
    }

    fn run(&self, ctx: &mut BuildContext) -> Result<(), BuildError> {
        let shaft = self.crank.spawn_shaft(ctx.world, ctx.origin, ctx.rpm);
        let pin_count = ctx.pin_count();
        let mut made: HashMap<(usize, i64), hecs::Entity> = HashMap::new();
        let mut pins = Vec::with_capacity(ctx.slots.len());
        for (i, slot) in ctx.slots.iter().enumerate() {
            let phase = ctx.plan.cylinder_phases_deg[i];
            let key = (slot.pin, (phase * 1000.0).round() as i64);
            let pin = *made.entry(key).or_insert_with(|| {
                self.crank
                    .spawn_pin(ctx.world, shaft, slot.pin, pin_count, phase)
            });
            pins.push(pin);
        }
        ctx.crankshaft = Some(shaft);
        ctx.pins = pins;
        Ok(())
    }
}
