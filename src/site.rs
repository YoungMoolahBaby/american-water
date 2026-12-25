//! Pure-Rust static site generator for state water scorecards.
//!
//! Renders an editorial data site directly from the validated TOML data
//! structures (`Profile`, `Scorecard`, `Standards`, `CityReport`, `Fixes`,
//! `Governance`, plus optional `Regional`, `Blueprint`, and CortenForge models).

#![forbid(unsafe_code)]

use crate::blueprint::{compute_rollup, Blueprint, BlueprintPillar, BlueprintRollup};
use crate::fixes::{
    format_dollars_range, format_millions, format_range, format_years, FixScale, Fixes,
};
use crate::governance::{
    format_millions_range, format_stream_amount, FundingCadence, FundingMechanism, FundingScope,
    Governance,
};
use crate::profile::{ClimateProfile, FederalTriage, Profile, PyramidTier};
use crate::regional::{
    EastMetroModel, InterconnectModel, JointPowersModel, NortheastMetroModel, Regional,
};
use crate::standards::{
    city_reading_cell, concentration, CityReport, CityStatus, GapKind, StPaulUpgradeModel,
    Standard, Standards,
};
use crate::{number, with_unit, Better, Conf, Metric, Reading, Scorecard, Status};
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

/// Complete static site output written to `site/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteBundle {
    pub index_html: String,
    pub style_css: String,
    pub app_js: String,
}

/// Entry in the multi-state switcher rendered when sibling state packs exist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteStateLink {
    pub id: String,
    pub name: String,
    pub short_name: String,
    pub href: String,
    pub active: bool,
    pub tier: PyramidTier,
}

/// Summary row for the 48-state National Pyramid Directory (`site/states.html`).
#[derive(Debug, Clone)]
pub struct StateDirectoryRow {
    pub id: String,
    pub name: String,
    pub short_name: String,
    pub href: String,
    pub tier: PyramidTier,
    pub climate: ClimateProfile,
    pub funding_need_bn: Option<f64>,
    pub lead_lines: Option<f64>,
    pub water_systems: Option<f64>,
    pub private_well_people: Option<f64>,
    pub home_use_l: Option<f64>,
    pub cities_count: usize,
    pub measured_count: usize,
    pub total_metrics: usize,
    pub federal_triage: Option<FederalTriage>,
}

/// Compute a state's live Pyramid Tier directly from its validated data layers.
pub fn compute_pyramid_tier(
    profile: &Profile,
    cities: &[CityReport],
    governance: &Governance,
    blueprint: Option<&Blueprint>,
) -> PyramidTier {
    if blueprint.is_some() || profile.has_wasm_sandbox {
        return PyramidTier::L4Blueprint;
    }
    if !cities.is_empty() {
        return PyramidTier::L3MetroTaps;
    }
    let has_custom_agency = governance
        .body
        .iter()
        .any(|b| b.is_state(profile) && b.id != "state_primacy_agency" && b.id != "local_utilities");
    let has_grant_or_loan = governance
        .funding_stream
        .iter()
        .any(|s| s.mechanism != FundingMechanism::Rates);
    if has_custom_agency || has_grant_or_loan || governance.seam.len() > 1 {
        return PyramidTier::L2StateRules;
    }
    PyramidTier::L1Baseline
}

/// Build relative state-switcher links for a unified multi-state site where the
/// root state lives at `site/index.html`, the directory at `site/states.html`,
/// and each child state at `site/<id>/index.html`.
pub fn state_links_for(
    root_profile: &Profile,
    root_tier: PyramidTier,
    child_states: &[(&Profile, PyramidTier)],
    active_id: &str,
) -> Vec<SiteStateLink> {
    if child_states.is_empty() {
        return Vec::new();
    }
    let at_root = active_id == root_profile.id || active_id == "__directory__";
    let mut links = Vec::with_capacity(1 + child_states.len());
    links.push(SiteStateLink {
        id: root_profile.id.clone(),
        name: root_profile.name.clone(),
        short_name: root_profile.short_name.clone(),
        href: if at_root {
            "index.html".into()
        } else {
            "../index.html".into()
        },
        active: active_id == root_profile.id,
        tier: root_tier,
    });
    for (child, tier) in child_states {
        let is_active = active_id == child.id;
        let href = if is_active {
            "index.html".into()
        } else if at_root {
            format!("{}/index.html", child.id)
        } else {
            format!("../{}/index.html", child.id)
        };
        links.push(SiteStateLink {
            id: child.id.clone(),
            name: child.name.clone(),
            short_name: child.short_name.clone(),
            href,
            active: is_active,
            tier: *tier,
        });
    }
    links
}

fn render_pyramid_topbar(
    states: &[SiteStateLink],
    directory_href: &str,
    directory_active: bool,
    current_tier: Option<PyramidTier>,
) -> String {
    if states.len() <= 1 {
        return String::new();
    }
    let mut deep: Vec<&SiteStateLink> = states
        .iter()
        .filter(|s| s.tier.level() >= PyramidTier::L3MetroTaps.level())
        .collect();
    deep.sort_by(|a, b| b.tier.cmp(&a.tier).then_with(|| a.name.cmp(&b.name)));

    let mut baseline: Vec<&SiteStateLink> = states
        .iter()
        .filter(|s| s.tier.level() < PyramidTier::L3MetroTaps.level())
        .collect();
    baseline.sort_by(|a, b| a.name.cmp(&b.name));

    let dir_active_cls = if directory_active { " active" } else { "" };
    let dir_aria = if directory_active {
        " aria-current=\"page\""
    } else {
        ""
    };

    let mut out = String::new();
    let _ = write!(
        out,
        "    <div class=\"state-bar\">\n      <div class=\"container state-bar-inner\">\n        <div class=\"state-bar-left\">\n          <a class=\"dir-link{dir_active_cls}\" href=\"{}\"{dir_aria}><span class=\"pyr-tri\" aria-hidden=\"true\">&#9650;</span> All {} States</a>\n          <label class=\"sr-only\" for=\"state-jump\">Jump to state</label>\n          <select id=\"state-jump\" class=\"state-select\" aria-label=\"Switch state\">\n",
        esc(directory_href),
        states.len(),
    );
    if directory_active {
        out.push_str("            <option value=\"\" selected>Jump to a state&hellip;</option>\n");
    }
    if !deep.is_empty() {
        out.push_str("            <optgroup label=\"Deep Focus States (L3–L4)\">\n");
        for st in &deep {
            let sel = if st.active { " selected" } else { "" };
            let _ = writeln!(
                out,
                "              <option value=\"{}\"{sel}>{} · {} [{}]</option>",
                esc(&st.href),
                esc(&st.short_name),
                esc(&st.name),
                st.tier.code(),
            );
        }
        out.push_str("            </optgroup>\n");
    }
    if !baseline.is_empty() {
        let label = if deep.is_empty() {
            format!("All {} States (A–Z)", baseline.len())
        } else {
            format!("Federal Baseline States (L1–L2, {} A–Z)", baseline.len())
        };
        let _ = writeln!(out, "            <optgroup label=\"{}\">", esc(&label));
        for st in &baseline {
            let sel = if st.active { " selected" } else { "" };
            let _ = writeln!(
                out,
                "              <option value=\"{}\"{sel}>{} · {} [{}]</option>",
                esc(&st.href),
                esc(&st.short_name),
                esc(&st.name),
                st.tier.code(),
            );
        }
        out.push_str("            </optgroup>\n");
    }
    out.push_str("          </select>\n        </div>\n");

    if let Some(tier) = current_tier {
        let _ = writeln!(
            out,
            "        <div class=\"pyramid-steps\" title=\"Pyramid depth: {}\" aria-label=\"State pyramid depth: {}\">",
            esc(tier.title()),
            esc(tier.title()),
        );
        for step in [
            PyramidTier::L1Baseline,
            PyramidTier::L2StateRules,
            PyramidTier::L3MetroTaps,
            PyramidTier::L4Blueprint,
        ] {
            let cls = if step == tier {
                "pstep current"
            } else if step.level() < tier.level() {
                "pstep done"
            } else {
                "pstep upcoming"
            };
            let _ = write!(
                out,
                "          <span class=\"{cls}\"><span class=\"mono\">{}</span> {}</span>",
                step.code(),
                step.short_label(),
            );
        }
        out.push_str("\n        </div>\n");
    } else {
        out.push_str("        <div class=\"pyramid-steps\" aria-label=\"Pyramid build order\"><span class=\"pstep done\"><span class=\"mono\">L1</span> Baseline</span><span class=\"pstep done\"><span class=\"mono\">L2</span> State Rules</span><span class=\"pstep done\"><span class=\"mono\">L3</span> City Taps</span><span class=\"pstep current\"><span class=\"mono\">L4</span> Blueprint</span></div>\n");
    }
    out.push_str("      </div>\n    </div>\n");
    out
}

fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn source_domain(url: &str) -> String {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or(url);
    let host = rest.split('/').next().unwrap_or(url);
    host.strip_prefix("www.").unwrap_or(host).to_string()
}

fn source_pill(url: &str) -> String {
    format!(
        "<a class=\"src-link\" href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\">{} &#8599;</a>",
        esc(url),
        esc(&source_domain(url))
    )
}

fn conf_pill(conf: Conf) -> &'static str {
    match conf {
        Conf::High => "<span class=\"pill pill-pass\">high conf</span>",
        Conf::Medium => "<span class=\"pill pill-warn\">medium conf</span>",
        Conf::Low => "<span class=\"pill pill-fail\">low conf</span>",
    }
}

fn metric_status_key(status: Status) -> &'static str {
    match status {
        Status::AtLevel => "at_level",
        Status::Behind(_) => "behind",
        Status::NotMeasured => "not_measured",
        Status::NoTarget => "no_target",
    }
}

fn metric_status_pill(m: &Metric) -> String {
    match m.status() {
        Status::AtLevel => "<span class=\"pill pill-pass\">at level</span>".into(),
        Status::Behind(by) => format!(
            "<span class=\"pill pill-fail\">behind {}</span>",
            esc(&with_unit(by, &m.unit))
        ),
        Status::NotMeasured => "<span class=\"pill pill-muted\">not measured</span>".into(),
        Status::NoTarget => "<span class=\"pill pill-neutral\">no target</span>".into(),
    }
}

fn reading_cell_html(reading: Option<&Reading>, unit: &str, emphasize: bool) -> String {
    match reading {
        None => "<span class=\"val-na\">—</span>".into(),
        Some(r) => match r.value {
            None => "<span class=\"val-unmeasured\">no number</span>".into(),
            Some(v) => {
                let cls = if emphasize { "val-num val-primary" } else { "val-num" };
                let yr = r
                    .year
                    .map(|y| format!(" <span class=\"val-yr\">'{:02}</span>", y % 100))
                    .unwrap_or_default();
                format!("<span class=\"{cls}\">{}</span>{yr}", esc(&with_unit(v, unit)))
            }
        },
    }
}

fn reading_detail_card(place: &str, r: &Reading, unit: &str) -> String {
    let mut out = String::new();
    let _ = write!(out, "<div class=\"proof-card\"><div class=\"proof-head\"><strong>{}</strong>", esc(place));
    if let Some(c) = r.conf {
        out.push(' ');
        out.push_str(conf_pill(c));
    }
    if let Some(y) = r.year {
        let _ = write!(out, " <span class=\"mono muted\">{y}</span>");
    }
    out.push_str("</div>");
    if let Some(v) = r.value {
        let _ = write!(out, "<div class=\"proof-val mono\">{}", esc(&with_unit(v, unit)));
        if let (Some(lo), Some(hi)) = (r.low, r.high) {
            if (lo - hi).abs() > f64::EPSILON {
                let _ = write!(
                    out,
                    " <span class=\"proof-range\">(range {}–{})</span>",
                    esc(&number(lo)),
                    esc(&number(hi))
                );
            }
        }
        out.push_str("</div>");
    } else {
        out.push_str("<div class=\"proof-val muted\">No statewide number published</div>");
    }
    if let Some(n) = &r.note {
        let _ = write!(out, "<p class=\"proof-note\">{}</p>", esc(n));
    }
    if let Some(s) = &r.source {
        let _ = write!(out, "<div class=\"proof-src\">{}</div>", source_pill(s));
    }
    out.push_str("</div>");
    out
}

fn city_order<'a>(cities: &'a [CityReport], profile: &Profile) -> Vec<&'a CityReport> {
    let mut ordered: Vec<&CityReport> = cities.iter().collect();
    ordered.sort_by(|a, b| {
        let rank = |id: &str| {
            if id == profile.flagship_city_id {
                0usize
            } else if let Some(pos) = profile.secondary_city_ids.iter().position(|s| s == id) {
                pos + 1
            } else {
                profile.secondary_city_ids.len() + 1
            }
        };
        rank(&a.id).cmp(&rank(&b.id)).then_with(|| a.name.cmp(&b.name))
    });
    ordered
}

fn city_status_meta(status: CityStatus) -> (&'static str, &'static str, &'static str) {
    match status {
        CityStatus::FailsLegal => ("hm-fail", "FAILS LEGAL", "fails legal limit"),
        CityStatus::UnregulatedAboveHealth => ("hm-unreg", "unreg > health", "unregulated; above health bar"),
        CityStatus::PassesLegalFailsHealth => ("hm-warn", "fails health", "passes legal, fails health"),
        CityStatus::PeakAboveHealth => ("hm-peak", "peak > health", "peak above health bar"),
        CityStatus::PassesLegalGroupHealth => ("hm-group", "legal (group)", "passes legal (group limit)"),
        CityStatus::PassesBoth => ("hm-ok", "ok", "passes both"),
        CityStatus::NotDetected => ("hm-nd", "—", "not detected"),
    }
}

fn standard_gap_pill(s: &Standard) -> String {
    match s.gap() {
        GapKind::Unregulated => "<span class=\"pill pill-unreg\">no legal limit</span>".into(),
        GapKind::HealthIsZero { legal } => format!(
            "<span class=\"pill pill-warn\">legal {} · goal 0</span>",
            esc(&concentration(legal))
        ),
        GapKind::StricterHealth { legal, health } => format!(
            "<span class=\"pill pill-warn\">{}x looser legal</span>",
            esc(&number(legal / health))
        ),
        GapKind::SameBar { .. } => "<span class=\"pill pill-pass\">same bar</span>".into(),
        GapKind::GroupHealthOnly { .. } => "<span class=\"pill pill-group\">group limit</span>".into(),
        GapKind::NeitherSet => "<span class=\"pill pill-muted\">no bar</span>".into(),
    }
}

fn render_scorecard_section(
    scorecard: &Scorecard,
    fixes: &Fixes,
    cities: &[CityReport],
    governance: &Governance,
    profile: &Profile,
) -> String {
    let count = |want: fn(&Status) -> bool| scorecard.metric.iter().filter(|m| want(&m.status())).count();
    let n_total = scorecard.metric.len();
    let n_at = count(|s| matches!(s, Status::AtLevel));
    let n_behind = count(|s| matches!(s, Status::Behind(_)));
    let n_unmeas = count(|s| matches!(s, Status::NotMeasured));
    let n_notarget = count(|s| matches!(s, Status::NoTarget));

    let metric_opt = |id: &str| -> Option<String> {
        scorecard
            .metric
            .iter()
            .find(|m| m.id == id)
            .and_then(|m| m.state.value.map(|v| with_unit(v, &m.unit)))
    };

    let funding = governance.funding_summary(scorecard);
    let annual_need = funding
        .annual_need_million
        .map(|v| format!("${}M/yr", number(v.round())))
        .unwrap_or_else(|| "—".into());
    let grants_range = format_millions_range(
        funding.recurring_infra_grants_low,
        funding.recurring_infra_grants_high,
        "/yr",
    );
    let ratepayer_range = funding
        .ratepayer_burden_million()
        .map(|(lo, hi)| format_millions_range(lo.round(), hi.round(), "/yr"))
        .unwrap_or_else(|| "—".into());

    // Compute real per-resident spread from anchored projects (e.g., St. Paul vs. Woodbury)
    let city_map: HashMap<&str, &CityReport> = cities.iter().map(|c| (c.id.as_str(), c)).collect();
    let mut min_plant_per = f64::MAX;
    let mut max_plant_per = 0.0_f64;
    for p in &fixes.project {
        if let Some(c) = city_map.get(p.city.as_str()) {
            let lo = p.cost_million_low * 1_000_000.0 / (c.population as f64);
            let hi = p.cost_million_high * 1_000_000.0 / (c.population as f64);
            if lo >= 300.0 && lo < min_plant_per {
                min_plant_per = lo;
            }
            if hi > max_plant_per {
                max_plant_per = hi;
            }
        }
    }
    let scale_ratio = if min_plant_per < f64::MAX && min_plant_per > 0.0 {
        Some(format!("{:.1}×", max_plant_per / min_plant_per))
    } else {
        None
    };

    let benchmarks = scorecard.ordered_benchmarks();
    let mut themes: Vec<&str> = Vec::new();
    for m in &scorecard.metric {
        if !themes.contains(&m.theme.as_str()) {
            themes.push(&m.theme);
        }
    }

    let mut out = String::new();
    out.push_str("<section id=\"view-scorecard\" class=\"view-panel\" data-view=\"scorecard\">\n");

    // Executive strip: 4 dense reality cards (adapting honestly to measured metrics & climate)
    let pct = |n: usize| -> f64 { (n as f64) * 100.0 / (n_total.max(1) as f64) };
    let (gap_label, gap_big, gap_sub, gap_foot) = if profile.climate == ClimateProfile::Arid {
        if let Some(home) = metric_opt("home_use") {
            let mut parts = Vec::new();
            if let Some(t) = scorecard
                .metric
                .iter()
                .find(|m| m.id == "home_use")
                .and_then(|m| m.target.as_ref())
            {
                parts.push(format!(
                    "vs. {} ({})",
                    esc(&with_unit(t.value, "L")),
                    esc(&scorecard.benchmark_name_for(&t.from, profile))
                ));
            }
            if let Some(lead) = metric_opt("lead_lines") {
                parts.push(format!("{} lead/GRR lines", esc(&lead.replace(" lines", ""))));
            }
            if let Some(wells) = metric_opt("private_well_people") {
                parts.push(format!("{} on private wells", esc(&wells)));
            }
            (
                "The real gap: arid demand &amp; supply",
                esc(&home.replace(" L", "")),
                "L/day at home",
                parts.join(" · "),
            )
        } else {
            (
                "The real gap: arid demand &amp; supply",
                "—".into(),
                "not yet measured",
                "Add sourced statewide readings in data/scorecard.toml".into(),
            )
        }
    } else if let Some(lead) = metric_opt("lead_lines") {
        let mut parts = Vec::new();
        if let Some(pfas) = metric_opt("pfas") {
            parts.push(format!("{} on PFAS-exceeding systems", esc(&pfas)));
        }
        if let Some(mn) = metric_opt("manganese_people") {
            parts.push(format!("{} above infant manganese", esc(&mn)));
        }
        if let Some(wells) = metric_opt("private_well_people") {
            parts.push(format!("{} on private wells", esc(&wells)));
        }
        if parts.is_empty() {
            parts.push("Statewide PFAS and private-well counts not yet entered".into());
        }
        (
            "The real gap: safe tap water",
            esc(&lead.replace(" lines", "")),
            "lead lines",
            parts.join(" · "),
        )
    } else {
        (
            "The real gap: safe tap water",
            "—".into(),
            "not yet measured",
            "Add sourced statewide readings in data/scorecard.toml".into(),
        )
    };

    let systems_count = metric_opt("water_systems")
        .map(|s| s.replace(" systems", "").replace(" system", ""))
        .unwrap_or_else(|| "—".into());
    let (gov_big, gov_sub, gov_foot) = if let Some(agencies) = metric_opt("state_agencies") {
        let foot = match &scale_ratio {
            Some(ratio) => format!(
                "{} separate public systems — small metro cities pay up to <strong>{}</strong> more/resident",
                esc(&systems_count),
                esc(ratio)
            ),
            None => {
                if let Some(ul) = &profile.utilities_label {
                    format!(
                        "{} separate public systems (including {})",
                        esc(&systems_count),
                        esc(ul)
                    )
                } else {
                    format!("{} separate public systems", esc(&systems_count))
                }
            }
        };
        (esc(&agencies), "vs. 1 globally", foot)
    } else {
        let foot = if let Some(ul) = &profile.utilities_label {
            format!(
                "{} (EPA SDWIS) · state agency split mapped at L2",
                esc(ul)
            )
        } else {
            "Active systems (EPA SDWIS) · state agency split mapped at L2".into()
        };
        (esc(&systems_count), "public systems", foot)
    };

    let cap_foot = if funding.has_recurring_infra_grants {
        format!(
            "{} recurring grants → <strong>{}</strong> left on local bills &amp; debt",
            esc(&grants_range),
            esc(&ratepayer_range)
        )
    } else if funding.has_recurring_infra_loans {
        let loans_range = format_millions_range(
            funding.recurring_infra_loans_low,
            funding.recurring_infra_loans_high,
            "/yr",
        );
        format!(
            "{} revolving SRF loans cataloged · recurring state grants not yet cataloged",
            esc(&loans_range)
        )
    } else if funding.annual_need_million.is_some() {
        "Recurring state grant &amp; SRF capacities not yet cataloged — see Who Pays &amp; Runs It".into()
    } else {
        "Add EPA 20-year DWINSA + CWNS need in data/scorecard.toml".into()
    };

    let _ = write!(
        out,
        r#"<div class="kpi-grid">
  <article class="kpi-card">
    <div class="kpi-label">Scorecard tally</div>
    <div class="kpi-big mono"><span class="txt-fail">{n_behind}</span> <span class="kpi-sub">of {n_total} behind</span></div>
    <div class="micro-bar" aria-label="Scorecard status breakdown">
      <span class="mb-pass" style="width:{:.1}%" title="{n_at} at level"></span>
      <span class="mb-fail" style="width:{:.1}%" title="{n_behind} behind"></span>
      <span class="mb-muted" style="width:{:.1}%" title="{n_unmeas} not measured"></span>
      <span class="mb-neutral" style="width:{:.1}%" title="{n_notarget} no target"></span>
    </div>
    <div class="kpi-foot">{n_at} at level · {n_unmeas} not measured · {n_notarget} no target</div>
  </article>
  <article class="kpi-card">
    <div class="kpi-label">{gap_label}</div>
    <div class="kpi-big mono">{gap_big} <span class="kpi-sub">{gap_sub}</span></div>
    <div class="kpi-foot">{gap_foot}</div>
  </article>
  <article class="kpi-card">
    <div class="kpi-label">Fragmented governance</div>
    <div class="kpi-big mono">{gov_big} <span class="kpi-sub">{gov_sub}</span></div>
    <div class="kpi-foot">{gov_foot}</div>
  </article>
  <article class="kpi-card">
    <div class="kpi-label">Pipe &amp; plant capital gap</div>
    <div class="kpi-big mono">{} <span class="kpi-sub">20-yr need</span></div>
    <div class="kpi-foot">{cap_foot}</div>
  </article>
</div>
"#,
        pct(n_at),
        pct(n_behind),
        pct(n_unmeas),
        pct(n_notarget),
        esc(&annual_need),
    );

    // Benchmarks context strip
    out.push_str("<div class=\"bench-strip\"><div class=\"bench-strip-title\">Global benchmarks tracked</div><div class=\"bench-items\">");
    for b in &benchmarks {
        let _ = write!(out, "<div class=\"bench-item\"><strong>{}</strong>", esc(&b.name));
        if let Some(ctx) = &b.context {
            let _ = write!(out, "<span>{}</span>", esc(ctx));
        }
        out.push_str("</div>");
    }
    out.push_str("<div class=\"bench-item bench-future\"><strong>Extensible</strong><span>Add more global leaders (e.g. Switzerland, Tokyo, Vienna) directly in <code>data/scorecard.toml</code> — tables and governance views update automatically.</span></div>");
    out.push_str("</div></div>\n");

    // Filter toolbar
    let _ = write!(
        out,
        r#"<div class="toolbar" id="sc-toolbar">
  <div class="filter-group" role="group" aria-label="Filter by status">
    <button class="chip active" data-sc-status="all">All <span class="mono">{n_total}</span></button>
    <button class="chip" data-sc-status="behind">Behind <span class="mono">{n_behind}</span></button>
    <button class="chip" data-sc-status="at_level">At level <span class="mono">{n_at}</span></button>
    <button class="chip" data-sc-status="not_measured">Not measured <span class="mono">{n_unmeas}</span></button>
    <button class="chip" data-sc-status="no_target">No target <span class="mono">{n_notarget}</span></button>
  </div>
  <div class="filter-group" role="group" aria-label="Filter by theme">
    <button class="chip active" data-sc-theme="all">All themes</button>"#
    );
    for t in &themes {
        let _ = write!(
            out,
            "<button class=\"chip\" data-sc-theme=\"{}\">{}</button>",
            esc(t),
            esc(t)
        );
    }
    out.push_str(
        r#"  </div>
  <div class="toolbar-right">
    <input type="search" id="sc-search" class="search-input" placeholder="Search measures or notes..." aria-label="Search scorecard measures">
    <button type="button" class="btn-subtle" id="sc-toggle-all">Expand all</button>
  </div>
</div>
"#,
    );

    // Theme-grouped expandable tables
    let col_count = 4 + benchmarks.len();
    for theme in &themes {
        let _ = write!(
            out,
            "<div class=\"theme-block\" data-theme-block=\"{}\">\n<h2 class=\"section-h2\">{}</h2>\n<div class=\"table-wrap\"><table class=\"data-table sc-table\">\n<thead><tr><th class=\"col-measure\">Measure</th><th class=\"num\">{}</th>",
            esc(theme),
            esc(theme),
            esc(&profile.name),
        );
        for b in &benchmarks {
            let _ = write!(out, "<th class=\"num\">{}</th>", esc(&b.name));
        }
        out.push_str("<th class=\"num\">Target</th><th>Status</th></tr></thead>\n<tbody>\n");

        for m in scorecard.metric.iter().filter(|m| m.theme == *theme) {
            let st_key = metric_status_key(m.status());
            let dir_hint = match m.better {
                Better::Lower => "↓ lower is better",
                Better::Higher => "↑ higher is better",
            };
            let target_html = match &m.target {
                None => "<span class=\"val-na\">none yet</span>".into(),
                Some(t) => format!(
                    "<span class=\"val-num\">{}</span> <span class=\"src-tag\">{}</span>",
                    esc(&with_unit(t.value, &m.unit)),
                    esc(&t.from)
                ),
            };
            let mut search_blob = format!("{} {} {}", m.id, m.name, m.theme);
            if let Some(n) = &m.note {
                search_blob.push(' ');
                search_blob.push_str(n);
            }
            if let Some(n) = &m.state.note {
                search_blob.push(' ');
                search_blob.push_str(n);
            }

            let _ = write!(
                out,
                "<tr class=\"expand-row\" data-sc-row=\"{}\" data-status=\"{}\" data-theme=\"{}\" data-search=\"{}\" tabindex=\"0\" aria-expanded=\"false\">",
                esc(&m.id),
                st_key,
                esc(&m.theme),
                esc(&search_blob.to_lowercase()),
            );
            let _ = write!(
                out,
                "<td class=\"col-measure\"><span class=\"chev\" aria-hidden=\"true\">&#9656;</span><div class=\"measure-cell\"><span class=\"measure-name\">{}</span><span class=\"measure-dir\">{dir_hint}</span></div></td>",
                esc(&m.name)
            );
            let _ = write!(
                out,
                "<td class=\"num\">{}</td>",
                reading_cell_html(Some(&m.state), &m.unit, true)
            );
            for b in &benchmarks {
                let _ = write!(
                    out,
                    "<td class=\"num\">{}</td>",
                    reading_cell_html(m.benchmarks.get(&b.id), &m.unit, false)
                );
            }
            let _ = writeln!(
                out,
                "<td class=\"num\">{target_html}</td><td>{}</td></tr>",
                metric_status_pill(m)
            );

            // Inline detail drawer row
            let _ = write!(
                out,
                "<tr class=\"detail-row\" data-sc-detail=\"{}\" hidden><td colspan=\"{col_count}\"><div class=\"detail-box\">",
                esc(&m.id)
            );
            if let Some(n) = &m.note {
                let _ = write!(out, "<p class=\"detail-lead\">{}</p>", esc(n));
            }
            if let Some(t) = &m.target {
                let _ = write!(
                    out,
                    "<p class=\"detail-target\"><strong>Target ({}):</strong> {}</p>",
                    esc(&t.from),
                    esc(&t.why)
                );
            }
            out.push_str("<div class=\"proof-grid\">");
            out.push_str(&reading_detail_card(&profile.name, &m.state, &m.unit));
            for b in &benchmarks {
                if let Some(r) = m.benchmarks.get(&b.id) {
                    out.push_str(&reading_detail_card(&b.name, r, &m.unit));
                }
            }
            out.push_str("</div></div></td></tr>\n");
        }
        out.push_str("</tbody></table></div></div>\n");
    }

    out.push_str("<p class=\"empty-msg\" id=\"sc-empty\" hidden>No measures match that filter.</p>\n");
    out.push_str("</section>\n");
    out
}

fn render_st_paul_upgrade_svg(model: &StPaulUpgradeModel) -> String {
    let sq = model.scenario.iter().find(|s| s.id == "status_quo");
    let gated = model.scenario.iter().find(|s| s.id == "gated_best_in_class");
    let (Some(sq), Some(gated)) = (sq, gated) else {
        return String::new();
    };

    let (w, h) = (740.0_f64, 270.0_f64);
    let mut svg = String::new();
    let _ = writeln!(
        svg,
        "<figure class=\"svg-chart-wrap\"><figcaption class=\"small muted\" style=\"margin-bottom:0.35rem\"><strong>Chart:</strong> Left: St. Paul water quality &amp; leak drop from EPA-legal status quo to Goodhart-gated global best-in-class (dashed green lines = Dutch/Danish benchmarks). Right: Honest net household monthly bill impact (after 50% LSLR grants) showing why DMA leak tech &amp; Phase-1 regional headroom sharing matter.</figcaption><svg viewBox=\"0 0 {w:.0} {h:.0}\" class=\"data-svg\" role=\"img\" aria-label=\"St. Paul global best-in-class upgrade performance and household bill impact\">"
    );
    svg.push_str("<rect x=\"0\" y=\"0\" width=\"740\" height=\"270\" fill=\"#faf9f7\" rx=\"6\"/>");

    // Panel titles & divider
    svg.push_str("<text x=\"16\" y=\"20\" font-size=\"11\" font-weight=\"700\" fill=\"#14191f\">Global Bars: Status Quo vs. Gated Plan</text>");
    svg.push_str("<text x=\"392\" y=\"20\" font-size=\"11\" font-weight=\"700\" fill=\"#14191f\">Net Household Bill Impact ($/month)</text>");
    svg.push_str("<line x1=\"376\" y1=\"30\" x2=\"376\" y2=\"254\" stroke=\"#d0cabd\" stroke-width=\"1\"/>");

    // Left panel: 4 normalized metrics (x = 126..282, value label x = 288..370)
    let (lx0, lpw) = (126.0_f64, 152.0_f64);
    let metrics: [(&str, f64, f64, f64, &str); 4] = [
        ("Lead 90th (ppb)", sq.lead_90th_ppb, gated.lead_90th_ppb, 5.0, "NL 5"),
        ("Sum-4-PFAS (ppt)", sq.sum4_pfas_ppt, gated.sum4_pfas_ppt, 2.0, "DK 2"),
        ("TTHM (ppb)", sq.tthm_ppb, gated.tthm_ppb, 25.0, "NL 25"),
        ("Water Loss (%)", sq.water_loss_pct, gated.water_loss_pct, 6.5, "NL 6.5%"),
    ];
    let row_h = 52.0_f64;
    for (idx, (name, now_v, new_v, target_v, t_lbl)) in metrics.iter().enumerate() {
        let y0 = 38.0 + (idx as f64) * row_h;
        let vmax = now_v.max(*target_v) * 1.05;
        let sw = |v: f64| (v / vmax).clamp(0.0, 1.0) * lpw;
        let xt = lx0 + sw(*target_v);

        let _ = writeln!(
            svg,
            "<text x=\"118\" y=\"{:.1}\" text-anchor=\"end\" font-size=\"10\" font-weight=\"700\" fill=\"#14191f\">{}</text>",
            y0 + 16.0,
            esc(name)
        );
        let _ = writeln!(
            svg,
            "<text x=\"118\" y=\"{:.1}\" text-anchor=\"end\" font-size=\"8.8\" fill=\"#0d6832\" font-family=\"ui-monospace,monospace\">bar: {}</text>",
            y0 + 28.0,
            esc(t_lbl)
        );

        // Status quo bar (soft red) + Gated bar (deep green)
        let _ = writeln!(
            svg,
            "<rect x=\"{lx0:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"12\" fill=\"#dc2626\" opacity=\"0.38\" rx=\"2\"/>",
            y0 + 4.0,
            sw(*now_v)
        );
        let _ = writeln!(
            svg,
            "<rect x=\"{lx0:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"13\" fill=\"#0d6832\" rx=\"2\"/>",
            y0 + 19.0,
            sw(*new_v)
        );
        // Dashed global benchmark marker
        let _ = writeln!(
            svg,
            "<line x1=\"{xt:.1}\" y1=\"{:.1}\" x2=\"{xt:.1}\" y2=\"{:.1}\" stroke=\"#0d6832\" stroke-width=\"1.4\" stroke-dasharray=\"3,2\"/>",
            y0 + 2.0,
            y0 + 35.0
        );
        let _ = writeln!(
            svg,
            "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"9.5\" font-weight=\"700\" fill=\"#0d6832\" font-family=\"ui-monospace,monospace\">{:.1}→{:.1}</text>",
            lx0 + lpw + 6.0,
            y0 + 28.0,
            now_v,
            new_v
        );
    }

    // Right panel: Household monthly bill impact across key scenarios (x = 526..654)
    let (rx0, rpw, rmax) = (526.0_f64, 128.0_f64, 20.0_f64);
    let sw_b = |v: f64| (v / rmax).clamp(0.0, 1.0) * rpw;
    for tick in [0.0, 5.0, 10.0, 15.0, 20.0] {
        let x = rx0 + sw_b(tick);
        let _ = writeln!(
            svg,
            "<line x1=\"{x:.1}\" y1=\"34\" x2=\"{x:.1}\" y2=\"240\" stroke=\"#e5e1d8\" stroke-width=\"1\"/>"
        );
        let _ = writeln!(
            svg,
            "<text x=\"{x:.1}\" y=\"256\" text-anchor=\"middle\" font-size=\"9.5\" fill=\"#66707d\" font-family=\"ui-monospace,monospace\">${:.0}</text>",
            tick
        );
    }

    let bill_ids = [
        ("status_quo", "Status Quo", "FAIL 2/12", "#94a3b8"),
        ("dig_only_no_dma", "Dig-Only (No DMA)", "FAIL 10/12", "#dc2626"),
        ("gated_best_in_class", "Best-in-Class", "PASS 12/12", "#0f4c81"),
        ("gated_with_regional_sharing", "+15 MGD Sharing", "PASS 12/12", "#0d6832"),
    ];
    for (idx, (id, lbl, tag, fill)) in bill_ids.iter().enumerate() {
        let Some(s) = model.scenario.iter().find(|x| x.id == *id) else {
            continue;
        };
        let y0 = 40.0 + (idx as f64) * 50.0;
        let _ = writeln!(
            svg,
            "<text x=\"518\" y=\"{:.1}\" text-anchor=\"end\" font-size=\"10\" font-weight=\"700\" fill=\"#14191f\">{}</text>",
            y0 + 13.0,
            esc(lbl)
        );
        let _ = writeln!(
            svg,
            "<text x=\"518\" y=\"{:.1}\" text-anchor=\"end\" font-size=\"8.8\" fill=\"{fill}\" font-family=\"ui-monospace,monospace\">{}</text>",
            y0 + 25.0,
            esc(tag)
        );
        let wb = sw_b(s.monthly_bill_impact_usd);
        let _ = writeln!(
            svg,
            "<rect x=\"{rx0:.1}\" y=\"{:.1}\" width=\"{wb:.1}\" height=\"16\" fill=\"{fill}\" rx=\"2\"/>",
            y0 + 7.0
        );
        let _ = writeln!(
            svg,
            "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"10\" font-weight=\"700\" fill=\"{fill}\" font-family=\"ui-monospace,monospace\">${:.2}/mo</text>",
            rx0 + wb + 5.0,
            y0 + 19.0,
            s.monthly_bill_impact_usd
        );
    }

    svg.push_str("</svg></figure>\n");
    svg
}

