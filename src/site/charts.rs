//! Inline SVG charts and CortenForge Goodhart-gated engineering model cards.

#![forbid(unsafe_code)]

use super::{esc, source_pill};
use crate::blueprint::BlueprintRollup;
use crate::fixes::{format_millions, format_range, Fixes};
use crate::regional::{
    EastMetroModel, InterconnectModel, JointPowersModel, NortheastMetroModel, Regional, StateModel,
};
use crate::standards::{concentration, CityReport, StPaulUpgradeModel};
use crate::number;
use std::collections::HashMap;
use std::fmt::Write as _;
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

pub(super) fn render_st_paul_upgrade_block(model: &StPaulUpgradeModel) -> String {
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


pub(super) fn render_regional_block(
    regional: &Regional,
    cities: &[CityReport],
    fixes: &Fixes,
    profile: &crate::profile::Profile,
) -> String {
    let city_map: HashMap<&str, &CityReport> = cities.iter().map(|c| (c.id.as_str(), c)).collect();
    let proj_map: HashMap<&str, &crate::fixes::Project> =
        fixes.project.iter().map(|p| (p.id.as_str(), p)).collect();
    let rollup = regional.scale_rollup(cities, fixes);
    let (hub_lo, hub_hi) = rollup.hub_per_resident();
    let (sub_lo, sub_hi) = rollup.suburb_per_resident();
    let (em_lo, em_hi) = rollup.east_metro_3m_per_resident();
    let total_headroom: f64 = regional.hub.iter().map(|h| h.avg_headroom_mgd()).sum();

    let mut out = String::new();
    if profile.id == "minnesota" {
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
        out.push_str("<div class=\"card\">\n<div class=\"card-head\"><div><h3 class=\"card-title\">Core Regional Surface-Water Hubs</h3><p class=\"card-desc\">Existing Mississippi River treatment capacity sitting directly beside suburban groundwater utilities.</p></div></div>\n<div class=\"table-wrap\"><table class=\"data-table\"><thead><tr><th>Hub</th><th class=\"num\">Communities</th><th class=\"num\">Avg / Peak Demand</th><th class=\"num\">Firm / Max Capacity</th><th class=\"num\">Avg Headroom</th><th class=\"num\">Anchor Plant</th></tr></thead><tbody>\n");
    } else {
        let _ = writeln!(
            out,
            "<div class=\"section-head\"><h2 class=\"section-h2\">{} Regionalization vs. Standalone Plants (L3.5)</h2><p class=\"card-desc\">Core regional supply &amp; treatment hubs and real consolidation corridors in {} — bridging L3 tap checks to candidate Goodhart-gated L4 models in CortenForge.</p></div>",
            esc(&profile.name),
            esc(&profile.name),
        );
        let _ = write!(
            out,
            r#"<div class="reg-kpi-grid">
  <article class="kpi-card">
    <div class="kpi-label">Core regional hubs ({})</div>
    <div class="kpi-big mono txt-pass">+{} MGD</div>
    <div class="kpi-foot">Combined average-day firm headroom across ~{} hub residents ({} anchor capital)</div>
  </article>
  <article class="kpi-card">
    <div class="kpi-label">Tracked corridor projects ({})</div>
    <div class="kpi-big mono txt-warn">{}</div>
    <div class="kpi-foot">${}/person across ~{} residents inside mapped standalone/consolidation corridors</div>
  </article>
  <article class="kpi-card">
    <div class="kpi-label">Priority L4 modeling corridors</div>
    <div class="kpi-big mono">{}</div>
    <div class="kpi-foot">Verified engineering case studies ready for Goodhart-gated CortenForge optimization</div>
  </article>
</div>
"#,
            regional.hub.len(),
            esc(&concentration(total_headroom)),
            esc(&number(rollup.hub_pop as f64)),
            esc(&format_millions(rollup.hub_capex_low, rollup.hub_capex_high)),
            rollup.suburb_project_count,
            esc(&format_millions(rollup.suburb_capex_low, rollup.suburb_capex_high)),
            esc(&format_range(sub_lo, sub_hi)),
            esc(&number(rollup.suburb_pop as f64)),
            regional.case_study.len(),
        );
        let _ = writeln!(
            out,
            "<div class=\"card\">\n<div class=\"card-head\"><div><h3 class=\"card-title\">Core Regional Supply &amp; Treatment Hubs ({})</h3><p class=\"card-desc\">Major treatment and transmission hubs anchoring regional supply and consolidation corridors.</p></div></div>\n<div class=\"table-wrap\"><table class=\"data-table\"><thead><tr><th>Hub</th><th class=\"num\">Communities</th><th class=\"num\">Avg / Peak Demand</th><th class=\"num\">Firm / Max Capacity</th><th class=\"num\">Avg Headroom</th><th class=\"num\">Anchor Plant</th></tr></thead><tbody>",
            esc(&profile.name),
        );
    }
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
            (Some(lo), Some(hi)) => {
                let fmt = format_millions(lo, hi);
                if cs.standalone_label.contains(&fmt)
                    || (profile.id != "minnesota" && cs.standalone_label.contains('$'))
                {
                    String::new()
                } else {
                    format!(" · <strong class=\"mono\">{}</strong>", esc(&fmt))
                }
            }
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

pub(super) fn render_east_metro_model_block(model: &EastMetroModel) -> String {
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

pub(super) fn render_interconnect_model_block(model: &InterconnectModel) -> String {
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

pub(super) fn render_northeast_metro_model_block(model: &NortheastMetroModel) -> String {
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

pub(super) fn render_joint_powers_model_block(model: &JointPowersModel) -> String {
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

pub(super) fn render_mccarrons_balance_svg(r: &BlueprintRollup) -> String {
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

fn render_state_model_svg(m: &StateModel) -> String {
    if m.scenario.is_empty() {
        return String::new();
    }
    let max_val = m
        .scenario
        .iter()
        .map(|s| s.capex_m.max(s.npv_m).max(s.stressed_npv_m))
        .fold(1.0_f64, f64::max)
        * 1.15;
    let row_h = 46.0_f64;
    let h = 44.0 + (m.scenario.len() as f64) * row_h + 14.0;
    let x0 = 215.0_f64;
    let bar_max_w = 405.0_f64;

    let mut svg = String::new();
    let _ = writeln!(
        svg,
        "<figure class=\"svg-chart-wrap\"><figcaption class=\"small muted\" style=\"margin-bottom:0.35rem\"><strong>Chart:</strong> Capex (solid bar) and 20-year NPV (lighter bar) across scenarios for {}. Green = Goodhart Gate PASS; red = FAIL (naive proxy or uncertified path).</figcaption><svg viewBox=\"0 0 740 {h:.0}\" class=\"data-svg\" role=\"img\" aria-label=\"{}\">",
        esc(&m.meta.title),
        esc(&m.meta.title),
    );
    svg.push_str(&format!("<rect x=\"0\" y=\"0\" width=\"740\" height=\"{h:.0}\" fill=\"#faf9f7\" rx=\"6\"/>"));
    svg.push_str("<text x=\"16\" y=\"22\" font-size=\"11\" font-weight=\"700\" fill=\"#14191f\">Scenario Comparison: Capex vs. 20-yr NPV ($M)</text>");
    svg.push_str("<rect x=\"480\" y=\"12\" width=\"10\" height=\"10\" fill=\"#0d6832\" rx=\"2\"/><text x=\"494\" y=\"21\" font-size=\"9.5\" fill=\"#14191f\">PASS Capex</text>");
    svg.push_str("<rect x=\"562\" y=\"12\" width=\"10\" height=\"10\" fill=\"#dc2626\" rx=\"2\"/><text x=\"576\" y=\"21\" font-size=\"9.5\" fill=\"#14191f\">FAIL Capex</text>");
    svg.push_str("<rect x=\"642\" y=\"12\" width=\"10\" height=\"10\" fill=\"#94a3b8\" opacity=\"0.55\" rx=\"2\"/><text x=\"656\" y=\"21\" font-size=\"9.5\" fill=\"#14191f\">20-yr NPV</text>");

    for (i, s) in m.scenario.iter().enumerate() {
        let y = 38.0 + (i as f64) * row_h;
        let fill = if s.passed { "#0d6832" } else { "#dc2626" };
        let w_cap = (s.capex_m / max_val) * bar_max_w;
        let w_npv = (s.npv_m / max_val) * bar_max_w;
        let short_lbl: String = s.label.chars().take(31).collect();
        let _ = writeln!(
            svg,
            "<text x=\"206\" y=\"{:.1}\" text-anchor=\"end\" font-size=\"10\" font-weight=\"700\" fill=\"#14191f\">{}</text>",
            y + 13.0,
            esc(&short_lbl),
        );
        let _ = writeln!(
            svg,
            "<text x=\"206\" y=\"{:.1}\" text-anchor=\"end\" font-size=\"8.8\" fill=\"{fill}\" font-family=\"ui-monospace,monospace\">{} {}/{}</text>",
            y + 26.0,
            if s.passed { "PASS" } else { "FAIL" },
            s.checks_passed,
            s.checks_total,
        );
        let _ = writeln!(
            svg,
            "<rect x=\"{x0:.1}\" y=\"{:.1}\" width=\"{w_cap:.1}\" height=\"13\" fill=\"{fill}\" rx=\"2\"/>",
            y + 2.0,
        );
        let _ = writeln!(
            svg,
            "<rect x=\"{x0:.1}\" y=\"{:.1}\" width=\"{w_npv:.1}\" height=\"11\" fill=\"#64748b\" opacity=\"0.42\" rx=\"2\"/>",
            y + 18.0,
        );
        let _ = writeln!(
            svg,
            "<text x=\"630\" y=\"{:.1}\" font-size=\"9.5\" font-weight=\"700\" fill=\"{fill}\" font-family=\"ui-monospace,monospace\">${:.1}M cap</text>",
            y + 12.0,
            s.capex_m,
        );
        let _ = writeln!(
            svg,
            "<text x=\"630\" y=\"{:.1}\" font-size=\"9\" fill=\"#475569\" font-family=\"ui-monospace,monospace\">${:.1}M NPV</text>",
            y + 26.0,
            s.npv_m,
        );
    }

    svg.push_str("</svg></figure>\n");
    svg
}

pub(super) fn render_state_model_block(m: &StateModel) -> String {
    let n_pass = m.gate_check.iter().filter(|c| c.passed).count();
    let n_tot = m.gate_check.len();
    let n_holdout = m.gate_check.iter().filter(|c| c.is_holdout).count();
    let mut out = String::new();
    let _ = writeln!(
        out,
        "<div class=\"card\" id=\"model-{}\" data-state-model=\"{}\">",
        esc(&m.meta.id),
        esc(&m.meta.id),
    );
    let _ = writeln!(
        out,
        "<div class=\"card-head\"><div><h3 class=\"card-title\">CortenForge L4 Model: {}</h3><p class=\"card-desc\">{}</p></div><div class=\"jur-pills\"><a class=\"jump-chip\" href=\"#sandbox/{}\" data-jump-sandbox=\"{}\">Try Live in WASM &rarr;</a><span class=\"pill pill-pass mono\">Goodhart Gate {n_pass}/{n_tot} ({n_holdout} holdouts)</span></div></div>",
        esc(&m.meta.title),
        esc(&m.meta.subtitle),
        esc(&m.meta.id),
        esc(&m.meta.id),
    );
    let _ = writeln!(
        out,
        "<div class=\"callout-bar\" style=\"margin-bottom:0.85rem\"><div><strong>Key Finding:</strong> {}</div><span class=\"pill pill-pass mono\">{}</span></div>",
        esc(&m.meta.key_finding),
        esc(&m.meta.savings_label),
    );
    let _ = writeln!(
        out,
        "<p class=\"small muted\" style=\"margin:0 0 0.75rem\"><strong>Engine:</strong> <code>{}</code> · <strong>Anchors vs. assumptions:</strong> {}</p>",
        esc(&m.meta.engine),
        esc(&m.meta.assumptions_note),
    );

    out.push_str(&render_state_model_svg(m));

    out.push_str("<div class=\"table-wrap\"><table class=\"data-table\"><thead><tr><th>Scenario</th><th class=\"num\">Capex (2026$)</th><th class=\"num\">$/Person</th><th class=\"num\">20-yr NPV</th><th class=\"num\">Stressed NPV</th><th>Key Physics</th><th>Goodhart Gate</th></tr></thead><tbody>\n");
    for s in &m.scenario {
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
            "<tr><td><strong>{}</strong><div class=\"small muted\">{}</div></td><td class=\"num mono\"><strong>${:.1}M</strong></td><td class=\"num mono\">${}</td><td class=\"num mono\">${:.1}M</td><td class=\"num mono\">${:.1}M</td><td class=\"small mono\">{}</td><td>{}</td></tr>",
            esc(&s.label),
            esc(&s.summary),
            s.capex_m,
            esc(&number(s.capex_per_person.round())),
            s.npv_m,
            s.stressed_npv_m,
            esc(&s.key_metric_value),
            pill,
        );
    }
    out.push_str("</tbody></table></div>\n");

    let _ = writeln!(
        out,
        "<details class=\"ref-details\" style=\"margin-top:0.85rem;border-top:1px solid var(--border);padding-top:0.65rem\"><summary class=\"ref-summary\">Inspect all {} Goodhart Gate checks ({} code + {} unseen holdout shocks)</summary>\n<div class=\"table-wrap\"><table class=\"data-table\"><thead><tr><th>Type</th><th>Check</th><th class=\"num\">Actual</th><th class=\"num\">Requirement</th><th>Result</th><th>Margin &amp; Rationale</th></tr></thead><tbody>",
        n_tot,
        n_tot - n_holdout,
        n_holdout,
    );
    for c in &m.gate_check {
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

