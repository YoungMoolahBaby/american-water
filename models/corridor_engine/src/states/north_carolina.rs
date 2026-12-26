//! Priority #30 North Carolina L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, PfasAopHubSpec};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let cape_fear = PfasAopHubSpec {
        state_id: "north_carolina",
        model_id: "nc_cape_fear_haw_pfas",
        case_study: "cape_fear_haw_river_pfas_corridor",
        title: "Cape Fear & Haw River PFAS Corridor (Greensboro & Fayetteville): Basin GAC+IX & AOP",
        subtitle: "Co-optimizing pooled GAC+IX & 1,4-dioxane UV-AOP for Greensboro 35.6 ppt PFOS & Fayetteville 21.8 ppt PFOS / 11 ppt PFOA alongside upstream source control across 546,029 residents.",
        population: 546_029,
        households: 225_000.0,
        raw_primary_pfas_ppt: 35.6,
        primary_pfas_name: "PFOS/PFOA/GenX",
        raw_secondary_val: 19.1,
        secondary_name: "PFHxS & 1,4-Dioxane",
        secondary_unit: "ppt",
        secondary_bar: 2.20,
        secondary_holdout_bar: 3.50,
        blending_flow_mgd: 42.0,
        trunk_miles: 18.0,
        awwa_pipes_in: [42.0, 48.0, 54.0, 60.0, 72.0],
        grant_share: 0.54,
        grant_label: "54% NC SWIA BIL EC + Chemours/3M Settlement",
        baseline_capex_m: 725.0,
        baseline_om_m: 29.5,
        existing_om_offset_m: 14.0,
        gac_base_capex_m: 125.0,
        gac_slope_capex_m: 5.5,
        aop_base_capex_m: 78.0,
        aop_slope_capex_m: 6.2,
        cure_capex_m: 64.0,
        bill_cap_usd: 12.50,
        min_capex_savings_m: 110.0,
        min_npv_savings_m: 190.0,
        siloed_label: "Plant-by-Plant Cape Fear & Haw River GAC/AOP Without Basin Source Control",
        siloed_metric_note: "Greensboro 35.6 ppt PFOS · Fayetteville 21.8 ppt PFOS · 46.4% NC",
        siloed_summary: "Forces downstream Cape Fear utilities to absorb unchecked industrial PFAS & 1,4-dioxane discharges.",
        naive_label: "Naive Thin-Bed Proxy (Caught by +50% Cape Fear PFOS & +40% 1,4-Dioxane Holdouts)",
        naive_summary: "Under-sizes Greensboro/Fayetteville GAC beds and skips UV-AOP & basin NPDES pretreatment.",
        gated_prefix: "Goodhart-Gated Cape Fear & Haw River Basin Hub",
        assumptions_note: "Anchored to Greensboro (320k; 35.6 ppt PFOS / 16.8 ppt PFHxS / 5.6 ppt PFOA), Fayetteville PWC (226k; 21.8 ppt PFOS / 19.1 ppt PFHxS / 11.0 ppt PFOA), 117/289 NC PFAS utilities (4.15M = 46.4% tested), and 48% SWIA/settlement share.",
        primary_note: "Pooled GAC+IX cuts Greensboro (35.6 ppt) & Fayetteville (21.8 ppt) PFOS >3x below EPA's 4 ppt MCL.",
        secondary_note: "UV-AOP + IX strips 1,4-dioxane & PFHxS cleanly below EPA 2029 & health advisory bars.",
        cure_label: "NCDEQ Binding Industrial PFAS/1,4-Dioxane NPDES Source Control",
        cure_note: "Stops upstream textile/fluorochemical discharges from exhausting municipal carbon beds.",
        holdout_pfas_label: "Unseen +50% Low-Flow Cape Fear / Haw River PFOS Surge (53.4 ppt Raw)",
        holdout_sec_label: "Unseen +40% Industrial 1,4-Dioxane / PFHxS Plume Spike (26.7 ppt Raw)",
    };

    let piedmont = PfasAopHubSpec {
        state_id: "north_carolina",
        model_id: "nc_piedmont_viable_utility",
        case_study: "piedmont_crescent_growth_corridor",
        title: "Piedmont Crescent Growth Hubs (Charlotte 230 MGD, Raleigh & Durham): Mergers & PFAS",
        subtitle: "Co-optimizing Charlotte/Raleigh/Durham GAC+IX (5.8 ppt PFOS) and Viable Utility Reserve mergers curing 49 distressed rural NC systems across 2,189,775 residents.",
        population: 2_189_775,
        households: 895_000.0,
        raw_primary_pfas_ppt: 5.8,
        primary_pfas_name: "PFOS/PFOA",
        raw_secondary_val: 58.0,
        secondary_name: "Piedmont Reservoir DBP",
        secondary_unit: "ppb",
        secondary_bar: 26.0,
        secondary_holdout_bar: 42.0,
        blending_flow_mgd: 72.0,
        trunk_miles: 22.0,
        awwa_pipes_in: [48.0, 54.0, 60.0, 72.0, 84.0],
        grant_share: 0.40,
        grant_label: "40% NC Viable Utility Reserve + BIL EC + WIFIA",
        baseline_capex_m: 1380.0,
        baseline_om_m: 44.0,
        existing_om_offset_m: 16.0,
        gac_base_capex_m: 245.0,
        gac_slope_capex_m: 8.5,
        aop_base_capex_m: 145.0,
        aop_slope_capex_m: 9.5,
        cure_capex_m: 175.0,
        bill_cap_usd: 7.00,
        min_capex_savings_m: 260.0,
        min_npv_savings_m: 450.0,
        siloed_label: "Distressed Small Piedmont Towns Struggling Outside Charlotte/Raleigh/Durham Hubs",
        siloed_metric_note: "49 Failing NC CWS · Durham 5.8 / Raleigh 5.6 ppt PFOS · $41.1B",
        siloed_summary: "Leaves 1,982 fragmented NC utilities facing $41.1B capital need without Viable Utility mergers.",
        naive_label: "Naive Thin-Bed Proxy (Caught by +50% Reservoir PFAS & +40% DBP Surge Holdouts)",
        naive_summary: "Under-sizes Raleigh/Durham PFAS beds and skips Viable Utility rural town consolidations.",
        gated_prefix: "Goodhart-Gated Piedmont Crescent Viable Utility Hub",
        assumptions_note: "Anchored to Charlotte (1.21M; 230 MGD hub), Raleigh (650k; 5.6 ppt PFOS), Durham (333k; 5.8 ppt PFOS / 4.1 ppt PFOA), 49 failing NC CWS across 1,982 utilities, and 40% Viable Utility Reserve/BIL share.",
        primary_note: "Regional GAC+IX cuts Durham (5.8 ppt) & Raleigh (5.6 ppt) PFOS cleanly >3x below EPA's 4 ppt MCL.",
        secondary_note: "Pre-oxidation + GAC controls warm-season Piedmont reservoir TTHM/HAA5 well below federal limits.",
        cure_label: "NC Viable Utility Reserve Consolidation for 49 Failing Rural CWS",
        cure_note: "Extends Charlotte/Raleigh/Durham wholesale scale into distressed rural Piedmont towns.",
        holdout_pfas_label: "Unseen +50% Neuse/Falls Lake Low-Flow PFOS Surge (8.7 ppt Raw)",
        holdout_sec_label: "Unseen +40% Warm-Season Piedmont Reservoir DBP Spike (81.2 ppb Raw)",
    };

    vec![
        CorridorSpec::PfasAopHub(Box::new(cape_fear)),
        CorridorSpec::PfasAopHub(Box::new(piedmont)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
