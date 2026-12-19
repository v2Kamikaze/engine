/// Onde fica um cilindro do motor (dado puro, antes de existir qualquer entidade).
///
/// O mesmo `Vec<CylinderSlot>` alimenta a regra de ignição e as estações: é a "planta" do motor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CylinderSlot {
    /// Manivela do virabrequim (posição ao longo do eixo) em que o cilindro trabalha.
    pub pin: usize,
    /// Cilindros com o mesmo número de bancada dividem o comando de válvulas.
    pub bank: usize,
    /// Inclinação do eixo do cilindro em graus em relação à vertical.
    pub angle_deg: f32,
    /// Deslocamento ao longo do eixo do virabrequim em relação à manivela (vista isométrica).
    pub z_offset: f32,
}

impl CylinderSlot {
    pub fn new(pin: usize, bank: usize, angle_deg: f32) -> Self {
        Self {
            pin,
            bank,
            angle_deg,
            z_offset: 0.0,
        }
    }

    pub fn with_z_offset(mut self, z_offset: f32) -> Self {
        self.z_offset = z_offset;
        self
    }
}
