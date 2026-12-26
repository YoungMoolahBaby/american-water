//! Priority #39 Maryland L4 corridor specification (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, RuralConsolidationSpec};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let central_md = RuralConsolidationSpec {
        state_id: "maryland",
        model_id: "md_central_baltimore_wssc_grid",
        case_study: "central_maryland_baltimore_wssc_governance",
        title: "Central Maryland Twin Grids (Baltimore DPW, WSSC, Howard, Anne Arundel & Harford): TTHM & Authority Reform",
        subtitle: "Co-optimizing Baltimore's 83.0 ppb TTHM violation cure, 48-hr buried-reservoir/inter-hub backup, and shared City-County regional authority governance across 4,181,331 residents (67% of Maryland).",
        population: 4_181_331,
        households: 1_650_000.0,
        raw_contaminant_val: 83.0,
        contaminant_name: "Baltimore TTHM (DBP)",
        contaminant_unit: "ppb",
        contaminant_bar: 28.0,
        contaminant_holdout_bar: 45.0,
        transfer_mgd: 50.0,
        trunk_miles: 24.0,
        awwa_pipes_in: [36.0, 42.0, 48.0, 54.0, 60.0],
        storage_target_hr: 48.0,
        grant_share: 0.36,
        grant_label: "36% MDE MWIFA DWSRF + EPA WIFIA + Chesapeake Grants",
        baseline_capex_m: 2_150.0,
        baseline_om_m: 68.0,
        existing_om_offset_m: 24.0,
        treat_base_capex_m: 740.0,
        treat_slope_capex_m: 24.0,
        storage_slope_capex_m: 5.5,
        cure_capex_m: 240.0,
        bill_cap_usd: 7.50,
        min_capex_savings_m: 350.0,
        min_npv_savings_m: 700.0,
        siloed_label: "1972 City-County Contract Friction, 83 ppb Baltimore TTHM & Aging 100-Yr Mains",
        siloed_metric_note: "Baltimore 83 ppb TTHM (2 Vios) · $25.3B MD Backlog ($4,038/p)",
        siloed_summary: "Leaves Baltimore fighting aging mains and DBP/E. coli violations without regional authority financing.",
        naive_label: "Naive Low-Storage Proxy (Caught by +50% Summer Reservoir TTHM & Feeder-Break Holdouts)",
        naive_summary: "Skips Montebello/Fullerton TOC polishing, buried-reservoir storage & Baltimore-WSSC interties.",
        gated_prefix: "Goodhart-Gated Central Maryland Regional Water Authority & Inter-Hub Grid",
        assumptions_note: "Anchored to Baltimore DPW (1.60M; 83 ppb TTHM / 2 SDWIS vios, 2.74 ppb lead), WSSC Water (1.90M; 383 MGD), Anne Arundel (291k), Howard County (286k; 3.0 ppb lead), Harford (105k), 16 MD PFAS systems (168k pop), and 36% MDE/WIFIA share.",
        contaminant_note: "Enhanced coagulation + GAC holds Baltimore summer TTHM >2.5x below EPA's 80 ppb ceiling.",
        storage_label: "Covered-Reservoir & Inter-Hub Main-Break Outage Autonomy",
        storage_note: "Protects Central Maryland against feeder-main breaks and open-reservoir E. coli recontamination.",
        cure_label: "Baltimore Regional Authority Reform, 5k-Line LSLR & 16-System PFAS Cure",
        cure_note: "Pairs WSSC-style governance with Fullerton WTP renewal, lead removal & Eastern Shore PFAS cures.",
        holdout_contam_label: "Unseen +50% Warm-Season Loch Raven / Patapsco TOC Surge (124.5 ppb Raw)",
        holdout_outage_label: "Unseen Major Feeder-Main Break Storage Autonomy (+25% Draw)",
    };

    vec![CorridorSpec::RuralConsolidation(Box::new(central_md))]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
