//! Priority #35 Arkansas L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    MetroRedundancyLslrSpec,
    RuralConsolidationSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let twin_anchors = MetroRedundancyLslrSpec {
        state_id: "arkansas",
        model_id: "ar_central_ozarks_wholesale",
        case_study: "arkansas_twin_regional_anchors",
        title: "Central Arkansas & Ozarks Anchors (Little Rock, Fayetteville & Springdale): Wholesale & 19k GRR",
        subtitle: "Co-optimizing Central Arkansas Water & Beaver Water District wholesale expansion, 19,233 GRR/lead line removals, and karst watershed backup across 585,648 residents.",
        population: 585_648,
        households: 245_000.0,
        raw_lead_ppb: 4.2,
        outage_demand_mgd: 64.0,
        base_backup_mgd: 38.0,
        trunk_miles: 22.0,
        awwa_pipes_in: [36.0, 42.0, 48.0, 54.0, 60.0],
        grant_share: 0.52,
        grant_label: "52% AR NRD BIL DWSRF/LSLR + Regional Consolidation Grants",
        baseline_capex_m: 760.0,
        baseline_om_m: 30.0,
        existing_om_offset_m: 12.5,
        backup_base_capex_m: 130.0,
        backup_slope_capex_m: 2.6,
        lslr_base_capex_m: 125.0,
        lslr_accel_capex_m: 22.0,
        occt_leak_capex_m: 76.0,
        bill_cap_usd: 11.00,
        min_capex_savings_m: 80.0,
        min_npv_savings_m: 180.0,
        siloed_label: "Suburban Duplication Around CAW & Beaver Lake Plus Unretired GRR Service Lines",
        siloed_metric_note: "19,233 AR Lead/GRR Lines · $4,206/Person Backlog ($13.1B)",
        siloed_summary: "Forces fast-growing Northwest & Central Arkansas suburbs to duplicate intakes instead of scaling proven wholesale anchors.",
        naive_label: "Naive Low-Backup Proxy (Caught by -28% Ozarks Drought & Excavation Lead Holdouts)",
        naive_summary: "Undersizes Lake Maumelle / Beaver Lake backup and slows GRR removal past EPA's 2037 LCRI deadline.",
        gated_prefix: "Goodhart-Gated CAW & Beaver District Wholesale Expansion",
        assumptions_note: "Anchored to Central Arkansas Water / Little Rock (368k; 1.0 ppb lead), Fayetteville (116k), Springdale (101k), 19,233 AR lead/GRR lines, $13.1B DWINSA need, and 48% AR NRD BIL share.",
        lead_note: "Preserves 1.0 ppb metro taps while retiring all 19,233 legacy GRR/lead lines well before 2037.",
        outage_label: "Unseen -28% Ozarks/Ouachita Drought & Main-Break Wholesale Coverage",
        outage_note: "Dual-lake CAW (Maumelle/Winona) & Beaver Lake regional trunks sustain >=100% regional supply.",
        occt_label: "Karst Source-Water Protection, DMA Leak Cuts & Suburban Merger Readiness",
        occt_note: "Protects Beaver Lake/Maumelle watersheds while absorbing neighboring distressed small utilities.",
    };

    let delta_river = RuralConsolidationSpec {
        state_id: "arkansas",
        model_id: "ar_delta_river_valley_consol",
        case_study: "arkansas_delta_and_river_valley_small_systems",
        title: "Eastern Arkansas Delta & River Valley (Fort Smith, Jonesboro & 54 Failing Rural CWS)",
        subtitle: "Co-optimizing regional DBP/iron treatment, 48-hr tornado/ice-storm storage, and consolidation of 54 failing rural Arkansas systems (74,899 residents) anchored by Fort Smith & Jonesboro (168,097 anchor pop).",
        population: 168_097,
        households: 72_000.0,
        raw_contaminant_val: 95.0,
        contaminant_name: "Rural Delta TTHM/DBP",
        contaminant_unit: "ppb",
        contaminant_bar: 30.0,
        contaminant_holdout_bar: 48.0,
        transfer_mgd: 22.0,
        trunk_miles: 18.0,
        awwa_pipes_in: [30.0, 36.0, 42.0, 48.0, 54.0],
        storage_target_hr: 48.0,
        grant_share: 0.76,
        grant_label: "76% AR NRD Disadvantaged PF + USDA Rural Utilities Service",
        baseline_capex_m: 465.0,
        baseline_om_m: 23.0,
        existing_om_offset_m: 10.5,
        treat_base_capex_m: 88.0,
        treat_slope_capex_m: 3.8,
        storage_slope_capex_m: 1.4,
        cure_capex_m: 68.0,
        bill_cap_usd: 13.50,
        min_capex_savings_m: 45.0,
        min_npv_savings_m: 110.0,
        siloed_label: "54 Violating Rural Delta/River Valley Systems & Alluvial Aquifer Depletion",
        siloed_metric_note: "54 AR Health Violators (8.2% CWS) · 8 Serious Violators · 337 L/d",
        siloed_summary: "Leaves shrinking Delta towns paying emergency boil-water costs while losing >30% of treated water to leaks.",
        naive_label: "Naive Low-Storage Proxy (Caught by +50% Delta DBP & Ice-Storm Outage Holdouts)",
        naive_summary: "Skips DBP precursor removal, 48-hr storm storage & mandatory Act 605 rural consolidation.",
        gated_prefix: "Goodhart-Gated Arkansas Delta & River Valley Consolidation Hub",
        assumptions_note: "Anchored to Fort Smith (86k), Jonesboro (82k), 54 health-violating rural AR CWS (75k residents; 8 serious violators), AR Act 605 fiscal-viability law, and 66% AR NRD/USDA grant share.",
        contaminant_note: "Centralized coagulation/GAC cuts rural Delta TTHM >2.5x below EPA's 80 ppb ceiling.",
        storage_label: "Ice-Storm & Tornado Hardened Clearwell Outage Autonomy",
        storage_note: "Protects rural Delta and River Valley corridors through multi-day storm power failures.",
        cure_label: "AR Act 605 Regional Mergers, 54-Violator Cure & DMA Leak Repair",
        cure_note: "Enforces Act 605 consolidation into regional authorities while cutting rural pipe losses and 337 L/d use.",
        holdout_contam_label: "Unseen +50% Summer Delta Organics / TTHM Surge (142.5 ppb Raw)",
        holdout_outage_label: "Unseen Ice-Storm Grid-Outage Storage Autonomy (+25% Draw)",
    };

    vec![
        CorridorSpec::MetroRedundancyLslr(Box::new(twin_anchors)),
        CorridorSpec::RuralConsolidation(Box::new(delta_river)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
