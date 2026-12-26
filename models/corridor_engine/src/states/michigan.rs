//! Priority #36 Michigan L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    MetroRedundancyLslrSpec, PfasAopHubSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let se_glwa = MetroRedundancyLslrSpec {
        state_id: "michigan",
        model_id: "mi_se_glwa_detroit_flint_lslr",
        case_study: "se_michigan_glwa_and_flint_detroit_lslr",
        title: "Southeast Michigan GLWA Grid (Detroit & Flint): Full Lead-Line Elimination & 120-In Backup",
        subtitle: "Co-optimizing GLWA transmission redundancy, permanent Great Lakes OCCT, and accelerated block LSLR cutting Detroit (8.0 ppb) & Flint (6.0 ppb) lead across 720,000 anchor residents.",
        population: 720_000,
        households: 310_000.0,
        raw_lead_ppb: 8.0,
        outage_demand_mgd: 95.0,
        base_backup_mgd: 55.0,
        trunk_miles: 20.0,
        awwa_pipes_in: [48.0, 54.0, 60.0, 72.0, 84.0],
        grant_share: 0.54,
        grant_label: "54% EGLE BIL LSLR + MI Clean Water Plan Grants",
        baseline_capex_m: 1_480.0,
        baseline_om_m: 42.0,
        existing_om_offset_m: 16.0,
        backup_base_capex_m: 210.0,
        backup_slope_capex_m: 2.6,
        lslr_base_capex_m: 540.0,
        lslr_accel_capex_m: 85.0,
        occt_leak_capex_m: 135.0,
        bill_cap_usd: 14.50,
        min_capex_savings_m: 100.0,
        min_npv_savings_m: 250.0,
        siloed_label: "Aging 120-In Feeder Vulnerability & 294,388 MI Lead Lines Straining Local Bills",
        siloed_metric_note: "Detroit 8.0 ppb / Flint 6.0 ppb Lead · 294,388 MI Lead Lines",
        siloed_summary: "Leaves low-income Detroit/Flint ratepayers absorbing unfunded state LSLR mandates and feeder-main breaks.",
        naive_label: "Naive Slow-LSLR Proxy (Caught by Feeder-Break Outage & Excavation Lead Holdouts)",
        naive_summary: "Misses Michigan's 2041 full-LSLR mandate and leaves tap lead elevated during main work.",
        gated_prefix: "Goodhart-Gated GLWA Regional Redundancy & Block-LSLR Grid",
        assumptions_note: "Anchored to Detroit DWSD (639k; 8.0 ppb lead, ~80k lead lines), Flint (81k; 6.0 ppb lead, 1 SDWIS vio), GLWA Lake Huron/Detroit River grid, 294,388 MI lead lines, and 54% EGLE/MI Clean Water grant share.",
        lead_note: "Block-by-block zero-fee full LSLR cuts Detroit (8.0 ppb) & Flint (6.0 ppb) >4x below Dutch 5.0 ppb.",
        outage_label: "Unseen -28% Lake Huron 120-In Feeder-Break Outage Coverage",
        outage_note: "Dual GLWA intakes & looped transmission sustain >=100% Detroit/Flint wholesale supply.",
        occt_label: "Permanent Orthophosphate OCCT, DMA Leak Cuts & Affordability Cure",
        occt_note: "Locks in non-corrosive Great Lakes chemistry while funding zero-fee low-income replacements.",
    };

    let west_mid = PfasAopHubSpec {
        state_id: "michigan",
        model_id: "mi_west_mid_pfas_lake_hub",
        case_study: "west_and_mid_michigan_pfas_and_lake_pipelines",
        title: "West & Mid-Michigan Hubs (Grand Rapids, Kalamazoo & Lansing): PFAS, 6.98 ppb Lead & Lake Pipelines",
        subtitle: "Co-optimizing pooled GAC+IX for Kalamazoo's 6.7 ppt PFOS / 4.2 ppt PFHxS, Grand Rapids 6.98 ppb lead LSLR, and Lake Michigan wholesale tie-ins across 665,893 residents.",
        population: 665_893,
        households: 280_000.0,
        raw_primary_pfas_ppt: 6.7,
        primary_pfas_name: "PFOS/PFOA",
        raw_secondary_val: 6.98,
        secondary_name: "Grand Rapids Tap Lead",
        secondary_unit: "ppb",
        secondary_bar: 1.80,
        secondary_holdout_bar: 2.90,
        blending_flow_mgd: 38.0,
        trunk_miles: 20.0,
        awwa_pipes_in: [36.0, 42.0, 48.0, 54.0, 60.0],
        grant_share: 0.50,
        grant_label: "50% EGLE MPART + BIL EC/LSLR Grants",
        baseline_capex_m: 640.0,
        baseline_om_m: 28.0,
        existing_om_offset_m: 14.0,
        gac_base_capex_m: 110.0,
        gac_slope_capex_m: 4.4,
        aop_base_capex_m: 68.0,
        aop_slope_capex_m: 5.2,
        cure_capex_m: 82.0,
        bill_cap_usd: 9.50,
        min_capex_savings_m: 100.0,
        min_npv_savings_m: 200.0,
        siloed_label: "Kalamazoo/West MI Groundwater PFAS Plumes & Grand Rapids 6.98 ppb Lead",
        siloed_metric_note: "Kalamazoo 6.7 ppt PFOS · Grand Rapids 6.98 ppb Lead · 2.6M MI Wells",
        siloed_summary: "Forces small West/Mid-Michigan communities to fight leather/AFFF PFAS plumes alone.",
        naive_label: "Naive Thin-Bed Proxy (Caught by +50% Aquifer PFOS & Lead/PFHxS Holdouts)",
        naive_summary: "Breaks through Michigan's 8/16 ppt & EPA's 4.0 ppt PFAS MCLs under summer pump surge.",
        gated_prefix: "Goodhart-Gated West & Mid-Michigan PFAS & Lake Wholesale Hub",
        assumptions_note: "Anchored to Grand Rapids (307k; 6.98 ppb lead, Lake Michigan pipeline), Kalamazoo (193k; 6.7 ppt PFOS / 4.2 ppt PFHxS / 4.0 ppt PFOA), Lansing BWL (166k), MPART PFAS program, 34 failing CWS, and 50% EGLE share.",
        primary_note: "Pooled GAC+IX cuts Kalamazoo's 6.7 ppt PFOS >4x below EPA's 4.0 ppt & Michigan's 16 ppt MCLs.",
        secondary_note: "Accelerated Grand Rapids LSLR & PFHxS polishing holds taps cleanly under health bars.",
        cure_label: "MPART Groundwater Plume Containment, 34-CWS Cure & Lake Tie-Ins",
        cure_note: "Extends Lake Michigan wholesale & pooled GAC to adjacent PFAS-impacted townships.",
        holdout_pfas_label: "Unseen +50% Glacial-Drift PFOS Plume Surge (10.1 ppt Raw)",
        holdout_sec_label: "Unseen +40% Street-Work Lead Disturbance Surge (9.8 ppb Raw)",
    };

    vec![
        CorridorSpec::MetroRedundancyLslr(Box::new(se_glwa)),
        CorridorSpec::PfasAopHub(Box::new(west_mid)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
