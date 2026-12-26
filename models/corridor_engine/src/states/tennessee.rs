//! Priority #42 Tennessee L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    MetroRedundancyLslrSpec, PfasAopHubSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let middle_tn = MetroRedundancyLslrSpec {
        state_id: "tennessee",
        model_id: "tn_middle_cumberland_hub",
        case_study: "middle_tennessee_cumberland_growth_resilience",
        title: "Middle Tennessee Cumberland Corridor (Nashville Metro): Flood-Hardening & 82k Lead Lines",
        subtitle: "Co-optimizing flood-hardened Omohundro/K.R. Harrington interties, Cumberland utility-district pooling, and statewide full-LSLR across 789,969 residents.",
        population: 789_969,
        households: 335_000.0,
        raw_lead_ppb: 4.5,
        outage_demand_mgd: 88.0,
        base_backup_mgd: 52.0,
        trunk_miles: 20.0,
        awwa_pipes_in: [42.0, 48.0, 54.0, 60.0, 72.0],
        grant_share: 0.48,
        grant_label: "48% TDEC BIL DWSRF/LSLR + TN ARP Water Grants",
        baseline_capex_m: 1_040.0,
        baseline_om_m: 35.0,
        existing_om_offset_m: 14.0,
        backup_base_capex_m: 175.0,
        backup_slope_capex_m: 2.4,
        lslr_base_capex_m: 290.0,
        lslr_accel_capex_m: 42.0,
        occt_leak_capex_m: 95.0,
        bill_cap_usd: 11.50,
        min_capex_savings_m: 80.0,
        min_npv_savings_m: 240.0,
        siloed_label: "Fragmented Middle TN Utility Districts, High Water Loss & 81,796 TN Lead Lines",
        siloed_metric_note: "81,796 TN Lead Lines · 307 L/d Use · $15.4B TN Backlog",
        siloed_summary: "Forces booming Middle Tennessee districts to duplicate Cumberland intakes while rural water losses exceed 30%.",
        naive_label: "Naive Low-Backup Proxy (Caught by Cumberland Flood/Drought & Excavation Lead Holdouts)",
        naive_summary: "Leaves Nashville/suburbs exposed to Cumberland River flood outages and delays 82k-line LSLR.",
        gated_prefix: "Goodhart-Gated Middle Tennessee Cumberland Regional Grid",
        assumptions_note: "Anchored to Nashville Metro Water Services (790k; 0.8 ppb lead, Omohundro/K.R. Harrington), 81,796 TN lead/GRR lines, TBUR utility-district water-loss rules, and 44% TDEC BIL/ARP share.",
        lead_note: "Preserves Nashville's 0.8 ppb lead while retiring 81,796 legacy TN lead/GRR lines ahead of 2037.",
        outage_label: "Unseen -28% Cumberland Drought & 100-Yr Flood Intake Bypass Coverage",
        outage_note: "Flood-hardened twin plants & multi-county interconnects sustain >=100% Middle TN delivery.",
        occt_label: "TBUR Utility-District Water-Loss Reduction & Merger Readiness",
        occt_note: "Enforces Tennessee Board of Utility Regulation water-loss triggers and regional tie-ins.",
    };

    let west_east_tn = PfasAopHubSpec {
        state_id: "tennessee",
        model_id: "tn_west_east_pfas_aquifer",
        case_study: "memphis_aquifer_and_east_tn_pfas_corridors",
        title: "West & East Tennessee Hubs (Memphis, Knoxville, Chattanooga & Jackson): 20 ppt PFOS & Sand Aquifer",
        subtitle: "Co-optimizing pooled GAC+IX slashing Jackson 20.0 ppt PFOS / 16.3 ppt PFHxS, Memphis 4.73 ppb lead OCCT & Sand Aquifer protection, and 37 TN PFAS utilities (1.02M pop) across 1,212,328 residents.",
        population: 1_212_328,
        households: 505_000.0,
        raw_primary_pfas_ppt: 20.0,
        primary_pfas_name: "Jackson/TN River PFOS",
        raw_secondary_val: 16.3,
        secondary_name: "PFHxS/Co-PFAS",
        secondary_unit: "ppt",
        secondary_bar: 2.20,
        secondary_holdout_bar: 3.50,
        blending_flow_mgd: 65.0,
        trunk_miles: 22.0,
        awwa_pipes_in: [48.0, 54.0, 60.0, 72.0, 84.0],
        grant_share: 0.46,
        grant_label: "46% TDEC BIL EC/LSLR + 3M/Tennessee River Settlement",
        baseline_capex_m: 1_080.0,
        baseline_om_m: 38.0,
        existing_om_offset_m: 16.0,
        gac_base_capex_m: 185.0,
        gac_slope_capex_m: 7.4,
        aop_base_capex_m: 115.0,
        aop_slope_capex_m: 8.4,
        cure_capex_m: 145.0,
        bill_cap_usd: 7.50,
        min_capex_savings_m: 150.0,
        min_npv_savings_m: 300.0,
        siloed_label: "37 TN PFAS Utilities (1.02M Pop), Jackson 20 ppt PFOS & Memphis 4.73 ppb Lead",
        siloed_metric_note: "Jackson 20 ppt PFOS / 16.3 ppt PFHxS · Memphis 4.73 ppb Lead",
        siloed_summary: "Leaves Jackson and 36 other TN PFAS utilities duplicating carbon beds while Memphis Sand breaches threaten wells.",
        naive_label: "Naive Thin-Bed Proxy (Caught by +50% PFOS & +40% PFHxS Plume Surge Holdouts)",
        naive_summary: "Breaks through EPA's 4.0 ppt PFOS & 10.0 ppt PFHxS limits and skips Memphis aquifer monitoring.",
        gated_prefix: "Goodhart-Gated West & East Tennessee PFAS & Aquifer Hub",
        assumptions_note: "Anchored to Memphis MLGW (660k; 4.73 ppb lead, Memphis Sand Aquifer), Knoxville KUB (255k), Chattanooga (207k), Jackson Energy Authority (91k; 20.0 ppt PFOS / 16.3 ppt PFHxS), 37/277 TN PFAS CWS (1.02M pop), and 46% TDEC/settlement share.",
        primary_note: "Pooled GAC+IX slashes Jackson (20 ppt) & Tennessee River PFOS >3x below EPA's 4.0 ppt MCL.",
        secondary_note: "IX/AOP polishing drives 16.3 ppt PFHxS & short-chain plumes cleanly below federal bars.",
        cure_label: "Memphis Sand Aquifer Clay-Breach Protection, 4.73 ppb OCCT & 37-CWS PFAS Cure",
        cure_note: "Protects Memphis Sand Aquifer from coal-ash/industrial breaches while upgrading 37 PFAS utilities.",
        holdout_pfas_label: "Unseen +50% Aquifer/River PFOS Plume Surge (30.0 ppt Raw)",
        holdout_sec_label: "Unseen +40% PFHxS Co-Plume Spike (22.8 ppt Raw)",
    };

    vec![
        CorridorSpec::MetroRedundancyLslr(Box::new(middle_tn)),
        CorridorSpec::PfasAopHub(Box::new(west_east_tn)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