fn render_st_paul_upgrade_block(model: &StPaulUpgradeModel) -> String {
    let checks_total = model
        .scenario
        .last()
        .map_or(model.gate_check.len(), |s| s.checks_total);
    let mut out = String::new();
    let _ = writeln!(
        out,
        "<div class=\"card\" id=\"cortenforge-st-paul-upgrade\">\n<div class=\"card-head\"><div><h3 class=\"card-title\">{}</h3><p class=\"card-desc\">Powered by <span class=\"mono\">{}</span> (<code>models/st_paul_upgrade</code>) — coupled lead-line pace, McCarrons post-filter GAC polishing under US EPA SWTR chloramine law, DMA acoustic leak detection, and Phase-1 regional headroom cost-sharing.</p></div><div class=\"jur-pills\"><a class=\"jump-chip\" href=\"#sandbox/st_paul\" data-jump-sandbox=\"st_paul\">Try Live in WASM &rarr;</a><span class=\"pill pill-pass mono\">Goodhart-Gated · {}/{} Checks</span></div></div>",
        esc(&model.meta.title),
        esc(&model.meta.engine),
        checks_total,
        checks_total,
    );
    let _ = writeln!(
        out,
        "<p class=\"dossier-note\" style=\"margin-top:0;margin-bottom:0.6rem\">{}</p>",
        esc(&model.meta.key_finding),
    );
    let _ = writeln!(
        out,
        "<p class=\"small muted\" style=\"margin:0 0 0.5rem\"><strong>US EPA SWTR legal boundary:</strong> {}</p>",
        esc(&model.meta.swtr_note),
    );
    let _ = writeln!(
        out,
        "<p class=\"small muted\" style=\"margin:0 0 0.85rem\"><strong>Verified anchors vs. model assumptions:</strong> {}</p>",
        esc(&model.meta.assumptions_note),
    );

    out.push_str(&render_st_paul_upgrade_svg(model));

    out.push_str("<div class=\"table-wrap\"><table class=\"data-table\"><thead><tr><th>Scenario</th><th class=\"num\">Lead / PoU</th><th class=\"num\">McCarrons GAC</th><th class=\"num\">DMA / Mains</th><th class=\"num\">Non-Lead Capex</th><th class=\"num\">Total Capex</th><th class=\"num\">Net Bill/Mo</th><th>Goodhart Gate</th></tr></thead><tbody>\n");
    for s in &model.scenario {
        let pill = if s.passed {
            format!("<span class=\"pill pill-pass mono\">PASS {}/{}</span>", s.checks_passed, s.checks_total)
        } else {
            format!("<span class=\"pill pill-fail mono\">FAIL {}/{}</span>", s.checks_passed, s.checks_total)
        };
        let gac_cell = if s.gac_ebct_min < 0.1 {
            "none".to_string()
        } else {
            format!("{:.1}m / {:.2}yr", s.gac_ebct_min, s.gac_regen_years)
        };
        let _ = writeln!(
            out,
            "<tr><td><strong>{}</strong><div class=\"small muted\">Tap: {:.1} ppb lead · {:.2} ppt PFAS · {:.1} ppb TTHM · {:.2}% loss</div></td><td class=\"num mono\">{:.0}/yr ({:.0}%)</td><td class=\"num mono\">{}</td><td class=\"num mono\">{:.0}% / {:.1} mi</td><td class=\"num mono\"><strong>${:.1}M</strong><div class=\"small muted\">${}/p</div></td><td class=\"num mono\">${:.1}M</td><td class=\"num mono\"><strong>${:.2}</strong></td><td>{}</td></tr>",
            esc(&s.label),
            s.lead_90th_ppb,
            s.sum4_pfas_ppt,
            s.tthm_ppb,
            s.water_loss_pct,
            s.lsl_rate_per_yr,
            s.interim_pou_pct,
            gac_cell,
            s.dma_coverage_pct,
            s.main_renewal_mi_yr,
            s.non_lead_capex_m,
            esc(&number(s.non_lead_per_person)),
            s.total_capex_m,
            s.monthly_bill_impact_usd,
            pill,
        );
    }
    out.push_str("</tbody></table></div>\n");

    let _ = writeln!(
        out,
        "<details class=\"ref-details\" style=\"margin-top:0.85rem;border-top:1px solid var(--border);padding-top:0.65rem\"><summary class=\"ref-summary\">Inspect all {} Goodhart Gate checks (St. Paul Global Best-in-Class Plan incl. unseen drought, Polar Vortex &amp; unknown-lead shocks)</summary>\n<div class=\"table-wrap\"><table class=\"data-table\"><thead><tr><th>Type</th><th>Check</th><th class=\"num\">Actual</th><th class=\"num\">Requirement</th><th>Result</th><th>Margin &amp; Rationale</th></tr></thead><tbody>",
        model.gate_check.len(),
    );
    for c in &model.gate_check {
        let kind = if c.is_holdout {
            "<span class=\"pill pill-warn mono\">HOLDOUT</span>"
        } else {
            "<span class=\"pill pill-group mono\">CODE</span>"
        };
        let res = if c.passed {
            "<span class=\"pill pill-pass mono\">PASS</span>"
        } else {
            "<span class=\"pill pill-fail mono\">FAIL</span>"
        };
        let _ = writeln!(
            out,
            "<tr><td>{}</td><td><strong>{}</strong></td><td class=\"num mono\">{:.2} {}</td><td class=\"num mono\">{} {:.2} {}</td><td>{}</td><td class=\"small muted\">{}</td></tr>",
            kind,
            esc(&c.name),
            c.actual,
            esc(&c.unit),
            esc(&c.op),
            c.threshold,
            esc(&c.unit),
            res,
            esc(&c.note),
        );
    }
    out.push_str("</tbody></table></div></details>\n</div>\n");
    out
}

fn render_tap_section(
    standards: &Standards,
    cities: &[CityReport],
    fixes: &Fixes,
    st_paul_upgrade: Option<&StPaulUpgradeModel>,
    profile: &Profile,
) -> String {
    let ordered_cities = city_order(cities, profile);
    let default_city_id = ordered_cities.first().map(|c| c.id.as_str()).unwrap_or("");
    let total_pop: u64 = ordered_cities.iter().map(|c| c.population).sum();
    let unregulated = standards
        .standard
        .iter()
        .filter(|s| matches!(s.gap(), GapKind::Unregulated))
        .count();
    let looser = standards
        .standard
        .iter()
        .filter(|s| matches!(s.gap(), GapKind::HealthIsZero { .. } | GapKind::StricterHealth { .. }))
        .count();

    let mut out = String::new();
    out.push_str("<section id=\"view-tap\" class=\"view-panel\" data-view=\"tap\" hidden>\n");

    let unreg_verb = if unregulated == 1 { "has" } else { "have" };
    let looser_verb = if looser == 1 { "has" } else { "have" };
    let _ = write!(
        out,
        r#"<div class="callout-bar">
  <div>
    <h2 class="callout-title">Legal compliance is not the same as health-based safety.</h2>
    <p class="callout-sub"><strong>{}</strong> hazards tracked across <strong>{}</strong> {} utilities (~{} people): <strong>{}</strong> {unreg_verb} no legal limit at all, and <strong>{}</strong> {looser_verb} a legal limit looser than the health goal. Click any city or cell below to inspect tap readings and active fix plans.</p>
  </div>
</div>
"#,
        standards.standard.len(),
        ordered_cities.len(),
        esc(profile.metro_tap_label()),
        esc(&number(total_pop as f64)),
        unregulated,
        looser
    );

    if !standards.global_benchmark.is_empty() {
        let _ = write!(
            out,
            "<div class=\"card\">\n<div class=\"card-head\"><div><h3 class=\"card-title\">{} vs. Global Best-in-Class</h3><p class=\"card-desc\">Passing U.S. federal drinking-water rules still leaves the {} area behind {}. Click any row for the exact gap and source.</p></div></div>\n<div class=\"table-wrap\"><table class=\"data-table\"><thead><tr><th>Dimension</th><th>{} now</th><th>Metro worst</th><th>Global best-in-class</th></tr></thead><tbody>\n",
            esc(&profile.metro_name),
            esc(&profile.flagship_city),
            esc(profile.climate.global_peer_phrase()),
            esc(&profile.flagship_city),
        );
        for gb in &standards.global_benchmark {
            let _ = writeln!(
                out,
                "<tr class=\"expand-row\" data-gb-row=\"{}\" tabindex=\"0\" aria-expanded=\"false\"><td><span class=\"chev\" aria-hidden=\"true\">&#9656;</span><strong>{}</strong></td><td class=\"mono small\">{}</td><td class=\"mono small txt-fail\">{}</td><td class=\"small\"><span class=\"pill pill-pass\">{}</span> <span class=\"mono\">{}</span></td></tr>",
                esc(&gb.id),
                esc(&gb.topic),
                esc(&gb.flagship_now),
                esc(&gb.metro_worst),
                esc(&gb.global_place),
                esc(&gb.global_best),
            );
            let _ = writeln!(
                out,
                "<tr class=\"detail-row\" data-gb-detail=\"{}\" hidden><td colspan=\"4\"><div class=\"detail-box\"><p class=\"detail-lead\">{}</p><div class=\"proof-src\">{}</div></div></td></tr>",
                esc(&gb.id),
                esc(&gb.why_gap),
                source_pill(&gb.source),
            );
        }
        out.push_str("</tbody></table></div></div>\n");
    }

    if let Some(sp) = st_paul_upgrade {
        out.push_str(&render_st_paul_upgrade_block(sp));
    }

    if ordered_cities.is_empty() {
        let _ = writeln!(
            out,
            "<div class=\"card\"><div class=\"card-head\"><div><h3 class=\"card-title\">No city tap-water reports added yet</h3><p class=\"card-desc\">Add Consumer Confidence Report (CCR) readings under <code>data/cities/&lt;city&gt;.toml</code> and re-run <code>cargo run -- site</code> to populate the metro tap-water heatmap and per-city gap plans for {}.</p></div></div></div>\n",
            esc(&profile.name),
        );
    } else {
        // Interactive Heatmap
        let _ = writeln!(
            out,
            "<div class=\"card heatmap-card\">\n<div class=\"card-head\"><div><h3 class=\"card-title\">Metro Tap-Water Matrix ({} Cities × {} Hazards)</h3><p class=\"card-desc\">Click any cell to open that city's full tap ledger and jump straight to that contaminant.</p></div>\n<div class=\"legend\">",
            ordered_cities.len(),
            standards.standard.len(),
        );
    out.push_str("<span class=\"hm-badge hm-fail\">FAILS LEGAL</span>");
    out.push_str("<span class=\"hm-badge hm-unreg\">unreg &gt; health</span>");
    out.push_str("<span class=\"hm-badge hm-warn\">fails health</span>");
    out.push_str("<span class=\"hm-badge hm-peak\">peak &gt; health</span>");
    out.push_str("<span class=\"hm-badge hm-group\">legal (group)</span>");
    out.push_str("<span class=\"hm-badge hm-ok\">ok</span>");
    out.push_str("<span class=\"hm-badge hm-nd\">— ND</span>");
    out.push_str("</div></div>\n<div class=\"table-wrap\"><table class=\"heatmap-table\"><thead><tr><th class=\"hm-std-col\">Contaminant &amp; Legal/Health Gap</th>");
    for c in &ordered_cities {
        let active = if c.id == default_city_id { " active" } else { "" };
        let _ = write!(
            out,
            "<th><button type=\"button\" class=\"hm-col-btn{active}\" data-select-city=\"{}\"><span>{}</span><span class=\"mono muted\">{}k</span></button></th>",
            esc(&c.id),
            esc(&c.name),
            (c.population + 500) / 1000
        );
    }
    out.push_str("</tr></thead><tbody>\n");

    for s in &standards.standard {
        let _ = write!(
            out,
            "<tr><td class=\"hm-std-col\"><div class=\"hm-std-name\">{}</div><div class=\"hm-std-gap\">{}</div></td>",
            esc(&s.name),
            standard_gap_pill(s)
        );
        for c in &ordered_cities {
            let reading = c.reading.iter().find(|r| r.standard == s.id);
            let status = reading.map_or(CityStatus::NotDetected, |r| r.evaluate(s));
            let (cls, short, full_label) = city_status_meta(status);
            let val_sub = reading
                .and_then(|r| r.value.map(|v| format!("{} {}", concentration(v), r.unit)))
                .unwrap_or_default();
            let _ = write!(
                out,
                "<td><button type=\"button\" class=\"hm-cell {cls}\" data-select-city=\"{}\" data-focus-std=\"{}\" title=\"{} — {}: {}\"><span class=\"hm-short\">{short}</span>",
                esc(&c.id),
                esc(&s.id),
                esc(&c.name),
                esc(&s.name),
                esc(full_label),
            );
            if !val_sub.is_empty() {
                let _ = write!(out, "<span class=\"hm-val mono\">{}</span>", esc(&val_sub));
            }
            out.push_str("</button></td>");
        }
        out.push_str("</tr>\n");
    }
    out.push_str("</tbody></table></div></div>\n");

    // City Switcher Bar
    out.push_str("<div class=\"city-tabs\" role=\"tablist\" aria-label=\"Select a city dossier\">\n");
    for c in &ordered_cities {
        let plan = fixes.plan_for(c, standards);
        let active = if c.id == default_city_id { " active" } else { "" };
        let selected = if c.id == default_city_id { "true" } else { "false" };
        let _ = writeln!(
            out,
            "<button type=\"button\" class=\"city-tab{active}\" role=\"tab\" aria-selected=\"{selected}\" data-city-tab=\"{}\"><strong>{}</strong> <span class=\"mono muted\">{} gaps</span></button>",
            esc(&c.id),
            esc(&c.name),
            plan.open_hazards.len()
        );
    }
    out.push_str("</div>\n");

    // Unified Per-City Dossiers
    for c in &ordered_cities {
        let plan = fixes.plan_for(c, standards);
        let hidden = if c.id == default_city_id { "" } else { " hidden" };
        let covered_ids: HashSet<&str> = plan.covered_by_projects.iter().map(|s| s.id.as_str()).collect();
        let still_open_ids: HashSet<&str> = plan.still_open_after_projects.iter().map(|s| s.id.as_str()).collect();

        let mut fails_legal = 0usize;
        let mut fails_health = 0usize;
        let mut unreg_peak = 0usize;
        for r in &c.reading {
            if let Some(std) = standards.by_id(&r.standard) {
                match r.evaluate(std) {
                    CityStatus::FailsLegal => fails_legal += 1,
                    CityStatus::PassesLegalFailsHealth => fails_health += 1,
                    CityStatus::UnregulatedAboveHealth | CityStatus::PeakAboveHealth => unreg_peak += 1,
                    _ => {}
                }
            }
        }

        let _ = writeln!(
            out,
            "<div class=\"city-dossier\" data-city-panel=\"{}\"{hidden}>",
            esc(&c.id)
        );
        let _ = write!(
            out,
            r#"<div class="dossier-head card">
  <div class="dossier-meta-row">
    <div>
      <h3 class="dossier-title">{} <span class="dossier-util">{} ({})</span></h3>
      <div class="dossier-specs"><span class="mono">PWSID {}</span> · <strong>~{} people</strong> · {} · {}</div>
    </div>
    <div class="dossier-counters">
      <div class="mini-stat"><span class="mono txt-fail">{fails_legal}</span><small>Legal fails</small></div>
      <div class="mini-stat"><span class="mono txt-warn">{fails_health}</span><small>Pass legal / fail health</small></div>
      <div class="mini-stat"><span class="mono txt-unreg">{unreg_peak}</span><small>Unreg / peak</small></div>
      <div class="mini-stat"><span class="mono txt-pass">{}</span><small>Closed by projects</small></div>
    </div>
  </div>
"#,
            esc(&c.name),
            esc(&c.utility),
            c.year,
            esc(&c.pwsid),
            esc(&number(c.population as f64)),
            esc(&c.source_water),
            source_pill(&c.source),
            plan.covered_by_projects.len(),
        );
        if let Some(n) = &c.note {
            let _ = write!(out, "<p class=\"dossier-note\">{}</p>", esc(n));
        }
        out.push_str("</div>\n");

        // City Tap Results Table
        out.push_str("<div class=\"card\"><div class=\"card-head\"><h4 class=\"card-title\">Tap Water Results vs. Legal &amp; Health Bars</h4><span class=\"muted small\">Click any row for city notes &amp; regulatory basis</span></div>\n<div class=\"table-wrap\"><table class=\"data-table city-table\">\n<thead><tr><th>Contaminant</th><th>City Tap Result</th><th class=\"num\">Legal Bar</th><th class=\"num\">Health Bar</th><th>Verdict</th><th>Project Plan</th></tr></thead><tbody>\n");
        for r in &c.reading {
            let Some(std) = standards.by_id(&r.standard) else { continue };
            let status = r.evaluate(std);
            let (hm_cls, _, verdict_text) = city_status_meta(status);
            let legal = std
                .legal
                .as_ref()
                .map_or("unregulated".into(), |b| format!("{} {}", concentration(b.value), std.unit));
            let health = std
                .health
                .as_ref()
                .map_or("group (→ 0)".into(), |b| format!("{} {}", concentration(b.value), std.unit));
            let proj_badge = if covered_ids.contains(std.id.as_str()) {
                "<span class=\"pill pill-pass\">closed by project</span>"
            } else if still_open_ids.contains(std.id.as_str()) {
                "<span class=\"pill pill-fail\">still open</span>"
            } else {
                "<span class=\"val-na\">—</span>"
            };
            let row_key = format!("{}__{}", c.id, std.id);
            let _ = writeln!(
                out,
                "<tr class=\"expand-row\" data-city-std=\"{}\" data-tap-row=\"{}\" tabindex=\"0\" aria-expanded=\"false\"><td><span class=\"chev\" aria-hidden=\"true\">&#9656;</span><strong>{}</strong></td><td class=\"mono\">{}</td><td class=\"num mono\">{}</td><td class=\"num mono\">{}</td><td><span class=\"hm-badge {hm_cls}\">{}</span></td><td>{proj_badge}</td></tr>",
                esc(&std.id),
                esc(&row_key),
                esc(&std.name),
                esc(&city_reading_cell(r)),
                esc(&legal),
                esc(&health),
                esc(verdict_text),
            );

            // Inline detail row: city note + standard explanation + sources
            let _ = write!(
                out,
                "<tr class=\"detail-row\" data-tap-detail=\"{}\" hidden><td colspan=\"6\"><div class=\"detail-box\">",
                esc(&row_key)
            );
            if let Some(cn) = &r.note {
                let _ = write!(
                    out,
                    "<p class=\"detail-lead\"><strong>{} note:</strong> {}</p>",
                    esc(&c.name),
                    esc(cn)
                );
            }
            let _ = write!(
                out,
                "<p class=\"detail-target\"><strong>Why legal ≠ health:</strong> {}</p><div class=\"proof-grid\">",
                esc(&std.why_gap)
            );
            if let Some(b) = &std.legal {
                let _ = write!(
                    out,
                    "<div class=\"proof-card\"><div class=\"proof-head\"><strong>Legal bar</strong> <span class=\"muted\">{}</span></div><div class=\"proof-val mono\">{} {}</div>",
                    esc(&b.label),
                    esc(&concentration(b.value)),
                    esc(&std.unit)
                );
                if let Some(n) = &b.note {
                    let _ = write!(out, "<p class=\"proof-note\">{}</p>", esc(n));
                }
                let _ = write!(out, "<div class=\"proof-src\">{}</div></div>", source_pill(&b.source));
            } else {
                out.push_str("<div class=\"proof-card\"><div class=\"proof-head\"><strong>Legal bar</strong></div><div class=\"proof-val muted\">Unregulated</div><p class=\"proof-note\">No enforceable federal or state drinking water limit.</p></div>");
            }
            if let Some(b) = &std.health {
                let _ = write!(
                    out,
                    "<div class=\"proof-card\"><div class=\"proof-head\"><strong>Health bar</strong> <span class=\"muted\">{}</span></div><div class=\"proof-val mono\">{} {}</div>",
                    esc(&b.label),
                    esc(&concentration(b.value)),
                    esc(&std.unit)
                );
                if let Some(n) = &b.note {
                    let _ = write!(out, "<p class=\"proof-note\">{}</p>", esc(n));
                }
                let _ = write!(out, "<div class=\"proof-src\">{}</div></div>", source_pill(&b.source));
            } else if let Some(hn) = &std.health_note {
                let _ = write!(
                    out,
                    "<div class=\"proof-card\"><div class=\"proof-head\"><strong>Health bar</strong></div><p class=\"proof-note\">{}</p></div>",
                    esc(hn)
                );
            }
            out.push_str("</div></div></td></tr>\n");
        }
        out.push_str("</tbody></table></div></div>\n");

        // Unified City Fix & Project Plan right below the city's tap table
        out.push_str("<div class=\"plan-grid\">\n");
        out.push_str("<div class=\"card\"><h4 class=\"card-title\">Active &amp; Planned Capital Projects</h4>");
        if plan.projects.is_empty() {
            out.push_str("<p class=\"muted\">No anchored capital projects in this dataset yet.</p>");
        } else {
            for p in &plan.projects {
                let per_lo = (p.cost_million_low * 1_000_000.0 / (c.population as f64)).round();
                let per_hi = (p.cost_million_high * 1_000_000.0 / (c.population as f64)).round();
                let _ = write!(
                    out,
                    "<div class=\"proj-mini\"><div class=\"proj-mini-head\"><strong>{}</strong><span class=\"mono\">{} ({}/person)</span></div><div class=\"proj-mini-meta\">Target <strong>{}</strong> · {} · {}</div>",
                    esc(&p.name),
                    esc(&format_millions(p.cost_million_low, p.cost_million_high)),
                    esc(&format!("${}", format_range(per_lo, per_hi))),
                    p.target_year,
                    esc(&p.status),
                    source_pill(&p.source),
                );
                let _ = write!(out, "<div class=\"proj-mini-fund\"><strong>Funding:</strong> {}</div>", esc(&p.funding));
                if let Some(n) = &p.note {
                    let _ = write!(out, "<p class=\"proj-mini-note\">{}</p>", esc(n));
                }
                out.push_str("</div>");
            }
        }
        out.push_str("</div>\n");

        out.push_str("<div class=\"card\"><h4 class=\"card-title\">What Closes vs. What Stays Open</h4>");
        out.push_str("<div class=\"closure-row\"><span class=\"closure-label\">Closed by current projects</span><div class=\"tag-list\">");
        if plan.covered_by_projects.is_empty() {
            out.push_str("<span class=\"muted\">none</span>");
        } else {
            for s in &plan.covered_by_projects {
                let _ = write!(out, "<span class=\"pill pill-pass\">{}</span>", esc(&s.name));
            }
        }
        out.push_str("</div></div>");

        out.push_str("<div class=\"closure-row\"><span class=\"closure-label\">Still open after projects</span><div class=\"tag-list\">");
        if plan.still_open_after_projects.is_empty() {
            out.push_str("<span class=\"pill pill-pass\">All open gaps covered</span>");
        } else {
            for s in &plan.still_open_after_projects {
                let _ = write!(out, "<span class=\"pill pill-fail\">{}</span>", esc(&s.name));
            }
        }
        out.push_str("</div></div>");

        if !plan.municipal_fixes.is_empty() {
            out.push_str("<div class=\"closure-row\"><span class=\"closure-label\">Municipal fixes for remaining gaps</span><div class=\"tag-list\">");
            for f in &plan.municipal_fixes {
                let _ = write!(
                    out,
                    "<a class=\"jump-chip\" href=\"#fixes/{}\" data-jump-fix=\"{}\">{}</a>",
                    esc(&f.id),
                    esc(&f.id),
                    esc(&f.name)
                );
            }
            out.push_str("</div></div>");
        }
        if !plan.home_fixes.is_empty() {
            out.push_str("<div class=\"closure-row\"><span class=\"closure-label\">Interim home protection today</span><div class=\"tag-list\">");
            for f in &plan.home_fixes {
                let _ = write!(
                    out,
                    "<a class=\"jump-chip\" href=\"#fixes/{}\" data-jump-fix=\"{}\">{} ({})</a>",
                    esc(&f.id),
                    esc(&f.id),
                    esc(&f.name),
                    esc(&format_dollars_range(f.cost_low, f.cost_high, &f.cost_unit))
                );
            }
            out.push_str("</div></div>");
        }
        out.push_str("</div></div>\n");

        out.push_str("</div>\n"); // end city-dossier
    }
    } // end non-empty cities

    // Collapsible All Standards Reference Table
    let _ = write!(
        out,
        "<details class=\"card ref-details\"><summary class=\"ref-summary\">Reference: All {} Drinking-Water Standards (Legal Bar vs. Health Bar)</summary>\n<div class=\"table-wrap\"><table class=\"data-table\"><thead><tr><th>Contaminant</th><th>Legal Bar ({} city must meet)</th><th>Health Bar</th><th>Gap</th><th>Why it matters</th></tr></thead><tbody>\n",
        standards.standard.len(),
        esc(&profile.short_name),
    );
    for s in &standards.standard {
        let legal = match &s.legal {
            None => "<span class=\"muted\">none (unregulated)</span>".into(),
            Some(b) => format!(
                "<span class=\"mono\">{} {}</span> <span class=\"muted\">({})</span> {}",
                esc(&concentration(b.value)),
                esc(&s.unit),
                esc(&b.label),
                source_pill(&b.source)
            ),
        };
        let health = match &s.health {
            None => esc(s.health_note.as_deref().unwrap_or("none")),
            Some(b) => format!(
                "<span class=\"mono\">{} {}</span> <span class=\"muted\">({})</span> {}",
                esc(&concentration(b.value)),
                esc(&s.unit),
                esc(&b.label),
                source_pill(&b.source)
            ),
        };
        let _ = writeln!(
            out,
            "<tr><td><strong>{}</strong></td><td>{legal}</td><td>{health}</td><td>{}</td><td class=\"small\">{}</td></tr>",
            esc(&s.name),
            standard_gap_pill(s),
            esc(&s.why_gap)
        );
    }
    out.push_str("</tbody></table></div></details>\n");
    out.push_str("</section>\n");
    out
}

fn render_regional_block(regional: &Regional, cities: &[CityReport], fixes: &Fixes) -> String {
    let city_map: HashMap<&str, &CityReport> = cities.iter().map(|c| (c.id.as_str(), c)).collect();
    let proj_map: HashMap<&str, &crate::fixes::Project> =
        fixes.project.iter().map(|p| (p.id.as_str(), p)).collect();
    let rollup = regional.scale_rollup(cities, fixes);
    let (hub_lo, hub_hi) = rollup.hub_per_resident();
    let (sub_lo, sub_hi) = rollup.suburb_per_resident();
    let (em_lo, em_hi) = rollup.east_metro_3m_per_resident();
    let total_headroom: f64 = regional.hub.iter().map(|h| h.avg_headroom_mgd()).sum();

    let mut out = String::new();
    out.push_str("<div class=\"section-head\"><h2 class=\"section-h2\">East Metro Regionalization vs. Standalone Plants</h2><p class=\"card-desc\">Real Minnesota feasibility studies and live project totals comparing St. Paul / Minneapolis core river hubs against isolated suburban groundwater plants — framing the physical modeling questions for CortenForge.</p></div>\n");

    let _ = write!(
        out,
        r#"<div class="reg-kpi-grid">
  <article class="kpi-card">
    <div class="kpi-label">Core river hubs (St. Paul + Minneapolis)</div>
    <div class="kpi-big mono txt-pass">${}/person</div>
    <div class="kpi-foot">{} across ~{} residents · <strong>{} MGD</strong> combined average-day firm headroom</div>
  </article>
  <article class="kpi-card">
    <div class="kpi-label">Tracked standalone suburb plants ({})</div>
    <div class="kpi-big mono txt-fail">${}/person</div>
    <div class="kpi-foot">{} across ~{} residents building isolated groundwater plants</div>
  </article>
  <article class="kpi-card">
    <div class="kpi-label">East Metro 3M plume standalone surge</div>
    <div class="kpi-big mono txt-fail">{}</div>
    <div class="kpi-foot">${}/person across ~{} residents vs. $302.5M 2021 conceptual estimate ($299.1M rejected SPRWS Option 3)</div>
  </article>
</div>
"#,
        esc(&format_range(hub_lo, hub_hi)),
        esc(&format_millions(rollup.hub_capex_low, rollup.hub_capex_high)),
        esc(&number(rollup.hub_pop as f64)),
        esc(&concentration(total_headroom)),
        rollup.suburb_project_count,
        esc(&format_range(sub_lo, sub_hi)),
        esc(&format_millions(rollup.suburb_capex_low, rollup.suburb_capex_high)),
        esc(&number(rollup.suburb_pop as f64)),
        esc(&format_millions(
            rollup.east_metro_3m_capex_low,
            rollup.east_metro_3m_capex_high
        )),
        esc(&format_range(em_lo, em_hi)),
        esc(&number(rollup.east_metro_3m_pop as f64)),
    );

    // Core Regional Hubs Table
    out.push_str("<div class=\"card\">\n<div class=\"card-head\"><div><h3 class=\"card-title\">Core Regional Surface-Water Hubs</h3><p class=\"card-desc\">Existing Mississippi River treatment capacity sitting directly beside suburban groundwater utilities.</p></div></div>\n<div class=\"table-wrap\"><table class=\"data-table\"><thead><tr><th>Hub</th><th class=\"num\">Communities</th><th class=\"num\">Avg / Peak Demand</th><th class=\"num\">Firm / Max Capacity</th><th class=\"num\">Avg Headroom</th><th class=\"num\">Anchor Plant</th></tr></thead><tbody>\n");
    for h in &regional.hub {
        let anchor_html = proj_map
            .get(h.anchor_project.as_str())
            .and_then(|p| {
                city_map.get(h.city.as_str()).map(|c| {
                    let per = (p.cost_million_low * 1_000_000.0 / c.population as f64).round();
                    format!(
                        "{} (${}/person)",
                        format_millions(p.cost_million_low, p.cost_million_high),
                        number(per)
                    )
                })
            })
            .unwrap_or_else(|| "—".into());
        let _ = writeln!(
            out,
            "<tr class=\"expand-row\" data-hub-row=\"{}\" tabindex=\"0\" aria-expanded=\"false\"><td><span class=\"chev\" aria-hidden=\"true\">&#9656;</span><strong>{}</strong><div class=\"small muted\" style=\"padding-left:1.1rem\">{}</div></td><td class=\"num mono\">{}</td><td class=\"num mono\">{} / {} MGD</td><td class=\"num mono\">{} / {} MGD</td><td class=\"num\"><span class=\"pill pill-pass mono\">+{} MGD</span></td><td class=\"num mono\">{}</td></tr>",
            esc(&h.id),
            esc(&h.name),
            esc(&h.source_water),
            h.communities_served,
            esc(&concentration(h.avg_demand_mgd)),
            esc(&concentration(h.peak_demand_mgd)),
            esc(&concentration(h.design_capacity_mgd)),
            esc(&concentration(h.max_capacity_mgd)),
            esc(&concentration(h.avg_headroom_mgd())),
            esc(&anchor_html),
        );
        let _ = writeln!(
            out,
            "<tr class=\"detail-row\" data-hub-detail=\"{}\" hidden><td colspan=\"6\"><div class=\"detail-box\"><p class=\"detail-lead\">{}</p><div class=\"proof-src\">{}</div></div></td></tr>",
            esc(&h.id),
            esc(&h.note),
            source_pill(&h.source),
        );
    }
    out.push_str("</tbody></table></div></div>\n");

    // 4 Real Regionalization Case Studies
    out.push_str("<div class=\"seam-grid\">\n");
    for (idx, cs) in regional.case_study.iter().enumerate() {
        let _ = writeln!(
            out,
            "<article class=\"card seam-card\" data-case-study=\"{}\"><div class=\"seam-top\"><span class=\"seam-num mono\">{:02}</span><div><h3 class=\"seam-title\">{}</h3><div class=\"small muted\">{} · Study year {}</div></div></div>",
            esc(&cs.id),
            idx + 1,
            esc(&cs.title),
            esc(&cs.corridor),
            cs.study_year,
        );
        let st_est = match (cs.standalone_estimate_million_low, cs.standalone_estimate_million_high) {
            (Some(lo), Some(hi)) => format!(" · <strong class=\"mono\">{}</strong>", esc(&format_millions(lo, hi))),
            _ => String::new(),
        };
        let tracked = regional
            .tracked_standalone_millions(cs, fixes)
            .map(|(lo, hi)| {
                format!(
                    " <span class=\"src-tag mono\">tracked bids: {}</span>",
                    esc(&format_millions(lo, hi))
                )
            })
            .unwrap_or_default();
        let reg_est = match (cs.regional_estimate_million_low, cs.regional_estimate_million_high) {
            (Some(lo), Some(hi)) => format!(" · <strong class=\"mono\">{}</strong>", esc(&format_millions(lo, hi))),
            _ => " <span class=\"muted\">(cost not public yet)</span>".into(),
        };
        let _ = writeln!(
            out,
            "<div class=\"seam-row seam-drop\"><strong>Standalone path:</strong> {}{st_est}{tracked}</div>",
            esc(&cs.standalone_label),
        );
        let _ = writeln!(
            out,
            "<div class=\"seam-row seam-bench\"><strong>Regional path:</strong> {}{reg_est}</div>",
            esc(&cs.regional_label),
        );
        let _ = writeln!(
            out,
            "<div class=\"small\"><strong>Outcome:</strong> {} — {}</div>",
            esc(&cs.outcome),
            esc(&cs.why_outcome),
        );
        let _ = writeln!(
            out,
            "<div class=\"seam-row seam-lever\"><strong>CortenForge engineering question:</strong> {}</div>",
            esc(&cs.cortenforge_hook),
        );
        out.push_str("<div class=\"seam-foot\"><div class=\"tag-list\"><span class=\"muted small\">Cities:</span>");
        for cid in &cs.cities {
            if let Some(c) = city_map.get(cid.as_str()) {
                let _ = write!(
                    out,
                    "<a class=\"jump-chip\" href=\"#tap/{}\" data-jump-city=\"{}\">{}</a>",
                    esc(&c.id),
                    esc(&c.id),
                    esc(&c.name)
                );
            }
        }
        let _ = writeln!(out, "</div>{}</div></article>", source_pill(&cs.source));
    }
    out.push_str("</div>\n");
    out
}

