//! Priority #41 Oklahoma L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    AridReuseBrackishSpec, PfasAopHubSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let central_ok = AridReuseBrackishSpec {
        state_id: "oklahoma",
        model_id: "ok_central_atoka_drought_hub",
        case_study: "central_oklahoma_second_atoka_and_norman",
        title: "Central Oklahoma Drought Backbone (OKC Second Atoka & Norman): Arsenic/Cr6 & Surface Spine",
        subtitle: "Co-optimizing OKC's Second Atoka surface pipeline, Norman Garber-Wellington arsenic/chromium blending, and AMI conservation across 748,868 residents.",
        population: 748_868,
        households: 310_000.0,
        baseline_home_use_lpd: 263.0,
        target_home_use_lpd: 175.0,
        raw_contaminant_val: 12.0,
        contaminant_name: "Garber-Wellington Arsenic",
        contaminant_unit: "ppb",
        contaminant_bar: 2.20,
        contaminant_holdout_bar: 3.50,
        regional_demand_mgd: 75.0,
        surface_base_mgd: 40.0,
        trunk_miles: 26.0,
        awwa_pipes_in: [42.0, 48.0, 54.0, 60.0, 72.0],
        grant_share: 0.44,
        grant_label: "44% OWRB FAP/BIL + EPA WIFIA Second Atoka Loan",
        baseline_capex_m: 1_120.0,
        baseline_om_m: 36.0,
        existing_om_offset_m: 14.0,
        reuse_base_capex_m: 260.0,
        reuse_slope_capex_m: 6.2,
        polish_base_capex_m: 96.0,
        polish_slope_capex_m: 4.2,
        xeri_capex_m: 68.0,
        bill_cap_usd: 10.50,
        min_capex_savings_m: 150.0,
        min_npv_savings_m: 300.0,
        siloed_label: "Garber-Wellington Arsenic/Chromium Overdraft & Single-Pipeline OKC Drought Risk",
        siloed_metric_note: "Norman SDWIS Vio · $13.1B OK Backlog · 70.7% Impaired Waters",
        siloed_summary: "Leaves Norman and suburban towns pumping arsenic/Cr6 groundwater while OKC relies on one aging Atoka pipe.",
        naive_label: "Naive Low-Reuse Proxy (Caught by -28% Southern Plains Drought & Arsenic Holdouts)",
        naive_summary: "Fails multi-year plains drought resilience and skips Norman potable reuse/blending.",
        gated_prefix: "Goodhart-Gated Central Oklahoma Atoka & Reuse Spine",
        assumptions_note: "Anchored to Oklahoma City (644k; Second Atoka 100-mile pipeline), Norman (105k; 1 SDWIS vio, Garber-Wellington arsenic/Cr6 & potable reuse pilot), 263 L/d use, and 44% OWRB/WIFIA share.",
        contaminant_note: "Surface blending + IX/RO polishing holds Garber-Wellington arsenic & chromium-6 >4x under federal bars.",
        drought_label: "Unseen -28% Southern Plains Multi-Year Drought Coverage",
        drought_note: "Second Atoka redundancy, potable reuse & AMI conservation sustain >=100% Central OK supply.",
    };

    let tulsa_ne = PfasAopHubSpec {
        state_id: "oklahoma",
        model_id: "ok_tulsa_ne_pfas_rural_hub",
        case_study: "tulsa_ne_ok_and_rural_water_districts",
        title: "Northeast Oklahoma Hubs (Tulsa, Broken Arrow & Stillwater): 51.3 ppt PFOS & 101 Rural Violators",
        subtitle: "Co-optimizing pooled GAC+IX & UV-AOP slashing Broken Arrow 51.3 ppt PFOS / 15.2 ppt PFHxS and Stillwater 8.6 ppt PFOS while consolidating 101 failing rural Oklahoma CWS across 582,330 residents.",
        population: 582_330,
        households: 240_000.0,
        raw_primary_pfas_ppt: 51.3,
        primary_pfas_name: "Broken Arrow PFOS",
        raw_secondary_val: 15.2,
        secondary_name: "Broken Arrow PFHxS",
        secondary_unit: "ppt",
        secondary_bar: 2.20,
        secondary_holdout_bar: 3.50,
        blending_flow_mgd: 42.0,
        trunk_miles: 20.0,
        awwa_pipes_in: [36.0, 42.0, 48.0, 54.0, 60.0],
        grant_share: 0.56,
        grant_label: "56% ODEQ/OWRB BIL EC + Rural Water District Consolidation",
        baseline_capex_m: 790.0,
        baseline_om_m: 32.0,
        existing_om_offset_m: 14.0,
        gac_base_capex_m: 150.0,
        gac_slope_capex_m: 5.4,
        aop_base_capex_m: 82.0,
        aop_slope_capex_m: 6.2,
        cure_capex_m: 95.0,
        bill_cap_usd: 12.50,
        min_capex_savings_m: 90.0,
        min_npv_savings_m: 200.0,
        siloed_label: "Broken Arrow 51.3 ppt PFOS, Stillwater Vio & 101 Failing Rural OK Water Districts",
        siloed_metric_note: "Broken Arrow 51.3 ppt PFOS · 101 OK Violators (11.2%) · 46 SVs",
        siloed_summary: "Forces Verdigris/Arkansas River suburbs & tiny rural water districts into redundant skids and chronic DBP failures.",
        naive_label: "Naive Thin-Bed Proxy (Caught by +50% Verdigris PFOS & +40% PFHxS Holdouts)",
        naive_summary: "Breaks through EPA's 4.0 ppt PFOS & 10.0 ppt PFHxS MCLs and leaves 46 serious violators unfixed.",
        gated_prefix: "Goodhart-Gated Tulsa & Northeast Oklahoma PFAS/Rural Hub",
        assumptions_note: "Anchored to Tulsa (413k; 1.53 ppb lead), Broken Arrow (116k; 51.3 ppt PFOS / 15.2 ppt PFHxS on Verdigris River), Stillwater (53k; 8.6 ppt PFOS / 6.4 ppt PFHxS / 1 vio), 101 failing OK CWS / 46 SVs, and 54% ODEQ/OWRB share.",
        primary_note: "Pooled 22-min GAC+IX slashes Broken Arrow's 51.3 ppt PFOS >2.8x below EPA's 4.0 ppt MCL.",
        secondary_note: "Secondary IX/AOP drives 15.2 ppt PFHxS & rural DBP precursors cleanly below federal bars.",
        cure_label: "101 Failing Rural OK CWS / 46 Serious Violators & Wholesale Tie-In Cure",
        cure_note: "Extends Tulsa/regional wholesale contracts & circuit riders to 46 serious-violator rural districts.",
        holdout_pfas_label: "Unseen +50% Low-Flow Verdigris River PFOS Surge (77.0 ppt Raw)",
        holdout_sec_label: "Unseen +40% PFHxS / DBP Precursor Spike (21.3 ppt Raw)",
    };

    vec![
        CorridorSpec::AridReuseBrackish(Box::new(central_ok)),
        CorridorSpec::PfasAopHub(Box::new(tulsa_ne)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
