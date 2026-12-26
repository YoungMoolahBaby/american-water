//! Priority #20 South Carolina L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    MetroRedundancyLslrSpec, PfasAopHubSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let lowcountry_pfas = PfasAopHubSpec {
        state_id: "south_carolina",
        model_id: "sc_lowcountry_coastal_pfas",
        case_study: "lowcountry_pfas_and_coastal_wholesale",
        title: "SC Lowcountry & Coastal Hubs (Charleston, Grand Strand & Beaufort-Jasper): PFAS & HAA5",
        subtitle: "Co-optimizing pooled GAC+IX & TOC oxidation for Grand Strand 11.5 ppt PFOS, Charleston 6.5 ppt PFOS & Beaufort-Jasper 69 ppb HAA5, curing Charleston's 2025 LCR SV across 696,440 residents.",
        population: 696_440,
        households: 285_000.0,
        raw_primary_pfas_ppt: 11.5,
        primary_pfas_name: "PFOS/PFOA",
        raw_secondary_val: 69.0,
        secondary_name: "Coastal HAA5 (DBP)",
        secondary_unit: "ppb",
        secondary_bar: 28.0,
        secondary_holdout_bar: 45.0,
        blending_flow_mgd: 36.0,
        trunk_miles: 18.0,
        awwa_pipes_in: [24.0, 30.0, 36.0, 42.0, 48.0],
        grant_share: 0.42,
        grant_label: "42% SC RIA SCIIP + BIL EC + PFAS Settlement",
        baseline_capex_m: 695.0,
        baseline_om_m: 26.0,
        existing_om_offset_m: 11.0,
        gac_base_capex_m: 128.0,
        gac_slope_capex_m: 5.4,
        aop_base_capex_m: 82.0,
        aop_slope_capex_m: 6.4,
        cure_capex_m: 64.0,
        bill_cap_usd: 9.50,
        min_capex_savings_m: 140.0,
        min_npv_savings_m: 240.0,
        siloed_label: "Saltwater-Intruded Barrier Island Wells & Isolated High-TOC Coastal Plants",
        siloed_metric_note: "Grand Strand 11.5 ppt PFOS · BJWSA 69 ppb HAA5 · CHS SV",
        siloed_summary: "Leaves small coastal towns battling Floridan salinity, swamp-river DBPs & 53.9% SC PFAS alone.",
        naive_label: "Naive Thin-Bed Proxy (Caught by +50% River PFAS & +40% Swamp-TOC HAA5 Holdouts)",
        naive_summary: "Under-sizes Hanahan/GSWSA GAC and skips coastal TOC oxidation & Charleston corrosion cure.",
        gated_prefix: "Goodhart-Gated SC Lowcountry Coastal Wholesale Hub",
        assumptions_note: "Anchored to Charleston Hanahan (279k; 115.4 MGD; $130M-$172M PFAS anchor; 2025 LCR SV), Grand Strand (253k; 11.5 ppt PFOS / 11.4 ppt PFOA), Beaufort-Jasper (165k; 5.6 ppt PFOA / 69 ppb HAA5 vio), and 42% RIA/BIL/settlement share.",
        primary_note: "Pooled GAC+IX slashes Grand Strand (11.5 ppt) & Charleston (6.5 ppt) >3x under EPA's 4.0 ppt MCL.",
        secondary_note: "Pre-oxidation + GAC cuts dark swamp-river HAA5 >2x under EPA's 60 ppb legal ceiling.",
        cure_label: "Charleston 2025 LCR Serious Violator & Hurricane Intertie Readiness",
        cure_note: "Stabilizes corrosion control across Charleston while hardening coastal hurricane transfer loops.",
        holdout_pfas_label: "Unseen +50% Pee Dee / Cooper River Low-Flow PFAS Surge (17.3 ppt Raw)",
        holdout_sec_label: "Unseen +40% Warm-Season Swamp-River TOC / HAA5 Surge (96.6 ppb Raw)",
    };

    let upstate_midlands = MetroRedundancyLslrSpec {
        state_id: "south_carolina",
        model_id: "sc_upstate_midlands_wholesale",
        case_study: "upstate_and_midlands_regional_interconnects",
        title: "Upstate & Midlands Spines (Greenville 165 MGD & Columbia 150 MGD): Consolidation & LSLR",
        subtitle: "Co-optimizing Greenville Blue Ridge & Columbia Lake Murray wholesale extensions to 40%-loss Piedmont towns, galvanized/lead removal (Columbia 5.0 ppb), and chlorite/PFAS upgrades across 780,125 residents.",
        population: 780_125,
        households: 315_000.0,
        raw_lead_ppb: 5.0,
        outage_demand_mgd: 68.0,
        base_backup_mgd: 34.0,
        trunk_miles: 14.0,
        awwa_pipes_in: [42.0, 48.0, 54.0, 60.0, 72.0],
        grant_share: 0.45,
        grant_label: "45% SC RIA SCIIP + BIL LSLR/EC Grants",
        baseline_capex_m: 825.0,
        baseline_om_m: 26.0,
        existing_om_offset_m: 9.5,
        backup_base_capex_m: 98.0,
        backup_slope_capex_m: 1.70,
        lslr_base_capex_m: 165.0,
        lslr_accel_capex_m: 32.0,
        occt_leak_capex_m: 68.0,
        bill_cap_usd: 9.50,
        min_capex_savings_m: 110.0,
        min_npv_savings_m: 190.0,
        siloed_label: "Distressed 40%-Loss Mill-Town Plants & Standalone Greenville/Columbia Pipe Rehab",
        siloed_metric_note: "Columbia 5.0 ppb Lead + 8.6 ppt PFOS · $275M-$365M Greenville",
        siloed_summary: "Leaves rural Piedmont towns on failing legacy pipes while duplicating micro-plant upgrades near 165 MGD reservoirs.",
        naive_label: "Naive Slow-Pipe Proxy (Caught by Piedmont Drought & Lead Disturbance Holdouts)",
        naive_summary: "Delays galvanized/lead replacement past 2037 and skips mill-town DMA leak & chlorite remediation.",
        gated_prefix: "Goodhart-Gated Upstate & Midlands Wholesale Backbone",
        assumptions_note: "Anchored to Greenville Water (426k; 165 MGD Blue Ridge; $275M-$365M galvanized program), Columbia (354k; 5.0 ppb lead; 8.6 ppt PFOS / 9.2 ppt GenX; Dec 2024 chlorite vio), 30,786 SC lead/GRR lines, and 42% RIA/SCIIP/BIL share.",
        lead_note: "Pooled full galvanized/lead removal pulls Columbia (5.0 ppb) cleanly >2x under the Dutch 5.0 ppb cap.",
        outage_label: "Unseen -28% Piedmont Drought & Mill-Town Main-Break Wholesale Coverage",
        outage_note: "Greenville's 165 MGD Blue Ridge & Columbia's Lake Murray hubs sustain >=100% regional supply.",
        occt_label: "Columbia Dec 2024 Chlorite Cure & 40%-Loss Mill-Town DMA Repair",
        occt_note: "Eliminates recurring mill-town boil-water advisories and stabilizes Columbia disinfection chemistry.",
    };

    vec![
        CorridorSpec::PfasAopHub(Box::new(lowcountry_pfas)),
        CorridorSpec::MetroRedundancyLslr(Box::new(upstate_midlands)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