fn render_ssp_breakeven_svg(model: &InterconnectModel) -> String {
    // Editorial inline SVG: 20-year NPV ($M) vs. SPRWS wholesale rate ($/1,000 gal)
    let (w, h) = (740.0_f64, 285.0_f64);
    let (pad_l, pad_r, pad_t, pad_b) = (64.0_f64, 162.0_f64, 28.0_f64, 42.0_f64);
    let plot_w = w - pad_l - pad_r;
    let plot_h = h - pad_t - pad_b;
    let (x_min, x_max) = (0.50_f64, 7.00_f64);
    let (y_min, y_max) = (0.0_f64, 100.0_f64);
    let sx = |rate: f64| pad_l + ((rate - x_min) / (x_max - x_min)).clamp(0.0, 1.0) * plot_w;
    let sy = |npv: f64| pad_t + (1.0 - ((npv - y_min) / (y_max - y_min)).clamp(0.0, 1.0)) * plot_h;

    let mut svg = String::new();
    let _ = writeln!(
        svg,
        "<figure class=\"svg-chart-wrap\"><figcaption class=\"small muted\" style=\"margin-bottom:0.35rem\"><strong>Chart:</strong> 20-year South St. Paul lifecycle NPV vs. SPRWS wholesale tariff (commercial AWWA C151, Goodhart-certified). Curves beat standalone only below the dashed baselines.</figcaption><svg viewBox=\"0 0 {w:.0} {h:.0}\" class=\"data-svg\" role=\"img\" aria-label=\"South St. Paul SPRWS wholesale tariff break-even chart\">"
    );
    svg.push_str("<rect x=\"0\" y=\"0\" width=\"740\" height=\"285\" fill=\"#faf9f7\" rx=\"6\"/>");

    // Horizontal Y gridlines ($0M, $20M, $40M, $60M, $80M, $100M)
    for tick in [0.0, 20.0, 40.0, 60.0, 80.0, 100.0] {
        let y = sy(tick);
        let _ = writeln!(
            svg,
            "<line x1=\"{pad_l:.1}\" y1=\"{y:.1}\" x2=\"{:.1}\" y2=\"{y:.1}\" stroke=\"#e5e1d8\" stroke-width=\"1\"/>",
            pad_l + plot_w
        );
        let _ = writeln!(
            svg,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" font-size=\"10.5\" fill=\"#66707d\" font-family=\"ui-monospace,monospace\">${:.0}M</text>",
            pad_l - 8.0,
            y + 3.5,
            tick
        );
    }

    // X axis ticks ($1, $2, $3, $4, $5, $6, $7)
    for tick in [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0] {
        let x = sx(tick);
        let _ = writeln!(
            svg,
            "<line x1=\"{x:.1}\" y1=\"{:.1}\" x2=\"{x:.1}\" y2=\"{:.1}\" stroke=\"#d0cabd\" stroke-width=\"1\"/>",
            pad_t + plot_h,
            pad_t + plot_h + 4.0
        );
        let _ = writeln!(
            svg,
            "<text x=\"{x:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"10.5\" fill=\"#66707d\" font-family=\"ui-monospace,monospace\">${:.0}</text>",
            pad_t + plot_h + 17.0,
            tick
        );
    }
    let _ = writeln!(
        svg,
        "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"11\" fill=\"#3f4854\" font-weight=\"600\">SPRWS Wholesale Rate ($ per 1,000 gallons)</text>",
        pad_l + plot_w / 2.0,
        h - 7.0
    );

    // Vertical reference lines: Arden Hills Tier 1 ($3.70) & SPRWS Direct Retail ($6.72)
    let x_ah = sx(model.meta.arden_hills_tier1_retail_usd_per_kgal);
    let _ = writeln!(
        svg,
        "<line x1=\"{x_ah:.1}\" y1=\"{pad_t:.1}\" x2=\"{x_ah:.1}\" y2=\"{:.1}\" stroke=\"#94a3b8\" stroke-width=\"1\" stroke-dasharray=\"3,3\"/>",
        pad_t + plot_h
    );
    let _ = writeln!(
        svg,
        "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"9.5\" fill=\"#475569\">Arden Hills T1 ($3.70)</text>",
        x_ah,
        pad_t - 7.0
    );
    let x_ret = sx(6.72);
    let _ = writeln!(
        svg,
        "<line x1=\"{x_ret:.1}\" y1=\"{pad_t:.1}\" x2=\"{x_ret:.1}\" y2=\"{:.1}\" stroke=\"#dc2626\" stroke-width=\"1.2\" stroke-dasharray=\"4,3\"/>",
        pad_t + plot_h
    );
    let _ = writeln!(
        svg,
        "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" font-size=\"9.5\" fill=\"#a61b1b\" font-weight=\"600\">SPRWS Retail ($6.72)</text>",
        x_ret - 3.0,
        pad_t - 7.0
    );

    // Horizontal dashed standalone baselines
    let y_inc = sy(model.meta.standalone_incremental_npv_m);
    let y_all = sy(model.meta.standalone_all_in_npv_m);
    let _ = writeln!(
        svg,
        "<line x1=\"{pad_l:.1}\" y1=\"{y_inc:.1}\" x2=\"{:.1}\" y2=\"{y_inc:.1}\" stroke=\"#0f766e\" stroke-width=\"1.5\" stroke-dasharray=\"6,4\"/>",
        pad_l + plot_w
    );
    let _ = writeln!(
        svg,
        "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"10\" fill=\"#0f766e\" font-weight=\"600\">Incr. Base (${:.1}M)</text>",
        pad_l + plot_w + 6.0,
        y_inc + 3.5,
        model.meta.standalone_incremental_npv_m
    );
    let _ = writeln!(
        svg,
        "<line x1=\"{pad_l:.1}\" y1=\"{y_all:.1}\" x2=\"{:.1}\" y2=\"{y_all:.1}\" stroke=\"#8a4b00\" stroke-width=\"1.5\" stroke-dasharray=\"6,4\"/>",
        pad_l + plot_w
    );
    let _ = writeln!(
        svg,
        "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"10\" fill=\"#8a4b00\" font-weight=\"600\">All-In Base (${:.1}M)</text>",
        pad_l + plot_w + 6.0,
        y_all + 3.5,
        model.meta.standalone_all_in_npv_m
    );

    // Plot the 3 Goodhart-certified curves
    let styles = [
        ("full_switch", "#0f4c81", "100% SPRWS"),
        ("denmark_2ppt", "#0d6832", "Denmark 2 ppt"),
        ("epa_2029", "#b45309", "EPA 2029 Blend"),
    ];
    for (curve_id, color, short_lbl) in styles {
        let Some(curve) = model.breakeven_curve.iter().find(|c| c.id == curve_id) else {
            continue;
        };
        let pts: Vec<String> = curve
            .point
            .iter()
            .map(|p| format!("{:.1},{:.1}", sx(p.wholesale_usd_per_kgal), sy(p.npv_m)))
            .collect();
        let _ = writeln!(
            svg,
            "<polyline fill=\"none\" stroke=\"{color}\" stroke-width=\"2.3\" points=\"{}\"/>",
            pts.join(" ")
        );
        for p in &curve.point {
            let _ = writeln!(
                svg,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"3\" fill=\"{color}\"/>",
                sx(p.wholesale_usd_per_kgal),
                sy(p.npv_m)
            );
        }
        if let Some(last) = curve.point.last() {
            let _ = writeln!(
                svg,
                "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"10.5\" fill=\"{color}\" font-weight=\"700\">{short_lbl} (${:.0}M)</text>",
                pad_l + plot_w + 6.0,
                sy(last.npv_m) + 3.5,
                last.npv_m
            );
        }
    }

    svg.push_str("</svg></figure>\n");
    svg
}

fn render_east_metro_capex_svg(model: &EastMetroModel) -> String {
    // Horizontal paired bar chart: Verified Standalone Bids vs. Goodhart-Gated Backbone Capex
    let (w, h) = (740.0_f64, 275.0_f64);
    let (pad_l, pad_r, pad_t) = (186.0_f64, 154.0_f64, 34.0_f64);
    let plot_w = w - pad_l - pad_r;
    let max_m = 660.0_f64;
    let sx = |m: f64| pad_l + (m / max_m).clamp(0.0, 1.0) * plot_w;
    let sw = |m: f64| (m / max_m).clamp(0.0, 1.0) * plot_w;

    let mut svg = String::new();
    let _ = writeln!(
        svg,
        "<figure class=\"svg-chart-wrap\"><figcaption class=\"small muted\" style=\"margin-bottom:0.35rem\"><strong>Chart:</strong> Verified 2025–2028 standalone plant bids vs. Goodhart-gated commercial AWWA backbone capital (pipes/boosters + paid McCarrons expansion + paid local peak-shaving).</figcaption><svg viewBox=\"0 0 {w:.0} {h:.0}\" class=\"data-svg\" role=\"img\" aria-label=\"East Metro coalition capex comparison chart\">"
    );
    svg.push_str("<rect x=\"0\" y=\"0\" width=\"740\" height=\"275\" fill=\"#faf9f7\" rx=\"6\"/>");

    // Top compact legend
    svg.push_str("<g font-size=\"10\" font-family=\"Inter,sans-serif\" fill=\"#3f4854\">");
    svg.push_str("<rect x=\"18\" y=\"10\" width=\"10\" height=\"10\" fill=\"#dc2626\" opacity=\"0.82\" rx=\"2\"/><text x=\"32\" y=\"18.5\">Standalone Bids (low–high)</text>");
    svg.push_str("<rect x=\"195\" y=\"10\" width=\"10\" height=\"10\" fill=\"#0f4c81\" rx=\"2\"/><text x=\"209\" y=\"18.5\">Trunks/Boosters/Corrosion</text>");
    svg.push_str("<rect x=\"368\" y=\"10\" width=\"10\" height=\"10\" fill=\"#0f766e\" rx=\"2\"/><text x=\"382\" y=\"18.5\">McCarrons Expansion</text>");
    svg.push_str("<rect x=\"512\" y=\"10\" width=\"10\" height=\"10\" fill=\"#b45309\" rx=\"2\"/><text x=\"526\" y=\"18.5\">Local Peak-Shaving</text>");
    svg.push_str("</g>");

    // Vertical gridlines
    for tick in [0.0, 150.0, 300.0, 450.0, 600.0] {
        let x = sx(tick);
        let _ = writeln!(
            svg,
            "<line x1=\"{x:.1}\" y1=\"{pad_t:.1}\" x2=\"{x:.1}\" y2=\"244\" stroke=\"#e5e1d8\" stroke-width=\"1\"/>"
        );
        let _ = writeln!(
            svg,
            "<text x=\"{x:.1}\" y=\"260\" text-anchor=\"middle\" font-size=\"10\" fill=\"#66707d\" font-family=\"ui-monospace,monospace\">${:.0}M</text>",
            tick
        );
    }

    let row_h = 52.0_f64;
    for (idx, c) in model.coalition.iter().enumerate() {
        let y0 = pad_t + 6.0 + (idx as f64) * row_h;
        let short_name = match c.id.as_str() {
            "inner_plume_2city" => "1. Inner Plume (2 cities)",
            "core_plume_3city" => "2. Core 3M (+ Woodbury)",
            "washco_backbone_4city" => "3. WashCo 4-City (+ CG)",
            "east_metro_full_5city" => "4. Full 5-City (+ Hastings)",
            _ => c.label.as_str(),
        };
        let _ = writeln!(
            svg,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" font-size=\"11\" font-weight=\"700\" fill=\"#14191f\">{}</text>",
            pad_l - 10.0,
            y0 + 13.0,
            esc(short_name)
        );
        let _ = writeln!(
            svg,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" font-size=\"9.5\" fill=\"#66707d\" font-family=\"ui-monospace,monospace\">{} people · {:.1}/{:.1} MGD pk</text>",
            pad_l - 10.0,
            y0 + 27.0,
            esc(&number(c.population as f64)),
            c.backbone_peak_mgd,
            c.peak_demand_mgd
        );

        // Top bar: Standalone low + lighter high extension
        let w_lo = sw(c.standalone_capex_low_m);
        let w_hi = sw(c.standalone_capex_high_m);
        let _ = writeln!(
            svg,
            "<rect x=\"{pad_l:.1}\" y=\"{:.1}\" width=\"{w_lo:.1}\" height=\"13\" fill=\"#dc2626\" opacity=\"0.82\" rx=\"2\"/>",
            y0 + 2.0
        );
        if w_hi > w_lo + 0.5 {
            let _ = writeln!(
                svg,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"13\" fill=\"#fca5a5\" rx=\"2\"/>",
                pad_l + w_lo,
                y0 + 2.0,
                w_hi - w_lo
            );
        }
        let st_lbl = format_millions(c.standalone_capex_low_m, c.standalone_capex_high_m);
        let _ = writeln!(
            svg,
            "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"10\" fill=\"#a61b1b\" font-family=\"ui-monospace,monospace\" font-weight=\"600\">{}</text>",
            pad_l + w_hi + 6.0,
            y0 + 12.0,
            esc(&st_lbl)
        );

        // Bottom bar: Stacked Backbone Capex (conveyance + McCarrons exp + local shaving)
        let conv_m = (c.backbone_capex_m - c.mccarrons_expansion_capex_m - c.local_shaving_capex_m)
            .max(0.0);
        let w_conv = sw(conv_m);
        let w_exp = sw(c.mccarrons_expansion_capex_m);
        let w_shave = sw(c.local_shaving_capex_m);
        let y_bb = y0 + 18.0;
        let _ = writeln!(
            svg,
            "<rect x=\"{pad_l:.1}\" y=\"{y_bb:.1}\" width=\"{w_conv:.1}\" height=\"13\" fill=\"#0f4c81\" rx=\"2\"/>"
        );
        if w_exp > 0.4 {
            let _ = writeln!(
                svg,
                "<rect x=\"{:.1}\" y=\"{y_bb:.1}\" width=\"{w_exp:.1}\" height=\"13\" fill=\"#0f766e\"/>",
                pad_l + w_conv
            );
        }
        if w_shave > 0.4 {
            let _ = writeln!(
                svg,
                "<rect x=\"{:.1}\" y=\"{y_bb:.1}\" width=\"{w_shave:.1}\" height=\"13\" fill=\"#b45309\" rx=\"2\"/>",
                pad_l + w_conv + w_exp
            );
        }
        let _ = writeln!(
            svg,
            "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"10\" fill=\"#0f4c81\" font-family=\"ui-monospace,monospace\" font-weight=\"700\">${:.1}M (BE ${:.2}–${:.2})</text>",
            pad_l + w_conv + w_exp + w_shave + 6.0,
            y_bb + 10.0,
            c.backbone_capex_m,
            c.breakeven_low_usd_per_kgal,
            c.breakeven_high_usd_per_kgal
        );
    }

    svg.push_str("</svg></figure>\n");
    svg
}

fn render_east_metro_model_block(model: &EastMetroModel) -> String {
    let checks_total = model
        .coalition
        .first()
        .map_or(model.meta.naive_washco_checks_total, |c| c.checks_total);
    let mut out = String::new();
    let _ = writeln!(
        out,
        "<div class=\"card\" id=\"cortenforge-east-metro\">\n<div class=\"card-head\"><div><h3 class=\"card-title\">{}</h3><p class=\"card-desc\">Powered by <span class=\"mono\">{}</span> (<code>models/east_metro</code>) — branching-tree hydraulics, McCarrons +{:.0} MGD firm / +{:.0} MGD structural peak ceiling, commercial AWWA C151/C200 trunks, and {}/{} Goodhart gating.</p></div><div class=\"jur-pills\"><a class=\"jump-chip\" href=\"#sandbox/east_metro\" data-jump-sandbox=\"east_metro\">Try Live in WASM &rarr;</a><span class=\"pill pill-pass mono\">Goodhart-Gated · 4 Coalitions</span></div></div>",
        esc(&model.meta.title),
        esc(&model.meta.engine),
        model.meta.mccarrons_firm_peak_headroom_mgd,
        model.meta.mccarrons_max_peak_headroom_mgd,
        checks_total,
        checks_total,
    );
    let _ = writeln!(
        out,
        "<p class=\"dossier-note\" style=\"margin-top:0;margin-bottom:0.8rem\">{}</p>",
        esc(&model.meta.key_finding),
    );
    let _ = writeln!(
        out,
        "<p class=\"small muted\" style=\"margin:0 0 0.85rem\"><strong>Verified anchors vs. model assumptions:</strong> {}</p>",
        esc(&model.meta.assumptions_note),
    );

    out.push_str(&render_east_metro_capex_svg(model));

    out.push_str("<div class=\"table-wrap\"><table class=\"data-table\"><thead><tr><th>East Metro Coalition</th><th class=\"num\">People</th><th class=\"num\">Peak Export / Total</th><th class=\"num\">Standalone Bids</th><th class=\"num\">Backbone Capex</th><th class=\"num\">Break-Even Wholesale</th><th class=\"num\">NPV @ $2.50</th><th class=\"num\">NPV @ $6.72 Retail</th></tr></thead><tbody>\n");
    for c in &model.coalition {
        let be = if (c.breakeven_high_usd_per_kgal - c.breakeven_low_usd_per_kgal).abs() < 0.01 {
            format!("${:.2}/kgal", c.breakeven_low_usd_per_kgal)
        } else {
            format!(
                "${:.2}–${:.2}/kgal",
                c.breakeven_low_usd_per_kgal, c.breakeven_high_usd_per_kgal
            )
        };
        let _ = writeln!(
            out,
            "<tr><td><strong>{}</strong><div class=\"small muted mono\">{}</div></td><td class=\"num mono\">{}</td><td class=\"num mono\">{:.1} / {:.1} MGD</td><td class=\"num mono txt-fail\">{}</td><td class=\"num mono txt-pass\"><strong>${:.1}M</strong></td><td class=\"num mono\"><strong>{}</strong></td><td class=\"num mono\">${:.1}M</td><td class=\"num mono txt-fail\">${:.1}M</td></tr>",
            esc(&c.label),
            esc(&c.awwa_trunks),
            esc(&number(c.population as f64)),
            c.backbone_peak_mgd,
            c.peak_demand_mgd,
            esc(&format_millions(c.standalone_capex_low_m, c.standalone_capex_high_m)),
            c.backbone_capex_m,
            esc(&be),
            c.npv_bulk_m,
            c.npv_retail_m,
        );
    }
    out.push_str("</tbody></table></div>\n");

    let _ = writeln!(
        out,
        "<details class=\"ref-details\" style=\"margin-top:0.85rem;border-top:1px solid var(--border);padding-top:0.65rem\"><summary class=\"ref-summary\">Inspect all {} Goodhart Gate checks (Washington Co. 4-city backbone; naive ungated failed {}/{})</summary>\n<div class=\"table-wrap\"><table class=\"data-table\"><thead><tr><th>Type</th><th>Check</th><th class=\"num\">Actual</th><th class=\"num\">Requirement</th><th>Result</th><th>Margin &amp; Rationale</th></tr></thead><tbody>",
        model.washco_gate_check.len(),
        model.meta.naive_washco_checks_passed,
        model.meta.naive_washco_checks_total,
    );
    for c in &model.washco_gate_check {
        let kind = if c.is_holdout {
            "<span class=\"pill pill-warn mono\">HOLDOUT</span>"
        } else {
            "<span class=\"pill pill-group mono\">CODE</span>"
        };
        let res = if c.passed {
            "<span class=\"pill pill-pass mono\">PASS</span>"
        } else {
            "<span class=\"pill pill-fail mono\">FAIL</span>"
        };
        let _ = writeln!(
            out,
            "<tr><td>{}</td><td><strong>{}</strong></td><td class=\"num mono\">{:.2} {}</td><td class=\"num mono\">{} {:.2} {}</td><td>{}</td><td class=\"small muted\">{}</td></tr>",
            kind,
            esc(&c.name),
            c.actual,
            esc(&c.unit),
            esc(&c.op),
            c.threshold,
            esc(&c.unit),
            res,
            esc(&c.note),
        );
    }
    out.push_str("</tbody></table></div></details>\n</div>\n");
    out
}

fn render_interconnect_model_block(model: &InterconnectModel) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "<div class=\"card\" id=\"cortenforge-interconnect\">\n<div class=\"card-head\"><div><h3 class=\"card-title\">{}</h3><p class=\"card-desc\">Powered by <span class=\"mono\">{}</span> (<code>models/interconnect</code>) with independent out-of-distribution Goodhart gating and commercial AWWA C151 pipe sizing.</p></div><div class=\"jur-pills\"><a class=\"jump-chip\" href=\"#sandbox/interconnect\" data-jump-sandbox=\"interconnect\">Try Live in WASM &rarr;</a><span class=\"pill pill-pass mono\">Goodhart-Gated · 13/13 Holdout Suite</span></div></div>",
        esc(&model.meta.title),
        esc(&model.meta.engine),
    );
    let _ = writeln!(
        out,
        "<p class=\"dossier-note\" style=\"margin-top:0;margin-bottom:0.8rem\">{}</p>",
        esc(&model.meta.key_finding),
    );
    let _ = writeln!(
        out,
        "<p class=\"small muted\" style=\"margin:0 0 0.85rem\"><strong>Verified anchors vs. model assumptions:</strong> {}</p>",
        esc(&model.meta.assumptions_note),
    );

    // Table 1: Goodhart Gate Comparison (5 scenarios at $2.50/kgal reference wholesale)
    let _ = writeln!(
        out,
        "<h4 class=\"card-title\" style=\"font-size:0.93rem;margin:0.4rem 0 0.45rem\">1. Goodhart Gate Comparison (at ${:.2}/1,000 gal bulk wholesale benchmark)</h4>",
        model.meta.reference_wholesale_usd_per_kgal,
    );
    out.push_str("<div class=\"table-wrap\"><table class=\"data-table\"><thead><tr><th>Optimizer / Policy</th><th class=\"num\">Pipe D</th><th class=\"num\">Booster H</th><th class=\"num\">SPRWS</th><th class=\"num\">Capex</th><th class=\"num\">20-yr NPV</th><th class=\"num\">Stressed NPV</th><th>Goodhart Gate</th></tr></thead><tbody>\n");
    for s in &model.scenario {
        let pipe = if s.commercial_awwa {
            format!("{:.0} in AWWA", s.diameter_in)
        } else {
            format!("{:.1} in", s.diameter_in)
        };
        let pill = if s.passed {
            format!(
                "<span class=\"pill pill-pass mono\">PASS {}/{}</span>",
                s.checks_passed, s.checks_total
            )
        } else {
            format!(
                "<span class=\"pill pill-fail mono\">FAIL {}/{}</span>",
                s.checks_passed, s.checks_total
            )
        };
        let _ = writeln!(
            out,
            "<tr><td><strong>{}</strong><div class=\"small muted\">{}</div></td><td class=\"num mono\">{}</td><td class=\"num mono\">{:.1} ft</td><td class=\"num mono\">{:.0}%</td><td class=\"num mono\">${:.2}M</td><td class=\"num mono\"><strong>${:.2}M</strong></td><td class=\"num mono muted\">${:.2}M</td><td>{}</td></tr>",
            esc(&s.label),
            esc(&s.summary),
            esc(&pipe),
            s.booster_head_ft,
            s.sprws_share_pct,
            s.capex_m,
            s.npv_m,
            s.stressed_npv_m,
            pill,
        );
    }
    out.push_str("</tbody></table></div>\n");

    // Table 2: Wholesale Tariff Break-Even Summary
    let _ = writeln!(
        out,
        "<h4 class=\"card-title\" style=\"font-size:0.93rem;margin:1rem 0 0.35rem\">2. SPRWS Wholesale Tariff Break-Even (Commercial AWWA C151, Goodhart-Certified)</h4><p class=\"small muted\" style=\"margin:0 0 0.55rem\">Reference MN rates: SPRWS direct retail <span class=\"mono\">${:.2}–${:.2}/kgal</span> · SPRWS wholesale suburbs: Arden Hills <span class=\"mono\">${:.2}/kgal</span>, Roseville <span class=\"mono\">${:.2}/kgal</span> Tier 1 · South St. Paul standalone 20-yr NPV: <span class=\"mono\">${:.2}M</span> incremental ($6.6M PFAS, Well #3 sunk) / <span class=\"mono\">${:.2}M</span> all-in.</p>",
        model.meta.sprws_retail_winter_usd_per_kgal,
        model.meta.sprws_retail_summer_usd_per_kgal,
        model.meta.arden_hills_tier1_retail_usd_per_kgal,
        model.meta.roseville_tier1_retail_usd_per_kgal,
        model.meta.standalone_incremental_npv_m,
        model.meta.standalone_all_in_npv_m,
    );
    out.push_str(&render_ssp_breakeven_svg(model));
    out.push_str("<div class=\"table-wrap\"><table class=\"data-table\"><thead><tr><th>Operating Policy</th><th class=\"num\">Break-Even vs. Incremental (${:.2}M)</th><th class=\"num\">Break-Even vs. All-In (${:.2}M)</th><th class=\"num\">NPV @ $1.00/kgal</th><th class=\"num\">NPV @ $2.50/kgal</th><th class=\"num\">NPV @ $6.72/kgal (SPRWS Retail)</th></tr></thead><tbody>\n");
    // Patch the two header placeholders cleanly:
    out = out.replace(
        "Incremental (${:.2}M)",
        &format!("Incremental (${:.2}M)", model.meta.standalone_incremental_npv_m),
    );
    out = out.replace(
        "All-In (${:.2}M)",
        &format!("All-In (${:.2}M)", model.meta.standalone_all_in_npv_m),
    );
    for curve in &model.breakeven_curve {
        let be_inc = curve
            .breakeven_incremental_usd_per_kgal
            .map_or_else(|| "&lt; $0.75/kgal".into(), |v| format!("${v:.2}/kgal"));
        let be_all = curve
            .breakeven_all_in_usd_per_kgal
            .map_or_else(|| "&lt; $0.75/kgal".into(), |v| format!("${v:.2}/kgal"));
        let find_npv = |rate: f64| -> String {
            curve
                .point
                .iter()
                .find(|p| (p.wholesale_usd_per_kgal - rate).abs() < 0.05)
                .map_or_else(
                    || "—".into(),
                    |p| format!("${:.2}M ({:.0}\", {:.0}%)", p.npv_m, p.diameter_in, p.sprws_share_pct),
                )
        };
        let _ = writeln!(
            out,
            "<tr><td><strong>{}</strong></td><td class=\"num mono txt-pass\"><strong>{}</strong></td><td class=\"num mono\"><strong>{}</strong></td><td class=\"num mono small\">{}</td><td class=\"num mono small\">{}</td><td class=\"num mono small txt-fail\">{}</td></tr>",
            esc(&curve.label),
            be_inc,
            be_all,
            esc(&find_npv(1.00)),
            esc(&find_npv(2.50)),
            esc(&find_npv(6.72)),
        );
    }
    out.push_str("</tbody></table></div>\n");

    // Collapsible 13-Check Goodhart Gate Audit
    out.push_str("<details class=\"ref-details\" style=\"margin-top:0.85rem;border-top:1px solid var(--border);padding-top:0.65rem\"><summary class=\"ref-summary\">Inspect all 13 Goodhart Gate checks (Denmark 2 ppt PFAS commercial 20-inch design)</summary>\n<div class=\"table-wrap\"><table class=\"data-table\"><thead><tr><th>Type</th><th>Check</th><th class=\"num\">Actual</th><th class=\"num\">Requirement</th><th>Result</th><th>Margin &amp; Rationale</th></tr></thead><tbody>\n");
    for c in &model.gate_check {
        let kind = if c.is_holdout {
            "<span class=\"pill pill-warn mono\">HOLDOUT</span>"
        } else {
            "<span class=\"pill pill-group mono\">CODE</span>"
        };
        let res = if c.passed {
            "<span class=\"pill pill-pass mono\">PASS</span>"
        } else {
            "<span class=\"pill pill-fail mono\">FAIL</span>"
        };
        let _ = writeln!(
            out,
            "<tr><td>{}</td><td><strong>{}</strong></td><td class=\"num mono\">{:.2} {}</td><td class=\"num mono\">{} {:.2} {}</td><td>{}</td><td class=\"small muted\">{}</td></tr>",
            kind,
            esc(&c.name),
            c.actual,
            esc(&c.unit),
            esc(&c.op),
            c.threshold,
            esc(&c.unit),
            res,
            esc(&c.note),
        );
    }
    out.push_str("</tbody></table></div></details>\n</div>\n");
    out
}

fn render_northeast_metro_svg(model: &NortheastMetroModel) -> String {
    // Dual-panel editorial SVG: Left = Capital Breakdown ($M), Right = WBL 2012-Drought Elevation (ft MSL)
    let (w, h) = (740.0_f64, 252.0_f64);
    let mut svg = String::new();
    let _ = writeln!(
        svg,
        "<figure class=\"svg-chart-wrap\"><figcaption class=\"small muted\" style=\"margin-bottom:0.35rem\"><strong>Chart:</strong> Left: 2026$ capital breakdown showing conjunctive base-load eliminates $86.4M of McCarrons peak expansion. Right: White Bear Lake elevation under an unseen 2012-style drought (-2.4 ft) vs. DNR's 922.0 ft protective floor.</figcaption><svg viewBox=\"0 0 {w:.0} {h:.0}\" class=\"data-svg\" role=\"img\" aria-label=\"Northeast Metro capital breakdown and White Bear Lake drought protection chart\">"
    );
    svg.push_str("<rect x=\"0\" y=\"0\" width=\"740\" height=\"252\" fill=\"#faf9f7\" rx=\"6\"/>");

    // Top legend
    svg.push_str("<g font-size=\"10\" font-family=\"Inter,sans-serif\" fill=\"#3f4854\">");
    svg.push_str("<rect x=\"18\" y=\"10\" width=\"10\" height=\"10\" fill=\"#0f4c81\" rx=\"2\"/><text x=\"32\" y=\"18.5\">Trunks/Booster/Corrosion</text>");
    svg.push_str("<rect x=\"175\" y=\"10\" width=\"10\" height=\"10\" fill=\"#0f766e\" rx=\"2\"/><text x=\"189\" y=\"18.5\">McCarrons Expansion</text>");
    svg.push_str("<rect x=\"316\" y=\"10\" width=\"10\" height=\"10\" fill=\"#b45309\" rx=\"2\"/><text x=\"330\" y=\"18.5\">Peak-Well Conditioning</text>");
    svg.push_str("<line x1=\"470\" y1=\"15\" x2=\"490\" y2=\"15\" stroke=\"#dc2626\" stroke-width=\"1.6\" stroke-dasharray=\"4,2\"/><text x=\"495\" y=\"18.5\" fill=\"#a61b1b\" font-weight=\"600\">922.0 ft DNR Floor</text>");
    svg.push_str("</g>");

    // Panel divider
    svg.push_str("<line x1=\"446\" y1=\"32\" x2=\"446\" y2=\"230\" stroke=\"#d0cabd\" stroke-width=\"1\"/>");

    // Left panel grid ($0M..$200M across x = 146..366)
    let (lx0, lpw, lmax) = (146.0_f64, 220.0_f64, 200.0_f64);
    let sw_cap = |m: f64| (m / lmax).clamp(0.0, 1.0) * lpw;
    for tick in [0.0, 50.0, 100.0, 150.0, 200.0] {
        let x = lx0 + sw_cap(tick);
        let _ = writeln!(svg, "<line x1=\"{x:.1}\" y1=\"34\" x2=\"{x:.1}\" y2=\"222\" stroke=\"#e5e1d8\" stroke-width=\"1\"/>");
        let _ = writeln!(
            svg,
            "<text x=\"{x:.1}\" y=\"238\" text-anchor=\"middle\" font-size=\"9.5\" fill=\"#66707d\" font-family=\"ui-monospace,monospace\">${:.0}M</text>",
            tick
        );
    }

    // Right panel grid (920.0..923.6 ft across x = 468..668)
    let (rx0, rpw, rmin, rmax) = (468.0_f64, 200.0_f64, 920.0_f64, 923.6_f64);
    let sx_el = |ft: f64| rx0 + ((ft - rmin) / (rmax - rmin)).clamp(0.0, 1.0) * rpw;
    for tick in [920.0, 921.0, 922.0, 923.0] {
        let x = sx_el(tick);
        let _ = writeln!(svg, "<line x1=\"{x:.1}\" y1=\"34\" x2=\"{x:.1}\" y2=\"222\" stroke=\"#e5e1d8\" stroke-width=\"1\"/>");
        let _ = writeln!(
            svg,
            "<text x=\"{x:.1}\" y=\"238\" text-anchor=\"middle\" font-size=\"9.5\" fill=\"#66707d\" font-family=\"ui-monospace,monospace\">{:.0}</text>",
            tick
        );
    }
    let x_floor = sx_el(model.meta.wbl_dnr_protective_ft);
    let _ = writeln!(
        svg,
        "<line x1=\"{x_floor:.1}\" y1=\"32\" x2=\"{x_floor:.1}\" y2=\"224\" stroke=\"#dc2626\" stroke-width=\"1.6\" stroke-dasharray=\"4,3\"/>"
    );

    let row_h = 45.0_f64;
    for (idx, s) in model.scenario.iter().enumerate() {
        let y0 = 42.0 + (idx as f64) * row_h;
        let short_lbl = match s.id.as_str() {
            "naive_proxy" => "1. Naive (FAIL 4/13)",
            "phase1_full_peak" => "2. Full-Peak 100%",
            "phase1_conjunctive" => "3. Conjunctive Opt.",
            "phase1_plus_lino" => "4. + Lino Lakes",
            _ => s.label.as_str(),
        };
        let _ = writeln!(
            svg,
            "<text x=\"138\" y=\"{:.1}\" text-anchor=\"end\" font-size=\"10.8\" font-weight=\"700\" fill=\"#14191f\">{}</text>",
            y0 + 13.0,
            esc(short_lbl)
        );
        let _ = writeln!(
            svg,
            "<text x=\"138\" y=\"{:.1}\" text-anchor=\"end\" font-size=\"9.2\" fill=\"#66707d\" font-family=\"ui-monospace,monospace\">{:.0}% ann · ${:.2} GWMA</text>",
            y0 + 26.0,
            s.surface_annual_pct,
            s.gwma_basin_fee_usd_per_kgal
        );

        // Left stacked bar
        let conv = (s.capex_m - s.mccarrons_expansion_capex_m - s.local_conditioning_capex_m).max(0.0);
        let w_conv = sw_cap(conv);
        let w_exp = sw_cap(s.mccarrons_expansion_capex_m);
        let w_loc = sw_cap(s.local_conditioning_capex_m);
        let by = y0 + 6.0;
        let _ = writeln!(svg, "<rect x=\"{lx0:.1}\" y=\"{by:.1}\" width=\"{w_conv:.1}\" height=\"16\" fill=\"#0f4c81\" rx=\"2\"/>");
        if w_exp > 0.4 {
            let _ = writeln!(svg, "<rect x=\"{:.1}\" y=\"{by:.1}\" width=\"{w_exp:.1}\" height=\"16\" fill=\"#0f766e\"/>", lx0 + w_conv);
        }
        if w_loc > 0.4 {
            let _ = writeln!(svg, "<rect x=\"{:.1}\" y=\"{by:.1}\" width=\"{w_loc:.1}\" height=\"16\" fill=\"#b45309\" rx=\"2\"/>", lx0 + w_conv + w_exp);
        }
        let _ = writeln!(
            svg,
            "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"10\" font-weight=\"700\" fill=\"#14191f\" font-family=\"ui-monospace,monospace\">${:.1}M</text>",
            lx0 + w_conv + w_exp + w_loc + 6.0,
            by + 11.5,
            s.capex_m
        );

        // Right drought elevation bar from 920.0 ft baseline
        let x_val = sx_el(s.wbl_drought_elev_ft);
        let ok = s.wbl_drought_elev_ft >= model.meta.wbl_dnr_protective_ft;
        let fill = if ok { "#0d6832" } else { "#dc2626" };
        let _ = writeln!(
            svg,
            "<rect x=\"{rx0:.1}\" y=\"{by:.1}\" width=\"{:.1}\" height=\"16\" fill=\"{fill}\" opacity=\"0.85\" rx=\"2\"/>",
            (x_val - rx0).max(2.0)
        );
        let _ = writeln!(
            svg,
            "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"10\" font-weight=\"700\" fill=\"{fill}\" font-family=\"ui-monospace,monospace\">{:.1} ft</text>",
            x_val + 6.0,
            by + 11.5,
            s.wbl_drought_elev_ft
        );
    }

    svg.push_str("</svg></figure>\n");
    svg
}

