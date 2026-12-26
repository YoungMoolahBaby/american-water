//! Priority #52 Hawaii L4 corridor specifications (`models/corridor_engine`).
//! Uses dedicated coupled island hydrology (`hi_oahu_red_hill_recovery`) and
//! wildfire fire-flow / Act 125 cesspool physics (`hi_neighbor_islands_wildfire_cesspool`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::CorridorSpec;
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    vec![
        CorridorSpec::OahuBasalLens,
        CorridorSpec::MauiWildfireCesspool,
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
