//! Priority #29 Maine L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    MetroRedundancyLslrSpec, PfasAopHubSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let southern_me = PfasAopHubSpec {
        state_id: "maine",
        model_id: "me_southern_sebago_pfas",
        case_study: "southern_maine_sebago_wholesale_and_pfas",
        title: "Southern Maine Sebago Hub (Portland, Biddeford-Saco & Sanford): Biosolids PFAS & Vios",
        subtitle: "Co-optimizing Sebago Lake wholesale interties, pooled GAC+IX for Sanford 7.1 ppt PFOS / 6.8 ppt PFOA, and Biddeford-Saco compliance cure across 191,904 residents.",
        population: 191_904,
        households: 88_000.0,
        raw_primary_pfas_ppt: 7.1,
        primary_pfas_name: "PFOS/PFOA",
        raw_secondary_val: 6.8,
        secondary_name: "Biosolids Co-PFAS",
        secondary_unit: "ppt",
        secondary_bar: 1.60,
        secondary_holdout_bar: 2.60,
        blending_flow_mgd: 18.0,
        trunk_miles: 12.0,
        awwa_pipes_in: [24.0, 30.0, 36.0, 42.0, 48.0],
        grant_share: 0.58,
        grant_label: "58% ME MMBB/CDC BIL EC + Maine PFAS Fund",
        baseline_capex_m: 295.0,
        baseline_om_m: 22.5,
        existing_om_offset_m: 13.5,
        gac_base_capex_m: 44.0,
        gac_slope_capex_m: 2.2,
        aop_base_capex_m: 28.0,
        aop_slope_capex_m: 2.8,
        cure_capex_m: 26.0,
        bill_cap_usd: 13.00,
        min_capex_savings_m: 45.0,
        min_npv_savings_m: 80.0,
        siloed_label: "Isolated Coastal Maine Districts Facing Biosolids/AFFF PFAS & 20->4 ppt Cliff",
        siloed_metric_note: "Sanford 7.1 ppt PFOS · Biddeford-Saco SDWIS Vio",
        siloed_summary: "Forces small York/Cumberland districts to build solo PFAS skids beside Portland's Sebago Lake hub.",
        naive_label: "Naive Thin-Bed Proxy (Caught by +50% PFOS & Biosolids Co-PFAS Surge Holdouts)",
        naive_summary: "Under-sizes Sanford/coastal GAC and skips Biddeford-Saco compliance & Sebago interties.",
        gated_prefix: "Goodhart-Gated Southern Maine Sebago & Coastal Hub",
        assumptions_note: "Anchored to Portland Water District (135k; Sebago Lake), Biddeford-Saco (43k; 1 SDWIS vio), Sanford (14k; 7.1 ppt PFOS / 6.8 ppt PFOA / 3.3 ppt PFHxS), Maine 20->4 ppt PFAS cliff, and 52% MMBB/PFAS Fund share.",
        primary_note: "Pooled GAC+IX + Sebago blending cuts Sanford PFOS/PFOA >3x under EPA's 4.0 ppt MCL.",
        secondary_note: "Secondary polishing controls multi-compound sludge/AFFF PFAS well below federal & Danish bars.",
        cure_label: "Biddeford-Saco SDWIS Compliance & Sebago Intertie Readiness",
        cure_note: "Eliminates coastal treatment excursions while linking adjacent towns to pristine Sebago supply.",
        holdout_pfas_label: "Unseen +50% Biosolids/AFFF Aquifer PFOS Surge (10.7 ppt Raw)",
        holdout_sec_label: "Unseen +40% Multi-PFAS Precursor Spike (9.5 ppt Raw)",
    };

    let central_north = MetroRedundancyLslrSpec {
        state_id: "maine",
        model_id: "me_central_north_districts",
        case_study: "central_and_northern_maine_small_districts",
        title: "Central & Eastern Maine Hubs (Bangor & Waterville/KWD): 7.45 ppb Lead & Small Districts",
        subtitle: "Co-optimizing corrosive soft-water LSLR/OCCT cutting Bangor 7.45 ppb tap lead, Waterville 6.4 ppt PFOA polishing, and small-district consolidation across 49,358 core residents.",
        population: 49_358,
        households: 52_000.0,
        raw_lead_ppb: 7.45,
        outage_demand_mgd: 14.0,
        base_backup_mgd: 7.5,
        trunk_miles: 10.0,
        awwa_pipes_in: [20.0, 24.0, 30.0, 36.0, 42.0],
        grant_share: 0.72,
        grant_label: "72% ME MMBB Disadvantaged SRF + USDA Rural + BIL",
        baseline_capex_m: 235.0,
        baseline_om_m: 13.5,
        existing_om_offset_m: 6.5,
        backup_base_capex_m: 34.0,
        backup_slope_capex_m: 1.4,
        lslr_base_capex_m: 46.0,
        lslr_accel_capex_m: 10.0,
        occt_leak_capex_m: 22.0,
        bill_cap_usd: 15.50,
        min_capex_savings_m: 30.0,
        min_npv_savings_m: 60.0,
        siloed_label: "386 Tiny Maine Water Districts Facing $4,241/p Backlog, 7.45 ppb Lead & 6.4 ppt PFOA",
        siloed_metric_note: "Bangor 7.45 ppb Lead · Waterville 6.4 ppt PFOA · 46.7% Wells",
        siloed_summary: "Leaves tiny rural Penobscot/Kennebec districts duplicating soft-water corrosion & PFAS fixes alone.",
        naive_label: "Naive Slow-LSLR Proxy (Caught by Winter Freeze Outage & Excavation Lead Holdouts)",
        naive_summary: "Leaves Bangor above the Dutch 5.0 ppb lead cap and skips rural district interconnections.",
        gated_prefix: "Goodhart-Gated Central & Eastern Maine Regional Grid",
        assumptions_note: "Anchored to Bangor (27k; 7.45 ppb lead > Dutch 5 ppb), Waterville KWD (22k; 6.4 ppt PFOA), regional Penobscot/Kennebec rate base (~34k households), 386 ME CWS, $6.0B ($4,241/p) backlog, and 58% MMBB/BIL share.",
        lead_note: "Corrosive soft-water OCCT + full lead/fixture removal pulls Bangor (7.45 ppb) cleanly below 2.0 ppb.",
        outage_label: "Unseen Sub-Zero Maine Winter Main-Break / Drought Backup Coverage",
        outage_note: "Interconnected regional water districts sustain >=100% winter emergency delivery.",
        occt_label: "Waterville 6.4 ppt PFOA Polishing & Tiny-District Merger Readiness",
        occt_note: "Pools certified operators across Penobscot/Kennebec towns and treats Waterville PFOA below 4 ppt.",
    };

    vec![
        CorridorSpec::PfasAopHub(Box::new(southern_me)),
        CorridorSpec::MetroRedundancyLslr(Box::new(central_north)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
