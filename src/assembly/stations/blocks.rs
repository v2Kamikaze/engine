use crate::{
    assembly::{BuildContext, BuildError, Product, Station},
    parts::BlockSpec,
};

/// Parte de baixo: as paredes do bloco em volta de cada cilindro.
pub struct BlocksStation {
    block: BlockSpec,
}

impl BlocksStation {
    pub fn new(block: BlockSpec) -> Self {
        Self { block }
    }
}

impl Station for BlocksStation {
    fn name(&self) -> &'static str {
        "block"
    }

    fn needs(&self) -> &'static [Product] {
        &[Product::Cylinders]
    }

    fn run(&self, ctx: &mut BuildContext) -> Result<(), BuildError> {
        for cylinder in ctx.cylinders()?.to_vec() {
            self.block.spawn(ctx.world, cylinder);
        }
        Ok(())
    }
}
