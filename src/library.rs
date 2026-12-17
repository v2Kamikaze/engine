//! Motores já montados e com a ignição calculada. A busca da ignição pode levar uma fração de
//! segundo nos motores grandes, então cada configuração é calculada uma vez e guardada.

use crate::assembly::EngineSpec;
use crate::firing::FiringPlan;
use crate::layouts::Layout;
use std::collections::HashMap;
use std::rc::Rc;

/// Um motor pronto para ser criado no mundo, com o plano de ignição.
pub struct Loaded {
    pub spec: EngineSpec,
    pub plan: FiringPlan,
}

#[derive(Default)]
pub struct Library {
    cache: HashMap<Layout, Rc<Loaded>>,
}

impl Library {
    /// Monta (ou reaproveita) o motor de `layout`. Os `Layout` que a interface oferece respeitam
    /// os limites do contexto; um inválido seria erro de programação.
    pub fn get(&mut self, layout: Layout) -> Rc<Loaded> {
        self.cache
            .entry(layout)
            .or_insert_with(|| {
                let spec = layout.spec().expect("a interface só oferece contagens válidas");
                let plan = spec.firing_plan();
                Rc::new(Loaded { spec, plan })
            })
            .clone()
    }
}
