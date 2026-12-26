//! Water scorecard engine: read the numbers, check them, write the reports and site.

#![forbid(unsafe_code)]

pub mod blueprint;
pub mod counties;
pub mod fixes;
pub mod governance;
pub mod profile;
pub mod regional;
pub mod site;
pub mod standards;
pub mod template;
pub mod workspace;

use crate::profile::Profile;

use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};
use std::fmt::Write as _;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scorecard {
    #[serde(default)]
    pub benchmark: Vec<Benchmark>,
    pub metric: Vec<Metric>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Benchmark {
    pub id: String,
    pub name: String,
    pub context: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Metric {
    pub id: String,
    pub theme: String,
    pub name: String,
    pub unit: String,
    pub better: Better,
    pub note: Option<String>,
    pub target: Option<Target>,
    #[serde(alias = "minnesota", alias = "local")]
    pub state: Reading,
    #[serde(default)]
    pub benchmarks: BTreeMap<String, Reading>,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Better {
    Lower,
    Higher,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    pub value: f64,
    pub from: String,
    pub why: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Conf {
    High,
    Medium,
    Low,
}

/// One place's number for one measure. No `value` means we looked and found
/// no number; `note` then says what we did find.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reading {
    pub value: Option<f64>,
    pub low: Option<f64>,
    pub high: Option<f64>,
    pub year: Option<u16>,
    pub conf: Option<Conf>,
    pub source: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Status {
    AtLevel,
    /// Behind the target by this much, in the measure's unit.
    Behind(f64),
    NotMeasured,
    NoTarget,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bubble {
    pub metric_id: String,
    pub kind: BubbleKind,
    pub detail: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BubbleKind {
    NotMeasured,
    NoTarget,
    LowConfidence,
    SecondarySource,
    UnresolvedBenchmark,
}

pub(crate) fn is_valid_id(id: &str) -> bool {
    let mut chars = id.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_lowercase() && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

pub(crate) fn is_single_line_non_empty(s: &str) -> bool {
    !s.trim().is_empty() && !s.contains('\n') && !s.contains('\r')
}

pub(crate) fn is_valid_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://")) else {
        return false;
    };
    if rest.is_empty() || url.chars().any(char::is_whitespace) {
        return false;
    }
    let host = rest.split('/').next().unwrap_or("");
    !host.is_empty() && host.contains('.')
}

fn is_wikipedia_source(url: &str) -> bool {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or("");
    let host = rest.split('/').next().unwrap_or("").to_ascii_lowercase();
    host == "wikipedia.org" || host.ends_with(".wikipedia.org")
}

/// Normalize CRLF line endings to LF for cross-platform file comparisons.
pub fn normalize_newlines(s: &str) -> String {
    s.replace("\r\n", "\n")
}

pub(crate) fn title_case_id(id: &str) -> String {
    id.split('_')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().chain(chars).collect(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

impl Scorecard {
    pub fn parse(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    /// Benchmarks in display order: explicit `[[benchmark]]` entries when present,
    /// otherwise any benchmark keys referenced across metrics in sorted order.
    pub fn ordered_benchmarks(&self) -> Vec<Benchmark> {
        if !self.benchmark.is_empty() {
            return self.benchmark.clone();
        }
        let mut keys: Vec<String> = Vec::new();
        for m in &self.metric {
            for k in m.benchmarks.keys() {
                if !keys.contains(k) {
                    keys.push(k.clone());
                }
            }
        }
        keys.sort();
        keys.into_iter()
            .map(|id| Benchmark {
                name: title_case_id(&id),
                id,
                context: None,
            })
            .collect()
    }

    pub fn benchmark_name(&self, id: &str) -> String {
        self.benchmark_name_for(id, &Profile::minnesota_default())
    }

    pub fn benchmark_name_for(&self, id: &str, profile: &Profile) -> String {
        if id == profile.id || id == "state" || id == "local" {
            return profile.name.clone();
        }
        if let Some(b) = self.benchmark.iter().find(|b| b.id == id) {
            return b.name.clone();
        }
        title_case_id(id)
    }

    /// Every problem found in the data, as plain sentences. Empty means clean.
    pub fn check(&self) -> Vec<String> {
        self.check_for(&Profile::minnesota_default())
    }

    /// Validate the scorecard against a specific jurisdiction profile.
    pub fn check_for(&self, profile: &Profile) -> Vec<String> {
        let mut problems = Vec::new();
        if self.metric.is_empty() {
            problems.push("scorecard has no measures".into());
            return problems;
        }

        let state_id = profile.id.as_str();
        let mut benchmark_ids = HashSet::new();
        for b in &self.benchmark {
            let label = if b.id.trim().is_empty() { "<empty>" } else { b.id.as_str() };
            if !is_valid_id(&b.id) {
                problems.push(format!("benchmark.{label}: id must start with a lowercase letter and use only a-z, 0-9 and _"));
            } else if b.id == state_id || matches!(b.id.as_str(), "standard" | "state" | "local") {
                problems.push(format!("benchmark.{}: id is reserved", b.id));
            } else if !benchmark_ids.insert(b.id.as_str()) {
                problems.push(format!("benchmark.{}: id used twice", b.id));
            }
            if !is_single_line_non_empty(&b.name) {
                problems.push(format!("benchmark.{label}: name must be a non-empty single line"));
            }
            if let Some(ctx) = &b.context {
                if ctx.trim().is_empty() {
                    problems.push(format!("benchmark.{label}: context cannot be blank"));
                }
            }
        }
        let has_registry = !self.benchmark.is_empty();

        let mut seen = HashSet::new();
        for m in &self.metric {
            let label = if m.id.trim().is_empty() { "<empty>" } else { m.id.as_str() };
            if !is_valid_id(&m.id) {
                problems.push(format!("{label}: id must start with a lowercase letter and use only a-z, 0-9 and _"));
            } else if !seen.insert(m.id.as_str()) {
                problems.push(format!("{}: id used twice", m.id));
            }
            if !is_single_line_non_empty(&m.theme) {
                problems.push(format!("{label}: theme must be a non-empty single line"));
            }
            if !is_single_line_non_empty(&m.name) {
                problems.push(format!("{label}: name must be a non-empty single line"));
            }
            if !is_single_line_non_empty(&m.unit) {
                problems.push(format!("{label}: unit must be a non-empty single line"));
            }
            if let Some(n) = &m.note {
                if n.trim().is_empty() {
                    problems.push(format!("{label}: note cannot be blank"));
                }
            }
            problems.extend(
                m.state
                    .problems()
                    .into_iter()
                    .map(|p| format!("{label}.{state_id}: {p}")),
            );
            for (place, r) in &m.benchmarks {
                if !is_valid_id(place)
                    || place == state_id
                    || matches!(place.as_str(), "standard" | "state" | "local")
                {
                    problems.push(format!("{label}.benchmarks.{place}: invalid benchmark id"));
                } else if has_registry && !benchmark_ids.contains(place.as_str()) {
                    problems.push(format!("{label}.benchmarks.{place}: unknown benchmark id (add [[benchmark]])"));
                }
                problems.extend(r.problems().into_iter().map(|p| format!("{label}.{place}: {p}")));
            }
            if let Some(t) = &m.target {
                if !t.value.is_finite() {
                    problems.push(format!("{label}: target value must be a finite number"));
                }
                if t.why.trim().is_empty() {
                    problems.push(format!("{label}: target needs a non-empty why"));
                }
                if t.from == state_id || matches!(t.from.as_str(), "standard" | "state" | "local") {
                    // Self-set or legal/health standard target.
                } else {
                    let place = t.from.as_str();
                    if !is_valid_id(place) {
                        problems.push(format!("{label}: target.from '{place}' is not a valid id"));
                    } else if has_registry && !benchmark_ids.contains(place) {
                        problems.push(format!("{label}: target.from '{place}' is not a registered benchmark"));
                    }
                    if m.benchmarks.get(place).and_then(|r| r.value) != Some(t.value) {
                        problems.push(format!("{label}: target says it comes from {place} but does not match {place}'s value"));
                    }
                }
            }
        }
        problems
    }

    /// Remaining soft spots in the data (unmeasured rows, missing targets,
    /// low-confidence readings, secondary sources, unresolved benchmarks).
    pub fn audit(&self) -> Vec<Bubble> {
        self.audit_for(&Profile::minnesota_default())
    }

    /// Audit soft spots for a specific jurisdiction profile.
    pub fn audit_for(&self, profile: &Profile) -> Vec<Bubble> {
        let mut bubbles = Vec::new();
        let ordered = self.ordered_benchmarks();
        let state_id = profile.id.as_str();
        for m in &self.metric {
            if m.state.value.is_none() {
                bubbles.push(Bubble {
                    metric_id: m.id.clone(),
                    kind: BubbleKind::NotMeasured,
                    detail: format!("no {} number", profile.name),
                });
            }
            if m.target.is_none() {
                bubbles.push(Bubble {
                    metric_id: m.id.clone(),
                    kind: BubbleKind::NoTarget,
                    detail: "no target yet".into(),
                });
            }
            let check_reading = |bubbles: &mut Vec<Bubble>, place: &str, r: &Reading| {
                if place != state_id && r.value.is_none() {
                    bubbles.push(Bubble {
                        metric_id: m.id.clone(),
                        kind: BubbleKind::UnresolvedBenchmark,
                        detail: format!("{place} has no number"),
                    });
                }
                if r.conf == Some(Conf::Low) {
                    bubbles.push(Bubble {
                        metric_id: m.id.clone(),
                        kind: BubbleKind::LowConfidence,
                        detail: format!("{place} has low confidence"),
                    });
                }
                if let Some(src) = &r.source {
                    if is_wikipedia_source(src) {
                        bubbles.push(Bubble {
                            metric_id: m.id.clone(),
                            kind: BubbleKind::SecondarySource,
                            detail: format!("{place} relies on Wikipedia"),
                        });
                    }
                }
            };
            check_reading(&mut bubbles, state_id, &m.state);
            for b in &ordered {
                if let Some(r) = m.benchmarks.get(&b.id) {
                    check_reading(&mut bubbles, &b.id, r);
                }
            }
            for (place, r) in &m.benchmarks {
                if !ordered.iter().any(|b| b.id == *place) {
                    check_reading(&mut bubbles, place, r);
                }
            }
        }
        bubbles
    }
}

impl Reading {
    fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if let Some(s) = &self.source {
            if !is_valid_url(s) {
                problems.push("source must be an http:// or https:// link with no spaces".into());
            }
        }
        match self.value {
            None => {
                if self.note.as_deref().is_none_or(|n| n.trim().is_empty()) {
                    problems.push("no value, so it needs a note saying what was found".into());
                }
                if self.low.is_some() || self.high.is_some() || self.year.is_some() || self.conf.is_some() {
                    problems.push("no value, so low, high, year and conf must be left out".into());
                }
            }
            Some(v) => {
                if let Some(n) = &self.note {
                    if n.trim().is_empty() {
                        problems.push("note cannot be blank".into());
                    }
                }
                if !v.is_finite() {
                    problems.push("value must be a finite number".into());
                }
                match (self.low, self.high) {
                    (Some(lo), Some(hi)) if !lo.is_finite() || !hi.is_finite() => {
                        problems.push("low and high must be finite numbers".into());
                    }
                    (Some(lo), Some(hi)) if lo <= v && v <= hi => {}
                    (Some(_), Some(_)) => problems.push("value is outside low..high".into()),
                    _ => problems.push("a value needs low and high".into()),
                }
                match self.year {
                    None => problems.push("a value needs a year".into()),
                    Some(y) if !(1900..=2100).contains(&y) => {
                        problems.push(format!("year {y} looks wrong (expected 1900..=2100)"));
                    }
                    Some(_) => {}
                }
                if self.conf.is_none() {
                    problems.push("a value needs a conf".into());
                }
                if self.source.is_none() {
                    problems.push("a value needs a source".into());
                }
            }
        }
        problems
    }
}

impl Metric {
    pub fn status(&self) -> Status {
        let Some(val) = self.state.value else {
            return Status::NotMeasured;
        };
        let Some(target) = &self.target else {
            return Status::NoTarget;
        };
        let behind = match self.better {
            Better::Lower => val - target.value,
            Better::Higher => target.value - val,
        };
        if behind > 0.0 {
            Status::Behind(behind)
        } else {
            Status::AtLevel
        }
    }
}

fn round_display(x: f64) -> f64 {
    let r = if x.abs() >= 1000.0 { x.round() } else { (x * 10.0).round() / 10.0 };
    if r == 0.0 { 0.0 } else { r }
}

/// 100000 -> "100,000", 12.3 -> "12.3", 5 -> "5".
pub fn number(x: f64) -> String {
    let rounded = round_display(x);
    let text = if rounded.fract() == 0.0 { format!("{rounded:.0}") } else { format!("{rounded:.1}") };
    let (whole, frac) = text.split_once('.').map_or((text.as_str(), None), |(w, f)| (w, Some(f)));
    let (sign, digits) = whole.strip_prefix('-').map_or(("", whole), |d| ("-", d));
    let mut out = String::from(sign);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if let Some(f) = frac {
        out.push('.');
        out.push_str(f);
    }
    out
}

fn singular_unit(unit: &str) -> String {
    if unit == "people" {
        return "person".into();
    }
    match unit.strip_suffix("ies") {
        Some(stem) => format!("{stem}y"),
        None => unit.strip_suffix('s').unwrap_or(unit).into(),
    }
}

pub(crate) fn with_unit(x: f64, unit: &str) -> String {
    let rounded = round_display(x);
    match unit {
        "%" => format!("{}%", number(rounded)),
        "$ bn" if rounded < 0.0 => format!("-${} bn", number(-rounded)),
        "$ bn" => format!("${} bn", number(rounded)),
        _ if rounded.abs() == 1.0 => format!("{} {}", number(rounded), singular_unit(unit)),
        _ => format!("{} {unit}", number(rounded)),
    }
}

pub(crate) fn escape_cell(s: &str) -> String {
    s.replace('|', "\\|")
}

fn reading_cell(reading: Option<&Reading>, unit: &str) -> String {
    match reading {
        None => "n/a".into(),
        Some(r) => match r.value {
            None => "no number".into(),
            Some(v) => {
                let year = r.year.map(|y| format!(" ({y})")).unwrap_or_default();
                format!("{}{year}", with_unit(v, unit))
            }
        },
    }
}

fn status_cell(m: &Metric) -> String {
    match m.status() {
        Status::AtLevel => "at level".into(),
        Status::Behind(by) => format!("**behind** by {}", with_unit(by, &m.unit)),
        Status::NotMeasured => "**not measured**".into(),
        Status::NoTarget => "no target yet".into(),
    }
}

fn source_line(place: &str, r: &Reading) -> String {
    let mut line = format!("  - {place}:");
    if let Some(v) = r.value {
        let _ = write!(line, " {}", number(v));
        if let (Some(lo), Some(hi)) = (r.low, r.high) {
            if lo != hi {
                let _ = write!(line, " (range {} to {})", number(lo), number(hi));
            }
        }
        if let Some(c) = r.conf {
            let _ = write!(line, ", confidence {}", format!("{c:?}").to_lowercase());
        }
        line.push('.');
    }
    if let Some(n) = &r.note {
        let _ = write!(line, " {n}");
    }
    if let Some(s) = &r.source {
        let _ = write!(line, " [source]({s})");
    }
    line
}

/// The whole scorecard as a Markdown page (defaults to Minnesota profile).
pub fn report(card: &Scorecard) -> String {
    report_for(card, &Profile::minnesota_default())
}

/// The whole scorecard as a Markdown page for any jurisdiction profile.
pub fn report_for(card: &Scorecard, profile: &Profile) -> String {
    let count = |want: fn(&Status) -> bool| card.metric.iter().filter(|m| want(&m.status())).count();
    let benchmarks = card.ordered_benchmarks();
    let mut out = String::new();
    let _ = writeln!(out, "# {} water scorecard\n", profile.name);
    out.push_str("Written by `cargo run -- report` from `data/scorecard.toml`. Do not edit by hand.\n\n");
    let _ = writeln!(
        out,
        "**{} measures: {} at level, {} behind, {} not measured, {} with no target yet.**\n",
        card.metric.len(),
        count(|s| matches!(s, Status::AtLevel)),
        count(|s| matches!(s, Status::Behind(_))),
        count(|s| matches!(s, Status::NotMeasured)),
        count(|s| matches!(s, Status::NoTarget)),
    );
    out.push_str("\"Not measured\" means no statewide number could be found. \"n/a\" means the measure does not apply there or has not been looked up.\n");

    let mut themes: Vec<&str> = Vec::new();
    for m in &card.metric {
        if !themes.contains(&m.theme.as_str()) {
            themes.push(&m.theme);
        }
    }
    for theme in &themes {
        let _ = writeln!(out, "\n## {theme}\n");
        let _ = write!(out, "| Measure | {} |", escape_cell(&profile.name));
        for b in &benchmarks {
            let _ = write!(out, " {} |", escape_cell(&b.name));
        }
        out.push_str(" Target | Status |\n|---|---|");
        for _ in &benchmarks {
            out.push_str("---|");
        }
        out.push_str("---|---|\n");
        for m in card.metric.iter().filter(|m| m.theme == *theme) {
            let target = m.target.as_ref().map_or("none yet".into(), |t| with_unit(t.value, &m.unit));
            let _ = write!(
                out,
                "| {} | {} |",
                escape_cell(&m.name),
                escape_cell(&reading_cell(Some(&m.state), &m.unit)),
            );
            for b in &benchmarks {
                let _ = write!(
                    out,
                    " {} |",
                    escape_cell(&reading_cell(m.benchmarks.get(&b.id), &m.unit)),
                );
            }
            let _ = writeln!(
                out,
                " {} | {} |",
                escape_cell(&target),
                escape_cell(&status_cell(m)),
            );
        }
    }

    out.push_str("\n## Notes and sources\n");
    for m in &card.metric {
        let _ = writeln!(out, "\n**{}** (`{}`)", m.name, m.id);
        if let Some(n) = &m.note {
            let _ = writeln!(out, "  - {n}");
        }
        if let Some(t) = &m.target {
            let _ = writeln!(out, "  - Target: {}", t.why);
        }
        let _ = writeln!(out, "{}", source_line(&profile.name, &m.state));
        for b in &benchmarks {
            if let Some(r) = m.benchmarks.get(&b.id) {
                let _ = writeln!(out, "{}", source_line(&b.name, r));
            }
        }
    }
    out
}
