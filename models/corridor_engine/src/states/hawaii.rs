//! Priority #52 Hawaii L4 corridor specifications (`models/corridor_engine`).
//! Uses dedicated coupled island hydrology (`hi_oahu_red_hill_recovery`) and
//! wildfire fire-flow / Act 125 cesspool physics (`hi_neighbor_islands_wildfire_cesspool`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::coupled::{run_maui_wildfire_cesspool, run_oahu_basal_lens};
use crate::CorridorOutput;

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    Ok(vec![
        run_oahu_basal_lens()?,
        run_maui_wildfire_cesspool()?,
    ])
}
