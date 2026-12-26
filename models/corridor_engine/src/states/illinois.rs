//! Priority #34 Illinois L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    MetroRedundancyLslrSpec, PfasAopHubSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let chicagoland = MetroRedundancyLslrSpec {
        state_id: "illinois",
        model_id: "il_chicagoland_lake_lslr",
        case_study: "chicago_grand_prairie_joliet_and_lslr",
        title: "Chicagoland Lake Michigan Backbone (Chicago, Aurora & Joliet): 632k Lead Lines & Grand Prairie",
        subtitle: "Co-optimizing the Grand Prairie Lake Michigan pipeline replacing Joliet's collapsing sandstone aquifer and pooled block LSLR across Chicago (6.4 ppb), Joliet (6.53 ppb) & Aurora (25.7 ppb outlier) for 3,064,308 residents.",
        population: 3_064_308,
        households: 1_220_000.0,
        raw_lead_ppb: 13.0,
        outage_demand_mgd: 210.0,
        base_backup_mgd: 125.0,
        trunk_miles: 32.0,
        awwa_pipes_in: [60.0, 72.0, 84.0, 96.0, 108.0],
        grant_share: 0.42,
        grant_label: "42% IEPA BIL LSLR + EPA WIFIA Grand Prairie Loan",
        baseline_capex_m: 4_850.0,
        baseline_om_m: 92.0,
        existing_om_offset_m: 28.0,
        backup_base_capex_m: 680.0,
        backup_slope_capex_m: 3.2,
        lslr_base_capex_m: 1_950.0,
        lslr_accel_capex_m: 290.0,
        occt_leak_capex_m: 340.0,
        bill_cap_usd: 14.50,
        min_capex_savings_m: 450.0,
        min_npv_savings_m: 900.0,
        siloed_label: "Overdrafted Joliet Sandstone Wells & 400k+ Chicago/Aurora Lead Lines on 40-Yr Pace",
        siloed_metric_note: "631,642 IL Lead Lines (#1 U.S.) · Aurora 25.7 ppb / Chicago 6.4 ppb",
        siloed_summary: "Leaves Joliet facing aquifer dewatering by 2030 while piecemeal LSLR stretches past 2060.",
        naive_label: "Naive Slow-LSLR Proxy (Caught by Aquifer-Outage & Excavation Lead Holdouts)",
        naive_summary: "Leaves Chicagoland taps above Dutch 5 ppb / EPA 10 ppb bars and undersizes Lake Michigan transfer.",
        gated_prefix: "Goodhart-Gated Chicagoland Lake Michigan & Block-LSLR Grid",
        assumptions_note: "Anchored to Chicago (2.72M; 6.4 ppb lead, ~400k lead lines), Aurora (183k; 25.7 ppb severe lead hotspot), Joliet (160k; 6.53 ppb lead, 1 SDWIS vio, Grand Prairie Lake Michigan pipeline), 13.0 ppb corridor composite peak (reflecting Aurora 25.7 ppb remediation priority), 631,642 IL lead lines, and 42% IEPA/WIFIA share.",
        lead_note: "Pooled block-by-block full LSLR + OCCT cuts corridor lead (including Aurora's 25.7 ppb hotspot) >5x under 2.3 ppb.",
        outage_label: "Unseen -28% Deep-Sandstone Dewatering & Lake Intake Bypass Coverage",
        outage_note: "Grand Prairie Lake Michigan spine & Jardine/Sawyer backup sustain >=100% regional delivery.",
        occt_label: "Chicago/Aurora/Joliet OCCT Stabilization & DMA Leak Reduction",
        occt_note: "Pairs Lake Michigan water-quality blending with full orthophosphate stabilization & leak cuts.",
    };

    let downstate = PfasAopHubSpec {
        state_id: "illinois",
        model_id: "il_downstate_pfas_lead_hub",
        case_study: "downstate_illinois_pfas_and_nitrate_corridors",
        title: "Downstate & Northern Illinois Hubs (Peoria & Rockford): PFAS, 11 ppb Lead & 73 Failing CWS",
        subtitle: "Co-optimizing pooled GAC+IX & secondary polishing for Peoria (11.0 ppb lead / 6.5 ppt PFOS), Rockford (10.0 ppb lead / 6.6 ppt PFHxS), and 73 failing rural Illinois systems across 284,626 anchor residents.",
        population: 284_626,
        households: 122_000.0,
        raw_primary_pfas_ppt: 6.6,
        primary_pfas_name: "PFOS/PFHxS",
        raw_secondary_val: 11.0,
        secondary_name: "Peoria/Rockford Lead",
        secondary_unit: "ppb",
        secondary_bar: 2.20,
        secondary_holdout_bar: 3.50,
        blending_flow_mgd: 24.0,
        trunk_miles: 16.0,
        awwa_pipes_in: [30.0, 36.0, 42.0, 48.0, 54.0],
        grant_share: 0.56,
        grant_label: "56% IEPA BIL EC/LSLR + 3M/DuPont PFAS Settlement",
        baseline_capex_m: 440.0,
        baseline_om_m: 23.0,
        existing_om_offset_m: 12.5,
        gac_base_capex_m: 72.0,
        gac_slope_capex_m: 3.2,
        aop_base_capex_m: 42.0,
        aop_slope_capex_m: 3.8,
        cure_capex_m: 56.0,
        bill_cap_usd: 14.00,
        min_capex_savings_m: 70.0,
        min_npv_savings_m: 140.0,
        siloed_label: "Peoria/Rockford Industrial PFAS & 10-11 ppb Lead Plus 73 Violating Rural CWS",
        siloed_metric_note: "Peoria 11 ppb Lead / 6.5 ppt PFOS · Rockford 10 ppb Lead · 38 IL SVs",
        siloed_summary: "Forces downstate Illinois towns to build duplicate PFAS/nitrate skids while 38 serious violators persist.",
        naive_label: "Naive Thin-Bed Proxy (Caught by +50% Groundwater PFAS & Nitrate/Lead Holdouts)",
        naive_summary: "Breaks through EPA's 4.0 ppt PFOS MCL and skips downstate LSLR & rural consolidation.",
        gated_prefix: "Goodhart-Gated Downstate Illinois PFAS & Compliance Hub",
        assumptions_note: "Anchored to Peoria IL American (138k; 11.0 ppb lead / 6.5 ppt PFOS), Rockford (147k; 10.0 ppb lead / 6.6 ppt PFHxS), 29/487 IL PFAS CWS (517k pop), 73 failing CWS / 38 SVs, and 50% IEPA/settlement share.",
        primary_note: "Pooled GAC+IX holds Peoria (6.5 ppt PFOS) & Rockford (6.6 ppt PFHxS) >3x under EPA's 4.0 ppt MCL.",
        secondary_note: "Combined OCCT/LSLR & nitrate blending drives Peoria/Rockford lead and spring ag nitrate well under health bars.",
        cure_label: "73 Failing Downstate CWS / 38 Serious Violators & LSLR Readiness",
        cure_note: "Pairs Peoria/Rockford anchor labs with regional consolidation for 38 serious-violator rural systems.",
        holdout_pfas_label: "Unseen +50% Industrial Aquifer PFAS Plume Surge (9.9 ppt Raw)",
        holdout_sec_label: "Unseen +40% Excavation Lead Disturbance Spike (15.4 ppb Raw)",
    };

    vec![
        CorridorSpec::MetroRedundancyLslr(Box::new(chicagoland)),
        CorridorSpec::PfasAopHub(Box::new(downstate)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
