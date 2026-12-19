use crate::{
    assembly::{BuildContext, BuildError, Product, Station},
    parts::Geometry,
};

/// Parte de baixo: as câmaras dos cilindros, inclinadas e deslocadas segundo a planta.
pub struct CylindersStation {
    geometry: Geometry,
}

impl CylindersStation {
    pub fn new(geometry: Geometry) -> Self {
        Self { geometry }
    }
}

impl Station for CylindersStation {
    fn name(&self) -> &'static str {
        "cylinders"
    }

    fn needs(&self) -> &'static [Product] {
        &[Product::CrankPins]
    }

    fn provides(&self) -> &'static [Product] {
        &[Product::Cylinders]
    }

    fn run(&self, ctx: &mut BuildContext) -> Result<(), BuildError> {
        let pins = ctx.pins()?.to_vec();
        let mut cylinders = Vec::with_capacity(ctx.slots.len());
        for (i, slot) in ctx.slots.iter().enumerate() {
            let spec = self
                .geometry
                .cylinder(slot.angle_deg)
                .with_z_offset(slot.z_offset);
            cylinders.push(spec.spawn(
                ctx.world,
                ctx.origin,
                pins[i],
                ctx.cycle,
                ctx.plan.cycle_offsets_deg[i],
            ));
        }
        ctx.cylinders = cylinders;
        Ok(())
    }
}
