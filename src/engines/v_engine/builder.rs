use super::design::{BANK_STAGGER, VEngine};
use crate::{
    assembly::{AssemblyLine, BuildError, CylinderSlot, HeadStation},
    engines::common::{Reciprocating, reciprocating_bottom_end},
    parts::{Direct2ValveHead, Geometry, PIN_SPACING},
};

/// Monta um V a 90°: `v_engine(8, Geometry::default())`.
pub fn v_engine(cylinders: usize, geometry: Geometry) -> Result<AssemblyLine, BuildError> {
    VEngine::CYLINDERS.check("V", cylinders as i32)?;
    let half = VEngine::table()?.angle_deg(cylinders)? / 2.0;
    // um cilindro de cada bancada por moente
    let slots = (0..cylinders / 2)
        .flat_map(|pin| {
            [-half, half]
                .into_iter()
                .enumerate()
                .map(move |(bank, angle)| {
                    CylinderSlot::new(pin, bank, angle)
                        .with_z_offset((bank as f32 - 0.5) * BANK_STAGGER)
                })
        })
        .collect();
    let line = AssemblyLine::builder(format!("V{cylinders}"))
        .slots(slots)
        .firing(VEngine::firing_spec(cylinders)?);
    reciprocating_bottom_end(line, geometry, PIN_SPACING)
        .top_end(HeadStation::new(Direct2ValveHead::standard()))
        .build()
}
