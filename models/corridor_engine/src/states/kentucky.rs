//! Priority #46 Kentucky L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    PfasAopHubSpec, RuralConsolidationSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let golden_triangle = PfasAopHubSpec {
        state_id: "kentucky",
        model_id: "ky_golden_triangle_ohio_pfas",
        case_study: "golden_triangle_ohio_river_regional_backbone",
        title: "Kentucky Golden Triangle (Louisville, Lexington, Northern KY, Hardin & Georgetown): Ohio River PFAS",
        subtitle: "Co-optimizing pooled GAC+IX & LSLR slashing Georgetown 12.0 ppt PFOS / 9.3 ppt PFOA, Louisville 7.5 ppt PFOA, and Hardin 6.0 ppb lead across 1,856,922 residents (40% of Kentucky).",
        population: 1_856_922,
        households: 770_000.0,
        raw_primary_pfas_ppt: 12.0,
        primary_pfas_name: "Ohio/Bluegrass PFOS/PFOA",
        raw_secondary_val: 6.0,
        secondary_name: "Hardin/Georgetown Lead",
        secondary_unit: "ppb",
        secondary_bar: 1.60,
        secondary_holdout_bar: 2.60,
        blending_flow_mgd: 85.0,
        trunk_miles: 24.0,
        awwa_pipes_in: [54.0, 60.0, 72.0, 84.0, 96.0],
        grant_share: 0.44,
        grant_label: "44% KY KIA Cleaner Water + BIL EC/LSLR + PFAS Settlement",
        baseline_capex_m: 1_380.0,
        baseline_om_m: 46.0,
        existing_om_offset_m: 18.0,
        gac_base_capex_m: 240.0,
        gac_slope_capex_m: 9.5,
        aop_base_capex_m: 140.0,
        aop_slope_capex_m: 10.5,
        cure_capex_m: 175.0,
        bill_cap_usd: 6.50,
        min_capex_savings_m: 220.0,
        min_npv_savings_m: 450.0,
        siloed_label: "32 KY PFAS Utilities (1.34M Pop / 27.7% Tested) & 36,093 Legacy Lead Lines",
        siloed_metric_note: "1.34M KY PFAS Pop · Georgetown 12 ppt PFOS · Hardin 6 ppb Lead",
        siloed_summary: "Forces Ohio River and Bluegrass karst utilities into separate GAC beds without pooled reactivation.",
        naive_label: "Naive Thin-Bed Proxy (Caught by +50% Ohio River PFOS/PFOA & +40% Lead Holdouts)",
        naive_summary: "Breaks through EPA's 4.0 ppt PFAS MCL during low-flow Ohio River periods and delays Hardin/Georgetown LSLR.",
        gated_prefix: "Goodhart-Gated Kentucky Golden Triangle PFAS & LSLR Hub",
        assumptions_note: "Anchored to Louisville Water (807k; 7.5 ppt PFOA, 300 MGD), Lexington KY American (669k), Northern KY NKWD (260k), Hardin County WD #2 (76k; 6.0 ppb lead / 6.2 ppt PFOA), Georgetown (45k; 12.0 ppt PFOS / 9.3 ppt PFOA / 5.0 ppb lead), 32 KY PFAS CWS, and 44% KIA/settlement share.",
        primary_note: "Pooled GAC+IX & Louisville riverbed filtration hold Ohio River/Bluegrass PFAS >3x below EPA's 4.0 ppt MCL.",
        secondary_note: "Accelerated LSLR & karst OCCT cuts Hardin (6.0 ppb) & Georgetown (5.0 ppb) lead well under Dutch 5.0 ppb.",
        cure_label: "32-Utility Statewide PFAS Pooling & 36,093-Line Full-LSLR Readiness",
        cure_note: "Scales Louisville/NKWD/Lexington technical muscle across Bluegrass karst & Ohio River systems.",
        holdout_pfas_label: "Unseen +50% Low-Flow Ohio River / Karst PFAS Surge (18.0 ppt Raw)",
        holdout_sec_label: "Unseen +40% Street-Work Lead Disturbance Spike (8.4 ppb Raw)",
    };

    let eastern_ky = RuralConsolidationSpec {
        state_id: "kentucky",
        model_id: "ky_eastern_appalachian_districts",
        case_study: "eastern_kentucky_coalfield_small_systems",
        title: "Eastern Kentucky Appalachian Water Districts: 40–60% Water Loss, Flood Hardening & Consolidation",
        subtitle: "Co-optimizing DMA pipe-loss turnaround (slashing 40–60% coalfield leaks), 48-hr flood-hardened clearwells, and regional water-district mergers across 185,000 Appalachian residents.",
        population: 185_000,
        households: 78_000.0,
        raw_contaminant_val: 88.0,
        contaminant_name: "Appalachian TTHM/Flood Turbidity",
        contaminant_unit: "ppb",
        contaminant_bar: 28.0,
        contaminant_holdout_bar: 45.0,
        transfer_mgd: 20.0,
        trunk_miles: 18.0,
        awwa_pipes_in: [24.0, 30.0, 36.0, 42.0, 48.0],
        storage_target_hr: 48.0,
        grant_share: 0.78,
        grant_label: "78% KY KIA Cleaner Water + FEMA 2022 Flood + ARC/USDA",
        baseline_capex_m: 490.0,
        baseline_om_m: 23.0,
        existing_om_offset_m: 10.0,
        treat_base_capex_m: 92.0,
        treat_slope_capex_m: 4.0,
        storage_slope_capex_m: 1.5,
        cure_capex_m: 76.0,
        bill_cap_usd: 12.50,
        min_capex_savings_m: 70.0,
        min_npv_savings_m: 150.0,
        siloed_label: "Coalfield Water Districts Losing 40-60% Treated Water & Repeat Flood Outages",
        siloed_metric_note: "40-60% Coalfield Water Loss · $15.3B KY Backlog · 68.1% Impaired",
        siloed_summary: "Drains scarce rural revenue pumping treated water into fractured mine-subsidence mains.",
        naive_label: "Naive Low-Storage Proxy (Caught by +50% Flood Turbidity/DBP & Outage Holdouts)",
        naive_summary: "Leaves hollow/ridge systems vulnerable to repeat 2022-scale flash floods and unfixed 50% leaks.",
        gated_prefix: "Goodhart-Gated Eastern Kentucky Appalachian Regional Hub",
        assumptions_note: "Anchored to Eastern Kentucky coalfield water districts (Martin, Knott, Letcher, Perry, Breathitt corridors; 40-60% PSC-documented water loss & 2022 flood rebuilds), $15.3B KY backlog, and 78% KIA/FEMA/ARC share.",
        contaminant_note: "Upgraded clarification & GAC cuts warm-season mountain TTHM >2.5x below EPA's 80 ppb ceiling.",
        storage_label: "Elevated Flood-Hardened Clearwell & N+1 Generator Autonomy",
        storage_note: "Protects Appalachian water plants above 500-year hollow floodplains with backup power.",
        cure_label: "KY PSC Water-Loss Turnaround (50% -> <15%), District Mergers & 3-SV Cure",
        cure_note: "Pairs KY PSC water-loss surcharges with KIA grant-backed regional water-district consolidations.",
        holdout_contam_label: "Unseen +50% Flash-Flood Turbidity / DBP Surge (132.0 ppb Raw)",
        holdout_outage_label: "Unseen Multi-Day Mountain Flood Power-Outage Autonomy (+25% Draw)",
    };

    vec![
        CorridorSpec::PfasAopHub(Box::new(golden_triangle)),
        CorridorSpec::RuralConsolidation(Box::new(eastern_ky)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