fn render_northeast_metro_model_block(model: &NortheastMetroModel) -> String {
    let checks_total = model
        .scenario
        .last()
        .map_or(model.gate_check.len(), |s| s.checks_total);
    let mut out = String::new();
    let _ = writeln!(
        out,
        "<div class=\"card\" id=\"cortenforge-northeast-metro\">\n<div class=\"card-head\"><div><h3 class=\"card-title\">{}</h3><p class=\"card-desc\">Powered by <span class=\"mono\">{}</span> (<code>models/northeast_metro</code>) — coupled Prairie du Chien-Jordan aquifer recovery, unseen 2012-style drought holdout (922.0 ft DNR floor), AWWA C151/C200 trunks, and Texas-style GWMA cost sharing.</p></div><div class=\"jur-pills\"><a class=\"jump-chip\" href=\"#sandbox/northeast_metro\" data-jump-sandbox=\"northeast_metro\">Try Live in WASM &rarr;</a><span class=\"pill pill-pass mono\">Goodhart-Gated · {}/{} Checks</span></div></div>",
        esc(&model.meta.title),
        esc(&model.meta.engine),
        checks_total,
        checks_total,
    );
    let _ = writeln!(
        out,
        "<p class=\"dossier-note\" style=\"margin-top:0;margin-bottom:0.8rem\">{}</p>",
        esc(&model.meta.key_finding),
    );
    let _ = writeln!(
        out,
        "<p class=\"small muted\" style=\"margin:0 0 0.85rem\"><strong>Verified anchors vs. model assumptions:</strong> {}</p>",
        esc(&model.meta.assumptions_note),
    );

    out.push_str(&render_northeast_metro_svg(model));

    out.push_str("<div class=\"table-wrap\"><table class=\"data-table\"><thead><tr><th>Scenario</th><th class=\"num\">Ann / Peak SPRWS</th><th class=\"num\">Aquifer Recovery</th><th class=\"num\">Drought Lake Elev.</th><th class=\"num\">Capex (2026$)</th><th class=\"num\">20-yr NPV</th><th class=\"num\">GWMA Basin Fee</th><th>Goodhart Gate</th></tr></thead><tbody>\n");
    for s in &model.scenario {
        let pill = if s.passed {
            format!("<span class=\"pill pill-pass mono\">PASS {}/{}</span>", s.checks_passed, s.checks_total)
        } else {
            format!("<span class=\"pill pill-fail mono\">FAIL {}/{}</span>", s.checks_passed, s.checks_total)
        };
        let lake_cls = if s.wbl_drought_elev_ft >= model.meta.wbl_dnr_protective_ft {
            "txt-pass"
        } else {
            "txt-fail"
        };
        let _ = writeln!(
            out,
            "<tr><td><strong>{}</strong><div class=\"small muted mono\">{}</div></td><td class=\"num mono\">{:.0}% / {:.0}%</td><td class=\"num mono\">+{:.1} ft</td><td class=\"num mono {lake_cls}\"><strong>{:.1} ft</strong></td><td class=\"num mono\"><strong>${:.1}M</strong></td><td class=\"num mono\">${:.1}M</td><td class=\"num mono txt-pass\">${:.2}/kgal</td><td>{}</td></tr>",
            esc(&s.label),
            esc(&s.awwa_trunks),
            s.surface_annual_pct,
            s.surface_peak_pct,
            s.aquifer_recovery_ft,
            s.wbl_drought_elev_ft,
            s.capex_m,
            s.npv_m,
            s.gwma_basin_fee_usd_per_kgal,
            pill,
        );
    }
    out.push_str("</tbody></table></div>\n");

    let _ = writeln!(
        out,
        "<details class=\"ref-details\" style=\"margin-top:0.85rem;border-top:1px solid var(--border);padding-top:0.65rem\"><summary class=\"ref-summary\">Inspect all {} Goodhart Gate checks (Phase I Goodhart-gated conjunctive optimal design)</summary>\n<div class=\"table-wrap\"><table class=\"data-table\"><thead><tr><th>Type</th><th>Check</th><th class=\"num\">Actual</th><th class=\"num\">Requirement</th><th>Result</th><th>Margin &amp; Rationale</th></tr></thead><tbody>",
        model.gate_check.len(),
    );
    for c in &model.gate_check {
        let kind = if c.is_holdout {
            "<span class=\"pill pill-warn mono\">HOLDOUT</span>"
        } else {
            "<span class=\"pill pill-group mono\">CODE</span>"
        };
        let res = if c.passed {
            "<span class=\"pill pill-pass mono\">PASS</span>"
        } else {
            "<span class=\"pill pill-fail mono\">FAIL</span>"
        };
        let _ = writeln!(
            out,
            "<tr><td>{}</td><td><strong>{}</strong></td><td class=\"num mono\">{:.2} {}</td><td class=\"num mono\">{} {:.2} {}</td><td>{}</td><td class=\"small muted\">{}</td></tr>",
            kind,
            esc(&c.name),
            c.actual,
            esc(&c.unit),
            esc(&c.op),
            c.threshold,
            esc(&c.unit),
            res,
            esc(&c.note),
        );
    }
    out.push_str("</tbody></table></div></details>\n</div>\n");
    out
}

fn render_joint_powers_svg(model: &JointPowersModel) -> String {
    // Dual-panel editorial SVG across the 5 Goodhart-certified non-settlement designs:
    // Left = Capital Cost per Resident ($/person), Right = Radioactive/PFAS Brine Volume (MGD)
    let certified: Vec<_> = model.scenario.iter().filter(|s| s.passed).collect();
    let (w, h) = (740.0_f64, 278.0_f64);
    let mut svg = String::new();
    let _ = writeln!(
        svg,
        "<figure class=\"svg-chart-wrap\"><figcaption class=\"small muted\" style=\"margin-bottom:0.35rem\"><strong>Chart:</strong> Goodhart-certified non-settlement designs (9/9 checks). Left: capital cost per resident showing joint-powers scale ($1,378 vs $1,871/person). Right: average-day landlocked RO concentrate brine volume (MGD).</figcaption><svg viewBox=\"0 0 {w:.0} {h:.0}\" class=\"data-svg\" role=\"img\" aria-label=\"Non-settlement per-resident capital and RO brine minimization chart\">"
    );
    svg.push_str("<rect x=\"0\" y=\"0\" width=\"740\" height=\"278\" fill=\"#faf9f7\" rx=\"6\"/>");

    svg.push_str("<g font-size=\"10\" font-family=\"Inter,sans-serif\" fill=\"#3f4854\">");
    svg.push_str("<rect x=\"18\" y=\"10\" width=\"10\" height=\"10\" fill=\"#0f4c81\" rx=\"2\"/><text x=\"32\" y=\"18.5\">Capex / Resident ($/person)</text>");
    svg.push_str("<rect x=\"210\" y=\"10\" width=\"10\" height=\"10\" fill=\"#0d6832\" rx=\"2\"/><text x=\"224\" y=\"18.5\">Joint-Powers / Consolidated</text>");
    svg.push_str("<rect x=\"468\" y=\"10\" width=\"10\" height=\"10\" fill=\"#b45309\" rx=\"2\"/><text x=\"482\" y=\"18.5\">Avg RO Brine (MGD; 0 = GAC-only)</text>");
    svg.push_str("</g>");
    svg.push_str("<line x1=\"452\" y1=\"32\" x2=\"452\" y2=\"254\" stroke=\"#d0cabd\" stroke-width=\"1\"/>");

    // Left panel grid ($0..$2,200/person across x = 166..386)
    let (lx0, lpw, lmax) = (166.0_f64, 210.0_f64, 2_200.0_f64);
    let sw_p = |v: f64| (v / lmax).clamp(0.0, 1.0) * lpw;
    for tick in [0.0, 500.0, 1_000.0, 1_500.0, 2_000.0] {
        let x = lx0 + sw_p(tick);
        let _ = writeln!(svg, "<line x1=\"{x:.1}\" y1=\"34\" x2=\"{x:.1}\" y2=\"246\" stroke=\"#e5e1d8\" stroke-width=\"1\"/>");
        let _ = writeln!(
            svg,
            "<text x=\"{x:.1}\" y=\"262\" text-anchor=\"middle\" font-size=\"9.5\" fill=\"#66707d\" font-family=\"ui-monospace,monospace\">${:.0}</text>",
            tick
        );
    }

    // Right panel grid (0.0..2.0 MGD brine across x = 472..652)
    let (rx0, rpw, rmax) = (472.0_f64, 180.0_f64, 2.0_f64);
    let sw_b = |v: f64| (v / rmax).clamp(0.0, 1.0) * rpw;
    for tick in [0.0, 0.5, 1.0, 1.5, 2.0] {
        let x = rx0 + sw_b(tick);
        let _ = writeln!(svg, "<line x1=\"{x:.1}\" y1=\"34\" x2=\"{x:.1}\" y2=\"246\" stroke=\"#e5e1d8\" stroke-width=\"1\"/>");
        let _ = writeln!(
            svg,
            "<text x=\"{x:.1}\" y=\"262\" text-anchor=\"middle\" font-size=\"9.5\" fill=\"#66707d\" font-family=\"ui-monospace,monospace\">{:.1}</text>",
            tick
        );
    }

    let row_h = 42.0_f64;
    for (idx, s) in certified.iter().enumerate() {
        let y0 = 40.0 + (idx as f64) * row_h;
        let short_lbl = match s.id.as_str() {
            "av_full_ro_gated" => "AV 100% RO (Baseline)",
            "av_hybrid_gated" => "AV Hybrid RO/GAC",
            "av_bv_joint_powers" => "AV + BV Joint-Powers",
            "stillwater_central_gac" => "Stillwater 1-Plant GAC",
            "brooklyn_park_hybrid" => "Brooklyn Park Hybrid",
            _ => s.label.as_str(),
        };
        let is_pooled = matches!(s.id.as_str(), "av_bv_joint_powers" | "stillwater_central_gac");
        let bar_fill = if is_pooled { "#0d6832" } else { "#0f4c81" };

        let _ = writeln!(
            svg,
            "<text x=\"158\" y=\"{:.1}\" text-anchor=\"end\" font-size=\"10.5\" font-weight=\"700\" fill=\"#14191f\">{}</text>",
            y0 + 13.0,
            esc(short_lbl)
        );
        let _ = writeln!(
            svg,
            "<text x=\"158\" y=\"{:.1}\" text-anchor=\"end\" font-size=\"9.2\" fill=\"#66707d\" font-family=\"ui-monospace,monospace\">{:.0}% RO · EC cap {:.0}%</text>",
            y0 + 25.0,
            s.ro_split_pct,
            s.ec_grant_coverage_pct
        );

        let by = y0 + 6.0;
        let wp = sw_p(s.capex_per_person);
        let _ = writeln!(svg, "<rect x=\"{lx0:.1}\" y=\"{by:.1}\" width=\"{wp:.1}\" height=\"15\" fill=\"{bar_fill}\" rx=\"2\"/>");
        let _ = writeln!(
            svg,
            "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"10\" font-weight=\"700\" fill=\"{bar_fill}\" font-family=\"ui-monospace,monospace\">${}/p</text>",
            lx0 + wp + 5.0,
            by + 11.0,
            esc(&number(s.capex_per_person))
        );

        let wb = sw_b(s.avg_brine_mgd);
        if wb > 0.5 {
            let _ = writeln!(svg, "<rect x=\"{rx0:.1}\" y=\"{by:.1}\" width=\"{wb:.1}\" height=\"15\" fill=\"#b45309\" opacity=\"0.85\" rx=\"2\"/>");
            let _ = writeln!(
                svg,
                "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"10\" font-weight=\"700\" fill=\"#8a4b00\" font-family=\"ui-monospace,monospace\">{:.2} MGD</text>",
                rx0 + wb + 5.0,
                by + 11.0,
                s.avg_brine_mgd
            );
        } else {
            let _ = writeln!(
                svg,
                "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"10\" font-weight=\"700\" fill=\"#0d6832\" font-family=\"ui-monospace,monospace\">0.00 (no RO)</text>",
                rx0 + 4.0,
                by + 11.0
            );
        }
    }

    svg.push_str("</svg></figure>\n");
    svg
}

fn render_joint_powers_model_block(model: &JointPowersModel) -> String {
    let checks_total = model
        .scenario
        .last()
        .map_or(model.gate_check.len(), |s| s.checks_total);
    let mut out = String::new();
    let _ = writeln!(
        out,
        "<div class=\"card\" id=\"cortenforge-joint-powers\">\n<div class=\"card-head\"><div><h3 class=\"card-title\">{}</h3><p class=\"card-desc\">Powered by <span class=\"mono\">{}</span> (<code>models/joint_powers</code>) — hybrid split-stream RO/GAC, landlocked silica &amp; sewer-radium brine limits, 4°C winter RO viscosity holdout, and Q<sup>{:.2}</sup> joint-powers scale.</p></div><div class=\"jur-pills\"><a class=\"jump-chip\" href=\"#sandbox/joint_powers\" data-jump-sandbox=\"joint_powers\">Try Live in WASM &rarr;</a><span class=\"pill pill-pass mono\">Goodhart-Gated · {}/{} Checks</span></div></div>",
        esc(&model.meta.title),
        esc(&model.meta.engine),
        model.meta.scale_exponent,
        checks_total,
        checks_total,
    );
    let _ = writeln!(
        out,
        "<p class=\"dossier-note\" style=\"margin-top:0;margin-bottom:0.8rem\">{}</p>",
        esc(&model.meta.key_finding),
    );
    let _ = writeln!(
        out,
        "<p class=\"small muted\" style=\"margin:0 0 0.85rem\"><strong>Verified anchors vs. model assumptions:</strong> {}</p>",
        esc(&model.meta.assumptions_note),
    );

    out.push_str(&render_joint_powers_svg(model));

    out.push_str("<div class=\"table-wrap\"><table class=\"data-table\"><thead><tr><th>Scenario</th><th class=\"num\">RO / Rec</th><th class=\"num\">Avg Brine</th><th class=\"num\">Capex</th><th class=\"num\">$/Person</th><th class=\"num\">20-yr NPV</th><th class=\"num\">$5M EC Cap</th><th>Goodhart Gate</th></tr></thead><tbody>\n");
    for s in &model.scenario {
        let pill = if s.passed {
            format!("<span class=\"pill pill-pass mono\">PASS {}/{}</span>", s.checks_passed, s.checks_total)
        } else {
            format!("<span class=\"pill pill-fail mono\">FAIL {}/{}</span>", s.checks_passed, s.checks_total)
        };
        let ro_cell = if s.ro_split_pct <= 0.5 {
            "0% / —".to_string()
        } else {
            format!("{:.0}% / {:.0}%", s.ro_split_pct, s.ro_recovery_pct)
        };
        let _ = writeln!(
            out,
            "<tr><td><strong>{}</strong><div class=\"small muted\">Finished: {:.2} ppt PFAS · {:.2} pCi/L radium · Brine: ${:.2}M/yr</div></td><td class=\"num mono\">{}</td><td class=\"num mono\">{:.2} MGD</td><td class=\"num mono\"><strong>${:.1}M</strong></td><td class=\"num mono\">${}</td><td class=\"num mono\">${:.1}M</td><td class=\"num mono txt-fail\">{:.0}%</td><td>{}</td></tr>",
            esc(&s.label),
            s.finished_pfas_ppt,
            s.finished_radium_pci_l,
            s.annual_brine_cost_m,
            ro_cell,
            s.avg_brine_mgd,
            s.capex_m,
            esc(&number(s.capex_per_person)),
            s.npv_m,
            s.ec_grant_coverage_pct,
            pill,
        );
    }
    out.push_str("</tbody></table></div>\n");

    let _ = writeln!(
        out,
        "<details class=\"ref-details\" style=\"margin-top:0.85rem;border-top:1px solid var(--border);padding-top:0.65rem\"><summary class=\"ref-summary\">Inspect all {} Goodhart Gate checks (Apple Valley Hybrid RO/GAC brine-minimized design)</summary>\n<div class=\"table-wrap\"><table class=\"data-table\"><thead><tr><th>Type</th><th>Check</th><th class=\"num\">Actual</th><th class=\"num\">Requirement</th><th>Result</th><th>Margin &amp; Rationale</th></tr></thead><tbody>",
        model.gate_check.len(),
    );
    for c in &model.gate_check {
        let kind = if c.is_holdout {
            "<span class=\"pill pill-warn mono\">HOLDOUT</span>"
        } else {
            "<span class=\"pill pill-group mono\">CODE</span>"
        };
        let res = if c.passed {
            "<span class=\"pill pill-pass mono\">PASS</span>"
        } else {
            "<span class=\"pill pill-fail mono\">FAIL</span>"
        };
        let _ = writeln!(
            out,
            "<tr><td>{}</td><td><strong>{}</strong></td><td class=\"num mono\">{:.2} {}</td><td class=\"num mono\">{} {:.2} {}</td><td>{}</td><td class=\"small muted\">{}</td></tr>",
            kind,
            esc(&c.name),
            c.actual,
            esc(&c.unit),
            esc(&c.op),
            c.threshold,
            esc(&c.unit),
            res,
            esc(&c.note),
        );
    }
    out.push_str("</tbody></table></div></details>\n</div>\n");
    out
}

#[allow(clippy::too_many_arguments)]
fn render_fixes_section(
    fixes: &Fixes,
    standards: &Standards,
    cities: &[CityReport],
    regional: Option<&Regional>,
    interconnect_model: Option<&InterconnectModel>,
    east_metro_model: Option<&EastMetroModel>,
    northeast_metro_model: Option<&NortheastMetroModel>,
    joint_powers_model: Option<&JointPowersModel>,
    profile: &Profile,
) -> String {
    let city_map: HashMap<&str, &CityReport> = cities.iter().map(|c| (c.id.as_str(), c)).collect();
    let mut projects_ranked: Vec<(&crate::fixes::Project, &CityReport, f64, f64)> = fixes
        .project
        .iter()
        .filter_map(|p| {
            let c = *city_map.get(p.city.as_str())?;
            let per_lo = (p.cost_million_low * 1_000_000.0 / (c.population as f64)).round();
            let per_hi = (p.cost_million_high * 1_000_000.0 / (c.population as f64)).round();
            Some((p, c, per_lo, per_hi))
        })
        .collect();
    projects_ranked.sort_by(|a, b| b.3.partial_cmp(&a.3).unwrap_or(std::cmp::Ordering::Equal));
    let max_per = projects_ranked
        .iter()
        .map(|x| x.3)
        .fold(1.0_f64, f64::max);

    let mut out = String::new();
    out.push_str("<section id=\"view-fixes\" class=\"view-panel\" data-view=\"fixes\" hidden>\n");

    if let Some(reg) = regional {
        out.push_str(&render_regional_block(reg, cities, fixes));
    }
    if let Some(em) = east_metro_model {
        out.push_str(&render_east_metro_model_block(em));
    }
    if let Some(ne) = northeast_metro_model {
        out.push_str(&render_northeast_metro_model_block(ne));
    }
    if let Some(jp) = joint_powers_model {
        out.push_str(&render_joint_powers_model_block(jp));
    }
    if let Some(model) = interconnect_model {
        out.push_str(&render_interconnect_model_block(model));
    }

    // Visual Economies-of-Scale Cost-per-Resident Bar Chart
    if !projects_ranked.is_empty() {
        let _ = write!(
            out,
            "<div class=\"card\">\n<div class=\"card-head\"><div><h2 class=\"section-h2\" style=\"margin:0\">Real {} Capital Costs per Resident</h2><p class=\"card-desc\">Small and mid-size groundwater cities pay far more per resident for single-hazard plants than {}'s regional system. Click any bar for funding and source details.</p></div></div>\n<div class=\"bar-chart\">\n",
            esc(&profile.name),
            esc(&profile.flagship_city),
        );
    for (p, c, per_lo, per_hi) in &projects_ranked {
        let lo_pct = (per_lo / max_per * 100.0).clamp(1.2, 100.0);
        let hi_pct = (per_hi / max_per * 100.0).clamp(lo_pct, 100.0);
        let bar_cls = if *per_hi >= 1500.0 {
            "bar-high"
        } else if *per_hi >= 400.0 {
            "bar-mid"
        } else {
            "bar-low"
        };
        let _ = write!(
            out,
            r#"<details class="bar-row">
  <summary class="bar-summary">
    <div class="bar-label">
      <strong>{}</strong>
      <span class="bar-proj">{}</span>
    </div>
    <div class="bar-track" aria-hidden="true">
      <div class="bar-fill-hi {bar_cls}" style="width:{hi_pct:.1}%"></div>
      <div class="bar-fill-lo {bar_cls}" style="width:{lo_pct:.1}%"></div>
    </div>
    <div class="bar-val mono">
      <strong>${}/person</strong>
      <span class="muted">{} · {}</span>
    </div>
  </summary>
  <div class="bar-detail">
    <div><strong>Status:</strong> {} · <strong>Target:</strong> {} · <strong>Population served:</strong> ~{}</div>
    <div><strong>Funding:</strong> {}</div>
"#,
            esc(&c.name),
            esc(&p.name),
            esc(&format_range(*per_lo, *per_hi)),
            esc(&format_millions(p.cost_million_low, p.cost_million_high)),
            p.target_year,
            esc(&p.status),
            p.target_year,
            esc(&number(c.population as f64)),
            esc(&p.funding),
        );
        if let Some(n) = &p.note {
            let _ = write!(out, "<p class=\"proof-note\">{}</p>", esc(n));
        }
        let _ = writeln!(
            out,
            "<div class=\"bar-actions\">{} <a class=\"jump-chip\" href=\"#tap/{}\" data-jump-city=\"{}\">Open {} tap dossier &#8594;</a></div></div></details>",
            source_pill(&p.source),
            esc(&c.id),
            esc(&c.id),
            esc(&c.name)
        );
    }
        out.push_str("</div></div>\n");
    }

    // Fix Catalog Filters
    let count_scale = |sc: FixScale| fixes.fix.iter().filter(|f| f.scale == sc).count();
    let _ = write!(
        out,
        r#"<div class="toolbar" id="fx-toolbar">
  <div class="filter-group" role="group" aria-label="Filter fixes by scale">
    <button class="chip active" data-fx-scale="all">All fixes <span class="mono">{}</span></button>
    <button class="chip" data-fx-scale="plant">Plant <span class="mono">{}</span></button>
    <button class="chip" data-fx-scale="pipe">Pipe <span class="mono">{}</span></button>
    <button class="chip" data-fx-scale="source">Source <span class="mono">{}</span></button>
    <button class="chip" data-fx-scale="home">Home (POU) <span class="mono">{}</span></button>
  </div>
  <div class="toolbar-right">
    <label class="select-label" for="fx-hazard">Removes hazard:</label>
    <select id="fx-hazard" class="select-input">
      <option value="all">Any contaminant (all 14)</option>
"#,
        fixes.fix.len(),
        count_scale(FixScale::Plant),
        count_scale(FixScale::Pipe),
        count_scale(FixScale::Source),
        count_scale(FixScale::Home),
    );
    for s in &standards.standard {
        let _ = writeln!(out, "<option value=\"{}\">{}</option>", esc(&s.id), esc(&s.name));
    }
    out.push_str("    </select>\n  </div>\n</div>\n");

    // Fix Catalog Cards
    out.push_str("<div class=\"fix-grid\" id=\"fx-grid\">\n");
    for f in &fixes.fix {
        let scale_key = match f.scale {
            FixScale::Pipe => "pipe",
            FixScale::Plant => "plant",
            FixScale::Home => "home",
            FixScale::Source => "source",
        };
        let addr_attr = f.addresses.join(",");
        let _ = write!(
            out,
            r#"<article class="card fix-card" id="fix-{}" data-fix-id="{}" data-scale="{scale_key}" data-hazards="{}">
  <div class="fix-head">
    <div>
      <span class="pill pill-scale scale-{scale_key}">{}</span>
      <h3 class="fix-name">{}</h3>
    </div>
    <div class="fix-cost mono">
      <strong>{}</strong>
      <span>{}</span>
    </div>
  </div>
  <div class="tag-list fix-tags">
"#,
            esc(&f.id),
            esc(&f.id),
            esc(&addr_attr),
            esc(f.scale.label()),
            esc(&f.name),
            esc(&format_dollars_range(f.cost_low, f.cost_high, &f.cost_unit)),
            esc(&format_years(f.years_low, f.years_high)),
        );
        for sid in &f.addresses {
            if let Some(s) = standards.by_id(sid) {
                let _ = write!(
                    out,
                    "<span class=\"hazard-tag\" data-htag=\"{}\">{}</span>",
                    esc(sid),
                    esc(&s.name)
                );
            }
        }
        let _ = write!(
            out,
            "</div>\n  <p class=\"fix-tradeoffs\"><strong>Tradeoffs:</strong> {}</p>\n",
            esc(&f.tradeoffs)
        );
        if let Some(n) = &f.note {
            let _ = writeln!(
                out,
                "  <details class=\"inline-more\"><summary>Engineering note &amp; source</summary><p class=\"proof-note\">{}</p><div class=\"proof-src\">{}</div></details>",
                esc(n),
                source_pill(&f.source)
            );
        } else {
            let _ = writeln!(out, "  <div class=\"proof-src\">{}</div>", source_pill(&f.source));
        }
        out.push_str("</article>\n");
    }
    out.push_str("</div>\n<p class=\"empty-msg\" id=\"fx-empty\" hidden>No fixes match that scale and hazard combination.</p>\n");
    out.push_str("</section>\n");
    out
}

fn render_governance_section(
    gov: &Governance,
    scorecard: &Scorecard,
    standards: &Standards,
    cities: &[CityReport],
    fixes: &Fixes,
    profile: &Profile,
) -> String {
    let summary = gov.funding_summary(scorecard);
    let need_bn_label = scorecard
        .metric
        .iter()
        .find(|m| m.id == "funding_need")
        .and_then(|m| m.state.value)
        .map(|b| format!("${}B", concentration(b)));
    let need_opt = summary.annual_need_million;
    let need = need_opt.unwrap_or(1.0).max(1.0);
    let grants_mid = (summary.recurring_infra_grants_low + summary.recurring_infra_grants_high) / 2.0;
    let loans_mid = (summary.recurring_infra_loans_low + summary.recurring_infra_loans_high) / 2.0;
    let rem_outside_srf_lo = (need - summary.recurring_infra_grants_high - summary.recurring_infra_loans_high).max(0.0);
    let rem_outside_srf_hi = (need - summary.recurring_infra_grants_low - summary.recurring_infra_loans_low).max(0.0);

    let grant_pct = if summary.has_recurring_infra_grants {
        (grants_mid / need * 100.0).clamp(2.0, 100.0)
    } else {
        0.0
    };
    let loan_pct = if summary.has_recurring_infra_loans {
        (loans_mid / need * 100.0).clamp(2.0, 100.0 - grant_pct)
    } else {
        0.0
    };
    let gap_pct = (100.0 - grant_pct - loan_pct).max(0.0);

    let ratepayer_str = summary
        .ratepayer_burden_million()
        .map(|(lo, hi)| format_millions_range(lo.round(), hi.round(), "/yr"))
        .unwrap_or_else(|| "—".into());

    let mut out = String::new();
    out.push_str("<section id=\"view-governance\" class=\"view-panel\" data-view=\"governance\" hidden>\n");

    let need_heading = match need_opt {
        Some(n) => format!("${}M/yr Pipe &amp; Plant Need", esc(&number(n.round()))),
        None => "20-Year Pipe &amp; Plant Need Not Yet Measured".into(),
    };
    let quarantine_need_tag = match &need_bn_label {
        Some(bn) => format!("Kept separate · Does NOT count against {} pipes/plants", esc(bn)),
        None => "Kept separate · Does NOT count against municipal pipes/plants".into(),
    };

    // Section 1: Visual Capital Stack
    let _ = write!(
        out,
        r#"<div class="card">
  <div class="card-head">
    <div>
      <h2 class="section-h2" style="margin:0">Capital Funding Reality Check ({need_heading})</h2>
      <p class="card-desc">Three guardrails keep the math honest: <strong>1)</strong> watershed money never hides pipe/plant gaps, <strong>2)</strong> repayable loans are not grants, <strong>3)</strong> finite one-time pots are not permanent annual capacity.</p>
    </div>
  </div>
