//! Legal bar vs. health bar for drinking water, plus city report checks.

use crate::profile::Profile;
use crate::{escape_cell, is_single_line_non_empty, is_valid_id, is_valid_url, number};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Standards {
    pub standard: Vec<Standard>,
    #[serde(default)]
    pub global_benchmark: Vec<GlobalTapBenchmark>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GlobalTapBenchmark {
    pub id: String,
    pub topic: String,
    pub standard_ids: Vec<String>,
    #[serde(alias = "st_paul_now")]
    pub flagship_now: String,
    pub metro_worst: String,
    pub global_best: String,
    pub global_place: String,
    pub why_gap: String,
    pub source: String,
}

/// Verified snapshot exported by `models/st_paul_upgrade` (`cortenforge 0.10.0`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StPaulUpgradeModel {
    pub meta: StPaulUpgradeMeta,
    #[serde(default)]
    pub scenario: Vec<StPaulUpgradeScenario>,
    #[serde(default)]
    pub gate_check: Vec<StPaulUpgradeGateCheck>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StPaulUpgradeMeta {
    pub city: String,
    pub engine: String,
    pub title: String,
    pub population: u64,
    pub lsl_grant_share_pct: f64,
    pub regional_export_mgd: f64,
    pub swtr_note: String,
    pub assumptions_note: String,
    pub key_finding: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StPaulUpgradeScenario {
    pub id: String,
    pub label: String,
    pub lsl_rate_per_yr: f64,
    pub lsl_years_nominal: f64,
    pub interim_pou_pct: f64,
    pub gac_ebct_min: f64,
    pub gac_regen_years: f64,
    pub dma_coverage_pct: f64,
    pub main_renewal_mi_yr: f64,
    pub lead_90th_ppb: f64,
    pub pfoa_ppt: f64,
    pub sum4_pfas_ppt: f64,
    pub tthm_ppb: f64,
    pub haa5_ppb: f64,
    pub water_loss_pct: f64,
    pub breaks_per_100mi: f64,
    pub lsl_capex_m: f64,
    pub gac_capex_m: f64,
    pub leak_grid_capex_m: f64,
    pub non_lead_capex_m: f64,
    pub total_capex_m: f64,
    pub non_lead_per_person: f64,
    pub total_per_person: f64,
    pub net_ratepayer_npv_m: f64,
    pub stressed_npv_m: f64,
    pub monthly_bill_impact_usd: f64,
    pub passed: bool,
    pub checks_passed: usize,
    pub checks_total: usize,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StPaulUpgradeGateCheck {
    pub id: String,
    pub name: String,
    pub is_holdout: bool,
    pub actual: f64,
    pub threshold: f64,
    pub op: String,
    pub unit: String,
    pub passed: bool,
    pub note: String,
}

impl StPaulUpgradeModel {
    pub fn parse(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    pub fn check(&self, cities: &[CityReport]) -> Vec<String> {
        let mut problems = Vec::new();
        if !cities.iter().any(|c| c.id == self.meta.city) {
            problems.push(format!(
                "st_paul_upgrade_model: unknown city '{}'",
                self.meta.city
            ));
        }
        if self.scenario.is_empty() {
            problems.push("st_paul_upgrade_model: no [[scenario]] entries".into());
        }
        if self.gate_check.is_empty() {
            problems.push("st_paul_upgrade_model: no [[gate_check]] entries".into());
        }
        for s in &self.scenario {
            if !is_valid_id(&s.id) {
                problems.push(format!("st_paul_upgrade_model.scenario.{}: invalid id", s.id));
            }
            if s.checks_passed > s.checks_total || s.checks_total == 0 {
                problems.push(format!(
                    "st_paul_upgrade_model.scenario.{}: invalid check count {}/{}",
                    s.id, s.checks_passed, s.checks_total
                ));
            }
            if s.passed != (s.checks_passed == s.checks_total) {
                problems.push(format!(
                    "st_paul_upgrade_model.scenario.{}: passed flag inconsistent with check counts",
                    s.id
                ));
            }
        }
        problems
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Standard {
    pub id: String,
    pub name: String,
    pub unit: String,
    pub why_gap: String,
    pub legal: Option<Bar>,
    pub health: Option<Bar>,
    pub health_note: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bar {
    pub value: f64,
    pub label: String,
    pub source: String,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HealthViolation {
    pub date: String,
    pub rule: String,
    pub contaminant: String,
    pub summary: String,
    pub source: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CityReport {
    pub id: String,
    pub name: String,
    pub utility: String,
    pub pwsid: String,
    pub population: u64,
    pub source_water: String,
    pub year: u16,
    pub source: String,
    pub note: Option<String>,
    pub reading: Vec<CityReading>,
    #[serde(default)]
    pub violation: Vec<HealthViolation>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CityReading {
    pub standard: String,
    pub value: Option<f64>,
    pub low: Option<f64>,
    pub high: Option<f64>,
    pub unit: String,
    pub year: Option<u16>,
    pub basis: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GapKind {
    Unregulated,
    HealthIsZero { legal: f64 },
    StricterHealth { legal: f64, health: f64 },
    SameBar { value: f64 },
    GroupHealthOnly { legal: f64 },
    NeitherSet,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CityStatus {
    NotDetected,
    FailsLegal,
    UnregulatedAboveHealth,
    PassesLegalFailsHealth,
    PeakAboveHealth,
    PassesLegalGroupHealth,
    PassesBoth,
}

impl Standards {
    pub fn parse(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    pub fn by_id(&self, id: &str) -> Option<&Standard> {
        self.standard.iter().find(|s| s.id == id)
    }

    /// Every problem found in `data/standards.toml`. Empty means clean.
    pub fn check(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.standard.is_empty() {
            problems.push("standards file has no entries".into());
            return problems;
        }
        let mut seen = HashSet::new();
        for s in &self.standard {
            let label = if s.id.trim().is_empty() { "<empty>" } else { s.id.as_str() };
            if !is_valid_id(&s.id) {
                problems.push(format!("{label}: id must start with a lowercase letter and use only a-z, 0-9 and _"));
            } else if !seen.insert(s.id.as_str()) {
                problems.push(format!("{}: id used twice", s.id));
            }
            if !is_single_line_non_empty(&s.name) {
                problems.push(format!("{label}: name must be a non-empty single line"));
            }
            if !is_single_line_non_empty(&s.unit) {
                problems.push(format!("{label}: unit must be a non-empty single line"));
            }
            if s.why_gap.trim().is_empty() {
                problems.push(format!("{label}: why_gap cannot be blank"));
            }
            if let Some(b) = &s.legal {
                problems.extend(b.problems().into_iter().map(|p| format!("{label}.legal: {p}")));
            }
            if let Some(b) = &s.health {
                problems.extend(b.problems().into_iter().map(|p| format!("{label}.health: {p}")));
                if let Some(n) = &s.health_note {
                    if n.trim().is_empty() {
                        problems.push(format!("{label}: health_note cannot be blank"));
                    }
                }
            } else if s.health_note.as_deref().is_none_or(|n| n.trim().is_empty()) {
                problems.push(format!("{label}: no single health value, so health_note is required"));
            }
            if let (Some(legal), Some(health)) = (&s.legal, &s.health) {
                if legal.value.is_finite() && health.value.is_finite() && health.value > legal.value {
                    problems.push(format!("{label}: health bar ({}) cannot be looser than legal bar ({})", health.value, legal.value));
                }
            }
        }
        let mut seen_gb = HashSet::new();
        for gb in &self.global_benchmark {
            let label = if gb.id.trim().is_empty() { "<empty>" } else { gb.id.as_str() };
            if !is_valid_id(&gb.id) {
                problems.push(format!("global_benchmark.{label}: id must start with a lowercase letter and use only a-z, 0-9 and _"));
            } else if !seen_gb.insert(gb.id.as_str()) {
                problems.push(format!("global_benchmark.{}: id used twice", gb.id));
            }
            if !is_single_line_non_empty(&gb.topic) {
                problems.push(format!("global_benchmark.{label}: topic must be a non-empty single line"));
            }
            if gb.standard_ids.is_empty() {
                problems.push(format!("global_benchmark.{label}: standard_ids cannot be empty"));
            }
            for sid in &gb.standard_ids {
                if !seen.contains(sid.as_str()) {
                    problems.push(format!("global_benchmark.{label}: unknown standard id '{sid}'"));
                }
            }
            if !is_single_line_non_empty(&gb.flagship_now) {
                problems.push(format!("global_benchmark.{label}: flagship_now must be a non-empty single line"));
            }
            if !is_single_line_non_empty(&gb.metro_worst) {
                problems.push(format!("global_benchmark.{label}: metro_worst must be a non-empty single line"));
            }
            if !is_single_line_non_empty(&gb.global_best) {
                problems.push(format!("global_benchmark.{label}: global_best must be a non-empty single line"));
            }
            if !is_single_line_non_empty(&gb.global_place) {
                problems.push(format!("global_benchmark.{label}: global_place must be a non-empty single line"));
            }
            if gb.why_gap.trim().is_empty() {
                problems.push(format!("global_benchmark.{label}: why_gap cannot be blank"));
            }
            if !is_valid_url(&gb.source) {
                problems.push(format!("global_benchmark.{label}: source must be an http:// or https:// link with no spaces"));
            }
        }
        problems
    }
}

impl Bar {
    fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if !self.value.is_finite() || self.value < 0.0 {
            problems.push("value must be a finite non-negative number".into());
        }
        if !is_single_line_non_empty(&self.label) {
            problems.push("label must be a non-empty single line".into());
        }
        if !is_valid_url(&self.source) {
            problems.push("source must be an http:// or https:// link with no spaces".into());
        }
        if let Some(n) = &self.note {
            if n.trim().is_empty() {
                problems.push("note cannot be blank".into());
            }
        }
        problems
    }
}

impl Standard {
    pub fn gap(&self) -> GapKind {
        match (&self.legal, &self.health) {
            (None, Some(_)) => GapKind::Unregulated,
            (Some(l), Some(h)) if h.value == 0.0 && l.value > 0.0 => GapKind::HealthIsZero { legal: l.value },
            (Some(l), Some(h)) if h.value < l.value => GapKind::StricterHealth { legal: l.value, health: h.value },
            (Some(l), Some(_)) => GapKind::SameBar { value: l.value },
            (Some(l), None) => GapKind::GroupHealthOnly { legal: l.value },
            (None, None) => GapKind::NeitherSet,
        }
    }
}

impl CityReport {
    pub fn parse(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    /// Check a city report against the standards table. Empty means clean.
    pub fn check(&self, standards: &Standards) -> Vec<String> {
        let mut problems = Vec::new();
        let label = if self.id.trim().is_empty() { "<empty>" } else { self.id.as_str() };
        if !is_valid_id(&self.id) {
            problems.push(format!("city.{label}: id must start with a lowercase letter and use only a-z, 0-9 and _"));
        }
        if !is_single_line_non_empty(&self.name) {
            problems.push(format!("city.{label}: name must be a non-empty single line"));
        }
        if !is_single_line_non_empty(&self.utility) {
            problems.push(format!("city.{label}: utility must be a non-empty single line"));
        }
        if !is_single_line_non_empty(&self.pwsid) {
            problems.push(format!("city.{label}: pwsid must be a non-empty single line"));
        }
        if self.population == 0 {
            problems.push(format!("city.{label}: population must be greater than zero"));
        }
        if !is_single_line_non_empty(&self.source_water) {
            problems.push(format!("city.{label}: source_water must be a non-empty single line"));
        }
        if !(1900..=2100).contains(&self.year) {
            problems.push(format!("city.{label}: year {} looks wrong (expected 1900..=2100)", self.year));
        }
        if !is_valid_url(&self.source) {
            problems.push(format!("city.{label}: source must be an http:// or https:// link with no spaces"));
        }
        if let Some(n) = &self.note {
            if n.trim().is_empty() {
                problems.push(format!("city.{label}: note cannot be blank"));
            }
        }
        if self.reading.is_empty() {
            problems.push(format!("city.{label}: report has no readings"));
        }
        for (idx, v) in self.violation.iter().enumerate() {
            let vlabel = format!("city.{label}.violation[{idx}]");
            if !is_single_line_non_empty(&v.date) {
                problems.push(format!("{vlabel}: date must be a non-empty single line"));
            }
            if !is_single_line_non_empty(&v.rule) {
                problems.push(format!("{vlabel}: rule must be a non-empty single line"));
            }
            if !is_single_line_non_empty(&v.contaminant) {
                problems.push(format!("{vlabel}: contaminant must be a non-empty single line"));
            }
            if !is_single_line_non_empty(&v.summary) {
                problems.push(format!("{vlabel}: summary must be a non-empty single line"));
            }
            if !is_valid_url(&v.source) {
                problems.push(format!(
                    "{vlabel}: source must be an http:// or https:// link with no spaces"
                ));
            }
        }

        let std_map: HashMap<&str, &Standard> = standards.standard.iter().map(|s| (s.id.as_str(), s)).collect();
        let mut seen = HashSet::new();
        for r in &self.reading {
            let rlabel = format!("city.{label}.{}", r.standard);
            if !seen.insert(r.standard.as_str()) {
                problems.push(format!("{rlabel}: standard listed twice"));
            }
            match std_map.get(r.standard.as_str()) {
                None => problems.push(format!("{rlabel}: unknown standard id")),
                Some(std) => {
                    if r.unit != std.unit {
                        problems.push(format!("{rlabel}: unit '{}' does not match standard unit '{}'", r.unit, std.unit));
                    }
                }
            }
            if let Some(y) = r.year {
                if !(1900..=2100).contains(&y) {
                    problems.push(format!("{rlabel}: year {y} looks wrong (expected 1900..=2100)"));
                }
            }
            if let Some(b) = &r.basis {
                if !is_single_line_non_empty(b) {
                    problems.push(format!("{rlabel}: basis must be a non-empty single line"));
                }
            }
            match r.value {
                None => {
                    if r.note.as_deref().is_none_or(|n| n.trim().is_empty()) {
                        problems.push(format!("{rlabel}: no value, so it needs a note"));
                    }
                    if r.low.is_some() || r.high.is_some() {
                        problems.push(format!("{rlabel}: no value, so low and high must be left out"));
                    }
                }
                Some(v) => {
                    if !v.is_finite() || v < 0.0 {
                        problems.push(format!("{rlabel}: value must be a finite non-negative number"));
                    }
                    if let Some(n) = &r.note {
                        if n.trim().is_empty() {
                            problems.push(format!("{rlabel}: note cannot be blank"));
                        }
                    }
                    match (r.low, r.high) {
                        (None, None) => {}
                        (Some(lo), Some(hi)) => {
                            if !lo.is_finite() || !hi.is_finite() || lo < 0.0 || hi < 0.0 {
                                problems.push(format!("{rlabel}: low and high must be finite non-negative numbers"));
                            } else if lo > v || v > hi {
                                problems.push(format!("{rlabel}: value is outside low..high"));
                            }
                        }
                        _ => problems.push(format!("{rlabel}: set both low and high, or neither")),
                    }
                }
            }
        }
        problems
    }
}

impl CityReading {
    pub fn evaluate(&self, standard: &Standard) -> CityStatus {
        let Some(v) = self.value else {
            return CityStatus::NotDetected;
        };
        let peak = self.high.unwrap_or(v);
        if let Some(legal) = &standard.legal {
            if v > legal.value {
                return CityStatus::FailsLegal;
            }
        }
        match (&standard.legal, &standard.health) {
            (None, Some(health)) if v > health.value => CityStatus::UnregulatedAboveHealth,
            (Some(_), Some(health)) if v > health.value => CityStatus::PassesLegalFailsHealth,
            (_, Some(health)) if peak > health.value => CityStatus::PeakAboveHealth,
            (Some(_), None) => CityStatus::PassesLegalGroupHealth,
            _ => CityStatus::PassesBoth,
        }
    }
}

/// Format small concentrations cleanly (e.g. 0.02, 0.24, 0.91, 8, 1,300).
pub fn concentration(x: f64) -> String {
    let x = if x == 0.0 { 0.0 } else { x };
    if x.abs() >= 100.0 || x.fract() == 0.0 {
        return number(x);
    }
    let formatted = format!("{x:.2}");
    formatted.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn bar_cell(bar: Option<&Bar>, unit: &str, fallback: &str) -> String {
    match bar {
        None => fallback.into(),
        Some(b) => format!("{} {unit} ({})", concentration(b.value), b.label),
    }
}

fn gap_cell(s: &Standard) -> String {
    match s.gap() {
        GapKind::Unregulated => "**no legal limit**".into(),
        GapKind::HealthIsZero { legal } => {
            format!("**legal allows {} {}**, health goal is 0", concentration(legal), s.unit)
        }
        GapKind::StricterHealth { legal, health } => {
            let factor = legal / health;
            format!("**health bar is {}x stricter**", number(factor))
        }
        GapKind::SameBar { .. } => "same bar".into(),
        GapKind::GroupHealthOnly { .. } => "group limit (individual goals down to 0)".into(),
        GapKind::NeitherSet => "no bar set".into(),
    }
}

fn city_status_cell(status: CityStatus) -> &'static str {
    match status {
        CityStatus::NotDetected => "not detected",
        CityStatus::FailsLegal => "**fails legal limit**",
        CityStatus::UnregulatedAboveHealth => "**unregulated; above health bar**",
        CityStatus::PassesLegalFailsHealth => "**passes legal, fails health**",
        CityStatus::PeakAboveHealth => "**peak above health bar**",
        CityStatus::PassesLegalGroupHealth => "passes legal (group limit)",
        CityStatus::PassesBoth => "passes both",
    }
}

fn short_status_badge(status: CityStatus) -> &'static str {
    match status {
        CityStatus::NotDetected => "—",
        CityStatus::FailsLegal => "**FAILS LEGAL**",
        CityStatus::UnregulatedAboveHealth => "**unreg > health**",
        CityStatus::PassesLegalFailsHealth => "**fails health**",
        CityStatus::PeakAboveHealth => "**peak > health**",
        CityStatus::PassesLegalGroupHealth => "legal (group)",
        CityStatus::PassesBoth => "ok",
    }
}

pub(crate) fn city_reading_cell(r: &CityReading) -> String {
    let Some(v) = r.value else {
        return "not detected".into();
    };
    let mut s = format!("{} {}", concentration(v), r.unit);
    if let (Some(lo), Some(hi)) = (r.low, r.high) {
        if lo != hi {
            let _ = write!(s, " (range {}–{})", concentration(lo), concentration(hi));
        }
    }
    if let Some(b) = &r.basis {
        let _ = write!(s, ", {b}");
    }
    s
}

/// Write `docs/STANDARDS.md`: legal bar vs. health bar, plus city tap-water checks.
pub fn standards_report(
    standards: &Standards,
    cities: &[CityReport],
    st_paul_upgrade: Option<&StPaulUpgradeModel>,
) -> String {
    standards_report_for(standards, cities, st_paul_upgrade, &Profile::minnesota_default())
}

/// Write `docs/STANDARDS.md` for any jurisdiction profile.
pub fn standards_report_for(
    standards: &Standards,
    cities: &[CityReport],
    st_paul_upgrade: Option<&StPaulUpgradeModel>,
    profile: &Profile,
) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# {} drinking water: legal bar vs. health bar\n", profile.name);
    out.push_str("Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.\n\n");
    let _ = writeln!(
        out,
        "Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and {} guidance values) are based on health alone.\n",
        profile.health_agency_label(),
    );

    let unregulated = standards.standard.iter().filter(|s| matches!(s.gap(), GapKind::Unregulated)).count();
    let looser_legal = standards
        .standard
        .iter()
        .filter(|s| matches!(s.gap(), GapKind::HealthIsZero { .. } | GapKind::StricterHealth { .. }))
        .count();
    let unreg_verb = if unregulated == 1 { "has" } else { "have" };
    let looser_verb = if looser_legal == 1 { "has" } else { "have" };
    let _ = writeln!(
        out,
        "**{} hazards tracked: {} {unreg_verb} no legal limit at all, {} {looser_verb} a legal limit looser than the health bar.**\n",
        standards.standard.len(),
        unregulated,
        looser_legal,
    );

    out.push_str("## Legal bar vs. health bar\n\n");
    let _ = writeln!(
        out,
        "| Contaminant | Legal bar ({} city must meet) | Health bar | Gap |",
        escape_cell(&profile.short_name)
    );
    out.push_str("|---|---|---|---|\n");
    for s in &standards.standard {
        let legal = bar_cell(s.legal.as_ref(), &s.unit, "none (unregulated)");
        let health = bar_cell(
            s.health.as_ref(),
            &s.unit,
            s.health_note.as_deref().unwrap_or("none"),
        );
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} |",
            escape_cell(&s.name),
            escape_cell(&legal),
            escape_cell(&health),
            escape_cell(&gap_cell(s)),
        );
    }

    if !standards.global_benchmark.is_empty() {
        let _ = writeln!(out, "\n## {} vs. global best-in-class\n", profile.metro_name);
        let _ = writeln!(
            out,
            "| Dimension | {} now | Metro worst | Global best-in-class | Why it matters |",
            escape_cell(&profile.flagship_city)
        );
        out.push_str("|---|---|---|---|---|\n");
        for gb in &standards.global_benchmark {
            let _ = writeln!(
                out,
                "| {} | {} | {} | **{}** ({}) | {} [source]({}) |",
                escape_cell(&gb.topic),
                escape_cell(&gb.flagship_now),
                escape_cell(&gb.metro_worst),
                escape_cell(&gb.global_best),
                escape_cell(&gb.global_place),
                escape_cell(&gb.why_gap),
                gb.source,
            );
        }
    }

    if let Some(sp) = st_paul_upgrade {
        out.push_str("\n## CortenForge Goodhart-gated plan: St. Paul (SPRWS) to global best-in-class\n\n");
        let _ = writeln!(
            out,
            "Generated by `{}` (`models/st_paul_upgrade` -> `data/st_paul_upgrade_model.toml`). {}\n",
            sp.meta.engine, sp.meta.key_finding
        );
        let _ = writeln!(out, "> **US EPA SWTR constraint:** {}\n", sp.meta.swtr_note);
        let _ = writeln!(out, "> **Anchors vs. assumptions:** {}\n", sp.meta.assumptions_note);
        out.push_str("| Scenario | Lead / Filters | McCarrons GAC | DMA / Mains | Lead / PFAS / TTHM / Loss | Non-Lead Capex | Total Capex | Net Bill/Mo | Goodhart Gate |\n");
        out.push_str("|---|---|---|---|---|---|---|---|---|\n");
        for s in &sp.scenario {
            let verdict = if s.passed {
                format!("**PASS ({}/{})**", s.checks_passed, s.checks_total)
            } else {
                format!("FAIL ({}/{})", s.checks_passed, s.checks_total)
            };
            let gac_cell = if s.gac_ebct_min < 0.1 {
                "none".to_string()
            } else {
                format!("{:.1}m / {:.2}yr", s.gac_ebct_min, s.gac_regen_years)
            };
            let _ = writeln!(
                out,
                "| {} | {:.0}/yr ({:.0}% PoU) | {} | {:.0}% / {:.1} mi/yr | {:.1} ppb / {:.2} ppt / {:.1} ppb / {:.2}% | **${:.1}M** (${}/p) | ${:.1}M | **${:.2}** | {} |",
                escape_cell(&s.label),
                s.lsl_rate_per_yr,
                s.interim_pou_pct,
                gac_cell,
                s.dma_coverage_pct,
                s.main_renewal_mi_yr,
                s.lead_90th_ppb,
                s.sum4_pfas_ppt,
                s.tthm_ppb,
                s.water_loss_pct,
                s.non_lead_capex_m,
                number(s.non_lead_per_person),
                s.total_capex_m,
                s.monthly_bill_impact_usd,
                verdict,
            );
        }
    }

    if cities.len() > 1 {
        out.push_str("\n## City comparison matrix\n\n");
        out.push_str("`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.\n\n");
        out.push_str("| Contaminant |");
        for c in cities {
            let _ = write!(out, " {} |", escape_cell(&c.name));
        }
        out.push_str("\n|---|");
        for _ in cities {
            out.push_str("---|");
        }
        out.push('\n');
        for s in &standards.standard {
            let _ = write!(out, "| {} |", escape_cell(&s.name));
            for c in cities {
                let badge = c
                    .reading
                    .iter()
                    .find(|r| r.standard == s.id)
                    .map_or("—", |r| short_status_badge(r.evaluate(s)));
                let _ = write!(out, " {badge} |");
            }
            out.push('\n');
        }
    }

    for city in cities {
        let _ = writeln!(out, "\n## {} ({}, {})\n", city.name, city.utility, city.year);
        let _ = writeln!(
            out,
            "PWSID `{}` · ~{} people · {}. [Water quality report]({})\n",
            city.pwsid,
            number(city.population as f64),
            city.source_water,
            city.source,
        );
        if let Some(n) = &city.note {
            let _ = writeln!(out, "{n}\n");
        }

        let mut passes_legal_fails_health = 0usize;
        let mut unreg_or_peak = 0usize;
        let mut fails_legal = 0usize;
        for r in &city.reading {
            if let Some(std) = standards.by_id(&r.standard) {
                match r.evaluate(std) {
                    CityStatus::FailsLegal => fails_legal += 1,
                    CityStatus::PassesLegalFailsHealth => passes_legal_fails_health += 1,
                    CityStatus::UnregulatedAboveHealth | CityStatus::PeakAboveHealth => unreg_or_peak += 1,
                    _ => {}
                }
            }
        }
        let legal_word = if fails_legal == 1 { "legal failure" } else { "legal failures" };
        let pass_phrase = if passes_legal_fails_health == 1 {
            "passes legal but fails the health bar"
        } else {
            "pass legal but fail the health bar"
        };
        let _ = writeln!(
            out,
            "**Summary:** {} {legal_word}, {} {pass_phrase}, {} unregulated or peak spikes above health guidance.\n",
            fails_legal,
            passes_legal_fails_health,
            unreg_or_peak,
        );

        out.push_str("| Contaminant | City tap result | Legal bar | Health bar | Verdict |\n");
        out.push_str("|---|---|---|---|---|\n");
        for r in &city.reading {
            let Some(std) = standards.by_id(&r.standard) else { continue };
            let legal = std
                .legal
                .as_ref()
                .map_or("unregulated".into(), |b| format!("{} {}", concentration(b.value), std.unit));
            let health = std
                .health
                .as_ref()
                .map_or("group (down to 0)".into(), |b| format!("{} {}", concentration(b.value), std.unit));
            let verdict = city_status_cell(r.evaluate(std));
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {} |",
                escape_cell(&std.name),
                escape_cell(&city_reading_cell(r)),
                escape_cell(&legal),
                escape_cell(&health),
                escape_cell(verdict),
            );
        }

        if !city.violation.is_empty() {
            out.push_str("\n### Documented EPA SDWIS health-based violations (2020–2026)\n");
            for v in &city.violation {
                let _ = writeln!(
                    out,
                    "- **{}** ({} · {}): {} [EPA SDWIS]({})",
                    v.date, v.rule, v.contaminant, v.summary, v.source
                );
            }
        }

        let noted: Vec<&CityReading> = city.reading.iter().filter(|r| r.note.is_some()).collect();
        if !noted.is_empty() {
            out.push_str("\n### City notes\n");
            for r in noted {
                if let (Some(std), Some(note)) = (standards.by_id(&r.standard), &r.note) {
                    let _ = writeln!(out, "- **{}**: {note}", std.name);
                }
            }
        }
    }

    out.push_str("\n## Standards notes and sources\n");
    for s in &standards.standard {
        let _ = writeln!(out, "\n**{}** (`{}`)", s.name, s.id);
        let _ = writeln!(out, "  - {}", s.why_gap);
        if let Some(b) = &s.legal {
            let _ = write!(out, "  - Legal ({}): {} {}.", b.label, concentration(b.value), s.unit);
            if let Some(n) = &b.note {
                let _ = write!(out, " {n}");
            }
            let _ = writeln!(out, " [source]({})", b.source);
        } else {
            out.push_str("  - Legal: no enforceable federal or state drinking water limit.\n");
        }
        if let Some(b) = &s.health {
            let _ = write!(out, "  - Health ({}): {} {}.", b.label, concentration(b.value), s.unit);
            if let Some(n) = &b.note {
                let _ = write!(out, " {n}");
            }
            let _ = writeln!(out, " [source]({})", b.source);
        } else if let Some(n) = &s.health_note {
            let _ = writeln!(out, "  - Health: {n}");
        }
    }
    out
}
