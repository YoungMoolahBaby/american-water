//! Priority #21 District of Columbia L4 corridor specification (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, MetroRedundancyLslrSpec};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let dc_grid = MetroRedundancyLslrSpec {
        state_id: "district_of_columbia",
        model_id: "dc_potomac_lead_free_grid",
        case_study: "national_capital_potomac_and_lead_free_dc",
        title: "National Capital Potomac Backup & Lead Free DC Grid (DC Water, JBAB & Navy Yard)",
        subtitle: "Co-optimizing USACE Washington Aqueduct off-stream Potomac backup, Lead Free DC block LSLR (18,978 lead/GRR lines), and Navy Yard 85 ppb TTHM / JBAB consecutive-system cures across 669,534 residents.",
        population: 669_534,
        households: 315_000.0,
        raw_lead_ppb: 6.5,
        outage_demand_mgd: 95.0,
        base_backup_mgd: 48.0,
        trunk_miles: 12.0,
        awwa_pipes_in: [54.0, 60.0, 72.0, 84.0, 96.0],
        grant_share: 0.52,
        grant_label: "52% Federal BIL LSLR + USACE Aqueduct + DOD Base",
        baseline_capex_m: 1650.0,
        baseline_om_m: 38.0,
        existing_om_offset_m: 14.0,
        backup_base_capex_m: 185.0,
        backup_slope_capex_m: 2.2,
        lslr_base_capex_m: 745.0,
        lslr_accel_capex_m: 115.0,
        occt_leak_capex_m: 125.0,
        bill_cap_usd: 16.50,
        min_capex_savings_m: 180.0,
        min_npv_savings_m: 350.0,
        siloed_label: "Ratepayer-Only Lead Free DC ($1.5B-$1.8B) & Single-River Potomac Vulnerability",
        siloed_metric_note: "$8,073/p #1 U.S. Backlog · Navy Yard 85 ppb TTHM",
        siloed_summary: "Loads 18,978 lead-line replacements onto local D.C. bills while leaving military bases and Potomac intake exposed.",
        naive_label: "Naive Slow-LSLR Proxy (Caught by Potomac Spill/Drought & Excavation Lead Holdouts)",
        naive_summary: "Stretches Lead Free DC past 2037 and skips off-stream Potomac backup & military DBP cure.",
        gated_prefix: "Goodhart-Gated National Capital Lead-Free & Potomac Grid",
        assumptions_note: "Anchored to DC Water (632k; Lead Free DC $1.5B-$1.8B; 18,978 lead/GRR lines = 27.4/1k; $8,073/p #1 U.S. backlog), Joint Base Anacostia-Bolling (20k; 2 SDWIS vios), Washington Navy Yard (17k; 85 ppb TTHM; 3 SDWIS vios), and 45% federal BIL/USACE/DOD share.",
        lead_note: "Pooled block-by-block LSLR eliminates buried lead hazards cleanly below EPA & Dutch 5.0 ppb bars.",
        outage_label: "Unseen Multi-Day Potomac Chemical-Spill / -28% Drought Intake Closure Coverage",
        outage_note: "Off-stream Potomac backup & WSSC/Fairfax regional interties sustain >=100% capital supply.",
        occt_label: "Navy Yard (85 ppb TTHM) & JBAB Consecutive-System SDWIS Violation Cure",
        occt_note: "Installs booster re-aeration/GAC & turnover controls eliminating federal base DBP/coliform violations.",
    };

    vec![CorridorSpec::MetroRedundancyLslr(Box::new(dc_grid))]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
