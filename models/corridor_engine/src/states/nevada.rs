//! Priority #43 Nevada L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    AridReuseBrackishSpec, PfasAopHubSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let southern_snwa = AridReuseBrackishSpec {
        state_id: "nevada",
        model_id: "nv_southern_snwa_reuse",
        case_study: "southern_nevada_snwa_and_horizon_lateral",
        title: "Southern Nevada SNWA Grid (Las Vegas, Henderson & North Las Vegas): Horizon Lateral & Reuse",
        subtitle: "Co-optimizing the Horizon Lateral redundant feeder, 99% indoor return-flow reuse, and non-functional turf bans cutting 463 L/d Nevada use under Lake Mead shortage across 2,252,326 residents.",
        population: 2_252_326,
        households: 880_000.0,
        baseline_home_use_lpd: 463.0,
        target_home_use_lpd: 275.0,
        raw_contaminant_val: 620.0,
        contaminant_name: "Lake Mead Salinity (TDS)",
        contaminant_unit: "mg/L",
        contaminant_bar: 180.0,
        contaminant_holdout_bar: 280.0,
        regional_demand_mgd: 140.0,
        surface_base_mgd: 75.0,
        trunk_miles: 28.0,
        awwa_pipes_in: [54.0, 60.0, 72.0, 84.0, 96.0],
        grant_share: 0.36,
        grant_label: "36% USBR Colorado River Conservation + NDEP BIL + SNWA",
        baseline_capex_m: 2_650.0,
        baseline_om_m: 68.0,
        existing_om_offset_m: 24.0,
        reuse_base_capex_m: 680.0,
        reuse_slope_capex_m: 8.4,
        polish_base_capex_m: 185.0,
        polish_slope_capex_m: 7.8,
        xeri_capex_m: 165.0,
        bill_cap_usd: 11.50,
        min_capex_savings_m: 350.0,
        min_npv_savings_m: 750.0,
        siloed_label: "Single-Lateral South Valley Vulnerability & 463 L/d Desert Outdoor Use Under Lake Mead Cuts",
        siloed_metric_note: "463 L/d NV Use · Lake Mead Tier-2 Cuts · $6.9B NV Backlog",
        siloed_summary: "Leaves Henderson and South Valley exposed to single-feeder failure while Colorado River allocations shrink.",
        naive_label: "Naive Low-Reuse Proxy (Caught by -28% Colorado Megadrought & Lake Mead Holdouts)",
        naive_summary: "Falls short under deep Lake Mead shortage and skips Horizon Lateral + evaporative-cooling bans.",
        gated_prefix: "Goodhart-Gated SNWA Horizon Lateral & Reuse Spine",
        assumptions_note: "Anchored to Las Vegas LVVWD (1.54M; 2.08 ppb lead), North Las Vegas (377k), Henderson (337k; 3.8 ppb lead), SNWA Low Lake Level Pumping Station & Horizon Lateral, AB 356 turf ban, and 36% USBR/NDEP share.",
        contaminant_note: "Ozone/GAC polishing controls Lake Mead organic/salinity spikes cleanly below health bars.",
        drought_label: "Unseen -28% Colorado River / Lake Mead Deep-Shortage Coverage",
        drought_note: "Horizon Lateral, indoor reuse banking & AB 356 turf removal sustain >=100% Southern NV supply.",
    };

    let northern_tmwa = PfasAopHubSpec {
        state_id: "nevada",
        model_id: "nv_northern_tmwa_elko_pfas",
        case_study: "northern_nevada_tmwa_and_rural_arsenic",
        title: "Northern Nevada & Great Basin Hubs (Reno TMWA & Elko): 46 ppt PFOS, Reuse & 26 Rural Violators",
        subtitle: "Co-optimizing pooled GAC+IX & UV-AOP slashing Elko 46.0 ppt PFOS / 29.0 ppt PFHxS and Reno 20.0 ppt PFOS / 15.0 ppt PFHxS while curing 26 rural Nevada arsenic/nitrate violators across 465,000 residents.",
        population: 465_000,
        households: 190_000.0,
        raw_primary_pfas_ppt: 46.0,
        primary_pfas_name: "Elko/Reno PFOS",
        raw_secondary_val: 29.0,
        secondary_name: "Elko/Reno PFHxS",
        secondary_unit: "ppt",
        secondary_bar: 2.90,
        secondary_holdout_bar: 4.50,
        blending_flow_mgd: 32.0,
        trunk_miles: 18.0,
        awwa_pipes_in: [36.0, 42.0, 48.0, 54.0, 60.0],
        grant_share: 0.62,
        grant_label: "62% NDEP BIL EC/Disadvantaged + USBR OneWater Nevada",
        baseline_capex_m: 695.0,
        baseline_om_m: 30.0,
        existing_om_offset_m: 13.0,
        gac_base_capex_m: 110.0,
        gac_slope_capex_m: 4.6,
        aop_base_capex_m: 74.0,
        aop_slope_capex_m: 5.4,
        cure_capex_m: 82.0,
        bill_cap_usd: 14.00,
        min_capex_savings_m: 75.0,
        min_npv_savings_m: 210.0,
        siloed_label: "Elko 46 ppt PFOS / Reno 20 ppt PFOS (488k Pop) & 26 Failing Rural NV Arsenic Systems",
        siloed_metric_note: "Elko 46 ppt PFOS · Reno 20 ppt PFOS · 26 NV Vios (12.3% CWS)",
        siloed_summary: "Forces Reno/Sparks, Elko & remote Great Basin towns into isolated PFAS and natural-arsenic skids.",
        naive_label: "Naive Thin-Bed Proxy (Caught by +50% PFOS & +40% PFHxS/Arsenic Holdouts)",
        naive_summary: "Breaks through EPA's 4.0 ppt PFOS & 10.0 ppt PFHxS MCLs and leaves 19 rural serious violators uncured.",
        gated_prefix: "Goodhart-Gated Northern Nevada TMWA & Great Basin PFAS/Arsenic Hub",
        assumptions_note: "Anchored to Reno/Sparks TMWA (442k; 20.0 ppt PFOS / 15.0 ppt PFHxS / 5.5 ppt PFOA, OneWater NV reuse), Elko (23k; 46.0 ppt PFOS / 29.0 ppt PFHxS / 5.9 ppt PFOA), 26 failing NV CWS / 19 SVs, and 52% NDEP/USBR share.",
        primary_note: "Pooled 22-min GAC+IX slashes Elko (46 ppt) & Reno (20 ppt) PFOS >3x below EPA's 4.0 ppt MCL.",
        secondary_note: "IX/AOP & iron-media polishing cuts 29 ppt PFHxS and natural Great Basin arsenic cleanly under health bars.",
        cure_label: "26 Rural Great Basin Violators / 19 Serious Violators & OneWater Reuse Cure",
        cure_note: "Pairs TMWA OneWater Nevada potable reuse with rural arsenic consolidation across Northern NV.",
        holdout_pfas_label: "Unseen +50% Dry-Year Groundwater PFOS Surge (69.0 ppt Raw)",
        holdout_sec_label: "Unseen +40% Elko/Reno PFHxS Plume Spike (40.6 ppt Raw)",
    };

    vec![
        CorridorSpec::AridReuseBrackish(Box::new(southern_snwa)),
        CorridorSpec::PfasAopHub(Box::new(northern_tmwa)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
