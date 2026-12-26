//! Priority #48 North Dakota L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    AridReuseBrackishSpec,
    MetroRedundancyLslrSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let red_river = AridReuseBrackishSpec {
        state_id: "north_dakota",
        model_id: "nd_red_river_valley_rrvwsp",
        case_study: "red_river_valley_drought_pipeline_rrvwsp",
        title: "Red River Valley Drought Backbone (Fargo, West Fargo & Grand Forks): RRVWSP & 8.91 ppb Lead",
        subtitle: "Co-optimizing the 165-cfs Missouri-to-Red River Valley Water Supply Project, Grand Forks 8.91 ppb lead cure, and metering cuts from 303 L/d across 212,959 residents.",
        population: 212_959,
        households: 95_000.0,
        baseline_home_use_lpd: 303.0,
        target_home_use_lpd: 190.0,
        raw_contaminant_val: 8.91,
        contaminant_name: "Grand Forks Tap Lead",
        contaminant_unit: "ppb",
        contaminant_bar: 2.00,
        contaminant_holdout_bar: 3.20,
        regional_demand_mgd: 34.0,
        surface_base_mgd: 18.0,
        trunk_miles: 28.0,
        awwa_pipes_in: [30.0, 36.0, 42.0, 48.0, 54.0],
        grant_share: 0.75,
        grant_label: "75% ND Resources Trust Fund (Statutory RRVWSP Share) + BIL LSLR",
        baseline_capex_m: 580.0,
        baseline_om_m: 22.0,
        existing_om_offset_m: 10.0,
        reuse_base_capex_m: 125.0,
        reuse_slope_capex_m: 4.6,
        polish_base_capex_m: 48.0,
        polish_slope_capex_m: 2.4,
        xeri_capex_m: 38.0,
        bill_cap_usd: 13.50,
        min_capex_savings_m: 65.0,
        min_npv_savings_m: 160.0,
        siloed_label: "1930s-Style Red River Drought Exposure & Grand Forks 8.91 ppb Lead",
        siloed_metric_note: "$7,256/p Backlog (#4 U.S.) · Grand Forks 8.91 ppb Lead · 303 L/d",
        siloed_summary: "Leaves Eastern North Dakota's economic engine exposed to multi-year Red River dewatering and lead lines.",
        naive_label: "Naive Low-Backup Proxy (Caught by -28% Red River 1930s Drought & Quality Holdouts)",
        naive_summary: "Fails multi-year Red River drought continuity and skips Grand Forks full LSLR + metering.",
        gated_prefix: "Goodhart-Gated Red River Valley RRVWSP & Conservation Spine",
        assumptions_note: "Anchored to Fargo (121k; 1.89 ppb lead), Grand Forks (57k; 8.91 ppb lead > 5 ppb Dutch bar), West Fargo (35k), RRVWSP 165-cfs Missouri backup, $5.8B ($7,256/p) ND backlog, and 68% Resources Trust/BIL share.",
        contaminant_note: "Biota-treated Missouri backup + Grand Forks LSLR/OCCT drives corridor lead cleanly below 2.0 ppb.",
        drought_label: "Unseen -28% 1930s-Style Red River Multi-Year Drought Coverage",
        drought_note: "RRVWSP Missouri River transfer & universal AMI metering sustain >=100% Red River Valley supply.",
    };

    let missouri_souris = MetroRedundancyLslrSpec {
        state_id: "north_dakota",
        model_id: "nd_missouri_souris_minot_lslr",
        case_study: "missouri_and_souris_regional_rural_systems",
        title: "Central & Western North Dakota (Bismarck, Minot & NAWS/SWPP): 13.5 ppb Lead & Missouri Pipelines",
        subtitle: "Co-optimizing accelerated full LSLR slashing Minot's 13.5 ppb lead (>2027 EPA 10 ppb LCRI) alongside NAWS & Southwest Pipeline Missouri River expansion across 121,160 anchor residents.",
        population: 121_160,
        households: 55_000.0,
        raw_lead_ppb: 13.5,
        outage_demand_mgd: 22.0,
        base_backup_mgd: 12.0,
        trunk_miles: 16.0,
        awwa_pipes_in: [24.0, 30.0, 36.0, 42.0, 48.0],
        grant_share: 0.80,
        grant_label: "80% USBR NAWS/SWPP Federal + ND Resources Trust + BIL LSLR",
        baseline_capex_m: 390.0,
        baseline_om_m: 18.0,
        existing_om_offset_m: 10.0,
        backup_base_capex_m: 46.0,
        backup_slope_capex_m: 1.9,
        lslr_base_capex_m: 72.0,
        lslr_accel_capex_m: 16.0,
        occt_leak_capex_m: 34.0,
        bill_cap_usd: 16.50,
        min_capex_savings_m: 45.0,
        min_npv_savings_m: 100.0,
        siloed_label: "Minot 13.5 ppb Lead (>2027 EPA Bar) & High-TDS Prairie Wells Without NAWS",
        siloed_metric_note: "Minot 13.5 ppb Lead · 10,050 ND Lead Lines · 0% UCMR 5 PFAS",
        siloed_summary: "Leaves Minot above EPA's 2027 10 ppb LCRI bar while Souris/Western towns rely on hard prairie aquifers.",
        naive_label: "Naive Slow-LSLR Proxy (Caught by Sub-Zero Drought & Excavation Lead Holdouts)",
        naive_summary: "Leaves Minot taps above Dutch 5 ppb / EPA 10 ppb bars and stalls NAWS Missouri biota treatment.",
        gated_prefix: "Goodhart-Gated Missouri-Souris NAWS & Minot Zero-Lead Grid",
        assumptions_note: "Anchored to Bismarck (72k; 2.8 ppb lead), Minot (49k; 13.5 ppb lead > EPA 2027 10 ppb LCRI), Northwest Area Water Supply (NAWS) & SWPP Missouri pipelines, 10,050 ND lead lines, and 72% USBR/Resources Trust share.",
        lead_note: "Accelerated 7-yr full LSLR cuts Minot's 13.5 ppb lead >6x cleanly below Dutch 5.0 ppb.",
        outage_label: "Unseen -28% Souris Drought & Sub-Zero Main-Break Backup Coverage",
        outage_note: "NAWS & Southwest Pipeline Missouri River backbones sustain >=100% prairie regional supply.",
        occt_label: "Zero-PFAS Source Defense, Minot OCCT & 10k-Line Statewide LSLR",
        occt_note: "Preserves North Dakota's 0% UCMR 5 PFAS baseline while retiring all 10,050 legacy lead lines.",
    };

    vec![
        CorridorSpec::AridReuseBrackish(Box::new(red_river)),
        CorridorSpec::MetroRedundancyLslr(Box::new(missouri_souris)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
