//! 53-jurisdiction National Pyramid Directory (site/index.html: 50 states, D.C., Puerto Rico & Tribal Nations Federal Overlay).

#![forbid(unsafe_code)]

use super::triage::{
    compute_triage, fmt_millions_people, ComputedTriage, NationalCityRow, StateDirectoryRow,
};
use super::{esc, render_pyramid_topbar, SiteStateLink};
use crate::number;
use crate::profile::{ClimateProfile, PyramidTier};
use std::fmt::Write as _;

/// 11x7 U.S. tile cartogram coordinates (col, row) for all 50 states + D.C. & Puerto Rico, zero overlaps.
fn us_tile_coords(short: &str) -> Option<(usize, usize)> {
    match short {
        "AK" => Some((0, 0)),
        "ME" => Some((10, 0)),
        "WA" => Some((0, 1)),
        "MT" => Some((2, 1)),
        "ND" => Some((3, 1)),
        "MN" => Some((4, 1)),
        "WI" => Some((5, 1)),
        "VT" => Some((9, 1)),
        "NH" => Some((10, 1)),
        "OR" => Some((0, 2)),
        "ID" => Some((1, 2)),
        "WY" => Some((2, 2)),
        "SD" => Some((3, 2)),
        "IA" => Some((4, 2)),
        "IL" => Some((5, 2)),
        "MI" => Some((6, 2)),
        "NY" => Some((8, 2)),
        "MA" => Some((9, 2)),
        "RI" => Some((10, 2)),
        "CA" => Some((0, 3)),
        "NV" => Some((1, 3)),
        "UT" => Some((2, 3)),
        "CO" => Some((3, 3)),
        "NE" => Some((4, 3)),
        "IN" => Some((5, 3)),
        "OH" => Some((6, 3)),
        "PA" => Some((7, 3)),
        "NJ" => Some((8, 3)),
        "CT" => Some((9, 3)),
        "AZ" => Some((1, 4)),
        "NM" => Some((2, 4)),
        "KS" => Some((3, 4)),
        "MO" => Some((4, 4)),
        "KY" => Some((5, 4)),
        "WV" => Some((6, 4)),
        "VA" => Some((7, 4)),
        "MD" => Some((8, 4)),
        "DE" => Some((9, 4)),
        "OK" => Some((3, 5)),
        "AR" => Some((4, 5)),
        "TN" => Some((5, 5)),
        "NC" => Some((6, 5)),
        "SC" => Some((7, 5)),
        "DC" => Some((9, 5)),
        "HI" => Some((0, 6)),
        "TX" => Some((3, 6)),
        "LA" => Some((4, 6)),
        "MS" => Some((5, 6)),
        "AL" => Some((6, 6)),
        "GA" => Some((7, 6)),
        "FL" => Some((8, 6)),
        "PR" => Some((10, 6)),
        _ => None,
    }
}

/// 5-stop editorial risk ramp (sage -> warm sand -> amber -> terracotta -> crimson).
fn severity_tile_colors(score: f64) -> (&'static str, &'static str) {
    if score >= 62.0 {
        ("#b91c1c", "#ffffff")
    } else if score >= 54.0 {
        ("#dc5328", "#ffffff")
    } else if score >= 47.0 {
        ("#e69a38", "#14191f")
    } else if score >= 41.0 {
        ("#e8d8b0", "#14191f")
    } else {
        ("#d8eadb", "#14191f")
    }
}

fn render_us_tile_map(rows: &[StateDirectoryRow], triage: &[ComputedTriage]) -> String {
    let mut out = String::new();
    out.push_str(
        r#"    <div class="card us-map-card">
      <div class="card-head">
        <div>
          <h2 class="section-h2" style="margin:0">American Water at a Glance — All 50 States, D.C. &amp; Puerto Rico</h2>
          <p class="card-desc">Every tile links to a full verified scorecard, city tap checks, and governance seams. Switch the lens to see where each drinking-water risk concentrates nationwide.</p>
        </div>
      </div>
      <div class="us-map-controls" role="group" aria-label="Map color lens">
        <button type="button" class="chip active" data-map-lens="severity">Priority Score</button>
        <button type="button" class="chip" data-map-lens="pfas">PFAS &gt; EPA MCL</button>
        <button type="button" class="chip" data-map-lens="lead">Lead Lines / 1k</button>
        <button type="button" class="chip" data-map-lens="health">CWS Health Vio</button>
        <button type="button" class="chip" data-map-lens="need">Backlog / Person</button>
        <button type="button" class="chip" data-map-lens="wells">Private Wells %</button>
        <button type="button" class="chip" data-map-lens="home">Home Use (L/d)</button>
      </div>
      <div class="us-map-meta">
        <div class="us-map-readout" id="us-map-readout">Hover or tap any state tile to inspect its federal risk profile, or click to open its full scorecard.</div>
        <div class="us-map-legend mono" aria-label="Color scale">
          <span>Lower</span>
          <span class="leg-sw" style="background:#d8eadb"></span>
          <span class="leg-sw" style="background:#e8d8b0"></span>
          <span class="leg-sw" style="background:#e69a38"></span>
          <span class="leg-sw" style="background:#dc5328"></span>
          <span class="leg-sw" style="background:#b91c1c"></span>
          <span>Higher risk</span>
        </div>
      </div>
      <div class="us-map-wrap">
        <svg id="us-map-svg" viewBox="0 0 704 446" role="img" aria-label="Interactive U.S. water risk tile map covering all 50 states, D.C., and Puerto Rico">
"#,
    );

    let tile_w = 58;
    let tile_h = 56;
    let gap = 6;
    let pad_x = 4;
    let pad_y = 4;

    for (i, r) in rows.iter().enumerate() {
        let Some((col, row)) = us_tile_coords(&r.short_name) else {
            continue;
        };
        let t = &triage[i];
        let x = pad_x + col * (tile_w + gap);
        let y = pad_y + row * (tile_h + gap);
        let (fill, ink) = severity_tile_colors(t.severity_score);
        let is_l4 = r.tier == PyramidTier::L4Blueprint;
        let stroke = if is_l4 { "#14191f" } else { "rgba(20,25,31,0.16)" };
        let stroke_w = if is_l4 { "2.5" } else { "1" };

        let m_pfas = t.pfas_exceed_pop_pct.unwrap_or(-1.0);
        let m_lead = t.lead_per_1k.unwrap_or(-1.0);
        let m_health = t.health_vio_sys_pct.unwrap_or(-1.0);
        let m_need = t.need_per_cap.unwrap_or(-1.0);
        let m_wells = t.well_pct.unwrap_or(-1.0);
        let m_home = r.home_use_l.unwrap_or(-1.0);

        let lbl_sev = format!(
            "{:.1}/100 (#{} of {})",
            t.severity_score,
            t.severity_rank,
            rows.len()
        );
        let lbl_pfas = t
            .pfas_exceed_pop_pct
            .map(|v| format!("{v:.1}% ({} ppl)", fmt_millions_people(t.pfas_exceed_pop)))
            .unwrap_or_else(|| "—".into());
        let lbl_lead = t
            .lead_per_1k
            .map(|v| format!("{v:.1} / 1k"))
            .unwrap_or_else(|| "—".into());
        let lbl_health = t
            .health_vio_sys_pct
            .map(|v| format!("{v:.1}% ({} CWS)", t.health_vio_cws))
            .unwrap_or_else(|| "—".into());
        let lbl_need = t
            .need_per_cap
            .map(|v| format!("${}/person", number(v.round())))
            .unwrap_or_else(|| "—".into());
        let lbl_wells = t
            .well_pct
            .map(|v| format!("{v:.1}%"))
            .unwrap_or_else(|| "—".into());
        let lbl_home = r
            .home_use_l
            .map(|v| format!("{} L/day", number(v.round())))
            .unwrap_or_else(|| "—".into());

        let short_val = format!("{:.0}", t.severity_score);
        let title_txt = format!(
            "{} [{}] — Rank #{}: {} · Top driver: {}",
            r.name,
            r.tier.code(),
            t.severity_rank,
            lbl_sev,
            t.top_driver
        );

        let _ = write!(
            out,
            r##"          <a class="us-tile" href="{}" data-us-tile data-state="{}" data-short="{}" data-tier="{}" data-rank="#{}" data-driver="{}" data-m-severity="{:.2}" data-m-pfas="{:.2}" data-m-lead="{:.2}" data-m-health="{:.2}" data-m-need="{:.1}" data-m-wells="{:.2}" data-m-home="{:.1}" data-lbl-severity="{}" data-lbl-pfas="{}" data-lbl-lead="{}" data-lbl-health="{}" data-lbl-need="{}" data-lbl-wells="{}" data-lbl-home="{}">
            <title>{}</title>
            <rect class="us-tile-rect" x="{x}" y="{y}" width="{tile_w}" height="{tile_h}" rx="7" fill="{fill}" stroke="{stroke}" stroke-width="{stroke_w}"/>
            <text class="us-tile-code" x="{}" y="{}" text-anchor="middle" fill="{ink}">{}</text>
            <text class="us-tile-val" x="{}" y="{}" text-anchor="middle" fill="{ink}">{short_val}</text>
"##,
            esc(&r.href),
            esc(&r.name),
            esc(&r.short_name),
            r.tier.code(),
            t.severity_rank,
            esc(t.top_driver),
            t.severity_score,
            m_pfas,
            m_lead,
            m_health,
            m_need,
            m_wells,
            m_home,
            esc(&lbl_sev),
            esc(&lbl_pfas),
            esc(&lbl_lead),
            esc(&lbl_health),
            esc(&lbl_need),
            esc(&lbl_wells),
            esc(&lbl_home),
            esc(&title_txt),
            x + tile_w / 2,
            y + 24,
            esc(&r.short_name),
            x + tile_w / 2,
            y + 42,
        );
        if is_l4 {
            let _ = writeln!(
                out,
                "            <circle cx=\"{}\" cy=\"{}\" r=\"4.5\" fill=\"#f59e0b\" stroke=\"#14191f\" stroke-width=\"1.2\"/>",
                x + tile_w - 9,
                y + 9
            );
        }
        out.push_str("          </a>\n");
    }

    let l4_names: Vec<&str> = rows
        .iter()
        .filter(|r| r.tier == PyramidTier::L4Blueprint)
        .map(|r| r.name.as_str())
        .collect();
    let n_l3_map = rows.len().saturating_sub(l4_names.len());
    if n_l3_map == 0 {
        out.push_str("        </svg>\n      </div>\n      <div class=\"us-map-foot small muted\">Gold dots mark <strong>L4 Blueprint</strong> apex — <strong>100% of all 52 core U.S. jurisdictions</strong> (50 states, D.C. &amp; Puerto Rico) plus Indian Country / Tribal Nations have graduated to Goodhart-gated L4 Engineering Blueprints.</div>\n    </div>\n");
    } else {
        let dot_word = if l4_names.len() == 1 {
            "Gold dot marks the"
        } else {
            "Gold dots mark"
        };
        let _ = writeln!(
            out,
            "        </svg>\n      </div>\n      <div class=\"us-map-foot small muted\">{dot_word} <strong>L4 Blueprint</strong> apex ({}). All {n_l3_map} other tracked U.S. jurisdictions plus Tribal Nations are at <strong>L3.5 Metro Taps &amp; Regional Hubs</strong>.</div>\n    </div>",
            esc(&l4_names.join(", ")),
        );
    }
    out
}

