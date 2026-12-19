use super::design::LineEngine;
use crate::{
    assembly::{AssemblyLine, BuildError, CylinderSlot, HeadStation},
    engines::common::{Reciprocating, reciprocating_bottom_end},
    parts::{Direct2ValveHead, Geometry, PIN_SPACING},
};

/// Monta um motor em linha: `line_engine(6, Geometry::default())`.
pub fn line_engine(cylinders: usize, geometry: Geometry) -> Result<AssemblyLine, BuildError> {
    LineEngine::CYLINDERS.check("inline", cylinders as i32)?;
    let name = if cylinders == 1 {
        "single".to_string()
    } else {
        format!("inline {cylinders}")
    };
    let line = AssemblyLine::builder(name)
        .slots(
            (0..cylinders)
                .map(|k| CylinderSlot::new(k, 0, 0.0))
                .collect(),
        )
        .firing(LineEngine::firing_spec(cylinders)?);
    reciprocating_bottom_end(line, geometry, PIN_SPACING)
        .top_end(HeadStation::new(Direct2ValveHead::standard()))
        .build()
}
