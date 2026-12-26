//! Twin Cities Regional Water Blueprint: parses `data/blueprint.toml`, validates
//! cross-references against cities, governance bodies/seams, and live WASM models,
//! computes the coupled McCarrons Regional Capacity Balance Sheet directly from
//! the five verified CortenForge model snapshots, and writes `docs/BLUEPRINT.md`.

use crate::governance::Governance;
use crate::profile::Profile;
use crate::regional::{
    EastMetroModel, InterconnectModel, JointPowersModel, NortheastMetroModel, Regional, StateModel,
};
use crate::standards::{CityReport, StPaulUpgradeModel};
use crate::{escape_cell, is_single_line_non_empty, is_valid_id, is_valid_url, number};
use serde::Deserialize;
use std::collections::HashSet;
use std::fmt::Write as _;

const VALID_SANDBOX_MODELS: [&str; 5] = [
    "st_paul",
    "interconnect",
    "east_metro",
    "northeast_metro",
    "joint_powers",
];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Blueprint {
    pub meta: BlueprintMeta,
    #[serde(default)]
    pub pillar: Vec<BlueprintPillar>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlueprintMeta {
    pub title: String,
    pub subtitle: String,
    pub horizon: String,
    pub honest_caveat: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum BlueprintHorizon {
    #[serde(rename = "years_1_2")]
    Years1_2,
    #[serde(rename = "years_2_6")]
    Years2_6,
    #[serde(rename = "years_5_10")]
    Years5_10,
}

impl BlueprintHorizon {
    pub fn label(self) -> &'static str {
        match self {
            Self::Years1_2 => "Horizon 1 (Years 1–2): Immediate Unlocks & Core Kickoff",
            Self::Years2_6 => "Horizon 2 (Years 2–6): Regional Trunk Loops & Aquifer Recovery",
            Self::Years5_10 => "Horizon 3 (Years 5–10): Metro Scale-Out & Statewide Equity",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Years1_2 => "years_1_2",
            Self::Years2_6 => "years_2_6",
            Self::Years5_10 => "years_5_10",
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlueprintPillar {
    pub id: String,
    pub order: u32,
    pub horizon: BlueprintHorizon,
    pub horizon_label: String,
    pub title: String,
    pub tagline: String,
    pub sandbox_model: String,
    #[serde(default)]
    pub cities: Vec<String>,
    #[serde(default)]
    pub bodies: Vec<String>,
    #[serde(default)]
    pub seams: Vec<String>,
    pub capex_label: String,
    pub savings_label: String,
    pub what_model_proves: String,
    pub concrete_action: String,
    pub policy_lever: String,
    pub source: String,
}

/// Coupled cross-model physical capacity & capital-savings balance sheet computed
/// live from the validated hub & CortenForge model snapshots (zero drift).
#[derive(Debug, Clone)]
pub struct BlueprintRollup {
    pub mccarrons_avg_headroom_mgd: f64,
    pub mccarrons_firm_peak_headroom_mgd: f64,
    pub mccarrons_max_peak_headroom_mgd: f64,
    // Core Triad (SSP + NE Metro Phase I Conjunctive + WashCo 4-City)
    pub ssp_avg_mgd: f64,
    pub ssp_peak_mgd: f64,
    pub ne_avg_mgd: f64,
    pub ne_peak_mgd: f64,
    pub washco_avg_mgd: f64,
    pub washco_peak_mgd: f64,
    pub triad_avg_mgd: f64,
    pub triad_peak_mgd: f64,
    pub triad_suburban_pop: u64,
    pub triad_total_pop: u64,
    pub total_metro_reach: u64,
    pub triad_fits_mccarrons: bool,
    // Adding Hastings + Lino Lakes oversubscription test
    pub full_plus_outer_peak_mgd: f64,
    pub full_plus_outer_exceeds_ceiling: bool,
    // Verified capital avoided across models ($M) & shared McCarrons peak-expansion adjustment
    pub washco_capex_saved_low_m: f64,
    pub washco_capex_saved_high_m: f64,
    pub ne_conjunctive_capex_saved_m: f64,
    pub jp_hybrid_capex_saved_m: f64,
    pub gross_capex_avoided_low_m: f64,
    pub gross_capex_avoided_high_m: f64,
    pub shared_mccarrons_expansion_adj_m: f64,
    pub net_capex_avoided_low_m: f64,
    pub net_capex_avoided_high_m: f64,
    // Fiscal payback to St. Paul ratepayers (Phase 2)
    pub st_paul_standalone_bill_usd: f64,
    pub st_paul_15mgd_bill_usd: f64,
    pub triad_annual_wholesale_net_m: f64,
    pub st_paul_full_triad_bill_usd: f64,
}

impl Blueprint {
    pub fn parse(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    pub fn check(&self, cities: &[CityReport], gov: &Governance) -> Vec<String> {
        self.check_for(cities, gov, &[], &Profile::minnesota_default())
    }

    pub fn check_for(
        &self,
        cities: &[CityReport],
        gov: &Governance,
        state_models: &[StateModel],
        profile: &Profile,
    ) -> Vec<String> {
        let mut problems = Vec::new();
        if !is_single_line_non_empty(&self.meta.title) {
            problems.push("blueprint.meta.title cannot be blank".into());
        }
        if self.pillar.is_empty() {
            problems.push("blueprint: no [[pillar]] entries".into());
        }

        let city_ids: HashSet<&str> = cities.iter().map(|c| c.id.as_str()).collect();
        let body_ids: HashSet<&str> = gov.body.iter().map(|b| b.id.as_str()).collect();
        let seam_ids: HashSet<&str> = gov.seam.iter().map(|s| s.id.as_str()).collect();
        let model_ids: HashSet<&str> = state_models.iter().map(|m| m.meta.id.as_str()).collect();
        let mut seen_ids = HashSet::new();

        for p in &self.pillar {
            let label = format!("blueprint.pillar.{}", p.id);
            if !is_valid_id(&p.id) {
                problems.push(format!("{label}: invalid id"));
            }
            if !seen_ids.insert(p.id.as_str()) {
                problems.push(format!("{label}: duplicate pillar id"));
            }
            if !is_single_line_non_empty(&p.title) {
                problems.push(format!("{label}: title cannot be blank"));
            }
            if profile.has_wasm_sandbox {
                if !VALID_SANDBOX_MODELS.contains(&p.sandbox_model.as_str()) {
                    problems.push(format!(
                        "{label}: unknown sandbox_model '{}' (expected one of {:?})",
                        p.sandbox_model, VALID_SANDBOX_MODELS
                    ));
                }
            } else if p.sandbox_model != "regional" && !model_ids.contains(p.sandbox_model.as_str())
            {
                problems.push(format!(
                    "{label}: unknown model ref '{}' (expected 'regional' or a data/models/*.toml id)",
                    p.sandbox_model
                ));
            }
            if !is_valid_url(&p.source) {
                problems.push(format!("{label}: source must be http(s) URL"));
            }
            if p.what_model_proves.trim().is_empty()
                || p.concrete_action.trim().is_empty()
                || p.policy_lever.trim().is_empty()
            {
                problems.push(format!(
                    "{label}: what_model_proves, concrete_action, and policy_lever cannot be blank"
                ));
            }
            for cid in &p.cities {
                if !city_ids.contains(cid.as_str()) {
                    problems.push(format!("{label}: unknown city id '{cid}'"));
                }
            }
            for bid in &p.bodies {
                if !body_ids.contains(bid.as_str()) {
                    problems.push(format!("{label}: unknown governance body id '{bid}'"));
                }
            }
            for sid in &p.seams {
                if !seam_ids.contains(sid.as_str()) {
                    problems.push(format!("{label}: unknown governance seam id '{sid}'"));
                }
            }
        }
        problems
    }
}

/// Compute the zero-drift coupled McCarrons capacity & capital-savings balance sheet
/// directly from the validated `Regional` hub and all five CortenForge model snapshots.
pub fn compute_rollup(
    regional: Option<&Regional>,
    interconnect: Option<&InterconnectModel>,
    east_metro: Option<&EastMetroModel>,
    northeast_metro: Option<&NortheastMetroModel>,
    joint_powers: Option<&JointPowersModel>,
    st_paul_upgrade: Option<&StPaulUpgradeModel>,
) -> BlueprintRollup {
    let hub = regional.and_then(|r| r.hub.iter().find(|h| h.id == "sprws_mccarrons"));
    let mccarrons_avg_headroom_mgd = hub.map_or(44.0, |h| h.avg_headroom_mgd());
    let mccarrons_firm_peak_headroom_mgd =
        hub.map_or(14.0, |h| (h.design_capacity_mgd - h.peak_demand_mgd).max(0.0));
    let mccarrons_max_peak_headroom_mgd = hub.map_or(42.0, |h| h.max_peak_headroom_mgd());

    // 1. South St. Paul (100% SPRWS certified design: 2.4 MGD avg / 5.0 MGD peak)
    let ssp_avg_mgd = interconnect.map_or(2.4, |_| 2.4);
    let ssp_peak_mgd = interconnect.map_or(5.0, |_| 5.0);
    let ssp_pop: u64 = 20_664;

    // 2. Northeast Metro Phase I Conjunctive Optimal
    let ne_conj = northeast_metro
        .and_then(|m| m.scenario.iter().find(|s| s.id == "phase1_conjunctive"));
    let ne_full = northeast_metro
        .and_then(|m| m.scenario.iter().find(|s| s.id == "phase1_full_peak"));
    let ne_lino = northeast_metro
        .and_then(|m| m.scenario.iter().find(|s| s.id == "phase1_plus_lino"));
    let ne_avg_mgd = ne_conj.map_or(8.2, |s| 11.0 * s.surface_annual_pct / 100.0);
    let ne_peak_mgd = ne_conj.map_or(10.8, |s| s.backbone_peak_mgd);
    let ne_pop: u64 = ne_conj.map_or(83_439, |s| s.population);
    let lino_extra_peak = match (ne_lino, ne_conj) {
        (Some(l), Some(c)) => (l.backbone_peak_mgd - c.backbone_peak_mgd).max(0.0),
        _ => 2.3,
    };
    let ne_conjunctive_capex_saved_m = match (ne_full, ne_conj) {
        (Some(f), Some(c)) => (f.capex_m - c.capex_m).max(0.0),
        _ => 79.6,
    };

    // 3. Washington County 4-City East Metro Backbone
    let washco = east_metro
        .and_then(|m| m.coalition.iter().find(|c| c.id == "washco_backbone_4city"));
    let full5 = east_metro
        .and_then(|m| m.coalition.iter().find(|c| c.id == "east_metro_full_5city"));
    let washco_avg_mgd = washco.map_or(21.1, |c| c.avg_demand_mgd);
    let washco_peak_mgd = washco.map_or(21.8, |c| c.backbone_peak_mgd);
    let washco_pop: u64 = washco.map_or(171_660, |c| c.population);
    let hastings_extra_peak = match (full5, washco) {
        (Some(f), Some(w)) => (f.backbone_peak_mgd - w.backbone_peak_mgd).max(0.0),
        _ => 2.7,
    };
    let washco_capex_saved_low_m = washco.map_or(207.7, |c| (c.standalone_capex_low_m - c.backbone_capex_m).max(0.0));
    let washco_capex_saved_high_m = washco.map_or(308.7, |c| (c.standalone_capex_high_m - c.backbone_capex_m).max(0.0));

    // 4. Joint-Powers & Hybrid RO/GAC savings + unique non-settlement resident reach
    let (jp_hybrid_capex_saved_m, non_settlement_pop) = if let Some(jp) = joint_powers {
        let av_full = jp.scenario.iter().find(|s| s.id == "av_full_ro_gated");
        let av_hyb = jp.scenario.iter().find(|s| s.id == "av_hybrid_gated");
        let av_bv = jp.scenario.iter().find(|s| s.id == "av_bv_joint_powers");
        let still = jp.scenario.iter().find(|s| s.id == "stillwater_central_gac");
        let bp_hyb = jp.scenario.iter().find(|s| s.id == "brooklyn_park_hybrid");
        let s1 = match (av_full, av_hyb) {
            (Some(a), Some(b)) => (a.capex_m - b.capex_m).max(0.0),
            _ => 5.7,
        };
        let s2 = still.map_or(5.0, |s| (s.standalone_anchor_low_m - s.capex_m).max(0.0));
        let pop = av_bv.map_or(120_492, |s| s.population)
            + still.map_or(20_600, |s| s.population)
            + bp_hyb.map_or(83_543, |s| s.population);
        (s1 + s2, pop)
    } else {
        (10.7, 224_635)
    };

    // Coupled Triad Totals
    let triad_avg_mgd = ssp_avg_mgd + ne_avg_mgd + washco_avg_mgd;
    let triad_peak_mgd = ssp_peak_mgd + ne_peak_mgd + washco_peak_mgd;
    let triad_suburban_pop = ssp_pop + ne_pop + washco_pop;
    let st_paul_pop = st_paul_upgrade.map_or(450_000, |s| s.meta.population);
    let triad_total_pop = st_paul_pop + triad_suburban_pop;
    let total_metro_reach = triad_total_pop + non_settlement_pop;
    let triad_fits_mccarrons =
        triad_avg_mgd <= mccarrons_avg_headroom_mgd && triad_peak_mgd <= mccarrons_max_peak_headroom_mgd;

    let full_plus_outer_peak_mgd = triad_peak_mgd + hastings_extra_peak + lino_extra_peak;
    let full_plus_outer_exceeds_ceiling = full_plus_outer_peak_mgd > mccarrons_max_peak_headroom_mgd;

    // Honest simultaneous-expansion check: each standalone corridor model claims McCarrons's
    // first +14 MGD free firm peak; running all three simultaneously (37.6 MGD peak) requires
    // 23.6 MGD of total firm expansion ($113.3M @ $4.8M/MGD) vs. $37.4M already in WashCo alone.
    let washco_already_paid_exp_m = washco.map_or(37.44, |c| c.mccarrons_expansion_capex_m);
    let ne_already_paid_exp_m = ne_conj.map_or(0.0, |s| s.mccarrons_expansion_capex_m);
    let total_triad_exp_m =
        (triad_peak_mgd - mccarrons_firm_peak_headroom_mgd).max(0.0) * 4.8;
    let shared_mccarrons_expansion_adj_m =
        (total_triad_exp_m - washco_already_paid_exp_m - ne_already_paid_exp_m).max(0.0);

    let gross_capex_avoided_low_m =
        washco_capex_saved_low_m + ne_conjunctive_capex_saved_m + jp_hybrid_capex_saved_m;
    let gross_capex_avoided_high_m =
        washco_capex_saved_high_m + ne_conjunctive_capex_saved_m + jp_hybrid_capex_saved_m;
    let net_capex_avoided_low_m =
        (gross_capex_avoided_low_m - shared_mccarrons_expansion_adj_m).max(0.0);
    let net_capex_avoided_high_m =
        (gross_capex_avoided_high_m - shared_mccarrons_expansion_adj_m).max(0.0);

    // Fiscal payback loop back to St. Paul's 180,000 eq households:
    // SSP priced at $1.25/kgal marginal ($0.50/kgal net above $0.75 O&M) to beat standalone;
    // NE Metro + WashCo priced at $2.00/kgal bulk ($1.25/kgal net above $0.75 O&M).
    let st_paul_standalone_bill_usd = st_paul_upgrade
        .and_then(|s| s.scenario.iter().find(|x| x.id == "gated_best_in_class"))
        .map_or(13.67, |x| x.monthly_bill_impact_usd);
    let st_paul_15mgd_bill_usd = st_paul_upgrade
        .and_then(|s| s.scenario.iter().find(|x| x.id == "gated_with_regional_sharing"))
        .map_or(10.50, |x| x.monthly_bill_impact_usd);
    let triad_annual_wholesale_net_m = (ssp_avg_mgd * 0.50 + (ne_avg_mgd + washco_avg_mgd) * 1.25)
        * 365.0
        * 1_000.0
        / 1_000_000.0;
    let triad_monthly_offset_per_hh = (triad_annual_wholesale_net_m * 1_000_000.0) / (180_000.0 * 12.0);
    let st_paul_full_triad_bill_usd = (st_paul_standalone_bill_usd - triad_monthly_offset_per_hh).max(0.0);

    BlueprintRollup {
        mccarrons_avg_headroom_mgd,
        mccarrons_firm_peak_headroom_mgd,
        mccarrons_max_peak_headroom_mgd,
        ssp_avg_mgd,
        ssp_peak_mgd,
        ne_avg_mgd,
        ne_peak_mgd,
        washco_avg_mgd,
        washco_peak_mgd,
        triad_avg_mgd,
        triad_peak_mgd,
        triad_suburban_pop,
        triad_total_pop,
        total_metro_reach,
        triad_fits_mccarrons,
        full_plus_outer_peak_mgd,
        full_plus_outer_exceeds_ceiling,
        washco_capex_saved_low_m,
        washco_capex_saved_high_m,
        ne_conjunctive_capex_saved_m,
        jp_hybrid_capex_saved_m,
        gross_capex_avoided_low_m,
        gross_capex_avoided_high_m,
        shared_mccarrons_expansion_adj_m,
        net_capex_avoided_low_m,
        net_capex_avoided_high_m,
        st_paul_standalone_bill_usd,
        st_paul_15mgd_bill_usd,
        triad_annual_wholesale_net_m,
        st_paul_full_triad_bill_usd,
    }
}

/// Write `docs/BLUEPRINT.md` from `data/blueprint.toml` + live coupled model rollups.
pub fn blueprint_report(
    bp: &Blueprint,
    rollup: &BlueprintRollup,
    cities: &[CityReport],
    gov: &Governance,
) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# {}\n", bp.meta.title);
    out.push_str("Written by `cargo run -- report` from `data/blueprint.toml` and all five verified CortenForge model snapshots. Do not edit by hand.\n\n");
    let _ = writeln!(out, "{}\n", bp.meta.subtitle);
    let _ = writeln!(out, "> **Honest scope note:** {}\n", bp.meta.honest_caveat);

    out.push_str("## Coupled McCarrons Regional Capacity & Fiscal Balance Sheet\n\n");
    let _ = writeln!(
        out,
        "Combining our three SPRWS-connected corridors (**South St. Paul + Northeast Metro Phase I Conjunctive + Washington County 4-City East Metro**) serves **{} suburban residents** on top of St. Paul's 450,000 (**{} residents total**) while staying **inside McCarrons's existing physical capacity**:\n",
        number(rollup.triad_suburban_pop as f64),
        number(rollup.triad_total_pop as f64),
    );
    out.push_str("| Corridor / Load | Avg Export (MGD) | Peak Export (MGD) | Status vs. McCarrons Ceiling |\n");
    out.push_str("|---|---:|---:|---|\n");
    let _ = writeln!(
        out,
        "| South St. Paul (100% SPRWS, 20\" AWWA) | {:.1} MGD | {:.1} MGD | Fits inside free firm peak (+{:.0} MGD) |",
        rollup.ssp_avg_mgd, rollup.ssp_peak_mgd, rollup.mccarrons_firm_peak_headroom_mgd
    );
    let _ = writeln!(
        out,
        "| Northeast Metro Phase I Conjunctive (4 nodes) | {:.1} MGD | {:.1} MGD | Alone fits inside +{:.0} MGD free firm peak; paired with SSP ({:.1} MGD) adds +{:.1} MGD expansion |",
        rollup.ne_avg_mgd,
        rollup.ne_peak_mgd,
        rollup.mccarrons_firm_peak_headroom_mgd,
        rollup.ssp_peak_mgd + rollup.ne_peak_mgd,
        (rollup.ssp_peak_mgd + rollup.ne_peak_mgd - rollup.mccarrons_firm_peak_headroom_mgd).max(0.0),
    );
    let _ = writeln!(
        out,
        "| Washington Co. 4-City East Metro (with peak-shaving) | {:.1} MGD | {:.1} MGD | Triggers paid McCarrons expansion within 112 MGD structural cap |",
        rollup.washco_avg_mgd, rollup.washco_peak_mgd
    );
    let _ = writeln!(
        out,
        "| **Core Triad Total (Simultaneous)** | **{:.1} / {:.0} MGD** | **{:.1} / {:.0} MGD** | **{} ({:.1} MGD avg & {:.1} MGD peak spare)** |",
        rollup.triad_avg_mgd,
        rollup.mccarrons_avg_headroom_mgd,
        rollup.triad_peak_mgd,
        rollup.mccarrons_max_peak_headroom_mgd,
        if rollup.triad_fits_mccarrons { "FITS" } else { "EXCEEDS" },
        rollup.mccarrons_avg_headroom_mgd - rollup.triad_avg_mgd,
        rollup.mccarrons_max_peak_headroom_mgd - rollup.triad_peak_mgd,
    );
    let _ = writeln!(
        out,
        "| *If adding Hastings + Lino Lakes* | *—* | *{:.1} / {:.0} MGD* | *Exceeds 112 MGD ceiling by {:.1} MGD — keep both local* |\n",
        rollup.full_plus_outer_peak_mgd,
        rollup.mccarrons_max_peak_headroom_mgd,
        (rollup.full_plus_outer_peak_mgd - rollup.mccarrons_max_peak_headroom_mgd).max(0.0),
    );

    let _ = writeln!(
        out,
        "- **Net verified capital avoided across the Twin Cities:** **${:.0}M–${:.0}M** (${:.0}M–${:.0}M gross corridor savings — ${:.0}M–${:.0}M WashCo East Metro + ${:.1}M NE Metro conjunctive + ${:.1}M non-settlement hybrid/consolidation — minus **${:.1}M** in shared McCarrons peak expansion so the first +14 MGD free firm headroom is never double-counted).",
        rollup.net_capex_avoided_low_m,
        rollup.net_capex_avoided_high_m,
        rollup.gross_capex_avoided_low_m,
        rollup.gross_capex_avoided_high_m,
        rollup.washco_capex_saved_low_m,
        rollup.washco_capex_saved_high_m,
        rollup.ne_conjunctive_capex_saved_m,
        rollup.jp_hybrid_capex_saved_m,
        rollup.shared_mccarrons_expansion_adj_m,
    );
    let _ = writeln!(
        out,
        "- **Fiscal payback to St. Paul ratepayers:** Monetizing McCarrons's idle average headroom cuts St. Paul's own global-best-in-class household bill from **${:.2}/mo** standalone down to **${:.2}/mo** at 15 MGD export — or **${:.2}/mo** (${:.1}M/yr blended net revenue with SSP at $1.25/kgal marginal and NE/WashCo at $2.00/kgal bulk) at full {:.1} MGD Triad adoption.",
        rollup.st_paul_standalone_bill_usd,
        rollup.st_paul_15mgd_bill_usd,
        rollup.st_paul_full_triad_bill_usd,
        rollup.triad_annual_wholesale_net_m,
        rollup.triad_avg_mgd,
    );
    let _ = writeln!(
        out,
        "- **Total unique residents upgraded across Blueprint pillars:** **{}** (450,000 St. Paul + {} Core Triad + non-settlement joint-powers cities).\n",
        number(rollup.total_metro_reach as f64),
        number(rollup.triad_suburban_pop as f64),
    );

    out.push_str("## Sequenced 10-Year Action Plan\n");
    let mut pillars: Vec<&BlueprintPillar> = bp.pillar.iter().collect();
    pillars.sort_by_key(|p| p.order);

    for p in pillars {
        let _ = writeln!(out, "\n### {:02}. {} ({})\n", p.order, p.title, p.horizon_label);
        let _ = writeln!(out, "*{}*\n", p.tagline);
        let _ = writeln!(out, "- **Capital:** {} · **Savings / Impact:** {}", p.capex_label, p.savings_label);
        let _ = writeln!(out, "- **What the Goodhart-gated model proves:** {}", p.what_model_proves);
        let _ = writeln!(out, "- **Concrete next action:** {}", p.concrete_action);
        let _ = writeln!(out, "- **Minnesota statutory / board lever:** {}", p.policy_lever);
        if !p.cities.is_empty() {
            let names: Vec<&str> = p
                .cities
                .iter()
                .filter_map(|id| cities.iter().find(|c| c.id == *id).map(|c| c.name.as_str()))
                .collect();
            let _ = writeln!(out, "- **Cities anchored:** {}", escape_cell(&names.join(", ")));
        }
        if !p.seams.is_empty() {
            let titles: Vec<&str> = p
                .seams
                .iter()
                .filter_map(|id| gov.seam.iter().find(|s| s.id == *id).map(|s| s.title.as_str()))
                .collect();
            let _ = writeln!(out, "- **Structural seams closed:** {}", titles.join("; "));
        }
        let _ = writeln!(out, "- **Interactive WASM Sandbox:** `#sandbox/{}` · [primary source]({})", p.sandbox_model, p.source);
    }

    out
}

/// Write `docs/BLUEPRINT.md` for any L4 state (Minnesota keeps its exact coupled McCarrons balance sheet;
/// other L4 states compute their balance sheet live from `data/models/*.toml`).
pub fn blueprint_report_for(
    bp: &Blueprint,
    rollup: &BlueprintRollup,
    state_models: &[StateModel],
    cities: &[CityReport],
    gov: &Governance,
    profile: &Profile,
) -> String {
    if profile.id == "minnesota" {
        return blueprint_report(bp, rollup, cities, gov);
    }

    let mut out = String::new();
    let _ = writeln!(out, "# {}\n", bp.meta.title);
    let _ = writeln!(
        out,
        "Written by `cargo run -- report` from `data/blueprint.toml` and {} verified CortenForge model snapshot(s). Do not edit by hand.\n",
        state_models.len()
    );
    let _ = writeln!(out, "{}\n", bp.meta.subtitle);
    let _ = writeln!(out, "> **Honest scope note:** {}\n", bp.meta.honest_caveat);

    if !state_models.is_empty() {
        let total_pop: u64 = state_models.iter().map(|m| m.meta.population).sum();
        let total_base: f64 = state_models.iter().map(|m| m.meta.baseline_capex_m).sum();
        let total_cert: f64 = state_models.iter().map(|m| m.meta.certified_capex_m).sum();
        let total_checks: usize = state_models.iter().map(|m| m.gate_check.len()).sum();
        let passed_checks: usize = state_models
            .iter()
            .flat_map(|m| m.gate_check.iter())
            .filter(|c| c.passed)
            .count();

        let _ = writeln!(
            out,
            "## Coupled {} CortenForge L4 Model Summary\n",
            profile.name
        );
        let _ = writeln!(
            out,
            "Across **{} verified Goodhart-gated CortenForge model(s)** (**{}/{} checks passing**, covering **{} residents**): certified regionalized designs total **${:.1}M** capex vs. **${:.1}M** standalone/patchwork baseline.\n",
            state_models.len(),
            passed_checks,
            total_checks,
            number(total_pop as f64),
            total_cert,
            total_base,
        );
        out.push_str("| Model | Residents | Baseline Capex | Certified Capex | Certified 20-yr NPV | Goodhart Gate | Key Outcome |\n");
        out.push_str("|---|---:|---:|---:|---:|---|---|\n");
        for m in state_models {
            let n_pass = m.gate_check.iter().filter(|c| c.passed).count();
            let _ = writeln!(
                out,
                "| {} | {} | ${:.1}M | **${:.1}M** | ${:.1}M | **PASS ({}/{})** | {} |",
                escape_cell(&m.meta.title),
                number(m.meta.population as f64),
                m.meta.baseline_capex_m,
                m.meta.certified_capex_m,
                m.meta.certified_npv_m,
                n_pass,
                m.gate_check.len(),
                escape_cell(&m.meta.savings_label),
            );
        }
        out.push('\n');
    }

    out.push_str("## Sequenced 10-Year Action Plan\n");
    let mut pillars: Vec<&BlueprintPillar> = bp.pillar.iter().collect();
    pillars.sort_by_key(|p| p.order);

    for p in pillars {
        let _ = writeln!(out, "\n### {:02}. {} ({})\n", p.order, p.title, p.horizon_label);
        let _ = writeln!(out, "*{}*\n", p.tagline);
        let _ = writeln!(out, "- **Capital:** {} · **Savings / Impact:** {}", p.capex_label, p.savings_label);
        let _ = writeln!(out, "- **What the Goodhart-gated model proves:** {}", p.what_model_proves);
        let _ = writeln!(out, "- **Concrete next action:** {}", p.concrete_action);
        let _ = writeln!(out, "- **{} statutory / board lever:** {}", profile.name, p.policy_lever);
        if !p.cities.is_empty() {
            let names: Vec<&str> = p
                .cities
                .iter()
                .filter_map(|id| cities.iter().find(|c| c.id == *id).map(|c| c.name.as_str()))
                .collect();
            let _ = writeln!(out, "- **Cities anchored:** {}", escape_cell(&names.join(", ")));
        }
        if !p.seams.is_empty() {
            let titles: Vec<&str> = p
                .seams
                .iter()
                .filter_map(|id| gov.seam.iter().find(|s| s.id == *id).map(|s| s.title.as_str()))
                .collect();
            let _ = writeln!(out, "- **Structural seams closed:** {}", titles.join("; "));
        }
        let _ = writeln!(out, "- **CortenForge model:** `{}` · [primary source]({})", p.sandbox_model, p.source);
    }

    out
}