fn render_national_cities_section(cities: &[NationalCityRow]) -> String {
    if cities.is_empty() {
        return String::new();
    }
    let total = cities.len();
    let total_pop: u64 = cities.iter().map(|c| c.population).sum();
    let n_pfas = cities.iter().filter(|c| c.pfas_exceeds_epa).count();
    let n_lead5 = cities
        .iter()
        .filter(|c| c.lead_ppb.is_some_and(|v| v > 5.0))
        .count();
    let n_lead10 = cities
        .iter()
        .filter(|c| c.lead_ppb.is_some_and(|v| v > 10.0))
        .count();
    let n_fail = cities.iter().filter(|c| c.legal_fails > 0).count();
    let n_vio = cities.iter().filter(|c| c.sdwis_violations > 0).count();

    let mut out = String::new();
    let _ = write!(
        out,
        r#"    <section class="card nc-card" id="national-cities">
      <div class="card-head">
        <div>
          <h2 class="section-h2" style="margin:0">National {total}-Utility Tap Explorer ({} Residents)</h2>
          <p class="card-desc">Search, filter, and rank every city and Tribal utility tap check across all 50 states, D.C., Puerto Rico, and Indian Country on primary EPA SDWIS lead (90th pct), health violations, and EPA UCMR 5 PFAS data. Click any utility to jump directly into its tap dossier.</p>
        </div>
      </div>
      <div class="toolbar" id="nc-toolbar">
        <div class="filter-group" role="group" aria-label="Filter cities">
          <button type="button" class="chip active" data-nc-filter="all">All <span class="mono">{total}</span></button>
          <button type="button" class="chip" data-nc-filter="pfas">PFAS &gt; EPA MCL <span class="mono">{n_pfas}</span></button>
          <button type="button" class="chip" data-nc-filter="lead5">Lead &gt; 5 ppb (Dutch) <span class="mono">{n_lead5}</span></button>
          <button type="button" class="chip" data-nc-filter="lead10">Lead &gt; 10 ppb (2027 EPA) <span class="mono">{n_lead10}</span></button>
          <button type="button" class="chip" data-nc-filter="vio">SDWIS Health Vio <span class="mono">{n_vio}</span></button>
          <button type="button" class="chip" data-nc-filter="fail">Over Legal Bar <span class="mono">{n_fail}</span></button>
        </div>
        <div class="toolbar-right">
          <input type="search" id="nc-search" class="search-input" placeholder="Search city, utility, or state..." aria-label="Search all checked cities">
        </div>
      </div>
      <div class="table-wrap">
        <table class="data-table" id="nc-table">
          <thead>
            <tr>
              <th><button type="button" class="sort-btn" data-nc-sort="name">City &amp; State <span class="sort-arrow" aria-hidden="true">&#8597;</span></button></th>
              <th class="num"><button type="button" class="sort-btn" data-nc-sort="pop">Population <span class="sort-arrow" aria-hidden="true">&#8597;</span></button></th>
              <th class="num"><button type="button" class="sort-btn" data-nc-sort="lead">Lead (90th pct) <span class="sort-arrow" aria-hidden="true">&#8597;</span></button></th>
              <th class="num"><button type="button" class="sort-btn" data-nc-sort="pfas">Peak PFAS <span class="sort-arrow" aria-hidden="true">&#8597;</span></button></th>
              <th>Tap Status</th>
            </tr>
          </thead>
          <tbody id="nc-tbody">
"#,
        esc(&fmt_millions_people(total_pop)),
    );

    for (idx, c) in cities.iter().enumerate() {
        let extra_attr = if idx >= 25 { " data-nc-extra hidden" } else { "" };
        let lead_sort = c.lead_ppb.map_or_else(|| "-1".into(), |v| format!("{v:.3}"));
        let pfas_sort = c
            .peak_pfas_ppt
            .map_or_else(|| "-1".into(), |v| format!("{v:.3}"));
        let lead_cell = match c.lead_ppb {
            Some(v) if v > 10.0 => format!(
                "<span class=\"txt-fail\"><strong>{} ppb</strong></span>",
                esc(&number(v))
            ),
            Some(v) if v > 5.0 => format!(
                "<span class=\"txt-warn\"><strong>{} ppb</strong></span>",
                esc(&number(v))
            ),
            Some(v) => format!("{} ppb", esc(&number(v))),
            None => "<span class=\"val-na\">—</span>".into(),
        };
        let pfas_cell = match (c.peak_pfas_ppt, c.peak_pfas_name.as_deref()) {
            (Some(v), Some(nm)) if c.pfas_exceeds_epa => format!(
                "<span class=\"txt-fail\"><strong>{} ppt</strong></span> <span class=\"cell-sub-inline\">{}</span>",
                esc(&number(v)),
                esc(nm)
            ),
            (Some(v), Some(nm)) => format!(
                "{} ppt <span class=\"cell-sub-inline\">{}</span>",
                esc(&number(v)),
                esc(nm)
            ),
            _ => "<span class=\"val-na\">ND</span>".into(),
        };
        let pop_txt = if c.population > 0 {
            fmt_millions_people(c.population)
        } else {
            "—".into()
        };
        let search_txt = format!(
            "{} {} {} {} {}",
            c.city_name, c.utility, c.state_name, c.state_short, c.status_label
        )
        .to_lowercase();
        let vio_pill = if c.sdwis_violations > 0 && c.status_label != "SDWIS health vio" {
            format!(" <span class=\"pill pill-fail mono\">{} vio</span>", c.sdwis_violations)
        } else {
            String::new()
        };
        let _ = writeln!(
            out,
            "            <tr data-nc-row{extra_attr} data-nc-pfas=\"{}\" data-nc-lead5=\"{}\" data-nc-lead10=\"{}\" data-nc-vio=\"{}\" data-nc-fail=\"{}\" data-nc-search=\"{}\" data-nc-name=\"{}\" data-nc-pop=\"{}\" data-nc-lead=\"{lead_sort}\" data-nc-pfas-val=\"{pfas_sort}\"><td><a class=\"state-row-link\" href=\"{}\"><span class=\"mono state-code-box\">{}</span> <strong>{}</strong></a><div class=\"cell-sub\">{} · {}</div></td><td class=\"num mono\">{}</td><td class=\"num mono\">{lead_cell}</td><td class=\"num mono\">{pfas_cell}</td><td><span class=\"pill {}\">{}</span>{vio_pill}</td></tr>",
            if c.pfas_exceeds_epa { "1" } else { "0" },
            if c.lead_ppb.is_some_and(|v| v > 5.0) { "1" } else { "0" },
            if c.lead_ppb.is_some_and(|v| v > 10.0) { "1" } else { "0" },
            if c.sdwis_violations > 0 { "1" } else { "0" },
            if c.legal_fails > 0 { "1" } else { "0" },
            esc(&search_txt),
            esc(&c.city_name.to_lowercase()),
            c.population,
            esc(&c.href),
            esc(&c.state_short),
            esc(&c.city_name),
            esc(&c.state_name),
            esc(&c.utility),
            esc(&pop_txt),
            c.status_cls,
            esc(c.status_label),
        );
    }

    let _ = write!(
        out,
        r#"          </tbody>
        </table>
      </div>
      <p class="empty-msg" id="nc-empty" hidden>No cities match that filter.</p>
      <div class="nc-more-wrap">
        <button type="button" class="chip" id="nc-show-all" data-total="{total}">Show all {total} cities</button>
      </div>
    </section>
"#
    );
    out
}

fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn render_national_comparison_and_funding_tool(
    all_rows: &[StateDirectoryRow],
    core_rows: &[StateDirectoryRow],
    core_triage: &[ComputedTriage],
) -> String {
    if all_rows.is_empty() {
        return String::new();
    }

    let mut rank_by_id = std::collections::HashMap::with_capacity(core_rows.len());
    for (i, r) in core_rows.iter().enumerate() {
        rank_by_id.insert(r.id.as_str(), &core_triage[i]);
    }

    let mut ordered: Vec<&StateDirectoryRow> = all_rows.iter().collect();
    ordered.sort_by(|a, b| a.kind.is_overlay().cmp(&b.kind.is_overlay()).then_with(|| a.name.cmp(&b.name)));

    let mut json = String::with_capacity(16_384);
    json.push('[');
    for (i, r) in ordered.iter().enumerate() {
        if i > 0 {
            json.push(',');
        }
        let ft = r.federal_triage.as_ref();
        let pop = ft.map(|f| f.population).unwrap_or(0);
        let need_bn = r.funding_need_bn.unwrap_or(0.0);
        let lead_lines = r.lead_lines.unwrap_or(0.0);
        let wells = r.private_well_people.unwrap_or(0.0);
        let home_l = r.home_use_l.unwrap_or(-1.0);
        let hb_cws = ft.map(|f| f.cws_health_vio_count).unwrap_or(0);
        let sv_cws = ft.map(|f| f.cws_serious_vio_count).unwrap_or(0);
        let active_cws = ft.map(|f| f.cws_count).unwrap_or(0);
        let hb_pct = ft.map(|f| f.health_vio_sys_pct()).unwrap_or(-1.0);
        let pfas_pop = ft.map(|f| f.ucmr5_pfas_exceed_pop).unwrap_or(0);
        let pfas_pct = ft.map(|f| f.pfas_exceed_pop_pct()).unwrap_or(-1.0);
        let tri = rank_by_id.get(r.id.as_str()).copied();
        let rank = tri.map(|t| t.severity_rank).unwrap_or(0);
        let score = tri.map(|t| t.severity_score).unwrap_or(-1.0);
        let driver = tri.map(|t| t.top_driver).unwrap_or("Federal Trust Overlay");
        let climate_lbl = match r.climate {
            ClimateProfile::Arid => "Arid",
            ClimateProfile::Mixed => "Mixed",
            ClimateProfile::WaterRich => "Water-rich",
        };
        let _ = write!(
            json,
            "{{\"id\":{},\"name\":{},\"short\":{},\"href\":{},\"overlay\":{},\"climate\":{},\"pop\":{},\"need_bn\":{:.2},\"srf_base_m\":{:.2},\"iija_m\":{:.2},\"lead\":{:.0},\"pfas_pop\":{},\"pfas_pct\":{:.2},\"hb_cws\":{},\"sv_cws\":{},\"active_cws\":{},\"hb_pct\":{:.2},\"wells\":{:.0},\"home_l\":{:.1},\"rank\":{},\"score\":{:.1},\"driver\":{},\"l4_base_m\":{:.1},\"l4_cert_m\":{:.1},\"l4_saved_m\":{:.1},\"l4_pop\":{},\"l4_models\":{}}}",
            json_str(&r.id),
            json_str(&r.name),
            json_str(&r.short_name),
            json_str(&r.href),
            r.kind.is_overlay(),
            json_str(climate_lbl),
            pop,
            need_bn,
            r.srf_base_fy26_m,
            r.iija_fy26_m,
            lead_lines,
            pfas_pop,
            pfas_pct,
            hb_cws,
            sv_cws,
            active_cws,
            hb_pct,
            wells,
            home_l,
            rank,
            score,
            json_str(driver),
            r.l4_baseline_capex_m,
            r.l4_certified_capex_m,
            r.l4_capex_saved_m,
            r.l4_modeled_pop,
            r.l4_models_count,
        );
    }
    json.push(']');

    let mut options_html = String::new();
    for r in &ordered {
        let suffix = if r.kind.is_overlay() { " (Federal Overlay)" } else { "" };
        let _ = writeln!(
            options_html,
            "            <option value=\"{}\">{}{suffix}</option>",
            esc(&r.id),
            esc(&r.name),
        );
    }

    let total_base_srf_bn: f64 = all_rows.iter().map(|r| r.srf_base_fy26_m).sum::<f64>() / 1000.0;
    let total_iija_bn: f64 = all_rows.iter().map(|r| r.iija_fy26_m).sum::<f64>() / 1000.0;
    let total_need_bn_all: f64 = all_rows.iter().filter_map(|r| r.funding_need_bn).sum();

    let mut out = String::new();
    let _ = write!(
        out,
        r##"    <section class="card nat-tool-card" id="national-funding-tool" aria-label="National Comparison and Federal Funding Allocator">
      <div class="card-head">
        <div>
          <h2 class="section-h2" style="margin:0">National Comparison &amp; Federal Funding Allocator ({n_all} Jurisdictions)</h2>
          <p class="card-desc">Every number below comes straight from validated EPA FY 2026 SRF allotments (<strong>${total_base_srf_bn:.2}B/yr</strong> recurring base + <strong>${total_iija_bn:.2}B</strong> expiring FY26 IIJA), EPA 7th DWINSA + 2022 CWNS (<strong>${total_need_bn_all:.0}B</strong> 20-yr backlog), UCMR 5, SDWIS, and our 107 CortenForge L4 blueprints. Compare any 2&ndash;4 jurisdictions head-to-head or reallocate federal water funding live.</p>
        </div>
        <div class="filter-group" role="tablist" aria-label="National tool mode">
          <button type="button" class="chip active" role="tab" aria-selected="true" data-nt-tab="allocator">Federal Funding Allocator</button>
          <button type="button" class="chip" role="tab" aria-selected="false" data-nt-tab="compare">Head-to-Head Comparator (2&ndash;4)</button>
        </div>
      </div>

      <div id="nt-panel-allocator" data-nt-panel="allocator">
        <div class="sb-presets-wrap" style="margin-bottom:0.85rem">
          <div class="small muted" style="margin-bottom:0.35rem;font-weight:600">One-click federal policy scenarios:</div>
          <div class="filter-group" id="nt-alloc-presets">
            <button type="button" class="chip" data-nt-preset="cliff">Post-IIJA Base Cliff ($1.1B/yr)</button>
            <button type="button" class="chip" data-nt-preset="fy26">FY26 Base + IIJA ($7.1B/yr)</button>
            <button type="button" class="chip active" data-nt-preset="health">Health &amp; PFAS Triage ($15B/yr)</button>
            <button type="button" class="chip" data-nt-preset="lead">Lead-Free 2037 Push ($20B/yr)</button>
            <button type="button" class="chip" data-nt-preset="half">50% Federal Match ($32B/yr)</button>
          </div>
        </div>

        <div class="nt-alloc-layout">
          <div class="nt-controls-panel">
            <div class="sb-ctrl">
              <div class="sb-ctrl-head"><label for="nt-budget">Annual Federal Water Appropriation</label><span class="sb-ctrl-val mono" id="nt-v-budget">$15.0B/yr</span></div>
              <input type="range" id="nt-budget" min="1.0" max="65.0" step="0.5" value="15.0">
            </div>
            <div class="sb-ctrl">
              <div class="sb-ctrl-head"><label for="nt-tribal">Tribal Nations Trust Set-Aside (%)</label><span class="sb-ctrl-val mono" id="nt-v-tribal">3.5%</span></div>
              <input type="range" id="nt-tribal" min="1.0" max="10.0" step="0.5" value="3.5">
            </div>
            <div class="nt-weights-head small muted">Formula weights across the 52 core jurisdictions (auto-normalized to 100%):</div>
            <div class="sb-ctrl">
              <div class="sb-ctrl-head"><label for="nt-w-need">EPA 20-Yr Capital Backlog ($)</label><span class="sb-ctrl-val mono" id="nt-v-w-need">35%</span></div>
              <input type="range" id="nt-w-need" min="0" max="100" step="5" value="35">
            </div>
            <div class="sb-ctrl">
              <div class="sb-ctrl-head"><label for="nt-w-health">SDWIS Health Violations &amp; SVs</label><span class="sb-ctrl-val mono" id="nt-v-w-health">25%</span></div>
              <input type="range" id="nt-w-health" min="0" max="100" step="5" value="25">
            </div>
            <div class="sb-ctrl">
              <div class="sb-ctrl-head"><label for="nt-w-pfas">UCMR 5 PFAS &gt; EPA MCL</label><span class="sb-ctrl-val mono" id="nt-v-w-pfas">20%</span></div>
              <input type="range" id="nt-w-pfas" min="0" max="100" step="5" value="20">
            </div>
            <div class="sb-ctrl">
              <div class="sb-ctrl-head"><label for="nt-w-lead">Lead Service Lines (2037 LCRI)</label><span class="sb-ctrl-val mono" id="nt-v-w-lead">15%</span></div>
              <input type="range" id="nt-w-lead" min="0" max="100" step="5" value="15">
            </div>
            <div class="sb-ctrl">
              <div class="sb-ctrl-head"><label for="nt-w-equity">Per-Capita Backlog / Small-System Equity</label><span class="sb-ctrl-val mono" id="nt-v-w-equity">5%</span></div>
              <input type="range" id="nt-w-equity" min="0" max="100" step="5" value="5">
            </div>
            <label class="nt-check-row">
              <input type="checkbox" id="nt-regional-eff" checked>
              <span><strong>Apply CortenForge L4 regionalization efficiency</strong> <span class="small muted">(applies each state&rsquo;s verified avoided-capex ratio, capped at 25% of statewide backlog)</span></span>
            </label>
          </div>

          <div class="nt-results-panel">
            <div class="sb-kpi-grid" id="nt-alloc-kpis"></div>
            <div class="small muted" style="margin:0.75rem 0 0.35rem;font-weight:600">Top 12 recipients under this formula (solid bar = simulated annual award · dark tick = current FY26 EPA Base SRF):</div>
            <div class="sb-bars" id="nt-alloc-bars"></div>
          </div>
        </div>

        <div class="toolbar" style="margin-top:0.9rem">
          <div class="filter-group" role="group" aria-label="Sort allocation table">
            <button type="button" class="chip active" data-nt-sort="alloc">Sort: Annual Award ($M)</button>
            <button type="button" class="chip" data-nt-sort="percap">$/Person/Yr</button>
            <button type="button" class="chip" data-nt-sort="mult">vs. FY26 Base SRF</button>
            <button type="button" class="chip" data-nt-sort="years">Fastest Backlog Clear</button>
          </div>
          <div class="toolbar-right">
            <input type="search" id="nt-alloc-search" class="search-input" placeholder="Filter 53 jurisdictions..." aria-label="Filter allocation table">
            <button type="button" class="chip no-print" id="nt-alloc-copy-link">Copy Share Link</button>
            <button type="button" class="chip no-print" id="nt-export-csv">Export Allocation CSV</button>
          </div>
        </div>

        <div class="table-wrap nt-table-scroll">
          <table class="data-table" id="nt-alloc-table">
            <thead>
              <tr>
                <th>Jurisdiction</th>
                <th class="num">Simulated Award</th>
                <th class="num">$/Resident/Yr</th>
                <th class="num">FY26 Base SRF</th>
                <th class="num">Shift vs. Base</th>
                <th class="num">20-Yr Need Covered</th>
                <th class="num">Yrs to Clear</th>
                <th>L4 Action</th>
              </tr>
            </thead>
            <tbody id="nt-alloc-tbody"></tbody>
          </table>
        </div>
      </div>

      <div id="nt-panel-compare" data-nt-panel="compare" hidden>
        <div class="sb-presets-wrap" style="margin-bottom:0.8rem">
          <div class="small muted" style="margin-bottom:0.35rem;font-weight:600">Quick side-by-side matchups:</div>
          <div class="filter-group" id="nt-cmp-presets">
            <button type="button" class="chip active" data-nt-matchup="minnesota,wisconsin,michigan,new_jersey">MN vs. Great Lakes &amp; PFAS Peers</button>
            <button type="button" class="chip" data-nt-matchup="puerto_rico,west_virginia,louisiana,tribal_nations">Acute Crisis Tier (PR · WV · LA · Tribal)</button>
            <button type="button" class="chip" data-nt-matchup="california,arizona,nevada,colorado">Arid Colorado Basin (CA · AZ · NV · CO)</button>
            <button type="button" class="chip" data-nt-matchup="florida,illinois,ohio,pennsylvania">Lead-Line Belt (FL · IL · OH · PA)</button>
          </div>
        </div>
        <div class="nt-cmp-selectors">
          <label class="nt-sel-wrap"><span class="small muted">Jurisdiction A</span><select id="nt-cmp-0" class="state-select">{options_html}</select></label>
          <label class="nt-sel-wrap"><span class="small muted">Jurisdiction B</span><select id="nt-cmp-1" class="state-select">{options_html}</select></label>
          <label class="nt-sel-wrap"><span class="small muted">Jurisdiction C (optional)</span><select id="nt-cmp-2" class="state-select"><option value="">— None —</option>{options_html}</select></label>
          <label class="nt-sel-wrap"><span class="small muted">Jurisdiction D (optional)</span><select id="nt-cmp-3" class="state-select"><option value="">— None —</option>{options_html}</select></label>
        </div>
        <div class="toolbar no-print" style="margin-top:0.75rem">
          <div class="small muted">Share or export this exact 2&ndash;4 jurisdiction comparison directly:</div>
          <div class="toolbar-right">
            <button type="button" class="chip" id="nt-cmp-copy-link">Copy Share Link</button>
            <button type="button" class="chip" id="nt-cmp-export-csv">Export Comparison CSV</button>
            <button type="button" class="chip" id="nt-cmp-print" data-print-brief>Print / Save (PDF)</button>
          </div>
        </div>
        <div class="table-wrap" style="margin-top:0.5rem">
          <table class="data-table nt-cmp-table" id="nt-cmp-table">
            <thead id="nt-cmp-thead"></thead>
            <tbody id="nt-cmp-tbody"></tbody>
          </table>
        </div>
      </div>

      <script type="application/json" id="nat-tool-data">{json}</script>
    </section>
"##,
        n_all = all_rows.len(),
    );
    out
}

