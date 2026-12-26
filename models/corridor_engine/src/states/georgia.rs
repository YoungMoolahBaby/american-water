//! Priority #31 Georgia L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    MetroRedundancyLslrSpec, PfasAopHubSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let atlanta_lanier = MetroRedundancyLslrSpec {
        state_id: "georgia",
        model_id: "ga_metro_atlanta_lanier_grid",
        case_study: "metro_atlanta_lanier_and_main_renewal",
        title: "Metro Atlanta Chattahoochee/Lanier Grid (Atlanta & Gwinnett): Trunk Renewal & Redundancy",
        subtitle: "Co-optimizing Lake Lanier/Chattahoochee dual-trunk redundancy (preventing 2024-style Atlanta main collapses), leak reduction, and 54k-line LSLR across 2,064,893 residents.",
        population: 2_064_893,
        households: 825_000.0,
        raw_lead_ppb: 4.5,
        outage_demand_mgd: 165.0,
        base_backup_mgd: 88.0,
        trunk_miles: 20.0,
        awwa_pipes_in: [60.0, 72.0, 84.0, 96.0, 108.0],
        grant_share: 0.35,
        grant_label: "35% EPA WIFIA + GA GEFA BIL LSLR + MNGWPD",
        baseline_capex_m: 1950.0,
        baseline_om_m: 54.0,
        existing_om_offset_m: 22.0,
        backup_base_capex_m: 340.0,
        backup_slope_capex_m: 2.15,
        lslr_base_capex_m: 410.0,
        lslr_accel_capex_m: 72.0,
        occt_leak_capex_m: 235.0,
        bill_cap_usd: 9.50,
        min_capex_savings_m: 300.0,
        min_npv_savings_m: 520.0,
        siloed_label: "Aging Single-Trunk Atlanta Mains & Fragmented Metro Lanier Drought Planning",
        siloed_metric_note: "2024 Atlanta Trunk Failure · 53,857 GA Lead/GRR · $45.2B",
        siloed_summary: "Leaves core Atlanta trunks vulnerable to catastrophic multi-day breaks amid tri-state Lanier drought.",
        naive_label: "Naive Unrepaired Proxy (Caught by Lanier Drought-Outage & Main-Break Holdouts)",
        naive_summary: "Defers Atlanta trunk redundancy, DMA leak repair & Georgia's 53,857-line LSLR.",
        gated_prefix: "Goodhart-Gated Metro Atlanta & Gwinnett Resilient Grid",
        assumptions_note: "Anchored to Atlanta (1.09M; 1.4 ppb lead; aging 100-yr feeder mains), Gwinnett County (975k; Lake Lanier hub), 53,857 GA lead/GRR lines, $45.2B GA backlog, and 35% WIFIA/GEFA share.",
        lead_note: "Coordinated block LSLR & corrosion stability hold metro tap lead cleanly <1.5 ppb.",
        outage_label: "Unseen Tri-State Lanier -28% Drought + Major Feeder-Main Break Coverage",
        outage_note: "Atlanta–Gwinnett bidirectional feeder loops & Bellwood Quarry storage hold >=100% supply.",
        occt_label: "Century-Old Atlanta Feeder-Main Replacement & DMA Leak Cure",
        occt_note: "Replaces brittle downtown transmission mains and cuts water loss across Metro Atlanta.",
    };

    let coastal_pfas = PfasAopHubSpec {
        state_id: "georgia",
        model_id: "ga_coastal_fall_line_pfas",
        case_study: "coastal_and_nw_georgia_pfas_saltwater",
        title: "Fall-Line & Coastal Georgia Hubs (Augusta, Columbus & Savannah): 51 ppt PFAS & Salinity",
        subtitle: "Co-optimizing pooled GAC+IX for Augusta 51.2 ppt PFHxS / 51 ppt PFOS & Columbus 33.9 ppt PFOA alongside Savannah coastal surface conversion across 601,958 residents.",
        population: 601_958,
        households: 245_000.0,
        raw_primary_pfas_ppt: 51.0,
        primary_pfas_name: "PFOS/PFOA",
        raw_secondary_val: 51.2,
        secondary_name: "PFHxS & Carpet PFAS",
        secondary_unit: "ppt",
        secondary_bar: 3.50,
        secondary_holdout_bar: 5.50,
        blending_flow_mgd: 45.0,
        trunk_miles: 18.0,
        awwa_pipes_in: [42.0, 48.0, 54.0, 60.0, 72.0],
        grant_share: 0.54,
        grant_label: "54% GA GEFA BIL EC + Carpet/3M PFAS Settlement",
        baseline_capex_m: 825.0,
        baseline_om_m: 32.5,
        existing_om_offset_m: 15.0,
        gac_base_capex_m: 145.0,
        gac_slope_capex_m: 6.2,
        aop_base_capex_m: 92.0,
        aop_slope_capex_m: 6.8,
        cure_capex_m: 68.0,
        bill_cap_usd: 13.00,
        min_capex_savings_m: 120.0,
        min_npv_savings_m: 210.0,
        siloed_label: "Standalone Fall-Line/NW Carpet-Corridor PFAS Plants & Saltwater-Stressed Coastal Wells",
        siloed_metric_note: "Augusta 51 ppt PFOS/PFHxS · Columbus 33.9 ppt PFOA · 25 GA SVs",
        siloed_summary: "Leaves Augusta, Columbus, NW Georgia & coastal towns facing extreme PFAS & Floridan salinity alone.",
        naive_label: "Naive Thin-Bed Proxy (Caught by +50% Savannah/Chattahoochee PFOS & PFHxS Holdouts)",
        naive_summary: "Under-sizes Augusta/Columbus GAC beds for 51 ppt plumes and skips Savannah coastal conversion.",
        gated_prefix: "Goodhart-Gated Fall-Line & Coastal Georgia PFAS Hub",
        assumptions_note: "Anchored to Columbus (229k; 33.9 ppt PFOA / 8.4 ppt PFOS), Augusta (204k; 51.2 ppt PFHxS / 51.0 ppt PFOS / 29.9 ppt PFOA), Savannah (169k; 3.9 ppb lead; coastal Floridan salinity), 43 GA PFAS utilities (1.74M), and 48% GEFA/settlement share.",
        primary_note: "Deep-bed pooled GAC+IX slashes Augusta (51 ppt) & Columbus (33.9 ppt) cleanly >3x under EPA's 4 ppt MCL.",
        secondary_note: "Anion-exchange polishing holds 51.2 ppt PFHxS & carpet-corridor PFAS cleanly below EPA's 10 ppt MCL.",
        cure_label: "Savannah Coastal Surface Shift & 25 Rural Georgia Serious Violator Cure",
        cure_note: "Offloads saltwater-stressed Floridan wells and cures Georgia's 25 rural EPA Serious Violators.",
        holdout_pfas_label: "Unseen +50% Low-Flow Augusta / Coosa PFAS Surge (76.5 ppt Raw)",
        holdout_sec_label: "Unseen +40% Multi-Compound PFHxS Plume Spike (71.7 ppt Raw)",
    };

    vec![
        CorridorSpec::MetroRedundancyLslr(Box::new(atlanta_lanier)),
        CorridorSpec::PfasAopHub(Box::new(coastal_pfas)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