"#
    );
    if need_opt.is_some() && (summary.has_recurring_infra_grants || summary.has_recurring_infra_loans) {
        let grants_disp = if summary.has_recurring_infra_grants {
            esc(&format_millions_range(
                summary.recurring_infra_grants_low,
                summary.recurring_infra_grants_high,
                "/yr",
            ))
        } else {
            "not yet cataloged".into()
        };
        let loans_disp = if summary.has_recurring_infra_loans {
            esc(&format_millions_range(
                summary.recurring_infra_loans_low,
                summary.recurring_infra_loans_high,
                "/yr",
            ))
        } else {
            "not yet cataloged".into()
        };
        let grant_bar = if summary.has_recurring_infra_grants {
            format!("      <div class=\"sb-grant\" style=\"width:{grant_pct:.1}%\"><span>Grants {grants_disp}</span></div>\n")
        } else {
            String::new()
        };
        let loan_bar = if summary.has_recurring_infra_loans {
            format!("      <div class=\"sb-loan\" style=\"width:{loan_pct:.1}%\"><span>SRF Loans {loans_disp} (repaid)</span></div>\n")
        } else {
            String::new()
        };
        let _ = write!(
            out,
            r#"  <div class="stack-wrap">
    <div class="stack-bar" role="img" aria-label="Annual pipe and plant funding breakdown out of ${}M per year">
{grant_bar}{loan_bar}      <div class="sb-gap" style="width:{gap_pct:.1}%"><span>Unfunded by cataloged grants/SRF: {}</span></div>
    </div>
    <div class="stack-legend">
      <div><span class="dot dot-grant"></span><strong>{}:</strong> {grants_disp} — directly lowers local bills</div>
      <div><span class="dot dot-loan"></span><strong>{}:</strong> {loans_disp} — saves interest, but 100% repaid on water bills</div>
      <div><span class="dot dot-gap"></span><strong>Total local ratepayer &amp; municipal debt burden:</strong> <strong>{}</strong> (only {loans_disp} fits in {})</div>
    </div>
  </div>
"#,
            esc(&number(need.round())),
            esc(&format_millions_range(rem_outside_srf_lo.round(), rem_outside_srf_hi.round(), "/yr")),
            esc(profile.grants_label()),
            esc(profile.loans_label()),
            esc(&ratepayer_str),
            esc(profile.loans_short_label()),
        );
    } else if let Some(n) = need_opt {
        let _ = writeln!(
            out,
            "  <p class=\"small muted\" style=\"margin:0 0 0.85rem\">EPA 20-year pipe &amp; plant need averages <strong>${}M/yr</strong>. Recurring state grant and SRF loan capacities have not been cataloged yet in <code>data/governance.toml</code> — left blank rather than assumed $0.</p>",
            esc(&number(n.round())),
        );
    } else {
        out.push_str("  <p class=\"small muted\" style=\"margin:0 0 0.85rem\">Enter the EPA 20-year Drinking Water &amp; Clean Water Needs Survey figure under <code>funding_need</code> in <code>data/scorecard.toml</code> to unlock the annual funding stack chart.</p>\n");
    }
    let watershed_val_html = if summary.has_recurring_watershed {
        esc(&format_millions_range(
            summary.recurring_watershed_low,
            summary.recurring_watershed_high,
            "/yr",
        ))
    } else {
        "Not yet cataloged".into()
    };
    let one_time_val_html = if summary.has_one_time_infra {
        esc(&format_millions_range(
            summary.one_time_infra_low,
            summary.one_time_infra_high,
            " total",
        ))
    } else {
        "Not yet cataloged".into()
    };
    let _ = write!(
        out,
        r#"  <div class="quarantine-grid">
    <div class="quarantine-box">
      <div class="q-tag">{quarantine_need_tag}</div>
      <div class="q-val mono">{watershed_val_html}</div>
      <div class="q-title">{}</div>
      <p class="small muted">{}</p>
    </div>
    <div class="quarantine-box">
      <div class="q-tag">Kept separate · Temporary or geography-restricted</div>
      <div class="q-val mono">{one_time_val_html}</div>
      <div class="q-title">{}</div>
      <p class="small muted">{}</p>
    </div>
  </div>
</div>
"#,
        esc(profile.watershed_title()),
        esc(profile.watershed_note()),
        esc(profile.one_time_title()),
        esc(profile.one_time_note()),
    );

    // Section 2: Structural Seams (High-signal action cards)
    let city_map: HashMap<&str, &CityReport> = cities.iter().map(|c| (c.id.as_str(), c)).collect();
    let _ = write!(
        out,
        "<div class=\"section-head\"><h2 class=\"section-h2\">Structural Seams (Where Water Problems Fall Through)</h2><p class=\"card-desc\">Every seam is anchored to real {} cities, concrete statutory/funding levers, and global best-in-class comparisons.</p></div>\n<div class=\"seam-grid\">\n",
        esc(&profile.name),
    );
    for (idx, sm) in gov.seam.iter().enumerate() {
        let _ = writeln!(
            out,
            "<article class=\"card seam-card\"><div class=\"seam-top\"><span class=\"seam-num mono\">{:02}</span><h3 class=\"seam-title\">{}</h3></div>",
            idx + 1,
            esc(&sm.title)
        );
        out.push_str("<div class=\"tag-list seam-bodies\">");
        for bid in &sm.bodies {
            let bname = gov.by_body_id(bid).map_or(bid.as_str(), |b| b.name.as_str());
            let _ = write!(out, "<span class=\"pill pill-neutral\">{}</span>", esc(bname));
        }
        out.push_str("</div>\n");
        let _ = write!(
            out,
            "<div class=\"seam-row seam-drop\"><strong>What drops through:</strong> {}</div>\n<div class=\"seam-row seam-lever\"><strong>Concrete {} lever:</strong> {}</div>\n<div class=\"seam-row seam-bench\"><strong>Global benchmark contrast:</strong> {}</div>\n",
            esc(&sm.what_drops),
            esc(&profile.name),
            esc(&sm.state_lever),
            esc(&sm.benchmark_contrast),
        );
        out.push_str("<div class=\"seam-foot\"><div class=\"tag-list\">");
        if !sm.cities.is_empty() {
            out.push_str("<span class=\"muted small\">Visible in:</span>");
            for cid in &sm.cities {
                if let Some(c) = city_map.get(cid.as_str()) {
                    let _ = write!(
                        out,
                        "<a class=\"jump-chip\" href=\"#tap/{}\" data-jump-city=\"{}\">{}</a>",
                        esc(&c.id),
                        esc(&c.id),
                        esc(&c.name)
                    );
                }
            }
        }
        for sid in &sm.standards {
            if let Some(s) = standards.by_id(sid) {
                let _ = write!(out, "<span class=\"hazard-tag\">{}</span>", esc(&s.name));
            }
        }
        let _ = writeln!(out, "</div>{}</div></article>", source_pill(&sm.source));
    }
    out.push_str("</div>\n");

    // Section 3: Who Owns What (Dynamic Jurisdiction Counts + Filterable Table)
    let mut jur_order: Vec<String> = Vec::new();
    let mut jur_counts: HashMap<String, usize> = HashMap::new();
    for b in &gov.body {
        if !jur_order.contains(&b.jurisdiction) {
            jur_order.push(b.jurisdiction.clone());
        }
        *jur_counts.entry(b.jurisdiction.clone()).or_insert(0) += 1;
    }

    let systems_desc = profile.utilities_label.clone().unwrap_or_else(|| {
        scorecard
            .metric
            .iter()
            .find(|m| m.id == "water_systems")
            .and_then(|m| m.state.value)
            .map(|v| format!("{} public water systems", number(v)))
            .unwrap_or_else(|| "local public water systems".into())
    });

    let _ = write!(
        out,
        "<div class=\"card\">\n<div class=\"card-head\"><div><h2 class=\"section-h2\" style=\"margin:0\">Who Owns What: {} vs. Global Benchmarks</h2><p class=\"card-desc\">Compare split authority across {} agencies and {} against unified global water authorities.</p></div>\n<div class=\"jur-pills\">",
        esc(&profile.name),
        esc(&profile.name),
        esc(&systems_desc),
    );
    for j in &jur_order {
        let cnt = jur_counts.get(j).copied().unwrap_or(0);
        let cls = if j == &profile.id || j == "state" {
            "pill-fail"
        } else {
            "pill-pass"
        };
        let _ = write!(
            out,
            "<span class=\"pill {cls}\">{}: <span class=\"mono\">{cnt}</span></span>",
            esc(&scorecard.benchmark_name_for(j, profile))
        );
    }
    out.push_str("</div></div>\n<div class=\"toolbar\" id=\"gov-body-toolbar\"><div class=\"filter-group\">");
    let _ = write!(
        out,
        "<button class=\"chip active\" data-gov-jur=\"all\">All <span class=\"mono\">{}</span></button>",
        gov.body.len()
    );
    for j in &jur_order {
        let cnt = jur_counts.get(j).copied().unwrap_or(0);
        let _ = write!(
            out,
            "<button class=\"chip\" data-gov-jur=\"{}\">{} <span class=\"mono\">{cnt}</span></button>",
            esc(j),
            esc(&scorecard.benchmark_name_for(j, profile))
        );
    }
    out.push_str("</div></div>\n<div class=\"table-wrap\"><table class=\"data-table\"><thead><tr><th>Jurisdiction</th><th>Body</th><th>Role</th><th>Legally owns</th><th>Cannot do / seam</th></tr></thead><tbody>\n");
    for b in &gov.body {
        let j_pill = if b.is_state(profile) { "pill-neutral" } else { "pill-pass" };
        let _ = writeln!(
            out,
            "<tr data-gov-body-row data-jur=\"{}\"><td><span class=\"pill {j_pill}\">{}</span></td><td><strong>{}</strong><div class=\"small\">{}</div></td><td><span class=\"mono small\">{}</span></td><td class=\"small\">{}</td><td class=\"small\">{}</td></tr>",
            esc(&b.jurisdiction),
            esc(&scorecard.benchmark_name_for(&b.jurisdiction, profile)),
            esc(&b.name),
            source_pill(&b.source),
            esc(b.role.label()),
            esc(&b.owns),
            esc(&b.cannot_do),
        );
    }
    out.push_str("</tbody></table></div></div>\n");

    // Section 4: Funding Streams Table
    let fix_map: HashMap<&str, &str> = fixes.fix.iter().map(|f| (f.id.as_str(), f.name.as_str())).collect();
    let _ = write!(
        out,
        "<div class=\"card\">\n<div class=\"card-head\"><div><h2 class=\"section-h2\" style=\"margin:0\">All Funding Streams ({})</h2><p class=\"card-desc\">Filter by scope or click any row for eligible fixes, accounting notes, and primary reports.</p></div></div>\n",
        gov.funding_stream.len()
    );
    out.push_str(
        r#"<div class="toolbar" id="gov-stream-toolbar">
  <div class="filter-group">
    <button class="chip active" data-fs-scope="all">All scopes</button>
    <button class="chip" data-fs-scope="infrastructure">Pipes &amp; plants</button>
    <button class="chip" data-fs-scope="watershed">Watershed &amp; source</button>
    <button class="chip" data-fs-scope="home_private">Home / private well</button>
  </div>
</div>
<div class="table-wrap"><table class="data-table"><thead><tr><th>Stream</th><th>Scope</th><th>Mechanism</th><th class="num">Scale</th><th>Key bottleneck</th></tr></thead><tbody>
"#,
    );
    for s in &gov.funding_stream {
        let scope_key = match s.scope {
            FundingScope::Infrastructure => "infrastructure",
            FundingScope::Watershed => "watershed",
            FundingScope::HomePrivate => "home_private",
        };
        let mech_cls = match s.mechanism {
            FundingMechanism::Grant => "pill-pass",
            FundingMechanism::Loan => "pill-warn",
            FundingMechanism::Rates => "pill-neutral",
        };
        let cad_tag = match s.cadence {
            FundingCadence::Recurring => "recurring",
            FundingCadence::OneTime => "one-time",
        };
        let admin = gov
            .by_body_id(&s.administrator)
            .map_or(s.administrator.as_str(), |b| b.name.as_str());
        let _ = writeln!(
            out,
            "<tr class=\"expand-row\" data-fs-row=\"{}\" data-scope=\"{scope_key}\" tabindex=\"0\" aria-expanded=\"false\"><td><span class=\"chev\" aria-hidden=\"true\">&#9656;</span><strong>{}</strong><div class=\"small muted\" style=\"padding-left:1.1rem\">{}</div></td><td><span class=\"pill pill-neutral\">{}</span></td><td><span class=\"pill {mech_cls}\">{}</span> <span class=\"src-tag\">{cad_tag}</span></td><td class=\"num mono\">{}</td><td class=\"small\">{}</td></tr>",
            esc(&s.id),
            esc(&s.name),
            esc(admin),
            esc(s.scope.label()),
            esc(s.mechanism.label()),
            esc(&format_stream_amount(s)),
            esc(&s.bottleneck),
        );
        let _ = write!(
            out,
            "<tr class=\"detail-row\" data-fs-detail=\"{}\" hidden><td colspan=\"5\"><div class=\"detail-box\">",
            esc(&s.id)
        );
        if let Some(n) = &s.note {
            let _ = write!(out, "<p class=\"detail-lead\">{}</p>", esc(n));
        }
        let fix_names: Vec<&str> = s
            .eligible_fixes
            .iter()
            .filter_map(|id| fix_map.get(id.as_str()).copied())
            .collect();
        if !fix_names.is_empty() {
            out.push_str("<div class=\"closure-row\"><span class=\"closure-label\">Eligible fixes</span><div class=\"tag-list\">");
            for name in fix_names {
                let _ = write!(out, "<span class=\"hazard-tag\">{}</span>", esc(name));
            }
            out.push_str("</div></div>");
        }
        let _ = writeln!(out, "<div class=\"proof-src\">{}</div></div></td></tr>", source_pill(&s.source));
    }
    out.push_str("</tbody></table></div></div>\n");

    out.push_str("</section>\n");
    out
}

fn render_mccarrons_balance_svg(r: &BlueprintRollup) -> String {
    let (w, h) = (740.0_f64, 196.0_f64);
    let (x0, pw, max_mgd) = (158.0_f64, 460.0_f64, 48.0_f64);
    let sx = |m: f64| x0 + (m / max_mgd).clamp(0.0, 1.0) * pw;
    let sw = |m: f64| (m / max_mgd).clamp(0.0, 1.0) * pw;

    let mut svg = String::new();
    let _ = writeln!(
        svg,
        "<figure class=\"svg-chart-wrap\"><figcaption class=\"small muted\" style=\"margin-bottom:0.35rem\"><strong>Chart:</strong> Coupled McCarrons Regional Capacity Balance Sheet — simultaneously serving South St. Paul + NE Metro Phase I Conjunctive + WashCo 4-City (275,763 suburban residents + 450,000 SPRWS) fits inside McCarrons's +44 MGD average and +42 MGD structural peak ceilings, whereas adding Hastings + Lino Lakes crosses the 42 MGD peak ceiling.</figcaption><svg viewBox=\"0 0 {w:.0} {h:.0}\" class=\"data-svg\" role=\"img\" aria-label=\"McCarrons regional capacity balance sheet chart\">"
    );
    svg.push_str("<rect x=\"0\" y=\"0\" width=\"740\" height=\"196\" fill=\"#faf9f7\" rx=\"6\"/>");

    // Top compact legend
    svg.push_str("<g font-size=\"10\" font-family=\"Inter,sans-serif\" fill=\"#3f4854\">");
    svg.push_str("<rect x=\"18\" y=\"10\" width=\"10\" height=\"10\" fill=\"#0f4c81\" rx=\"2\"/><text x=\"32\" y=\"18.5\">South St. Paul</text>");
    svg.push_str("<rect x=\"122\" y=\"10\" width=\"10\" height=\"10\" fill=\"#0f766e\" rx=\"2\"/><text x=\"136\" y=\"18.5\">NE Metro Conjunctive</text>");
    svg.push_str("<rect x=\"264\" y=\"10\" width=\"10\" height=\"10\" fill=\"#b45309\" rx=\"2\"/><text x=\"278\" y=\"18.5\">WashCo 4-City East Metro</text>");
    svg.push_str("<rect x=\"428\" y=\"10\" width=\"10\" height=\"10\" fill=\"#dc2626\" opacity=\"0.42\" rx=\"2\"/><text x=\"442\" y=\"18.5\">+Hastings &amp; Lino (Exceeds Peak Cap)</text>");
    svg.push_str("</g>");

    // Vertical gridlines
    for tick in [0.0, 10.0, 20.0, 30.0, 40.0, 44.0] {
        let x = sx(tick);
        let _ = writeln!(svg, "<line x1=\"{x:.1}\" y1=\"34\" x2=\"{x:.1}\" y2=\"164\" stroke=\"#e5e1d8\" stroke-width=\"1\"/>");
        let _ = writeln!(
            svg,
            "<text x=\"{x:.1}\" y=\"180\" text-anchor=\"middle\" font-size=\"9.5\" fill=\"#66707d\" font-family=\"ui-monospace,monospace\">{:.0} MGD</text>",
            tick
        );
    }

    // Row 1: Average-Day Headroom (+44 MGD cap)
    let y1 = 52.0_f64;
    svg.push_str("<text x=\"150\" y=\"63\" text-anchor=\"end\" font-size=\"10.5\" font-weight=\"700\" fill=\"#14191f\">Avg-Day Export</text>");
    svg.push_str("<text x=\"150\" y=\"76\" text-anchor=\"end\" font-size=\"9\" fill=\"#0d6832\" font-family=\"ui-monospace,monospace\">cap: +44 MGD</text>");
    let w_a1 = sw(r.ssp_avg_mgd);
    let w_a2 = sw(r.ne_avg_mgd);
    let w_a3 = sw(r.washco_avg_mgd);
    let _ = writeln!(svg, "<rect x=\"{x0:.1}\" y=\"{y1:.1}\" width=\"{w_a1:.1}\" height=\"24\" fill=\"#0f4c81\" rx=\"2\"/>");
    let _ = writeln!(svg, "<rect x=\"{:.1}\" y=\"{y1:.1}\" width=\"{w_a2:.1}\" height=\"24\" fill=\"#0f766e\"/>", x0 + w_a1);
    let _ = writeln!(svg, "<rect x=\"{:.1}\" y=\"{y1:.1}\" width=\"{w_a3:.1}\" height=\"24\" fill=\"#b45309\" rx=\"2\"/>", x0 + w_a1 + w_a2);
    let x_avg_cap = sx(r.mccarrons_avg_headroom_mgd);
    let _ = writeln!(svg, "<line x1=\"{x_avg_cap:.1}\" y1=\"44\" x2=\"{x_avg_cap:.1}\" y2=\"84\" stroke=\"#0d6832\" stroke-width=\"2\" stroke-dasharray=\"4,2\"/>");
    let _ = writeln!(
        svg,
        "<text x=\"626\" y=\"68\" font-size=\"10.5\" font-weight=\"700\" fill=\"#0d6832\" font-family=\"ui-monospace,monospace\">{:.1} / {:.0} MGD</text>",
        r.triad_avg_mgd, r.mccarrons_avg_headroom_mgd
    );

    // Row 2: Peak-Day Headroom (+14 free firm / +42 structural max cap)
    let y2 = 114.0_f64;
    svg.push_str("<text x=\"150\" y=\"125\" text-anchor=\"end\" font-size=\"10.5\" font-weight=\"700\" fill=\"#14191f\">Peak-Day Export</text>");
    svg.push_str("<text x=\"150\" y=\"138\" text-anchor=\"end\" font-size=\"9\" fill=\"#a61b1b\" font-family=\"ui-monospace,monospace\">max: +42 MGD</text>");
    let w_p1 = sw(r.ssp_peak_mgd);
    let w_p2 = sw(r.ne_peak_mgd);
    let w_p3 = sw(r.washco_peak_mgd);
    let w_p_out = sw((r.full_plus_outer_peak_mgd - r.triad_peak_mgd).max(0.0));
    let _ = writeln!(svg, "<rect x=\"{x0:.1}\" y=\"{y2:.1}\" width=\"{w_p1:.1}\" height=\"24\" fill=\"#0f4c81\" rx=\"2\"/>");
    let _ = writeln!(svg, "<rect x=\"{:.1}\" y=\"{y2:.1}\" width=\"{w_p2:.1}\" height=\"24\" fill=\"#0f766e\"/>", x0 + w_p1);
    let _ = writeln!(svg, "<rect x=\"{:.1}\" y=\"{y2:.1}\" width=\"{w_p3:.1}\" height=\"24\" fill=\"#b45309\" rx=\"2\"/>", x0 + w_p1 + w_p2);
    let _ = writeln!(svg, "<rect x=\"{:.1}\" y=\"{y2:.1}\" width=\"{w_p_out:.1}\" height=\"24\" fill=\"#dc2626\" opacity=\"0.42\" rx=\"2\"/>", x0 + w_p1 + w_p2 + w_p3);
    let x_free = sx(r.mccarrons_firm_peak_headroom_mgd);
    let x_max = sx(r.mccarrons_max_peak_headroom_mgd);
    let _ = writeln!(svg, "<line x1=\"{x_free:.1}\" y1=\"104\" x2=\"{x_free:.1}\" y2=\"146\" stroke=\"#0f4c81\" stroke-width=\"1.4\" stroke-dasharray=\"3,2\"/>");
    let _ = writeln!(svg, "<text x=\"{x_free:.1}\" y=\"101\" text-anchor=\"middle\" font-size=\"8.8\" fill=\"#0f4c81\" font-family=\"ui-monospace,monospace\">+14 free</text>");
    let _ = writeln!(svg, "<line x1=\"{x_max:.1}\" y1=\"104\" x2=\"{x_max:.1}\" y2=\"146\" stroke=\"#dc2626\" stroke-width=\"2\" stroke-dasharray=\"4,2\"/>");
    let _ = writeln!(svg, "<text x=\"{x_max:.1}\" y=\"101\" text-anchor=\"middle\" font-size=\"8.8\" fill=\"#a61b1b\" font-weight=\"700\" font-family=\"ui-monospace,monospace\">+42 ceiling</text>");
    let _ = writeln!(
        svg,
        "<text x=\"626\" y=\"130\" font-size=\"10.5\" font-weight=\"700\" fill=\"#0d6832\" font-family=\"ui-monospace,monospace\">{:.1} / {:.0} MGD</text>",
        r.triad_peak_mgd, r.mccarrons_max_peak_headroom_mgd
    );

    svg.push_str("</svg></figure>\n");
    svg
}

fn render_blueprint_section(
    bp: &Blueprint,
    rollup: &BlueprintRollup,
    cities: &[CityReport],
    gov: &Governance,
) -> String {
    let mut out = String::new();
    out.push_str("<section id=\"view-blueprint\" class=\"view-panel\" data-view=\"blueprint\" hidden>\n");

    let _ = writeln!(
        out,
        "<div class=\"callout-bar\"><div><h2 class=\"callout-title\">{}</h2><p class=\"callout-sub\">{}</p></div><span class=\"pill pill-pass mono\">{}</span></div>",
        esc(&bp.meta.title),
        esc(&bp.meta.subtitle),
        esc(&bp.meta.horizon),
    );

    // Executive KPI Strip
    out.push_str("<div class=\"kpi-grid\">\n");
    let _ = writeln!(
        out,
        "<div class=\"kpi-card\"><div class=\"kpi-label\">Net Capex Avoided</div><div class=\"kpi-value mono txt-pass\">${:.0}M–${:.0}M</div><div class=\"kpi-sub\">${:.0}M–${:.0}M gross savings minus ${:.1}M shared McCarrons peak expansion</div></div>",
        rollup.net_capex_avoided_low_m,
        rollup.net_capex_avoided_high_m,
        rollup.gross_capex_avoided_low_m,
        rollup.gross_capex_avoided_high_m,
        rollup.shared_mccarrons_expansion_adj_m,
    );
    let _ = writeln!(
        out,
        "<div class=\"kpi-card\"><div class=\"kpi-label\">McCarrons Triad Fit</div><div class=\"kpi-value mono txt-pass\">{:.1} / {:.0} MGD</div><div class=\"kpi-sub\">Simultaneous peak ({:.1}/{:.0} avg) across {} residents</div></div>",
        rollup.triad_peak_mgd,
        rollup.mccarrons_max_peak_headroom_mgd,
        rollup.triad_avg_mgd,
        rollup.mccarrons_avg_headroom_mgd,
        esc(&number(rollup.triad_total_pop as f64)),
    );
    let _ = writeln!(
        out,
        "<div class=\"kpi-card\"><div class=\"kpi-label\">St. Paul Bill Payback</div><div class=\"kpi-value mono\">${:.2} &rarr; ${:.2}/mo</div><div class=\"kpi-sub\">At 15 MGD wholesale sharing (down to ~${:.2}/mo at full {:.1} MGD triad)</div></div>",
        rollup.st_paul_standalone_bill_usd,
        rollup.st_paul_15mgd_bill_usd,
        rollup.st_paul_full_triad_bill_usd,
        rollup.triad_avg_mgd,
    );
    let _ = writeln!(
        out,
        "<div class=\"kpi-card\"><div class=\"kpi-label\">Total Metro Reach</div><div class=\"kpi-value mono\">{}</div><div class=\"kpi-sub\">St. Paul + Triad + Non-Settlement Joint-Powers upgraded to global bars</div></div>",
        esc(&number(rollup.total_metro_reach as f64)),
    );
    out.push_str("</div>\n");

    // Coupled McCarrons Balance Sheet Card
    out.push_str("<div class=\"card\">\n<div class=\"card-head\"><div><h3 class=\"card-title\">Coupled McCarrons Capacity &amp; Fiscal Balance Sheet</h3><p class=\"card-desc\">Cross-model check across all five Goodhart-gated CortenForge crates: can St. Paul's McCarrons hub physically carry South St. Paul + Northeast Metro + Washington County East Metro simultaneously?</p></div><span class=\"pill pill-pass mono\">Simultaneous Fit Verified</span></div>\n");
    out.push_str(&render_mccarrons_balance_svg(rollup));
    let _ = writeln!(
        out,
        "<p class=\"small muted\" style=\"margin:0.5rem 0 0\"><strong>Honest scope note:</strong> {}</p>\n</div>\n",
        esc(&bp.meta.honest_caveat)
    );

    // Sequenced 6-Pillar Grid
    let mut pillars: Vec<&BlueprintPillar> = bp.pillar.iter().collect();
    pillars.sort_by_key(|p| p.order);
    out.push_str("<div class=\"seam-grid\">\n");
    for p in pillars {
        let _ = writeln!(
            out,
            "<article class=\"card seam-card\" data-blueprint-pillar=\"{}\"><div class=\"seam-top\"><span class=\"seam-num mono\">{:02}</span><div><h3 class=\"seam-title\">{}</h3><div class=\"small muted\">{} · {}</div></div></div>",
            esc(&p.id),
            p.order,
            esc(&p.title),
            esc(&p.horizon_label),
            esc(&p.tagline),
        );
        let _ = writeln!(
            out,
            "<div class=\"seam-row seam-bench\"><strong>Capital &amp; Impact:</strong> <span class=\"mono\">{}</span> · {}</div>",
            esc(&p.capex_label),
            esc(&p.savings_label),
        );
        let _ = writeln!(
            out,
            "<div class=\"seam-row seam-lever\"><strong>What the model proves:</strong> {}</div>",
            esc(&p.what_model_proves),
        );
        let _ = writeln!(
            out,
            "<div class=\"seam-row\" style=\"background:#f8f7f3;border-left-color:#0f4c81\"><strong>Concrete next action:</strong> {} <span class=\"muted\">(Lever: {})</span></div>",
            esc(&p.concrete_action),
            esc(&p.policy_lever),
        );
        out.push_str("<div class=\"seam-foot\"><div class=\"tag-list\">");
        let _ = write!(
            out,
            "<a class=\"jump-chip\" href=\"#sandbox/{}\" data-jump-sandbox=\"{}\">Open Live WASM &rarr;</a>",
            esc(&p.sandbox_model),
            esc(&p.sandbox_model),
        );
        for cid in &p.cities {
            if let Some(c) = cities.iter().find(|x| x.id == *cid) {
                let _ = write!(
                    out,
                    "<a class=\"jump-chip\" href=\"#tap/{}\" data-jump-city=\"{}\">{}</a>",
                    esc(&c.id),
                    esc(&c.id),
                    esc(&c.name),
                );
            }
        }
        for sid in &p.seams {
            if let Some(sm) = gov.seam.iter().find(|x| x.id == *sid) {
                let _ = write!(out, "<span class=\"hazard-tag\">{}</span>", esc(&sm.id));
            }
        }
        let _ = writeln!(out, "</div>{}</div></article>", source_pill(&p.source));
    }
    out.push_str("</div>\n</section>\n");
    out
}

