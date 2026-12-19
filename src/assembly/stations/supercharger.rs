use crate::{
    assembly::{BuildContext, BuildError, Station},
    ecs::Supercharger,
};

/// O supercharger: uma peça só, desenhada do lado oposto ao do turbo. A linha acrescenta esta estação
/// sozinha quando o motor tem supercharger.
pub struct SuperchargerStation {
    scale: f32,
    gap: f32,
}

impl SuperchargerStation {
    /// `scale`: o diâmetro de referência (o do cilindro); `gap`: a folga até o motor.
    pub fn new(scale: f32, gap: f32) -> Self {
        Self { scale, gap }
    }
}

impl Station for SuperchargerStation {
    fn name(&self) -> &'static str {
        "supercharger"
    }

    fn run(&self, ctx: &mut BuildContext) -> Result<(), BuildError> {
        ctx.world.spawn((Supercharger {
            scale: self.scale,
            gap: self.gap,
            angle: 0.0,
            speed_rpm: 0.0,
        },));
        Ok(())
    }
}
