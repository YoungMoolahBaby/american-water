//! Registered state L4 corridor specifications executed by `models/corridor_engine`.

#![forbid(unsafe_code)]

pub mod alabama;
pub mod arizona;
pub mod arkansas;
pub mod california;
pub mod delaware;
pub mod district_of_columbia;
pub mod georgia;
pub mod hawaii;
pub mod idaho;
pub mod illinois;
pub mod iowa;
pub mod kansas;
pub mod kentucky;
pub mod maine;
pub mod maryland;
pub mod massachusetts;
pub mod michigan;
pub mod mississippi;
pub mod missouri;
pub mod montana;
pub mod nebraska;
pub mod nevada;
pub mod new_york;
pub mod north_carolina;
pub mod north_dakota;
pub mod oklahoma;
pub mod oregon;
pub mod puerto_rico;
pub mod south_carolina;
pub mod south_dakota;
pub mod tennessee;
pub mod texas;
pub mod tribal_nations;
pub mod utah;
pub mod vermont;
pub mod virginia;
pub mod washington;

use cortenforge::sim::codesign::OptError;

use crate::archetypes::CorridorSpec;
use crate::CorridorOutput;

pub fn all_specs() -> Vec<CorridorSpec> {
    let mut out = Vec::with_capacity(72);
    out.extend(new_york::specs());
    out.extend(idaho::specs());
    out.extend(iowa::specs());
    out.extend(virginia::specs());
    out.extend(south_carolina::specs());
    out.extend(district_of_columbia::specs());
    out.extend(washington::specs());
    out.extend(delaware::specs());
    out.extend(oregon::specs());
    out.extend(massachusetts::specs());
    out.extend(california::specs());
    out.extend(alabama::specs());
    out.extend(missouri::specs());
    out.extend(maine::specs());
    out.extend(north_carolina::specs());
    out.extend(georgia::specs());
    out.extend(montana::specs());
    out.extend(mississippi::specs());
    out.extend(illinois::specs());
    out.extend(arkansas::specs());
    out.extend(michigan::specs());
    out.extend(texas::specs());
    out.extend(kansas::specs());
    out.extend(maryland::specs());
    out.extend(puerto_rico::specs());
    out.extend(oklahoma::specs());
    out.extend(tennessee::specs());
    out.extend(nevada::specs());
    out.extend(arizona::specs());
    out.extend(vermont::specs());
    out.extend(kentucky::specs());
    out.extend(utah::specs());
    out.extend(north_dakota::specs());
    out.extend(nebraska::specs());
    out.extend(south_dakota::specs());
    out.extend(hawaii::specs());
    out.extend(tribal_nations::specs());
    out
}

pub fn run_all_corridors() -> Result<Vec<CorridorOutput>, OptError> {
    all_specs().iter().map(CorridorSpec::run).collect()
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
        "alabama" => alabama::run(),
        "missouri" => missouri::run(),
        "maine" => maine::run(),
        "north_carolina" => north_carolina::run(),
        "georgia" => georgia::run(),
        "montana" => montana::run(),
        "mississippi" => mississippi::run(),
        "illinois" => illinois::run(),
        "arkansas" => arkansas::run(),
        "michigan" => michigan::run(),
        "texas" => texas::run(),
        "kansas" => kansas::run(),
        "maryland" => maryland::run(),
        "puerto_rico" => puerto_rico::run(),
        "oklahoma" => oklahoma::run(),
        "tennessee" => tennessee::run(),
        "nevada" => nevada::run(),
        "arizona" => arizona::run(),
        "vermont" => vermont::run(),
        "kentucky" => kentucky::run(),
        "utah" => utah::run(),
        "north_dakota" => north_dakota::run(),
        "nebraska" => nebraska::run(),
        "south_dakota" => south_dakota::run(),
        "hawaii" => hawaii::run(),
        "tribal_nations" => tribal_nations::run(),
        other => panic!("unknown state_id '{other}' in models/corridor_engine"),
    }
}
