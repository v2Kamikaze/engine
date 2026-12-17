use super::{AssemblyLine, BuildError};
use std::collections::BTreeMap;

/// Um parâmetro numérico configurável de um motor (inteiro, em `unit`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamSpec {
    pub key: &'static str,
    /// Rótulo para a interface (só ASCII: a fonte padrão não tem acentos).
    pub label: &'static str,
    pub unit: &'static str,
    pub min: i32,
    pub max: i32,
    pub step: i32,
    pub default: i32,
}

impl ParamSpec {
    pub fn contains(&self, value: i32) -> bool {
        (self.min..=self.max).contains(&value) && (value - self.min) % self.step == 0
    }

    /// Valida `value` e devolve a regra na mensagem de erro.
    pub fn check(&self, design: &str, value: i32) -> Result<(), BuildError> {
        if self.contains(value) {
            return Ok(());
        }
        Err(BuildError::InvalidParam(format!("{design}: {} accepts {} (got {value})", self.label, self.rule())))
    }

    /// A regra em texto: `de 2 a 12, de 2 em 2`.
    pub fn rule(&self) -> String {
        if self.step == 1 { format!("{} to {}", self.min, self.max) } else { format!("{} to {}, step {}", self.min, self.max, self.step) }
    }

    /// Valor no passo seguinte, subindo ou descendo; `None` no limite.
    pub fn next(&self, value: i32, up: bool) -> Option<i32> {
        let v = if up { value.checked_add(self.step)? } else { value.checked_sub(self.step)? };
        self.contains(v).then_some(v)
    }
}

/// Valores dos parâmetros de um motor, por chave. Comparável e usável como chave de cache.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Params(BTreeMap<&'static str, i32>);

impl Params {
    /// Todos os parâmetros no valor padrão.
    pub fn defaults(specs: &[ParamSpec]) -> Self {
        Self(specs.iter().map(|s| (s.key, s.default)).collect())
    }

    /// Valor de `key`. Chave que o motor não declarou é erro de programação.
    pub fn get(&self, key: &str) -> i32 {
        *self.0.get(key).unwrap_or_else(|| panic!("undeclared parameter: {key}"))
    }

    pub fn set(&mut self, key: &'static str, value: i32) {
        self.0.insert(key, value);
    }
}

/// Um tipo de motor. Declara os parâmetros e sabe montar a própria linha de montagem.
pub trait EngineDesign {
    /// Identificador estável (usado no registro e na linha de comando).
    fn id(&self) -> &'static str;
    /// Rótulo curto da interface (só ASCII).
    fn label(&self) -> &'static str;
    /// Uma ou duas frases do que o motor modela (só ASCII).
    fn describe(&self) -> &'static str;
    /// Parâmetros configuráveis, na ordem em que a interface os mostra.
    fn params(&self) -> Vec<ParamSpec>;
    /// Monta a linha para esses valores, validando-os contra as regras do motor.
    fn build(&self, params: &Params) -> Result<AssemblyLine, BuildError>;
}

/// Um motor escolhido: o design e os valores dos parâmetros.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct EngineConfig {
    pub design: &'static str,
    pub params: Params,
}
