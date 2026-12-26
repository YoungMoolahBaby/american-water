//! Priority #17 Idaho L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    AridReuseBrackishSpec, RuralConsolidationSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let treasure_valley = AridReuseBrackishSpec {
        state_id: "idaho",
        model_id: "id_treasure_valley_conjunctive",
        case_study: "treasure_valley_conjunctive_growth",
        title: "Treasure Valley Conjunctive Hub (Boise & Meridian): Boise River Reuse, PFOS & Metering",
        subtitle: "Co-optimizing Boise River Marden/Columbia expansion & ASR, Meridian 4.9 ppt PFOS polishing, and universal metering cutting Idaho's 704 L/d (#1 U.S.) home use across 417,048 residents.",
        population: 417_048,
        households: 165_000.0,
        baseline_home_use_lpd: 704.0,
        target_home_use_lpd: 425.0,
        raw_contaminant_val: 4.9,
        contaminant_name: "Meridian PFOS",
        contaminant_unit: "ppt",
        contaminant_bar: 1.15,
        contaminant_holdout_bar: 1.80,
        regional_demand_mgd: 34.0,
        surface_base_mgd: 18.0,
        trunk_miles: 16.0,
        awwa_pipes_in: [24.0, 30.0, 36.0, 42.0, 48.0],
        grant_share: 0.42,
        grant_label: "42% EPA WIFIA + BIL EC + WaterSMART/IDWR",
        baseline_capex_m: 445.0,
        baseline_om_m: 18.5,
        existing_om_offset_m: 7.0,
        reuse_base_capex_m: 82.0,
        reuse_slope_capex_m: 4.8,
        polish_base_capex_m: 38.0,
        polish_slope_capex_m: 2.1,
        xeri_capex_m: 42.0,
        bill_cap_usd: 11.00,
        min_capex_savings_m: 70.0,
        min_npv_savings_m: 120.0,
        siloed_label: "Solo Ada County Deep Arsenic/PFOS Wellfields & Unmetered Lawn Drawdown",
        siloed_metric_note: "704 L/d (#1 U.S.) · Meridian 4.9 ppt PFOS",
        siloed_summary: "Drills deeper into Treasure Valley arsenic/uranium zones while keeping flat-rate outdoor water waste.",
        naive_label: "Naive Low-Reuse Proxy (Caught by -28% Boise River Drought & PFOS Holdouts)",
        naive_summary: "Skips conjunctive ASR/reuse, universal metering & Meridian PFOS polishing.",
        gated_prefix: "Goodhart-Gated Treasure Valley Conjunctive Hub",
        assumptions_note: "Anchored to Boise Veolia (265k pop; 105 MGD hub; $272M EPA WIFIA modernization), Meridian (152k pop; 4.9 ppt PFOS / 3.8 ppt PFHxS), USGS 704 L/d (#1 U.S. domestic delivery), and 35% WIFIA/BIL/IDWR share.",
        contaminant_note: "Centralized GAC/IX cuts Meridian's 4.9 ppt PFOS cleanly below EPA's 4.0 ppt 2029 MCL & Denmark's 2 ppt bar.",
        drought_label: "Unseen -28% Boise River Low-Snowpack Drought Coverage",
        drought_note: "Conjunctive surface expansion, ASR banking & metering hold >=100% supply in low snowpack.",
    };

    let snake_plain = RuralConsolidationSpec {
        state_id: "idaho",
        model_id: "id_snake_plain_nitrate_arsenic",
        case_study: "snake_river_plain_arsenic_and_nitrate_corridor",
        title: "Snake River Plain Hubs (Idaho Falls, Nampa & Caldwell): Nitrate, Arsenic & 42 SVs",
        subtitle: "Co-optimizing regional anion-exchange/RO nitrate & volcanic arsenic hubs, 48-hr storage autonomy, and circuit-rider compliance for 42 EPA Serious Violators across 248,390 residents.",
        population: 248_390,
        households: 94_000.0,
        raw_contaminant_val: 14.2,
        contaminant_name: "Snake Plain Nitrate",
        contaminant_unit: "ppm",
        contaminant_bar: 2.80,
        contaminant_holdout_bar: 4.50,
        transfer_mgd: 14.0,
        trunk_miles: 18.0,
        awwa_pipes_in: [20.0, 24.0, 30.0, 36.0, 42.0],
        storage_target_hr: 42.0,
        grant_share: 0.58,
        grant_label: "58% Idaho DEQ Forgiveness + USDA Rural + ESPA",
        baseline_capex_m: 340.0,
        baseline_om_m: 15.8,
        existing_om_offset_m: 7.5,
        treat_base_capex_m: 60.0,
        treat_slope_capex_m: 3.0,
        storage_slope_capex_m: 0.60,
        cure_capex_m: 30.0,
        bill_cap_usd: 12.50,
        min_capex_savings_m: 50.0,
        min_npv_savings_m: 90.0,
        siloed_label: "Isolated Snake Plain Subdivision Wells & Solo Rural Arsenic/Nitrate Skids",
        siloed_metric_note: "42 ID EPA Serious Violators · Dairy/Ag Nitrate",
        siloed_summary: "Leaves rural Canyon & Eastern Snake Plain towns unable to fund certified nitrate/arsenic plants.",
        naive_label: "Naive Low-Backup Proxy (Caught by +50% Nitrate Runoff & SV Audit Holdouts)",
        naive_summary: "Under-sizes anion exchange, skips storage autonomy & leaves 42 rural Serious Violators unaddressed.",
        gated_prefix: "Goodhart-Gated Snake River Plain Regional Hubs",
        assumptions_note: "Anchored to Nampa (100k), Caldwell (79k), Idaho Falls (69k), Idaho's 42 EPA Serious Violators & 30 health-violating rural CWS, DEQ Nitrate Priority Areas, and 48% DEQ disadvantaged forgiveness.",
        contaminant_note: "Regional ion exchange holds finished nitrate >3x under EPA's 10 ppm MCL & below the 5.0 ppm health bar.",
        storage_label: "Hardened Clearwell & Managed ESPA Peak Backup Autonomy",
        storage_note: "Protects rural subdivisions against pump/power outages and senior irrigation curtailment.",
        cure_label: "Idaho 42 EPA Serious Violator Circuit-Rider & Consolidation Cure",
        cure_note: "Lifts Idaho's 42 rural Serious Violators and 30 health-violating CWS into continuous compliance.",
        holdout_contam_label: "Unseen +50% Spring Dairy/Ag Nitrate Runoff Spike (21.3 ppm Raw)",
        holdout_outage_label: "Unseen +25% Peak Summer Curtailment / Power-Outage Storage Autonomy",
    };

    vec![
        CorridorSpec::AridReuseBrackish(Box::new(treasure_valley)),
        CorridorSpec::RuralConsolidation(Box::new(snake_plain)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