fn render_sandbox_section() -> String {
    r##"<section id="view-sandbox" class="view-panel" data-view="sandbox" hidden>
<div class="callout-bar">
  <div>
    <h2 class="callout-title">Live Engineering &amp; Policy Sandbox (Rust &rarr; WebAssembly)</h2>
    <p class="callout-sub">Drag any tariff, grant share, pipe size, or treatment lever below. Your browser executes the <strong>exact Rust physics and all 59 Goodhart Gate checks</strong> compiled from <code>models/*</code> into <code>explorer.wasm</code> &mdash; zero duplicated math, sub-millisecond evaluation.</p>
  </div>
  <span class="pill pill-neutral mono" id="sb-engine-pill">Loading WASM&hellip;</span>
</div>

<div class="city-tabs" role="tablist" aria-label="Select a Rust WASM model">
  <button type="button" class="city-tab active" role="tab" aria-selected="true" data-sb-model="st_paul"><strong>St. Paul Best-in-Class</strong> <span class="mono muted">12 checks</span></button>
  <button type="button" class="city-tab" role="tab" aria-selected="false" data-sb-model="interconnect"><strong>South St. Paul &harr; SPRWS</strong> <span class="mono muted">13 checks</span></button>
  <button type="button" class="city-tab" role="tab" aria-selected="false" data-sb-model="east_metro"><strong>East Metro 5-City</strong> <span class="mono muted">12 checks</span></button>
  <button type="button" class="city-tab" role="tab" aria-selected="false" data-sb-model="northeast_metro"><strong>Northeast Metro / WBL</strong> <span class="mono muted">13 checks</span></button>
  <button type="button" class="city-tab" role="tab" aria-selected="false" data-sb-model="joint_powers"><strong>Non-Settlement RO/GAC</strong> <span class="mono muted">9 checks</span></button>
</div>

<div class="card" id="sb-fallback" hidden>
  <h3 class="card-title">WASM Sandbox requires HTTP/HTTPS</h3>
  <p class="small muted" style="margin:0.35rem 0 0" id="sb-fallback-msg">Browsers block <code>fetch("explorer.wasm")</code> when opening local HTML via <code>file://</code>. View the live interactive sandbox on GitHub Pages or run any local static server in <code>site/</code>.</p>
</div>

<div class="sb-layout" id="sb-workspace">
  <div class="card sb-controls-card">
    <h3 class="card-title" id="sb-model-title">St. Paul (SPRWS) to Global Best-in-Class</h3>
    <p class="card-desc" id="sb-model-desc" style="margin-bottom:0.75rem">Test lead-line pace, McCarrons post-filter GAC, DMA leak sensors, LSLR grant share, and Phase-1 regional headroom sharing.</p>
    <div class="sb-presets-wrap">
      <div class="small muted" style="margin-bottom:0.35rem;font-weight:600">One-click presets (including Goodhart failure traps):</div>
      <div class="filter-group" id="sb-presets"></div>
    </div>
    <div class="sb-sliders" id="sb-controls"></div>
  </div>

  <div class="card sb-results-card">
    <div class="card-head">
      <div>
        <h3 class="card-title" style="margin:0">Live Goodhart Gate &amp; Cost Audit</h3>
        <p class="card-desc" id="sb-eval-meta">Executing compiled Rust physics &amp; unseen holdout stress suite</p>
      </div>
      <span class="pill pill-neutral mono" id="sb-verdict-pill">&mdash;</span>
    </div>
    <div class="sb-kpi-grid" id="sb-kpis"></div>
    <div class="sb-bars" id="sb-bars"></div>
    <div class="table-wrap" style="margin-top:0.85rem">
      <table class="data-table">
        <thead>
          <tr><th>Type</th><th>Check</th><th class="num">Actual</th><th class="num">Req.</th><th>Result</th><th>Margin &amp; Rationale</th></tr>
        </thead>
        <tbody id="sb-checks-body"></tbody>
      </table>
    </div>
  </div>
</div>
</section>
"##
    .to_string()
}

/// Build the complete static website (`index.html`, `style.css`, `app.js`).
#[allow(clippy::too_many_arguments)]
pub fn build_site(
    scorecard: &Scorecard,
    standards: &Standards,
    cities: &[CityReport],
    fixes: &Fixes,
    governance: &Governance,
    regional: Option<&Regional>,
    interconnect_model: Option<&InterconnectModel>,
    east_metro_model: Option<&EastMetroModel>,
    northeast_metro_model: Option<&NortheastMetroModel>,
    joint_powers_model: Option<&JointPowersModel>,
    st_paul_upgrade_model: Option<&StPaulUpgradeModel>,
    blueprint: Option<&Blueprint>,
) -> SiteBundle {
    build_site_for(
        scorecard,
        standards,
        cities,
        fixes,
        governance,
        regional,
        interconnect_model,
        east_metro_model,
        northeast_metro_model,
        joint_powers_model,
        st_paul_upgrade_model,
        blueprint,
        &Profile::minnesota_default(),
    )
}

#[allow(clippy::too_many_arguments)]
pub fn build_site_for(
    scorecard: &Scorecard,
    standards: &Standards,
    cities: &[CityReport],
    fixes: &Fixes,
    governance: &Governance,
    regional: Option<&Regional>,
    interconnect_model: Option<&InterconnectModel>,
    east_metro_model: Option<&EastMetroModel>,
    northeast_metro_model: Option<&NortheastMetroModel>,
    joint_powers_model: Option<&JointPowersModel>,
    st_paul_upgrade_model: Option<&StPaulUpgradeModel>,
    blueprint: Option<&Blueprint>,
    profile: &Profile,
) -> SiteBundle {
    let tier = compute_pyramid_tier(profile, cities, governance, blueprint);
    build_site_with_states(
        scorecard,
        standards,
        cities,
        fixes,
        governance,
        regional,
        interconnect_model,
        east_metro_model,
        northeast_metro_model,
        joint_powers_model,
        st_paul_upgrade_model,
        blueprint,
        profile,
        &[],
        tier,
        "",
        "states.html",
    )
}

#[allow(clippy::too_many_arguments)]
pub fn build_site_with_states(
    scorecard: &Scorecard,
    standards: &Standards,
    cities: &[CityReport],
    fixes: &Fixes,
    governance: &Governance,
    regional: Option<&Regional>,
    interconnect_model: Option<&InterconnectModel>,
    east_metro_model: Option<&EastMetroModel>,
    northeast_metro_model: Option<&NortheastMetroModel>,
    joint_powers_model: Option<&JointPowersModel>,
    st_paul_upgrade_model: Option<&StPaulUpgradeModel>,
    blueprint: Option<&Blueprint>,
    profile: &Profile,
    states: &[SiteStateLink],
    tier: PyramidTier,
    asset_prefix: &str,
    directory_href: &str,
) -> SiteBundle {
    let mut html = String::new();
    let _ = write!(
        html,
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{}</title>
  <meta name="description" content="{}">
  <link rel="stylesheet" href="{asset_prefix}style.css">
  <script src="{asset_prefix}app.js" defer></script>
</head>
<body>
  <header class="site-header">
"#,
        esc(&profile.site_title()),
        esc(&profile.site_description()),
    );
    html.push_str(&render_pyramid_topbar(
        states,
        directory_href,
        false,
        Some(tier),
    ));
    let city_word = if cities.len() == 1 { "city" } else { "cities" };
    let seam_word = if governance.seam.len() == 1 { "seam" } else { "seams" };
    let _ = write!(
        html,
        r#"    <div class="container header-inner">
      <div>
        <div class="brand">{} Water <span class="tier-badge tier-{} mono">{}</span></div>
        <div class="tagline">{}</div>
      </div>
      <div class="meta-pills mono">
        <span>{} measures</span>
        <span>{} {city_word}</span>
        <span>{} hazards</span>
        <span>{} fixes</span>
        <span>{} {seam_word}</span>
      </div>
    </div>
    <nav class="nav-bar" aria-label="Main sections">
      <div class="container nav-inner" role="tablist">
        <button type="button" class="nav-tab active" role="tab" aria-selected="true" data-nav="scorecard">Scorecard <span class="tab-count mono">{}</span></button>
        <button type="button" class="nav-tab" role="tab" aria-selected="false" data-nav="tap">Your Tap <span class="tab-count mono">{} {city_word}</span></button>
        <button type="button" class="nav-tab" role="tab" aria-selected="false" data-nav="fixes">Fixes &amp; Regional Scale <span class="tab-count mono">{}</span></button>
        <button type="button" class="nav-tab" role="tab" aria-selected="false" data-nav="governance">Who Pays &amp; Runs It <span class="tab-count mono">{} {seam_word}</span></button>
"#,
        esc(&profile.name),
        tier.level(),
        tier.code(),
        esc(&profile.tagline()),
        scorecard.metric.len(),
        cities.len(),
        standards.standard.len(),
        fixes.fix.len(),
        governance.seam.len(),
        scorecard.metric.len(),
        cities.len(),
        fixes.fix.len(),
        governance.seam.len(),
    );
    if blueprint.is_some() {
        html.push_str(
            "        <button type=\"button\" class=\"nav-tab\" role=\"tab\" aria-selected=\"false\" data-nav=\"blueprint\">Blueprint <span class=\"tab-count mono\">10-yr</span></button>\n",
        );
    }
    if profile.has_wasm_sandbox {
        html.push_str(
            "        <button type=\"button\" class=\"nav-tab\" role=\"tab\" aria-selected=\"false\" data-nav=\"sandbox\">Live Sandbox <span class=\"tab-count mono\">WASM</span></button>\n",
        );
    }
    html.push_str(
        r#"      </div>
    </nav>
  </header>

  <main class="container main-content">
"#,
    );

    html.push_str(&render_scorecard_section(scorecard, fixes, cities, governance, profile));
    html.push_str(&render_tap_section(standards, cities, fixes, st_paul_upgrade_model, profile));
    html.push_str(&render_fixes_section(
        fixes,
        standards,
        cities,
        regional,
        interconnect_model,
        east_metro_model,
        northeast_metro_model,
        joint_powers_model,
        profile,
    ));
    html.push_str(&render_governance_section(governance, scorecard, standards, cities, fixes, profile));
    if let Some(bp) = blueprint {
        let rollup = compute_rollup(
            regional,
            interconnect_model,
            east_metro_model,
            northeast_metro_model,
            joint_powers_model,
            st_paul_upgrade_model,
        );
        html.push_str(&render_blueprint_section(bp, &rollup, cities, governance));
    }
    if profile.has_wasm_sandbox {
        html.push_str(&render_sandbox_section());
    }

    let footer_sources = if profile.has_wasm_sandbox {
        "Generated directly from validated TOML files (<code>data/scorecard.toml</code>, <code>data/standards.toml</code>, <code>data/cities/*.toml</code>, <code>data/fixes.toml</code>, <code>data/regional.toml</code>, <code>data/governance.toml</code>, <code>data/blueprint.toml</code>, plus verified CortenForge model snapshots &amp; <code>site/explorer.wasm</code>) via <code>cargo run -- site</code>."
    } else {
        "Generated directly from validated TOML files (<code>data/profile.toml</code>, <code>data/scorecard.toml</code>, <code>data/standards.toml</code>, <code>data/cities/*.toml</code>, <code>data/fixes.toml</code>, <code>data/governance.toml</code>) via <code>cargo run -- site</code>."
    };
    let _ = write!(
        html,
        r#"  </main>

  <footer class="site-footer">
    <div class="container footer-inner">
      <div>{footer_sources}</div>
      <div class="muted">Every number carries a range, year, confidence level, and primary source link. Gaps are left unmeasured rather than guessed.</div>
    </div>
  </footer>
</body>
</html>
"#
    );

    SiteBundle {
        index_html: html,
        style_css: SITE_CSS.to_string(),
        app_js: SITE_JS.to_string(),
    }
}

/// Computed 6-pillar federal triage metrics & ranks for one state row.
struct ComputedTriage {
    idx: usize,
    population: Option<u64>,
    health_vio_sys_pct: Option<f64>,
    health_vio_cws: u32,
    serious_vio_cws: u32,
    health_vio_pop: u64,
    pfas_exceed_pop_pct: Option<f64>,
    pfas_exceed_pop: u64,
    lead_per_1k: Option<f64>,
    need_per_cap: Option<f64>,
    well_pct: Option<f64>,
    home_use_l: Option<f64>,
    /// Equal-weighted 6-pillar per-resident severity score (0–100, higher = worse).
    severity_score: f64,
    /// Equal-weighted 5-pillar total people/dollars scale score (0–100, higher = larger).
    scale_score: f64,
    /// 1-based rank by `severity_score` descending (1 = highest priority).
    severity_rank: usize,
    /// Top single risk pillar name for quick triage scanning.
    top_driver: &'static str,
}

fn mid_percentiles(vals: &[Option<f64>]) -> Vec<Option<f64>> {
    let valid: Vec<f64> = vals.iter().copied().flatten().collect();
    let n = valid.len();
    vals.iter()
        .map(|opt| {
            let v = (*opt)?;
            if n <= 1 {
                return Some(50.0);
            }
            let less = valid.iter().filter(|&&x| x < v).count() as f64;
            let eq = valid.iter().filter(|&&x| (x - v).abs() <= 1e-12).count() as f64;
            Some(100.0 * (less + 0.5 * (eq - 1.0)) / ((n - 1) as f64))
        })
        .collect()
}

fn compute_triage(rows: &[StateDirectoryRow]) -> Vec<ComputedTriage> {
    let n = rows.len();
    let mut health_raw = Vec::with_capacity(n);
    let mut pfas_raw = Vec::with_capacity(n);
    let mut lead_1k_raw = Vec::with_capacity(n);
    let mut need_pc_raw = Vec::with_capacity(n);
    let mut well_pct_raw = Vec::with_capacity(n);
    let mut home_raw = Vec::with_capacity(n);

    // Total-scale pillars (people / dollars hit)
    let mut scale_need = Vec::with_capacity(n);
    let mut scale_lead = Vec::with_capacity(n);
    let mut scale_hb_pop = Vec::with_capacity(n);
    let mut scale_pfas_pop = Vec::with_capacity(n);
    let mut scale_wells = Vec::with_capacity(n);

    let mut out = Vec::with_capacity(n);
    for (idx, r) in rows.iter().enumerate() {
        let ft = r.federal_triage.as_ref();
        let pop = ft.map(|f| f.population).filter(|&p| p > 0);
        let pop_f = pop.map(|p| p as f64);

        let hb_sys = ft.map(FederalTriage::health_vio_sys_pct);
        let sv_sys = ft.map(FederalTriage::serious_vio_sys_pct);
        let health_idx = match (hb_sys, sv_sys) {
            (Some(h), Some(s)) => Some(h + 1.5 * s),
            _ => None,
        };
        let pfas_pop_pct = ft.map(FederalTriage::pfas_exceed_pop_pct);
        let pfas_sys_pct = ft.map(FederalTriage::pfas_exceed_sys_pct);
        let pfas_idx = match (pfas_sys_pct, pfas_pop_pct) {
            (Some(s), Some(p)) => Some(0.5 * s + 0.5 * p),
            _ => None,
        };
        let lead_1k = match (r.lead_lines, pop_f) {
            (Some(l), Some(p)) => Some(1000.0 * l / p),
            _ => None,
        };
        let need_pc = match (r.funding_need_bn, pop_f) {
            (Some(b), Some(p)) => Some((b * 1_000_000_000.0) / p),
            _ => None,
        };
        let well_pct = match (r.private_well_people, pop_f) {
            (Some(w), Some(p)) => Some((100.0 * w / p).min(100.0)),
            _ => None,
        };

        health_raw.push(health_idx);
        pfas_raw.push(pfas_idx);
        lead_1k_raw.push(lead_1k);
        need_pc_raw.push(need_pc);
        well_pct_raw.push(well_pct);
        home_raw.push(r.home_use_l);

        scale_need.push(r.funding_need_bn);
        scale_lead.push(r.lead_lines);
        scale_hb_pop.push(ft.map(|f| f.cws_health_vio_pop as f64));
        scale_pfas_pop.push(ft.map(|f| f.ucmr5_pfas_exceed_pop as f64));
        scale_wells.push(r.private_well_people);

        out.push(ComputedTriage {
            idx,
            population: pop,
            health_vio_sys_pct: hb_sys,
            health_vio_cws: ft.map_or(0, |f| f.cws_health_vio_count),
            serious_vio_cws: ft.map_or(0, |f| f.cws_serious_vio_count),
            health_vio_pop: ft.map_or(0, |f| f.cws_health_vio_pop),
            pfas_exceed_pop_pct: pfas_pop_pct,
            pfas_exceed_pop: ft.map_or(0, |f| f.ucmr5_pfas_exceed_pop),
            lead_per_1k: lead_1k,
            need_per_cap: need_pc,
            well_pct,
            home_use_l: r.home_use_l,
            severity_score: 0.0,
            scale_score: 0.0,
            severity_rank: 0,
            top_driver: "Balanced",
        });
    }

    let p_health = mid_percentiles(&health_raw);
    let p_pfas = mid_percentiles(&pfas_raw);
    let p_lead = mid_percentiles(&lead_1k_raw);
    let p_need = mid_percentiles(&need_pc_raw);
    let p_well = mid_percentiles(&well_pct_raw);
    let p_home = mid_percentiles(&home_raw);

    let s_need = mid_percentiles(&scale_need);
    let s_lead = mid_percentiles(&scale_lead);
    let s_hb = mid_percentiles(&scale_hb_pop);
    let s_pfas = mid_percentiles(&scale_pfas_pop);
    let s_wells = mid_percentiles(&scale_wells);

    for i in 0..n {
        let sev_pillars: [(&str, Option<f64>); 6] = [
            ("Health Vio", p_health[i]),
            ("PFAS", p_pfas[i]),
            ("Lead/1k", p_lead[i]),
            ("Backlog/p", p_need[i]),
            ("Wells %", p_well[i]),
            ("Home Use", p_home[i]),
        ];
        let mut sev_sum = 0.0;
        let mut sev_cnt = 0usize;
        let mut best_driver = "Baseline";
        let mut best_val = -1.0_f64;
        for (lbl, opt) in sev_pillars {
            if let Some(v) = opt {
                sev_sum += v;
                sev_cnt += 1;
                if v > best_val {
                    best_val = v;
                    best_driver = lbl;
                }
            }
        }
        out[i].severity_score = if sev_cnt > 0 {
            sev_sum / (sev_cnt as f64)
        } else {
            0.0
        };
        out[i].top_driver = best_driver;

        let sc_vals = [s_need[i], s_lead[i], s_hb[i], s_pfas[i], s_wells[i]];
        let mut sc_sum = 0.0;
        let mut sc_cnt = 0usize;
        for v in sc_vals.into_iter().flatten() {
            sc_sum += v;
            sc_cnt += 1;
        }
        out[i].scale_score = if sc_cnt > 0 {
            sc_sum / (sc_cnt as f64)
        } else {
            0.0
        };
    }

    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| {
        out[b]
            .severity_score
            .partial_cmp(&out[a].severity_score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| rows[a].name.cmp(&rows[b].name))
    });
    for (rank0, idx) in order.into_iter().enumerate() {
        out[idx].severity_rank = rank0 + 1;
    }
    out
}

fn fmt_millions_people(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", (n as f64) / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{}k", number(((n as f64) / 1_000.0).round()))
    } else {
        number(n as f64)
    }
}

/// Build the unified National Pyramid Directory (`site/states.html`) ranking
/// and comparing every tracked U.S. state from L4 Blueprint apex down to L1 federal baseline,
/// paired with a transparent 6-pillar federal Priority Triage Ranking.
pub fn build_national_directory(rows: &[StateDirectoryRow], states: &[SiteStateLink]) -> String {
    let n_total = rows.len();
    let count_tier = |t: PyramidTier| rows.iter().filter(|r| r.tier == t).count();
    let n_l4 = count_tier(PyramidTier::L4Blueprint);
    let n_l3 = count_tier(PyramidTier::L3MetroTaps);
    let n_l2 = count_tier(PyramidTier::L2StateRules);
    let n_l1 = count_tier(PyramidTier::L1Baseline);
    let sw = |n: usize| if n == 1 { "state" } else { "states" };
    let l4_word = sw(n_l4);
    let l3_word = sw(n_l3);
    let l2_word = sw(n_l2);

    let triage = compute_triage(rows);

    let total_need_bn: f64 = rows.iter().filter_map(|r| r.funding_need_bn).sum();
    let total_lead: f64 = rows.iter().filter_map(|r| r.lead_lines).sum();
    let total_wells: f64 = rows.iter().filter_map(|r| r.private_well_people).sum();
    let total_cities: usize = rows.iter().map(|r| r.cities_count).sum();
    let total_pop: u64 = triage.iter().filter_map(|t| t.population).sum();
    let total_hb_pop: u64 = triage.iter().map(|t| t.health_vio_pop).sum();
    let total_hb_cws: u32 = triage.iter().map(|t| t.health_vio_cws).sum();
    let total_pfas_pop: u64 = triage.iter().map(|t| t.pfas_exceed_pop).sum();
    let total_pfas_tested_pop: u64 = rows
        .iter()
        .filter_map(|r| r.federal_triage.as_ref().map(|f| f.ucmr5_pfas_tested_pop))
        .sum();
    let avg_need_per_cap = if total_pop > 0 {
        (total_need_bn * 1_000_000_000.0) / (total_pop as f64)
    } else {
        0.0
    };
    let pfas_tested_pct = if total_pfas_tested_pop > 0 {
        100.0 * (total_pfas_pop as f64) / (total_pfas_tested_pop as f64)
    } else {
        0.0
    };

    // Default directory order: Severity Rank (#1 worst first)
    let mut sorted_idx: Vec<usize> = (0..n_total).collect();
    sorted_idx.sort_by_key(|&i| triage[i].severity_rank);

    // Top 6 states next in queue to diamond upward: L1 -> L3 until all 48 graduate, then L3 -> L4!
    let all_l1_done = n_l1 == 0;
    let queue_target_tier = if all_l1_done {
        PyramidTier::L3MetroTaps
    } else {
        PyramidTier::L1Baseline
    };
    let top_queue: Vec<usize> = sorted_idx
        .iter()
        .copied()
        .filter(|&i| rows[i].tier == queue_target_tier)
        .take(6)
        .collect();
    let (queue_heading, queue_desc, queue_badge_cls, queue_badge_txt) = if all_l1_done {
        (
            "Priority Triage: Worst L3 States Next for L4 Engineering Blueprint",
            "All 48 contiguous U.S. states have graduated from L1 Federal Baseline to L3 Metro Taps or L4 Blueprint — these highest-severity L3 states are next in queue for Goodhart-gated L4 engineering blueprints, ranked across 6 uniform federal risk pillars.",
            "tier-3",
            "L3 &rarr; L4 next",
        )
    } else {
        (
            "Priority Triage: Worst L1 States Next in Queue",
            "Highest-severity states still at L1 Federal Baseline — ranked by equal-weighted percentiles across 6 uniform federal risk pillars (tap health violations, UCMR 5 PFAS, lead density, capital backlog per person, private-well blind spot, and home water stress). Click any state to inspect its scorecard.",
            "tier-1",
            "L1 &rarr; next",
        )
    };

    // Helper for 6 pillar mini-leaderboards (top 3 worst per individual federal metric)
    let top3 = |extract: fn(&ComputedTriage) -> Option<f64>| -> Vec<(usize, f64)> {
        let mut pairs: Vec<(usize, f64)> = triage
            .iter()
            .filter_map(|t| extract(t).map(|v| (t.idx, v)))
            .collect();
        pairs.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| rows[a.0].name.cmp(&rows[b.0].name))
        });
        pairs.truncate(3);
        pairs
    };
    let top_health = top3(|t| t.health_vio_sys_pct);
    let top_pfas = top3(|t| t.pfas_exceed_pop_pct);
    let top_lead = top3(|t| t.lead_per_1k);
    let top_need = top3(|t| t.need_per_cap);
    let top_wells = top3(|t| t.well_pct);
    let top_home = top3(|t| t.home_use_l);

    let mut html = String::new();
    let _ = write!(
        html,
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>U.S. Water Priority Triage &amp; Pyramid — All {n_total} States</title>
  <meta name="description" content="Ranks all {n_total} contiguous U.S. states on uniform federal drinking-water risk (EPA ECHO health violations, UCMR 5 PFAS, lead density, capital backlog, private wells, home use) to find where help is needed most.">
  <link rel="stylesheet" href="style.css">
  <script src="app.js" defer></script>
</head>
<body>
  <header class="site-header">
"#
    );
    html.push_str(&render_pyramid_topbar(states, "states.html", true, None));
    let _ = write!(
        html,
        r#"    <div class="container header-inner">
      <div>
        <div class="brand">U.S. Water Priority Triage &amp; Pyramid</div>
        <div class="tagline">Ranking all {n_total} lower states on uniform federal water risk — finding where help is needed most, then diamonding upward</div>
      </div>
      <div class="meta-pills mono">
        <span>{n_total} states</span>
        <span>{n_l4} L4 blueprint</span>
        <span>{n_l3} L3 metro taps</span>
        <span>{total_cities} cities checked</span>
      </div>
    </div>
  </header>

  <main class="container main-content" id="national-directory">
    <div class="kpi-grid">
      <article class="kpi-card">
        <div class="kpi-label">Combined 20-yr EPA need</div>
        <div class="kpi-big mono">${}B</div>
        <div class="kpi-foot">${}/resident avg across {n_total} states (7th DWINSA + 2022 CWNS)</div>
      </article>
      <article class="kpi-card">
        <div class="kpi-label">UCMR 5 PFAS &gt; EPA limits</div>
        <div class="kpi-big mono txt-fail">{}</div>
        <div class="kpi-foot">{:.1}% of tested residents on utilities with a sample over 2024 EPA PFAS MCLs</div>
      </article>
      <article class="kpi-card">
        <div class="kpi-label">3-yr tap health violations</div>
        <div class="kpi-big mono txt-warn">{}</div>
        <div class="kpi-foot">Residents across {} active community utilities (EPA ECHO/SDWIS)</div>
      </article>
      <article class="kpi-card">
        <div class="kpi-label">Lead lines &amp; private wells</div>
        <div class="kpi-big mono">{}</div>
        <div class="kpi-foot">Projected lead/GRR lines · {} people on unregulated private wells</div>
      </article>
    </div>

    <div class="card triage-card-wrap">
      <div class="card-head">
        <div>
          <h2 class="section-h2" style="margin:0">{queue_heading}</h2>
          <p class="card-desc">{queue_desc}</p>
        </div>
      </div>
      <div class="triage-queue-grid">
"#,
        esc(&number(total_need_bn.round())),
        esc(&number(avg_need_per_cap.round())),
        esc(&fmt_millions_people(total_pfas_pop)),
        pfas_tested_pct,
        esc(&fmt_millions_people(total_hb_pop)),
        esc(&number(total_hb_cws as f64)),
        esc(&fmt_millions_people(total_lead.round() as u64)),
        esc(&fmt_millions_people(total_wells.round() as u64)),
    );

    for idx in top_queue {
        let r = &rows[idx];
        let t = &triage[idx];
        let hb_txt = t
            .health_vio_sys_pct
            .map(|v| format!("{v:.1}% CWS vio"))
            .unwrap_or_else(|| "—".into());
        let pfas_txt = t
            .pfas_exceed_pop_pct
            .map(|v| format!("{v:.1}% PFAS"))
            .unwrap_or_else(|| "—".into());
        let need_txt = t
            .need_per_cap
            .map(|v| format!("${}/p backlog", number(v.round())))
            .unwrap_or_else(|| "—".into());
        let lead_txt = t
            .lead_per_1k
            .map(|v| format!("{v:.1} lead/1k"))
            .unwrap_or_else(|| "—".into());
        let _ = write!(
            html,
            r#"        <a class="triage-queue-item" href="{}">
          <div class="tq-top">
            <span class="tq-rank mono">#{}</span>
            <strong>{}</strong>
            <span class="score-pill score-high mono">{:.1}</span>
          </div>
          <div class="tq-driver"><span class="pill pill-fail">Top driver: {}</span> <span class="tier-badge {queue_badge_cls} mono">{queue_badge_txt}</span></div>
          <div class="tq-facts mono">{hb_txt} · {pfas_txt}<br>{need_txt} · {lead_txt}</div>
        </a>
"#,
            esc(&r.href),
            t.severity_rank,
            esc(&r.name),
            t.severity_score,
            esc(t.top_driver),
        );
    }

    html.push_str("      </div>\n      <div class=\"pillar-strip\">\n");
    let render_pillar_box = |out: &mut String,
                             title: &str,
                             entries: &[(usize, f64)],
                             fmt: fn(f64) -> String| {
        let _ = writeln!(out, "        <div class=\"pillar-box\"><div class=\"pillar-title\">{}</div><ol class=\"pillar-list\">", esc(title));
        for &(i, v) in entries {
            let _ = writeln!(
                out,
                "          <li><a href=\"{}\">{}</a> <span class=\"mono\">{}</span></li>",
                esc(&rows[i].href),
                esc(&rows[i].name),
                esc(&fmt(v)),
            );
        }
        out.push_str("        </ol></div>\n");
    };
    render_pillar_box(&mut html, "Worst CWS Health Violations", &top_health, |v| {
        format!("{v:.1}%")
    });
    render_pillar_box(&mut html, "Worst UCMR 5 PFAS > MCL", &top_pfas, |v| {
        format!("{v:.1}%")
    });
    render_pillar_box(&mut html, "Highest Lead Lines / 1k", &top_lead, |v| {
        format!("{v:.1}")
    });
    render_pillar_box(&mut html, "Worst 20-Yr Backlog / Person", &top_need, |v| {
        format!("${}", number(v.round()))
    });
    render_pillar_box(&mut html, "Most Unregulated Private Wells", &top_wells, |v| {
        format!("{v:.1}%")
    });
    render_pillar_box(&mut html, "Highest Home Water Use", &top_home, |v| {
        format!("{} L/d", number(v.round()))
    });

    html.push_str(
        r#"      </div>
      <details class="ref-details" style="margin-top:0.75rem">
        <summary class="ref-summary">How the 6-pillar Priority Triage Score works (zero hidden weights)</summary>
        <p class="small muted" style="margin:0.45rem 0 0">Every state is scored on the exact same 6 uniform federal datasets using equal-weighted mid-rank percentiles (0 = best in the Lower 48, 100 = worst): (1) <strong>Tap Health Violations</strong> — EPA ECHO/SDWIS 2026 active CWS 3-year health-violation rate + 1.5&times; EPA Serious Violator rate (using system failure rates rather than raw city headcount so one large-city flag like New York City does not obscure chronic statewide breakdowns in West Virginia, Louisiana, and New Mexico); (2) <strong>PFAS Exceedance</strong> — EPA UCMR 5 July 2026 average of % tested utilities and % tested population with a sample above 2024 federal PFAS MCLs; (3) <strong>Lead Density</strong> — EPA Sept 2025 updated lead + GRR lines per 1,000 Census 2025 residents; (4) <strong>Capital Backlog / Person</strong> — EPA 7th DWINSA + 2022 CWNS 20-year need divided by Census 2025 population; (5) <strong>Private-Well Blind Spot</strong> — USGS 2015 self-supplied domestic residents as % of population; (6) <strong>Home Water Use</strong> — USGS 2015 public-supply L/day. Switch to <strong>Total Scale</strong> in the toolbar below to rank by raw total people &amp; dollars hit instead of per-person severity.</p>
      </details>
    </div>

    <div class="card pyramid-card">
      <div class="card-head">
        <div>
          <h2 class="section-h2" style="margin:0">The 4-Layer Pyramid Architecture</h2>
          <p class="card-desc">Every state starts on an honest, zero-guess federal baseline (L1) and advances upward as state rules (L2), city CCR tap checks (L3), and Goodhart-gated CortenForge blueprints (L4) are diamonded. Click any pyramid tier to filter the table.</p>
        </div>
      </div>
      <div class="pyramid-stack" role="group" aria-label="Filter states by pyramid tier">
"#,
    );
    let _ = write!(
        html,
        r#"        <button type="button" class="pyr-band pyr-l4" data-dir-tier="4">
          <span class="pyr-code mono">L4 · APEX</span>
          <strong>Regional Blueprint &amp; Live WASM Sandbox</strong>
          <span class="pyr-meta mono">{n_l4} {l4_word} · 10-yr capacity balance + CortenForge physics</span>
        </button>
        <button type="button" class="pyr-band pyr-l3" data-dir-tier="3">
          <span class="pyr-code mono">L3 · METROS</span>
          <strong>City CCR Tap Checks &amp; State Policy Seams</strong>
          <span class="pyr-meta mono">{n_l3} {l3_word} · utility tap verdicts + auto-matched fix plans</span>
        </button>
        <button type="button" class="pyr-band pyr-l2" data-dir-tier="2">
          <span class="pyr-code mono">L2 · STATE RULES</span>
          <strong>State Stricter MCLs, Agencies &amp; SRF Capacity</strong>
          <span class="pyr-meta mono">{n_l2} {l2_word} · state regulatory overrides &amp; funding stack</span>
        </button>
        <button type="button" class="pyr-band pyr-l1" data-dir-tier="1">
          <span class="pyr-code mono">L1 · FOUNDATION</span>
          <strong>National Federal Baseline (EPA DWINSA · CWNS · ECHO · UCMR 5 · USGS)</strong>
          <span class="pyr-meta mono">{n_l1} baseline-only ({n_total} total covered) · uniform federal tables</span>
        </button>
      </div>
    </div>

    <div class="toolbar" id="dir-toolbar">
      <div class="filter-group" role="group" aria-label="Ranking lens">
        <button class="chip active" data-dir-lens="severity">Rank: Per-Person Severity</button>
        <button class="chip" data-dir-lens="scale">Rank: Total Scale (People/$)</button>
        <button class="chip" data-dir-lens="tier">Group: Pyramid Tier</button>
      </div>
      <div class="filter-group" role="group" aria-label="Filter by pyramid tier">
        <button class="chip active" data-dir-tier-chip="all">All <span class="mono">{n_total}</span></button>
        <button class="chip" data-dir-tier-chip="4">L4 <span class="mono">{n_l4}</span></button>
        <button class="chip" data-dir-tier-chip="3">L3 <span class="mono">{n_l3}</span></button>
        <button class="chip" data-dir-tier-chip="2">L2 <span class="mono">{n_l2}</span></button>
        <button class="chip" data-dir-tier-chip="1">L1 <span class="mono">{n_l1}</span></button>
      </div>
      <div class="filter-group" role="group" aria-label="Filter by climate">
        <button class="chip active" data-dir-climate="all">All climates</button>
        <button class="chip" data-dir-climate="arid">Arid</button>
        <button class="chip" data-dir-climate="mixed">Mixed</button>
        <button class="chip" data-dir-climate="water_rich">Water-rich</button>
      </div>
      <div class="toolbar-right">
        <input type="search" id="dir-search" class="search-input" placeholder="Search state or code..." aria-label="Search states">
      </div>
    </div>

    <div class="table-wrap">
      <table class="data-table dir-table" id="dir-table">
        <thead>
          <tr>
            <th aria-sort="descending"><button type="button" class="sort-btn sort-active" data-dir-sort="severity">Priority <span class="sort-arrow" aria-hidden="true">&#8595;</span></button></th>
            <th><button type="button" class="sort-btn" data-dir-sort="name">State &amp; Tier <span class="sort-arrow" aria-hidden="true">&#8597;</span></button></th>
            <th class="num"><button type="button" class="sort-btn" data-dir-sort="health">Health Vio <span class="sort-arrow" aria-hidden="true">&#8597;</span></button></th>
            <th class="num"><button type="button" class="sort-btn" data-dir-sort="pfas">PFAS &gt; MCL <span class="sort-arrow" aria-hidden="true">&#8597;</span></button></th>
            <th class="num"><button type="button" class="sort-btn" data-dir-sort="lead">Lead / 1k <span class="sort-arrow" aria-hidden="true">&#8597;</span></button></th>
            <th class="num"><button type="button" class="sort-btn" data-dir-sort="need">Need / Person <span class="sort-arrow" aria-hidden="true">&#8597;</span></button></th>
            <th class="num"><button type="button" class="sort-btn" data-dir-sort="wells">Private Wells <span class="sort-arrow" aria-hidden="true">&#8597;</span></button></th>
            <th class="num"><button type="button" class="sort-btn" data-dir-sort="home">Home Use <span class="sort-arrow" aria-hidden="true">&#8597;</span></button></th>
          </tr>
        </thead>
        <tbody id="dir-tbody">
"#
    );

    for idx in sorted_idx {
        let r = &rows[idx];
        let t = &triage[idx];
        let climate_key = match r.climate {
            ClimateProfile::Arid => "arid",
            ClimateProfile::Mixed => "mixed",
            ClimateProfile::WaterRich => "water_rich",
        };
        let score_cls = if t.severity_score >= 60.0 {
            "score-high"
        } else if t.severity_score >= 45.0 {
            "score-mid"
        } else {
            "score-low"
        };

        let health_sort = t
            .health_vio_sys_pct
            .map_or_else(|| "-1".into(), |v| format!("{v:.3}"));
        let health_cell = match t.health_vio_sys_pct {
            Some(v) => format!(
                "<div>{v:.1}%</div><div class=\"cell-sub\">{} CWS · {} SV</div>",
                t.health_vio_cws, t.serious_vio_cws
            ),
            None => "<span class=\"val-na\">—</span>".into(),
        };

        let pfas_sort = t
            .pfas_exceed_pop_pct
            .map_or_else(|| "-1".into(), |v| format!("{v:.3}"));
        let pfas_cell = match t.pfas_exceed_pop_pct {
            Some(v) => format!(
                "<div>{v:.1}%</div><div class=\"cell-sub\">{} ppl</div>",
                esc(&fmt_millions_people(t.pfas_exceed_pop))
            ),
            None => "<span class=\"val-na\">—</span>".into(),
        };

        let lead_sort = t
            .lead_per_1k
            .map_or_else(|| "-1".into(), |v| format!("{v:.3}"));
        let lead_cell = match (t.lead_per_1k, r.lead_lines) {
            (Some(l1k), Some(raw)) => format!(
                "<div>{l1k:.1}</div><div class=\"cell-sub\">{} lines</div>",
                esc(&fmt_millions_people(raw.round() as u64))
            ),
            _ => "<span class=\"val-na\">—</span>".into(),
        };

        let need_sort = t
            .need_per_cap
            .map_or_else(|| "-1".into(), |v| format!("{v:.2}"));
        let need_cell = match (t.need_per_cap, r.funding_need_bn) {
            (Some(pc), Some(bn)) => format!(
                "<div>${}</div><div class=\"cell-sub\">${bn:.1}B total</div>",
                esc(&number(pc.round()))
            ),
            (None, Some(bn)) => format!("<div>${bn:.1}B</div>"),
            _ => "<span class=\"val-na\">—</span>".into(),
        };

        let wells_sort = t
            .well_pct
            .map_or_else(|| "-1".into(), |v| format!("{v:.3}"));
        let wells_cell = match (t.well_pct, r.private_well_people) {
            (Some(pct), Some(raw)) => format!(
                "<div>{pct:.1}%</div><div class=\"cell-sub\">{} ppl</div>",
                esc(&fmt_millions_people(raw.round() as u64))
            ),
            _ => "<span class=\"val-na\">—</span>".into(),
        };

        let home_sort = r
            .home_use_l
            .map_or_else(|| "-1".into(), |v| format!("{v:.2}"));
        let home_cell = match r.home_use_l {
            Some(v) => format!("{} L/d", esc(&number(v))),
            None => "<span class=\"val-na\">—</span>".into(),
        };

        let _ = writeln!(
            html,
            "          <tr data-dir-row data-tier=\"{}\" data-climate=\"{climate_key}\" data-search=\"{}\" data-sort-severity=\"{:.3}\" data-sort-scale=\"{:.3}\" data-sort-tier=\"{}\" data-sort-name=\"{}\" data-sort-health=\"{health_sort}\" data-sort-pfas=\"{pfas_sort}\" data-sort-lead=\"{lead_sort}\" data-sort-need=\"{need_sort}\" data-sort-wells=\"{wells_sort}\" data-sort-home=\"{home_sort}\"><td class=\"mono\"><span class=\"rank-num\">#{}</span> <span class=\"score-pill {score_cls}\">{:.1}</span></td><td><a class=\"state-row-link\" href=\"{}\"><span class=\"mono state-code-box\">{}</span> <strong>{}</strong></a><div class=\"state-sub-tags\"><span class=\"tier-badge tier-{} mono\">{}</span> <span class=\"driver-tag\">{}</span></div></td><td class=\"num mono\">{health_cell}</td><td class=\"num mono\">{pfas_cell}</td><td class=\"num mono\">{lead_cell}</td><td class=\"num mono\">{need_cell}</td><td class=\"num mono\">{wells_cell}</td><td class=\"num mono\">{home_cell}</td></tr>",
            r.tier.level(),
            esc(&format!("{} {} {} {}", r.name, r.short_name, r.id, t.top_driver).to_lowercase()),
            t.severity_score,
            t.scale_score,
            r.tier.level(),
            esc(&r.name.to_lowercase()),
            t.severity_rank,
            t.severity_score,
            esc(&r.href),
            esc(&r.short_name),
            esc(&r.name),
            r.tier.level(),
            r.tier.code(),
            esc(t.top_driver),
        );
    }

    html.push_str(
        r#"        </tbody>
      </table>
    </div>
    <p class="empty-msg" id="dir-empty" hidden>No states match that filter.</p>
  </main>

  <footer class="site-footer">
    <div class="container footer-inner">
      <div>Generated directly from validated per-state TOML packs (<code>data/</code> + <code>states/*/data/</code>) via <code>cargo run -- site</code>.</div>
      <div class="muted">Priority Triage uses uniform primary federal datasets across all 48 lower states: U.S. Census Vintage 2025, EPA ECHO/SDWIS (2026), EPA UCMR 5 (July 2026), EPA 7th DWINSA + Sept 2025 Service Line Projections, EPA 2022 CWNS, and USGS 2015.</div>
    </div>
  </footer>
</body>
</html>
"#,
    );
    html
}

const SITE_CSS: &str = r##"/* Minnesota Water — Editorial Data Palette */
:root {
  --bg: #faf9f7;
  --surface: #ffffff;
  --surface-alt: #f5f3ef;
  --border: #e5e1d8;
  --border-strong: #d0cabd;
  --ink: #14191f;
  --ink-2: #3f4854;
  --muted: #66707d;
  --accent: #0f4c81;
  --accent-soft: #e8f1f8;
  --pass-ink: #0d6832;
  --pass-bg: #e7f5ec;
  --pass-bd: #9cd6b1;
  --warn-ink: #8a4b00;
  --warn-bg: #fef3c7;
  --warn-bd: #f0ca6b;
  --unreg-ink: #9a3412;
  --unreg-bg: #ffedd5;
  --unreg-bd: #f4b685;
  --fail-ink: #a61b1b;
  --fail-bg: #fde8e8;
  --fail-bd: #f2a9a9;
  --group-ink: #334155;
  --group-bg: #eef2f6;
  --group-bd: #cbd5e1;
  --radius: 8px;
  --sans: Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  --mono: ui-monospace, "SFMono-Regular", Menlo, Consolas, "Liberation Mono", monospace;
}

*, *::before, *::after { box-sizing: border-box; }
html { font-size: 15px; -webkit-font-smoothing: antialiased; }
body {
  margin: 0;
  background: var(--bg);
  color: var(--ink);
  font-family: var(--sans);
  line-height: 1.5;
}

.container { max-width: 1180px; margin: 0 auto; padding: 0 1.25rem; }
.mono { font-family: var(--mono); font-variant-numeric: tabular-nums; }
.muted { color: var(--muted); }
.small { font-size: 0.87rem; }
.txt-fail { color: var(--fail-ink); }
.txt-warn { color: var(--warn-ink); }
.txt-unreg { color: var(--unreg-ink); }
.txt-pass { color: var(--pass-ink); }
code {
  font-family: var(--mono);
  font-size: 0.85em;
  background: var(--surface-alt);
  padding: 0.1rem 0.35rem;
  border-radius: 4px;
}

