//! Indian Country / Tribal Nations Federal Overlay L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, MetroRedundancyLslrSpec};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let plains_nw_tribal = MetroRedundancyLslrSpec {
        state_id: "tribal_nations",
        model_id: "tribal_plains_nw_om_hubs",
        case_study: "plains_and_northwest_tribal_regional_hubs",
        title: "Northern Plains, NW & Eastern Tribal Hubs (Warm Springs, Standing Rock, Wind River & Mashantucket)",
        subtitle: "Co-optimizing full LSLR curing Warm Springs's 14.0 ppb lead (>2027 EPA LCRI) & Standing Rock's 6.27 ppb lead, Fort Washakie (9.3 ppt PFOA) & Mashantucket (7.4 ppt PFOA) polishing, and permanent O&M funding across 95,000 residents.",
        population: 95_000,
        households: 34_000.0,
        raw_lead_ppb: 14.0,
        outage_demand_mgd: 18.0,
        base_backup_mgd: 10.5,
        trunk_miles: 16.0,
        awwa_pipes_in: [24.0, 30.0, 36.0, 42.0, 48.0],
        grant_share: 0.96,
        grant_label: "96% IHS/EPA/USBR/BIA Federal Trust + BIL Tribal LSLR/EC",
        baseline_capex_m: 445.0,
        baseline_om_m: 22.0,
        existing_om_offset_m: 14.0,
        backup_base_capex_m: 56.0,
        backup_slope_capex_m: 2.2,
        lslr_base_capex_m: 88.0,
        lslr_accel_capex_m: 20.0,
        occt_leak_capex_m: 52.0,
        bill_cap_usd: 15.50,
        min_capex_savings_m: 45.0,
        min_npv_savings_m: 130.0,
        siloed_label: "Warm Springs 14.0 ppb Lead, Standing Rock 6.27 ppb, 52k Tribal PFAS & O&M Cliff",
        siloed_metric_note: "Warm Springs 14 ppb Lead · Standing Rock 6.27 ppb · 86 Tribal Serious Violators",
        siloed_summary: "Builds federal capital pipelines without permanent O&M or operator pay, causing repeat boil-water breakdowns.",
        naive_label: "Naive Slow-LSLR Proxy (Caught by Sub-Zero Outage & Excavation Lead Holdouts)",
        naive_summary: "Leaves Warm Springs above EPA's 2027 10 ppb LCRI bar and skips Tribal PFAS & O&M stabilization.",
        gated_prefix: "Goodhart-Gated Tribal Regional Hub, Zero-Lead & Permanent O&M Program",
        assumptions_note: "Anchored to Warm Springs OR (4k; 14.0 ppb lead / 1 vio), Standing Rock ND/SD (7k; 6.27 ppb lead / 1 vio), Wind River Fort Washakie WY (3k; 9.3 ppt PFOA / 4.0 ppb lead), Mashantucket Pequot CT (22k; 7.4 ppt PFOA), 748 Tribal CWS (123 vio / 86 SVs), and 92% IHS/EPA/USBR trust share.",
        lead_note: "Accelerated 7-yr zero-fee full LSLR cuts Warm Springs (14.0 ppb) & Standing Rock (6.27 ppb) >6x below Dutch 5.0 ppb.",
        outage_label: "Unseen -28% Plains/NW Drought & Sub-Zero Main-Break Backup Coverage",
        outage_note: "Mni Wiconi / Standing Rock / Warm Springs looped transmission sustains >=100% reservation delivery.",
        occt_label: "Fort Washakie/Mashantucket PFAS Polishing, 86-SV Cure & Permanent Tribal O&M",
        occt_note: "Closes the federal IHS/EPA O&M funding gap alongside pooled GAC+IX for all 6 PFAS-exceeding Tribal CWS.",
    };

    vec![
        CorridorSpec::TribalSwHaulPipeline,
        CorridorSpec::MetroRedundancyLslr(Box::new(plains_nw_tribal)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
