use super::Product;
use std::fmt;

/// Por que um motor não pôde ser montado.
#[derive(Debug)]
pub enum BuildError {
    /// Parâmetro fora da regra do motor (mensagem já pronta para a interface).
    InvalidParam(String),
    /// Uma estação precisa de uma peça que nenhuma estação anterior montou.
    MissingProduct {
        station: &'static str,
        product: Product,
    },
    /// O design pediu um motor que não existe no registro.
    UnknownDesign(String),
    /// Um arquivo de dados (`data/`) não pôde ser lido ou não tem o motor pedido.
    Data(String),
}

impl BuildError {
    /// Preenche o nome da estação num erro de peça faltando vindo do contexto.
    pub(super) fn in_station(self, name: &'static str) -> Self {
        match self {
            BuildError::MissingProduct { product, .. } => BuildError::MissingProduct {
                station: name,
                product,
            },
            other => other,
        }
    }
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BuildError::InvalidParam(msg) => f.write_str(msg),
            BuildError::MissingProduct { station, product } => {
                write!(
                    f,
                    "station '{station}' needs {product:?}, which no earlier station builds"
                )
            }
            BuildError::UnknownDesign(id) => write!(f, "unknown engine: {id}"),
            BuildError::Data(msg) => write!(f, "engine data: {msg}"),
        }
    }
}

impl std::error::Error for BuildError {}
