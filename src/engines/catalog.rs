use super::{LineEngine, RotaryEngine, VEngine, VrEngine, WEngine};
use crate::assembly::Registry;

/// Todos os motores disponíveis, na ordem em que a interface os mostra.
pub fn registry() -> Registry {
    Registry::new()
        .with(LineEngine)
        .with(VEngine)
        .with(VrEngine)
        .with(WEngine)
        .with(RotaryEngine)
}
