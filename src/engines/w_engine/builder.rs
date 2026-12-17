use crate::{
    engines::{common::{reciprocating_bottom_end, Reciprocating}, vr_engine::{SharedVrHead, VrEngine, BLOCK_PIN_SPACING}},
    assembly::{AssemblyLine, BuildError, HeadStation},
    parts::Geometry,
};
use super::design::WEngine;

/// Monta um W: `w_engine(12, Geometry::default())`. O ângulo do V entre os dois blocos VR vem de
/// `data/engines/w.toml` (72° no W8 e no W12, 90° no W16).
pub fn w_engine(cylinders: usize, geometry: Geometry) -> Result<AssemblyLine, BuildError> {
    WEngine::CYLINDERS.check("W", cylinders as i32)?;
    let per_block = cylinders / 2;
    let half = WEngine::table()?.angle_deg(cylinders)? / 2.0;
    let column_angle = VrEngine::table()?.type_angle_deg()?;
    let slots = [-half, half].into_iter().enumerate().flat_map(|(bank, center)| VrEngine::block_slots(center, bank, per_block, column_angle)).collect();
    let line = AssemblyLine::builder(format!("W{cylinders} (2 x VR{per_block})")).slots(slots).firing(WEngine::firing_spec(cylinders)?);
    // um cabeçote compartilhado por bloco: cada um inclinado como o seu bloco
    reciprocating_bottom_end(line, geometry, BLOCK_PIN_SPACING)
        .top_end(HeadStation::per_bank(move |bank| SharedVrHead::standard(if bank == 0 { -half } else { half })))
        .build()
}
