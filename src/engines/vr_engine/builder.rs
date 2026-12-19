use super::SharedVrHead;
use super::design::{BLOCK_PIN_SPACING, VrEngine};
use crate::{
    assembly::{AssemblyLine, BuildError, HeadStation},
    engines::common::{Reciprocating, reciprocating_bottom_end},
    parts::Geometry,
};

/// Monta um VR: `vr_engine(6, Geometry::default())`.
pub fn vr_engine(cylinders: usize, geometry: Geometry) -> Result<AssemblyLine, BuildError> {
    VrEngine::CYLINDERS.check("VR", cylinders as i32)?;
    let column_angle = VrEngine::table()?.type_angle_deg()?;
    let line = AssemblyLine::builder(format!("VR{cylinders}"))
        .slots(VrEngine::block_slots(0.0, 0, cylinders, column_angle))
        .firing(VrEngine::firing_spec(cylinders)?);
    reciprocating_bottom_end(line, geometry, BLOCK_PIN_SPACING)
        .top_end(HeadStation::new(SharedVrHead::standard(0.0)))
        .build()
}
