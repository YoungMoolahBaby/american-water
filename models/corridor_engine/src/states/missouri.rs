//! Priority #28 Missouri L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    MetroRedundancyLslrSpec,
    RuralConsolidationSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let st_louis = MetroRedundancyLslrSpec {
        state_id: "missouri",
        model_id: "mo_st_louis_regional_lslr",
        case_study: "st_louis_city_county_split_and_lslr",
        title: "St. Louis City–County Regional Grid: 240 MGD Idle Capacity & Pooled LSLR",
        subtitle: "Co-optimizing St. Louis City's 240+ MGD spare river filtration with County interconnects and pooled no-cost block LSLR (117,273 MO lead/GRR lines) across 1,415,709 residents.",
        population: 1_415_709,
        households: 605_000.0,
        raw_lead_ppb: 6.2,
        outage_demand_mgd: 135.0,
        base_backup_mgd: 72.0,
        trunk_miles: 18.0,
        awwa_pipes_in: [54.0, 60.0, 72.0, 84.0, 96.0],
        grant_share: 0.42,
        grant_label: "42% MO DNR BIL LSLR + EPA WIFIA + PSC Credits",
        baseline_capex_m: 1580.0,
        baseline_om_m: 44.0,
        existing_om_offset_m: 18.0,
        backup_base_capex_m: 235.0,
        backup_slope_capex_m: 1.95,
        lslr_base_capex_m: 520.0,
        lslr_accel_capex_m: 85.0,
        occt_leak_capex_m: 135.0,
        bill_cap_usd: 9.50,
        min_capex_savings_m: 160.0,
        min_npv_savings_m: 350.0,
        siloed_label: "Divided St. Louis City–County Grids & Piecemeal Private-Side LSLR ($500M+ Anchor)",
        siloed_metric_note: "117,273 MO Lead/GRR Lines (18.7/1k) · 240 MGD Idle",
        siloed_summary: "Strands 240+ MGD of idle City river capacity while private-side barriers stall 117k Missouri lead lines.",
        naive_label: "Naive Slow-LSLR Proxy (Caught by River-Flood Outage & Excavation Lead Holdouts)",
        naive_summary: "Stretches St. Louis LSLR past 2037 and skips City–County bidirectional drought/flood interties.",
        gated_prefix: "Goodhart-Gated St. Louis Unified Regional Grid",
        assumptions_note: "Anchored to St. Louis City (305k; 240+ MGD spare capacity; $500M LSLR anchor), St. Louis County MoAm (1.11M), 117,273 MO lead/GRR lines, and 42% MO DNR BIL/WIFIA share.",
        lead_note: "No-cost full curb-to-tap block LSLR eliminates buried lead risk >2x below Dutch 5.0 ppb.",
        outage_label: "Unseen Mississippi/Missouri River Flood-Outage + -28% Low-Flow Coverage",
        outage_note: "Bidirectional City–County wholesale interconnects sustain >=100% regional delivery.",
        occt_label: "Unified City–County Wholesale Agreement & Aging-Main Leak Cure",
        occt_note: "Turns idle Chain of Rocks/Howard Bend headroom into regional revenue funding full LSLR.",
    };

    let kc_ozarks = RuralConsolidationSpec {
        state_id: "missouri",
        model_id: "mo_kc_ozarks_karst_hub",
        case_study: "kansas_city_and_ozarks_regional_supply",
        title: "Kansas City & Ozarks Hubs (KC, Springfield & Columbia): Karst PFAS, Lead & 24 SVs",
        subtitle: "Co-optimizing Springfield 4.3 ppt PFOS & 5.1 ppb lead upgrades, karst aquifer protection, 48-hr backup storage, and 24 Serious Violator cures across 890,447 residents.",
        population: 890_447,
        households: 375_000.0,
        raw_contaminant_val: 7.5,
        contaminant_name: "Ozarks Karst PFOS",
        contaminant_unit: "ppt",
        contaminant_bar: 1.30,
        contaminant_holdout_bar: 2.10,
        transfer_mgd: 36.0,
        trunk_miles: 18.0,
        awwa_pipes_in: [36.0, 42.0, 48.0, 54.0, 60.0],
        storage_target_hr: 44.0,
        grant_share: 0.45,
        grant_label: "45% MO DNR SRF Forgiveness + BIL EC/LSLR",
        baseline_capex_m: 690.0,
        baseline_om_m: 26.0,
        existing_om_offset_m: 11.0,
        treat_base_capex_m: 145.0,
        treat_slope_capex_m: 5.5,
        storage_slope_capex_m: 1.4,
        cure_capex_m: 85.0,
        bill_cap_usd: 8.50,
        min_capex_savings_m: 110.0,
        min_npv_savings_m: 210.0,
        siloed_label: "Vulnerable Karst Ozarks Wells & 1,434 Fragmented Missouri Community Systems",
        siloed_metric_note: "Springfield 5.1 ppb Lead / 4.3 ppt PFOS · 24 MO SVs",
        siloed_summary: "Leaves rural Ozark/northern MO towns on failing wells beside KC's 240 MGD Missouri River hub.",
        naive_label: "Naive Low-Backup Proxy (Caught by +50% Karst PFAS/Turbidity & SV Audit Holdouts)",
        naive_summary: "Under-sizes Ozarks GAC/filtration, skips 44-hr backup clearwells & leaves 24 SVs unresolved.",
        gated_prefix: "Goodhart-Gated KC & Ozarks Regional Supply Hub",
        assumptions_note: "Anchored to Kansas City (553k; 240 MGD hub), Springfield (211k; 5.1 ppb lead / 4.3 ppt PFOS), Columbia (126k), 24 MO EPA Serious Violators across 1,434 CWS, and 45% MO DNR BIL share.",
        contaminant_note: "Centralized GAC + corrosion control cuts Springfield PFOS & karst vulnerability cleanly under EPA bars.",
        storage_label: "Hardened Karst/Ice-Storm Clearwell & Intake-Backup Autonomy",
        storage_note: "Protects Ozarks & KC suburbs against karst turbidity events and severe winter storms.",
        cure_label: "Missouri 24 EPA Serious Violator & 1,434-CWS Regionalization Cure",
        cure_note: "Ties distressed rural MO districts onto regional wholesale hubs with certified operators.",
        holdout_contam_label: "Unseen +50% Karst Storm-Runoff PFOS Surge (11.3 ppt Raw)",
        holdout_outage_label: "Unseen Midwest Ice-Storm Power-Outage Storage Autonomy (+25% Draw)",
    };

    vec![
        CorridorSpec::MetroRedundancyLslr(Box::new(st_louis)),
        CorridorSpec::RuralConsolidation(Box::new(kc_ozarks)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
