//! Priority #44 Arizona L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    AridReuseBrackishSpec, PfasAopHubSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let phoenix_valley = AridReuseBrackishSpec {
        state_id: "arizona",
        model_id: "az_phoenix_valley_awp_reuse",
        case_study: "phoenix_valley_cap_shortage_and_awp_reuse",
        title: "Phoenix Metro / Valley of the Sun (Phoenix, Mesa, Gilbert & Tempe): CAP Cuts, AWP Reuse & 55.8 ppt PFOS",
        subtitle: "Co-optimizing Advanced Water Purification potable reuse replacing Colorado River CAP cutbacks, Tempe 55.8 ppt PFOS / Phoenix 7.0 ppb arsenic polishing, and cutting 553 L/d use across 2,578,600 residents.",
        population: 2_578_600,
        households: 1_010_000.0,
        baseline_home_use_lpd: 553.0,
        target_home_use_lpd: 335.0,
        raw_contaminant_val: 55.8,
        contaminant_name: "Tempe PFOS",
        contaminant_unit: "ppt",
        contaminant_bar: 3.20,
        contaminant_holdout_bar: 4.80,
        regional_demand_mgd: 180.0,
        surface_base_mgd: 95.0,
        trunk_miles: 32.0,
        awwa_pipes_in: [60.0, 72.0, 84.0, 96.0, 108.0],
        grant_share: 0.38,
        grant_label: "38% AZ WIFA + USBR Colorado River Conservation + EPA WIFIA",
        baseline_capex_m: 3_650.0,
        baseline_om_m: 86.0,
        existing_om_offset_m: 28.0,
        reuse_base_capex_m: 920.0,
        reuse_slope_capex_m: 10.2,
        polish_base_capex_m: 290.0,
        polish_slope_capex_m: 12.5,
        xeri_capex_m: 220.0,
        bill_cap_usd: 12.50,
        min_capex_savings_m: 450.0,
        min_npv_savings_m: 950.0,
        siloed_label: "Shrinking Colorado River CAP Supply, 553 L/d Desert Use & Tempe 55.8 ppt PFOS / 70.5 ppt PFHxS",
        siloed_metric_note: "553 L/d AZ Use · Tempe 70.5 ppt PFHxS / 55.8 ppt PFOS · Phoenix 7 ppb Arsenic",
        siloed_summary: "Leaves Valley cities fighting CAP post-2026 cuts with uncoordinated groundwater wells and urban PFAS plumes.",
        naive_label: "Naive Low-Reuse Proxy (Caught by -28% Colorado River CAP Megadrought & PFAS Holdouts)",
        naive_summary: "Falls short under deep Colorado River Tier-3 cuts and skips regional AWP potable reuse + turf bans.",
        gated_prefix: "Goodhart-Gated Valley of the Sun AWP Potable Reuse & CAP-Resilience Spine",
        assumptions_note: "Anchored to Phoenix (1.70M; 7.0 ppb arsenic, 1 vio), Mesa (466k; 5.01 ppb lead, 9.3 ppt PFHxS), Gilbert (248k; 9.8 ppt PFOS / 6.5 ppt PFOA), Tempe (165k; 70.5 ppt PFHxS / 55.8 ppt PFOS / 38.7 ppt PFOA), AZ AWP direct potable reuse rules, 553 L/d use, and 38% WIFA/USBR share.",
        contaminant_note: "RO/AOP/GAC polishing drives Tempe PFOS/PFHxS & Phoenix 7.0 ppb arsenic cleanly below EPA MCLs.",
        drought_label: "Unseen -28% Colorado River CAP & Salt/Verde Megadrought Coverage",
        drought_note: "Regional AWP direct potable reuse, Bartlett Dam/ASR & xeriscape sustain >=100% Valley supply.",
    };

    let tucson_rural = PfasAopHubSpec {
        state_id: "arizona",
        model_id: "az_tucson_pfas_rural_arsenic",
        case_study: "tucson_pfas_plume_and_rural_az_arsenic",
        title: "Tucson Basin AFFF Plume & Rural Arizona (Tucson & 70 Failing CWS): PFAS & Outside-AMA Arsenic",
        subtitle: "Co-optimizing TARP/Northwest GAC+IX for Tucson's military AFFF PFAS plume and centralized arsenic treatment curing 70 failing / 48 serious-violator rural Arizona systems across 750,000 anchor residents.",
        population: 750_000,
        households: 310_000.0,
        raw_primary_pfas_ppt: 32.0,
        primary_pfas_name: "Tucson AFFF PFOS/PFOA",
        raw_secondary_val: 14.0,
        secondary_name: "Rural AZ Arsenic",
        secondary_unit: "ppb",
        secondary_bar: 2.00,
        secondary_holdout_bar: 3.20,
        blending_flow_mgd: 46.0,
        trunk_miles: 22.0,
        awwa_pipes_in: [36.0, 42.0, 48.0, 54.0, 60.0],
        grant_share: 0.56,
        grant_label: "56% DoD/ANG AFFF Recovery + AZ WIFA + ADEQ BIL EC/Disadvantaged",
        baseline_capex_m: 880.0,
        baseline_om_m: 34.0,
        existing_om_offset_m: 15.0,
        gac_base_capex_m: 145.0,
        gac_slope_capex_m: 5.8,
        aop_base_capex_m: 92.0,
        aop_slope_capex_m: 6.8,
        cure_capex_m: 130.0,
        bill_cap_usd: 9.50,
        min_capex_savings_m: 140.0,
        min_npv_savings_m: 250.0,
        siloed_label: "Tucson Airport/ANG AFFF Plume, 25 AZ PFAS CWS (1.04M Pop) & 70 Rural Arsenic Violators",
        siloed_metric_note: "1.04M AZ PFAS Pop · 70 Failing CWS (7.6%) · 48 Serious Violators",
        siloed_summary: "Leaves rural outside-AMA basins mining depleting aquifers while 48 serious violators fail arsenic rules.",
        naive_label: "Naive Thin-Bed Proxy (Caught by +50% AFFF Plume & +40% Deep-Well Arsenic Holdouts)",
        naive_summary: "Allows Tucson AFFF breakthrough and leaves 48 rural serious violators above EPA's 10 ppb arsenic MCL.",
        gated_prefix: "Goodhart-Gated Tucson TARP/PFAS & Rural Arizona Arsenic Hub",
        assumptions_note: "Anchored to Tucson Water (750k; TARP/Northwest AFFF PFAS remediation & reclaimed-water leadership), 25/152 AZ PFAS utilities (1.04M pop), 70 failing rural CWS / 48 SVs, outside-AMA groundwater reform, and 56% DoD/WIFA/ADEQ share.",
        primary_note: "Pooled 20-min GAC+IX slashes Tucson AFFF plumes >3x below EPA's 4.0 ppt PFAS MCL.",
        secondary_note: "Centralized adsorptive media & IX cuts rural Arizona arsenic >5x below EPA's 10 ppb legal ceiling.",
        cure_label: "70 Failing Rural AZ CWS / 48 Serious Violators & Outside-AMA Aquifer Reform",
        cure_note: "Pairs Tucson TARP plume containment with WIFA rural arsenic consolidation and rural groundwater protection.",
        holdout_pfas_label: "Unseen +50% Tucson Airport/ANG AFFF Plume Surge (48.0 ppt Raw)",
        holdout_sec_label: "Unseen +40% Deep-Aquifer Natural Arsenic Spike (19.6 ppb Raw)",
    };

    vec![
        CorridorSpec::AridReuseBrackish(Box::new(phoenix_valley)),
        CorridorSpec::PfasAopHub(Box::new(tucson_rural)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
