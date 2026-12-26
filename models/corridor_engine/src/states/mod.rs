//! Registered state L4 corridor specifications executed by `models/corridor_engine`.

#![forbid(unsafe_code)]

pub mod new_york;

use cortenforge::sim::codesign::OptError;

use crate::CorridorOutput;

pub fn run_all_corridors() -> Result<Vec<CorridorOutput>, OptError> {
    let mut out = Vec::new();
    out.extend(new_york::run()?);
    Ok(out)
}

pub fn run_state_corridors(state_id: &str) -> Result<Vec<CorridorOutput>, OptError> {
    match state_id {
        "new_york" => new_york::run(),
        other => panic!("unknown state_id '{other}' in models/corridor_engine"),
    }
}
