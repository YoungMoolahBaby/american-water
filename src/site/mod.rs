//! Pure-Rust static site generator for state water scorecards and the 53-jurisdiction national pyramid (50 states, D.C., Puerto Rico & Tribal Nations).
//!
//! Renders an editorial data site directly from validated TOML packs (Profile,
//! Scorecard, Standards, CityReport, Fixes, Governance, plus optional
//! Regional, Blueprint, and CortenForge models).

#![forbid(unsafe_code)]

mod charts;
mod directory;
mod triage;
mod views;

pub use directory::{
    build_national_directory, build_national_directory_with_cities, build_states_redirect_html,
};
pub use triage::{
    national_rank_contexts, NationalCityRow, NationalRankContext, StateDirectoryRow,
};

pub fn site_css() -> &'static str {
    SITE_CSS
}

pub fn site_js() -> &'static str {
    SITE_JS
}

use crate::blueprint::{compute_rollup, Blueprint};
use crate::counties::CountyDataset;
use crate::fixes::Fixes;
use crate::governance::{FundingMechanism, Governance};
use crate::profile::{JurisdictionKind, Profile, PyramidTier};
use crate::regional::{
    EastMetroModel, InterconnectModel, JointPowersModel, NortheastMetroModel, Regional, StateModel,
};
use crate::standards::{
    concentration, CityReport, CityStatus, GapKind, StPaulUpgradeModel, Standard, Standards,
};
use crate::{number, with_unit, Conf, Metric, Reading, Scorecard, Status};
use std::fmt::Write as _;
use views::{
    render_blueprint_section, render_counties_section, render_fixes_section,
    render_governance_section, render_sandbox_section, render_scorecard_section,
    render_tap_section,
};

const SITE_CSS: &str = include_str!("assets/style.css");
const SITE_JS: &str = include_str!("assets/app.js");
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
    pub kind: JurisdictionKind,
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
/// national hub (50 states + D.C. & Puerto Rico) lives at `site/index.html` and every jurisdiction (including
/// the flagship L4 apex) lives symmetrically at `site/<id>/index.html`.
pub fn state_links_for(
    root_profile: &Profile,
    root_tier: PyramidTier,
    child_states: &[(&Profile, PyramidTier)],
    active_id: &str,
) -> Vec<SiteStateLink> {
    if child_states.is_empty() {
        return Vec::new();
    }
    let at_directory = active_id == "__directory__";
    let mut links = Vec::with_capacity(1 + child_states.len());
    let make_link = |prof: &Profile, tier: PyramidTier| {
        let is_active = active_id == prof.id;
        let href = if is_active {
            "index.html".into()
        } else if at_directory {
            format!("{}/index.html", prof.id)
        } else {
            format!("../{}/index.html", prof.id)
        };
        SiteStateLink {
            id: prof.id.clone(),
            name: prof.name.clone(),
            short_name: prof.short_name.clone(),
            href,
            active: is_active,
            tier,
            kind: prof.kind,
        }
    };
    links.push(make_link(root_profile, root_tier));
    for (child, tier) in child_states {
        links.push(make_link(child, *tier));
    }
    links
}

