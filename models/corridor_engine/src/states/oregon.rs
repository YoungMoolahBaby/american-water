//! Priority #24 Oregon L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    MetroRedundancyLslrSpec,
    RuralConsolidationSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let portland_dual = MetroRedundancyLslrSpec {
        state_id: "oregon",
        model_id: "or_portland_willamette_dual",
        case_study: "portland_metro_dual_supply_bull_run_willamette",
        title: "Portland Metro Dual-Source Hub (Bull Run & Tualatin Valley Willamette): Seismic & Lead",
        subtitle: "Co-optimizing seismic dual-source Bull Run + Willamette interconnect sharing and soft-water corrosion/plumbing remediation (Tualatin 5.3 ppb, Portland 5.01 ppb) across 890,800 residents.",
        population: 890_800,
        households: 375_000.0,
        raw_lead_ppb: 5.3,
        outage_demand_mgd: 115.0,
        base_backup_mgd: 58.0,
        trunk_miles: 16.0,
        awwa_pipes_in: [48.0, 54.0, 60.0, 72.0, 84.0],
        grant_share: 0.35,
        grant_label: "35% EPA WIFIA + Business Oregon SRF + Seismic",
        baseline_capex_m: 1680.0,
        baseline_om_m: 44.0,
        existing_om_offset_m: 16.0,
        backup_base_capex_m: 345.0,
        backup_slope_capex_m: 2.95,
        lslr_base_capex_m: 265.0,
        lslr_accel_capex_m: 48.0,
        occt_leak_capex_m: 145.0,
        bill_cap_usd: 15.00,
        min_capex_savings_m: 280.0,
        min_npv_savings_m: 450.0,
        siloed_label: "Unlinked Parallel Multi-Billion Seismic Grids (Bull Run $2.5B + Willamette $1.6B)",
        siloed_metric_note: "Tualatin 5.3 ppb · Portland 5.01 ppb (> Dutch 5 ppb)",
        siloed_summary: "Builds parallel metro treatment mega-projects without shared seismic/drought peaking dispatch.",
        naive_label: "Naive Unlinked Proxy (Caught by Cascadia/Drought Outage & Soft-Water Lead Holdouts)",
        naive_summary: "Skips regional Bull Run-Willamette bidirectional tie-ins & soft-water pH/alkalinity stabilization.",
        gated_prefix: "Goodhart-Gated Portland-Willamette Dual-Source Grid",
        assumptions_note: "Anchored to Portland (666k; 5.01 ppb lead; $2.5B Bull Run filtration), Tualatin Valley (225k; 5.3 ppb lead; $1.6B Willamette Supply), Cascadia seismic resilience, and 35% WIFIA/SRF share.",
        lead_note: "Optimized pH/alkalinity corrosion control + fixture/line swaps pull Portland & Tualatin cleanly under 2.2 ppb.",
        outage_label: "Unseen Bull Run Wildfire/Turbidity Shutdown + -28% Summer Drought Coverage",
        outage_note: "Dual Bull Run + Willamette seismic transfer loops sustain >=100% regional supply during watershed shocks.",
        occt_label: "Soft-Water Alkalinity/pH Stabilization & Cascadia Seismic Valve Readiness",
        occt_note: "Neutralizes naturally corrosive mountain snowmelt while hardening metro transmission joints.",
    };

    let willamette_deschutes = RuralConsolidationSpec {
        state_id: "oregon",
        model_id: "or_willamette_deschutes_resilience",
        case_study: "willamette_valley_algal_toxins_and_deschutes",
        title: "Mid-Willamette & Deschutes Hubs (Salem, Eugene & Bend): Cyanotoxin, Wildfire & 60 SVs",
        subtitle: "Co-optimizing ozone/GAC cyanotoxin & Bend 7.9 ppt PFOA barriers, 48-hr wildfire outage clearwells, and circuit-rider compliance for 60 Oregon Serious Violators across 453,524 residents.",
        population: 453_524,
        households: 185_000.0,
        raw_contaminant_val: 7.9,
        contaminant_name: "Bend PFOA & Cyanotoxin",
        contaminant_unit: "ppt",
        contaminant_bar: 1.30,
        contaminant_holdout_bar: 2.10,
        transfer_mgd: 26.0,
        trunk_miles: 18.0,
        awwa_pipes_in: [24.0, 30.0, 36.0, 42.0, 48.0],
        storage_target_hr: 44.0,
        grant_share: 0.46,
        grant_label: "46% Business Oregon SRF Forgiveness + FEMA Wildfire",
        baseline_capex_m: 495.0,
        baseline_om_m: 22.0,
        existing_om_offset_m: 9.5,
        treat_base_capex_m: 98.0,
        treat_slope_capex_m: 4.5,
        storage_slope_capex_m: 0.95,
        cure_capex_m: 58.0,
        bill_cap_usd: 10.50,
        min_capex_savings_m: 85.0,
        min_npv_savings_m: 150.0,
        siloed_label: "Single-Watershed Plants Exposed to 2018-Style Cyanotoxins, Wildfire & 60 Rural SVs",
        siloed_metric_note: "Bend 7.9 ppt PFOA · 60 OR EPA Serious Violators",
        siloed_summary: "Leaves Salem/Eugene/Bend exposed to summer algal blooms & Cascade fires alongside 60 rural SVs.",
        naive_label: "Naive Low-Storage Proxy (Caught by +50% PFOA/Algal Shock & Wildfire Outage Holdouts)",
        naive_summary: "Skips ozone/GAC cyanotoxin & PFOA barriers, 48-hr clearwells & rural SV remediation.",
        gated_prefix: "Goodhart-Gated Willamette & Deschutes Resilience Hubs",
        assumptions_note: "Anchored to Salem (200k; 2018 cyanotoxin crisis), Eugene (176k; 4.5 ppb lead; McKenzie wildfire risk), Bend (78k; 7.9 ppt PFOA), 60 OR EPA Serious Violators, and 46% Business Oregon/FEMA share.",
        contaminant_note: "Ozone + GAC eliminates Bend's 7.9 ppt PFOA & summer cyanotoxin breakthroughs cleanly below federal bars.",
        storage_label: "Hardened Clearwell & Cascade Wildfire Intake-Closure Autonomy",
        storage_note: "Prevents boil-water emergencies during post-wildfire ash turbidity spikes or algal blooms.",
        cure_label: "Oregon 60 EPA Serious Violator & Lower Umatilla Nitrate Hub Cure",
        cure_note: "Deploys certified circuit-rider teams and rural tie-ins curing Oregon's 60 Serious Violators.",
        holdout_contam_label: "Unseen +50% Low-Flow PFOA Surge (11.9 ppt Raw)",
        holdout_outage_label: "Unseen Cascade Wildfire Ash Intake-Closure Storage Autonomy (+25% Draw)",
    };

    vec![
        CorridorSpec::MetroRedundancyLslr(Box::new(portland_dual)),
        CorridorSpec::RuralConsolidation(Box::new(willamette_deschutes)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
