//! Priority #32 Montana L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    AridReuseBrackishSpec,
    MetroRedundancyLslrSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let yellowstone = AridReuseBrackishSpec {
        state_id: "montana",
        model_id: "mt_yellowstone_gallatin_hub",
        case_study: "yellowstone_and_gallatin_growth_redundancy",
        title: "Yellowstone & Gallatin Growth Hubs (Billings & Bozeman): Spill Backup & 448 L/d Cuts",
        subtitle: "Co-optimizing dual-intake Yellowstone spill/wildfire backup, Bozeman drought storage, and tiered metering cutting Montana's 448 L/d (4.6x Denmark) use across 170,000 residents.",
        population: 170_000,
        households: 74_000.0,
        baseline_home_use_lpd: 448.0,
        target_home_use_lpd: 275.0,
        raw_contaminant_val: 12.0,
        contaminant_name: "Yellowstone Spill Turbidity",
        contaminant_unit: "NTU",
        contaminant_bar: 2.20,
        contaminant_holdout_bar: 3.50,
        regional_demand_mgd: 20.0,
        surface_base_mgd: 11.0,
        trunk_miles: 12.0,
        awwa_pipes_in: [20.0, 24.0, 30.0, 36.0, 42.0],
        grant_share: 0.48,
        grant_label: "48% MT DNRC/DEQ BIL + USBR Rural Water",
        baseline_capex_m: 265.0,
        baseline_om_m: 15.0,
        existing_om_offset_m: 7.0,
        reuse_base_capex_m: 44.0,
        reuse_slope_capex_m: 3.4,
        polish_base_capex_m: 24.0,
        polish_slope_capex_m: 1.5,
        xeri_capex_m: 22.0,
        bill_cap_usd: 11.50,
        min_capex_savings_m: 40.0,
        min_npv_savings_m: 80.0,
        siloed_label: "Single-Intake Billings/Bozeman Plants Vulnerable to Oil Spills, Wildfire & Drought",
        siloed_metric_note: "448 L/d MT Home Use · Yellowstone Spill/Wildfire Risk",
        siloed_summary: "Leaves Montana's fastest-growing valleys exposed to single-river pipeline spills and low snowpack.",
        naive_label: "Naive Low-Storage Proxy (Caught by -28% Northern Rockies Drought & Spill Holdouts)",
        naive_summary: "Skips off-stream dual-intake backup, pre-treatment polishing & lawn-watering conservation.",
        gated_prefix: "Goodhart-Gated Yellowstone & Gallatin Dual-Plant Hub",
        assumptions_note: "Anchored to Billings (114k; Yellowstone River dual-plant resilience), Bozeman (56k; Gallatin snowpack growth), USGS 448 L/d home use, and 48% MT DNRC/DEQ/USBR share.",
        contaminant_note: "Off-stream reservoir + GAC polishing protects intakes from hydrocarbon spills and wildfire ash.",
        drought_label: "Unseen -28% Northern Rockies Snowpack Drought Supply Coverage",
        drought_note: "Dual-source storage, reuse & tiered outdoor rates sustain >=100% Gallatin/Yellowstone supply.",
    };

    let western_hiline = MetroRedundancyLslrSpec {
        state_id: "montana",
        model_id: "mt_western_hiline_lead_pfas",
        case_study: "northern_plains_and_western_mt_regional_systems",
        title: "Western Valleys & Hi-Line Hubs (Missoula, Great Falls & Kalispell): 12 ppb Lead & PFAS",
        subtitle: "Co-optimizing full LSLR cutting Great Falls 12.0 ppb tap lead (>2027 EPA 10 ppb bar), Kalispell 6.6 ppt PFOS polishing, and Hi-Line rural pipelines across 153,200 residents.",
        population: 153_200,
        households: 68_000.0,
        raw_lead_ppb: 12.0,
        outage_demand_mgd: 24.0,
        base_backup_mgd: 13.0,
        trunk_miles: 14.0,
        awwa_pipes_in: [24.0, 30.0, 36.0, 42.0, 48.0],
        grant_share: 0.70,
        grant_label: "70% USBR Hi-Line Federal + MT DEQ BIL LSLR/EC",
        baseline_capex_m: 335.0,
        baseline_om_m: 16.0,
        existing_om_offset_m: 7.5,
        backup_base_capex_m: 44.0,
        backup_slope_capex_m: 1.8,
        lslr_base_capex_m: 58.0,
        lslr_accel_capex_m: 14.0,
        occt_leak_capex_m: 32.0,
        bill_cap_usd: 13.50,
        min_capex_savings_m: 45.0,
        min_npv_savings_m: 85.0,
        siloed_label: "Great Falls 12 ppb Lead Exposure, Kalispell AFFF & Isolated Hi-Line Rural Wells",
        siloed_metric_note: "Great Falls 12.0 ppb Lead · Kalispell 6.6 ppt PFOS · 24 MT Vios",
        siloed_summary: "Leaves Great Falls above EPA's 2027 10 ppb LCRI bar while 851 tiny MT systems face rural compliance failures.",
        naive_label: "Naive Slow-LSLR Proxy (Caught by Sub-Zero Drought & Excavation Lead Holdouts)",
        naive_summary: "Leaves Great Falls above 5 ppb Dutch / 10 ppb EPA bars and skips Hi-Line regional connections.",
        gated_prefix: "Goodhart-Gated Western Valleys & Hi-Line Regional Grid",
        assumptions_note: "Anchored to Missoula (68k), Great Falls (60k; 12.0 ppb tap lead > EPA 2027 10 ppb LCRI bar), Kalispell (25k; 6.6 ppt PFOS / 5.0 ppt PFHxS), 24 failing MT CWS / 8 SVs, 4,037 lead lines, and 56% DEQ/USBR share.",
        lead_note: "Accelerated full curb-to-tap LSLR drops Great Falls (12.0 ppb) >5x to cleanly below Dutch 5.0 ppb.",
        outage_label: "Unseen -28% Missouri/Flathead Low-Flow & Sub-Zero Freeze Outage Coverage",
        outage_note: "Regional rural water authorities (North Central/Dry Prairie) sustain >=100% Hi-Line delivery.",
        occt_label: "Kalispell 6.6 ppt PFOS Polishing & 24 Failing Rural MT CWS Cure",
        occt_note: "Pairs Kalispell GAC/AFFF polishing with circuit-rider & Hi-Line rural pipeline compliance cures.",
    };

    vec![
        CorridorSpec::AridReuseBrackish(Box::new(yellowstone)),
        CorridorSpec::MetroRedundancyLslr(Box::new(western_hiline)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
