//! Priority #47 Utah L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, AridReuseBrackishSpec};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let wasatch = AridReuseBrackishSpec {
        state_id: "utah",
        model_id: "ut_wasatch_front_gsl_conservation",
        case_study: "wasatch_front_seismic_and_great_salt_lake",
        title: "Wasatch Front Conservancy Grid (Salt Lake City, West Jordan, Granger-Hunter & Provo): 640 L/d & GSL",
        subtitle: "Co-optimizing universal secondary-water metering & turf removal saving Great Salt Lake inflows (cutting 640 L/d #3 U.S. use), SLC 18.2 ppt PFHxS / 7.1 ppt PFOS polishing, and seismic backup across 738,008 residents.",
        population: 738_008,
        households: 260_000.0,
        baseline_home_use_lpd: 640.0,
        target_home_use_lpd: 385.0,
        raw_contaminant_val: 18.2,
        contaminant_name: "SLC PFHxS/PFOS",
        contaminant_unit: "ppt",
        contaminant_bar: 2.00,
        contaminant_holdout_bar: 3.20,
        regional_demand_mgd: 95.0,
        surface_base_mgd: 50.0,
        trunk_miles: 24.0,
        awwa_pipes_in: [48.0, 54.0, 60.0, 72.0, 84.0],
        grant_share: 0.50,
        grant_label: "50% UT DWRe Secondary Metering + Great Salt Lake Trust + WIFIA",
        baseline_capex_m: 1_520.0,
        baseline_om_m: 44.0,
        existing_om_offset_m: 20.0,
        reuse_base_capex_m: 340.0,
        reuse_slope_capex_m: 7.2,
        polish_base_capex_m: 135.0,
        polish_slope_capex_m: 5.4,
        xeri_capex_m: 115.0,
        bill_cap_usd: 16.00,
        min_capex_savings_m: 180.0,
        min_npv_savings_m: 380.0,
        siloed_label: "Unmetered Secondary Lawns (640 L/d), Great Salt Lake Collapse & SLC 18.2 ppt PFHxS",
        siloed_metric_note: "640 L/d UT Use (#3 U.S.) · SLC 18.2 ppt PFHxS · $15.0B UT Backlog",
        siloed_summary: "Drains Wasatch snowpack into unpriced lawns while exposing Great Salt Lake dust and seismic aqueducts.",
        naive_label: "Naive Low-Conservation Proxy (Caught by -28% Wasatch Drought & PFHxS Holdouts)",
        naive_summary: "Fails Great Salt Lake inflow recovery and leaves Salt Lake City above EPA's 10 ppt PFHxS / 4 ppt PFOS bars.",
        gated_prefix: "Goodhart-Gated Wasatch Front Reuse, Metering & Seismic Spine",
        assumptions_note: "Anchored to Salt Lake City (384k; 18.2 ppt PFHxS / 7.1 ppt PFOS), Granger-Hunter (121k), West Jordan (117k), Provo (116k; 4.3 ppb lead), UT HB 242 secondary metering, 640 L/d use, and 42% DWRe/WIFIA share.",
        contaminant_note: "Pooled GAC+IX slashes Salt Lake City's 18.2 ppt PFHxS & 7.1 ppt PFOS >5x below EPA MCLs.",
        drought_label: "Unseen -28% Wasatch Snowpack Drought & Fault-Crossing Backup Coverage",
        drought_note: "Universal secondary metering, reuse & seismic interties sustain >=100% supply & protect GSL inflows.",
    };

    let st_george = AridReuseBrackishSpec {
        state_id: "utah",
        model_id: "ut_st_george_virgin_reuse",
        case_study: "st_george_virgin_river_arid_reuse",
        title: "Southwest Utah Boom Corridor (St. George / Washington County): Virgin Basin Reuse vs. Mega-Pipeline",
        subtitle: "Co-optimizing Washington County Regional Reuse, brackish polishing, and strict turf bans avoiding a multi-billion Lake Powell pipeline across 105,240 residents.",
        population: 105_240,
        households: 42_000.0,
        baseline_home_use_lpd: 640.0,
        target_home_use_lpd: 385.0,
        raw_contaminant_val: 680.0,
        contaminant_name: "Virgin Basin Salinity (TDS)",
        contaminant_unit: "mg/L",
        contaminant_bar: 190.0,
        contaminant_holdout_bar: 300.0,
        regional_demand_mgd: 22.0,
        surface_base_mgd: 12.0,
        trunk_miles: 16.0,
        awwa_pipes_in: [24.0, 30.0, 36.0, 42.0, 48.0],
        grant_share: 0.72,
        grant_label: "72% USBR WaterSMART Reuse + UT DWRe Conservation Grants",
        baseline_capex_m: 440.0,
        baseline_om_m: 18.0,
        existing_om_offset_m: 12.0,
        reuse_base_capex_m: 82.0,
        reuse_slope_capex_m: 4.2,
        polish_base_capex_m: 36.0,
        polish_slope_capex_m: 2.0,
        xeri_capex_m: 32.0,
        bill_cap_usd: 17.50,
        min_capex_savings_m: 75.0,
        min_npv_savings_m: 140.0,
        siloed_label: "Single-River Virgin Basin Vulnerability & $2.5B+ Mega-Pipeline Import Dependence",
        siloed_metric_note: "640 L/d Desert Use · Single-River Virgin Basin · 12 UT Vios",
        siloed_summary: "Locks Washington County into high-risk Colorado River diversion debt instead of local reuse and turf caps.",
        naive_label: "Naive Low-Reuse Proxy (Caught by -28% Virgin River Drought & Salinity Holdouts)",
        naive_summary: "Leaves St. George exposed to prolonged Mojave drought and skips regional potable/non-potable reuse.",
        gated_prefix: "Goodhart-Gated Washington County Regional Reuse & Conservation Hub",
        assumptions_note: "Anchored to St. George / Washington County WCD (105k; 1.4 ppb lead, Regional Reuse System & 2022 desert turf limits), 640 L/d state baseline, and 56% USBR WaterSMART/DWRe share.",
        contaminant_note: "RO/GAC polishing controls Virgin River salinity & trace arsenic cleanly under health bars.",
        drought_label: "Unseen -28% Virgin River / Mojave Megadrought Coverage",
        drought_note: "Regional Reuse System, Sand Hollow banking & turf bans sustain >=100% St. George supply.",
    };

    vec![
        CorridorSpec::AridReuseBrackish(Box::new(wasatch)),
        CorridorSpec::AridReuseBrackish(Box::new(st_george)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
