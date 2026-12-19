use crate::{
    assembly::{BuildContext, BuildError, Station},
    ecs::Turbocharger,
};

/// O turbo: uma peça só, desenhada ao lado do motor (a posição sai do tamanho do motor, na vista).
/// A linha acrescenta esta estação sozinha quando o motor tem turbo (`boost` maior que zero).
pub struct TurbochargerStation {
    scale: f32,
    gap: f32,
}

impl TurbochargerStation {
    /// `scale`: o diâmetro de referência (o do cilindro), que dá o tamanho do turbo; `gap`: a folga até o motor.
    pub fn new(scale: f32, gap: f32) -> Self {
        Self { scale, gap }
    }
}

impl Station for TurbochargerStation {
    fn name(&self) -> &'static str {
        "turbocharger"
    }

    fn run(&self, ctx: &mut BuildContext) -> Result<(), BuildError> {
        ctx.world.spawn((Turbocharger {
            scale: self.scale,
            gap: self.gap,
            angle: 0.0,
            speed_rpm: 0.0,
        },));
        Ok(())
    }
}
