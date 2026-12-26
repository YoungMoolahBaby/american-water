//! Priority #37 Texas L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    AridReuseBrackishSpec, PfasAopHubSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let texas_triangle = AridReuseBrackishSpec {
        state_id: "texas",
        model_id: "tx_triangle_subsidence_reuse",
        case_study: "texas_triangle_regional_supply_vs_subsidence",
        title: "Texas Triangle Mega-Corridors (Houston, San Antonio & Austin): Reuse, Desal & Subsidence Cure",
        subtitle: "Co-optimizing brackish desal/ASR, potable reuse, Austin 6.2 ppt PFHxS / 4.8 ppt PFOS polishing, and cutting 308 L/d use across 6,729,595 residents.",
        population: 6_729_595,
        households: 2_650_000.0,
        baseline_home_use_lpd: 308.0,
        target_home_use_lpd: 195.0,
        raw_contaminant_val: 6.2,
        contaminant_name: "Austin PFHxS/PFOS",
        contaminant_unit: "ppt",
        contaminant_bar: 1.40,
        contaminant_holdout_bar: 2.30,
        regional_demand_mgd: 240.0,
        surface_base_mgd: 120.0,
        trunk_miles: 35.0,
        awwa_pipes_in: [72.0, 84.0, 96.0, 108.0, 120.0],
        grant_share: 0.36,
        grant_label: "36% TWDB SWIFT / Texas Water Fund + EPA WIFIA",
        baseline_capex_m: 5_600.0,
        baseline_om_m: 118.0,
        existing_om_offset_m: 36.0,
        reuse_base_capex_m: 1_480.0,
        reuse_slope_capex_m: 11.5,
        polish_base_capex_m: 420.0,
        polish_slope_capex_m: 18.0,
        xeri_capex_m: 320.0,
        bill_cap_usd: 10.50,
        min_capex_savings_m: 700.0,
        min_npv_savings_m: 1_400.0,
        siloed_label: "Houston Aquifer Subsidence, Solo Suburb Pipelines & Edwards/Highland Lakes Drought",
        siloed_metric_note: "$80.1B TX Backlog · 308 L/d Use · Houston 5 ppb Lead / Vio",
        siloed_summary: "Locks in $5.6B of redundant suburban reservoirs and subsidence damage while summer droughts squeeze Central Texas.",
        naive_label: "Naive Low-Reuse Proxy (Caught by -28% Texas Megadrought & PFAS Surge Holdouts)",
        naive_summary: "Falls short during multi-year Texas droughts and skips Houston NEWPP/SAWS ASR scaling.",
        gated_prefix: "Goodhart-Gated Texas Triangle Reuse, ASR & Brackish Spine",
        assumptions_note: "Anchored to Houston (2.97M; 5.0 ppb lead, 1 vio, 400-MGD NEWPP subsidence shift), San Antonio SAWS (2.64M; Vista Ridge/H2Oaks ASR/desal), Austin (1.12M; 4.8 ppt PFOS / 6.2 ppt PFHxS, 1 vio), 308 L/d use, and 36% TWDB/WIFIA share.",
        contaminant_note: "Pooled GAC/RO polishing holds Austin PFOS/PFHxS & Houston/San Antonio taps >3x under EPA MCLs.",
        drought_label: "Unseen -28% Multi-Year Texas Drought & Freeze Supply Coverage",
        drought_note: "H2Oaks ASR, brackish desal, potable reuse & tiered outdoor rates sustain >=100% Triangle supply.",
    };

    let dfw_pfas_rural = PfasAopHubSpec {
        state_id: "texas",
        model_id: "tx_dfw_pfas_and_rural_hubs",
        case_study: "dfw_and_rural_texas_small_systems",
        title: "DFW Metroplex & Rural Texas Hubs (Dallas & Fort Worth): 25.8 ppt PFHxS, 8.4M PFAS & 282 SVs",
        subtitle: "Co-optimizing pooled GAC+IX & UV-AOP slashing Fort Worth 25.8 ppt PFHxS / 8.3 ppt PFOA and Dallas 6.3 ppt PFOA while anchoring regional consolidation across 2,312,379 residents.",
        population: 2_312_379,
        households: 915_000.0,
        raw_primary_pfas_ppt: 8.3,
        primary_pfas_name: "PFOA/PFOS",
        raw_secondary_val: 25.8,
        secondary_name: "Fort Worth PFHxS",
        secondary_unit: "ppt",
        secondary_bar: 2.60,
        secondary_holdout_bar: 4.20,
        blending_flow_mgd: 110.0,
        trunk_miles: 26.0,
        awwa_pipes_in: [60.0, 72.0, 84.0, 96.0, 108.0],
        grant_share: 0.38,
        grant_label: "38% TWDB BIL EC + Texas Water Fund Grants",
        baseline_capex_m: 1_920.0,
        baseline_om_m: 62.0,
        existing_om_offset_m: 22.0,
        gac_base_capex_m: 360.0,
        gac_slope_capex_m: 16.0,
        aop_base_capex_m: 210.0,
        aop_slope_capex_m: 18.0,
        cure_capex_m: 260.0,
        bill_cap_usd: 8.50,
        min_capex_savings_m: 250.0,
        min_npv_savings_m: 500.0,
        siloed_label: "103 TX PFAS Utilities (8.42M People) & 4,760 Fragmented CWS (282 Serious Violators)",
        siloed_metric_note: "Fort Worth 25.8 ppt PFHxS / 8.3 ppt PFOA · 282 TX Serious Violators",
        siloed_summary: "Forces Metroplex suburbs & tiny rural water supply corporations to duplicate PFAS/compliance plants.",
        naive_label: "Naive Thin-Bed Proxy (Caught by +50% Trinity PFOA & +40% PFHxS Holdouts)",
        naive_summary: "Breaks through EPA's 4.0 ppt PFOA & 10.0 ppt PFHxS MCLs during low-flow Trinity surges.",
        gated_prefix: "Goodhart-Gated DFW Regional PFAS & Texas Consolidation Hub",
        assumptions_note: "Anchored to Dallas (1.36M; 6.3 ppt PFOA / 5.1 ppt PFOS), Fort Worth (956k; 25.8 ppt PFHxS / 8.3 ppt PFOA / 7.3 ppt PFOS, 1 vio), 103/1,154 TX PFAS utilities (8.42M pop), 4,760 TX CWS (315 vio / 282 SVs), and 38% TWDB share.",
        primary_note: "Pooled GAC+IX drives Fort Worth (8.3 ppt) & Dallas (6.3 ppt) PFOA/PFOS >3x below EPA's 4.0 ppt MCL.",
        secondary_note: "Dedicated IX/AOP polishing slashes Fort Worth's 25.8 ppt PFHxS >4x below EPA's 10.0 ppt MCL.",
        cure_label: "TCEQ Regional Wholesale Mergers for 282 Serious Violators & 315 Failing CWS",
        cure_note: "Pairs DFW/TRWD/NTMWD wholesale tie-ins with Texas Water Fund rural utility consolidations.",
        holdout_pfas_label: "Unseen +50% Low-Flow Trinity Basin PFOA Surge (12.5 ppt Raw)",
        holdout_sec_label: "Unseen +40% Fort Worth AFFF/PFHxS Spike (36.1 ppt Raw)",
    };

    vec![
        CorridorSpec::AridReuseBrackish(Box::new(texas_triangle)),
        CorridorSpec::PfasAopHub(Box::new(dfw_pfas_rural)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
