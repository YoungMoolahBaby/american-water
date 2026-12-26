//! Priority #22 Washington L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    AridReuseBrackishSpec, PfasAopHubSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let clark_pfas = PfasAopHubSpec {
        state_id: "washington",
        model_id: "wa_clark_county_pfas_hub",
        case_study: "southwest_wa_clark_county_pfas_hub",
        title: "Southwest WA Aquifer Hub (Vancouver & Clark PUD): Regional GAC+IX & Blending Loops",
        subtitle: "Co-optimizing consolidated wellfield GAC+IX for Vancouver 18.6 ppt PFOS / 11.5 ppt PFOA & Clark PUD 8.4 ppt PFOS, short-chain polishing, and shared loops across 526,573 residents.",
        population: 526_573,
        households: 210_000.0,
        raw_primary_pfas_ppt: 18.6,
        primary_pfas_name: "PFOS/PFOA",
        raw_secondary_val: 6.6,
        secondary_name: "PFHxS / Co-PFAS",
        secondary_unit: "ppt",
        secondary_bar: 1.50,
        secondary_holdout_bar: 2.40,
        blending_flow_mgd: 32.0,
        trunk_miles: 16.0,
        awwa_pipes_in: [36.0, 42.0, 48.0, 54.0, 60.0],
        grant_share: 0.48,
        grant_label: "48% WA DOH BIL EC + Ecology + 3M Settlement",
        baseline_capex_m: 495.0,
        baseline_om_m: 26.5,
        existing_om_offset_m: 12.0,
        gac_base_capex_m: 78.0,
        gac_slope_capex_m: 3.8,
        aop_base_capex_m: 48.0,
        aop_slope_capex_m: 4.5,
        cure_capex_m: 42.0,
        bill_cap_usd: 11.00,
        min_capex_savings_m: 80.0,
        min_npv_savings_m: 140.0,
        siloed_label: "Per-Station Vancouver & Clark PUD Standalone GAC Vessels ($210M-$235M+ Anchor)",
        siloed_metric_note: "Vancouver 18.6 ppt PFOS · Clark PUD 8.4 ppt PFOS",
        siloed_summary: "Duplicates GAC vessels and media changeouts across dozens of isolated SW Washington well stations.",
        naive_label: "Naive Thin-Bed Proxy (Caught by +50% PFOS & +40% PFHxS Plume Surge Holdouts)",
        naive_summary: "Under-sizes Vancouver/Clark GAC beds and skips shared pressure-zone blending loops.",
        gated_prefix: "Goodhart-Gated Southwest WA Regional PFAS Hub",
        assumptions_note: "Anchored to Vancouver (373k; 18.6 ppt PFOS / 11.5 ppt PFOA / 6.6 ppt PFHxS; $210M-$235M program), Clark PUD (154k; 8.4 ppt PFOS / 8.0 ppt PFOA / 5.3 ppt PFHxS), WA DOH SALs, and 45% BIL/settlement share.",
        primary_note: "Consolidated GAC+IX slashes Vancouver (18.6 ppt PFOS) & Clark PUD >3x under EPA's 4.0 ppt MCL.",
        secondary_note: "Secondary polishing holds PFHxS & short-chain plumes cleanly below federal & Danish bars.",
        cure_label: "Vancouver-Clark PUD Bidirectional Blending & Media Pooling Readiness",
        cure_note: "Replaces per-wellhead skids with shared reactivation contracts and hot-well bypass loops.",
        holdout_pfas_label: "Unseen +50% Columbia-Alluvial PFOS Surge (27.9 ppt Raw)",
        holdout_sec_label: "Unseen +40% Multi-PFAS / PFHxS Plume Spike (9.2 ppt Raw)",
    };

    let puget_spokane = AridReuseBrackishSpec {
        state_id: "washington",
        model_id: "wa_puget_cascade_and_spokane",
        case_study: "puget_sound_cascade_wholesale_corridor",
        title: "Puget Sound Cascade Wholesale & Spokane Aquifer (Seattle, Tacoma & Spokane): Drought & PFAS",
        subtitle: "Co-optimizing Seattle Cedar/Tolt & Tacoma Green River drought sharing, Spokane 6.1 ppt PFOS & Tacoma 5.1 ppt PFHxS polishing, and 389 L/d conservation across 1,954,344 residents.",
        population: 1_954_344,
        households: 820_000.0,
        baseline_home_use_lpd: 389.0,
        target_home_use_lpd: 245.0,
        raw_contaminant_val: 6.1,
        contaminant_name: "Spokane/Tacoma PFAS",
        contaminant_unit: "ppt",
        contaminant_bar: 1.25,
        contaminant_holdout_bar: 2.00,
        regional_demand_mgd: 85.0,
        surface_base_mgd: 48.0,
        trunk_miles: 20.0,
        awwa_pipes_in: [48.0, 54.0, 60.0, 72.0, 84.0],
        grant_share: 0.38,
        grant_label: "38% WA PWB + BIL EC + Ecology Drought Grants",
        baseline_capex_m: 1120.0,
        baseline_om_m: 36.0,
        existing_om_offset_m: 15.0,
        reuse_base_capex_m: 210.0,
        reuse_slope_capex_m: 5.5,
        polish_base_capex_m: 110.0,
        polish_slope_capex_m: 5.2,
        xeri_capex_m: 95.0,
        bill_cap_usd: 7.50,
        min_capex_savings_m: 200.0,
        min_npv_savings_m: 340.0,
        siloed_label: "Suburban Puget Sound Shallow-Well Pumping & Uncoordinated Spokane PFAS Fixes",
        siloed_metric_note: "389 L/d WA Use · Spokane 6.1 ppt PFOS · 2,373 CWS",
        siloed_summary: "Leaves 2,373 fragmented WA utilities competing over low-snowpack basins without regional sharing.",
        naive_label: "Naive Low-Storage Proxy (Caught by -28% Cascade Snowpack Drought & PFAS Holdouts)",
        naive_summary: "Skips regional wholesale interties, outdoor conservation & Spokane/Tacoma PFAS polishing.",
        gated_prefix: "Goodhart-Gated Puget Sound & Spokane Regional Backbone",
        assumptions_note: "Anchored to Seattle (1.16M; 172 MGD firm Cedar/Tolt), Tacoma (446k; Green River + 5.1 ppt PFHxS), Spokane (346k; 6.1 ppt PFOS), USGS 389 L/d use, 2,373 WA CWS (#2 most fragmented), and 38% PWB/BIL share.",
        contaminant_note: "Centralized GAC/IX holds Spokane PFOS & Tacoma PFHxS cleanly >3x below EPA's 2029 MCLs.",
        drought_label: "Unseen -28% Cascade Snowpack Drought & Salmon-Flow Curtailment Coverage",
        drought_note: "Regional Cedar/Tolt/Green River sharing + conservation sustain >=100% supply without summer well stress.",
    };

    vec![
        CorridorSpec::PfasAopHub(Box::new(clark_pfas)),
        CorridorSpec::AridReuseBrackish(Box::new(puget_spokane)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
