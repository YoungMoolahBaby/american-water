//! Priority #40 Puerto Rico L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, RuralConsolidationSpec};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let non_prasa = RuralConsolidationSpec {
        state_id: "puerto_rico",
        model_id: "pr_non_prasa_mountain_hubs",
        case_study: "puerto_rico_non_prasa_rural_mountain_systems",
        title: "Puerto Rico Rural Mountain Non-PRASA (~240 Systems): Solar Micro-Hubs & 59.2% Vio Cure",
        subtitle: "Co-optimizing solar-backed filtration micro-hubs, 48-hr hurricane cisterns, and PRASA/regional circuit riders curing America's worst CWS health-violation rate (59.2% / 239 systems / 130,915 residents).",
        population: 130_915,
        households: 54_000.0,
        raw_contaminant_val: 109.0,
        contaminant_name: "Rural Mountain TTHM/Microbial",
        contaminant_unit: "ppb",
        contaminant_bar: 28.0,
        contaminant_holdout_bar: 45.0,
        transfer_mgd: 14.0,
        trunk_miles: 16.0,
        awwa_pipes_in: [24.0, 30.0, 36.0, 42.0, 48.0],
        storage_target_hr: 48.0,
        grant_share: 0.90,
        grant_label: "90% FEMA/CDBG-DR + EPA Region 2 Non-PRASA Grants",
        baseline_capex_m: 480.0,
        baseline_om_m: 22.0,
        existing_om_offset_m: 9.0,
        treat_base_capex_m: 95.0,
        treat_slope_capex_m: 4.2,
        storage_slope_capex_m: 1.6,
        cure_capex_m: 82.0,
        bill_cap_usd: 11.50,
        min_capex_savings_m: 60.0,
        min_npv_savings_m: 160.0,
        siloed_label: "239 Failing Non-PRASA Mountain Systems (59.2% PR CWS / 125 Serious Violators)",
        siloed_metric_note: "59.2% CWS Vio (#1 U.S.) · 125 Serious Violators · Zero Backup Power",
        siloed_summary: "Leaves volunteer-run mountain committees without chlorination monitoring, power backup, or certified operators.",
        naive_label: "Naive Low-Storage Proxy (Caught by +50% Storm Turbidity/DBP & Hurricane Outage Holdouts)",
        naive_summary: "Fails during LUMA grid blackouts and leaves 125 serious violators in chronic boil-water status.",
        gated_prefix: "Goodhart-Gated Non-PRASA Solar Micro-Hub & PRASA Tie-In Program",
        assumptions_note: "Anchored to Puerto Rico's 239 health-violating CWS (59.2% of 404 systems; 125 serious violators; 130,915 affected residents), Aguadilla/mountain DBP/microbial profiles, and 85% FEMA/CDBG-DR/EPA Region 2 federal funding.",
        contaminant_note: "Modular membrane/GAC filtration + automated chlorination eliminates microbial & DBP violations.",
        storage_label: "Hurricane Solar+Battery Microgrid & 48-Hr Cistern Autonomy",
        storage_note: "Keeps mountain taps pressurized independently of LUMA grid blackouts.",
        cure_label: "239-System Non-PRASA Circuit-Rider Hub, PRASA Mergers & 125-SV Cure",
        cure_note: "Pairs selective PRASA tie-ins with funded regional Non-PRASA operator cooperatives.",
        holdout_contam_label: "Unseen +50% Hurricane Runoff Turbidity / DBP Surge (163.5 ppb Raw)",
        holdout_outage_label: "Unseen Multi-Day Island Grid Blackout Storage Autonomy (+25% Draw)",
    };

    vec![
        CorridorSpec::PrasaCoupled,
        CorridorSpec::RuralConsolidation(Box::new(non_prasa)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
