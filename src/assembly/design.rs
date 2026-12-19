use super::{AssemblyLine, BuildError};
use std::collections::BTreeMap;

/// Os valores que um parâmetro aceita.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Domain {
    /// Faixa com passo (diâmetro e curso, por exemplo).
    Range { min: i32, max: i32, step: i32 },
    /// Só estes valores, em ordem crescente (os motores que existiram: 1, 3, 4, 5 e 6 cilindros...).
    Values(&'static [i32]),
}

/// Um parâmetro numérico configurável de um motor (inteiro, em `unit`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamSpec {
    pub key: &'static str,
    /// Rótulo para a interface (só ASCII: a fonte padrão não tem acentos).
    pub label: &'static str,
    pub unit: &'static str,
    pub domain: Domain,
    pub default: i32,
    /// Os valores são inteiros; `scale` os divide para mostrar (10 = uma casa decimal: 105 mostra 10.5).
    pub scale: i32,
}

impl ParamSpec {
    /// O valor na unidade real (`105` com `scale` 10 é `10.5`).
    pub fn real(&self, value: i32) -> f32 {
        value as f32 / self.scale as f32
    }

    /// O valor como aparece na interface.
    pub fn text(&self, value: i32) -> String {
        match self.scale {
            1 => value.to_string(),
            s => format!(
                "{:.*}",
                (s as f32).log10().round() as usize,
                value as f32 / s as f32
            ),
        }
    }

    /// Todos os valores aceitos, em ordem crescente.
    pub fn values(&self) -> Vec<i32> {
        match self.domain {
            Domain::Range { min, max, step } => (min..=max).step_by(step as usize).collect(),
            Domain::Values(values) => values.to_vec(),
        }
    }

    pub fn contains(&self, value: i32) -> bool {
        match self.domain {
            Domain::Range { min, max, step } => {
                (min..=max).contains(&value) && (value - min) % step == 0
            }
            Domain::Values(values) => values.contains(&value),
        }
    }

    /// Valida `value` e devolve a regra na mensagem de erro.
    pub fn check(&self, design: &str, value: i32) -> Result<(), BuildError> {
        if self.contains(value) {
            return Ok(());
        }
        Err(BuildError::InvalidParam(format!(
            "{design}: {} accepts {} (got {})",
            self.label,
            self.rule(),
            self.text(value)
        )))
    }

    /// A regra em texto: `4 to 16, step 2` ou `5, 6`.
    pub fn rule(&self) -> String {
        match self.domain {
            Domain::Range { min, max, step: 1 } => {
                format!("{} to {}", self.text(min), self.text(max))
            }
            Domain::Range { min, max, step } => format!(
                "{} to {}, step {}",
                self.text(min),
                self.text(max),
                self.text(step)
            ),
            Domain::Values(values) => values
                .iter()
                .map(|&v| self.text(v))
                .collect::<Vec<_>>()
                .join(", "),
        }
    }

    /// Valor seguinte ou anterior aceito; `None` no limite.
    pub fn next(&self, value: i32, up: bool) -> Option<i32> {
        let values = self.values();
        let at = values.iter().position(|&v| v == value)?;
        if up {
            values.get(at + 1).copied()
        } else {
            at.checked_sub(1).map(|i| values[i])
        }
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
        *self
            .0
            .get(key)
            .unwrap_or_else(|| panic!("undeclared parameter: {key}"))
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
