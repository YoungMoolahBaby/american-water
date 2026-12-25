//! Governance and funding layer: who legally owns each water job, where the
//! money actually comes from (keeping grants separate from loans and watershed
//! money separate from pipes/plants), and where problems fall between agencies.

#![forbid(unsafe_code)]

use crate::fixes::{FixScale, Fixes};
use crate::profile::Profile;
use crate::standards::{concentration, CityReport, Standards};
use crate::{escape_cell, is_valid_id, is_valid_url, number, Scorecard};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Governance {
    #[serde(default)]
    pub body: Vec<Body>,
    #[serde(default)]
    pub funding_stream: Vec<FundingStream>,
    #[serde(default)]
    pub seam: Vec<Seam>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BodyRole {
    Regulator,
    Funder,
    Operator,
    Planner,
    Owner,
}

impl BodyRole {
    pub fn label(self) -> &'static str {
        match self {
            Self::Regulator => "regulator",
            Self::Funder => "funder",
            Self::Operator => "operator",
            Self::Planner => "planner",
            Self::Owner => "owner",
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Body {
    pub id: String,
    pub jurisdiction: String,
    pub name: String,
    pub role: BodyRole,
    pub owns: String,
    pub cannot_do: String,
    pub source: String,
}

impl Body {
    pub fn is_minnesota(&self) -> bool {
        self.jurisdiction == "minnesota"
    }

    pub fn is_state(&self, profile: &Profile) -> bool {
        self.jurisdiction == profile.id || self.jurisdiction == "state"
    }
}

/// Guardrail #1: keep municipal pipes/plants separate from watershed/source protection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FundingScope {
    Infrastructure,
    Watershed,
    HomePrivate,
}

impl FundingScope {
    pub fn label(self) -> &'static str {
        match self {
            Self::Infrastructure => "pipes & plants",
            Self::Watershed => "watershed & source",
            Self::HomePrivate => "home / private well",
        }
    }
}

/// Guardrail #2: keep non-repayable grants separate from loans repaid by ratepayers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FundingMechanism {
    Grant,
    Loan,
    Rates,
}

