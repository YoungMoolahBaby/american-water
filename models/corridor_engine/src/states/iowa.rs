//! Priority #18 Iowa L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    PfasAopHubSpec, RuralConsolidationSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let ciww_nitrate = RuralConsolidationSpec {
        state_id: "iowa",
        model_id: "ia_ciww_des_moines_nitrate",
        case_study: "central_iowa_water_works_nitrate_model",
        title: "Central Iowa Water Works (Des Moines Metro): 12-Member Nitrate, UF/RO & LSLR Hub",
        subtitle: "Co-optimizing CIWW 4-plant denitrification (18 ppm Raccoon River spikes), Saylorville UF/RO & ASR storage, and watershed wetland buffers across 246,055 core residents.",
        population: 246_055,
        households: 135_000.0,
        raw_contaminant_val: 18.0,
        contaminant_name: "Raccoon River Nitrate",
        contaminant_unit: "ppm",
        contaminant_bar: 3.10,
        contaminant_holdout_bar: 4.95,
        transfer_mgd: 28.0,
        trunk_miles: 14.0,
        awwa_pipes_in: [30.0, 36.0, 42.0, 48.0, 54.0],
        storage_target_hr: 44.0,
        grant_share: 0.50,
        grant_label: "50% Iowa IFA SRF Forgiveness + USDA Watershed",
        baseline_capex_m: 415.0,
        baseline_om_m: 19.5,
        existing_om_offset_m: 8.5,
        treat_base_capex_m: 80.0,
        treat_slope_capex_m: 4.0,
        storage_slope_capex_m: 0.80,
        cure_capex_m: 42.0,
        bill_cap_usd: 12.00,
        min_capex_savings_m: 65.0,
        min_npv_savings_m: 120.0,
        siloed_label: "Solo Des Moines Nitrate Battles & Redundant Suburban Treatment Plants",
        siloed_metric_note: "18+ ppm Spring Nitrate · $6,917/p IA Backlog",
        siloed_summary: "Forces Des Moines ratepayers to shoulder agricultural denitrification alone while suburbs duplicate plants.",
        naive_label: "Naive Low-Storage Proxy (Caught by +50% Spring Tile-Drainage Nitrate Spike)",
        naive_summary: "Under-sizes Fleur Drive IX / Saylorville UF-RO and skips upstream wetland buffers.",
        gated_prefix: "Goodhart-Gated CIWW 12-Member Wholesale Hub",
        assumptions_note: "Anchored to Central Iowa Water Works (Des Moines 246k core + 11 suburbs; 120->130 MGD Fleur/McMullen/Saylorville; $25M nitrate expansion anchor), Raccoon River >10 ppm spikes, and 42% IFA SRF/USDA share.",
        contaminant_note: "Pooled IX + Saylorville UF/RO holds finished nitrate cleanly under EPA's 10 ppm MCL & 5.0 ppm health bar.",
        storage_label: "Saylorville UF/RO + ASR Multi-Day Spring Spike Storage Autonomy",
        storage_note: "Buffers Des Moines Metro through extreme spring agricultural runoff peaks without lawn bans.",
        cure_label: "Upstream Saturated-Buffer / Wetland & Pooled LSLR Readiness",
        cure_note: "Pairs watershed nutrient-reduction wetlands with accelerated removal of Des Moines lead lines.",
        holdout_contam_label: "Unseen +50% Spring Flood Tile-Drainage Nitrate Surge (27.0 ppm Raw)",
        holdout_outage_label: "Unseen +25% Summer Peak / River-Intake Shutdown Storage Autonomy",
    };

    let alluvial_pfas = PfasAopHubSpec {
        state_id: "iowa",
        model_id: "ia_alluvial_pfas_and_lslr",
        case_study: "eastern_and_western_iowa_alluvial_corridors",
        title: "Iowa Alluvial Corridors (Cedar Rapids, Davenport, Sioux City & Waterloo): PFAS & LSLR",
        subtitle: "Co-optimizing pooled GAC+IX for Sioux City 35 ppt PFHxS, Waterloo 13 ppt PFHxS & Davenport 4.1 ppt PFOA, alluvial nitrate/radium polishing, and 95k-line LSLR across 445,379 residents.",
        population: 445_379,
        households: 185_000.0,
        raw_primary_pfas_ppt: 35.0,
        primary_pfas_name: "PFHxS/PFOA",
        raw_secondary_val: 12.0,
        secondary_name: "Alluvial Nitrate",
        secondary_unit: "ppm",
        secondary_bar: 3.00,
        secondary_holdout_bar: 4.80,
        blending_flow_mgd: 26.0,
        trunk_miles: 18.0,
        awwa_pipes_in: [30.0, 36.0, 42.0, 48.0, 54.0],
        grant_share: 0.52,
        grant_label: "52% Iowa IFA BIL EC/LSLR + PFAS Settlement + USDA",
        baseline_capex_m: 650.0,
        baseline_om_m: 26.5,
        existing_om_offset_m: 13.5,
        gac_base_capex_m: 112.0,
        gac_slope_capex_m: 5.0,
        aop_base_capex_m: 72.0,
        aop_slope_capex_m: 5.6,
        cure_capex_m: 78.0,
        bill_cap_usd: 13.00,
        min_capex_savings_m: 110.0,
        min_npv_savings_m: 180.0,
        siloed_label: "Standalone Alluvial Town PFAS/Nitrate Skids & Uncoordinated 95k-Line LSLR",
        siloed_metric_note: "Sioux City 35 ppt PFHxS · 29.6 Lead/1k IA",
        siloed_summary: "Leaves small river-valley towns and cities financing solo PFAS, radium, and lead-pipe projects.",
        naive_label: "Naive Thin-Bed Proxy (Caught by +50% PFHxS & +40% Alluvial Nitrate Holdouts)",
        naive_summary: "Under-sizes Sioux City/Waterloo PFAS beds and skips pooled rural-water ties & LSLR.",
        gated_prefix: "Goodhart-Gated Iowa Alluvial & Rural Water Hubs",
        assumptions_note: "Anchored to Davenport (148k; 4.1 ppt PFOA), Cedar Rapids (142k; 1.62 ppb lead), Sioux City (86k; 35 ppt PFHxS / 6.0 ppt PFOA / 4.3 ppt PFOS), Waterloo (70k; 13 ppt PFHxS), 95,724 IA lead/GRR lines, and 45% IFA BIL share.",
        primary_note: "Pooled GAC+IX slashes Sioux City's 35 ppt PFHxS & Davenport's PFOA well below EPA's 2029 limits.",
        secondary_note: "Alluvial collector polishing holds seasonal river nitrate cleanly below the 5.0 ppm health bar.",
        cure_label: "Pooled Rural-Water Tie-Ins & 2037 Full LSLR Readiness",
        cure_note: "Links small alluvial towns onto Xenia/Iowa Lakes/metro hubs while clearing Iowa's 95,724 lead lines.",
        holdout_pfas_label: "Unseen +50% Sioux City / Waterloo Alluvial PFAS Surge (52.5 ppt Raw)",
        holdout_sec_label: "Unseen +40% Spring Alluvial Nitrate Runoff Spike (16.8 ppm Raw)",
    };

    vec![
        CorridorSpec::RuralConsolidation(Box::new(ciww_nitrate)),
        CorridorSpec::PfasAopHub(Box::new(alluvial_pfas)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
