//! Registered state L4 corridor specifications executed by `models/corridor_engine`.

#![forbid(unsafe_code)]

pub mod california;
pub mod delaware;
pub mod district_of_columbia;
pub mod idaho;
pub mod iowa;
pub mod massachusetts;
pub mod new_york;
pub mod oregon;
pub mod south_carolina;
pub mod virginia;
pub mod washington;

use cortenforge::sim::codesign::OptError;

use crate::CorridorOutput;

pub fn run_all_corridors() -> Result<Vec<CorridorOutput>, OptError> {
    let mut out = Vec::new();
    out.extend(new_york::run()?);
    out.extend(idaho::run()?);
    out.extend(iowa::run()?);
    out.extend(virginia::run()?);
    out.extend(south_carolina::run()?);
    out.extend(district_of_columbia::run()?);
    out.extend(washington::run()?);
    out.extend(delaware::run()?);
    out.extend(oregon::run()?);
    out.extend(massachusetts::run()?);
    out.extend(california::run()?);
    Ok(out)
}

pub fn run_state_corridors(state_id: &str) -> Result<Vec<CorridorOutput>, OptError> {
    match state_id {
        "new_york" => new_york::run(),
        "idaho" => idaho::run(),
        "iowa" => iowa::run(),
        "virginia" => virginia::run(),
        "south_carolina" => south_carolina::run(),
        "district_of_columbia" => district_of_columbia::run(),
        "washington" => washington::run(),
        "delaware" => delaware::run(),
        "oregon" => oregon::run(),
        "massachusetts" => massachusetts::run(),
        "california" => california::run(),
        other => panic!("unknown state_id '{other}' in models/corridor_engine"),
    }
}
