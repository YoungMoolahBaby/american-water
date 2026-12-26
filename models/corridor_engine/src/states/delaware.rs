//! Priority #23 Delaware L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    PfasAopHubSpec, RuralConsolidationSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let new_castle = PfasAopHubSpec {
        state_id: "delaware",
        model_id: "de_new_castle_pfas_grid",
        case_study: "new_castle_county_interconnect_grid",
        title: "Northern New Castle County Grid (Artesian, Wilmington, Veolia & Newark): 77% PFAS & Mn",
        subtitle: "Co-optimizing pooled GAC+IX for Newark 25.3 ppt PFOA, Veolia 24.4 ppt PFOA / 11.6 ppt PFNA & Artesian 23.1 ppt PFOA, manganese biofiltration, and drought loops across 479,585 residents.",
        population: 479_585,
        households: 192_000.0,
        raw_primary_pfas_ppt: 25.3,
        primary_pfas_name: "PFOA/PFNA",
        raw_secondary_val: 78.0,
        secondary_name: "Artesian Manganese",
        secondary_unit: "ppb",
        secondary_bar: 28.0,
        secondary_holdout_bar: 45.0,
        blending_flow_mgd: 34.0,
        trunk_miles: 14.0,
        awwa_pipes_in: [36.0, 42.0, 48.0, 54.0, 60.0],
        grant_share: 0.50,
        grant_label: "50% DE WIAC BIL EC + Polluter/AFFF Settlement",
        baseline_capex_m: 510.0,
        baseline_om_m: 25.5,
        existing_om_offset_m: 12.5,
        gac_base_capex_m: 82.0,
        gac_slope_capex_m: 3.9,
        aop_base_capex_m: 54.0,
        aop_slope_capex_m: 4.8,
        cure_capex_m: 44.0,
        bill_cap_usd: 11.50,
        min_capex_savings_m: 90.0,
        min_npv_savings_m: 150.0,
        siloed_label: "Separate Creek Intakes & Solo New Castle Airport AFFF Wellhead Plants",
        siloed_metric_note: "77.1% DE PFAS (#2 U.S.) · Newark 25.3 ppt PFOA",
        siloed_summary: "Shifts duplicated IOU/municipal PFAS capital onto DE PSC ratepayers without pooled interconnections.",
        naive_label: "Naive Thin-Bed Proxy (Caught by +50% AFFF PFOA & +40% Manganese Holdouts)",
        naive_summary: "Under-sizes New Castle GAC beds and skips Artesian manganese & SDWIS compliance upgrades.",
        gated_prefix: "Goodhart-Gated New Castle County Interconnect Grid",
        assumptions_note: "Anchored to Artesian NCC (231k; 23.1 ppt PFOA / 78 ppb Mn / 1 vio), Wilmington (108k; 9.9 ppt PFOA), Veolia DE (100k; 24.4 ppt PFOA / 11.6 ppt PFNA), Newark (40k; 25.3 ppt PFOA), 77.1% DE PFAS, and 48% WIAC/settlement share.",
        primary_note: "Pooled GAC+IX cuts Newark (25.3 ppt), Veolia (24.4 ppt) & Artesian (23.1 ppt) >3x under EPA's 4 ppt MCL.",
        secondary_note: "Co-installed oxidation/biofiltration holds manganese cleanly below EPA's 50 ppb infant/SMCL bar.",
        cure_label: "Artesian SDWIS Cure & Countywide Drought Interconnect Readiness",
        cure_note: "Links Brandywine/White Clay/Christiana intakes so hot AFFF wells can be taken offline cleanly.",
        holdout_pfas_label: "Unseen +50% New Castle Airport AFFF PFOA Surge (38.0 ppt Raw)",
        holdout_sec_label: "Unseen +40% Wellfield Manganese Spike (109 ppb Raw)",
    };

    let kent_sussex = RuralConsolidationSpec {
        state_id: "delaware",
        model_id: "de_kent_sussex_nitrate_pfas",
        case_study: "kent_sussex_coastal_nitrate_pfas",
        title: "Central & Southern Delaware Hubs (Dover & Coastal Plain): Nitrate, Mn & Rural Consolidation",
        subtitle: "Co-optimizing centralized Columbia Aquifer nitrate/AFFF polishing, Dover 100 ppb manganese cure, and 48-hr coastal storm storage across 39,491 anchor residents & surrounding Delmarva towns.",
        population: 39_491,
        households: 52_000.0,
        raw_contaminant_val: 100.0,
        contaminant_name: "Dover/Coastal Mn & Nitrate",
        contaminant_unit: "ppb",
        contaminant_bar: 18.0,
        contaminant_holdout_bar: 30.0,
        transfer_mgd: 8.5,
        trunk_miles: 12.0,
        awwa_pipes_in: [16.0, 20.0, 24.0, 30.0, 36.0],
        storage_target_hr: 44.0,
        grant_share: 0.62,
        grant_label: "62% DE WIAC Disadvantaged SRF + DOD Dover AFB",
        baseline_capex_m: 185.0,
        baseline_om_m: 15.5,
        existing_om_offset_m: 9.0,
        treat_base_capex_m: 26.0,
        treat_slope_capex_m: 1.4,
        storage_slope_capex_m: 0.35,
        cure_capex_m: 15.0,
        bill_cap_usd: 13.50,
        min_capex_savings_m: 22.0,
        min_npv_savings_m: 45.0,
        siloed_label: "Isolated Delmarva Towns & Mobile-Home Parks on Shallow Columbia Aquifer Wells",
        siloed_metric_note: "Dover 100 ppb Mn + SDWIS Vio · Delmarva Nitrate",
        siloed_summary: "Leaves rural Kent/Sussex communities unable to treat agricultural nitrate, manganese, and Dover AFB AFFF.",
        naive_label: "Naive Low-Storage Proxy (Caught by +50% Manganese/Nitrate & Coastal Storm Holdouts)",
        naive_summary: "Skips centralized biofiltration/IX, coastal storm clearwells & Dover SDWIS remediation.",
        gated_prefix: "Goodhart-Gated Kent & Sussex Regional Consolidation Hub",
        assumptions_note: "Anchored to Dover (39.5k; 100 ppb Mn + SDWIS vio) and surrounding Kent/Sussex Delmarva mobile-home/rural communities (~36k regional rate base), 181.6k DE private wells, and 58% WIAC/DOD share.",
        contaminant_note: "Regional biofiltration + IX cuts Dover's 100 ppb manganese & shallow nitrate cleanly below health bars.",
        storage_label: "Hardened Coastal Clearwell & Nor'easter Outage Autonomy",
        storage_note: "Protects Delmarva coastal towns against storm power outages and summer beach peaks.",
        cure_label: "Dover SDWIS Cure & Mobile-Home Park Consolidation Readiness",
        cure_note: "Connects vulnerable Kent/Sussex mobile-home parks onto certified regional hubs.",
        holdout_contam_label: "Unseen +50% Shallow Aquifer Manganese/Nitrate Surge (150 ppb Raw)",
        holdout_outage_label: "Unseen Coastal Nor'easter Power-Outage Storage Autonomy (+25% Draw)",
    };

    vec![
        CorridorSpec::PfasAopHub(Box::new(new_castle)),
        CorridorSpec::RuralConsolidation(Box::new(kent_sussex)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
