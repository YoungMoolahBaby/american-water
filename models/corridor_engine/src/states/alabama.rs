//! Priority #27 Alabama L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    PfasAopHubSpec, RuralConsolidationSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let tn_valley = PfasAopHubSpec {
        state_id: "alabama",
        model_id: "al_tennessee_valley_pfas",
        case_study: "tennessee_valley_pfas_corridor",
        title: "North Alabama Tennessee River PFAS Corridor (Huntsville & Florence): Regional GAC+IX",
        subtitle: "Co-optimizing pooled GAC+IX & short-chain polishing for Florence 17.0 ppt PFOS / 9.7 ppt PFOA & Huntsville 9.0 ppt PFOS across 387,873 residents.",
        population: 387_873,
        households: 162_000.0,
        raw_primary_pfas_ppt: 17.0,
        primary_pfas_name: "PFOS/PFOA",
        raw_secondary_val: 9.7,
        secondary_name: "Co-PFAS / Precursors",
        secondary_unit: "ppt",
        secondary_bar: 1.80,
        secondary_holdout_bar: 2.90,
        blending_flow_mgd: 28.0,
        trunk_miles: 16.0,
        awwa_pipes_in: [36.0, 42.0, 48.0, 54.0, 60.0],
        grant_share: 0.52,
        grant_label: "52% ADEM BIL EC + 3M/Daikin PFAS Settlement",
        baseline_capex_m: 455.0,
        baseline_om_m: 25.0,
        existing_om_offset_m: 13.0,
        gac_base_capex_m: 72.0,
        gac_slope_capex_m: 3.4,
        aop_base_capex_m: 44.0,
        aop_slope_capex_m: 4.2,
        cure_capex_m: 38.0,
        bill_cap_usd: 13.00,
        min_capex_savings_m: 70.0,
        min_npv_savings_m: 130.0,
        siloed_label: "Solo Tennessee River Intakes Battling Legacy Decatur Fluoropolymer Plumes",
        siloed_metric_note: "Florence 17 ppt PFOS · Huntsville 9 ppt PFOS · 81 AL Utils",
        siloed_summary: "Forces North Alabama river utilities to duplicate GAC/RO trains without pooled media or source control.",
        naive_label: "Naive Thin-Bed Proxy (Caught by +50% Tennessee River PFOS & Co-PFAS Holdouts)",
        naive_summary: "Under-sizes GAC beds for legacy fluoropolymer plumes and skips short-chain polishing.",
        gated_prefix: "Goodhart-Gated Tennessee Valley Regional PFAS Hub",
        assumptions_note: "Anchored to Huntsville (310k; 9.0 ppt PFOS / 4.7 ppt PFOA), Florence (78k; 17.0 ppt PFOS / 9.7 ppt PFOA), 81/307 AL PFAS utilities (1.97M residents), and 48% ADEM BIL/3M settlement share.",
        primary_note: "Pooled GAC+IX slashes Florence (17 ppt) & Huntsville (9 ppt) PFOS >3x under EPA's 4.0 ppt MCL.",
        secondary_note: "Secondary polishing controls PFOA & short-chain fluoropolymer precursors cleanly below federal bars.",
        cure_label: "ADEM Upstream Industrial NPDES Control & Media-Pooling Readiness",
        cure_note: "Enforces upstream fluoropolymer discharge limits while pooling regional GAC reactivation.",
        holdout_pfas_label: "Unseen +50% Low-Flow Tennessee River PFOS Surge (25.5 ppt Raw)",
        holdout_sec_label: "Unseen +40% Industrial Co-PFAS Precursor Spike (13.6 ppt Raw)",
    };

    let central_gulf = RuralConsolidationSpec {
        state_id: "alabama",
        model_id: "al_central_gulf_consolidation",
        case_study: "central_and_gulf_alabama_consolidation",
        title: "Central & Gulf Alabama Hubs (Birmingham, Mobile & Montgomery): TTHM, Leaks & Black Belt",
        subtitle: "Co-optimizing Mobile 81 ppb TTHM cure, Birmingham leak turnaround, 48-hr hurricane backup, and rural Black Belt consolidation across 1,208,322 residents.",
        population: 1_208_322,
        households: 495_000.0,
        raw_contaminant_val: 81.0,
        contaminant_name: "Mobile TTHM (DBP)",
        contaminant_unit: "ppb",
        contaminant_bar: 28.0,
        contaminant_holdout_bar: 45.0,
        transfer_mgd: 48.0,
        trunk_miles: 20.0,
        awwa_pipes_in: [36.0, 42.0, 48.0, 54.0, 60.0],
        storage_target_hr: 48.0,
        grant_share: 0.44,
        grant_label: "44% ADEM BIL LSLR/Disadvantaged + FEMA Hurricane",
        baseline_capex_m: 980.0,
        baseline_om_m: 34.0,
        existing_om_offset_m: 13.0,
        treat_base_capex_m: 215.0,
        treat_slope_capex_m: 7.2,
        storage_slope_capex_m: 2.1,
        cure_capex_m: 145.0,
        bill_cap_usd: 8.50,
        min_capex_savings_m: 160.0,
        min_npv_savings_m: 300.0,
        siloed_label: "Aging Urban Mains, 81 ppb Mobile TTHM & Distressed Rural Black Belt Systems",
        siloed_metric_note: "Mobile 81 ppb TTHM Vio · 67,963 AL Lead Lines",
        siloed_summary: "Leaves rural Black Belt utilities isolated while Birmingham leaks & Mobile DBPs drain capital.",
        naive_label: "Naive Low-Storage Proxy (Caught by +50% Summer TTHM & Gulf Hurricane Holdouts)",
        naive_summary: "Skips Gulf TOC removal, 48-hr hurricane clearwells & Black Belt rural consolidation.",
        gated_prefix: "Goodhart-Gated Central & Gulf Alabama Regional Grid",
        assumptions_note: "Anchored to Birmingham (653k; governance & leak turnaround), Mobile (279k; 81 ppb TTHM SDWIS vio), Montgomery (276k), 67,963 AL lead/GRR lines, Black Belt rural systems, and 44% ADEM/FEMA share.",
        contaminant_note: "Enhanced TOC/GAC holds warm-weather Gulf TTHM >2.5x under EPA's 80 ppb legal ceiling.",
        storage_label: "Hurricane-Hardened Clearwell & N+1 Generator Outage Autonomy",
        storage_note: "Maintains safe pressure through Gulf hurricane power losses and main breaks.",
        cure_label: "Birmingham Leak Turnaround, Black Belt Tie-Ins & 68k-Line LSLR Readiness",
        cure_note: "Pairs urban DMA leak reduction with grant-backed rural Black Belt consolidations.",
        holdout_contam_label: "Unseen +50% Warm-Season Gulf TOC / TTHM Surge (121.5 ppb Raw)",
        holdout_outage_label: "Unseen Gulf Hurricane Grid-Outage Storage Autonomy (+25% Draw)",
    };

    vec![
        CorridorSpec::PfasAopHub(Box::new(tn_valley)),
        CorridorSpec::RuralConsolidation(Box::new(central_gulf)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
