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
    out.extend(alabama::run()?);
    out.extend(missouri::run()?);
    out.extend(maine::run()?);
    out.extend(north_carolina::run()?);
    out.extend(georgia::run()?);
    out.extend(montana::run()?);
    out.extend(mississippi::run()?);
    out.extend(illinois::run()?);
    out.extend(arkansas::run()?);
    out.extend(michigan::run()?);
    out.extend(texas::run()?);
    out.extend(kansas::run()?);
    out.extend(maryland::run()?);
    out.extend(puerto_rico::run()?);
    out.extend(oklahoma::run()?);
    out.extend(tennessee::run()?);
    out.extend(nevada::run()?);
    out.extend(arizona::run()?);
    out.extend(vermont::run()?);
    out.extend(kentucky::run()?);
    out.extend(utah::run()?);
    out.extend(north_dakota::run()?);
    out.extend(nebraska::run()?);
    out.extend(south_dakota::run()?);
    out.extend(hawaii::run()?);
    out.extend(tribal_nations::run()?);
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
