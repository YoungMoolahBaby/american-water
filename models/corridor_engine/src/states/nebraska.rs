//! Priority #50 Nebraska L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    MetroRedundancyLslrSpec, PfasAopHubSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let i80_corridor = MetroRedundancyLslrSpec {
        state_id: "nebraska",
        model_id: "ne_omaha_lincoln_i80_lslr",
        case_study: "lincoln_omaha_i80_dual_river_corridor",
        title: "Eastern Nebraska I-80 Corridor (Omaha MUD & Lincoln Water 2.0): 12.3 ppb Lead & Dual-River Spine",
        subtitle: "Co-optimizing Lincoln Water 2.0's Missouri River second source alongside Omaha MUD's 12.3 ppb lead (>2027 EPA LCRI) full LSLR across 956,000 residents (47% of Nebraska).",
        population: 956_000,
        households: 405_000.0,
        raw_lead_ppb: 12.3,
        outage_demand_mgd: 105.0,
        base_backup_mgd: 60.0,
        trunk_miles: 26.0,
        awwa_pipes_in: [48.0, 54.0, 60.0, 72.0, 84.0],
        grant_share: 0.48,
        grant_label: "48% NDEE BIL LSLR + EPA WIFIA Lincoln Water 2.0",
        baseline_capex_m: 1_580.0,
        baseline_om_m: 46.0,
        existing_om_offset_m: 18.0,
        backup_base_capex_m: 240.0,
        backup_slope_capex_m: 2.8,
        lslr_base_capex_m: 520.0,
        lslr_accel_capex_m: 90.0,
        occt_leak_capex_m: 145.0,
        bill_cap_usd: 14.50,
        min_capex_savings_m: 50.0,
        min_npv_savings_m: 300.0,
        siloed_label: "Omaha 12.3 ppb Lead (>2027 LCRI), 55,754 NE Lead Lines & Single-Basin Lincoln Risk",
        siloed_metric_note: "Omaha 12.3 ppb Lead · 55,754 NE Lead Lines (27.6/1k) · Platte Drought",
        siloed_summary: "Leaves Omaha above EPA's 2027 10 ppb LCRI bar while Lincoln depends 100% on one Platte River wellfield.",
        naive_label: "Naive Slow-LSLR Proxy (Caught by Platte Flood/Drought & Excavation Lead Holdouts)",
        naive_summary: "Fails Lincoln dual-source resilience and keeps Omaha above Dutch 5 ppb / EPA 10 ppb lead bars.",
        gated_prefix: "Goodhart-Gated I-80 Dual-River & Zero-Lead Metro Backbone",
        assumptions_note: "Anchored to Omaha MUD (660k; 12.3 ppb lead > EPA 2027 10 ppb LCRI, 3-plant Missouri/Platte triangle), Lincoln (296k; 4.5 ppb lead, Water 2.0 Missouri second source), 55,754 NE lead lines, and 44% NDEE/WIFIA share.",
        lead_note: "Accelerated 7.5-yr block LSLR slashes Omaha's 12.3 ppb lead >5x cleanly below Dutch 5.0 ppb.",
        outage_label: "Unseen -28% Platte River Drought & 2019-Style Flood Outage Coverage",
        outage_note: "Lincoln Water 2.0 Missouri pipeline & Omaha 3-plant triangle sustain >=100% I-80 delivery.",
        occt_label: "Omaha/Lincoln OCCT Stabilization, DMA Leak Cuts & 56k-Line LSLR",
        occt_note: "Eliminates buried lead across Eastern Nebraska while pairing flood-hardened dual-river intakes.",
    };

    let central_nitrate = PfasAopHubSpec {
        state_id: "nebraska",
        model_id: "ne_central_nitrate_pfas_hub",
        case_study: "central_nebraska_nitrate_and_uranium_corridor",
        title: "Central Nebraska Irrigated Valleys (Grand Island, North Platte & Hastings): 11 ppm Nitrate & PFAS",
        subtitle: "Co-optimizing pooled GAC+IX & ASR/nitrate treatment curing Hastings's 11.0 ppm nitrate violation (>10 ppm MCL), North Platte 17.0 ppt PFOS, and Grand Island 24.6 ppt PFHxS across 101,405 residents.",
        population: 101_405,
        households: 44_000.0,
        raw_primary_pfas_ppt: 17.0,
        primary_pfas_name: "Platte Valley PFOS/PFHxS",
        raw_secondary_val: 11.0,
        secondary_name: "Hastings Ag Nitrate",
        secondary_unit: "ppm",
        secondary_bar: 2.00,
        secondary_holdout_bar: 3.20,
        blending_flow_mgd: 16.0,
        trunk_miles: 14.0,
        awwa_pipes_in: [24.0, 30.0, 36.0, 42.0, 48.0],
        grant_share: 0.82,
        grant_label: "82% NDEE BIL EC/Disadvantaged + NRD Nitrate ASR Grants",
        baseline_capex_m: 335.0,
        baseline_om_m: 26.5,
        existing_om_offset_m: 16.0,
        gac_base_capex_m: 48.0,
        gac_slope_capex_m: 2.2,
        aop_base_capex_m: 32.0,
        aop_slope_capex_m: 2.6,
        cure_capex_m: 36.0,
        bill_cap_usd: 16.50,
        min_capex_savings_m: 40.0,
        min_npv_savings_m: 80.0,
        siloed_label: "Hastings 11.0 ppm Nitrate MCL Violation, 24.6 ppt PFHxS & Mobilized Uranium",
        siloed_metric_note: "Hastings 11 ppm Nitrate Vio · Grand Island 24.6 ppt PFHxS · North Platte 17 ppt PFOS",
        siloed_summary: "Forces Central Plains cities to chase fertilizer-driven nitrate & uranium plumes with solo wellhead skids.",
        naive_label: "Naive Thin-Bed Proxy (Caught by +50% PFOS & +40% Ag Nitrate Surge Holdouts)",
        naive_summary: "Fails EPA's 10 ppm nitrate MCL & 4.0 ppt PFOS bar while skipping NRD fertilizer source controls.",
        gated_prefix: "Goodhart-Gated Central Nebraska Nitrate, Uranium & PFAS Hub",
        assumptions_note: "Anchored to Grand Island (51k; 24.6 ppt PFHxS / 7.5 ppt PFOS / 1 vio), North Platte (25k; 17.0 ppt PFOS / 7.59 ppb lead), Hastings (25k; 11.0 ppm nitrate SDWIS vio / 7.5 ppb lead / 6.6 ppt PFOS, ASR plant), and 70% NDEE/NRD share.",
        primary_note: "Pooled GAC+IX slashes North Platte (17 ppt PFOS) & Grand Island (24.6 ppt PFHxS) >3x under EPA MCLs.",
        secondary_note: "Anion-exchange + Hastings ASR drives 11.0 ppm ag nitrate (and co-mobilized uranium) >5x below EPA's 10 ppm MCL.",
        cure_label: "NRD Fertilizer Source-Control Integration, 7.5 ppb LSLR & 4-SV Cure",
        cure_note: "Pairs Natural Resources District (NRD) fertilizer caps with centralized municipal nitrate/PFAS polishing.",
        holdout_pfas_label: "Unseen +50% Platte Aquifer PFOS/PFHxS Surge (25.5 ppt Raw)",
        holdout_sec_label: "Unseen +40% Spring Leaching Ag Nitrate Spike (15.4 ppm Raw)",
    };

    vec![
        CorridorSpec::MetroRedundancyLslr(Box::new(i80_corridor)),
        CorridorSpec::PfasAopHub(Box::new(central_nitrate)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
