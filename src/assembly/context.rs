use super::{BuildError, CylinderSlot, Product};
use crate::{ecu::Cycle, ecu::firing::FiringPlan};
use hecs::{Entity, World};
use raylib::prelude::Vector2;

/// O que as estações compartilham durante uma montagem: o mundo, o motor sendo montado, a
/// planta dos cilindros, o plano de ignição e as peças já entregues por estações anteriores.
pub struct BuildContext<'a> {
    pub world: &'a mut World,
    /// Entidade raiz do motor.
    pub engine: Entity,
    /// Posição do eixo do virabrequim.
    pub origin: Vector2,
    pub rpm: f32,
    pub cycle: Cycle,
    pub slots: &'a [CylinderSlot],
    pub plan: &'a FiringPlan,
    pub(super) crankshaft: Option<Entity>,
    pub(super) pins: Vec<Entity>,
    pub(super) cylinders: Vec<Entity>,
}

impl<'a> BuildContext<'a> {
    pub(super) fn new(
        world: &'a mut World,
        engine: Entity,
        origin: Vector2,
        rpm: f32,
        cycle: Cycle,
        slots: &'a [CylinderSlot],
        plan: &'a FiringPlan,
    ) -> Self {
        Self {
            world,
            engine,
            origin,
            rpm,
            cycle,
            slots,
            plan,
            crankshaft: None,
            pins: Vec::new(),
            cylinders: Vec::new(),
        }
    }

    /// Quantas manivelas o virabrequim precisa (uma para cada `pin` usado pela planta).
    pub fn pin_count(&self) -> usize {
        self.slots.iter().map(|s| s.pin + 1).max().unwrap_or(0)
    }

    /// Eixo do virabrequim, se já montado.
    pub fn crankshaft(&self) -> Result<Entity, BuildError> {
        self.crankshaft.ok_or(BuildError::MissingProduct {
            station: "?",
            product: Product::Crankshaft,
        })
    }

    /// Moente de cada cilindro (na ordem de `slots`), se já montados.
    pub fn pins(&self) -> Result<&[Entity], BuildError> {
        if self.pins.is_empty() {
            Err(BuildError::MissingProduct {
                station: "?",
                product: Product::CrankPins,
            })
        } else {
            Ok(&self.pins)
        }
    }

    /// Cilindros (na ordem de `slots`), se já montados.
    pub fn cylinders(&self) -> Result<&[Entity], BuildError> {
        if self.cylinders.is_empty() {
            Err(BuildError::MissingProduct {
                station: "?",
                product: Product::Cylinders,
            })
        } else {
            Ok(&self.cylinders)
        }
    }
}
