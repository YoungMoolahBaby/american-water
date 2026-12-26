//! Priority #26 California L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    AridReuseBrackishSpec, PfasAopHubSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let socal_reuse = AridReuseBrackishSpec {
        state_id: "california",
        model_id: "ca_socal_pure_water_reuse",
        case_study: "socal_imported_water_vs_pure_water_reuse",
        title: "Southern California Mega-Basin (LA, MWD & San Diego): Pure Water Reuse & Drought Hub",
        subtitle: "Co-optimizing Pure Water SoCal & Pure Water San Diego potable reuse (scaling CA from 24% reuse toward Israel's 87%), urban PFAS/organics polishing, and 324 L/d conservation across 5,284,503 residents.",
        population: 5_284_503,
        households: 1_950_000.0,
        baseline_home_use_lpd: 324.0,
        target_home_use_lpd: 205.0,
        raw_contaminant_val: 14.5,
        contaminant_name: "SoCal Basin PFAS/Organics",
        contaminant_unit: "ppt",
        contaminant_bar: 1.35,
        contaminant_holdout_bar: 2.15,
        regional_demand_mgd: 260.0,
        surface_base_mgd: 140.0,
        trunk_miles: 24.0,
        awwa_pipes_in: [84.0, 96.0, 108.0, 120.0, 132.0],
        grant_share: 0.35,
        grant_label: "35% USBR WaterSMART + CA Prop 4 + EPA WIFIA",
        baseline_capex_m: 6200.0,
        baseline_om_m: 148.0,
        existing_om_offset_m: 52.0,
        reuse_base_capex_m: 1450.0,
        reuse_slope_capex_m: 12.5,
        polish_base_capex_m: 420.0,
        polish_slope_capex_m: 16.0,
        xeri_capex_m: 380.0,
        bill_cap_usd: 14.50,
        min_capex_savings_m: 1000.0,
        min_npv_savings_m: 1800.0,
        siloed_label: "Volatile Colorado River/Bay-Delta Imports + Solo Coastal Desal & Wellhead Fixes",
        siloed_metric_note: "324 L/d Arid Use · 24% Reuse · $149B #1 U.S. Backlog",
        siloed_summary: "Leaves Southern California exposed to Colorado River cutbacks and expensive isolated coastal desal.",
        naive_label: "Naive Low-Reuse Proxy (Caught by -28% Colorado/Delta Megadrought & Basin PFAS Holdouts)",
        naive_summary: "Delays Pure Water potable reuse, turf removal & basin PFAS polishing.",
        gated_prefix: "Goodhart-Gated Southern California Pure Water Backbone",
        assumptions_note: "Anchored to LADWP (3.88M; 3.9 ppb lead), San Diego (1.41M), MWD Pure Water SoCal & Pure Water SD ($21.4B-$26.4B long-range anchors), CA 24% reuse & 8.5% water loss, 324 L/d arid use, and 35% WaterSMART/WIFIA/state bond share.",
        contaminant_note: "RO/AOP + GAC polishing holds basin PFAS & trace organics cleanly >3x below EPA's 4.0 ppt MCL.",
        drought_label: "Unseen -28% Colorado River & Bay-Delta Simultaneous Megadrought Coverage",
        drought_note: "Drought-proof Pure Water potable reuse + turf conservation hold >=100% SoCal supply.",
    };

    let cv_bay_pfas = PfasAopHubSpec {
        state_id: "california",
        model_id: "ca_central_valley_bay_pfas",
        case_study: "central_valley_and_bay_area_consolidation",
        title: "Central Valley & Bay Area Hubs (Fresno, Sacramento & San Jose): 41 ppt PFAS & 505 Failing CWS",
        subtitle: "Co-optimizing pooled GAC+IX for Sacramento 41.4 ppt PFOS, Fresno 30 ppt PFOS/PFHxS & San Jose 6.2 ppt PFOS, arsenic/nitrate/1,2,3-TCP consolidation, and SAFER cures across 2,113,869 residents.",
        population: 2_113_869,
        households: 785_000.0,
        raw_primary_pfas_ppt: 41.4,
        primary_pfas_name: "PFOS/PFOA",
        raw_secondary_val: 16.5,
        secondary_name: "Central Valley Nitrate",
        secondary_unit: "ppm",
        secondary_bar: 3.20,
        secondary_holdout_bar: 5.00,
        blending_flow_mgd: 88.0,
        trunk_miles: 24.0,
        awwa_pipes_in: [54.0, 60.0, 72.0, 84.0, 96.0],
        grant_share: 0.45,
        grant_label: "45% CA SAFER Fund + SWRCB BIL EC + Prop 4",
        baseline_capex_m: 1920.0,
        baseline_om_m: 58.0,
        existing_om_offset_m: 20.0,
        gac_base_capex_m: 385.0,
        gac_slope_capex_m: 14.5,
        aop_base_capex_m: 225.0,
        aop_slope_capex_m: 16.0,
        cure_capex_m: 265.0,
        bill_cap_usd: 9.50,
        min_capex_savings_m: 290.0,
        min_npv_savings_m: 550.0,
        siloed_label: "505 Failing Rural Central Valley CWS & Solo Urban PFAS Wellhead Skids",
        siloed_metric_note: "Sacramento 41.4 ppt PFOS · Fresno 30 ppt · 505 Failing CWS",
        siloed_summary: "Leaves hundreds of disadvantaged Central Valley communities on arsenic/nitrate/1,2,3-TCP wells.",
        naive_label: "Naive Thin-Bed Proxy (Caught by +50% PFOS & +40% Central Valley Nitrate Holdouts)",
        naive_summary: "Under-sizes Sacramento/Fresno PFAS beds and skips mandatory SWRCB rural consolidation.",
        gated_prefix: "Goodhart-Gated Central Valley & Bay Consolidation Hub",
        assumptions_note: "Anchored to San Jose (1.04M; 6.2 ppt PFOS + 1 SDWIS vio), Fresno (546k; 30 ppt PFOS/PFHxS / 16 ppt PFOA), Sacramento (528k; 41.4 ppt PFOS / 17.3 ppt PFOA / 19.1 ppt PFHxS), 505 failing CA CWS (11.14M PFAS-exposed CA), and 45% SAFER/BIL share.",
        primary_note: "Pooled GAC+IX slashes Sacramento (41.4 ppt) & Fresno (30 ppt) PFOS cleanly >3x below EPA's 4 ppt MCL.",
        secondary_note: "Centralized IX/RO polishing cuts Central Valley nitrate, arsenic & 1,2,3-TCP safely below health bars.",
        cure_label: "CA SAFER Mandatory Consolidation for 505 Failing Systems & San Jose Cure",
        cure_note: "Ties distressed rural Central Valley systems onto urban/regional hubs with SAFER O&M grants.",
        holdout_pfas_label: "Unseen +50% Urban Groundwater PFOS Surge (62.1 ppt Raw)",
        holdout_sec_label: "Unseen +40% Central Valley Drought Nitrate/Arsenic Spike (23.1 ppm Raw)",
    };

    vec![
        CorridorSpec::AridReuseBrackish(Box::new(socal_reuse)),
        CorridorSpec::PfasAopHub(Box::new(cv_bay_pfas)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
