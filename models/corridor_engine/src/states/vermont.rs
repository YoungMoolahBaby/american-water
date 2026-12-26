//! Priority #45 Vermont L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    PfasAopHubSpec, RuralConsolidationSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let bennington = PfasAopHubSpec {
        state_id: "vermont",
        model_id: "vt_bennington_pfoa_extension",
        case_study: "bennington_pfoa_extension_vs_rural_poet",
        title: "Bennington & Southern Vermont PFOA Corridor (Bennington & Rutland): Polluter-Funded Extensions",
        subtitle: "Co-optimizing permanent municipal water extensions replacing perpetual private-well POET filters in Bennington alongside Vermont's 37.8% private-well bedrock arsenic risk across 31,750 anchor residents.",
        population: 31_750,
        households: 14_500.0,
        raw_primary_pfas_ppt: 18.0,
        primary_pfas_name: "Bennington PFOA Plume",
        raw_secondary_val: 6.5,
        secondary_name: "Bedrock Arsenic",
        secondary_unit: "ppb",
        secondary_bar: 1.60,
        secondary_holdout_bar: 2.60,
        blending_flow_mgd: 8.0,
        trunk_miles: 10.0,
        awwa_pipes_in: [16.0, 20.0, 24.0, 30.0, 36.0],
        grant_share: 0.90,
        grant_label: "90% Saint-Gobain Polluter Settlement + VT DEC BIL EC",
        baseline_capex_m: 195.0,
        baseline_om_m: 24.0,
        existing_om_offset_m: 20.0,
        gac_base_capex_m: 22.0,
        gac_slope_capex_m: 1.2,
        aop_base_capex_m: 14.0,
        aop_slope_capex_m: 1.6,
        cure_capex_m: 18.0,
        bill_cap_usd: 18.50,
        min_capex_savings_m: 25.0,
        min_npv_savings_m: 50.0,
        siloed_label: "Perpetual Private-Well POET Carbon Maintenance & 37.8% Untested VT Private Wells",
        siloed_metric_note: "37.8% Private Wells (#2 U.S.) · Bennington PFOA · 20 ppt -> 4 ppt",
        siloed_summary: "Locks homeowners into endless private-well carbon changeouts instead of polluter-funded municipal mains.",
        naive_label: "Naive Thin-Bed Proxy (Caught by +50% Industrial PFOA & +40% Arsenic Holdouts)",
        naive_summary: "Under-sizes Bennington GAC polishing and skips private-well extension tie-ins.",
        gated_prefix: "Goodhart-Gated Bennington & Southern VT Municipal Extension Hub",
        assumptions_note: "Anchored to Bennington (13k; 1.2 ppb lead, Saint-Gobain PFOA municipal water extension), Rutland (19k), 243,796 private-well Vermonters (37.8%), VT 20 ppt sum-of-5 -> 4 ppt EPA alignment, and 78% settlement/BIL share.",
        primary_note: "Municipal main extensions + pooled GAC hold Bennington PFOA >3x below EPA's 4.0 ppt MCL.",
        secondary_note: "Centralized bedrock arsenic & co-PFAS polishing eliminates rural household filter fatigue.",
        cure_label: "37.8% Private-Well Testing/Extension & 1,587-Line GRR/LSLR Readiness",
        cure_note: "Replaces perpetual POET filters with permanent municipal connections and zero-fee GRR removal.",
        holdout_pfas_label: "Unseen +50% Industrial PFOA Plume Surge (27.0 ppt Raw)",
        holdout_sec_label: "Unseen +40% Fractured-Bedrock Arsenic Spike (9.1 ppb Raw)",
    };

    let champlain_rural = RuralConsolidationSpec {
        state_id: "vermont",
        model_id: "vt_champlain_rural_districts",
        case_study: "champlain_water_district_vs_rural_vermont_towns",
        title: "Champlain Water District & Rural Vermont Towns (Burlington, South Burlington & Barre): Flood & Backlog",
        subtitle: "Co-optimizing Lake Champlain wholesale expansion, 48-hr flood-hardened storage for Barre/Montpelier-style valleys, and shared operations across 404 tiny VT CWS ($6,050/p backlog) for 75,500 anchor residents.",
        population: 75_500,
        households: 34_000.0,
        raw_contaminant_val: 58.0,
        contaminant_name: "Rural Flood Turbidity/TTHM",
        contaminant_unit: "ppb",
        contaminant_bar: 24.0,
        contaminant_holdout_bar: 38.0,
        transfer_mgd: 12.0,
        trunk_miles: 12.0,
        awwa_pipes_in: [20.0, 24.0, 30.0, 36.0, 42.0],
        storage_target_hr: 48.0,
        grant_share: 0.82,
        grant_label: "82% VT DEC BIL DWSRF/LSLR + FEMA Flood Recovery",
        baseline_capex_m: 285.0,
        baseline_om_m: 17.0,
        existing_om_offset_m: 11.5,
        treat_base_capex_m: 56.0,
        treat_slope_capex_m: 2.4,
        storage_slope_capex_m: 1.0,
        cure_capex_m: 42.0,
        bill_cap_usd: 15.50,
        min_capex_savings_m: 30.0,
        min_npv_savings_m: 75.0,
        siloed_label: "404 Tiny VT Water Systems Facing $6,050/Person Backlog ($3.9B) & Valley Floods",
        siloed_metric_note: "$6,050/p Backlog · 164 L/d (#1 Leanest U.S.) · 9 VT Vios / 4 SVs",
        siloed_summary: "Forces village water districts to fund duplicate flood-prone plants on shrinking rural rate bases.",
        naive_label: "Naive Low-Storage Proxy (Caught by +50% Flood Turbidity/DBP & Outage Holdouts)",
        naive_summary: "Fails during repeat 2023/2024 Vermont valley floods and leaves 4 serious violators uncured.",
        gated_prefix: "Goodhart-Gated Champlain Wholesale & Rural Vermont Shared-Ops Hub",
        assumptions_note: "Anchored to Burlington (42k; 1.4 ppb lead), South Burlington / Champlain Water District (20k; 25 MGD Lake Champlain wholesale), Barre (14k), 404 VT CWS ($3.9B / $6,050/p backlog), 164 L/d home use, and 72% DEC/FEMA share.",
        contaminant_note: "Lake Champlain filtration & upgraded rural clarification hold flood turbidity/TTHM well under EPA bars.",
        storage_label: "Flood-Hardened Valley Clearwell & N+1 Generator Outage Autonomy",
        storage_note: "Maintains clean water pressure during extreme river-valley flood and ice-storm events.",
        cure_label: "404-System Shared-Operator Hubs, 9-Violator Cure & 1,587-Line LSLR",
        cure_note: "Scales Champlain Water District's wholesale model to tiny Vermont villages while preserving 164 L/d use.",
        holdout_contam_label: "Unseen +50% River-Valley Flood Turbidity / DBP Surge (87.0 ppb Raw)",
        holdout_outage_label: "Unseen Extreme Flood Grid-Outage Storage Autonomy (+25% Draw)",
    };

    vec![
        CorridorSpec::PfasAopHub(Box::new(bennington)),
        CorridorSpec::RuralConsolidation(Box::new(champlain_rural)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