impl FundingMechanism {
    pub fn label(self) -> &'static str {
        match self {
            Self::Grant => "grant / settlement",
            Self::Loan => "revolving loan (repaid)",
            Self::Rates => "local rates / out-of-pocket",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FundingCadence {
    Recurring,
    OneTime,
}

impl FundingCadence {
    pub fn label(self) -> &'static str {
        match self {
            Self::Recurring => "recurring / yr",
            Self::OneTime => "one-time / finite pot",
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FundingStream {
    pub id: String,
    pub name: String,
    pub administrator: String,
    pub scope: FundingScope,
    pub mechanism: FundingMechanism,
    pub cadence: FundingCadence,
    pub annual_million_low: Option<f64>,
    pub annual_million_high: Option<f64>,
    pub total_million_low: Option<f64>,
    pub total_million_high: Option<f64>,
    pub period_note: Option<String>,
    #[serde(default)]
    pub eligible_fixes: Vec<String>,
    pub bottleneck: String,
    pub source: String,
    pub note: Option<String>,
}

/// Guardrail #3: anchor every structural seam to real cities and a concrete policy lever.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seam {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub bodies: Vec<String>,
    #[serde(default)]
    pub metrics: Vec<String>,
    #[serde(default)]
    pub standards: Vec<String>,
    #[serde(default)]
    pub fixes: Vec<String>,
    #[serde(default)]
    pub cities: Vec<String>,
    pub what_drops: String,
    #[serde(alias = "minnesota_lever")]
    pub state_lever: String,
    pub benchmark_contrast: String,
    pub source: String,
}

/// Strict separation of recurring infrastructure grants, loans, watershed money, and one-time pots.
#[derive(Debug, Clone, PartialEq)]
pub struct FundingSummary {
    /// Implied annual capital need ($M/yr) from `funding_need` ($B over 20 years) in scorecard.toml.
    pub annual_need_million: Option<f64>,
    pub has_recurring_infra_grants: bool,
    pub recurring_infra_grants_low: f64,
    pub recurring_infra_grants_high: f64,
    pub has_recurring_infra_loans: bool,
    pub recurring_infra_loans_low: f64,
    pub recurring_infra_loans_high: f64,
    pub has_recurring_watershed: bool,
    pub recurring_watershed_low: f64,
    pub recurring_watershed_high: f64,
    pub has_one_time_infra: bool,
    pub one_time_infra_low: f64,
    pub one_time_infra_high: f64,
}

impl FundingSummary {
    /// Capital burden still carried by local ratepayers/bonds (because loans must be repaid).
    /// Returns `None` if either annual need or recurring grants have not been cataloged yet.
    /// Low end assumes high recurring grants; high end assumes low recurring grants.
    pub fn ratepayer_burden_million(&self) -> Option<(f64, f64)> {
        if !self.has_recurring_infra_grants {
            return None;
        }
        let need = self.annual_need_million?;
        let lo = (need - self.recurring_infra_grants_high).max(0.0);
        let hi = (need - self.recurring_infra_grants_low).max(0.0);
        Some((lo, hi))
    }
}

impl Governance {
    pub fn parse(toml_str: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(toml_str)
    }

    pub fn by_body_id(&self, id: &str) -> Option<&Body> {
        self.body.iter().find(|b| b.id == id)
    }

    /// Compute strictly separated funding totals (never mixing watershed with pipes/plants,
    /// never counting repayable loans as grants, never treating one-time pots as recurring).
    pub fn funding_summary(&self, scorecard: &Scorecard) -> FundingSummary {
        let annual_need_million = scorecard
            .metric
            .iter()
            .find(|m| m.id == "funding_need")
            .and_then(|m| m.state.value)
            .map(|billions| billions * 1000.0 / 20.0);

        let mut summary = FundingSummary {
            annual_need_million,
            has_recurring_infra_grants: false,
            recurring_infra_grants_low: 0.0,
            recurring_infra_grants_high: 0.0,
            has_recurring_infra_loans: false,
            recurring_infra_loans_low: 0.0,
            recurring_infra_loans_high: 0.0,
            has_recurring_watershed: false,
            recurring_watershed_low: 0.0,
            recurring_watershed_high: 0.0,
            has_one_time_infra: false,
            one_time_infra_low: 0.0,
            one_time_infra_high: 0.0,
        };

        for s in &self.funding_stream {
            match (s.scope, s.mechanism, s.cadence) {
                (FundingScope::Infrastructure, FundingMechanism::Grant, FundingCadence::Recurring) => {
                    if let (Some(lo), Some(hi)) = (s.annual_million_low, s.annual_million_high) {
                        summary.has_recurring_infra_grants = true;
                        summary.recurring_infra_grants_low += lo;
                        summary.recurring_infra_grants_high += hi;
                    }
                }
                (FundingScope::Infrastructure, FundingMechanism::Loan, FundingCadence::Recurring) => {
                    if let (Some(lo), Some(hi)) = (s.annual_million_low, s.annual_million_high) {
                        summary.has_recurring_infra_loans = true;
                        summary.recurring_infra_loans_low += lo;
                        summary.recurring_infra_loans_high += hi;
                    }
                }
                (FundingScope::Watershed, _, FundingCadence::Recurring) => {
                    if let (Some(lo), Some(hi)) = (s.annual_million_low, s.annual_million_high) {
                        summary.has_recurring_watershed = true;
                        summary.recurring_watershed_low += lo;
                        summary.recurring_watershed_high += hi;
                    }
                }
                (FundingScope::Infrastructure, _, FundingCadence::OneTime) => {
                    if let (Some(lo), Some(hi)) = (s.total_million_low, s.total_million_high) {
                        summary.has_one_time_infra = true;
                        summary.one_time_infra_low += lo;
                        summary.one_time_infra_high += hi;
                    }
                }
                _ => {}
            }
        }
        summary
    }

    /// Validate bodies, funding streams, seams, and all cross-layer references.
    pub fn check(
        &self,
        scorecard: &Scorecard,
        standards: &Standards,
        cities: &[CityReport],
        fixes: &Fixes,
    ) -> Vec<String> {
        self.check_for(scorecard, standards, cities, fixes, &Profile::minnesota_default())
    }

    /// Validate governance data for any jurisdiction profile.
    pub fn check_for(
        &self,
        scorecard: &Scorecard,
        standards: &Standards,
        cities: &[CityReport],
        fixes: &Fixes,
        profile: &Profile,
    ) -> Vec<String> {
        let mut problems = Vec::new();
        if self.body.is_empty() {
            problems.push("governance: no [[body]] entries".into());
        }
        if self.funding_stream.is_empty() {
            problems.push("governance: no [[funding_stream]] entries".into());
        }
        if self.seam.is_empty() {
            problems.push("governance: no [[seam]] entries".into());
        }

        let metric_ids: HashSet<&str> = scorecard.metric.iter().map(|m| m.id.as_str()).collect();
        let std_ids: HashSet<&str> = standards.standard.iter().map(|s| s.id.as_str()).collect();
        let city_ids: HashSet<&str> = cities.iter().map(|c| c.id.as_str()).collect();
        let fix_ids: HashSet<&str> = fixes.fix.iter().map(|f| f.id.as_str()).collect();

        let benchmark_ids: HashSet<&str> = scorecard.benchmark.iter().map(|b| b.id.as_str()).collect();
        let has_benchmark_registry = !scorecard.benchmark.is_empty();
        let mut body_ids = HashSet::new();
        for b in &self.body {
            if !is_valid_id(&b.id) {
                problems.push(format!("body.{}: id must be lowercase letters, digits and underscores", b.id));
            } else if !body_ids.insert(b.id.as_str()) {
                problems.push(format!("body.{}: id used twice", b.id));
            }
            if !is_valid_id(&b.jurisdiction) {
                problems.push(format!(
                    "body.{}: jurisdiction '{}' must be lowercase letters, digits and underscores",
                    b.id, b.jurisdiction
                ));
            } else if !b.is_state(profile)
                && has_benchmark_registry
                && !benchmark_ids.contains(b.jurisdiction.as_str())
            {
                problems.push(format!(
                    "body.{}: jurisdiction '{}' is not '{}' or a registered [[benchmark]] in data/scorecard.toml",
                    b.id, b.jurisdiction, profile.id
                ));
            }
            if b.name.trim().is_empty() {
                problems.push(format!("body.{}: name is blank", b.id));
            }
            if b.owns.trim().is_empty() {
                problems.push(format!("body.{}: owns is blank", b.id));
            }
            if b.cannot_do.trim().is_empty() {
                problems.push(format!("body.{}: cannot_do is blank", b.id));
            }
            if !is_valid_url(&b.source) {
                problems.push(format!("body.{}: source must be an http:// or https:// link with no spaces", b.id));
            }
        }

        let mut stream_ids = HashSet::new();
        let mut funded_fixes: HashSet<&str> = HashSet::new();
        for s in &self.funding_stream {
            if !is_valid_id(&s.id) {
                problems.push(format!("funding_stream.{}: id must be lowercase letters, digits and underscores", s.id));
            } else if !stream_ids.insert(s.id.as_str()) {
                problems.push(format!("funding_stream.{}: id used twice", s.id));
            }
            if s.name.trim().is_empty() {
                problems.push(format!("funding_stream.{}: name is blank", s.id));
            }
            if !body_ids.contains(s.administrator.as_str()) {
                problems.push(format!("funding_stream.{}: unknown administrator body '{}'", s.id, s.administrator));
            }
            if s.bottleneck.trim().is_empty() {
                problems.push(format!("funding_stream.{}: bottleneck is blank", s.id));
            }
            if !is_valid_url(&s.source) {
                problems.push(format!("funding_stream.{}: source must be an http:// or https:// link with no spaces", s.id));
            }
            if let Some(n) = &s.note {
                if n.trim().is_empty() {
                    problems.push(format!("funding_stream.{}: note cannot be blank", s.id));
                }
            }

            // Enforce cadence-specific numeric ranges cleanly (Guardrails #1 and #2).
            match s.cadence {
                FundingCadence::Recurring => {
                    if s.total_million_low.is_some() || s.total_million_high.is_some() {
                        problems.push(format!(
                            "funding_stream.{}: recurring stream must use annual_million_*, not total_million_*",
                            s.id
                        ));
                    }
                    match (s.annual_million_low, s.annual_million_high) {
                        (Some(lo), Some(hi)) => {
                            if !lo.is_finite() || !hi.is_finite() || lo < 0.0 || lo > hi {
                                problems.push(format!("funding_stream.{}: invalid annual_million range", s.id));
                            }
                        }
                        (None, None) if s.mechanism == FundingMechanism::Rates => {
                            // Local utility bills / home out-of-pocket have no single statewide aggregate;
                            // leaving numbers out obeys the "never guess" rule.
                        }
                        _ => problems.push(format!(
                            "funding_stream.{}: recurring grant/loan stream needs both annual_million_low and annual_million_high",
                            s.id
                        )),
                    }
                }
                FundingCadence::OneTime => {
                    if s.annual_million_low.is_some() || s.annual_million_high.is_some() {
                        problems.push(format!(
                            "funding_stream.{}: one_time stream must use total_million_*, not annual_million_*",
                            s.id
                        ));
                    }
                    match (s.total_million_low, s.total_million_high) {
                        (Some(lo), Some(hi)) if lo.is_finite() && hi.is_finite() && lo >= 0.0 && lo <= hi => {}
                        _ => problems.push(format!(
                            "funding_stream.{}: one_time stream needs valid total_million_low..=total_million_high",
                            s.id
                        )),
                    }
                    if s.period_note.as_deref().is_none_or(|p| p.trim().is_empty()) {
                        problems.push(format!("funding_stream.{}: one_time stream needs a period_note", s.id));
                    }
                }
            }

            let mut seen_fix = HashSet::new();
            for fid in &s.eligible_fixes {
                if !fix_ids.contains(fid.as_str()) {
                    problems.push(format!("funding_stream.{}: unknown fix id '{fid}'", s.id));
                } else if !seen_fix.insert(fid.as_str()) {
                    problems.push(format!("funding_stream.{}: duplicate fix id '{fid}'", s.id));
                } else {
                    funded_fixes.insert(fid.as_str());
                }
            }
        }

        // Every non-home fix in data/fixes.toml must be mapped to at least one funding stream.
        for f in &fixes.fix {
            if f.scale != FixScale::Home && !funded_fixes.contains(f.id.as_str()) {
                problems.push(format!(
                    "governance: fix '{}' ({}) is not covered by any [[funding_stream]]",
                    f.id, f.name
                ));
            }
        }

        let mut seam_ids = HashSet::new();
        for sm in &self.seam {
            if !is_valid_id(&sm.id) {
                problems.push(format!("seam.{}: id must be lowercase letters, digits and underscores", sm.id));
            } else if !seam_ids.insert(sm.id.as_str()) {
                problems.push(format!("seam.{}: id used twice", sm.id));
            }
            if sm.title.trim().is_empty() {
                problems.push(format!("seam.{}: title is blank", sm.id));
            }
            if sm.bodies.is_empty() {
                problems.push(format!("seam.{}: must list at least one body", sm.id));
            }
            for bid in &sm.bodies {
                if !body_ids.contains(bid.as_str()) {
                    problems.push(format!("seam.{}: unknown body id '{bid}'", sm.id));
                }
            }
            for mid in &sm.metrics {
                if !metric_ids.contains(mid.as_str()) {
                    problems.push(format!("seam.{}: unknown scorecard metric id '{mid}'", sm.id));
                }
            }
            for sid in &sm.standards {
                if !std_ids.contains(sid.as_str()) {
                    problems.push(format!("seam.{}: unknown standard id '{sid}'", sm.id));
                }
            }
            for fid in &sm.fixes {
                if !fix_ids.contains(fid.as_str()) {
                    problems.push(format!("seam.{}: unknown fix id '{fid}'", sm.id));
                }
            }
            for cid in &sm.cities {
                if !city_ids.contains(cid.as_str()) {
                    problems.push(format!("seam.{}: unknown city id '{cid}'", sm.id));
                }
            }
            if sm.what_drops.trim().is_empty() {
                problems.push(format!("seam.{}: what_drops is blank", sm.id));
            }
            if sm.state_lever.trim().is_empty() {
                problems.push(format!("seam.{}: {}_lever is blank", sm.id, profile.id));
            }
            if sm.benchmark_contrast.trim().is_empty() {
                problems.push(format!("seam.{}: benchmark_contrast is blank", sm.id));
            }
            if !is_valid_url(&sm.source) {
                problems.push(format!("seam.{}: source must be an http:// or https:// link with no spaces", sm.id));
            }
        }

        problems
    }
}

pub(crate) fn format_millions_range(lo: f64, hi: f64, suffix: &str) -> String {
    if (lo - hi).abs() < f64::EPSILON {
        format!("${}M{suffix}", concentration(lo))
    } else {
        format!("${}M–${}M{suffix}", concentration(lo), concentration(hi))
    }
}

pub(crate) fn format_stream_amount(s: &FundingStream) -> String {
    match s.cadence {
        FundingCadence::Recurring => match (s.annual_million_low, s.annual_million_high) {
            (Some(lo), Some(hi)) => format_millions_range(lo, hi, "/yr"),
            _ => "residual (no statewide total)".into(),
        },
        FundingCadence::OneTime => match (s.total_million_low, s.total_million_high) {
            (Some(lo), Some(hi)) => {
                let amt = format_millions_range(lo, hi, " total");
                match &s.period_note {
                    Some(p) => format!("{amt} ({p})"),
                    None => amt,
                }
            }
            _ => "n/a".into(),
        },
    }
}

fn join_list(items: &[String]) -> String {
    match items.len() {
        0 => "global benchmarks".into(),
        1 => items[0].clone(),
        2 => format!("{} and {}", items[0], items[1]),
        _ => format!("{}, and {}", items[..items.len() - 1].join(", "), items[items.len() - 1]),
    }
}

/// Write `docs/GOVERNANCE.md`: authority map, honest capital funding math, and structural seams.
pub fn governance_report(
    gov: &Governance,
    scorecard: &Scorecard,
    standards: &Standards,
    cities: &[CityReport],
    fixes: &Fixes,
) -> String {
    governance_report_for(
        gov,
        scorecard,
        standards,
        cities,
        fixes,
        &Profile::minnesota_default(),
    )
}

/// Write `docs/GOVERNANCE.md` for any jurisdiction profile.
pub fn governance_report_for(
    gov: &Governance,
    scorecard: &Scorecard,
    standards: &Standards,
    cities: &[CityReport],
    fixes: &Fixes,
    profile: &Profile,
) -> String {
    let summary = gov.funding_summary(scorecard);
    let state_bodies = gov.body.iter().filter(|b| b.is_state(profile)).count();
    let mut peer_names: Vec<String> = Vec::new();
    for b in &gov.body {
        if !b.is_state(profile) {
            let name = scorecard.benchmark_name_for(&b.jurisdiction, profile);
            if !peer_names.contains(&name) {
                peer_names.push(name);
            }
        }
    }
    let peers_label = join_list(&peer_names);
    let need_bn_label = scorecard
        .metric
        .iter()
        .find(|m| m.id == "funding_need")
        .and_then(|m| m.state.value)
        .map(|b| format!("${}B", concentration(b)));
    let need_col_header = match &need_bn_label {
        Some(bn) => format!("Counts against {bn} pipe/plant need?"),
        None => "Counts against 20-yr pipe/plant need?".into(),
    };

    let mut out = String::new();
    let _ = writeln!(out, "# {} water: governance, funding and structural seams\n", profile.name);
    out.push_str("Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.\n\n");
    if profile.id == "minnesota" {
        out.push_str("Layer 3 showed that smaller Minnesota groundwater cities pay **$1,747–$4,840/person** for single-hazard treatment plants while St. Paul's regional plant runs **$556/person**. This page maps who legally owns each piece of the system, where the capital money actually comes from, and where water problems fall between agencies.\n\n");
    } else {
        let _ = writeln!(
            out,
            "This page maps who legally owns each piece of {}'s water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.\n",
            profile.name,
        );
    }
    let stream_word = if gov.funding_stream.len() == 1 {
        "funding stream"
    } else {
        "funding streams"
    };
    let seam_word = if gov.seam.len() == 1 {
        "structural seam"
    } else {
        "structural seams"
    };
    let _ = writeln!(
        out,
        "**{} {} bodies/actor groups mapped (vs. {peers_label}), {} {stream_word} tracked, {} {seam_word} identified.**\n",
        state_bodies,
        profile.name,
        gov.funding_stream.len(),
        gov.seam.len(),
    );

    // Section 1: Capital Funding Reality Check (Guardrails #1 & #2 enforced in code)
    out.push_str("## Capital funding reality check\n\n");
    out.push_str("Three accounting rules keep this table honest:\n");
    if profile.id == "minnesota" {
        out.push_str("1. **Pipes and plants stay separate from watershed money.** Minnesota's EPA-surveyed infrastructure need ($16.9B over 20 years) is strictly municipal pipes, treatment plants, and sewers; Legacy Clean Water Fund watershed spending is listed separately so it never hides the pipe-and-plant shortfall.\n");
        out.push_str("2. **Grants stay separate from loans.** Low-interest PFA loans save interest, but local water bills still repay 100% of the principal.\n");
        out.push_str("3. **One-time pots stay separate from recurring capacity.** Finite money (the 3M settlement, federal IIJA lead-line and emerging-contaminant grants) helps today's projects but cannot be counted as permanent annual funding.\n\n");
    } else {
        let need_phrase = match &need_bn_label {
            Some(bn) => format!("{}'s EPA-surveyed infrastructure need ({bn} over 20 years)", profile.name),
            None => format!("{}'s 20-year EPA-surveyed infrastructure need", profile.name),
        };
        let _ = writeln!(
            out,
            "1. **Pipes and plants stay separate from watershed money.** {need_phrase} is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall."
        );
        out.push_str("2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.\n");
        out.push_str("3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.\n\n");
    }

    let _ = writeln!(out, "| Bucket | Amount | {need_col_header} | Who actually pays |");
    out.push_str("|---|---|---|---|\n");
    if let Some(need) = summary.annual_need_million {
        let bn_text = need_bn_label
            .as_deref()
            .map(|bn| format!(" ({bn} / 20 yrs)"))
            .unwrap_or_default();
        let _ = writeln!(
            out,
            "| **EPA 20-year pipe & plant need (annualized)** | **${}M/yr**{bn_text} | **Baseline need** | Utilities, state, federal |",
            number(need.round()),
        );
    }
    let grants_payer = if profile.id == "minnesota" {
        "State bonding & Legacy appropriation"
    } else {
        "State appropriations & grants"
    };
    let grants_cell = if summary.has_recurring_infra_grants {
        format_millions_range(
            summary.recurring_infra_grants_low,
            summary.recurring_infra_grants_high,
            "/yr",
        )
    } else {
        "not yet cataloged".into()
    };
    let loans_cell = if summary.has_recurring_infra_loans {
        format_millions_range(
            summary.recurring_infra_loans_low,
            summary.recurring_infra_loans_high,
            "/yr",
        )
    } else {
        "not yet cataloged".into()
    };
    let watershed_cell = if summary.has_recurring_watershed {
        format_millions_range(
            summary.recurring_watershed_low,
            summary.recurring_watershed_high,
            "/yr",
        )
    } else {
        "not yet cataloged".into()
    };
    let one_time_cell = if summary.has_one_time_infra {
        format_millions_range(
            summary.one_time_infra_low,
            summary.one_time_infra_high,
            " total",
        )
    } else {
        "not yet cataloged".into()
    };

    let _ = writeln!(
        out,
        "| {} | {grants_cell} | Yes — directly lowers local bills | {grants_payer} |",
        profile.grants_report_label(),
    );
    let _ = writeln!(
        out,
        "| {} | {loans_cell} | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |",
        profile.loans_report_label(),
    );
    if let Some((lo, hi)) = summary.ratepayer_burden_million() {
        let loan_note = if summary.has_recurring_infra_loans {
            format!(
                " (only {} fits in {})",
                format_millions_range(
                    summary.recurring_infra_loans_low,
                    summary.recurring_infra_loans_high,
                    "/yr"
                ),
                profile.loans_short_label(),
            )
        } else {
            String::new()
        };
        let _ = writeln!(
            out,
            "| **Remaining annual capital burden after recurring grants** | **{}** | **Carried by local bills, municipal debt, or one-time aid** | Local ratepayers{loan_note} |",
            format_millions_range(lo.round(), hi.round(), "/yr"),
        );
    }
    let _ = writeln!(
        out,
        "| {} | {watershed_cell} | **No** — lakes, farms, monitoring & source protection | {} |",
        profile.watershed_report_label(),
        profile.watershed_payer(),
    );
    let _ = writeln!(
        out,
        "| {} | {one_time_cell} | **Temporary** — expires or restricted by geography | {} |",
        profile.one_time_report_label(),
        profile.one_time_payer(),
    );

    // Section 2: Who owns what
    let _ = writeln!(out, "\n## Who owns what: {} vs. {peers_label}\n", profile.name);
    out.push_str("| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |\n");
    out.push_str("|---|---|---|---|---|\n");
    for b in &gov.body {
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} |",
            escape_cell(&scorecard.benchmark_name_for(&b.jurisdiction, profile)),
            escape_cell(&b.name),
            b.role.label(),
            escape_cell(&b.owns),
            escape_cell(&b.cannot_do),
        );
    }

    // Section 3: Funding streams
    let fix_map: HashMap<&str, &str> = fixes.fix.iter().map(|f| (f.id.as_str(), f.name.as_str())).collect();
    out.push_str("\n## Funding streams\n\n");
    out.push_str("| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |\n");
    out.push_str("|---|---|---|---|---|---|---|\n");
    for s in &gov.funding_stream {
        let admin = gov.by_body_id(&s.administrator).map_or(s.administrator.as_str(), |b| b.name.as_str());
        let fix_names: Vec<&str> = s
            .eligible_fixes
            .iter()
            .filter_map(|id| fix_map.get(id.as_str()).copied())
            .collect();
        let fixes_col = if fix_names.is_empty() { "wastewater / non-tap".into() } else { fix_names.join("; ") };
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} | {} |",
            escape_cell(&s.name),
            escape_cell(admin),
            s.scope.label(),
            s.mechanism.label(),
            escape_cell(&format_stream_amount(s)),
            escape_cell(&fixes_col),
            escape_cell(&s.bottleneck),
        );
    }

    // Section 4: Structural seams anchored to real cities and levers
    let city_map: HashMap<&str, &str> = cities.iter().map(|c| (c.id.as_str(), c.name.as_str())).collect();
    out.push_str("\n## Structural seams (where problems fall through)\n");
    for sm in &gov.seam {
        let _ = writeln!(out, "\n### {}\n", sm.title);
        let body_names: Vec<&str> = sm
            .bodies
            .iter()
            .filter_map(|id| gov.by_body_id(id).map(|b| b.name.as_str()))
            .collect();
        let _ = writeln!(out, "- **Bodies involved:** {}", body_names.join("; "));
        if !sm.cities.is_empty() {
            let city_names: Vec<&str> = sm.cities.iter().filter_map(|id| city_map.get(id.as_str()).copied()).collect();
            let _ = writeln!(out, "- **Visible right now in:** {}", city_names.join(", "));
        }
        if !sm.standards.is_empty() {
            let std_names: Vec<&str> = sm
                .standards
                .iter()
                .filter_map(|id| standards.by_id(id).map(|s| s.name.as_str()))
                .collect();
            let _ = writeln!(out, "- **Hazards affected:** {}", std_names.join(", "));
        }
        if !sm.metrics.is_empty() {
            let metric_names: Vec<&str> = sm
                .metrics
                .iter()
                .filter_map(|id| scorecard.metric.iter().find(|m| m.id == *id).map(|m| m.name.as_str()))
                .collect();
            let _ = writeln!(out, "- **Scorecard measures:** {}", metric_names.join("; "));
        }
        let _ = writeln!(out, "- **What drops through the seam:** {}", sm.what_drops);
        let _ = writeln!(out, "- **Concrete {} lever:** {}", profile.name, sm.state_lever);
        let _ = writeln!(out, "- **Global benchmark contrast:** {}", sm.benchmark_contrast);
        let _ = writeln!(out, "- [source]({})", sm.source);
    }

    // Section 5: Notes and sources
    out.push_str("\n## Notes and sources\n");
    for b in &gov.body {
        let _ = writeln!(
            out,
            "\n**{}** (`{}`) — {}",
            b.name,
            b.id,
            scorecard.benchmark_name_for(&b.jurisdiction, profile)
        );
        let _ = writeln!(out, "  - Owns: {}", b.owns);
        let _ = writeln!(out, "  - Limit: {} [source]({})", b.cannot_do, b.source);
    }
    for s in &gov.funding_stream {
        let _ = writeln!(out, "\n**{}** (`{}`)", s.name, s.id);
        let _ = writeln!(
            out,
            "  - {} · {} · {} · {}",
            s.scope.label(),
            s.mechanism.label(),
            s.cadence.label(),
            format_stream_amount(s),
        );
        if let Some(n) = &s.note {
            let _ = writeln!(out, "  - {n}");
        }
        let _ = writeln!(out, "  - Bottleneck: {} [source]({})", s.bottleneck, s.source);
    }

    out
}
