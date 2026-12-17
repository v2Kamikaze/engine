use super::{BuildContext, BuildError};

/// O que uma estação entrega para as seguintes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Product {
    /// O eixo do virabrequim.
    Crankshaft,
    /// Os moentes, um por cilindro.
    CrankPins,
    /// As câmaras (entidades `Cylinder`).
    Cylinders,
    /// Os rotores do motor rotativo, com as câmaras.
    Rotors,
}

/// Uma estação da linha: cria um tipo de peça para todos os cilindros (ou para o motor todo).
pub trait Station {
    fn name(&self) -> &'static str;
    /// O que precisa estar montado antes desta estação.
    fn needs(&self) -> &'static [Product] {
        &[]
    }
    /// O que esta estação passa a ter montado.
    fn provides(&self) -> &'static [Product] {
        &[]
    }
    fn run(&self, ctx: &mut BuildContext) -> Result<(), BuildError>;
}
