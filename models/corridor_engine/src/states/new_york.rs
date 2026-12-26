//! Priority #16 New York L4 corridor specifications (`models/corridor_engine`).
//!
//! Anchored strictly to verified NY disclosures:
//! - `ny_long_island_pfas_aop`: Suffolk County SCWA (1.10M pop; 17.4 ppt PFOS, 10.8 ppt PFHxS,
//!   6.5 ppt PFOA; $177M-$290M GAC/AOP anchor) + Rockland Veolia NY (270k pop; 14.0 ppt PFOA,
//!   15.5 ppt PFOS, 16 active SDWIS state PFAS violations through Apr 2026).
//! - `ny_nyc_upstate_lslr_grid`: NYC DEP (8.27M pop; 10.0 ppb tap lead = 2x Dutch 5 ppb cap;
//!   290 MGD Croton + Delaware Aqueduct bypass) + Monroe County MCWA (525k pop; 5.0 ppb lead,
//!   Jan 2025 LCR OCCT violation) + Buffalo (276k pop; Lake Erie hub + legacy lead lines).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    MetroRedundancyLslrSpec, PfasAopHubSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let li_pfas = PfasAopHubSpec {
        state_id: "new_york",
        model_id: "ny_long_island_pfas_aop",
        case_study: "long_island_pfas_aop_consolidation",
        title: "Long Island & Lower Hudson Aquifer Hub (Suffolk SCWA & Rockland Veolia): GAC & AOP",
        subtitle: "Co-optimizing pooled wellhead GAC+IX (17.4 ppt PFOS / 14.0 ppt PFOA), UV-peroxide AOP (1,4-dioxane), bidirectional pressure loops, and Veolia violation cure across 1,370,000 residents.",
        population: 1_370_000,
        households: 510_000.0,
        raw_primary_pfas_ppt: 17.4,
        primary_pfas_name: "PFOS/PFOA",
        raw_secondary_val: 3.2,
        secondary_name: "1,4-Dioxane",
        secondary_unit: "ppb",
        secondary_bar: 0.45,
        secondary_holdout_bar: 0.75,
        blending_flow_mgd: 45.0,
        trunk_miles: 20.0,
        awwa_pipes_in: [30.0, 36.0, 42.0, 48.0, 54.0],
        grant_share: 0.40,
        grant_label: "40% NY WIIA + BIL EC + 3M Settlement",
        baseline_capex_m: 890.0,
        baseline_om_m: 31.0,
        existing_om_offset_m: 12.0,
        gac_base_capex_m: 155.0,
        gac_slope_capex_m: 6.8,
        aop_base_capex_m: 115.0,
        aop_slope_capex_m: 9.5,
        cure_capex_m: 85.0,
        bill_cap_usd: 9.50,
        min_capex_savings_m: 150.0,
        min_npv_savings_m: 260.0,
        siloed_label: "40+ Fragmented Nassau Micro-Districts & Solo Rockland Wellhead Skids",
        siloed_metric_note: "Suffolk 17.4 ppt PFOS · Veolia 16 SDWIS PFAS vios",
        siloed_summary: "Forces single-well Nassau villages and Rockland to build isolated GAC/AOP plants without shared pressure loops.",
        naive_label: "Naive Thin-Bed Proxy (Caught by +50% PFAS & +40% 1,4-Dioxane Holdouts)",
        naive_summary: "Under-sizes GAC beds and UV-peroxide dose while skipping Veolia/Nassau compliance remediation.",
        gated_prefix: "Goodhart-Gated SCWA-Style Long Island & Lower Hudson Hub",
        assumptions_note: "Anchored to Suffolk SCWA (1.10M pop; 17.4 ppt PFOS / 10.8 ppt PFHxS / 6.5 ppt PFOA; $177M-$290M GAC/AOP anchor), Rockland Veolia NY (270k pop; 14.0 ppt PFOA / 15.5 ppt PFOS; 16 SDWIS violations through Apr 2026), NYSDOH 1 ppb 1,4-dioxane MCL, and 40% WIIA/BIL/3M settlement share.",
        primary_note: "Pooled wellhead GAC+IX holds PFOS/PFOA >2.5x under EPA's 4.0 ppt 2029 MCL & NY's 10 ppt rule.",
        secondary_note: "Shared UV-peroxide AOP cuts Long Island 1,4-dioxane >2x below NYSDOH's 1.0 ppb legal limit.",
        cure_label: "Veolia NY 16-Violation Streak & Nassau Deferral Remediation",
        cure_note: "Eliminates Veolia Rockland's 2023-2026 NYSDOH 10 ppt PFOA/PFOS MCL violation streak.",
        holdout_pfas_label: "Unseen +50% Sole-Source Aquifer PFAS Surge (26.1 ppt Raw)",
        holdout_sec_label: "Unseen +40% 1,4-Dioxane Plume Spike (4.5 ppb Raw)",
    };

    let nyc_upstate = MetroRedundancyLslrSpec {
        state_id: "new_york",
        model_id: "ny_nyc_upstate_lslr_grid",
        case_study: "nyc_catskill_delaware_and_upstate_great_lakes",
        title: "NYC Aqueduct Redundancy & Upstate Great Lakes LSLR Grid (NYC, Monroe & Buffalo)",
        subtitle: "Co-optimizing Delaware Aqueduct/Croton 290 MGD backup, MCWA Lake Ontario wholesale, pooled 10-yr block LSLR (cutting NYC 10.0 ppb & Monroe 5.0 ppb lead), and OCCT cure across 9,072,262 residents.",
        population: 9_072_262,
        households: 3_650_000.0,
        raw_lead_ppb: 10.0,
        outage_demand_mgd: 310.0,
        base_backup_mgd: 145.0,
        trunk_miles: 24.0,
        awwa_pipes_in: [84.0, 96.0, 108.0, 120.0, 132.0],
        grant_share: 0.35,
        grant_label: "35% NY WIIA + EPA WIFIA + BIL LSLR",
        baseline_capex_m: 3650.0,
        baseline_om_m: 86.0,
        existing_om_offset_m: 36.0,
        backup_base_capex_m: 320.0,
        backup_slope_capex_m: 1.95,
        lslr_base_capex_m: 1220.0,
        lslr_accel_capex_m: 185.0,
        occt_leak_capex_m: 260.0,
        bill_cap_usd: 5.50,
        min_capex_savings_m: 600.0,
        min_npv_savings_m: 900.0,
        siloed_label: "Uncoordinated NYC/Buffalo/Rochester Private-Side LSLR & Solo Upstate Plants",
        siloed_metric_note: "NYC 10.0 ppb lead · Monroe 5.0 ppb + OCCT vio",
        siloed_summary: "Leaves property-owner cost barriers stalling 383k NY lead lines and upstate villages outside MCWA Great Lakes wholesale.",
        naive_label: "Naive Slow-LSLR Proxy (Caught by Aqueduct-Outage Drought & Lead Shock Holdouts)",
        naive_summary: "Stretches LSLR past EPA's 2037 deadline, under-sizes Croton/Great Lakes backup & skips Monroe OCCT cure.",
        gated_prefix: "Goodhart-Gated NYC Aqueduct & Upstate Great Lakes Grid",
        assumptions_note: "Anchored to NYC DEP (8.27M pop; 10.0 ppb Dec 2024 lead = 2x Dutch 5 ppb; 2,020 MGD UV + 290 MGD Croton + Delaware bypass), Monroe County MCWA (525k pop; 5.0 ppb lead + Jan 2025 OCCT vio), Buffalo (276k pop; Lake Erie), 383,390 NY lead/GRR lines, and 35% WIIA/WIFIA/BIL share.",
        lead_note: "No-cost full curb-to-tap block LSLR cuts NYC (10.0 ppb) & Monroe (5.0 ppb) cleanly below Dutch 5.0 ppb.",
        outage_label: "Unseen Multi-Month Aqueduct Shutdown + -28% Reservoir Drought Coverage",
        outage_note: "Croton 290 MGD + Catskill/MCWA Great Lakes wholesale sustain >=100% supply during tunnel shutdowns.",
        occt_label: "Monroe County Jan 2025 OCCT Violation & DMA Leak Remediation",
        occt_note: "Cures MCWA's Jan 2025 LCR treatment violation while cutting aging upstate/urban distribution leaks.",
    };

    vec![
        CorridorSpec::PfasAopHub(Box::new(li_pfas)),
        CorridorSpec::MetroRedundancyLslr(Box::new(nyc_upstate)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
