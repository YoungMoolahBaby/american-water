//! Treatment technologies, real project costs, and auto-matched city fix plans.

use crate::profile::Profile;
use crate::standards::{CityReport, CityStatus, Standard, Standards};
use crate::{escape_cell, is_single_line_non_empty, is_valid_id, is_valid_url, number};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fixes {
    pub fix: Vec<Fix>,
    #[serde(default)]
    pub project: Vec<Project>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FixScale {
    Pipe,
    Plant,
    Home,
    Source,
}

impl FixScale {
    pub fn label(self) -> &'static str {
        match self {
            FixScale::Pipe => "pipe",
            FixScale::Plant => "plant",
            FixScale::Home => "home (POU)",
            FixScale::Source => "source",
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fix {
    pub id: String,
    pub name: String,
    pub scale: FixScale,
    pub addresses: Vec<String>,
    pub cost_low: f64,
    pub cost_high: f64,
    pub cost_unit: String,
    pub years_low: f64,
    pub years_high: f64,
    pub tradeoffs: String,
    pub source: String,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub id: String,
    pub city: String,
    pub name: String,
    pub fixes: Vec<String>,
    pub cost_million_low: f64,
    pub cost_million_high: f64,
    pub target_year: u16,
    pub status: String,
    pub funding: String,
    pub source: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CityPlan<'a> {
    pub city: &'a CityReport,
    pub open_hazards: Vec<&'a Standard>,
    pub projects: Vec<&'a Project>,
    pub covered_by_projects: Vec<&'a Standard>,
    pub still_open_after_projects: Vec<&'a Standard>,
    pub municipal_fixes: Vec<&'a Fix>,
    pub home_fixes: Vec<&'a Fix>,
}

fn is_open_gap(status: CityStatus) -> bool {
    matches!(
        status,
        CityStatus::FailsLegal
            | CityStatus::PassesLegalFailsHealth
            | CityStatus::UnregulatedAboveHealth
            | CityStatus::PeakAboveHealth
    )
}

impl Fixes {
    pub fn parse(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    pub fn fix_by_id(&self, id: &str) -> Option<&Fix> {
        self.fix.iter().find(|f| f.id == id)
    }

    /// Check `data/fixes.toml` against `standards` and `cities`. Empty means clean.
    pub fn check(&self, standards: &Standards, cities: &[CityReport]) -> Vec<String> {
        let mut problems = Vec::new();
        if self.fix.is_empty() {
            problems.push("fixes file has no fix entries".into());
            return problems;
        }

        let std_ids: HashSet<&str> = standards.standard.iter().map(|s| s.id.as_str()).collect();
        let city_ids: HashSet<&str> = cities.iter().map(|c| c.id.as_str()).collect();

        let mut seen_fixes = HashSet::new();
        let mut covered_stds = HashSet::new();
        for f in &self.fix {
            let label = if f.id.trim().is_empty() { "<empty>" } else { f.id.as_str() };
            if !is_valid_id(&f.id) {
                problems.push(format!("fix.{label}: id must start with a lowercase letter and use only a-z, 0-9 and _"));
            } else if !seen_fixes.insert(f.id.as_str()) {
                problems.push(format!("fix.{}: id used twice", f.id));
            }
            if !is_single_line_non_empty(&f.name) {
                problems.push(format!("fix.{label}: name must be a non-empty single line"));
            }
            if f.addresses.is_empty() {
                problems.push(format!("fix.{label}: addresses cannot be empty"));
            }
            let mut seen_addr = HashSet::new();
            for s in &f.addresses {
                if !std_ids.contains(s.as_str()) {
                    problems.push(format!("fix.{label}: unknown standard id '{s}'"));
                } else {
                    covered_stds.insert(s.as_str());
                }
                if !seen_addr.insert(s.as_str()) {
                    problems.push(format!("fix.{label}: standard '{s}' listed twice"));
                }
            }
            if !f.cost_low.is_finite() || !f.cost_high.is_finite() || f.cost_low < 0.0 || f.cost_low > f.cost_high {
                problems.push(format!("fix.{label}: cost_low..cost_high must be finite and non-negative with cost_low <= cost_high"));
            }
            if !is_single_line_non_empty(&f.cost_unit) {
                problems.push(format!("fix.{label}: cost_unit must be a non-empty single line"));
            }
            if !f.years_low.is_finite() || !f.years_high.is_finite() || f.years_low < 0.0 || f.years_low > f.years_high {
                problems.push(format!("fix.{label}: years_low..years_high must be finite and non-negative with years_low <= years_high"));
            }
            if f.tradeoffs.trim().is_empty() {
                problems.push(format!("fix.{label}: tradeoffs cannot be blank"));
            }
            if !is_valid_url(&f.source) {
                problems.push(format!("fix.{label}: source must be an http:// or https:// link with no spaces"));
            }
            if let Some(n) = &f.note {
                if n.trim().is_empty() {
                    problems.push(format!("fix.{label}: note cannot be blank"));
                }
            }
        }

        let mut seen_projects = HashSet::new();
        for p in &self.project {
            let label = if p.id.trim().is_empty() { "<empty>" } else { p.id.as_str() };
            if !is_valid_id(&p.id) {
                problems.push(format!("project.{label}: id must start with a lowercase letter and use only a-z, 0-9 and _"));
            } else if !seen_projects.insert(p.id.as_str()) {
                problems.push(format!("project.{}: id used twice", p.id));
            }
            if !city_ids.contains(p.city.as_str()) {
                problems.push(format!("project.{label}: unknown city id '{}'", p.city));
            }
            if !is_single_line_non_empty(&p.name) {
                problems.push(format!("project.{label}: name must be a non-empty single line"));
            }
            if p.fixes.is_empty() {
                problems.push(format!("project.{label}: fixes cannot be empty"));
            }
            let mut seen_pf = HashSet::new();
            for fid in &p.fixes {
                if !seen_fixes.contains(fid.as_str()) {
                    problems.push(format!("project.{label}: unknown fix id '{fid}'"));
                }
                if !seen_pf.insert(fid.as_str()) {
                    problems.push(format!("project.{label}: fix '{fid}' listed twice"));
                }
            }
            if !p.cost_million_low.is_finite()
                || !p.cost_million_high.is_finite()
                || p.cost_million_low <= 0.0
                || p.cost_million_low > p.cost_million_high
            {
                problems.push(format!(
                    "project.{label}: cost_million_low..cost_million_high must be finite, positive, and ordered"
                ));
            }
            if !(2000..=2100).contains(&p.target_year) {
                problems.push(format!("project.{label}: target_year {} looks wrong (expected 2000..=2100)", p.target_year));
            }
            if !is_single_line_non_empty(&p.status) {
                problems.push(format!("project.{label}: status must be a non-empty single line"));
            }
            if p.funding.trim().is_empty() {
                problems.push(format!("project.{label}: funding cannot be blank"));
            }
            if !is_valid_url(&p.source) {
                problems.push(format!("project.{label}: source must be an http:// or https:// link with no spaces"));
            }
            if let Some(n) = &p.note {
                if n.trim().is_empty() {
                    problems.push(format!("project.{label}: note cannot be blank"));
                }
            }
        }

        // Every hazard that fails legal or health bars in any city must have at least one fix.
        let mut missing_coverage = HashSet::new();
        for c in cities {
            for r in &c.reading {
                if let Some(std) = standards.by_id(&r.standard) {
                    if is_open_gap(r.evaluate(std)) && !covered_stds.contains(std.id.as_str()) {
                        missing_coverage.insert(std.id.as_str());
                    }
                }
            }
        }
        let mut missing_list: Vec<&str> = missing_coverage.into_iter().collect();
        missing_list.sort();
        for std_id in missing_list {
            problems.push(format!("fixes: failing hazard '{std_id}' has no fix in data/fixes.toml"));
        }

        problems
    }

    /// Match a city's open hazards against planned projects and the fix catalog.
    pub fn plan_for<'a>(&'a self, city: &'a CityReport, standards: &'a Standards) -> CityPlan<'a> {
        let mut open_hazards = Vec::new();
        for r in &city.reading {
            if let Some(std) = standards.by_id(&r.standard) {
                if is_open_gap(r.evaluate(std)) {
                    open_hazards.push(std);
                }
            }
        }
        let open_ids: HashSet<&str> = open_hazards.iter().map(|s| s.id.as_str()).collect();

        let projects: Vec<&Project> = self.project.iter().filter(|p| p.city == city.id).collect();
        let mut project_covered_ids: HashSet<&str> = HashSet::new();
        for p in &projects {
            for fid in &p.fixes {
                if let Some(fix) = self.fix_by_id(fid) {
                    for s in &fix.addresses {
                        project_covered_ids.insert(s.as_str());
                    }
                }
            }
        }

        let covered_by_projects: Vec<&Standard> = open_hazards
            .iter()
            .copied()
            .filter(|s| project_covered_ids.contains(s.id.as_str()))
            .collect();
        let still_open_after_projects: Vec<&Standard> = open_hazards
            .iter()
            .copied()
            .filter(|s| !project_covered_ids.contains(s.id.as_str()))
            .collect();

        let still_open_ids: HashSet<&str> = still_open_after_projects.iter().map(|s| s.id.as_str()).collect();
        let target_ids = if still_open_ids.is_empty() { &open_ids } else { &still_open_ids };

        let municipal_fixes: Vec<&Fix> = self
            .fix
            .iter()
            .filter(|f| f.scale != FixScale::Home && f.addresses.iter().any(|s| target_ids.contains(s.as_str())))
            .collect();
        let home_fixes: Vec<&Fix> = self
            .fix
            .iter()
            .filter(|f| f.scale == FixScale::Home && f.addresses.iter().any(|s| open_ids.contains(s.as_str())))
            .collect();

        CityPlan {
            city,
            open_hazards,
            projects,
            covered_by_projects,
            still_open_after_projects,
            municipal_fixes,
            home_fixes,
        }
    }
}

pub(crate) fn format_range(lo: f64, hi: f64) -> String {
    if (lo - hi).abs() < f64::EPSILON {
        number(lo)
    } else {
        format!("{}–{}", number(lo), number(hi))
    }
}

pub(crate) fn format_dollars_range(lo: f64, hi: f64, unit: &str) -> String {
    if (lo - hi).abs() < f64::EPSILON {
        format!("${} {unit}", number(lo))
    } else {
        format!("${}–${} {unit}", number(lo), number(hi))
    }
}

pub(crate) fn format_millions(lo: f64, hi: f64) -> String {
    use crate::standards::concentration;
    if (lo - hi).abs() < f64::EPSILON {
        format!("${}M", concentration(lo))
    } else {
        format!("${}M–${}M", concentration(lo), concentration(hi))
    }
}

pub(crate) fn format_years(lo: f64, hi: f64) -> String {
    if hi < 1.0 {
        return "<1 yr".into();
    }
    if (lo - hi).abs() < f64::EPSILON {
        let unit = if lo == 1.0 { "yr" } else { "yrs" };
        format!("{} {unit}", number(lo))
    } else {
        format!("{}–{} yrs", number(lo), number(hi))
    }
}

fn join_standard_names(stds: &[&Standard]) -> String {
    if stds.is_empty() {
        return "none".into();
    }
    stds.iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join(", ")
}

/// Write `docs/FIXES.md`: treatment catalog, real project costs, and per-city gap plans.
pub fn fixes_report(fixes: &Fixes, standards: &Standards, cities: &[CityReport]) -> String {
    fixes_report_for(fixes, standards, cities, &Profile::minnesota_default())
}

/// Write `docs/FIXES.md` for any jurisdiction profile.
pub fn fixes_report_for(
    fixes: &Fixes,
    standards: &Standards,
    cities: &[CityReport],
    profile: &Profile,
) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# {} drinking water: fixes, tradeoffs and costs\n", profile.name);
    out.push_str("Written by `cargo run -- report` from `data/fixes.toml`, `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.\n\n");
    let _ = writeln!(
        out,
        "No single treatment plant or pipe program removes every hazard. This page maps each intervention to the contaminants it actually removes, anchors costs to real {} capital projects, and checks what each city's current projects close — and leave behind.\n",
        profile.name,
    );

    let _ = writeln!(
        out,
        "**{} fixes cataloged, {} real {} projects anchored, {} cities analyzed.**\n",
        fixes.fix.len(),
        fixes.project.len(),
        profile.name,
        cities.len(),
    );

    out.push_str("## Fix catalog\n\n");
    out.push_str("| Fix | Scale | Hazards addressed | Typical cost | Time to deploy | Key tradeoffs |\n");
    out.push_str("|---|---|---|---|---|---|\n");
    for f in &fixes.fix {
        let hazard_names: Vec<&str> = f
            .addresses
            .iter()
            .filter_map(|id| standards.by_id(id).map(|s| s.name.as_str()))
            .collect();
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} |",
            escape_cell(&f.name),
            f.scale.label(),
            escape_cell(&hazard_names.join(", ")),
            escape_cell(&format_dollars_range(f.cost_low, f.cost_high, &f.cost_unit)),
            escape_cell(&format_years(f.years_low, f.years_high)),
            escape_cell(&f.tradeoffs),
        );
    }

    if !fixes.project.is_empty() {
        let city_map: HashMap<&str, &CityReport> = cities.iter().map(|c| (c.id.as_str(), c)).collect();
        let _ = writeln!(out, "\n## Real {} project anchors\n", profile.name);
        let _ = writeln!(
            out,
            "Notice how per-person cost rises sharply as city size drops: small and mid-size groundwater cities pay far more per resident than {}'s regional plant.\n",
            profile.flagship_city,
        );
        out.push_str("| City | Project | Total cost | Cost per resident | Target | Status | Funding |\n");
        out.push_str("|---|---|---|---|---|---|---|\n");
        for p in &fixes.project {
            let Some(city) = city_map.get(p.city.as_str()) else { continue };
            let per_lo = (p.cost_million_low * 1_000_000.0 / (city.population as f64)).round();
            let per_hi = (p.cost_million_high * 1_000_000.0 / (city.population as f64)).round();
            let per_person = format!("${}/person", format_range(per_lo, per_hi));
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {} | {} | {} |",
                escape_cell(&city.name),
                escape_cell(&p.name),
                escape_cell(&format_millions(p.cost_million_low, p.cost_million_high)),
                escape_cell(&per_person),
                p.target_year,
                escape_cell(&p.status),
                escape_cell(&p.funding),
            );
        }
    }

    out.push_str("\n## City gap-to-fix plans\n\n");
    out.push_str("Matched automatically from each city's failing legal or health-bar readings in `data/cities/*.toml`.\n");

    for city in cities {
        let plan = fixes.plan_for(city, standards);
        let _ = writeln!(out, "\n### {} ({} people)\n", city.name, number(city.population as f64));
        let _ = writeln!(out, "- **Open health/legal gaps ({}):** {}", plan.open_hazards.len(), join_standard_names(&plan.open_hazards));
        if plan.projects.is_empty() {
            out.push_str("- **Anchored capital projects in this dataset:** none yet.\n");
        } else {
            let proj_list: Vec<String> = plan
                .projects
                .iter()
                .map(|p| format!("{} ({}, {})", p.name, format_millions(p.cost_million_low, p.cost_million_high), p.target_year))
                .collect();
            let _ = writeln!(out, "- **Current/planned projects:** {}", proj_list.join("; "));
            let _ = writeln!(
                out,
                "- **Closed by those projects:** {}",
                join_standard_names(&plan.covered_by_projects)
            );
            let _ = writeln!(
                out,
                "- **Still open after those projects:** {}",
                join_standard_names(&plan.still_open_after_projects)
            );
        }
        if !plan.municipal_fixes.is_empty() {
            let names: Vec<&str> = plan.municipal_fixes.iter().map(|f| f.name.as_str()).collect();
            let _ = writeln!(out, "- **Municipal fixes for remaining gaps:** {}", names.join("; "));
        }
        if !plan.home_fixes.is_empty() {
            let names: Vec<&str> = plan.home_fixes.iter().map(|f| f.name.as_str()).collect();
            let _ = writeln!(out, "- **Interim home (drinking/cooking) options today:** {}", names.join("; "));
        }
    }

    out.push_str("\n## Notes and sources\n");
    for f in &fixes.fix {
        let _ = writeln!(out, "\n**{}** (`{}`)", f.name, f.id);
        let _ = writeln!(out, "  - Tradeoffs: {}", f.tradeoffs);
        if let Some(n) = &f.note {
            let _ = writeln!(out, "  - {n}");
        }
        let _ = writeln!(out, "  - [source]({})", f.source);
    }
    for p in &fixes.project {
        let _ = writeln!(out, "\n**{}** (`{}`)", p.name, p.id);
        if let Some(n) = &p.note {
            let _ = writeln!(out, "  - {n}");
        }
        let _ = writeln!(out, "  - Funding: {}. [source]({})", p.funding, p.source);
    }

    out
}
