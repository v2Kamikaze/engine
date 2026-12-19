use super::{AssemblyLine, BuildError, EngineConfig, EngineDesign, Params};

/// Os tipos de motor disponíveis. A interface lista e configura motores por aqui, sem conhecer
/// nenhum deles.
#[derive(Default)]
pub struct Registry {
    designs: Vec<Box<dyn EngineDesign>>,
}

impl Registry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registra um motor novo.
    pub fn with(mut self, design: impl EngineDesign + 'static) -> Self {
        self.designs.push(Box::new(design));
        self
    }

    pub fn designs(&self) -> &[Box<dyn EngineDesign>] {
        &self.designs
    }

    pub fn get(&self, id: &str) -> Result<&dyn EngineDesign, BuildError> {
        self.designs
            .iter()
            .find(|d| d.id() == id)
            .map(|d| d.as_ref())
            .ok_or_else(|| BuildError::UnknownDesign(id.to_string()))
    }

    /// O design com os parâmetros no padrão.
    pub fn default_config(&self, id: &str) -> Result<EngineConfig, BuildError> {
        let design = self.get(id)?;
        Ok(EngineConfig {
            design: design.id(),
            params: Params::defaults(&design.params()),
        })
    }

    pub fn build(&self, config: &EngineConfig) -> Result<AssemblyLine, BuildError> {
        self.get(config.design)?.build(&config.params)
    }
}
