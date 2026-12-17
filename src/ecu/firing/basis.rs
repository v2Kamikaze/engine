/// De onde vem a ignição declarada pelo motor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Basis {
    /// A ordem ou os intervalos resultantes coincidem com o que uma fonte consultada publica.
    /// Não quer dizer que o virabrequim inteiro seja o do motor real, só o que a fonte informa.
    Reference,
    /// Escolha do modelo: uniforme e sem simultaneidade, mas não comparada com o motor real.
    Model,
}
