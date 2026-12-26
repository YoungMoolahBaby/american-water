//! Priority #19 Virginia L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    PfasAopHubSpec, RuralConsolidationSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let nova_fairfax = PfasAopHubSpec {
        state_id: "virginia",
        model_id: "va_nova_fairfax_potomac_pfas",
        case_study: "nova_fairfax_aqueduct_regional_backbone",
        title: "Northern Virginia Potomac/Occoquan Backbone (Fairfax Water): Ozone/GAC PFAS & Storage",
        subtitle: "Co-optimizing Fairfax Water dual-basin GAC/ozone (7.4 ppt PFOA / 5.7 ppt PFOS), DBP precursor control, and quarry-storage transmission across 1,121,613 residents.",
        population: 1_121_613,
        households: 430_000.0,
        raw_primary_pfas_ppt: 7.4,
        primary_pfas_name: "PFOA/PFOS",
        raw_secondary_val: 72.0,
        secondary_name: "DBP Precursors (TTHM)",
        secondary_unit: "ppb",
        secondary_bar: 34.0,
        secondary_holdout_bar: 55.0,
        blending_flow_mgd: 65.0,
        trunk_miles: 20.0,
        awwa_pipes_in: [48.0, 54.0, 60.0, 72.0, 84.0],
        grant_share: 0.35,
        grant_label: "35% EPA WIFIA + VDH BIL EC + VDEQ Upstream",
        baseline_capex_m: 1240.0,
        baseline_om_m: 39.0,
        existing_om_offset_m: 15.0,
        gac_base_capex_m: 265.0,
        gac_slope_capex_m: 9.2,
        aop_base_capex_m: 165.0,
        aop_slope_capex_m: 11.5,
        cure_capex_m: 135.0,
        bill_cap_usd: 11.00,
        min_capex_savings_m: 220.0,
        min_npv_savings_m: 380.0,
        siloed_label: "Fragmented NoVA Single-Basin Plants Facing Data-Center Growth & 7.4 ppt PFOA",
        siloed_metric_note: "Fairfax 7.4 ppt PFOA · $1.7B 10-Yr CIP Anchor",
        siloed_summary: "Splits Northern Virginia capital across single-basin systems vulnerable to Potomac low-flow & PFAS.",
        naive_label: "Naive Thin-Bed Proxy (Caught by +50% Potomac Low-Flow PFAS & DBP Holdouts)",
        naive_summary: "Under-sizes Corbalis/Griffith GAC & ozone while skipping quarry-storage & upstream controls.",
        gated_prefix: "Goodhart-Gated NoVA Dual-Basin Potomac/Occoquan Hub",
        assumptions_note: "Anchored to Fairfax Water (1.12M retail / 2M wholesale; 345 MGD Corbalis+Griffith; $1.7B 10-yr CIP; 7.4 ppt PFOA / 5.7 ppt PFOS), Loudoun data-center growth, and 35% WIFIA/BIL share.",
        primary_note: "Pooled Corbalis/Griffith ozone+GAC cuts Potomac/Occoquan PFOA >3x below EPA's 4.0 ppt MCL.",
        secondary_note: "Advanced TOC oxidation holds warm-season TTHM >2x below EPA's 80 ppb legal ceiling.",
        cure_label: "VDH-to-VDEQ Upstream PFAS Enforcement & Quarry Drought Storage",
        cure_note: "Enforces industrial pretreatment upstream while maintaining dual-basin Potomac/Occoquan resilience.",
        holdout_pfas_label: "Unseen +50% Potomac Low-Flow Drought PFAS Surge (11.1 ppt Raw)",
        holdout_sec_label: "Unseen +40% Warm-Weather Algae/TOC DBP Precursor Surge",
    };

    let richmond_hampton = RuralConsolidationSpec {
        state_id: "virginia",
        model_id: "va_richmond_hampton_resilience",
        case_study: "richmond_resilience_and_hampton_roads_interconnects",
        title: "Central VA, Hampton Roads & Roanoke (Richmond, Norfolk, Newport News & WVWA): Outage & PFAS",
        subtitle: "Co-optimizing bidirectional Richmond-Henrico-Chesterfield transfer loops, 52-hr switchgear/clearwell autonomy (curing Jan 2025 outage), and regional PFAS GAC across 1,057,875 residents.",
        population: 1_057_875,
        households: 425_000.0,
        raw_contaminant_val: 8.9,
        contaminant_name: "Roanoke/Hampton PFOA/PFOS",
        contaminant_unit: "ppt",
        contaminant_bar: 1.30,
        contaminant_holdout_bar: 2.10,
        transfer_mgd: 42.0,
        trunk_miles: 20.0,
        awwa_pipes_in: [30.0, 36.0, 42.0, 48.0, 54.0],
        storage_target_hr: 48.0,
        grant_share: 0.40,
        grant_label: "40% VDH/VRA BIL EC + FEMA BRIC + SWIFT Recharge",
        baseline_capex_m: 860.0,
        baseline_om_m: 31.0,
        existing_om_offset_m: 12.0,
        treat_base_capex_m: 195.0,
        treat_slope_capex_m: 7.5,
        storage_slope_capex_m: 1.95,
        cure_capex_m: 115.0,
        bill_cap_usd: 8.50,
        min_capex_savings_m: 130.0,
        min_npv_savings_m: 280.0,
        siloed_label: "Single-Plant Richmond Vulnerability (Jan 2025 Outage) & Solo Coastal PFAS Plants",
        siloed_metric_note: "Jan 2025 Richmond Outage · Roanoke 8.9 ppt PFOA",
        siloed_summary: "Leaves Richmond exposed to single-plant electrical/flood outages and splits Hampton Roads/Roanoke PFAS builds.",
        naive_label: "Naive Low-Backup Proxy (Caught by 48-Hr Winter Outage & +50% PFAS Holdouts)",
        naive_summary: "Skips N+1 floodproof switchgear, bidirectional county valves & full Roanoke/Hampton GAC beds.",
        gated_prefix: "Goodhart-Gated Central VA & Hampton Roads Fail-Safe Grid",
        assumptions_note: "Anchored to Richmond (234k; 132 MGD Jan 2025 outage; $32.8M+ initial fix), Newport News (407k; 6.1 ppt PFOS), Norfolk (234k; 5.8 ppt PFOS), Roanoke WVWA (183k; 8.9 ppt PFOA / 81 ppb TTHM), SWIFT recharge, and 40% VRA/BRIC/BIL share.",
        contaminant_note: "Regional GAC+IX cuts Roanoke (8.9 ppt PFOA) & Hampton Roads (6.1 ppt PFOS) >3x under EPA's 4 ppt MCL.",
        storage_label: "Hardened Clearwell & N+1 Switchgear Winter Outage Autonomy",
        storage_note: "Eliminates single-plant boil-water collapses like Richmond's January 2025 storm failure.",
        cure_label: "Bidirectional Henrico/Chesterfield Valves & SWIFT Aquifer Resilience",
        cure_note: "Adds automatic bidirectional county transfer loops plus Hampton Roads SWIFT recharge protection.",
        holdout_contam_label: "Unseen +50% Roanoke / Coastal Low-Flow PFAS Surge (13.4 ppt Raw)",
        holdout_outage_label: "Unseen Multi-Day Winter Storm Grid-Outage Autonomy (+25% Main-Break Draw)",
    };

    vec![
        CorridorSpec::PfasAopHub(Box::new(nova_fairfax)),
        CorridorSpec::RuralConsolidation(Box::new(richmond_hampton)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