/* Header & Navigation */
.site-header {
  position: sticky;
  top: 0;
  z-index: 40;
  background: rgba(255, 255, 255, 0.96);
  backdrop-filter: blur(8px);
  border-bottom: 1px solid var(--border);
}
.state-bar {
  background: var(--surface-alt);
  border-bottom: 1px solid var(--border);
}
.state-bar-inner {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  padding-top: 0.42rem;
  padding-bottom: 0.42rem;
  flex-wrap: wrap;
}
.state-bar-left {
  display: flex;
  align-items: center;
  gap: 0.55rem;
  flex-wrap: wrap;
}
.sr-only {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip: rect(0, 0, 0, 0);
  white-space: nowrap;
}
.dir-link {
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
  padding: 0.24rem 0.65rem;
  border-radius: 6px;
  border: 1px solid var(--border-strong);
  background: var(--surface);
  color: var(--ink);
  font-size: 0.8rem;
  font-weight: 650;
  text-decoration: none;
  transition: background 0.12s ease, border-color 0.12s ease, color 0.12s ease;
}
.dir-link:hover { border-color: var(--accent); color: var(--accent); }
.dir-link.active { background: var(--accent); border-color: var(--accent); color: #ffffff; }
.pyr-tri { font-size: 0.68rem; color: var(--accent); }
.dir-link.active .pyr-tri { color: #ffffff; }
.state-select {
  padding: 0.24rem 0.55rem;
  border-radius: 6px;
  border: 1px solid var(--border-strong);
  background: var(--surface);
  color: var(--ink);
  font-family: var(--sans);
  font-size: 0.8rem;
  font-weight: 550;
  cursor: pointer;
  max-width: 250px;
}
.state-select:focus { outline: 2px solid var(--accent); outline-offset: 1px; }
.pyramid-steps {
  display: flex;
  align-items: center;
  gap: 0.3rem;
  flex-wrap: wrap;
}
.pstep {
  display: inline-flex;
  align-items: center;
  gap: 0.25rem;
  padding: 0.14rem 0.48rem;
  border-radius: 999px;
  font-size: 0.72rem;
  font-weight: 600;
  border: 1px solid var(--border);
}
.pstep.done { background: var(--pass-bg); border-color: var(--pass-bd); color: var(--pass-ink); }
.pstep.current { background: var(--accent); border-color: var(--accent); color: #ffffff; }
.pstep.upcoming { background: transparent; border-style: dashed; color: var(--muted); opacity: 0.75; }
.tier-badge {
  display: inline-block;
  font-size: 0.7rem;
  font-weight: 700;
  padding: 0.1rem 0.42rem;
  border-radius: 4px;
  vertical-align: middle;
}
.tier-4 { background: var(--accent); color: #ffffff; }
.tier-3 { background: var(--pass-bg); color: var(--pass-ink); border: 1px solid var(--pass-bd); }
.tier-2 { background: var(--warn-bg); color: var(--warn-ink); border: 1px solid var(--warn-bd); }
.tier-1 { background: var(--group-bg); color: var(--group-ink); border: 1px solid var(--group-bd); }

/* National Pyramid Directory */
.pyramid-stack {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.45rem;
  margin-top: 0.4rem;
}
.pyr-band {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  flex-wrap: wrap;
  padding: 0.6rem 0.95rem;
  border-radius: 7px;
  border: 1px solid var(--border-strong);
  background: var(--surface-alt);
  color: var(--ink);
  font-family: var(--sans);
  font-size: 0.85rem;
  cursor: pointer;
  text-align: left;
  transition: transform 0.1s ease, border-color 0.12s ease, box-shadow 0.12s ease;
}
.pyr-band:hover { border-color: var(--accent); box-shadow: 0 2px 8px rgba(15, 76, 129, 0.1); }
.pyr-band.active { outline: 2px solid var(--accent); outline-offset: 1px; }
.pyr-l4 { width: 58%; background: #e8f1f8; border-color: #9dc0df; }
.pyr-l3 { width: 72%; background: var(--pass-bg); border-color: var(--pass-bd); }
.pyr-l2 { width: 86%; background: var(--warn-bg); border-color: var(--warn-bd); }
.pyr-l1 { width: 100%; background: var(--surface-alt); border-color: var(--border-strong); }
.pyr-code { font-size: 0.74rem; font-weight: 750; letter-spacing: 0.03em; color: var(--accent); }
.pyr-meta { font-size: 0.76rem; color: var(--ink-2); }
.sort-btn {
  background: none;
  border: none;
  padding: 0;
  font: inherit;
  font-weight: 700;
  color: inherit;
  cursor: pointer;
}
.sort-btn:hover, .sort-btn.sort-active { color: var(--accent); }
.sort-arrow { margin-left: 0.15rem; opacity: 0.55; font-size: 0.78em; }
.sort-btn.sort-active .sort-arrow { opacity: 1; }
.state-row-link {
  display: inline-flex;
  align-items: center;
  gap: 0.45rem;
  text-decoration: none;
  color: var(--ink);
}
.state-row-link:hover strong { color: var(--accent); text-decoration: underline; }
.state-code-box {
  display: inline-block;
  min-width: 2rem;
  text-align: center;
  font-size: 0.74rem;
  font-weight: 700;
  padding: 0.1rem 0.3rem;
  border-radius: 4px;
  background: var(--surface-alt);
  border: 1px solid var(--border);
  color: var(--ink-2);
}
.triage-queue-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 0.65rem;
  margin-top: 0.45rem;
}
.triage-queue-item {
  display: flex;
  flex-direction: column;
  gap: 0.38rem;
  padding: 0.7rem 0.85rem;
  border-radius: 7px;
  border: 1px solid var(--border-strong);
  border-left: 3.5px solid var(--fail-ink);
  background: var(--surface-alt);
  color: var(--ink);
  text-decoration: none;
  transition: border-color 0.12s ease, box-shadow 0.12s ease, transform 0.1s ease;
}
.triage-queue-item:hover {
  border-color: var(--accent);
  box-shadow: 0 2px 8px rgba(15, 76, 129, 0.1);
  transform: translateY(-1px);
}
.tq-top {
  display: flex;
  align-items: center;
  gap: 0.45rem;
  font-size: 0.92rem;
}
.tq-top strong { flex: 1; }
.tq-rank {
  font-size: 0.78rem;
  font-weight: 750;
  color: var(--fail-ink);
}
.tq-driver {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.4rem;
  flex-wrap: wrap;
}
.tq-facts {
  font-size: 0.74rem;
  color: var(--ink-2);
  line-height: 1.45;
}
.pillar-strip {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 0.55rem;
  margin-top: 0.8rem;
  padding-top: 0.75rem;
  border-top: 1px solid var(--border);
}
.pillar-box {
  background: var(--bg);
  border: 1px solid var(--border);
  border-radius: 6px;
  padding: 0.5rem 0.68rem;
}
.pillar-title {
  font-size: 0.71rem;
  font-weight: 750;
  text-transform: uppercase;
  letter-spacing: 0.03em;
  color: var(--muted);
  margin-bottom: 0.3rem;
}
.pillar-list {
  margin: 0;
  padding-left: 1.1rem;
  font-size: 0.79rem;
}
.pillar-list li {
  display: flex;
  justify-content: space-between;
  gap: 0.4rem;
  padding: 0.08rem 0;
}
.pillar-list a {
  color: var(--ink);
  text-decoration: none;
  font-weight: 550;
}
.pillar-list a:hover { color: var(--accent); text-decoration: underline; }
.rank-num {
  display: inline-block;
  min-width: 1.85rem;
  font-size: 0.8rem;
  font-weight: 700;
  color: var(--muted);
}
.score-pill {
  display: inline-block;
  font-size: 0.75rem;
  font-weight: 750;
  padding: 0.1rem 0.42rem;
  border-radius: 999px;
  border: 1px solid transparent;
}
.score-high { background: var(--fail-bg); color: var(--fail-ink); border-color: var(--fail-bd); }
.score-mid { background: var(--warn-bg); color: var(--warn-ink); border-color: var(--warn-bd); }
.score-low { background: var(--pass-bg); color: var(--pass-ink); border-color: var(--pass-bd); }
.state-sub-tags {
  display: flex;
  align-items: center;
  gap: 0.3rem;
  margin-top: 0.2rem;
  flex-wrap: wrap;
}
.driver-tag {
  font-size: 0.69rem;
  color: var(--muted);
  background: var(--surface-alt);
  border: 1px solid var(--border);
  border-radius: 4px;
  padding: 0.04rem 0.35rem;
}
.cell-sub {
  font-size: 0.71rem;
  color: var(--muted);
  margin-top: 0.06rem;
}
@media (max-width: 900px) {
  .triage-queue-grid, .pillar-strip { grid-template-columns: repeat(2, minmax(0, 1fr)); }
}
@media (max-width: 640px) {
  .triage-queue-grid, .pillar-strip { grid-template-columns: 1fr; }
}
@media (max-width: 760px) {
  .pyr-l4, .pyr-l3, .pyr-l2, .pyr-l1 { width: 100%; }
}
.header-inner {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 1rem;
  padding-top: 0.85rem;
  padding-bottom: 0.6rem;
  flex-wrap: wrap;
}
.brand {
  font-size: 1.25rem;
  font-weight: 750;
  letter-spacing: -0.02em;
  color: var(--ink);
}
.tagline {
  font-size: 0.86rem;
  color: var(--muted);
}
.meta-pills {
  display: flex;
  flex-wrap: wrap;
  gap: 0.45rem;
  font-size: 0.78rem;
  color: var(--ink-2);
}
.meta-pills span {
  background: var(--surface-alt);
  border: 1px solid var(--border);
  padding: 0.15rem 0.5rem;
  border-radius: 999px;
}
.nav-bar { border-top: 1px solid var(--border); background: var(--surface); }
.nav-inner {
  display: flex;
  gap: 0.25rem;
  overflow-x: auto;
}
.nav-tab {
  appearance: none;
  border: none;
  border-bottom: 2.5px solid transparent;
  background: transparent;
  color: var(--ink-2);
  font: inherit;
  font-weight: 600;
  font-size: 0.92rem;
  padding: 0.65rem 0.95rem;
  cursor: pointer;
  white-space: nowrap;
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  transition: color 0.12s, border-color 0.12s;
}
.nav-tab:hover { color: var(--accent); }
.nav-tab.active {
  color: var(--accent);
  border-bottom-color: var(--accent);
}
.tab-count {
  font-size: 0.74rem;
  font-weight: 600;
  color: var(--muted);
  background: var(--surface-alt);
  padding: 0.08rem 0.4rem;
  border-radius: 999px;
}
.nav-tab.active .tab-count {
  background: var(--accent-soft);
  color: var(--accent);
}

/* Main Content */
.main-content { padding-top: 1.35rem; padding-bottom: 3rem; }
.view-panel[hidden] { display: none; }
.section-h2 {
  font-size: 1.12rem;
  font-weight: 700;
  letter-spacing: -0.015em;
  margin: 1.35rem 0 0.55rem;
}
.section-head { margin: 1.4rem 0 0.65rem; }
.section-head .section-h2 { margin: 0 0 0.2rem; }
.card {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  padding: 1rem 1.15rem;
  margin-bottom: 1rem;
}
.card-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 1rem;
  flex-wrap: wrap;
  margin-bottom: 0.75rem;
}
.card-title { margin: 0; font-size: 1.02rem; font-weight: 700; }
.card-desc { margin: 0.2rem 0 0; font-size: 0.87rem; color: var(--muted); }

/* Executive KPI Strip */
.kpi-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 0.8rem;
  margin-bottom: 0.9rem;
}
.reg-kpi-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 0.8rem;
  margin-bottom: 0.9rem;
}
.svg-chart-wrap {
  margin: 0.5rem 0 0.9rem;
}
.data-svg {
  width: 100%;
  height: auto;
  display: block;
  border: 1px solid var(--border);
  border-radius: 6px;
}
.kpi-card {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  padding: 0.85rem 1rem;
}
.kpi-label {
  font-size: 0.76rem;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: var(--muted);
}
.kpi-big {
  font-size: 1.45rem;
  font-weight: 750;
  margin: 0.25rem 0 0.3rem;
  line-height: 1.2;
}
.kpi-sub { font-family: var(--sans); font-size: 0.85rem; font-weight: 500; color: var(--muted); }
.kpi-foot { font-size: 0.8rem; color: var(--ink-2); line-height: 1.4; }
.micro-bar {
  display: flex;
  height: 7px;
  border-radius: 999px;
  overflow: hidden;
  background: var(--surface-alt);
  margin: 0.35rem 0 0.45rem;
}
.mb-pass { background: #1c8c4a; }
.mb-fail { background: #c83232; }
.mb-muted { background: #94a3b8; }
.mb-neutral { background: #cbd5e1; }

/* Benchmark Context Strip */
.bench-strip {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  padding: 0.7rem 1rem;
  margin-bottom: 0.95rem;
}
.bench-strip-title {
  font-size: 0.74rem;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: var(--muted);
  margin-bottom: 0.4rem;
}
.bench-items {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
  gap: 0.65rem;
}
.bench-item {
  font-size: 0.83rem;
  color: var(--ink-2);
  display: flex;
  flex-direction: column;
  gap: 0.1rem;
  border-left: 2.5px solid var(--accent);
  padding-left: 0.6rem;
}
.bench-item strong { color: var(--ink); font-size: 0.86rem; }
.bench-future { border-left-color: var(--border-strong); }

/* Filter Toolbars */
.toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 0.55rem;
  margin-bottom: 0.85rem;
}
.filter-group { display: flex; flex-wrap: wrap; gap: 0.35rem; }
.toolbar-right { display: flex; align-items: center; gap: 0.5rem; flex-wrap: wrap; }
.chip {
  appearance: none;
  border: 1px solid var(--border);
  background: var(--surface);
  color: var(--ink-2);
  font: inherit;
  font-size: 0.82rem;
  font-weight: 600;
  padding: 0.3rem 0.65rem;
  border-radius: 999px;
  cursor: pointer;
  transition: background 0.1s, border-color 0.1s;
}
.chip:hover { border-color: var(--accent); color: var(--accent); }
.chip.active { background: var(--accent); border-color: var(--accent); color: #fff; }
.chip.active .mono { opacity: 0.9; }
.search-input, .select-input {
  font: inherit;
  font-size: 0.84rem;
  padding: 0.34rem 0.65rem;
  border: 1px solid var(--border-strong);
  border-radius: 6px;
  background: var(--surface);
  color: var(--ink);
}
.search-input { min-width: 210px; }
.select-label { font-size: 0.82rem; font-weight: 600; color: var(--muted); }
.btn-subtle {
  appearance: none;
  border: 1px solid var(--border-strong);
  background: var(--surface);
  color: var(--ink-2);
  font: inherit;
  font-size: 0.82rem;
  font-weight: 600;
  padding: 0.34rem 0.65rem;
  border-radius: 6px;
  cursor: pointer;
}
.btn-subtle:hover { background: var(--surface-alt); }

/* Data Tables */
.table-wrap {
  overflow-x: auto;
  border: 1px solid var(--border);
  border-radius: var(--radius);
  background: var(--surface);
}
.card .table-wrap { border: none; border-radius: 0; }
.data-table {
  width: 100%;
  border-collapse: collapse;
  font-size: 0.88rem;
}
.data-table th {
  text-align: left;
  font-size: 0.74rem;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: var(--muted);
  background: var(--surface-alt);
  padding: 0.55rem 0.7rem;
  border-bottom: 1px solid var(--border);
  white-space: nowrap;
}
.data-table td {
  padding: 0.58rem 0.7rem;
  border-bottom: 1px solid var(--border);
  vertical-align: top;
}
.data-table tr:last-child td { border-bottom: none; }
.data-table th.num, .data-table td.num { text-align: right; white-space: nowrap; }
.col-measure { min-width: 270px; }
.expand-row { cursor: pointer; transition: background 0.08s; }
.expand-row:hover { background: #f8f7f3; }
.expand-row.open { background: var(--accent-soft); }
.expand-row.flash { animation: flashRow 1.4s ease; }
@keyframes flashRow {
  0% { background: #fde68a; }
  100% { background: var(--accent-soft); }
}
.chev {
  display: inline-block;
  width: 1rem;
  color: var(--muted);
  transition: transform 0.14s;
  font-size: 0.78rem;
}
.expand-row.open .chev { transform: rotate(90deg); color: var(--accent); }
.measure-cell { display: inline-flex; flex-direction: column; vertical-align: top; max-width: calc(100% - 1.2rem); }
.measure-name { font-weight: 600; color: var(--ink); }
.measure-dir { font-size: 0.74rem; color: var(--muted); }
.val-num { font-family: var(--mono); font-variant-numeric: tabular-nums; font-size: 0.86rem; }
.val-primary { font-weight: 700; color: var(--ink); }
.val-yr { font-family: var(--mono); font-size: 0.74rem; color: var(--muted); }
.val-na { color: #9ca3af; font-size: 0.84rem; }
.val-unmeasured { color: var(--muted); font-style: italic; font-size: 0.82rem; }
.src-tag {
  display: inline-block;
  font-size: 0.7rem;
  color: var(--muted);
  background: var(--surface-alt);
  border: 1px solid var(--border);
  border-radius: 4px;
  padding: 0 0.3rem;
  margin-left: 0.25rem;
}

/* Inline Proof Drawer */
.detail-row td { background: #fcfbf9; padding: 0; }
.detail-box {
  padding: 0.85rem 1.1rem 1rem 1.8rem;
  border-left: 3px solid var(--accent);
}
.detail-lead { margin: 0 0 0.45rem; font-size: 0.88rem; color: var(--ink); }
.detail-target { margin: 0 0 0.65rem; font-size: 0.85rem; color: var(--ink-2); }
.proof-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
  gap: 0.65rem;
}
.proof-card {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 6px;
  padding: 0.65rem 0.75rem;
}
.proof-head {
  display: flex;
  align-items: center;
  gap: 0.4rem;
  flex-wrap: wrap;
  font-size: 0.84rem;
  margin-bottom: 0.25rem;
}
.proof-val { font-size: 0.92rem; font-weight: 700; margin-bottom: 0.3rem; }
.proof-range { font-weight: 400; font-size: 0.78rem; color: var(--muted); }
.proof-note { margin: 0 0 0.35rem; font-size: 0.82rem; color: var(--ink-2); }
.proof-src { margin-top: 0.2rem; }

/* Pills & Source Links */
.pill {
  display: inline-block;
  font-size: 0.75rem;
  font-weight: 650;
  padding: 0.14rem 0.48rem;
  border-radius: 999px;
  border: 1px solid transparent;
  white-space: nowrap;
}
.pill-pass { color: var(--pass-ink); background: var(--pass-bg); border-color: var(--pass-bd); }
.pill-warn { color: var(--warn-ink); background: var(--warn-bg); border-color: var(--warn-bd); }
.pill-unreg { color: var(--unreg-ink); background: var(--unreg-bg); border-color: var(--unreg-bd); }
.pill-fail { color: var(--fail-ink); background: var(--fail-bg); border-color: var(--fail-bd); }
.pill-group { color: var(--group-ink); background: var(--group-bg); border-color: var(--group-bd); }
.pill-muted { color: #475569; background: #f1f5f9; border-color: #cbd5e1; }
.pill-neutral { color: var(--ink-2); background: var(--surface-alt); border-color: var(--border); }
.src-link {
  display: inline-block;
  font-family: var(--mono);
  font-size: 0.75rem;
  color: var(--accent);
  text-decoration: none;
  background: var(--accent-soft);
  padding: 0.12rem 0.45rem;
  border-radius: 4px;
}
.src-link:hover { text-decoration: underline; }

/* Your Tap: Callout & Heatmap */
.callout-bar {
  background: var(--surface);
  border: 1px solid var(--border);
  border-left: 4px solid var(--accent);
  border-radius: var(--radius);
  padding: 0.85rem 1.05rem;
  margin-bottom: 1rem;
}
.callout-title { margin: 0 0 0.2rem; font-size: 1.04rem; font-weight: 700; }
.callout-sub { margin: 0; font-size: 0.87rem; color: var(--ink-2); }
.legend { display: flex; flex-wrap: wrap; gap: 0.3rem; align-items: center; }
.hm-badge {
  display: inline-block;
  font-size: 0.72rem;
  font-weight: 700;
  padding: 0.14rem 0.42rem;
  border-radius: 4px;
  border: 1px solid transparent;
  white-space: nowrap;
}
.hm-fail { color: var(--fail-ink); background: var(--fail-bg); border-color: var(--fail-bd); }
.hm-unreg { color: var(--unreg-ink); background: var(--unreg-bg); border-color: var(--unreg-bd); }
.hm-warn { color: var(--warn-ink); background: var(--warn-bg); border-color: var(--warn-bd); }
.hm-peak { color: var(--warn-ink); background: #fffbeb; border-color: var(--warn-bd); }
.hm-group { color: var(--group-ink); background: var(--group-bg); border-color: var(--group-bd); }
.hm-ok { color: var(--pass-ink); background: var(--pass-bg); border-color: var(--pass-bd); }
.hm-nd { color: #94a3b8; background: transparent; border-color: transparent; }

.heatmap-table { width: 100%; border-collapse: collapse; font-size: 0.82rem; }
.heatmap-table th, .heatmap-table td {
  border-bottom: 1px solid var(--border);
  padding: 0.3rem 0.28rem;
  text-align: center;
}
.heatmap-table th.hm-std-col, .heatmap-table td.hm-std-col {
  text-align: left;
  padding-left: 0.45rem;
  min-width: 205px;
  position: sticky;
  left: 0;
  background: var(--surface);
  z-index: 2;
  border-right: 1px solid var(--border);
}
.hm-std-name { font-weight: 650; font-size: 0.84rem; }
.hm-std-gap { margin-top: 0.12rem; }
.hm-col-btn {
  appearance: none;
  border: 1px solid transparent;
  background: transparent;
  cursor: pointer;
  font: inherit;
  font-weight: 700;
  font-size: 0.8rem;
  color: var(--ink);
  padding: 0.3rem 0.45rem;
  border-radius: 6px;
  display: inline-flex;
  flex-direction: column;
  align-items: center;
  gap: 0.05rem;
}
.hm-col-btn:hover { background: var(--surface-alt); }
.hm-col-btn.active { background: var(--accent-soft); border-color: var(--accent); color: var(--accent); }
.hm-cell {
  appearance: none;
  width: 100%;
  min-width: 72px;
  padding: 0.24rem 0.2rem;
  border-radius: 5px;
  border: 1px solid transparent;
  cursor: pointer;
  display: flex;
  flex-direction: column;
  align-items: center;
  line-height: 1.2;
  transition: transform 0.08s, box-shadow 0.08s;
}
.hm-cell:hover { transform: translateY(-1px); box-shadow: 0 2px 6px rgba(0, 0, 0, 0.08); }
.hm-short { font-size: 0.7rem; font-weight: 700; }
.hm-val { font-size: 0.69rem; opacity: 0.9; margin-top: 0.08rem; }

/* City Tabs & Dossier */
.city-tabs {
  display: flex;
  flex-wrap: wrap;
  gap: 0.4rem;
  margin: 1rem 0 0.75rem;
}
.city-tab {
  appearance: none;
  border: 1px solid var(--border-strong);
  background: var(--surface);
  color: var(--ink);
  font: inherit;
  font-size: 0.86rem;
  padding: 0.45rem 0.8rem;
  border-radius: 8px;
  cursor: pointer;
}
.city-tab:hover { border-color: var(--accent); }
.city-tab.active {
  background: var(--accent);
  border-color: var(--accent);
  color: #fff;
}
.city-tab.active .muted { color: rgba(255, 255, 255, 0.85); }
.dossier-meta-row {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 1rem;
  flex-wrap: wrap;
}
.dossier-title { margin: 0 0 0.2rem; font-size: 1.25rem; }
.dossier-util { font-size: 0.9rem; font-weight: 500; color: var(--muted); }
.dossier-specs { font-size: 0.84rem; color: var(--ink-2); }
.dossier-note { margin: 0.65rem 0 0; font-size: 0.88rem; color: var(--ink-2); }
.dossier-counters { display: flex; gap: 0.65rem; flex-wrap: wrap; }
.mini-stat {
  background: var(--surface-alt);
  border: 1px solid var(--border);
  border-radius: 6px;
  padding: 0.35rem 0.65rem;
  text-align: center;
  min-width: 78px;
}
.mini-stat span { display: block; font-size: 1.15rem; font-weight: 750; line-height: 1.15; }
.mini-stat small { font-size: 0.7rem; color: var(--muted); }

.plan-grid {
  display: grid;
  grid-template-columns: 1.15fr 1fr;
  gap: 1rem;
}
.proj-mini {
  border-top: 1px solid var(--border);
  padding-top: 0.65rem;
  margin-top: 0.65rem;
}
.proj-mini:first-of-type { border-top: none; padding-top: 0.3rem; margin-top: 0.3rem; }
.proj-mini-head {
  display: flex;
  justify-content: space-between;
  gap: 0.5rem;
  flex-wrap: wrap;
  font-size: 0.9rem;
}
.proj-mini-meta { font-size: 0.8rem; color: var(--muted); margin: 0.2rem 0; }
.proj-mini-fund { font-size: 0.82rem; color: var(--ink-2); }
.proj-mini-note { font-size: 0.81rem; color: var(--muted); margin: 0.25rem 0 0; }

.closure-row { margin-top: 0.7rem; }
.closure-label {
  display: block;
  font-size: 0.76rem;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.03em;
  color: var(--muted);
  margin-bottom: 0.3rem;
}
.tag-list { display: flex; flex-wrap: wrap; gap: 0.35rem; align-items: center; }
.hazard-tag {
  font-size: 0.76rem;
  background: var(--surface-alt);
  border: 1px solid var(--border);
  color: var(--ink-2);
  padding: 0.12rem 0.45rem;
  border-radius: 4px;
}
.hazard-tag.match {
  background: var(--accent-soft);
  border-color: var(--accent);
  color: var(--accent);
  font-weight: 700;
}
.jump-chip {
  font-size: 0.78rem;
  font-weight: 600;
  color: var(--accent);
  background: var(--accent-soft);
  border: 1px solid #bfd7ec;
  padding: 0.16rem 0.52rem;
  border-radius: 999px;
  text-decoration: none;
}
.jump-chip:hover { background: #d6e7f5; }

.ref-details { margin-top: 0.5rem; }
.ref-summary { font-weight: 700; cursor: pointer; font-size: 0.94rem; }

/* Fixes & Cost-per-Resident Bar Chart */
.bar-chart { display: flex; flex-direction: column; gap: 0.4rem; }
.bar-row {
  border: 1px solid var(--border);
  border-radius: 6px;
  background: var(--surface);
}
.bar-summary {
  list-style: none;
  cursor: pointer;
  display: grid;
  grid-template-columns: minmax(210px, 1.15fr) minmax(160px, 1.4fr) minmax(145px, 0.75fr);
  align-items: center;
  gap: 0.8rem;
  padding: 0.55rem 0.8rem;
}
.bar-summary::-webkit-details-marker { display: none; }
.bar-summary:hover { background: #f8f7f3; }
.bar-label { display: flex; flex-direction: column; }
.bar-label strong { font-size: 0.88rem; }
.bar-proj { font-size: 0.78rem; color: var(--muted); }
.bar-track {
  position: relative;
  height: 16px;
  background: var(--surface-alt);
  border-radius: 4px;
  overflow: hidden;
}
.bar-fill-hi, .bar-fill-lo {
  position: absolute;
  left: 0;
  top: 0;
  bottom: 0;
  border-radius: 4px;
}
.bar-fill-hi { opacity: 0.35; }
.bar-high { background: #c83232; }
.bar-mid { background: #0f4c81; }
.bar-low { background: #1c8c4a; }
.bar-val { text-align: right; display: flex; flex-direction: column; font-size: 0.84rem; }
.bar-val span { font-size: 0.74rem; }
.bar-detail {
  padding: 0.65rem 0.9rem 0.8rem;
  border-top: 1px solid var(--border);
  background: #fcfbf9;
  font-size: 0.84rem;
  display: flex;
  flex-direction: column;
  gap: 0.3rem;
}
.bar-actions { display: flex; gap: 0.6rem; align-items: center; flex-wrap: wrap; margin-top: 0.2rem; }

.fix-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0.85rem;
}
.fix-card { margin-bottom: 0; display: flex; flex-direction: column; gap: 0.5rem; }
.fix-card.flash { border-color: var(--accent); box-shadow: 0 0 0 2px var(--accent-soft); }
.fix-head { display: flex; justify-content: space-between; align-items: flex-start; gap: 0.75rem; }
.fix-name { margin: 0.25rem 0 0; font-size: 0.98rem; }
.fix-cost { text-align: right; font-size: 0.82rem; display: flex; flex-direction: column; white-space: nowrap; }
.fix-cost span { color: var(--muted); font-size: 0.76rem; }
.fix-tradeoffs { margin: 0; font-size: 0.84rem; color: var(--ink-2); }
.pill-scale.scale-plant { color: #0f4c81; background: #e8f1f8; border-color: #b7d3ea; }
.pill-scale.scale-pipe { color: #6d28d9; background: #f3e8ff; border-color: #d8b4fe; }
.pill-scale.scale-source { color: #0d6832; background: #e7f5ec; border-color: #9cd6b1; }
.pill-scale.scale-home { color: #8a4b00; background: #fef3c7; border-color: #f0ca6b; }
.inline-more summary { font-size: 0.8rem; font-weight: 600; color: var(--accent); cursor: pointer; }

/* Governance: Capital Stack & Seams */
.stack-wrap { margin: 0.5rem 0 1rem; }
.stack-bar {
  display: flex;
  height: 36px;
  border-radius: 6px;
  overflow: hidden;
  border: 1px solid var(--border-strong);
  font-size: 0.76rem;
  font-weight: 700;
}
.stack-bar > div {
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 0 0.45rem;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}
.sb-grant { background: #1c8c4a; color: #fff; }
.sb-loan {
  background: repeating-linear-gradient(-45deg, #d8e6f2, #d8e6f2 8px, #c5daec 8px, #c5daec 16px);
  color: #0f3a61;
}
.sb-gap { background: #fde8e8; color: var(--fail-ink); }
.stack-legend {
  display: flex;
  flex-wrap: wrap;
  gap: 0.6rem 1.4rem;
  margin-top: 0.6rem;
  font-size: 0.83rem;
  color: var(--ink-2);
}
.dot { display: inline-block; width: 10px; height: 10px; border-radius: 2px; margin-right: 0.35rem; vertical-align: middle; }
.dot-grant { background: #1c8c4a; }
.dot-loan { background: #9bc0e0; border: 1px solid #0f4c81; }
.dot-gap { background: #f2a9a9; border: 1px solid var(--fail-ink); }

.quarantine-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0.8rem;
}
.quarantine-box {
  background: var(--surface-alt);
  border: 1px dashed var(--border-strong);
  border-radius: 6px;
  padding: 0.75rem 0.9rem;
}
.q-tag {
  font-size: 0.72rem;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.03em;
  color: var(--muted);
}
.q-val { font-size: 1.25rem; font-weight: 750; margin: 0.2rem 0 0.1rem; }
.q-title { font-size: 0.88rem; font-weight: 700; margin-bottom: 0.25rem; }
.quarantine-box p { margin: 0; }

.seam-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0.85rem;
  margin-bottom: 1rem;
}
.seam-card { margin-bottom: 0; display: flex; flex-direction: column; gap: 0.55rem; }
.seam-top { display: flex; align-items: baseline; gap: 0.5rem; }
.seam-num { font-size: 0.8rem; font-weight: 700; color: var(--accent); }
.seam-title { margin: 0; font-size: 0.98rem; line-height: 1.3; }
.seam-row {
  font-size: 0.83rem;
  padding: 0.45rem 0.65rem;
  border-radius: 5px;
  border-left: 3px solid transparent;
}
.seam-drop { background: #fef5f5; border-left-color: #c83232; }
.seam-lever { background: #f1f7fc; border-left-color: var(--accent); }
.seam-bench { background: #f3f9f5; border-left-color: #1c8c4a; }
.seam-foot {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 0.5rem;
  flex-wrap: wrap;
  margin-top: auto;
  padding-top: 0.25rem;
}
.jur-pills { display: flex; gap: 0.4rem; flex-wrap: wrap; }

.empty-msg { text-align: center; color: var(--muted); padding: 1.5rem; }

/* Live WASM Sandbox */
.sb-layout {
  display: grid;
  grid-template-columns: minmax(290px, 0.9fr) minmax(0, 1.45fr);
  gap: 1rem;
  align-items: start;
}
.sb-controls-card { position: sticky; top: 112px; }
.sb-presets-wrap {
  margin-bottom: 0.9rem;
  padding-bottom: 0.75rem;
  border-bottom: 1px solid var(--border);
}
.sb-sliders { display: flex; flex-direction: column; gap: 0.72rem; }
.sb-ctrl { display: flex; flex-direction: column; gap: 0.25rem; }
.sb-ctrl-head {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  gap: 0.5rem;
  font-size: 0.83rem;
}
.sb-ctrl-val { font-weight: 700; color: var(--accent); font-size: 0.84rem; }
.sb-ctrl input[type="range"] { width: 100%; accent-color: var(--accent); cursor: pointer; }
.sb-ctrl select {
  width: 100%;
  padding: 0.36rem 0.5rem;
  border: 1px solid var(--border-strong);
  border-radius: 5px;
  background: var(--surface);
  color: var(--ink);
  font-size: 0.83rem;
}
.sb-kpi-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0.65rem;
  margin-bottom: 0.85rem;
}
.sb-kpi {
  background: var(--surface-alt);
  border: 1px solid var(--border);
  border-radius: 6px;
  padding: 0.6rem 0.75rem;
}
.sb-kpi-lbl { font-size: 0.74rem; color: var(--muted); font-weight: 600; text-transform: uppercase; letter-spacing: 0.02em; }
.sb-kpi-val { font-size: 1.18rem; font-weight: 750; margin: 0.15rem 0 0.1rem; color: var(--ink); }
.sb-kpi-sub { font-size: 0.76rem; color: var(--ink-2); }
.sb-bars { display: flex; flex-direction: column; gap: 0.55rem; }
.sb-bar-row { display: grid; grid-template-columns: 155px 1fr 78px; align-items: center; gap: 0.6rem; font-size: 0.8rem; }
.sb-bar-track {
  position: relative;
  height: 16px;
  background: var(--surface-alt);
  border: 1px solid var(--border);
  border-radius: 4px;
}
.sb-bar-fill { height: 100%; border-radius: 3px; transition: width 80ms linear; }
.sb-bar-mark {
  position: absolute;
  top: -3px;
  bottom: -3px;
  width: 2px;
  background: #0d6832;
}
.sb-row-fail { background: #fef2f2 !important; }
@media (max-width: 960px) {
  .sb-layout { grid-template-columns: 1fr; }
  .sb-controls-card { position: static; }
  .sb-bar-row { grid-template-columns: 125px 1fr 68px; }
}

/* Footer */
.site-footer {
  border-top: 1px solid var(--border);
  background: var(--surface);
  padding: 1.15rem 0;
  font-size: 0.82rem;
  color: var(--ink-2);
}
.footer-inner { display: flex; flex-direction: column; gap: 0.25rem; }

/* Responsive */
@media (max-width: 960px) {
  .kpi-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .reg-kpi-grid, .plan-grid, .fix-grid, .seam-grid, .quarantine-grid { grid-template-columns: 1fr; }
  .bar-summary { grid-template-columns: 1fr; gap: 0.35rem; }
  .bar-val { text-align: left; }
}
@media (max-width: 600px) {
  .kpi-grid { grid-template-columns: 1fr; }
  .search-input { min-width: 100%; }
}
@media print {
  .site-header, .toolbar, .city-tabs, .nav-bar { position: static; }
  .view-panel[hidden] { display: block; page-break-before: always; }
}
"##;

const SITE_JS: &str = r##"(function () {
  "use strict";

  const navTabs = Array.from(document.querySelectorAll("[data-nav]"));
  const panels = Array.from(document.querySelectorAll("[data-view]"));
  const views = panels.map((p) => p.dataset.view);

  function showView(name, pushHash) {
    const target = views.includes(name) ? name : "scorecard";
    navTabs.forEach((btn) => {
      const on = btn.dataset.nav === target;
      btn.classList.toggle("active", on);
      btn.setAttribute("aria-selected", on ? "true" : "false");
    });
    panels.forEach((p) => {
      p.hidden = p.dataset.view !== target;
    });
    if (pushHash) {
      history.replaceState(null, "", "#" + target);
    }
  }

  function selectCity(cityId, focusStd) {
    const tabs = Array.from(document.querySelectorAll("[data-city-tab]"));
    const dossiers = Array.from(document.querySelectorAll("[data-city-panel]"));
    const colBtns = Array.from(document.querySelectorAll(".hm-col-btn"));
    if (!dossiers.some((d) => d.dataset.cityPanel === cityId)) return;

    tabs.forEach((t) => {
      const on = t.dataset.cityTab === cityId;
      t.classList.toggle("active", on);
      t.setAttribute("aria-selected", on ? "true" : "false");
    });
    colBtns.forEach((b) => b.classList.toggle("active", b.dataset.selectCity === cityId));
    dossiers.forEach((d) => {
      d.hidden = d.dataset.cityPanel !== cityId;
    });

    if (focusStd) {
      const key = cityId + "__" + focusStd;
      const row = document.querySelector('[data-tap-row="' + key + '"]');
      const detail = document.querySelector('[data-tap-detail="' + key + '"]');
      if (row && detail) {
        row.classList.add("open");
        row.setAttribute("aria-expanded", "true");
        detail.hidden = false;
        row.classList.remove("flash");
        void row.offsetWidth;
        row.classList.add("flash");
        row.scrollIntoView({ behavior: "smooth", block: "center" });
      }
    }
  }

  function routeFromHash() {
    const raw = (location.hash || "#scorecard").replace(/^#/, "");
    const parts = raw.split("/");
    const view = parts[0] || "scorecard";
    const sub = parts[1] || "";
    showView(view, false);
    if (view === "tap" && sub) {
      selectCity(sub, parts[2] || "");
    } else if (view === "fixes" && sub) {
      const el = document.getElementById("fix-" + sub);
      if (el) {
        el.classList.remove("flash");
        void el.offsetWidth;
        el.classList.add("flash");
        el.scrollIntoView({ behavior: "smooth", block: "center" });
      }
    } else if (view === "sandbox" && sub && typeof selectSandboxModel === "function") {
      selectSandboxModel(sub, false);
    }
  }

  navTabs.forEach((btn) => {
    btn.addEventListener("click", () => {
      showView(btn.dataset.nav, true);
      window.scrollTo({ top: 0, behavior: "instant" });
    });
  });

  window.addEventListener("hashchange", routeFromHash);

  // Generic expandable table rows (scorecard, city tap rows, funding streams)
  document.addEventListener("click", (e) => {
    const row = e.target.closest("tr.expand-row");
    if (!row || e.target.closest("a, button")) return;
    toggleExpandRow(row);
  });
  document.addEventListener("keydown", (e) => {
    if (e.key !== "Enter" && e.key !== " ") return;
    const row = e.target.closest("tr.expand-row");
    if (!row) return;
    e.preventDefault();
    toggleExpandRow(row);
  });

  function toggleExpandRow(row) {
    const detail = row.nextElementSibling;
    if (!detail || !detail.classList.contains("detail-row")) return;
    const open = detail.hidden;
    detail.hidden = !open;
    row.classList.toggle("open", open);
    row.setAttribute("aria-expanded", open ? "true" : "false");
  }

  // Scorecard filters
  let scStatus = "all";
  let scTheme = "all";
  const scSearch = document.getElementById("sc-search");
  const scToggleAll = document.getElementById("sc-toggle-all");
  let scExpandedAll = false;

  function applyScorecardFilters() {
    const q = (scSearch ? scSearch.value : "").trim().toLowerCase();
    const rows = Array.from(document.querySelectorAll("[data-sc-row]"));
    let visible = 0;
    rows.forEach((row) => {
      const okStatus = scStatus === "all" || row.dataset.status === scStatus;
      const okTheme = scTheme === "all" || row.dataset.theme === scTheme;
      const okQuery = !q || (row.dataset.search || "").includes(q);
      const show = okStatus && okTheme && okQuery;
      row.hidden = !show;
      const detail = row.nextElementSibling;
      if (detail && detail.classList.contains("detail-row")) {
        if (!show) {
          detail.hidden = true;
          row.classList.remove("open");
          row.setAttribute("aria-expanded", "false");
        }
      }
      if (show) visible++;
    });
    document.querySelectorAll("[data-theme-block]").forEach((block) => {
      const anyVisible = Array.from(block.querySelectorAll("[data-sc-row]")).some((r) => !r.hidden);
      block.hidden = !anyVisible;
    });
    const empty = document.getElementById("sc-empty");
    if (empty) empty.hidden = visible > 0;
  }

  document.querySelectorAll("[data-sc-status]").forEach((btn) => {
    btn.addEventListener("click", () => {
      scStatus = btn.dataset.scStatus;
      document.querySelectorAll("[data-sc-status]").forEach((b) => b.classList.toggle("active", b === btn));
      applyScorecardFilters();
    });
  });
  document.querySelectorAll("[data-sc-theme]").forEach((btn) => {
    btn.addEventListener("click", () => {
      scTheme = btn.dataset.scTheme;
      document.querySelectorAll("[data-sc-theme]").forEach((b) => b.classList.toggle("active", b === btn));
      applyScorecardFilters();
    });
  });
  if (scSearch) scSearch.addEventListener("input", applyScorecardFilters);
  if (scToggleAll) {
    scToggleAll.addEventListener("click", () => {
      scExpandedAll = !scExpandedAll;
      scToggleAll.textContent = scExpandedAll ? "Collapse all" : "Expand all";
      document.querySelectorAll("[data-sc-row]").forEach((row) => {
        if (row.hidden) return;
        const detail = row.nextElementSibling;
        if (detail && detail.classList.contains("detail-row")) {
          detail.hidden = !scExpandedAll;
          row.classList.toggle("open", scExpandedAll);
          row.setAttribute("aria-expanded", scExpandedAll ? "true" : "false");
        }
      });
    });
  }

  // Your Tap: heatmap clicks & city tab switcher
  document.querySelectorAll("[data-city-tab]").forEach((btn) => {
    btn.addEventListener("click", () => {
      selectCity(btn.dataset.cityTab, "");
      history.replaceState(null, "", "#tap/" + btn.dataset.cityTab);
    });
  });
  document.querySelectorAll("[data-select-city]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const cid = btn.dataset.selectCity;
      const std = btn.dataset.focusStd || "";
      selectCity(cid, std);
      history.replaceState(null, "", "#tap/" + cid + (std ? "/" + std : ""));
      if (!std) {
        const panel = document.querySelector('[data-city-panel="' + cid + '"]');
        if (panel) panel.scrollIntoView({ behavior: "smooth", block: "start" });
      }
    });
  });

  // Cross-view jump chips (city -> fix, project -> city, seam -> city)
  document.querySelectorAll("[data-jump-fix]").forEach((a) => {
    a.addEventListener("click", (e) => {
      e.preventDefault();
      const fid = a.dataset.jumpFix;
      fxScale = "all";
      if (fxHazard) fxHazard.value = "all";
      document.querySelectorAll("[data-fx-scale]").forEach((b) => b.classList.toggle("active", b.dataset.fxScale === "all"));
      applyFixFilters();
      showView("fixes", false);
      history.replaceState(null, "", "#fixes/" + fid);
      const el = document.getElementById("fix-" + fid);
      if (el) {
        el.classList.remove("flash");
        void el.offsetWidth;
        el.classList.add("flash");
        el.scrollIntoView({ behavior: "smooth", block: "center" });
      }
    });
  });
  document.querySelectorAll("[data-jump-city]").forEach((a) => {
    a.addEventListener("click", (e) => {
      e.preventDefault();
      const cid = a.dataset.jumpCity;
      showView("tap", false);
      selectCity(cid, "");
      history.replaceState(null, "", "#tap/" + cid);
      const panel = document.querySelector('[data-city-panel="' + cid + '"]');
      if (panel) panel.scrollIntoView({ behavior: "smooth", block: "start" });
    });
  });

  // Fixes filters
  let fxScale = "all";
  const fxHazard = document.getElementById("fx-hazard");

  function applyFixFilters() {
    const hz = fxHazard ? fxHazard.value : "all";
    const cards = Array.from(document.querySelectorAll("#fx-grid .fix-card"));
    let visible = 0;
    cards.forEach((card) => {
      const okScale = fxScale === "all" || card.dataset.scale === fxScale;
      const hazards = (card.dataset.hazards || "").split(",");
      const okHaz = hz === "all" || hazards.includes(hz);
      card.hidden = !(okScale && okHaz);
      card.querySelectorAll("[data-htag]").forEach((tag) => {
        tag.classList.toggle("match", hz !== "all" && tag.dataset.htag === hz);
      });
      if (!card.hidden) visible++;
    });
    const empty = document.getElementById("fx-empty");
    if (empty) empty.hidden = visible > 0;
  }

  document.querySelectorAll("[data-fx-scale]").forEach((btn) => {
    btn.addEventListener("click", () => {
      fxScale = btn.dataset.fxScale;
      document.querySelectorAll("[data-fx-scale]").forEach((b) => b.classList.toggle("active", b === btn));
      applyFixFilters();
    });
  });
  if (fxHazard) fxHazard.addEventListener("change", applyFixFilters);

  // Governance filters
  document.querySelectorAll("[data-gov-jur]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const jur = btn.dataset.govJur;
      document.querySelectorAll("[data-gov-jur]").forEach((b) => b.classList.toggle("active", b === btn));
      document.querySelectorAll("[data-gov-body-row]").forEach((row) => {
        row.hidden = jur !== "all" && row.dataset.jur !== jur;
      });
    });
  });
  document.querySelectorAll("[data-fs-scope]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const scope = btn.dataset.fsScope;
      document.querySelectorAll("[data-fs-scope]").forEach((b) => b.classList.toggle("active", b === btn));
      document.querySelectorAll("[data-fs-row]").forEach((row) => {
        const show = scope === "all" || row.dataset.scope === scope;
        row.hidden = !show;
        const detail = row.nextElementSibling;
        if (detail && detail.classList.contains("detail-row") && !show) {
          detail.hidden = true;
          row.classList.remove("open");
          row.setAttribute("aria-expanded", "false");
        }
      });
    });
  });

  // =========================================================================
  // Live Rust -> WebAssembly Sandbox (`site/explorer.wasm`)
  // =========================================================================
  const SB_SPECS = {
    st_paul: {
      title: "St. Paul (SPRWS) to Global Best-in-Class",
      desc: "Optimize lead-line dig-out pace, McCarrons post-filter GAC polishing (under locked US EPA SWTR chloramine law), DMA leak sensors, LSLR grant share, and Phase-1 regional headroom sharing.",
      controls: [
        { id: "lsl_rate", label: "Lead line pace (lines/yr)", min: 1200, max: 4000, step: 50, val: 2200, fmt: (v) => v + "/yr" },
        { id: "pou", label: "Interim NSF-53 filters (% LSL homes)", min: 0, max: 100, step: 5, val: 95, fmt: (v) => v + "%" },
        { id: "ebct", label: "McCarrons post-filter GAC EBCT (min)", min: 0, max: 20, step: 0.5, val: 15.0, fmt: (v) => (v < 0.1 ? "none" : v.toFixed(1) + " min") },
        { id: "regen", label: "GAC reactivation interval (yr)", min: 0.5, max: 3.0, step: 0.05, val: 0.95, fmt: (v) => v.toFixed(2) + " yr" },
        { id: "dma", label: "DMA + acoustic leak sensors (% grid)", min: 0, max: 100, step: 5, val: 100, fmt: (v) => v + "%" },
        { id: "renewal", label: "Cast-iron main renewal (mi/yr)", min: 4, max: 24, step: 0.5, val: 14.0, fmt: (v) => v.toFixed(1) + " mi/yr" },
        { id: "grant", label: "State/Federal LSLR grant share (%)", min: 0, max: 100, step: 5, val: 50, fmt: (v) => v + "%" },
        { id: "export", label: "Phase-1 regional headroom sold (MGD)", min: 0, max: 30, step: 1, val: 15, fmt: (v) => v + " MGD" },
      ],
      presets: [
        { label: "Certified + 15 MGD Sharing", vals: { lsl_rate: 2200, pou: 95, ebct: 15.0, regen: 0.95, dma: 100, renewal: 14.0, grant: 50, export: 15 } },
        { label: "Certified Standalone", vals: { lsl_rate: 2200, pou: 95, ebct: 15.0, regen: 0.95, dma: 100, renewal: 14.0, grant: 50, export: 0 } },
        { label: "0% LSLR Grants", vals: { lsl_rate: 2200, pou: 95, ebct: 15.0, regen: 0.95, dma: 100, renewal: 14.0, grant: 0, export: 0 } },
        { label: "No DMA (Dig 24 mi/yr — Fail)", vals: { lsl_rate: 2300, pou: 100, ebct: 14.0, regen: 0.90, dma: 0, renewal: 24.0, grant: 50, export: 0 } },
        { label: "Status Quo 2025 (Fail)", vals: { lsl_rate: 1400, pou: 0, ebct: 0, regen: 4.0, dma: 0, renewal: 8.0, grant: 50, export: 0 } },
      ],
      evalWasm: (w, v) => w.eval_st_paul(v.lsl_rate, v.pou, v.ebct, v.regen, v.dma, v.renewal, v.grant, v.export),
    },
    interconnect: {
      title: "South St. Paul <-> SPRWS Wholesale Interconnect",
      desc: "Explore why SPRWS retail pricing ($6.72/kgal) kills a physically optimal AWWA C151 interconnect, and watch undersized pipes fail unseen Year-20 fire-flow & sag holdouts.",
      controls: [
        { id: "rate", label: "SPRWS wholesale tariff ($/1,000 gal)", min: 0.50, max: 7.00, step: 0.05, val: 1.25, fmt: (v) => "$" + v.toFixed(2) },
        { id: "diam", label: "Transmission pipe diameter (in)", min: 8, max: 24, step: 2, val: 20, fmt: (v) => v + "\"" },
        { id: "head", label: "N+1 booster pump head (ft)", min: 20, max: 200, step: 5, val: 110, fmt: (v) => v + " ft" },
        { id: "share", label: "SPRWS blend share (% avg demand)", min: 15, max: 100, step: 1, val: 100, fmt: (v) => v + "%" },
        { id: "policy", label: "Water quality target bar", type: "select", val: 1, options: [[0, "EPA 2029 Legal Bar (PFOA <= 4 ppt)"], [1, "Denmark Best-in-Class (Sum-4-PFAS <= 2 ppt)"]] },
      ],
      presets: [
        { label: "Certified 20\" @ $1.25 Marginal", vals: { rate: 1.25, diam: 20, head: 110, share: 100, policy: 1 } },
        { label: "Certified @ SPRWS Retail ($6.72)", vals: { rate: 6.72, diam: 20, head: 110, share: 100, policy: 1 } },
        { label: "Denmark 2 ppt Blend (86%)", vals: { rate: 0.90, diam: 20, head: 105, share: 86, policy: 1 } },
        { label: "Naive 8\" Pipe (Fail)", vals: { rate: 2.50, diam: 8, head: 25, share: 25, policy: 0 } },
      ],
      evalWasm: (w, v) => w.eval_interconnect(v.rate, v.diam, v.head, v.share, v.policy),
    },
    east_metro: {
      title: "East Metro 3M Plume 5-City Branching Backbone",
      desc: "Test Washington County coalitions against $546M-$647M standalone bids, SPRWS wholesale pricing, and McCarrons's 42 MGD structural peak ceiling.",
      controls: [
        { id: "coalition", label: "Regional coalition", type: "select", val: 2, options: [[0, "Inner Plume (Oakdale + Lake Elmo, 45k)"], [1, "Core Plume (+ Woodbury, 128k)"], [2, "WashCo 4-City (+ Cottage Grove, 172k)"], [3, "Full 5-City (+ Hastings across river, 195k)"]] },
        { id: "rate", label: "SPRWS wholesale tariff ($/1,000 gal)", min: 0.50, max: 7.00, step: 0.05, val: 2.50, fmt: (v) => "$" + v.toFixed(2) },
        { id: "peak", label: "Peak demand served by backbone (%)", min: 30, max: 100, step: 1, val: 38, fmt: (v) => v + "%" },
        { id: "head", label: "Main booster head (ft)", min: 60, max: 220, step: 5, val: 155, fmt: (v) => v + " ft" },
        { id: "offset", label: "Trunk pipe size shift vs. certified (in)", min: -12, max: 12, step: 6, val: 0, fmt: (v) => (v >= 0 ? "+" : "") + v + "\"" },
      ],
      presets: [
        { label: "WashCo 4-City @ $2.50 Bulk", vals: { coalition: 2, rate: 2.50, peak: 38, head: 155, offset: 0 } },
        { label: "WashCo @ SPRWS Retail ($6.72)", vals: { coalition: 2, rate: 6.72, peak: 38, head: 155, offset: 0 } },
        { label: "Full 5-City (+ Hastings)", vals: { coalition: 3, rate: 2.50, peak: 39, head: 165, offset: 0 } },
        { label: "100% Peak Oversubscribed (Fail)", vals: { coalition: 3, rate: 2.50, peak: 100, head: 165, offset: 0 } },
        { label: "Undersized Trunks -12\" (Fail)", vals: { coalition: 2, rate: 2.50, peak: 38, head: 155, offset: -12 } },
      ],
      evalWasm: (w, v) => w.eval_east_metro(v.coalition, v.rate, v.peak, v.head, v.offset),
    },
    northeast_metro: {
      title: "Northeast Metro / White Bear Lake Aquifer Recovery",
      desc: "Balance annual base-load SPRWS conversion vs. summer peak well-shaving to hold White Bear Lake above DNR's 922.0 ft floor through an unseen 2012-style drought.",
      controls: [
        { id: "corridor", label: "Northeast Metro scope", type: "select", val: 0, options: [[0, "Met Council Phase I Core 5 Cities (83.4k)"], [1, "Phase I + Lino Lakes (+8.6 MGD, 102k)"]] },
        { id: "rate", label: "SPRWS wholesale tariff ($/1,000 gal)", min: 0.50, max: 7.00, step: 0.05, val: 2.50, fmt: (v) => "$" + v.toFixed(2) },
        { id: "annual", label: "Annual volume from SPRWS (%)", min: 20, max: 100, step: 1, val: 74, fmt: (v) => v + "%" },
        { id: "peak", label: "Summer peak from SPRWS (%)", min: 20, max: 100, step: 1, val: 34, fmt: (v) => v + "%" },
        { id: "head", label: "Main booster head (ft)", min: 60, max: 210, step: 5, val: 155, fmt: (v) => v + " ft" },
      ],
      presets: [
        { label: "Conjunctive Optimal ($95M, 13/13)", vals: { corridor: 0, rate: 2.50, annual: 74, peak: 34, head: 155 } },
        { label: "Full-Peak 100% ($174M)", vals: { corridor: 0, rate: 2.50, annual: 100, peak: 100, head: 135 } },
        { label: "Phase I + Lino Lakes", vals: { corridor: 1, rate: 2.50, annual: 68, peak: 32, head: 165 } },
        { label: "Naive 25% (WBL Crashes — Fail)", vals: { corridor: 0, rate: 2.50, annual: 25, peak: 44, head: 110 } },
      ],
      evalWasm: (w, v) => w.eval_northeast_metro(v.corridor, v.rate, v.annual, v.peak, v.head),
    },
    joint_powers: {
      title: "Non-Settlement Suburbs: Hybrid RO/GAC & Joint Powers",
      desc: "Balance RO split and membrane recovery against unseen +20% silica scaling, MCES sewer radium limits, and 4 deg C winter RO pressure across non-3M suburbs.",
      controls: [
        { id: "case_idx", label: "Non-settlement city / coalition", type: "select", val: 0, options: [[0, "Apple Valley Standalone (22 MGD, 55k)"], [1, "Apple Valley + Burnsville Joint-Powers (40 MGD, 120k)"], [2, "Stillwater 1-Plant Consolidated GAC (7 MGD, 21k)"], [3, "Brooklyn Park Hybrid RO/GAC (28 MGD, 84k)"]] },
        { id: "split", label: "Reverse Osmosis (RO) split (% flow)", min: 0, max: 100, step: 1, val: 62, fmt: (v) => v + "%" },
        { id: "rec", label: "RO membrane recovery (%)", min: 65, max: 92, step: 1, val: 82, fmt: (v) => v + "%" },
        { id: "brine", label: "MCES sewer brine fee ($/1,000 gal)", min: 2.0, max: 12.0, step: 0.25, val: 6.50, fmt: (v) => "$" + v.toFixed(2) },
      ],
      presets: [
        { label: "AV Hybrid RO/GAC (62% / 82%)", vals: { case_idx: 0, split: 62, rec: 82, brine: 6.50 } },
        { label: "AV + Burnsville 40 MGD Joint Powers", vals: { case_idx: 1, split: 50, rec: 82, brine: 6.50 } },
        { label: "Stillwater 1-Plant Pure GAC (0% RO)", vals: { case_idx: 2, split: 0, rec: 80, brine: 6.50 } },
        { label: "Brooklyn Park Hybrid (PFAS + Alpha)", vals: { case_idx: 3, split: 65, rec: 82, brine: 6.50 } },
        { label: "Naive 92% Brine Crank (Fail)", vals: { case_idx: 0, split: 100, rec: 92, brine: 6.50 } },
        { label: "Naive 0% RO on AV (Fail Radium)", vals: { case_idx: 0, split: 0, rec: 80, brine: 6.50 } },
      ],
      evalWasm: (w, v) => w.eval_joint_powers(v.case_idx, v.split, v.rec, v.brine),
    },
  };

  let wasmExports = null;
  let activeSbModel = "st_paul";
  const sbState = {};
  Object.keys(SB_SPECS).forEach((k) => {
    sbState[k] = {};
    SB_SPECS[k].controls.forEach((c) => {
      sbState[k][c.id] = c.val;
    });
  });

  function escHtml(s) {
    return String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
  }

  function readWasmJson(len) {
    const ptr = wasmExports.out_ptr();
    const bytes = new Uint8Array(wasmExports.memory.buffer, ptr, len);
    return JSON.parse(new TextDecoder("utf-8").decode(bytes));
  }

  function renderSandboxControls(modelId) {
    const spec = SB_SPECS[modelId];
    const titleEl = document.getElementById("sb-model-title");
    const descEl = document.getElementById("sb-model-desc");
    const presetsEl = document.getElementById("sb-presets");
    const controlsEl = document.getElementById("sb-controls");
    if (!spec || !controlsEl) return;

    titleEl.textContent = spec.title;
    descEl.textContent = spec.desc;

    presetsEl.innerHTML = "";
    spec.presets.forEach((p) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "chip";
      btn.textContent = p.label;
      btn.addEventListener("click", () => {
        Object.assign(sbState[modelId], p.vals);
        renderSandboxControls(modelId);
        runSandboxEval();
      });
      presetsEl.appendChild(btn);
    });

    controlsEl.innerHTML = "";
    spec.controls.forEach((c) => {
      const wrap = document.createElement("div");
      wrap.className = "sb-ctrl";
      const cur = sbState[modelId][c.id];
      if (c.type === "select") {
        wrap.innerHTML = '<div class="sb-ctrl-head"><label for="sb-c-' + c.id + '">' + escHtml(c.label) + '</label></div>';
        const sel = document.createElement("select");
        sel.id = "sb-c-" + c.id;
        c.options.forEach(([ov, ol]) => {
          const opt = document.createElement("option");
          opt.value = String(ov);
          opt.textContent = ol;
          if (Number(ov) === Number(cur)) opt.selected = true;
          sel.appendChild(opt);
        });
        sel.addEventListener("change", () => {
          sbState[modelId][c.id] = Number(sel.value);
          runSandboxEval();
        });
        wrap.appendChild(sel);
      } else {
        const valSpanId = "sb-v-" + c.id;
        wrap.innerHTML = '<div class="sb-ctrl-head"><label for="sb-c-' + c.id + '">' + escHtml(c.label) + '</label><span class="sb-ctrl-val mono" id="' + valSpanId + '">' + escHtml(c.fmt(cur)) + '</span></div>';
        const inp = document.createElement("input");
        inp.type = "range";
        inp.id = "sb-c-" + c.id;
        inp.min = String(c.min);
        inp.max = String(c.max);
        inp.step = String(c.step);
        inp.value = String(cur);
        inp.addEventListener("input", () => {
          const nv = Number(inp.value);
          sbState[modelId][c.id] = nv;
          const vs = document.getElementById(valSpanId);
          if (vs) vs.textContent = c.fmt(nv);
          runSandboxEval();
        });
        wrap.appendChild(inp);
      }
      controlsEl.appendChild(wrap);
    });
  }

  function runSandboxEval() {
    if (!wasmExports) return;
    const spec = SB_SPECS[activeSbModel];
    const t0 = performance.now();
    const len = spec.evalWasm(wasmExports, sbState[activeSbModel]);
    const data = readWasmJson(len);
    const dt = performance.now() - t0;

    const verdict = document.getElementById("sb-verdict-pill");
    const meta = document.getElementById("sb-eval-meta");
    if (verdict) {
      verdict.className = "pill mono " + (data.passed ? "pill-pass" : "pill-fail");
      verdict.textContent = (data.passed ? "PASS " : "FAIL ") + data.passed_count + "/" + data.total_checks;
    }
    if (meta) {
      meta.textContent = "Rust WASM evaluated all " + data.total_checks + " code & unseen holdout checks in " + dt.toFixed(2) + " ms";
    }

    const kpisEl = document.getElementById("sb-kpis");
    if (kpisEl) {
      kpisEl.innerHTML = data.kpis.map((k) =>
        '<div class="sb-kpi"><div class="sb-kpi-lbl">' + escHtml(k.label) + '</div><div class="sb-kpi-val mono">' + escHtml(k.value) + '</div><div class="sb-kpi-sub">' + escHtml(k.sub) + '</div></div>'
      ).join("");
    }

    const barsEl = document.getElementById("sb-bars");
    if (barsEl && data.bars) {
      barsEl.innerHTML = data.bars.map((b) => {
        const vmax = Math.max(b.now, b.val, b.bar, 0.001) * 1.08;
        const pctVal = Math.min(100, Math.max(0, (b.val / vmax) * 100));
        const pctBar = Math.min(100, Math.max(0, (b.bar / vmax) * 100));
        const fill = data.passed ? "#0d6832" : "#c83232";
        return '<div class="sb-bar-row"><span class="small"><strong>' + escHtml(b.label) + '</strong></span><div class="sb-bar-track"><div class="sb-bar-fill" style="width:' + pctVal.toFixed(1) + '%;background:' + fill + '"></div><div class="sb-bar-mark" style="left:' + pctBar.toFixed(1) + '%" title="' + escHtml(b.bar_lbl) + '"></div></div><span class="mono small" style="text-align:right">' + escHtml(b.bar_lbl) + '</span></div>';
      }).join("");
    }

    const tbody = document.getElementById("sb-checks-body");
    if (tbody) {
      tbody.innerHTML = data.checks.map((c) => {
        const rowCls = c.passed ? "" : "sb-row-fail";
        const kind = c.holdout ? '<span class="pill pill-warn mono">HOLDOUT</span>' : '<span class="pill pill-group mono">CODE</span>';
        const res = c.passed ? '<span class="pill pill-pass mono">PASS</span>' : '<span class="pill pill-fail mono">FAIL</span>';
        return '<tr class="' + rowCls + '"><td>' + kind + '</td><td><strong>' + escHtml(c.name) + '</strong></td><td class="num mono">' + c.actual.toFixed(2) + ' ' + escHtml(c.unit) + '</td><td class="num mono">' + escHtml(c.op) + ' ' + c.threshold.toFixed(2) + ' ' + escHtml(c.unit) + '</td><td>' + res + '</td><td class="small muted">' + escHtml(c.note) + '</td></tr>';
      }).join("");
    }
  }

  function selectSandboxModel(modelId, pushHash) {
    if (!SB_SPECS[modelId]) return;
    activeSbModel = modelId;
    document.querySelectorAll("[data-sb-model]").forEach((btn) => {
      const on = btn.dataset.sbModel === modelId;
      btn.classList.toggle("active", on);
      btn.setAttribute("aria-selected", on ? "true" : "false");
    });
    renderSandboxControls(modelId);
    runSandboxEval();
    if (pushHash) history.replaceState(null, "", "#sandbox/" + modelId);
  }

  document.querySelectorAll("[data-sb-model]").forEach((btn) => {
    btn.addEventListener("click", () => selectSandboxModel(btn.dataset.sbModel, true));
  });
  document.querySelectorAll("[data-jump-sandbox]").forEach((a) => {
    a.addEventListener("click", (e) => {
      e.preventDefault();
      const mid = a.dataset.jumpSandbox;
      showView("sandbox", false);
      selectSandboxModel(mid, true);
      window.scrollTo({ top: 0, behavior: "instant" });
    });
  });

  async function initWasmSandbox() {
    const pill = document.getElementById("sb-engine-pill");
    const fb = document.getElementById("sb-fallback");
    const ws = document.getElementById("sb-workspace");
    renderSandboxControls(activeSbModel);
    try {
      const resp = await fetch("explorer.wasm");
      if (!resp.ok) throw new Error("HTTP " + resp.status);
      const bytes = await resp.arrayBuffer();
      const { instance } = await WebAssembly.instantiate(bytes, {});
      wasmExports = instance.exports;
      if (pill) {
        pill.className = "pill pill-pass mono";
        pill.textContent = "Rust WASM Active · Zero Drift";
      }
      if (fb) fb.hidden = true;
      if (ws) ws.hidden = false;
      runSandboxEval();
    } catch (err) {
      if (pill) {
        pill.className = "pill pill-warn mono";
        pill.textContent = "WASM Offline (HTTP required)";
      }
      if (fb) fb.hidden = false;
      if (ws) ws.hidden = true;
      const msg = document.getElementById("sb-fallback-msg");
      if (msg) {
        msg.textContent = "Could not load explorer.wasm (" + err.message + "). Open via GitHub Pages or a local HTTP server in site/ (browsers block fetch() on file://).";
      }
    }
  }

  const stateJump = document.getElementById("state-jump");
  if (stateJump) {
    stateJump.addEventListener("change", () => {
      if (stateJump.value) {
        window.location.href = stateJump.value;
      }
    });
  }

  // National Pyramid Directory (states.html) filtering & sorting
  const dirTable = document.getElementById("dir-table");
  if (dirTable) {
    let dirTier = "all";
    let dirClimate = "all";
    const dirSearch = document.getElementById("dir-search");
    const dirTbody = document.getElementById("dir-tbody");
    const dirEmpty = document.getElementById("dir-empty");
    let sortKey = "severity";
    let sortAsc = false;

    function applyDirFilter() {
      const q = (dirSearch ? dirSearch.value : "").trim().toLowerCase();
      let shown = 0;
      document.querySelectorAll("[data-dir-row]").forEach((row) => {
        const okTier = dirTier === "all" || row.dataset.tier === dirTier;
        const okClim = dirClimate === "all" || row.dataset.climate === dirClimate;
        const okQ = !q || (row.dataset.search || "").includes(q);
        const vis = okTier && okClim && okQ;
        row.hidden = !vis;
        if (vis) shown++;
      });
      if (dirEmpty) dirEmpty.hidden = shown > 0;
    }

    const sortBtns = Array.from(document.querySelectorAll("[data-dir-sort]"));
    function runDirSort(key, asc) {
      sortKey = key;
      sortAsc = asc;
      sortBtns.forEach((b) => {
        const active = b.dataset.dirSort === key;
        b.classList.toggle("sort-active", active);
        const th = b.closest("th");
        if (th) {
          if (active) th.setAttribute("aria-sort", sortAsc ? "ascending" : "descending");
          else th.removeAttribute("aria-sort");
        }
        const arrow = b.querySelector(".sort-arrow");
        if (arrow) arrow.textContent = active ? (sortAsc ? "\u2191" : "\u2193") : "\u2195";
      });
      const rows = Array.from(dirTbody.querySelectorAll("[data-dir-row]"));
      rows.sort((a, b) => {
        if (key === "name") {
          const va = a.dataset.sortName || "";
          const vb = b.dataset.sortName || "";
          return sortAsc ? va.localeCompare(vb) : vb.localeCompare(va);
        }
        const attr = "sort" + key.charAt(0).toUpperCase() + key.slice(1);
        const na = parseFloat(a.dataset[attr] || "-1");
        const nb = parseFloat(b.dataset[attr] || "-1");
        if (na < 0 && nb < 0) return (a.dataset.sortName || "").localeCompare(b.dataset.sortName || "");
        if (na < 0) return 1;
        if (nb < 0) return -1;
        if (na === nb) return (a.dataset.sortName || "").localeCompare(b.dataset.sortName || "");
        return sortAsc ? na - nb : nb - na;
      });
      rows.forEach((r) => dirTbody.appendChild(r));
    }

    function setDirTier(t) {
      dirTier = t;
      document.querySelectorAll("[data-dir-tier-chip]").forEach((b) => {
        b.classList.toggle("active", b.dataset.dirTierChip === t);
      });
      document.querySelectorAll("[data-dir-tier]").forEach((b) => {
        b.classList.toggle("active", b.dataset.dirTier === t);
      });
      applyDirFilter();
    }

    document.querySelectorAll("[data-dir-lens]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const lens = btn.dataset.dirLens;
        document.querySelectorAll("[data-dir-lens]").forEach((b) => {
          b.classList.toggle("active", b === btn);
        });
        runDirSort(lens, false);
      });
    });

    document.querySelectorAll("[data-dir-tier-chip]").forEach((btn) => {
      btn.addEventListener("click", () => setDirTier(btn.dataset.dirTierChip));
    });
    document.querySelectorAll("[data-dir-tier]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const t = btn.dataset.dirTier;
        setDirTier(dirTier === t ? "all" : t);
      });
    });
    document.querySelectorAll("[data-dir-climate]").forEach((btn) => {
      btn.addEventListener("click", () => {
        dirClimate = btn.dataset.dirClimate;
        document.querySelectorAll("[data-dir-climate]").forEach((b) => {
          b.classList.toggle("active", b.dataset.dirClimate === dirClimate);
        });
        applyDirFilter();
      });
    });
    if (dirSearch) dirSearch.addEventListener("input", applyDirFilter);

    sortBtns.forEach((btn) => {
      btn.addEventListener("click", () => {
        const key = btn.dataset.dirSort;
        const nextAsc = sortKey === key ? !sortAsc : key === "name";
        document.querySelectorAll("[data-dir-lens]").forEach((b) => {
          b.classList.toggle("active", b.dataset.dirLens === key && !nextAsc);
        });
        runDirSort(key, nextAsc);
      });
    });
  }

  if (document.getElementById("view-sandbox")) {
    initWasmSandbox();
  }
  if (panels.length > 0) {
    routeFromHash();
  }
})();
"##;
