/// O que o cálculo precisa saber da geometria.
pub struct FiringGeometry<'a> {
    /// Ângulo do eixo de cada cilindro, em graus (como `Frame::axis_angle`).
    pub axes_deg: &'a [f64],
    /// Moente de cada cilindro.
    pub pins: &'a [usize],
    /// Duração do ciclo e fase em que ocorre a ignição.
    pub period_deg: f64,
    pub fire_phase_deg: f64,
}
