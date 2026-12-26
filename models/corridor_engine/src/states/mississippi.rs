//! Priority #33 Mississippi L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, RuralConsolidationSpec};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let jackson_jxn = RuralConsolidationSpec {
        state_id: "mississippi",
        model_id: "ms_jackson_jxn_turnaround",
        case_study: "jackson_jxn_regional_governance_turnaround",
        title: "Greater Jackson Metro (JXN Water) & Hattiesburg: DBP Cure, Freeze Autonomy & 10.4 ppb Lead",
        subtitle: "Co-optimizing JXN Water's 92 ppb TTHM / 69 ppb HAA5 cure, 48-hr winter-freeze clearwell/generator autonomy, and Hattiesburg's 10.4 ppb lead LSLR across 233,122 residents.",
        population: 233_122,
        households: 96_000.0,
        raw_contaminant_val: 92.0,
        contaminant_name: "Jackson TTHM (DBP)",
        contaminant_unit: "ppb",
        contaminant_bar: 28.0,
        contaminant_holdout_bar: 45.0,
        transfer_mgd: 28.0,
        trunk_miles: 15.0,
        awwa_pipes_in: [30.0, 36.0, 42.0, 48.0, 54.0],
        storage_target_hr: 48.0,
        grant_share: 0.72,
        grant_label: "72% Congressional JXN Water + MSDH BIL LSLR/Disadvantaged",
        baseline_capex_m: 680.0,
        baseline_om_m: 28.0,
        existing_om_offset_m: 10.0,
        treat_base_capex_m: 140.0,
        treat_slope_capex_m: 6.2,
        storage_slope_capex_m: 1.9,
        cure_capex_m: 125.0,
        bill_cap_usd: 14.50,
        min_capex_savings_m: 100.0,
        min_npv_savings_m: 190.0,
        siloed_label: "Municipal Deferred Maintenance, 92 ppb TTHM Collapse & Hattiesburg 10.4 ppb Lead",
        siloed_metric_note: "Jackson 92 ppb TTHM / 69 ppb HAA5 · Hattiesburg 10.4 ppb Lead",
        siloed_summary: "Repeats crisis boil-water patches at O.B. Curtis while leaving Hattiesburg above EPA's 2027 10 ppb lead bar.",
        naive_label: "Naive Low-Storage Proxy (Caught by +50% Pearl River TOC & Freeze-Outage Holdouts)",
        naive_summary: "Skips winterized switchgear, 48-hr clearwell autonomy & Hattiesburg/Jackson full LSLR.",
        gated_prefix: "Goodhart-Gated JXN Water Regional Authority & Lead Turnaround",
        assumptions_note: "Anchored to Jackson JXN Water (190k; 92 ppb TTHM / 69 ppb HAA5 SDWIS vio & federal receivership), Hattiesburg (43k; 10.4 ppb lead > EPA 2027 10 ppb LCRI), 26,692 MS lead lines, and 72% Congressional/MSDH grant share.",
        contaminant_note: "Enhanced coagulation + GAC holds Pearl River TTHM >2.5x below EPA's 80 ppb ceiling (curing 69 ppb HAA5 too).",
        storage_label: "Winterized Clearwell & N+1 Backup Generator Outage Autonomy",
        storage_note: "Prevents repeat 2021/2022 freeze-driven pressure loss across Jackson pressure zones.",
        cure_label: "Independent Regional Governance, Hattiesburg 10.4 ppb LSLR & 23-CWS Cure",
        cure_note: "Locks in permanent JXN Water regional authority, full lead removal, and DMA leak repair.",
        holdout_contam_label: "Unseen +50% Pearl River Flood TOC / TTHM Surge (138.0 ppb Raw)",
        holdout_outage_label: "Unseen Deep-Freeze Power-Loss Storage Autonomy (+25% Main-Break Draw)",
    };

    let delta_gulf_oxford = RuralConsolidationSpec {
        state_id: "mississippi",
        model_id: "ms_delta_gulf_oxford_pfas",
        case_study: "mississippi_delta_and_gulf_small_systems",
        title: "Mississippi Delta, North MS & Gulf Hubs (Oxford, Gulfport & Southaven): 72.2 ppt PFOS & Consolidation",
        subtitle: "Co-optimizing lead-lag GAC+IX slashing Oxford's 72.2 ppt PFOS / 13.6 ppt PFHxS, 48-hr Gulf hurricane storage, and Delta rural consolidation across 159,556 anchor residents.",
        population: 159_556,
        households: 66_000.0,
        raw_contaminant_val: 72.2,
        contaminant_name: "Oxford PFOS",
        contaminant_unit: "ppt",
        contaminant_bar: 4.00,
        contaminant_holdout_bar: 6.20,
        transfer_mgd: 18.0,
        trunk_miles: 14.0,
        awwa_pipes_in: [24.0, 30.0, 36.0, 42.0, 48.0],
        storage_target_hr: 48.0,
        grant_share: 0.78,
        grant_label: "78% MSDH BIL EC/Disadvantaged + USDA Rural Delta Grants",
        baseline_capex_m: 420.0,
        baseline_om_m: 20.0,
        existing_om_offset_m: 9.5,
        treat_base_capex_m: 78.0,
        treat_slope_capex_m: 3.2,
        storage_slope_capex_m: 1.2,
        cure_capex_m: 48.0,
        bill_cap_usd: 15.50,
        min_capex_savings_m: 55.0,
        min_npv_savings_m: 110.0,
        siloed_label: "Oxford 72.2 ppt PFOS Plume & 1,015 Fragmented Rural MS Water Associations",
        siloed_metric_note: "Oxford 72.2 ppt PFOS / 13.6 ppt PFHxS · 372 L/d MS Use",
        siloed_summary: "Leaves rural Delta associations insolvent while solo PFAS skids strain North MS & Gulf ratepayers.",
        naive_label: "Naive Thin-Bed Proxy (Caught by +50% PFOS Plume & Gulf Hurricane Holdouts)",
        naive_summary: "Breaks through EPA's 4.0 ppt PFOS MCL under surge and lacks 48-hr hurricane backup.",
        gated_prefix: "Goodhart-Gated North MS PFAS & Delta/Gulf Regional Hub",
        assumptions_note: "Anchored to Oxford (29k; 72.2 ppt PFOS / 13.6 ppt PFHxS / 4.4 ppt PFOA), Gulfport (75k; Gulf hurricane corridor), Southaven (56k), 1,015 MS CWS (23 vio / 7 SV), and 62% MSDH/USDA share.",
        contaminant_note: "Lead-lag 21-min GAC+IX slashes Oxford's extreme 72.2 ppt PFOS cleanly below EPA's 4.0 ppt MCL.",
        storage_label: "Hurricane-Hardened Gulf & Delta Clearwell Outage Autonomy",
        storage_note: "Sustains pressure across Gulfport and Delta rural tie-ins through multi-day storm outages.",
        cure_label: "Rural Delta Association Mergers, AMI Metering (372 L/d) & 7-SV Cure",
        cure_note: "Pools Delta circuit riders, cures 7 serious violators, and cuts 372 L/d domestic waste.",
        holdout_contam_label: "Unseen +50% Oxford PFOS Plume Surge (108.3 ppt Raw)",
        holdout_outage_label: "Unseen Gulf Hurricane Grid-Outage Storage Autonomy (+25% Draw)",
    };

    vec![
        CorridorSpec::RuralConsolidation(Box::new(jackson_jxn)),
        CorridorSpec::RuralConsolidation(Box::new(delta_gulf_oxford)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