pub(super) fn render_pyramid_topbar(
    states: &[SiteStateLink],
    directory_href: &str,
    directory_active: bool,
    current_tier: Option<PyramidTier>,
) -> String {
    if states.len() <= 1 {
        return String::new();
    }
    let mut apex: Vec<&SiteStateLink> = states
        .iter()
        .filter(|s| !s.kind.is_overlay() && s.tier == PyramidTier::L4Blueprint)
        .collect();
    apex.sort_by(|a, b| a.name.cmp(&b.name));

    let mut metro: Vec<&SiteStateLink> = states
        .iter()
        .filter(|s| !s.kind.is_overlay() && s.tier == PyramidTier::L3MetroTaps)
        .collect();
    metro.sort_by(|a, b| a.name.cmp(&b.name));

    let mut baseline: Vec<&SiteStateLink> = states
        .iter()
        .filter(|s| !s.kind.is_overlay() && s.tier.level() < PyramidTier::L3MetroTaps.level())
        .collect();
    baseline.sort_by(|a, b| a.name.cmp(&b.name));

    let mut overlays: Vec<&SiteStateLink> = states
        .iter()
        .filter(|s| s.kind.is_overlay())
        .collect();
    overlays.sort_by(|a, b| a.name.cmp(&b.name));

    let core_count = states.len() - overlays.len();
    let dir_active_cls = if directory_active { " active" } else { "" };
    let dir_aria = if directory_active {
        " aria-current=\"page\""
    } else {
        ""
    };

    let nav_label = if core_count == 52 && !overlays.is_empty() {
        "50 States, DC, PR &amp; Tribal".to_string()
    } else if core_count == 52 {
        "50 States + DC &amp; PR".to_string()
    } else {
        format!("All {core_count} States")
    };

    let mut out = String::new();
    let _ = write!(
        out,
        "    <div class=\"state-bar\">\n      <div class=\"container state-bar-inner\">\n        <div class=\"state-bar-left\">\n          <a class=\"dir-link{dir_active_cls}\" href=\"{}\"{dir_aria}><span class=\"pyr-tri\" aria-hidden=\"true\">&#9650;</span> American Water · {nav_label}</a>\n          <label class=\"sr-only\" for=\"state-jump\">Jump to state, territory, or Tribal Nations</label>\n          <select id=\"state-jump\" class=\"state-select\" aria-label=\"Switch state, territory, or Tribal Nations\">\n",
        esc(directory_href),
    );
    if directory_active {
        out.push_str("            <option value=\"\" selected>Jump to a state&hellip;</option>\n");
    }
    if !apex.is_empty() {
        let _ = writeln!(
            out,
            "            <optgroup label=\"L4 · Blueprint Apex ({})\">",
            apex.len()
        );
        for st in &apex {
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
    if !metro.is_empty() {
        let _ = writeln!(
            out,
            "            <optgroup label=\"L3 · Metro Tap States ({}, A–Z)\">",
            metro.len()
        );
        for st in &metro {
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
        let label = format!("L1–L2 · Baseline States ({}, A–Z)", baseline.len());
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
    if !overlays.is_empty() {
        let label = format!("Tribal Nations · Federal Overlay ({})", overlays.len());
        let _ = writeln!(out, "            <optgroup label=\"{}\">", esc(&label));
        for st in &overlays {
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

pub(super) fn esc(s: &str) -> String {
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

pub(super) fn source_pill(url: &str) -> String {
    format!(
        "<a class=\"src-link\" href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\">{} &#8599;</a>",
        esc(url),
        esc(&source_domain(url))
    )
}

pub(super) fn conf_pill(conf: Conf) -> &'static str {
    match conf {
        Conf::High => "<span class=\"pill pill-pass\">high conf</span>",
        Conf::Medium => "<span class=\"pill pill-warn\">medium conf</span>",
        Conf::Low => "<span class=\"pill pill-fail\">low conf</span>",
    }
}

pub(super) fn metric_status_key(status: Status) -> &'static str {
    match status {
        Status::AtLevel => "at_level",
        Status::Behind(_) => "behind",
        Status::NotMeasured => "not_measured",
        Status::NoTarget => "no_target",
    }
}

pub(super) fn metric_status_pill(m: &Metric) -> String {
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

pub(super) fn reading_cell_html(reading: Option<&Reading>, unit: &str, emphasize: bool) -> String {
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

pub(super) fn reading_detail_card(place: &str, r: &Reading, unit: &str) -> String {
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

pub(super) fn city_status_meta(status: CityStatus) -> (&'static str, &'static str, &'static str) {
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

pub(super) fn standard_gap_pill(s: &Standard) -> String {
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
    build_site_with_context(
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
        states,
        tier,
        asset_prefix,
        directory_href,
        None,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn build_site_with_context(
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
    national_rank: Option<&NationalRankContext>,
) -> SiteBundle {
    build_site_full(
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
        &[],
        blueprint,
        None,
        profile,
        states,
        tier,
        asset_prefix,
        directory_href,
        national_rank,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn build_site_full(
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
    state_models: &[StateModel],
    blueprint: Option<&Blueprint>,
    counties: Option<&CountyDataset>,
    profile: &Profile,
    states: &[SiteStateLink],
    tier: PyramidTier,
    asset_prefix: &str,
    directory_href: &str,
    national_rank: Option<&NationalRankContext>,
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
    let rank_pill = match national_rank {
        Some(nr) => format!(
            "\n        <a class=\"rank-pill-link\" href=\"{}\" title=\"Uniform 6-pillar federal priority rank (score {:.1}/100)\">US #{}/{} · {}</a>",
            esc(directory_href),
            nr.severity_score,
            nr.rank,
            nr.total_states,
            esc(nr.top_driver),
        ),
        None => String::new(),
    };
    let _ = write!(
        html,
        r#"    <div class="container header-inner">
      <div>
        <div class="brand">{} Water <span class="tier-badge tier-{} mono">{}</span></div>
        <div class="tagline">{}</div>
      </div>
      <div class="meta-pills mono">{rank_pill}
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
    );
    if let Some(cty) = counties {
        let cty_lbl = if profile.kind.is_overlay() {
            "All Tribal Regions"
        } else {
            "All Counties"
        };
        let _ = writeln!(
            html,
            "        <button type=\"button\" class=\"nav-tab\" role=\"tab\" aria-selected=\"false\" data-nav=\"counties\">{cty_lbl} <span class=\"tab-count mono\">{} &middot; {} CWS</span></button>",
            cty.county.len(),
            cty.utility.len(),
        );
    }
    let _ = write!(
        html,
        r#"        <button type="button" class="nav-tab" role="tab" aria-selected="false" data-nav="fixes">Fixes &amp; Regional Scale <span class="tab-count mono">{}</span></button>
        <button type="button" class="nav-tab" role="tab" aria-selected="false" data-nav="governance">Who Pays &amp; Runs It <span class="tab-count mono">{} {seam_word}</span></button>
"#,
        fixes.fix.len(),
        governance.seam.len(),
    );
    if blueprint.is_some() {
        html.push_str(
            "        <button type=\"button\" class=\"nav-tab\" role=\"tab\" aria-selected=\"false\" data-nav=\"blueprint\">Blueprint <span class=\"tab-count mono\">10-yr</span></button>\n",
        );
    }
    let has_sandbox = profile.has_wasm_sandbox || !state_models.is_empty();
    if has_sandbox {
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
    if tier == PyramidTier::L4Blueprint && states.len() > 1 {
        let cities_total = national_rank
            .map(|nr| nr.total_cities_nationwide)
            .unwrap_or(cities.len());
        let has_tribal = states.iter().any(|s| s.kind.is_overlay());
        let scope_phrase = if has_tribal {
            "all 50 U.S. states, D.C., Puerto Rico &amp; Tribal Nations"
        } else {
            "all 50 U.S. states, D.C. &amp; Puerto Rico"
        };
        let cta_phrase = if has_tribal {
            "Explore U.S. Map (50 States, DC, PR &amp; Tribal)"
        } else {
            "Explore U.S. Map (50 States + DC &amp; PR)"
        };
        let (badge_txt, lead_phrase) = if profile.has_wasm_sandbox {
            ("L4 Flagship Blueprint", "is the flagship L4 blueprint")
        } else {
            ("L4 Engineering Blueprint", "is a Goodhart-gated L4 blueprint")
        };
        let _ = write!(
            html,
            r#"    <div class="vision-banner">
      <div class="vision-copy">
        <span class="pill pill-pass mono">{badge_txt}</span>
        <strong>{}</strong> {lead_phrase} inside <strong>American Water</strong> — an open, zero-drift drinking-water scorecard spanning <strong>{scope_phrase}</strong> and <strong>{} utilities</strong>.
      </div>
      <a class="vision-cta" href="{}">{cta_phrase} &amp; {cities_total}-Utility Explorer &rarr;</a>
    </div>
"#,
            esc(&profile.name),
            cities_total,
            esc(directory_href),
        );
    }

    html.push_str(&render_scorecard_section(
        scorecard,
        fixes,
        cities,
        governance,
        counties,
        blueprint,
        national_rank,
        has_sandbox,
        profile,
    ));
    html.push_str(&render_tap_section(standards, cities, fixes, st_paul_upgrade_model, profile));
    if let Some(cty) = counties {
        html.push_str(&render_counties_section(cty, asset_prefix, profile));
    }
    html.push_str(&render_fixes_section(
        fixes,
        standards,
        cities,
        regional,
        interconnect_model,
        east_metro_model,
        northeast_metro_model,
        joint_powers_model,
        state_models,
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
        html.push_str(&render_blueprint_section(
            bp,
            &rollup,
            state_models,
            scorecard,
            counties,
            cities,
            governance,
            profile,
        ));
    }
    if has_sandbox {
        html.push_str(&render_sandbox_section(asset_prefix, profile, state_models));
    }

    let footer_sources = if profile.has_wasm_sandbox {
        "Generated directly from validated TOML files (<code>data/scorecard.toml</code>, <code>data/standards.toml</code>, <code>data/cities/*.toml</code>, <code>data/fixes.toml</code>, <code>data/regional.toml</code>, <code>data/governance.toml</code>, <code>data/blueprint.toml</code>, plus verified CortenForge model snapshots &amp; <code>site/explorer.wasm</code>) via <code>cargo run -- site</code>."
    } else if has_sandbox && blueprint.is_some() {
        "Generated directly from validated TOML files (<code>data/profile.toml</code>, <code>data/scorecard.toml</code>, <code>data/standards.toml</code>, <code>data/cities/*.toml</code>, <code>data/fixes.toml</code>, <code>data/regional.toml</code>, <code>data/models/*.toml</code>, <code>data/governance.toml</code>, <code>data/blueprint.toml</code>, plus live <code>explorer.wasm</code>) via <code>cargo run -- site</code>."
    } else if blueprint.is_some() {
        "Generated directly from validated TOML files (<code>data/profile.toml</code>, <code>data/scorecard.toml</code>, <code>data/standards.toml</code>, <code>data/cities/*.toml</code>, <code>data/fixes.toml</code>, <code>data/regional.toml</code>, <code>data/models/*.toml</code>, <code>data/governance.toml</code>, <code>data/blueprint.toml</code>) via <code>cargo run -- site</code>."
    } else {
        "Generated directly from validated TOML files (<code>data/profile.toml</code>, <code>data/scorecard.toml</code>, <code>data/standards.toml</code>, <code>data/cities/*.toml</code>, <code>data/fixes.toml</code>, <code>data/regional.toml</code>, <code>data/governance.toml</code>) via <code>cargo run -- site</code>."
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
