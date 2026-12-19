use crate::{
    assembly::{BuildContext, BuildError, Product, Station},
    parts::{HeadPart, spawn_camshaft},
};
use hecs::Entity;
use std::collections::HashMap;

/// Parte de cima: um cabeçote sobre cada cilindro e um comando de válvulas por bancada. O cabeçote
/// é entregue pelo motor (`HeadPart`): o do em linha não é o do VR/W.
pub struct HeadStation {
    make: Box<dyn Fn(usize) -> Box<dyn HeadPart>>,
}

impl HeadStation {
    /// O mesmo cabeçote em todas as bancadas.
    pub fn new<H: HeadPart + Clone + 'static>(head: H) -> Self {
        Self {
            make: Box::new(move |_| Box::new(head.clone())),
        }
    }

    /// Um cabeçote por bancada (ex.: cada bloco do W inclinado como o seu bloco).
    pub fn per_bank<H: HeadPart + 'static>(make: impl Fn(usize) -> H + 'static) -> Self {
        Self {
            make: Box::new(move |bank| Box::new(make(bank))),
        }
    }
}

impl Station for HeadStation {
    fn name(&self) -> &'static str {
        "heads"
    }

    fn needs(&self) -> &'static [Product] {
        &[Product::Crankshaft, Product::CrankPins, Product::Cylinders]
    }

    fn run(&self, ctx: &mut BuildContext) -> Result<(), BuildError> {
        let shaft = ctx.crankshaft()?;
        let cylinders = ctx.cylinders()?.to_vec();
        let ratio = ctx.cycle.cam_ratio();
        let mut camshafts: HashMap<usize, Entity> = HashMap::new();
        for (cylinder, slot) in cylinders.into_iter().zip(ctx.slots) {
            let cam = *camshafts
                .entry(slot.bank)
                .or_insert_with(|| spawn_camshaft(ctx.world, shaft, ratio));
            (self.make)(slot.bank).spawn(ctx.world, cylinder, cam);
        }
        Ok(())
    }
}