fn render_public_data_blind_spots(
    all_rows: &[StateDirectoryRow],
    cities: &[NationalCityRow],
    total_wells: f64,
) -> String {
    let total_j = all_rows.len();
    let wl_meas = all_rows.iter().filter(|r| r.has_water_loss).count();
    let wl_unmeas = total_j.saturating_sub(wl_meas);
    let reuse_meas = all_rows.iter().filter(|r| r.has_wastewater_reuse).count();
    let reuse_unmeas = total_j.saturating_sub(reuse_meas);
    let missing_lead_cities = cities.iter().filter(|c| c.lead_ppb.is_none()).count();
    let total_cities = cities.len();
    let wells_txt = fmt_millions_people(total_wells.round() as u64);
    format!(
        r#"    <section class="card" id="public-data-blind-spots" aria-label="Public Data Blind Spots">
      <div class="card-head">
        <div>
          <h2 class="section-h2" style="margin:0">Public Data Blind Spots — What Federal Agencies Still Don&rsquo;t Report</h2>
          <p class="card-desc">We never fill a gap with a guess. Every blank cell on this site marks a real measurement blind spot in U.S. public water reporting—not an overlooked table.</p>
        </div>
      </div>
      <div class="pillar-strip">
        <div class="pillar-box">
          <div class="pillar-title">Utility Water Loss (Leaks)</div>
          <p class="small" style="margin:0.25rem 0 0"><strong>{wl_unmeas}/{total_j} unmeasured federally.</strong> Neither EPA nor USGS collects uniform AWWA M36 water-loss audits nationwide (only {wl_meas}/{total_j} states carry state-published audits in our dataset so far).</p>
        </div>
        <div class="pillar-box">
          <div class="pillar-title">Wastewater Reuse &amp; Drought Supply</div>
          <p class="small" style="margin:0.25rem 0 0"><strong>{reuse_unmeas}/{total_j} unmeasured federally.</strong> No federal agency publishes uniform state-by-state potable/non-potable reuse shares or weather-proof supply percentages (only {reuse_meas}/{total_j} carry an official state reuse inventory so far).</p>
        </div>
        <div class="pillar-box">
          <div class="pillar-title">Private-Well Water Quality</div>
          <p class="small" style="margin:0.25rem 0 0"><strong>{wells_txt} residents untested.</strong> Private domestic wells are exempt from EPA&rsquo;s Safe Drinking Water Act—USGS 2015 estimates headcount only, with no national nitrate, arsenic, or PFAS testing requirement.</p>
        </div>
        <div class="pillar-box">
          <div class="pillar-title">Tribal &amp; Territorial Reporting Gaps</div>
          <p class="small" style="margin:0.25rem 0 0"><strong>Split ledgers.</strong> EPA CWNS omits Tribal wastewater (tracked separately by IHS), EPA&rsquo;s Sept 2025 lead-line table omits Tribal totals, and {missing_lead_cities} of {total_cities} checked utilities (3 Puerto Rico systems) have zero LCR lead entries in EPA Envirofacts.</p>
        </div>
        <div class="pillar-box">
          <div class="pillar-title">Stale USGS Water-Use Cadence</div>
          <p class="small" style="margin:0.25rem 0 0"><strong>2015 national baseline.</strong> Statewide public-supply residential use (L/person/day) and private-well population still rely on USGS&rsquo;s 2015 national circular because the 2020 update remains incomplete across states.</p>
        </div>
        <div class="pillar-box">
          <div class="pillar-title">Impaired-Waters Denominators</div>
          <p class="small" style="margin:0.25rem 0 0"><strong>Assessed share only.</strong> EPA ATTAINS measures the % of <em>assessed</em> waters impaired across all 52 core jurisdictions, but states assess very different fractions of their rivers and lakes each cycle.</p>
        </div>
      </div>
    </section>
"#
    )
}

fn render_overlay_spotlights(overlays: &[StateDirectoryRow]) -> String {
    if overlays.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    for o in overlays {
        let mut stats = String::new();
        if let Some(ft) = &o.federal_triage {
            let _ = write!(
                stats,
                "<span class=\"tribal-stat-pill mono\"><strong>{}</strong> active Tribal CWS ({} served)</span>",
                esc(&number(ft.cws_count as f64)),
                esc(&fmt_millions_people(ft.population)),
            );
            let _ = write!(
                stats,
                "<span class=\"tribal-stat-pill mono\"><strong class=\"txt-fail\">{:.1}%</strong> 3-yr health vio ({} CWS · {} SV)</span>",
                ft.health_vio_sys_pct(),
                ft.cws_health_vio_count,
                ft.cws_serious_vio_count,
            );
            let _ = write!(
                stats,
                "<span class=\"tribal-stat-pill mono\"><strong>{:.1}%</strong> UCMR 5 PFAS &gt; MCL ({} ppl)</span>",
                ft.pfas_exceed_pop_pct(),
                esc(&fmt_millions_people(ft.ucmr5_pfas_exceed_pop)),
            );
        }
        if let Some(bn) = o.funding_need_bn {
            let _ = write!(
                stats,
                "<span class=\"tribal-stat-pill mono\"><strong>${bn:.1}B</strong> separate EPA 7th DWINSA need</span>",
            );
        }
        let _ = write!(
            stats,
            "<span class=\"tribal-stat-pill mono\"><strong>{}</strong> flagship Tribal utilities checked</span>",
            o.cities_count,
        );
        let _ = write!(
            out,
            r#"    <section class="tribal-spotlight" data-tribal-overlay aria-label="{}">
      <div class="tribal-spotlight-top">
        <div class="tribal-spotlight-title">
          <span class="tier-badge tier-{} mono">{} · Federal Overlay</span>
          <strong>{}</strong>
        </div>
        <a class="tribal-cta" href="{}">Open {} Scorecard &amp; {} Utility Checks &rarr;</a>
      </div>
      <p class="small" style="margin:0;color:var(--ink-2)">Tracked alongside (never double-counted inside) the 52 state/territory rankings because EPA strips Tribal &amp; Alaska Native Village drinking-water needs ($4.07B in 7th DWINSA) out of every state row, CWNS excludes Tribal wastewater (tracked separately by IHS), and EPA Regions 1&ndash;10 directly regulate 599 of 748 Tribal CWS (with Navajo Nation holding the sole Tribal SDWA primacy).</p>
      <div class="tribal-spotlight-stats">{stats}</div>
    </section>
"#,
            esc(&o.name),
            o.tier.level(),
            o.tier.code(),
            esc(&o.name),
            esc(&o.href),
            esc(&o.name),
            o.cities_count,
        );
    }
    out
}

