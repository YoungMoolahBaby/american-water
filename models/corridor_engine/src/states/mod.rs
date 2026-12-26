//! Registered state L4 corridor specifications executed by `models/corridor_engine`.

#![forbid(unsafe_code)]

pub mod idaho;
pub mod iowa;
pub mod new_york;
pub mod south_carolina;
pub mod virginia;

use cortenforge::sim::codesign::OptError;

use crate::CorridorOutput;

pub fn run_all_corridors() -> Result<Vec<CorridorOutput>, OptError> {
    let mut out = Vec::new();
    out.extend(new_york::run()?);
    out.extend(idaho::run()?);
    out.extend(iowa::run()?);
    out.extend(virginia::run()?);
    out.extend(south_carolina::run()?);
    Ok(out)
}

pub fn run_state_corridors(state_id: &str) -> Result<Vec<CorridorOutput>, OptError> {
    match state_id {
        "new_york" => new_york::run(),
        "idaho" => idaho::run(),
        "iowa" => iowa::run(),
        "virginia" => virginia::run(),
        "south_carolina" => south_carolina::run(),
        other => panic!("unknown state_id '{other}' in models/corridor_engine"),
    }
}
