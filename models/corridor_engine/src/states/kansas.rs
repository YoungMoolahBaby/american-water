//! Priority #38 Kansas L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    AridReuseBrackishSpec,
    MetroRedundancyLslrSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let wichita_asr = AridReuseBrackishSpec {
        state_id: "kansas",
        model_id: "ks_wichita_equus_asr_hub",
        case_study: "wichita_equus_beds_asr_regional_hub",
        title: "South-Central Kansas Hub (Wichita Northwest Plant & Equus Beds ASR): Drought & Nitrate Cure",
        subtitle: "Co-optimizing Equus Beds ASR recharge, brine/nitrate polishing, and regional wholesale backup replacing Wichita's aging single-plant fragility across 395,699 residents.",
        population: 395_699,
        households: 165_000.0,
        baseline_home_use_lpd: 239.0,
        target_home_use_lpd: 165.0,
        raw_contaminant_val: 950.0,
        contaminant_name: "Equus Beds Brine/Salinity (TDS)",
        contaminant_unit: "mg/L",
        contaminant_bar: 220.0,
        contaminant_holdout_bar: 340.0,
        regional_demand_mgd: 46.0,
        surface_base_mgd: 25.0,
        trunk_miles: 18.0,
        awwa_pipes_in: [30.0, 36.0, 42.0, 48.0, 54.0],
        grant_share: 0.46,
        grant_label: "46% KDHE BIL DWSRF + EPA WIFIA + KWO Water Plan",
        baseline_capex_m: 620.0,
        baseline_om_m: 25.0,
        existing_om_offset_m: 11.0,
        reuse_base_capex_m: 125.0,
        reuse_slope_capex_m: 5.2,
        polish_base_capex_m: 58.0,
        polish_slope_capex_m: 2.8,
        xeri_capex_m: 42.0,
        bill_cap_usd: 12.50,
        min_capex_savings_m: 100.0,
        min_npv_savings_m: 200.0,
        siloed_label: "Aging 1940s Single-Plant Fragility & Unbanked Cheney Reservoir / Ogallala Stress",
        siloed_metric_note: "Wichita 120-MGD Renewal · Equus Beds Brine Plume · 79% Impaired KS",
        siloed_summary: "Leaves South-Central Kansas exposed to single-plant outages, Cheney Reservoir drought, and Burrton brine intrusion.",
        naive_label: "Naive Low-ASR Proxy (Caught by -28% Great Plains Drought & Brine/Nitrate Holdouts)",
        naive_summary: "Under-sizes Equus Beds ASR banking and skips brine/nitrate barrier polishing.",
        gated_prefix: "Goodhart-Gated Wichita & Equus Beds ASR Regional Hub",
        assumptions_note: "Anchored to Wichita (396k; 1.42 ppb lead, 120-MGD Northwest WTP + Equus Beds ASR), 79.0% impaired KS waters, 239 L/d home use, and 46% KDHE/WIFIA/KWO share.",
        contaminant_note: "Hydraulic ASR barrier + IX/RO polishing holds Equus nitrate & brine cleanly below health bars.",
        drought_label: "Unseen -28% Great Plains Cheney Reservoir Drought Coverage",
        drought_note: "Equus Beds ASR banking & universal AMI metering sustain >=100% South-Central KS supply.",
    };

    let ne_waterone = MetroRedundancyLslrSpec {
        state_id: "kansas",
        model_id: "ks_ne_waterone_lslr_pfas",
        case_study: "kc_metro_waterone_and_kansas_river_corridor",
        title: "Northeast Kansas Corridor (WaterOne, KC KS, Topeka & Fort Riley): 97k Lead Lines & 21.1 ppt PFOA",
        subtitle: "Co-optimizing pooled full LSLR cutting KCK (7.5 ppb) & WaterOne (6.48 ppb) lead, Fort Riley 21.1 ppt PFOA / 20.1 ppt PFHxS polishing, and Kansas River backup across 804,707 residents.",
        population: 804_707,
        households: 335_000.0,
        raw_lead_ppb: 7.5,
        outage_demand_mgd: 88.0,
        base_backup_mgd: 52.0,
        trunk_miles: 22.0,
        awwa_pipes_in: [42.0, 48.0, 54.0, 60.0, 72.0],
        grant_share: 0.50,
        grant_label: "50% KDHE BIL LSLR/EC + DoD Fort Riley AFFF Cost Recovery",
        baseline_capex_m: 1_120.0,
        baseline_om_m: 36.0,
        existing_om_offset_m: 15.0,
        backup_base_capex_m: 185.0,
        backup_slope_capex_m: 2.4,
        lslr_base_capex_m: 340.0,
        lslr_accel_capex_m: 52.0,
        occt_leak_capex_m: 110.0,
        bill_cap_usd: 11.50,
        min_capex_savings_m: 55.0,
        min_npv_savings_m: 200.0,
        siloed_label: "97,421 KS Lead Lines (KCK 7.5 ppb / WaterOne 6.48 ppb), Fort Riley AFFF & 41 SVs",
        siloed_metric_note: "KCK 7.5 ppb / WaterOne 6.48 ppb Lead · Fort Riley 21.1 ppt PFOA · 41 SVs",
        siloed_summary: "Leaves 97,421 Kansas lead lines and 41 serious-violator rural systems fighting compliance piecemeal.",
        naive_label: "Naive Slow-LSLR Proxy (Caught by Kansas River Drought & Excavation Lead Holdouts)",
        naive_summary: "Leaves KCK & Johnson County above the 5 ppb Dutch bar and skips Fort Riley AFFF & rural cures.",
        gated_prefix: "Goodhart-Gated Northeast Kansas Wholesale & LSLR Grid",
        assumptions_note: "Anchored to Johnson County WaterOne (490k; 6.48 ppb lead), Kansas City KS BPU (153k; 7.5 ppb lead), Topeka (126k), Fort Riley FRUSI (36k; 21.1 ppt PFOA / 20.1 ppt PFHxS / 8.8 ppt PFOS), 97,421 KS lead lines, 41 SVs, and 50% KDHE/DoD share.",
        lead_note: "Pooled full block LSLR cuts KCK (7.5 ppb) & WaterOne (6.48 ppb) >4x cleanly below Dutch 5.0 ppb.",
        outage_label: "Unseen -28% Kansas/Missouri River Low-Flow & Intake Outage Coverage",
        outage_note: "WaterOne/KCK/Topeka dual-river interties sustain >=100% Northeast Kansas delivery.",
        occt_label: "Fort Riley 21.1 ppt PFOA/PFHxS Polishing & 41 Serious-Violator Rural Cure",
        occt_note: "Pairs DoD-funded Fort Riley GAC+IX with regional rural water district mergers for 41 SVs.",
    };

    vec![
        CorridorSpec::AridReuseBrackish(Box::new(wichita_asr)),
        CorridorSpec::MetroRedundancyLslr(Box::new(ne_waterone)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
