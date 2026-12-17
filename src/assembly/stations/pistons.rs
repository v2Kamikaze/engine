use crate::{
    assembly::{BuildContext, BuildError, Product, Station},
    parts::PistonSpec,
};

/// Parte de baixo: pistão e biela de cada cilindro, ligados ao moente.
pub struct PistonsStation {
    piston: PistonSpec,
}

impl PistonsStation {
    pub fn new(piston: PistonSpec) -> Self {
        Self { piston }
    }
}

impl Station for PistonsStation {
    fn name(&self) -> &'static str {
        "pistons"
    }

    fn needs(&self) -> &'static [Product] {
        &[Product::Cylinders, Product::CrankPins]
    }

    fn run(&self, ctx: &mut BuildContext) -> Result<(), BuildError> {
        let cylinders = ctx.cylinders()?.to_vec();
        let pins = ctx.pins()?.to_vec();
        for (cylinder, pin) in cylinders.into_iter().zip(pins) {
            self.piston.spawn(ctx.world, cylinder, pin);
        }
        Ok(())
    }
}
