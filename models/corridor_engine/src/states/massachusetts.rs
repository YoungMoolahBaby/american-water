//! Priority #25 Massachusetts L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    MetroRedundancyLslrSpec, PfasAopHubSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let mwra_metro = MetroRedundancyLslrSpec {
        state_id: "massachusetts",
        model_id: "ma_mwra_metro_pfas_and_lead",
        case_study: "mwra_pfas_town_expansion_and_tunnels",
        title: "Greater Boston MWRA Tunnel Expansion & Lead Grid (Boston, Cambridge & PFAS Suburbs)",
        subtitle: "Co-optimizing MWRA ~100 MGD spare wholesale export to PFAS-hit suburbs, tunnel redundancy, and pooled full LSLR (Boston 5.8 / 22.5 ppb spike, Cambridge 8.0 ppb) across 793,861 residents.",
        population: 793_861,
        households: 345_000.0,
        raw_lead_ppb: 8.0,
        outage_demand_mgd: 92.0,
        base_backup_mgd: 48.0,
        trunk_miles: 15.0,
        awwa_pipes_in: [48.0, 54.0, 60.0, 72.0, 84.0],
        grant_share: 0.40,
        grant_label: "40% MA Clean Water Trust BIL LSLR/EC + WIFIA",
        baseline_capex_m: 1320.0,
        baseline_om_m: 38.0,
        existing_om_offset_m: 14.0,
        backup_base_capex_m: 225.0,
        backup_slope_capex_m: 2.35,
        lslr_base_capex_m: 395.0,
        lslr_accel_capex_m: 68.0,
        occt_leak_capex_m: 125.0,
        bill_cap_usd: 14.50,
        min_capex_savings_m: 175.0,
        min_npv_savings_m: 350.0,
        siloed_label: "Suburban Standalone Wellhead PFAS Plants & Piecemeal Boston/Cambridge LSLR",
        siloed_metric_note: "Boston 22.5 ppb Spike · Cambridge 8.0 ppb · 106 PFAS Utils",
        siloed_summary: "Forces PFAS-hit South Shore/MetroWest towns to build solo GAC plants beside MWRA's 100 MGD spare supply.",
        naive_label: "Naive Slow-LSLR Proxy (Caught by Tunnel-Outage Drought & Lead Spike Holdouts)",
        naive_summary: "Stretches Boston/Cambridge LSLR past 2037 and skips MWRA suburban interconnection redundancy.",
        gated_prefix: "Goodhart-Gated MWRA Wholesale & Metro LSLR Backbone",
        assumptions_note: "Anchored to Boston (676k; 5.8 ppb lead / 22.5 ppb Dec 2025 spike + 1 SDWIS vio; MWRA $2.1B tunnel anchor), Cambridge (118k; 8.0 ppb lead / 4.8 ppt PFOA), 51,506 MA lead lines, and 40% CWT/WIFIA share.",
        lead_note: "No-cost full block LSLR cuts Cambridge (8.0 ppb) & Boston (5.8 ppb) cleanly >2x under Dutch 5.0 ppb.",
        outage_label: "Unseen MWRA Metro Tunnel Outage + -28% Reservoir Drought Supply Coverage",
        outage_note: "Redundant metropolitan tunnel bypass & MWRA spare capacity sustain >=100% regional delivery.",
        occt_label: "Boston SDWIS LCR Cure & Cambridge/Suburban PFAS Intertie Readiness",
        occt_note: "Eliminates Boston lead excursions while letting PFAS-hit suburbs tap clean Quabbin/Wachusett water.",
    };

    let gateway_hubs = PfasAopHubSpec {
        state_id: "massachusetts",
        model_id: "ma_merrimack_gateway_hubs",
        case_study: "merrimack_and_central_west_ma_corridors",
        title: "Merrimack & Western MA Gateway Hubs (Worcester, Springfield & Lowell): PFAS & HAA5",
        subtitle: "Co-optimizing pooled GAC+IX & TOC oxidation curing Lowell 4.6 ppt PFOA, Springfield chronic HAA5 SDWIS violations, and Gateway City lead lines across 496,106 residents.",
        population: 496_106,
        households: 205_000.0,
        raw_primary_pfas_ppt: 12.0,
        primary_pfas_name: "Merrimack PFOA/PFAS6",
        raw_secondary_val: 74.0,
        secondary_name: "Springfield HAA5 (DBP)",
        secondary_unit: "ppb",
        secondary_bar: 28.0,
        secondary_holdout_bar: 45.0,
        blending_flow_mgd: 32.0,
        trunk_miles: 16.0,
        awwa_pipes_in: [36.0, 42.0, 48.0, 54.0, 60.0],
        grant_share: 0.48,
        grant_label: "48% MA Clean Water Trust 0% SRF + BIL EC",
        baseline_capex_m: 560.0,
        baseline_om_m: 24.0,
        existing_om_offset_m: 11.0,
        gac_base_capex_m: 96.0,
        gac_slope_capex_m: 4.5,
        aop_base_capex_m: 62.0,
        aop_slope_capex_m: 5.2,
        cure_capex_m: 58.0,
        bill_cap_usd: 11.50,
        min_capex_savings_m: 100.0,
        min_npv_savings_m: 170.0,
        siloed_label: "Constrained Gateway Cities Fighting Merrimack PFAS & Chronic HAA5 Alone",
        siloed_metric_note: "Springfield HAA5 Vio · Lowell 4.6 ppt PFOA · $5,158/p",
        siloed_summary: "Loads PFAS, DBP, and aging-pipe compliance onto stretched Gateway City municipal tax bases.",
        naive_label: "Naive Thin-Bed Proxy (Caught by +50% Merrimack PFAS & +40% HAA5 Surge Holdouts)",
        naive_summary: "Under-sizes Merrimack GAC beds and skips Springfield TOC/HAA5 precursor removal.",
        gated_prefix: "Goodhart-Gated Merrimack & Western MA Gateway Hub",
        assumptions_note: "Anchored to Worcester (207k), Springfield (169k; chronic HAA5 SDWIS violation), Lowell (120k; 4.6 ppt PFOA), 106 MA utilities on 20->4 ppt PFAS cliff, and 48% MA CWT 0%/forgiveness share.",
        primary_note: "Pooled GAC+IX holds Merrimack Valley PFAS cleanly >3x below EPA's 4.0 ppt 2029 MCL.",
        secondary_note: "Pre-oxidation + GAC permanently ends Springfield's chronic HAA5 (>60 ppb) SDWIS violations.",
        cure_label: "Springfield HAA5 Compliance & Gateway City LSLR Readiness",
        cure_note: "Brings Springfield into continuous DBP compliance while retiring legacy Gateway City pipes.",
        holdout_pfas_label: "Unseen +50% Low-Flow Merrimack River PFAS Surge (18.0 ppt Raw)",
        holdout_sec_label: "Unseen +40% Warm-Season Reservoir TOC / HAA5 Spike (104 ppb Raw)",
    };

    vec![
        CorridorSpec::MetroRedundancyLslr(Box::new(mwra_metro)),
        CorridorSpec::PfasAopHub(Box::new(gateway_hubs)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
