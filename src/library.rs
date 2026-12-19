//! Linhas de montagem já construídas. A busca da ignição pode levar uma fração de segundo nos
//! motores grandes, então cada configuração é construída uma vez e guardada.

use crate::assembly::{AssemblyLine, EngineConfig, Registry};
use std::collections::HashMap;
use std::rc::Rc;

pub struct Library {
    registry: Registry,
    cache: HashMap<EngineConfig, Rc<AssemblyLine>>,
}

impl Library {
    pub fn new(registry: Registry) -> Self {
        Self {
            registry,
            cache: HashMap::new(),
        }
    }

    pub fn registry(&self) -> &Registry {
        &self.registry
    }

    /// Constrói (ou reaproveita) a linha de `config`. As configurações que a interface oferece
    /// respeitam as regras do motor; uma inválida seria erro de programação.
    pub fn get(&mut self, config: &EngineConfig) -> Rc<AssemblyLine> {
        if let Some(line) = self.cache.get(config) {
            return line.clone();
        }
        let line = Rc::new(
            self.registry
                .build(config)
                .expect("a interface só oferece valores válidos"),
        );
        self.cache.insert(config.clone(), line.clone());
        line
    }
}
