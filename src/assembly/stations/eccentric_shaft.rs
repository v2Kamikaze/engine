use crate::{
    assembly::{BuildContext, BuildError, Product, Station},
    ecs::{Position, Rotor, Spin},
};
use raylib::prelude::Vector2;

/// Parte de baixo do rotativo: o eixo excêntrico (só o eixo que gira; as excêntricas ficam com
/// cada rotor, que sabe a sua fase). O motor é baixo, então o eixo sobe `rise` em relação à
/// origem que a janela deu (a origem é pensada para um virabrequim de motor de pistão).
pub struct EccentricShaftStation {
    rise: f32,
}

impl EccentricShaftStation {
    pub fn new(rise: f32) -> Self {
        Self { rise }
    }
}

impl Station for EccentricShaftStation {
    fn name(&self) -> &'static str {
        "eccentric shaft"
    }

    fn provides(&self) -> &'static [Product] {
        &[Product::Crankshaft]
    }

    fn run(&self, ctx: &mut BuildContext) -> Result<(), BuildError> {
        let pos = ctx.origin - Vector2::new(0.0, self.rise);
        ctx.crankshaft = Some(ctx.world.spawn((
            Rotor { angle: 0.0 },
            Spin { rpm: ctx.rpm },
            Position(pos),
        )));
        Ok(())
    }
}
