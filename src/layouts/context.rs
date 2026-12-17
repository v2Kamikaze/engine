//! O que todo contexto de motor tem em comum: uma interface ([`Context`]) e a regra de quantos
//! cilindros aceita ([`Limits`]). Aqui não há nada de um contexto específico.

use crate::assembly::EngineSpec;

/// Quantos cilindros um contexto aceita: de `min` a `max`, de `step` em `step`.
///
/// É a regra de configuração do contexto (ex.: um V precisa de número par de cilindros, porque
/// cada moente recebe um cilindro de cada bancada). Os limites são do **modelo**, não de motores
/// reais: não foi verificado quais contagens existem em produção.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub min: usize,
    pub max: usize,
    pub step: usize,
}

impl Limits {
    pub fn contains(&self, n: usize) -> bool {
        (self.min..=self.max).contains(&n) && (n - self.min).is_multiple_of(self.step)
    }

    /// Valida `n` para o contexto `what`, com mensagem que diz a regra.
    pub fn check(&self, what: &str, n: usize) -> Result<(), InvalidCount> {
        if self.contains(n) {
            return Ok(());
        }
        let rule = if self.step == 1 { String::new() } else { format!(", de {} em {}", self.step, self.step) };
        Err(InvalidCount(format!("{what} aceita de {} a {} cilindros{rule} (recebeu {n})", self.min, self.max)))
    }

    /// Próxima contagem válida, subindo (`up`) ou descendo; `None` no limite.
    pub fn next(&self, n: usize, up: bool) -> Option<usize> {
        let m = if up { n.checked_add(self.step)? } else { n.checked_sub(self.step)? };
        self.contains(m).then_some(m)
    }
}

/// Número de cilindros fora da regra do contexto.
#[derive(Debug)]
pub struct InvalidCount(pub String);

impl std::fmt::Display for InvalidCount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Um contexto de motor (em linha, V, VR, W...). Reúne **tudo** o que é dele: como se descreve, quantos
/// cilindros aceita e como o motor é montado (o nome vem no `EngineSpec`), geometria e regra de ignição incluídas.
pub trait Context {
    /// Rótulo curto do contexto para a tela de configuração (só ASCII: a fonte padrão não tem acentos).
    fn label(&self) -> &'static str;
    /// Descrição de uma ou duas frases do que o contexto modela (só ASCII).
    fn describe(&self) -> &'static str;
    /// Número de cilindros ao escolher o contexto na tela de configuração.
    fn default_cylinders(&self) -> usize;
    /// Contagens de cilindros aceitas; `None` quando o motor não é configurável.
    fn limits(&self) -> Option<Limits>;
    /// Monta o motor, validando o número de cilindros contra a regra do contexto.
    fn spec(&self, cylinders: usize) -> Result<EngineSpec, InvalidCount>;
}