/// Build the unified National Pyramid Directory (`site/index.html`) without city explorer rows.
pub fn build_national_directory(rows: &[StateDirectoryRow], states: &[SiteStateLink]) -> String {
    build_national_directory_with_cities(rows, &[], states)
}

/// Build the unified National Pyramid Directory (`site/index.html`) ranking
/// and comparing every tracked U.S. jurisdiction from L4 Blueprint apex down to L1 federal baseline,
/// paired with an interactive 52-tile U.S. SVG map (50 states + D.C. & PR), federal Tribal overlay
/// spotlight (zero double-counting), 6-pillar federal Priority Triage,
/// and the searchable National Utility Tap Explorer.
pub fn build_national_directory_with_cities(
    all_rows: &[StateDirectoryRow],
    cities: &[NationalCityRow],
    states: &[SiteStateLink],
) -> String {
    let rows_vec: Vec<StateDirectoryRow> = all_rows
        .iter()
        .filter(|r| !r.kind.is_overlay())
        .cloned()
        .collect();
    let overlays: Vec<StateDirectoryRow> = all_rows
        .iter()
        .filter(|r| r.kind.is_overlay())
        .cloned()
        .collect();
    let rows: &[StateDirectoryRow] = &rows_vec;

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
    let total_cities: usize = all_rows.iter().map(|r| r.cities_count).sum();
    let total_counties: usize = all_rows.iter().map(|r| r.counties_count).sum();
    let total_active_cws: usize = all_rows.iter().map(|r| r.active_cws_count).sum();
    let total_projects: usize = all_rows.iter().map(|r| r.projects_count).sum();
    let total_proj_low_bn: f64 = all_rows.iter().map(|r| r.projects_capex_low_m).sum::<f64>() / 1000.0;
    let total_proj_high_bn: f64 = all_rows.iter().map(|r| r.projects_capex_high_m).sum::<f64>() / 1000.0;
    let total_j_all = all_rows.len();
    let total_regional_j: usize = all_rows
        .iter()
        .filter(|r| r.regional_hubs_count > 0 && r.regional_corridors_count > 0)
        .count();
    let total_hubs: usize = all_rows.iter().map(|r| r.regional_hubs_count).sum();
    let total_corridors: usize = all_rows.iter().map(|r| r.regional_corridors_count).sum();
    let total_hub_comm: u32 = all_rows.iter().map(|r| r.regional_communities_served).sum();
    let total_headroom_mgd: f64 = all_rows.iter().map(|r| r.regional_headroom_mgd).sum();
    let all_l35_done = total_j_all > 0 && total_regional_j == total_j_all;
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

    // Top 6 states next in queue to diamond upward: L1 -> L3 -> L4, then spotlight worst 6 L4 once 100% complete!
    let all_l1_done = n_l1 == 0;
    let all_l4_done = n_total > 0 && n_l4 == n_total;
    let queue_target_tier = if all_l4_done {
        PyramidTier::L4Blueprint
    } else if all_l1_done {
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
    let (queue_heading, queue_desc, queue_badge_cls, queue_badge_txt) = if all_l4_done {
        (
            "Priority Triage: Highest-Severity U.S. Jurisdictions (All 53/53 L4 Blueprints Live)",
            "Every U.S. state, D.C., Puerto Rico, and Tribal Nations overlay (53/53) now carries Goodhart-gated CortenForge L4 physical models and a sequenced 10-year Blueprint — these 6 highest-severity jurisdictions represent the most urgent national execution priorities across all 6 uniform federal risk pillars.",
            "tier-4",
            "L4 · Blueprint Live",
        )
    } else if all_l1_done && all_l35_done {
        (
            "Priority Triage: Worst L3.5 Jurisdictions Next for L4 Engineering Blueprint",
            "All 50 U.S. states, D.C., Puerto Rico, and Tribal Nations have graduated through L3.5 Metro Taps & Regional Hubs — these highest-severity jurisdictions are next in queue for Goodhart-gated L4 CortenForge engineering blueprints, ranked across 6 uniform federal risk pillars.",
            "tier-3",
            "L3.5 &rarr; L4 next",
        )
    } else if all_l1_done {
        (
            "Priority Triage: Worst L3 Jurisdictions Next for L4 Engineering Blueprint",
            "All 50 U.S. states, D.C., and Puerto Rico have graduated from L1 Federal Baseline to L3 Metro Taps or L4 Blueprint — these highest-severity L3 jurisdictions are next in queue for Goodhart-gated L4 engineering blueprints, ranked across 6 uniform federal risk pillars.",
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
  <title>American Water — 50 States, D.C. &amp; Puerto Rico Priority Triage</title>
  <meta name="description" content="Ranks all 50 U.S. states, D.C., and Puerto Rico ({n_total} jurisdictions) on uniform federal drinking-water risk (EPA ECHO health violations, UCMR 5 PFAS, lead density, capital backlog, private wells, home use) to find where help is needed most.">
  <link rel="stylesheet" href="style.css">
  <script src="app.js" defer></script>
</head>
<body>
  <header class="site-header">
"#
    );
    html.push_str(&render_pyramid_topbar(states, "index.html", true, None));
    let bp_word = if n_l4 == 1 { "blueprint" } else { "blueprints" };
    let tier_status_pill = if all_l4_done {
        "<span>Tribal L4 overlay</span>".to_string()
    } else {
        format!("<span>{n_l3} L3.5 regional hubs</span>")
    };
    let _ = write!(
        html,
        r#"    <div class="container header-inner">
      <div>
        <div class="brand">American Water <span class="tier-badge tier-4 mono">50 States + DC &amp; PR</span></div>
        <div class="tagline">Ranking all 50 U.S. states, D.C., and Puerto Rico on uniform federal drinking-water risk — finding where help is needed most, then diamonding upward</div>
      </div>
      <div class="meta-pills mono">
        <span>{n_total} jurisdictions + Tribal overlay</span>
        <span>{n_l4} L4 {bp_word}</span>
        {tier_status_pill}
        <span>{total_cities} flagship cities</span>
        <span>{} counties &middot; {} active CWS</span>
        <span>{total_hubs} hubs &middot; {total_corridors} corridors (+{} MGD)</span>
        <span>{total_projects} capital projects (${total_proj_low_bn:.0}B&ndash;${total_proj_high_bn:.0}B)</span>
      </div>
    </div>
  </header>

  <main class="container main-content" id="national-directory">
    <section class="card zip-hero-card" id="zip-hero" aria-label="Check Your Tap Water by ZIP or County">
      <div class="zip-hero-head">
        <div>
          <div class="zip-hero-eyebrow mono">Instant Tap-Water Report Card &middot; All 34,877 U.S. ZIPs &middot; 49,213 Utilities</div>
          <h1 class="zip-hero-title">Check your tap water in 5 seconds.</h1>
          <p class="zip-hero-sub">Enter any 5-digit U.S. ZIP code or county to see forever chemicals (PFAS), lead, recent safety violations, private-well risk, and what actually fixes it&mdash;translated into plain English alongside U.S. limits and European health bars.</p>
        </div>
      </div>
      <div class="zip-hero-form no-print">
        <input type="search" id="zip-hero-input" class="zip-hero-input" list="ncs-cmp-datalist" placeholder="Type any 5-digit ZIP (e.g. 55101) or county name..." autocomplete="off" aria-label="Enter 5-digit U.S. ZIP code or county">
        <button type="button" class="zip-hero-btn" id="zip-hero-go">Check Water</button>
      </div>
      <div class="zip-hero-examples no-print">
        <span class="small muted">Try one:</span>
        <button type="button" class="chip" data-zip-try="55101">55101 &middot; St. Paul, MN</button>
        <button type="button" class="chip" data-zip-try="55082">55082 &middot; Washington Co., MN</button>
        <button type="button" class="chip" data-zip-try="93301">93301 &middot; Kern Co., CA</button>
        <button type="button" class="chip" data-zip-try="25301">25301 &middot; Charleston, WV</button>
        <button type="button" class="chip" data-zip-try="00901">00901 &middot; San Juan, PR</button>
        <button type="button" class="chip" data-zip-try="86515">86515 &middot; Window Rock (Tribal)</button>
      </div>
      <div class="small muted" id="zip-hero-status" style="margin-top:0.5rem" hidden></div>
      <div id="zip-hero-switcher" class="filter-group no-print" style="margin-top:0.45rem" hidden></div>
      <div id="zip-quote-card" class="zip-quote-card" hidden></div>
    </section>

    <nav class="hub-nav-bar no-print" id="hub-nav-bar" role="tablist" aria-label="Explore national water data">
      <button type="button" class="hub-tab active" role="tab" aria-selected="true" data-hub-tab="overview">Overview &amp; U.S. Map <span class="hub-tab-count mono">53</span></button>
      <button type="button" class="hub-tab" role="tab" aria-selected="false" data-hub-tab="funding">Compare States &amp; Funding <span class="hub-tab-count mono">107 L4</span></button>
      <button type="button" class="hub-tab" role="tab" aria-selected="false" data-hub-tab="counties">All Counties &amp; Comparator <span class="hub-tab-count mono">{}</span></button>
      <button type="button" class="hub-tab" role="tab" aria-selected="false" data-hub-tab="cities">Flagship Cities &amp; Briefings <span class="hub-tab-count mono">{total_cities}</span></button>
    </nav>

    <div class="hub-panel" id="hub-panel-overview" data-hub-panel="overview">
"#,
        esc(&number(total_counties as f64)),
        esc(&number(total_active_cws as f64)),
        esc(&number(total_headroom_mgd.round())),
        esc(&number(total_counties as f64)),
    );
    if let Some(apex) = rows.iter().find(|r| r.tier == PyramidTier::L4Blueprint) {
        let _ = write!(
            html,
            r##"    <div class="vision-banner">
      <div class="vision-copy">
        <span class="pill pill-pass mono">L4 Flagship Blueprint</span>
        <strong>{}</strong> is our flagship L4 engineering apex — part of <strong>53/53 L4 jurisdictions (107 CortenForge Goodhart-gated models)</strong> all running live in your browser via Rust&rarr;WASM.
      </div>
      <div class="vision-actions">
        <a class="vision-cta" href="#national-county-search" data-jump-hub="counties">Browse All {} Counties &rarr;</a>
        <a class="vision-cta" href="#national-funding-tool" data-jump-hub="funding">Compare States &amp; Funding &rarr;</a>
        <a class="vision-cta" href="{}">Open {} L4 Blueprint &rarr;</a>
      </div>
    </div>
"##,
            esc(&apex.name),
            esc(&number(total_counties as f64)),
            esc(&apex.href),
            esc(&apex.name),
        );
    }
    let _ = write!(
        html,
        r#"    <div class="kpi-grid">
      <article class="kpi-card">
        <div class="kpi-label">Combined 20-yr EPA need</div>
        <div class="kpi-big mono">${}B</div>
        <div class="kpi-foot">${}/resident avg across {n_total} jurisdictions (7th DWINSA + 2022 CWNS)</div>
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
    html.push_str(&render_us_tile_map(rows, &triage));
    html.push_str(&render_overlay_spotlights(&overlays));
    let _ = write!(
        html,
        r#"    <div class="card triage-card-wrap">
      <div class="card-head">
        <div>
          <h2 class="section-h2" style="margin:0">{queue_heading}</h2>
          <p class="card-desc">{queue_desc}</p>
        </div>
      </div>
      <div class="triage-queue-grid">
"#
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
        <p class="small muted" style="margin:0.45rem 0 0">Every jurisdiction is scored on the exact same 6 uniform federal datasets using equal-weighted mid-rank percentiles (0 = best of all 52, 100 = worst): (1) <strong>Tap Health Violations</strong> — EPA ECHO/SDWIS 2026 active CWS 3-year health-violation rate + 1.5&times; EPA Serious Violator rate (using system failure rates rather than raw city headcount so one large-city flag like New York City does not obscure chronic systemwide breakdowns in Puerto Rico, West Virginia, and Louisiana); (2) <strong>PFAS Exceedance</strong> — EPA UCMR 5 July 2026 average of % tested utilities and % tested population with a sample above 2024 federal PFAS MCLs; (3) <strong>Lead Density</strong> — EPA Sept 2025 updated lead + GRR lines per 1,000 Census 2025 residents; (4) <strong>Capital Backlog / Person</strong> — EPA 7th DWINSA + 2022 CWNS 20-year need divided by Census 2025 population; (5) <strong>Private-Well Blind Spot</strong> — USGS 2015 self-supplied domestic residents as % of population; (6) <strong>Home Water Use</strong> — USGS 2015 public-supply L/day. Switch to <strong>Total Scale</strong> in the toolbar below to rank by raw total people &amp; dollars hit instead of per-person severity.</p>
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
    let l3_disabled = if n_l3 == 0 { " disabled" } else { "" };
    let l2_disabled = if n_l2 == 0 { " disabled" } else { "" };
    let l1_disabled = if n_l1 == 0 { " disabled" } else { "" };
    let l3_meta = if all_l4_done {
        format!(
            "{total_regional_j}/{total_j_all} graduated ✓ · {total_cities} utilities · {total_hubs} regional hubs · {total_corridors} corridors · {total_projects} capital projects (${total_proj_low_bn:.0}B&ndash;${total_proj_high_bn:.0}B)"
        )
    } else if all_l1_done && n_l2 == 0 {
        format!(
            "{n_l3} {l3_word} ({total_regional_j}/{total_j_all} at L3.5+ ✓) · {total_cities} utilities · {total_hubs} regional hubs · {total_corridors} corridors · {total_projects} capital projects (${total_proj_low_bn:.0}B&ndash;${total_proj_high_bn:.0}B)"
        )
    } else {
        format!("{n_l3} {l3_word} · utility tap verdicts + auto-matched fix plans")
    };
    let l2_meta = if n_l2 == 0 && all_l1_done {
        format!("{n_total}/{n_total} graduated ✓ · state agencies, FY26 EPA SRF stacks &amp; seams complete")
    } else {
        format!("{n_l2} {l2_word} · state regulatory overrides &amp; funding stack")
    };
    let l1_meta = if all_l1_done {
        format!("{n_total}/{n_total} covered ✓ · uniform federal foundation complete")
    } else {
        format!("{n_l1} baseline-only ({n_total} total covered) · uniform federal tables")
    };
    let _ = write!(
        html,
        r#"        <button type="button" class="pyr-band pyr-l4" data-dir-tier="4">
          <span class="pyr-code mono">L4 · APEX</span>
          <strong>Regional Blueprint &amp; Live WASM Sandbox</strong>
          <span class="pyr-meta mono">{n_l4} {l4_word} · 10-yr capacity balance + CortenForge physics</span>
        </button>
        <button type="button" class="pyr-band pyr-l3" data-dir-tier="3"{l3_disabled}>
          <span class="pyr-code mono">L3.5 · REGIONAL</span>
          <strong>City CCR Tap Checks, Regional Hubs &amp; Consolidation Corridors</strong>
          <span class="pyr-meta mono">{l3_meta}</span>
        </button>
        <button type="button" class="pyr-band pyr-l2" data-dir-tier="2"{l2_disabled}>
          <span class="pyr-code mono">L2 · STATE RULES</span>
          <strong>State Stricter MCLs, Agencies &amp; SRF Capacity</strong>
          <span class="pyr-meta mono">{l2_meta}</span>
        </button>
        <button type="button" class="pyr-band pyr-l1" data-dir-tier="1"{l1_disabled}>
          <span class="pyr-code mono">L1 · FOUNDATION</span>
          <strong>National Federal Baseline (EPA DWINSA · CWNS · ECHO · UCMR 5 · USGS)</strong>
          <span class="pyr-meta mono">{l1_meta}</span>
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
        <button class="chip" data-dir-tier-chip="3"{l3_disabled}>L3 <span class="mono">{n_l3}</span></button>
        <button class="chip" data-dir-tier-chip="2"{l2_disabled}>L2 <span class="mono">{n_l2}</span></button>
        <button class="chip" data-dir-tier-chip="1"{l1_disabled}>L1 <span class="mono">{n_l1}</span></button>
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
    </div>

    <div class="hub-panel" id="hub-panel-funding" data-hub-panel="funding" hidden>
"#,
    );
    let mut l4_rows: Vec<&StateDirectoryRow> = all_rows
        .iter()
        .filter(|r| r.tier == PyramidTier::L4Blueprint && r.l4_models_count > 0)
        .collect();
    if !l4_rows.is_empty() {
        l4_rows.sort_by(|a, b| {
            b.l4_capex_saved_m
                .partial_cmp(&a.l4_capex_saved_m)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.name.cmp(&b.name))
        });
        let l4_states_n = l4_rows.len();
        let l4_models_total: usize = l4_rows.iter().map(|r| r.l4_models_count).sum();
        let l4_passed_total: usize = l4_rows.iter().map(|r| r.l4_checks_passed).sum();
        let l4_checks_total: usize = l4_rows.iter().map(|r| r.l4_checks_total).sum();
        let l4_pop_total: u64 = l4_rows.iter().map(|r| r.l4_modeled_pop).sum();
        let l4_saved_bn: f64 = l4_rows.iter().map(|r| r.l4_capex_saved_m).sum::<f64>() / 1000.0;
        let l4_pills_html: String = l4_rows
            .iter()
            .map(|r| {
                format!(
                    "<a class=\"tribal-stat-pill mono\" href=\"{}#blueprint\"><strong>{}</strong> ${:.1}M saved ({}/{} · {})</a>",
                    esc(&r.href),
                    esc(&r.short_name),
                    r.l4_capex_saved_m,
                    r.l4_checks_passed,
                    r.l4_checks_total,
                    esc(&fmt_millions_people(r.l4_modeled_pop)),
                )
            })
            .collect();
        let _ = write!(
            html,
            r#"    <section class="card" id="national-l4-rollup" aria-label="National L4 Blueprint Rollup">
      <div class="card-head">
        <div>
          <h2 class="section-h2" style="margin:0">National L4 Engineering Blueprint Rollup ({l4_states_n} Jurisdictions · {l4_models_total} CortenForge Models)</h2>
          <p class="card-desc">Every graduated L4 jurisdiction pairs Goodhart-gated CortenForge physical/economic optimization (zero holdout leakage) with a sequenced 10-year statutory action plan. Click any jurisdiction pill to jump straight to its Blueprint.</p>
        </div>
      </div>
      <div class="kpi-grid" style="margin-bottom:0.85rem">
        <article class="kpi-card">
          <div class="kpi-label">Graduated L4 blueprints</div>
          <div class="kpi-big mono">{l4_states_n}</div>
          <div class="kpi-foot">{l4_models_total} verified CortenForge physical &amp; lifecycle cost models</div>
        </article>
        <article class="kpi-card">
          <div class="kpi-label">Goodhart Gate pass rate</div>
          <div class="kpi-big mono txt-pass">{l4_passed_total}/{l4_checks_total}</div>
          <div class="kpi-foot">Unseen drought, PFAS surge, wildfire, lead &amp; inflation holdouts certified</div>
        </article>
        <article class="kpi-card">
          <div class="kpi-label">Residents modeled at L4</div>
          <div class="kpi-big mono">{}</div>
          <div class="kpi-foot">Directly served by modeled regional supply, PFAS &amp; LSLR backbones</div>
        </article>
        <article class="kpi-card">
          <div class="kpi-label">Modeled capex avoided</div>
          <div class="kpi-big mono txt-pass">${l4_saved_bn:.2}B</div>
          <div class="kpi-foot">Verified regional savings vs. siloed standalone patchwork baselines</div>
        </article>
      </div>
      <div class="small muted" style="margin-bottom:0.4rem"><strong>Graduated L4 states ranked by avoided capital (click any pill to open its 10-year Blueprint):</strong></div>
      <div class="tribal-spotlight-stats">{l4_pills_html}</div>
    </section>
"#,
            esc(&fmt_millions_people(l4_pop_total)),
        );
    }
    html.push_str(&render_national_comparison_and_funding_tool(
        all_rows, rows, &triage,
    ));
    if total_hubs > 0 {
        let mut by_headroom: Vec<&StateDirectoryRow> = all_rows
            .iter()
            .filter(|r| r.regional_headroom_mgd > 0.0)
            .collect();
        by_headroom.sort_by(|a, b| {
            b.regional_headroom_mgd
                .partial_cmp(&a.regional_headroom_mgd)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.name.cmp(&b.name))
        });
        let top_hubs_html: String = by_headroom
            .iter()
            .take(6)
            .map(|r| {
                format!(
                    "<a class=\"tribal-stat-pill mono\" href=\"{}\"><strong>{}</strong> +{} MGD ({} hubs · {} corridors)</a>",
                    esc(&r.href),
                    esc(&r.short_name),
                    esc(&number(r.regional_headroom_mgd.round())),
                    r.regional_hubs_count,
                    r.regional_corridors_count,
                )
            })
            .collect();
        let _ = write!(
            html,
            r#"    <section class="card" id="national-regional-snapshot" aria-label="National Regionalization Snapshot">
      <div class="card-head">
        <div>
          <h2 class="section-h2" style="margin:0">National Regionalization &amp; Consolidation Backbone (L3.5 &mdash; {total_regional_j}/{total_j_all} Jurisdictions)</h2>
          <p class="card-desc">Every tracked state, territory, and Tribal overlay now maps core regional supply hubs and real standalone-vs.-regional engineering corridors—bridging L3 city tap checks to Goodhart-gated L4 CortenForge models.</p>
        </div>
      </div>
      <div class="kpi-grid" style="margin-bottom:0.85rem">
        <article class="kpi-card">
          <div class="kpi-label">Core regional hubs</div>
          <div class="kpi-big mono">{total_hubs}</div>
          <div class="kpi-foot">Across {total_regional_j}/{total_j_all} jurisdictions · serving {}+ wholesale &amp; retail communities</div>
        </article>
        <article class="kpi-card">
          <div class="kpi-label">Combined firm headroom</div>
          <div class="kpi-big mono txt-pass">+{} MGD</div>
          <div class="kpi-foot">Spare average-day capacity across major surface, Great Lakes &amp; regional aquifer hubs</div>
        </article>
        <article class="kpi-card">
          <div class="kpi-label">L4 modeling corridors</div>
          <div class="kpi-big mono">{total_corridors}</div>
          <div class="kpi-foot">Verified standalone-vs.-regional case studies ready for CortenForge physical models</div>
        </article>
        <article class="kpi-card">
          <div class="kpi-label">Tracked capital anchors</div>
          <div class="kpi-big mono">${total_proj_low_bn:.0}B&ndash;${total_proj_high_bn:.0}B</div>
          <div class="kpi-foot">{total_projects} verified real-world treatment, pipeline &amp; lead-line replacement projects</div>
        </article>
      </div>
      <div class="small muted" style="margin-bottom:0.4rem"><strong>Largest spare-capacity regional hubs (click any jurisdiction to inspect its L3.5 hub table &amp; corridors):</strong></div>
      <div class="tribal-spotlight-stats">{top_hubs_html}</div>
    </section>
"#,
            esc(&number(total_hub_comm as f64)),
            esc(&number(total_headroom_mgd.round())),
        );
    }
    if total_counties > 0 {
        let _ = write!(
            html,
            r##"    </div>

    <div class="hub-panel" id="hub-panel-counties" data-hub-panel="counties" hidden>
    <section class="card nc-card" id="national-county-search" data-counties-index="counties_index.json" data-zips-index="zips_index.json" aria-label="National All-County Search and Comparator">
      <div class="card-head">
        <div>
          <h2 class="section-h2" style="margin:0">Search &amp; Compare Any U.S. ZIP, County, Parish &amp; Tribal Region ({} Counties + 10 Tribal Regions · {} Active CWS)</h2>
          <p class="card-desc">100% of U.S. jurisdictions (50 states, D.C., Puerto Rico &amp; Indian Country) — compiled directly from EPA ECHO/SDWIS (<code>2026Q3</code>), EPA UCMR 5 (<code>July 2026</code>), USGS 2015 private-well &amp; domestic water use, Census 2024 MHI/DAC, and U.S. Census 2020 ZCTAs (34,877 ZIPs). Search any <strong>5-digit ZIP</strong> (e.g. <code>55101</code>, <code>86515</code>, <code>77002</code>), county, Tribal region, or violation cause, or compare any 2&ndash;4 counties side-by-side.</p>
        </div>
        <div class="filter-group no-print" role="tablist" aria-label="County explorer mode">
          <button type="button" class="chip active" role="tab" aria-selected="true" data-ncs-tab="search">Search &amp; Filter</button>
          <button type="button" class="chip" role="tab" aria-selected="false" data-ncs-tab="compare">Compare 2&ndash;4 Counties</button>
        </div>
      </div>

      <div id="ncs-panel-search" data-ncs-panel="search">
      <div class="toolbar">
        <div class="filter-group" role="group" aria-label="Filter all U.S. counties">
          <button type="button" class="chip active" data-ncs-filter="all">All <span class="mono">{}</span></button>
          <button type="button" class="chip" data-ncs-filter="pfas">PFAS Over Limit</button>
          <button type="button" class="chip" data-ncs-filter="lead5">Lead &gt; 5 ppb</button>
          <button type="button" class="chip" data-ncs-filter="vio">Health Violations</button>
          <button type="button" class="chip" data-ncs-filter="enf">Formal Enforcement</button>
          <button type="button" class="chip" data-ncs-filter="dac">Low-Income (DAC)</button>
          <button type="button" class="chip chip-more" data-toggle-more="ncs-more-filters">+ More filters</button>
          <span class="more-filters" id="ncs-more-filters" hidden>
            <button type="button" class="chip" data-ncs-filter="open">Open / Unresolved</button>
            <button type="button" class="chip" data-ncs-filter="t1">Tier-1 Acute</button>
            <button type="button" class="chip" data-ncs-filter="lsl">Lead Pipe Notices</button>
            <button type="button" class="chip" data-ncs-filter="li10">Lithium &ge; 10 ppb</button>
            <button type="button" class="chip" data-ncs-filter="sigdef">Inspector Defects</button>
            <button type="button" class="chip" data-ncs-filter="untreated">Untreated GW</button>
            <button type="button" class="chip" data-ncs-filter="wells30">Private Wells &ge; 30%</button>
            <button type="button" class="chip" data-ncs-filter="frag">15+ Small Utilities</button>
            <button type="button" class="chip" data-ncs-filter="tribal">Tribal Regions</button>
          </span>
        </div>
        <div class="toolbar-right">
          <select id="ncs-sort-select" class="state-select sort-select" aria-label="Sort all U.S. counties">
            <option value="risk">Sort: Priority Risk</option>
            <option value="enf">Sort: Formal Enforcement</option>
            <option value="open">Sort: Open Violations</option>
            <option value="pfas">Sort: Peak PFAS</option>
            <option value="lithium">Sort: Peak Lithium</option>
            <option value="lead">Sort: Peak Lead</option>
            <option value="lsl">Sort: Lead Pipe Notices</option>
            <option value="mhi">Sort: Lowest Income (MHI)</option>
            <option value="vio">Sort: 3-Yr Health Violations</option>
            <option value="sigdef">Sort: Inspector Defects</option>
            <option value="wells">Sort: Private Wells</option>
            <option value="home">Sort: Home Water Use (L/d)</option>
            <option value="small">Sort: Small Utilities</option>
            <option value="pop">Sort: Population</option>
          </select>
          <input type="search" id="ncs-search" class="search-input" placeholder="Type 5-digit ZIP (55101), county, Tribal region, or Arsenic..." aria-label="Search by ZIP, county, Tribal region, or contaminant">
          <button type="button" class="chip no-print" id="ncs-export-csv">Export Filtered CSV</button>
        </div>
      </div>
      <div class="small muted" id="ncs-status" style="margin-bottom:0.5rem">Loading {}-county + Tribal index&hellip;</div>
      <div class="table-wrap">
        <table class="data-table" id="ncs-table">
          <thead>
            <tr>
              <th>County / Parish / Tribal Region</th>
              <th class="num">Pop &amp; Private Wells</th>
              <th class="num">Home Use</th>
              <th class="num">Active CWS</th>
              <th class="num">3-Yr Safety &amp; Causes <span class="info-tip" tabindex="0" data-tip="Health-based EPA Safe Drinking Water Act violations, open violations, formal orders, and urgent Tier-1 acute notices.">?</span></th>
              <th class="num">Lead 90th <span class="info-tip" tabindex="0" data-tip="Peak utility 90th-percentile tap lead (ppb). U.S. Action Level: 15 ppb (10 ppb in 2027); Netherlands bar: 5 ppb.">?</span></th>
              <th class="num">PFAS &amp; Lithium <span class="info-tip" tabindex="0" data-tip="Peak UCMR 5 forever chemicals (ppt; EPA limit 4 ppt PFOA/PFOS, Denmark 2 ppt) and Lithium (ppb; EPA health reference 10 ppb).">?</span></th>
              <th>Explore</th>
            </tr>
          </thead>
          <tbody id="ncs-tbody"></tbody>
        </table>
      </div>
      <div class="nc-more-wrap">
        <button type="button" class="chip" id="ncs-more" hidden>Show more counties</button>
      </div>
      </div>

      <div id="ncs-panel-compare" data-ncs-panel="compare" hidden>
        <div class="sb-presets-wrap" style="margin-bottom:0.8rem">
          <div class="small muted" style="margin-bottom:0.35rem;font-weight:600">One-click county &amp; Tribal region matchups (or click <strong>+ Compare</strong> on any search row):</div>
          <div class="filter-group" id="ncs-cmp-presets">
            <button type="button" class="chip active" data-ncs-matchup="27123,27163,27037,27053">Twin Cities Metro (Ramsey &middot; Washington &middot; Dakota &middot; Hennepin)</button>
            <button type="button" class="chip" data-ncs-matchup="54039,72127,99009,28049">Acute Crisis Tier (Kanawha WV &middot; San Juan PR &middot; SW Tribes &middot; Hinds MS)</button>
            <button type="button" class="chip" data-ncs-matchup="27163,04013,06059,10003">PFAS &amp; Lithium Hotspots (Washington MN &middot; Maricopa AZ &middot; Orange CA &middot; New Castle DE)</button>
            <button type="button" class="chip" data-ncs-matchup="06029,06107,53077,27109">Private-Well &amp; Ag Belt (Kern CA &middot; Tulare CA &middot; Yakima WA &middot; Olmsted MN)</button>
          </div>
        </div>
        <div class="nt-cmp-selectors ncs-cmp-selectors no-print">
          <label class="nt-sel-wrap"><span class="small muted">County / Region A</span><input type="search" id="ncs-cmp-0" class="state-select ncs-cmp-input" list="ncs-cmp-datalist" placeholder="Type county, state or FIPS..."></label>
          <label class="nt-sel-wrap"><span class="small muted">County / Region B</span><input type="search" id="ncs-cmp-1" class="state-select ncs-cmp-input" list="ncs-cmp-datalist" placeholder="Type county, state or FIPS..."></label>
          <label class="nt-sel-wrap"><span class="small muted">County / Region C (optional)</span><input type="search" id="ncs-cmp-2" class="state-select ncs-cmp-input" list="ncs-cmp-datalist" placeholder="Leave blank for 2-way..."></label>
          <label class="nt-sel-wrap"><span class="small muted">County / Region D (optional)</span><input type="search" id="ncs-cmp-3" class="state-select ncs-cmp-input" list="ncs-cmp-datalist" placeholder="Leave blank for 3-way..."></label>
        </div>
        <datalist id="ncs-cmp-datalist"></datalist>
        <div class="toolbar no-print" style="margin-top:0.75rem">
          <div class="small muted" id="ncs-cmp-status">Compare any 2&ndash;4 U.S. counties or Tribal regions side-by-side across 16 primary federal metrics.</div>
          <div class="toolbar-right">
            <button type="button" class="chip" id="ncs-cmp-copy-link">Copy Share Link</button>
            <button type="button" class="chip" id="ncs-cmp-export-csv">Export Comparison CSV</button>
            <button type="button" class="chip" id="ncs-cmp-print" data-print-brief>Print / Save Comparison (PDF)</button>
          </div>
        </div>
        <div class="table-wrap" style="margin-top:0.5rem">
          <table class="data-table nt-cmp-table" id="ncs-cmp-table">
            <thead id="ncs-cmp-thead"></thead>
            <tbody id="ncs-cmp-tbody"></tbody>
          </table>
        </div>
      </div>
    </section>
"##,
            esc(&number(total_counties as f64)),
            esc(&number(total_active_cws as f64)),
            esc(&number(total_counties as f64)),
            esc(&number(total_counties as f64)),
        );
    } else {
        html.push_str("    </div>\n    <div class=\"hub-panel\" id=\"hub-panel-counties\" data-hub-panel=\"counties\" hidden>\n");
    }
    html.push_str("    </div>\n\n    <div class=\"hub-panel\" id=\"hub-panel-cities\" data-hub-panel=\"cities\" hidden>\n");
    html.push_str(&render_national_cities_section(cities));
    let l4_saved_all_bn: f64 = all_rows.iter().map(|r| r.l4_capex_saved_m).sum::<f64>() / 1000.0;
    let l4_models_all: usize = all_rows.iter().map(|r| r.l4_models_count).sum();
    let nat_memo = format!(
        "Subject: American Water — Open 53-Jurisdiction, All-County & Live WASM Drinking Water Platform (EPA 2026Q3)\n\nHello,\n\nAmerican Water is an open, zero-drift drinking-water engineering scorecard and federal funding simulator covering all 50 U.S. states, D.C., Puerto Rico, and a non-double-counted Tribal Nations Federal Overlay (53/53 jurisdictions at L4 Blueprint depth):\n\n- National baseline: ${}B in 20-year EPA capital need (7th DWINSA + 2022 CWNS), {} residents on systems above 2024 EPA PFAS MCLs (UCMR 5 July 2026), {} residents affected by 3-yr SDWIS health violations, and {} unregulated private-well residents (USGS 2015).\n- Complete county & utility granularity: {} U.S. counties/municipios + 10 Tribal primacy regions, 34,877 ZIP codes, and {} active community water systems (99.996% of U.S. CWS) with open violations, formal EPA/state enforcement orders, Tier-1 acute 24-hr notices, EPA LSL notices, interconnects, sanitary survey deficiencies, UCMR 5 Lithium & short-chain PFAS, and 2024 Census MHI/DAC flags.\n- Verified engineering savings: {} Goodhart-gated CortenForge physical & lifecycle models proving ${:.2}B in modeled regionalization savings—all running live in any browser via Rust->WebAssembly (<1 ms, zero host imports) with one-click CSV export, Print-to-PDF briefings, and shareable deep links.\n\nExplore live:\n- National Hub & 53-Jurisdiction Funding Allocator: https://youngmoolahbaby.github.io/american-water/\n- Minnesota Flagship L4 Blueprint & Live WASM: https://youngmoolahbaby.github.io/american-water/minnesota/index.html#blueprint\n- Compare Twin Cities Metro Counties: https://youngmoolahbaby.github.io/american-water/#compare-counties=27123,27163,27037,27053\n\nHappy to share custom county/state CSV extracts or walk through any corridor or SRF allocation scenario.",
        number(total_need_bn.round()),
        fmt_millions_people(total_pfas_pop),
        fmt_millions_people(total_hb_pop),
        fmt_millions_people(total_wells.round() as u64),
        number(total_counties as f64),
        number(total_active_cws as f64),
        l4_models_all,
        l4_saved_all_bn,
    );
    let _ = write!(
        html,
        r##"    <section class="card outreach-card" id="national-outreach-card" aria-label="National Outreach and Media Briefing">
      <div class="card-head">
        <div>
          <h2 class="section-h2" style="margin:0">National Outreach &amp; Media Briefing (ASDWA, EPA, Congress &amp; Press)</h2>
          <p class="card-desc">Zero-hype, primary-sourced executive memo generated directly from all 53 validated jurisdiction packs—ready to paste into an email to state drinking-water directors, congressional water staff, or reporters.</p>
        </div>
        <div class="filter-group no-print">
          <button type="button" class="chip" id="nat-copy-brief" data-copy-target="nat-outreach-memo">Copy National Briefing</button>
        </div>
      </div>
      <div class="small muted" style="margin:0.35rem 0 0.55rem"><strong>Primary recipients:</strong> ASDWA (Association of State Drinking Water Administrators) &middot; EPA Office of Ground Water &amp; Drinking Water / Regional Administrators &middot; State SRF / PFA Directors &middot; Congressional Water Infrastructure Staff &middot; Environmental &amp; Local Press</div>
      <pre class="outreach-memo" id="nat-outreach-memo">{}</pre>
    </section>
"##,
        esc(&nat_memo),
    );
    html.push_str(&render_public_data_blind_spots(
        all_rows,
        cities,
        total_wells,
    ));
    html.push_str("    </div>\n");
    html.push_str(
        r#"  </main>

  <footer class="site-footer">
    <div class="container footer-inner">
      <div>Generated directly from validated per-state TOML packs (<code>data/</code> + <code>states/*/data/</code>) via <code>cargo run -- site</code>.</div>
      <div class="muted">Priority Triage uses uniform primary federal datasets across all 50 states, D.C., and Puerto Rico: U.S. Census Vintage 2025, EPA ECHO/SDWIS (2026), EPA UCMR 5 (July 2026), EPA 7th DWINSA + Sept 2025 Service Line Projections, EPA 2022 CWNS, and USGS 2015.</div>
    </div>
  </footer>
</body>
</html>
"#,
    );
    html
}

/// Lightweight redirect from legacy `site/states.html` bookmarks to root `index.html`.
pub fn build_states_redirect_html() -> String {
    r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <title>American Water — Redirecting</title>
  <meta http-equiv="refresh" content="0; url=index.html">
  <link rel="canonical" href="index.html">
</head>
<body>
  <p>American Water&rsquo;s national hub (50 states, D.C. &amp; Puerto Rico) now lives at <a href="index.html">index.html</a>.</p>
</body>
</html>
"#
    .to_string()
}
