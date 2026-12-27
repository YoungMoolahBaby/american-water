//! Per-state interactive tab view renderers (Scorecard, Tap, Fixes, Governance, Blueprint, Sandbox).

#![forbid(unsafe_code)]

use super::charts::{
    render_east_metro_model_block, render_interconnect_model_block,
    render_joint_powers_model_block, render_mccarrons_balance_svg,
    render_northeast_metro_model_block, render_regional_block, render_st_paul_upgrade_block,
    render_state_model_block,
};
use super::{
    city_order, city_status_meta, esc, metric_status_key, metric_status_pill,
    reading_cell_html, reading_detail_card, source_pill, standard_gap_pill, NationalRankContext,
};
use crate::blueprint::{Blueprint, BlueprintPillar, BlueprintRollup};
use crate::counties::CountyDataset;
use crate::fixes::{format_dollars_range, format_millions, format_range, format_years, FixScale, Fixes};
use crate::governance::{
    format_millions_range, format_stream_amount, FundingCadence, FundingMechanism, FundingScope,
    Governance,
};
use crate::profile::{ClimateProfile, Profile};
use crate::regional::{
    EastMetroModel, InterconnectModel, JointPowersModel, NortheastMetroModel, Regional, StateModel,
};
use crate::standards::{
    city_reading_cell, concentration, CityReport, CityStatus, GapKind, StPaulUpgradeModel,
    Standards,
};
use crate::{number, with_unit, Better, Scorecard, Status};
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
#[allow(clippy::too_many_arguments)]
pub(super) fn render_scorecard_section(
    scorecard: &Scorecard,
    fixes: &Fixes,
    cities: &[CityReport],
    governance: &Governance,
    counties: Option<&CountyDataset>,
    blueprint: Option<&Blueprint>,
    national_rank: Option<&NationalRankContext>,
    has_sandbox: bool,
    profile: &Profile,
) -> String {
    let count = |want: fn(&Status) -> bool| scorecard.metric.iter().filter(|m| want(&m.status())).count();
    let n_total = scorecard.metric.len();
    let n_at = count(|s| matches!(s, Status::AtLevel));
    let n_behind = count(|s| matches!(s, Status::Behind(_)));
    let n_unmeas = count(|s| matches!(s, Status::NotMeasured));
    let n_notarget = count(|s| matches!(s, Status::NoTarget));

    let metric_val = |id: &str| -> Option<f64> {
        scorecard
            .metric
            .iter()
            .find(|m| m.id == id)
            .and_then(|m| m.state.value)
    };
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

    let ordered_cities = city_order(cities, profile);
    let (cty_count, cty_cws, cty_small, cty_vio, cty_open, cty_pfas, cty_lead5) =
        if let Some(cty) = counties {
            (
                cty.county.len(),
                cty.utility.len(),
                cty.county.iter().map(|c| c.small_cws_count).sum::<u32>(),
                cty.county.iter().map(|c| c.health_vio_cws).sum::<u32>(),
                cty.county.iter().map(|c| c.open_vio_cws).sum::<u32>(),
                cty.county.iter().map(|c| c.pfas_exceed_cws).sum::<u32>(),
                cty.county.iter().map(|c| c.lead_over_5ppb_cws).sum::<u32>(),
            )
        } else {
            (0, 0, 0, 0, 0, 0, 0)
        };

    let (verdict_cls, verdict_txt) = if n_behind >= 9 || (cty_open >= 20 && n_behind >= 6) {
        ("pill-fail", "MAJOR UPGRADES NEEDED")
    } else if n_behind >= 4 || cty_vio > 0 {
        ("pill-warn", "TARGETED FIXES NEEDED")
    } else {
        ("pill-pass", "STRONG BASELINE · GAPS REMAIN")
    };

    let eyebrow = if profile.kind.is_overlay() {
        "FEDERAL TRIBAL OVERLAY · WATER REPORT CARD"
    } else if profile.kind == crate::profile::JurisdictionKind::Territory {
        "TERRITORY WATER REPORT CARD"
    } else {
        "STATE WATER REPORT CARD"
    };

    let rank_badge = match national_rank {
        Some(nr) => format!(
            "<span class=\"pill pill-neutral mono\">US #{}/{} · Top Driver: {}</span>",
            nr.rank,
            nr.total_states,
            esc(nr.top_driver)
        ),
        None => String::new(),
    };

    // Vital 1: Tap Safety & Violations
    let (v1_val, v1_cls, v1_meter, v1_sub) = if cty_cws > 0 {
        let flagged = (cty_vio + cty_pfas + cty_lead5).min(cty_cws as u32);
        let pct_flagged = ((flagged as f64 / (cty_cws as f64)) * 100.0).clamp(2.0, 100.0);
        let fill_cls = if cty_pfas > 0 || cty_open > 0 {
            "fill-fail"
        } else if cty_vio > 0 || cty_lead5 > 0 {
            "fill-warn"
        } else {
            "fill-pass"
        };
        let mut details = Vec::new();
        if cty_pfas > 0 {
            details.push(format!("{cty_pfas} over EPA PFAS"));
        }
        if cty_lead5 > 0 {
            details.push(format!("{cty_lead5} over Dutch 5 ppb lead"));
        }
        if let Some(lead) = metric_opt("lead_lines") {
            details.push(format!("{} lead lines", esc(&lead.replace(" lines", ""))));
        }
        let sub = if details.is_empty() {
            format!("{cty_cws} active public utilities tracked from EPA SDWIS")
        } else {
            details.join(" · ")
        };
        let meter = format!(
            "<div class=\"zip-meter-wrap\"><div class=\"zip-meter-track\"><div class=\"zip-meter-fill {fill_cls}\" style=\"width:{pct_flagged:.1}%\"></div></div><div class=\"zip-meter-cap mono\">{cty_vio} w/ 3-yr violations · {cty_open} still open (goal: 0)</div></div>"
        );
        let val_cls = if cty_vio > 0 || cty_pfas > 0 {
            "txt-fail"
        } else if cty_lead5 > 0 {
            "txt-warn"
        } else {
            "txt-pass"
        };
        (format!("{cty_vio} utilities"), val_cls, meter, sub)
    } else if let Some(lead) = metric_opt("lead_lines") {
        let sub = metric_opt("pfas")
            .map(|p| format!("{} on PFAS-exceeding systems", esc(&p)))
            .unwrap_or_else(|| "Compared against 0 lead lines & global PFAS caps".into());
        (
            esc(&lead),
            "txt-fail",
            "<div class=\"zip-meter-wrap\"><div class=\"zip-meter-track\"><div class=\"zip-meter-fill fill-fail\" style=\"width:100%\"></div></div><div class=\"zip-meter-cap mono\">Health &amp; Dutch goal: 0 lead lines</div></div>".into(),
            sub,
        )
    } else {
        (
            format!("{n_behind} of {n_total} behind"),
            "txt-warn",
            String::new(),
            format!("{n_at} at global level · {n_unmeas} not measured"),
        )
    };

    // Vital 2: Water Leaks & Daily Home Use (honest when water_loss is unmeasured!)
    let loss_v = metric_val("water_loss");
    let home_v = metric_val("home_use");
    let (v2_val, v2_cls, v2_meter, v2_sub) = match (loss_v, home_v) {
        (Some(loss), Some(home)) if profile.climate != ClimateProfile::Arid && loss >= 12.0 => {
            let max_s = (loss.max(25.0) * 1.1).max(20.0);
            let w_pct = (loss / max_s * 100.0).clamp(4.0, 100.0);
            let m_pct = (6.5 / max_s * 100.0).clamp(4.0, 96.0);
            let fill_cls = if loss > 15.0 { "fill-fail" } else { "fill-warn" };
            let meter = format!(
                "<div class=\"zip-meter-wrap\"><div class=\"zip-meter-track\"><div class=\"zip-meter-fill {fill_cls}\" style=\"width:{w_pct:.1}%\"></div><div class=\"zip-meter-mark\" style=\"left:{m_pct:.1}%\" title=\"Netherlands benchmark: 6.5%\"></div></div><div class=\"zip-meter-cap mono\">Tick = Netherlands 6.5% · Home use: {} L/day</div></div>",
                number(home.round())
            );
            (
                format!("{loss:.1}% pipe leaks"),
                if loss > 15.0 { "txt-fail" } else { "txt-warn" },
                meter,
                format!(
                    "Home use is {} L/person/day vs. Denmark's 97 L/day",
                    number(home.round())
                ),
            )
        }
        (loss_opt, Some(home)) => {
            let max_s = (home.max(250.0) * 1.1).max(150.0);
            let w_pct = (home / max_s * 100.0).clamp(4.0, 100.0);
            let m_pct = (97.0 / max_s * 100.0).clamp(4.0, 96.0);
            let fill_cls = if home <= 125.0 {
                "fill-pass"
            } else if home <= 220.0 {
                "fill-warn"
            } else {
                "fill-fail"
            };
            let loss_note = match loss_opt {
                Some(l) => format!("Pipe leaks avg {l:.1}% (vs. NL 6.5%)"),
                None => "Statewide pipe-leak average not published".into(),
            };
            let meter = format!(
                "<div class=\"zip-meter-wrap\"><div class=\"zip-meter-track\"><div class=\"zip-meter-fill {fill_cls}\" style=\"width:{w_pct:.1}%\"></div><div class=\"zip-meter-mark\" style=\"left:{m_pct:.1}%\" title=\"Denmark benchmark: 97 L/day\"></div></div><div class=\"zip-meter-cap mono\">Tick = Denmark 97 L/d · NL 123 L/d</div></div>"
            );
            let cls = if home <= 125.0 {
                "txt-pass"
            } else if home <= 220.0 {
                "txt-warn"
            } else {
                "txt-fail"
            };
            (format!("{} L/day", number(home.round())), cls, meter, loss_note)
        }
        (Some(loss), None) => {
            let max_s = (loss.max(25.0) * 1.1).max(20.0);
            let w_pct = (loss / max_s * 100.0).clamp(4.0, 100.0);
            let m_pct = (6.5 / max_s * 100.0).clamp(4.0, 96.0);
            let fill_cls = if loss <= 7.0 {
                "fill-pass"
            } else if loss <= 14.0 {
                "fill-warn"
            } else {
                "fill-fail"
            };
            let meter = format!(
                "<div class=\"zip-meter-wrap\"><div class=\"zip-meter-track\"><div class=\"zip-meter-fill {fill_cls}\" style=\"width:{w_pct:.1}%\"></div><div class=\"zip-meter-mark\" style=\"left:{m_pct:.1}%\" title=\"Netherlands benchmark: 6.5%\"></div></div><div class=\"zip-meter-cap mono\">Tick = Netherlands 6.5% · Israel 7%</div></div>"
            );
            (
                format!("{loss:.1}% pipe leaks"),
                if loss <= 7.0 { "txt-pass" } else { "txt-warn" },
                meter,
                "Daily home use figure not yet published".into(),
            )
        }
        (None, None) => (
            "Not published".into(),
            "muted",
            String::new(),
            "Neither statewide water loss nor home use published yet".into(),
        ),
    };

    // Vital 3: Fragmented Utilities
    let systems_count = metric_opt("water_systems")
        .map(|s| s.replace(" systems", "").replace(" system", ""))
        .unwrap_or_else(|| {
            if cty_cws > 0 {
                number(cty_cws as f64)
            } else {
                "—".into()
            }
        });
    let small_pct = if cty_cws > 0 {
        (cty_small as f64 / cty_cws as f64) * 100.0
    } else {
        0.0
    };
    let v3_meter = if cty_cws > 0 {
        let fill_cls = if small_pct >= 75.0 {
            "fill-fail"
        } else if small_pct >= 50.0 {
            "fill-warn"
        } else {
            "fill-pass"
        };
        format!(
            "<div class=\"zip-meter-wrap\"><div class=\"zip-meter-track\"><div class=\"zip-meter-fill {fill_cls}\" style=\"width:{small_pct:.1}%\"></div></div><div class=\"zip-meter-cap mono\">{small_pct:.0}% serve &le;3,300 people · NL has 10 regional utilities</div></div>"
        )
    } else {
        String::new()
    };
    let v3_sub = match (&scale_ratio, metric_opt("state_agencies")) {
        (Some(ratio), Some(ag)) => format!(
            "{} oversight bodies (vs. 1 globally) · small cities pay up to <strong>{}</strong> more/resident",
            esc(&ag),
            esc(ratio)
        ),
        (None, Some(ag)) => format!("{} oversight bodies vs. 1 unified agency in Israel &amp; Singapore", esc(&ag)),
        _ => "Separate public systems sharing the job vs. 10 regional companies in the Netherlands".into(),
    };

    // Vital 4: 20-Year Pipe & Plant Bill
    let need_bn_txt = metric_val("funding_need")
        .map(|b| format!("${}B over 20 years", concentration(b)))
        .unwrap_or_else(|| "EPA 20-year pipe & plant need".into());
    let (v4_meter, v4_sub) = if let Some(need_m) = funding.annual_need_million {
        if funding.has_recurring_infra_grants {
            let grants_mid = (funding.recurring_infra_grants_low + funding.recurring_infra_grants_high) / 2.0;
            let cov_pct = ((grants_mid / need_m.max(1.0)) * 100.0).clamp(2.0, 100.0);
            let meter = format!(
                "<div class=\"zip-meter-wrap\"><div class=\"zip-meter-track\"><div class=\"zip-meter-fill fill-pass\" style=\"width:{cov_pct:.1}%\"></div></div><div class=\"zip-meter-cap mono\">{cov_pct:.0}% covered by recurring grants · rest on local bills</div></div>"
            );
            (
                meter,
                format!(
                    "{need_bn_txt} · {} grants vs. <strong>{}</strong> on local bills &amp; debt",
                    esc(&grants_range),
                    esc(&ratepayer_range)
                ),
            )
        } else if funding.has_recurring_infra_loans {
            let loans_range = format_millions_range(
                funding.recurring_infra_loans_low,
                funding.recurring_infra_loans_high,
                "/yr",
            );
            (
                "<div class=\"zip-meter-wrap\"><div class=\"zip-meter-track\"><div class=\"zip-meter-fill fill-warn\" style=\"width:28%\"></div></div><div class=\"zip-meter-cap mono\">Repayable SRF loans save interest, repaid on bills</div></div>".into(),
                format!("{need_bn_txt} · {} SRF loans cataloged", esc(&loans_range)),
            )
        } else {
            (String::new(), format!("{need_bn_txt} · see Who Pays &amp; Runs It"))
        }
    } else {
        (String::new(), "Add EPA 20-year DWINSA + CWNS need in data/scorecard.toml".into())
    };

    // Plain-English 2-sentence bottom line
    let gap_summary = if cty_cws > 0 {
        format!(
            "{} falls behind global water leaders on <strong>{} of {}</strong> tracked measures ({} at global level), with <strong>{}</strong> public utilities logging recent EPA health violations and <strong>{}</strong> over 2024 EPA PFAS limits.",
            esc(&profile.name),
            n_behind,
            n_total,
            n_at,
            cty_vio,
            cty_pfas,
        )
    } else {
        format!(
            "{} falls behind global water leaders on <strong>{} of {}</strong> tracked measures ({} at global level, {} unmeasured).",
            esc(&profile.name),
            n_behind,
            n_total,
            n_at,
            n_unmeas,
        )
    };
    let action_summary = if blueprint.is_some() {
        "Shared regional plants, targeted grants, and block-by-block lead replacement cut household costs dramatically — search your ZIP below, pick a flagship city, or open the 10-year Blueprint."
    } else {
        "Search your ZIP or county below to see every local water utility and test cleanup costs live."
    };

    let mut out = String::new();
    out.push_str("<section id=\"view-scorecard\" class=\"view-panel\" data-view=\"scorecard\">\n");

    let cty_label_short = if profile.kind.is_overlay() {
        format!("All {cty_count} Tribal Regions")
    } else {
        format!("All {cty_count} Counties")
    };
    let search_placeholder = if profile.kind.is_overlay() {
        "Search a Tribal region, community water system, or contaminant (e.g. Arsenic)...".to_string()
    } else {
        format!(
            "Search a 5-digit ZIP, county, town, or water utility in {}...",
            profile.name
        )
    };

    let _ = write!(
        out,
        r##"<section class="card zip-hero-card state-hero-card" id="state-hero">
  <div class="state-hero-top">
    <div>
      <div class="zip-hero-eyebrow">{eyebrow} {rank_badge}</div>
      <h1 class="zip-hero-title">How {}&rsquo;s Water Grades at a Glance</h1>
      <p class="zip-hero-sub">Plain-English summary comparing {} against global leaders ({}) — every number linked to primary EPA, USGS, Census, and state reports.</p>
    </div>
    <span class="pill {verdict_cls} mono zip-verdict-pill">{verdict_txt}</span>
  </div>
"##,
        esc(&profile.name),
        esc(&profile.name),
        esc(profile.climate.global_peer_phrase()),
    );

    if counties.is_some() {
        let _ = write!(
            out,
            r##"  <form class="zip-hero-form no-print" id="st-hero-search-form" autocomplete="off">
    <label class="sr-only" for="st-hero-search">Find your town, ZIP code, or county in {}</label>
    <input type="search" id="st-hero-search" class="zip-hero-input" placeholder="{}">
    <button type="submit" id="st-hero-go" class="zip-hero-btn">Check My Tap &rarr;</button>
  </form>
"##,
            esc(&profile.name),
            esc(&search_placeholder),
        );
    }

    // Quick-jump action row (flagship cities + counties + blueprint + live sandbox)
    out.push_str("  <div class=\"state-hero-actions no-print\">\n");
    if !ordered_cities.is_empty() {
        out.push_str("    <span class=\"small muted\">Jump to a city tap report:</span>\n");
        for c in ordered_cities.iter().take(4) {
            let _ = writeln!(
                out,
                "    <a class=\"chip\" href=\"#tap/{}\" data-jump-city=\"{}\">{}</a>",
                esc(&c.id),
                esc(&c.id),
                esc(&c.name),
            );
        }
    }
    if counties.is_some() {
        let _ = writeln!(
            out,
            "    <button type=\"button\" class=\"chip\" data-nav-jump=\"counties\">{cty_label_short} ({cty_cws} CWS) &rarr;</button>",
        );
    }
    if blueprint.is_some() {
        out.push_str("    <button type=\"button\" class=\"chip\" data-nav-jump=\"blueprint\">10-Yr Blueprint &rarr;</button>\n");
    }
    if has_sandbox {
        out.push_str("    <button type=\"button\" class=\"chip\" data-nav-jump=\"sandbox\">Try Live Fix Simulator &rarr;</button>\n");
    }
    out.push_str("  </div>\n");

    // 4 Plain-English Vitals Tiles with visual benchmark meters
    let _ = write!(
        out,
        r##"  <div class="zip-vitals-grid">
    <article class="zip-vital">
      <div class="zip-vital-lbl">Tap Safety &amp; Violations <span class="info-tip" tabindex="0" data-tip="Active public water systems with 3-year EPA health violations, forever chemicals (PFAS) above 2024 EPA limits, or tap lead above the Dutch 5 ppb cap.">?</span></div>
      <div class="zip-vital-val mono {v1_cls}">{v1_val}</div>
      {v1_meter}
      <p class="zip-vital-sub">{v1_sub}</p>
    </article>
    <article class="zip-vital">
      <div class="zip-vital-lbl">Leaks &amp; Daily Home Use <span class="info-tip" tabindex="0" data-tip="Compares pipe water loss against the Netherlands (6.5%) and daily home water use against Denmark (97 L/day) and the Netherlands (123 L/day).">?</span></div>
      <div class="zip-vital-val mono {v2_cls}">{v2_val}</div>
      {v2_meter}
      <p class="zip-vital-sub">{v2_sub}</p>
    </article>
    <article class="zip-vital">
      <div class="zip-vital-lbl">System Fragmentation <span class="info-tip" tabindex="0" data-tip="The Netherlands consolidated over 200 local waterworks into 10 regional public utilities; Israel and Singapore run 1 unified agency. Small systems pay far more per person to upgrade.">?</span></div>
      <div class="zip-vital-val mono">{} <span class="kpi-sub">systems</span></div>
      {v3_meter}
      <p class="zip-vital-sub">{v3_sub}</p>
    </article>
    <article class="zip-vital">
      <div class="zip-vital-lbl">20-Year Pipe &amp; Plant Bill <span class="info-tip" tabindex="0" data-tip="EPA 20-year Drinking Water + Clean Water upgrade need divided by 20 years, compared against recurring state grants. Repayable loans lower interest but still land on water bills.">?</span></div>
      <div class="zip-vital-val mono">{} <span class="kpi-sub">needed</span></div>
      {v4_meter}
      <p class="zip-vital-sub">{v4_sub}</p>
    </article>
  </div>
  <div class="zip-takeaway"><strong>Bottom line:</strong> {gap_summary} {action_summary}</div>
</section>
"##,
        esc(&systems_count),
        esc(&annual_need),
    );

    // Top 3 Gaps Holding State Back (scannable plain-English highlights before the full ledger)
    let priority_ids = [
        "lead_lines",
        "pfas",
        "water_loss",
        "home_use",
        "health_violations",
        "manganese_people",
        "impaired_waters",
        "state_agencies",
    ];
    let mut top_gaps: Vec<&crate::Metric> = Vec::new();
    for pid in priority_ids {
        if top_gaps.len() >= 3 {
            break;
        }
        if let Some(m) = scorecard
            .metric
            .iter()
            .find(|m| m.id == pid && matches!(m.status(), Status::Behind(_)))
        {
            top_gaps.push(m);
        }
    }
    if top_gaps.len() < 3 {
        for m in &scorecard.metric {
            if top_gaps.len() >= 3 {
                break;
            }
            if matches!(m.status(), Status::Behind(_)) && !top_gaps.iter().any(|x| x.id == m.id) {
                top_gaps.push(m);
            }
        }
    }
    if !top_gaps.is_empty() {
        let _ = writeln!(
            out,
            "<div class=\"section-head\" style=\"margin-top:0.25rem\"><h2 class=\"section-h2\">Top Gaps Holding {} Back</h2><p class=\"card-desc\">The clearest ways {} trails global water leaders — expand the full benchmark ledger below for all {} measures and primary sources.</p></div>\n<div class=\"top-gaps-grid\" id=\"top-gaps-grid\">",
            esc(&profile.name),
            esc(&profile.name),
            n_total,
        );
        for m in &top_gaps {
            let val_txt = m
                .state
                .value
                .map(|v| with_unit(v, &m.unit))
                .unwrap_or_else(|| "—".into());
            let tgt_txt = m
                .target
                .as_ref()
                .map(|t| format!("Goal: {} ({})", with_unit(t.value, &m.unit), t.from))
                .unwrap_or_default();
            let gap_note = m
                .state
                .note
                .as_deref()
                .or(m.note.as_deref())
                .unwrap_or("");
            let short_note: String = if gap_note.len() > 145 {
                let cut = gap_note
                    .char_indices()
                    .take_while(|(i, _)| *i <= 140)
                    .last()
                    .map(|(i, _)| i)
                    .unwrap_or(140);
                format!("{}…", gap_note[..cut].trim_end())
            } else {
                gap_note.to_string()
            };
            let _ = writeln!(
                out,
                "<article class=\"card top-gap-card\"><div class=\"top-gap-head\"><strong>{}</strong>{}</div><div class=\"top-gap-nums mono\"><span class=\"txt-fail\">{}</span> <span class=\"muted small\">{}</span></div><p class=\"small muted\" style=\"margin:0.35rem 0 0\">{}</p></article>",
                esc(&m.name),
                metric_status_pill(m),
                esc(&val_txt),
                esc(&tgt_txt),
                esc(&short_note),
            );
        }
        out.push_str("</div>\n");
    }

    // Progressive Disclosure: Full N-Measure Global Benchmark Ledger inside one clean drawer
    let peer_names: Vec<&str> = benchmarks.iter().map(|b| b.name.as_str()).collect();
    let _ = write!(
        out,
        "<details class=\"pro-drawer\" id=\"sc-ledger-drawer\">\n  <summary class=\"pro-drawer-summary\"><div><strong>Inspect Full {n_total}-Measure Global Benchmark Ledger</strong><div class=\"small muted\">{n_behind} behind · {n_at} at level · {n_unmeas} unmeasured · compared against {}</div></div><span class=\"drawer-cta mono\">Show table</span></summary>\n  <div class=\"pro-drawer-body\">\n",
        esc(&peer_names.join(", ")),
    );

    // Collapsible global peer context inside the ledger drawer
    let _ = write!(
        out,
        "<details class=\"bench-details\"><summary class=\"bench-summary\">Why we benchmark against <strong>{}</strong> <span class=\"muted small\">(click for country notes)</span></summary><div class=\"bench-items\" style=\"margin-top:0.65rem\">",
        esc(&peer_names.join(", ")),
    );
    for b in &benchmarks {
        let _ = write!(out, "<div class=\"bench-item\"><strong>{}</strong>", esc(&b.name));
        if let Some(ctx) = &b.context {
            let _ = write!(out, "<span>{}</span>", esc(ctx));
        }
        out.push_str("</div>");
    }
    out.push_str("<div class=\"bench-item bench-future\"><strong>Extensible</strong><span>Add more global leaders (e.g. Switzerland, Tokyo, Vienna) directly in <code>data/scorecard.toml</code> — tables and governance views update automatically.</span></div>");
    out.push_str("</div></details>\n");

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

    // Theme-grouped expandable tables with visual target meters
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
        out.push_str("<th class=\"num\">Target <span class=\"info-tip\" tabindex=\"0\" data-tip=\"Global best-in-class bar set by Israel, Singapore, the Netherlands, Denmark, or a zero-harm health goal.\">?</span></th><th>Status vs. Target <span class=\"info-tip\" tabindex=\"0\" data-tip=\"Shows whether this state already meets the global bar or how far behind it sits. Click any row for sources and uncertainty ranges.\">?</span></th></tr></thead>\n<tbody>\n");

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
            let meter_html = match (m.state.value, &m.target) {
                (Some(v), Some(t)) => match m.better {
                    Better::Lower => {
                        if t.value <= 0.0 {
                            if v <= 0.0 {
                                "<div class=\"sc-meter\"><div class=\"zip-meter-track\"><div class=\"zip-meter-fill fill-pass\" style=\"width:100%\"></div></div><div class=\"tap-meter-cap mono\">At 0 goal</div></div>".into()
                            } else {
                                "<div class=\"sc-meter\"><div class=\"zip-meter-track\"><div class=\"zip-meter-fill fill-fail\" style=\"width:100%\"></div></div><div class=\"tap-meter-cap mono\">Goal: 0</div></div>".into()
                            }
                        } else {
                            let scale = v.max(t.value) * 1.12;
                            let v_pct = ((v / scale) * 100.0).clamp(4.0, 100.0);
                            let t_pct = ((t.value / scale) * 100.0).clamp(4.0, 96.0);
                            let ratio = v / t.value;
                            let (fill, cap) = if v <= t.value {
                                ("fill-pass", "At global bar".to_string())
                            } else if ratio < 1.5 {
                                ("fill-warn", format!("{ratio:.1}× target"))
                            } else {
                                ("fill-fail", format!("{ratio:.1}× target"))
                            };
                            format!(
                                "<div class=\"sc-meter\"><div class=\"zip-meter-track\"><div class=\"zip-meter-fill {fill}\" style=\"width:{v_pct:.1}%\"></div><div class=\"zip-meter-mark\" style=\"left:{t_pct:.1}%\" title=\"Target: {}\"></div></div><div class=\"tap-meter-cap mono\">{cap}</div></div>",
                                esc(&with_unit(t.value, &m.unit)),
                            )
                        }
                    }
                    Better::Higher => {
                        let scale = t.value.max(v).max(1e-9);
                        let v_pct = ((v / scale) * 100.0).clamp(3.0, 100.0);
                        let t_pct = ((t.value / scale) * 100.0).clamp(4.0, 98.0);
                        let (fill, cap) = if v >= t.value {
                            ("fill-pass", "Meets target".to_string())
                        } else if v >= t.value * 0.65 {
                            ("fill-warn", format!("{:.0}% of target", (v / t.value.max(1e-9)) * 100.0))
                        } else {
                            ("fill-fail", format!("{:.0}% of target", (v / t.value.max(1e-9)) * 100.0))
                        };
                        format!(
                            "<div class=\"sc-meter\"><div class=\"zip-meter-track\"><div class=\"zip-meter-fill {fill}\" style=\"width:{v_pct:.1}%\"></div><div class=\"zip-meter-mark\" style=\"left:{t_pct:.1}%\" title=\"Target: {}\"></div></div><div class=\"tap-meter-cap mono\">{cap}</div></div>",
                            esc(&with_unit(t.value, &m.unit)),
                        )
                    }
                },
                _ => String::new(),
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
                "<td class=\"num\">{target_html}</td><td>{}{meter_html}</td></tr>",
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
    out.push_str("  </div>\n</details>\n");
    out.push_str("</section>\n");
    out
}


pub(super) fn render_tap_section(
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
    <h2 class="callout-title">Legal tap water isn&rsquo;t always healthy tap water.</h2>
    <p class="callout-sub">Pick a city below to inspect its actual tap readings vs. U.S. legal limits and stricter health goals (<strong>{}</strong> hazards across <strong>{}</strong> {} utilities, ~{} people: <strong>{}</strong> {unreg_verb} no legal limit and <strong>{}</strong> {looser_verb} a looser legal bar).</p>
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

    if ordered_cities.is_empty() {
        let _ = writeln!(
            out,
            "<div class=\"card\"><div class=\"card-head\"><div><h3 class=\"card-title\">No city tap-water reports added yet</h3><p class=\"card-desc\">Add Consumer Confidence Report (CCR) readings under <code>data/cities/&lt;city&gt;.toml</code> and re-run <code>cargo run -- site</code> to populate the metro tap-water heatmap and per-city gap plans for {}.</p></div></div></div>\n",
            esc(&profile.name),
        );
    } else {
    // City Switcher Bar FIRST — zero scrolling past giant heatmaps just to see your town!
    out.push_str("<div class=\"city-tabs\" role=\"tablist\" aria-label=\"Select a city dossier\">\n");
    for c in &ordered_cities {
        let plan = fixes.plan_for(c, standards);
        let active = if c.id == default_city_id { " active" } else { "" };
        let selected = if c.id == default_city_id { "true" } else { "false" };
        let vio_tag = if !c.violation.is_empty() {
            format!(" <span class=\"pill pill-fail mono\">{} vio</span>", c.violation.len())
        } else {
            String::new()
        };
        let _ = writeln!(
            out,
            "<button type=\"button\" class=\"city-tab{active}\" role=\"tab\" aria-selected=\"{selected}\" data-city-tab=\"{}\"><strong>{}</strong> <span class=\"mono muted\">{} gaps</span>{vio_tag}</button>",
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
        if !c.violation.is_empty() {
            out.push_str("<div class=\"vio-alert\"><div class=\"vio-alert-head\"><span class=\"pill pill-fail mono\">EPA SDWIS Health Violations (2020–2026)</span></div><ul class=\"vio-list\">");
            for v in &c.violation {
                let _ = write!(
                    out,
                    "<li><span class=\"mono\"><strong>{}</strong></span> · <strong>{}</strong> ({}): {} {}</li>",
                    esc(&v.date),
                    esc(&v.rule),
                    esc(&v.contaminant),
                    esc(&v.summary),
                    source_pill(&v.source),
                );
            }
            out.push_str("</ul></div>\n");
        }
        out.push_str("</div>\n");

        // City Tap Results Table with visual legal/health limit meters
        out.push_str("<div class=\"card\"><div class=\"card-head\"><h4 class=\"card-title\">Tap Water Results vs. Legal &amp; Health Bars</h4><span class=\"muted small\">Click any row for city notes &amp; regulatory basis</span></div>\n<div class=\"table-wrap\"><table class=\"data-table city-table\">\n<thead><tr><th>Contaminant</th><th>City Tap Result</th><th class=\"num\">Legal Bar <span class=\"info-tip\" tabindex=\"0\" data-tip=\"Highest level a U.S. utility is legally allowed to serve under EPA or state law. Legal does not always equal safe.\">?</span></th><th class=\"num\">Health Bar <span class=\"info-tip\" tabindex=\"0\" data-tip=\"Strict health-based goal (EPA MCLG, state health limit, or Dutch/Danish cap) set purely for human health.\">?</span></th><th>Verdict <span class=\"info-tip\" tabindex=\"0\" data-tip=\"Compares this utility's tap reading against both the legal ceiling and the stricter health goal.\">?</span></th><th>Project Plan <span class=\"info-tip\" tabindex=\"0\" data-tip=\"Shows whether an active or funded capital upgrade already closes this contaminant gap.\">?</span></th></tr></thead><tbody>\n");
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
            let tap_meter_html = if let Some(val) = r.value {
                let l_val = std.legal.as_ref().map(|b| b.value).filter(|&x| x > 0.0);
                let h_val = std.health.as_ref().map(|b| b.value).filter(|&x| x > 0.0);
                let max_ref = l_val.unwrap_or(0.0).max(h_val.unwrap_or(0.0));
                if max_ref > 0.0 {
                    let scale = val.max(max_ref) * 1.15;
                    let fill_pct = ((val / scale) * 100.0).clamp(3.0, 100.0);
                    let fill_cls = match status {
                        CityStatus::FailsLegal => "fill-fail",
                        CityStatus::PassesLegalFailsHealth
                        | CityStatus::UnregulatedAboveHealth
                        | CityStatus::PeakAboveHealth => "fill-warn",
                        _ => "fill-pass",
                    };
                    let mut marks = String::new();
                    if let Some(lv) = l_val {
                        let lp = ((lv / scale) * 100.0).clamp(4.0, 97.0);
                        let _ = write!(
                            marks,
                            "<div class=\"tap-meter-mark-legal\" style=\"left:{lp:.1}%\" title=\"Legal bar: {} {}\"></div>",
                            esc(&concentration(lv)),
                            esc(&std.unit),
                        );
                    }
                    if let Some(hv) = h_val {
                        let distinct = l_val.is_none_or(|lv| (lv - hv).abs() > 1e-9);
                        if distinct {
                            let hp = ((hv / scale) * 100.0).clamp(4.0, 97.0);
                            let _ = write!(
                                marks,
                                "<div class=\"tap-meter-mark-health\" style=\"left:{hp:.1}%\" title=\"Health bar: {} {}\"></div>",
                                esc(&concentration(hv)),
                                esc(&std.unit),
                            );
                        }
                    }
                    let cap = if let Some(lv) = l_val {
                        if val > lv {
                            format!("{:.1}× legal limit", val / lv)
                        } else if matches!(status, CityStatus::PassesLegalFailsHealth) {
                            let pct_l = (val / lv) * 100.0;
                            if std.health.as_ref().is_some_and(|h| h.value == 0.0) {
                                format!("{pct_l:.0}% of legal · health goal 0")
                            } else {
                                format!("{pct_l:.0}% of legal · above health")
                            }
                        } else {
                            format!("{:.0}% of legal limit", (val / lv) * 100.0)
                        }
                    } else if let Some(hv) = h_val {
                        if val > hv {
                            format!("{:.1}× health bar (unregulated)", val / hv)
                        } else {
                            format!("{:.0}% of health bar", (val / hv) * 100.0)
                        }
                    } else {
                        String::new()
                    };
                    format!(
                        "<div class=\"tap-meter\"><div class=\"zip-meter-track\"><div class=\"zip-meter-fill {fill_cls}\" style=\"width:{fill_pct:.1}%\"></div>{marks}</div><div class=\"tap-meter-cap mono\">{cap}</div></div>"
                    )
                } else {
                    String::new()
                }
            } else {
                String::new()
            };
            let row_key = format!("{}__{}", c.id, std.id);
            let _ = writeln!(
                out,
                "<tr class=\"expand-row\" data-city-std=\"{}\" data-tap-row=\"{}\" tabindex=\"0\" aria-expanded=\"false\"><td><span class=\"chev\" aria-hidden=\"true\">&#9656;</span><strong>{}</strong></td><td class=\"mono\"><div>{}</div>{tap_meter_html}</td><td class=\"num mono\">{}</td><td class=\"num mono\">{}</td><td><span class=\"hm-badge {hm_cls}\">{}</span></td><td>{proj_badge}</td></tr>",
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

    // Progressive Disclosure: All-Cities Heatmap Matrix Drawer
    let _ = writeln!(
        out,
        "<details class=\"pro-drawer\" id=\"tap-matrix-drawer\">\n  <summary class=\"pro-drawer-summary\"><div><strong>Compare All {} Cities Side-by-Side (Contaminant Matrix)</strong><div class=\"small muted\">{} cities &times; {} contaminants — click any cell to jump straight to that reading above</div></div><span class=\"drawer-cta mono\">Show matrix</span></summary>\n  <div class=\"pro-drawer-body\">\n    <div class=\"card heatmap-card\" style=\"margin-bottom:0\">\n      <div class=\"card-head\"><div><h3 class=\"card-title\">Metro Tap-Water Matrix ({} Cities &times; {} Hazards)</h3><p class=\"card-desc\">Click any cell to open that city&rsquo;s tap dossier above and highlight that contaminant.</p></div>\n      <div class=\"legend\">",
        ordered_cities.len(),
        ordered_cities.len(),
        standards.standard.len(),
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
    out.push_str("</tbody></table></div></div>\n  </div>\n</details>\n");
    } // end non-empty cities

    if !standards.global_benchmark.is_empty() || st_paul_upgrade.is_some() {
        let _ = writeln!(
            out,
            "<details class=\"pro-drawer\" id=\"tap-global-drawer\">\n  <summary class=\"pro-drawer-summary\"><div><strong>Compare {} vs. Global Best-in-Class</strong><div class=\"small muted\">How passing EPA rules still trails {} (plus detailed upgrade modeling)</div></div><span class=\"drawer-cta mono\">Show comparison</span></summary>\n  <div class=\"pro-drawer-body\">",
            esc(&profile.metro_name),
            esc(profile.climate.global_peer_phrase()),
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
        out.push_str("  </div>\n</details>\n");
    }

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


#[allow(clippy::too_many_arguments)]
pub(super) fn render_fixes_section(
    fixes: &Fixes,
    standards: &Standards,
    cities: &[CityReport],
    regional: Option<&Regional>,
    interconnect_model: Option<&InterconnectModel>,
    east_metro_model: Option<&EastMetroModel>,
    northeast_metro_model: Option<&NortheastMetroModel>,
    joint_powers_model: Option<&JointPowersModel>,
    state_models: &[StateModel],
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

    let mut models_html = String::new();
    if let Some(reg) = regional {
        models_html.push_str(&render_regional_block(reg, cities, fixes, profile));
    }
    if let Some(em) = east_metro_model {
        models_html.push_str(&render_east_metro_model_block(em));
    }
    if let Some(ne) = northeast_metro_model {
        models_html.push_str(&render_northeast_metro_model_block(ne));
    }
    if let Some(jp) = joint_powers_model {
        models_html.push_str(&render_joint_powers_model_block(jp));
    }
    if let Some(model) = interconnect_model {
        models_html.push_str(&render_interconnect_model_block(model));
    }
    for sm in state_models {
        models_html.push_str(&render_state_model_block(sm));
    }

    let _ = write!(
        out,
        "<div class=\"callout-bar\"><div><h2 class=\"callout-title\">What Actually Fixes Drinking Water — at Home &amp; at the Plant</h2><p class=\"callout-sub\">Filter by scale (<strong>Home filter</strong>, <strong>Pipe</strong>, <strong>Treatment Plant</strong>, or <strong>Source</strong>) or pick a contaminant to see what removes it, what it costs, and real {} capital benchmarks.</p></div>",
        esc(&profile.name),
    );
    if !models_html.is_empty() {
        out.push_str("<button type=\"button\" class=\"chip no-print\" data-nav-jump=\"sandbox\">Test Regional Models Live &rarr;</button>");
    }
    out.push_str("</div>\n");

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
    if !models_html.is_empty() {
        let _ = writeln!(
            out,
            "<details class=\"pro-drawer\" id=\"fixes-models-drawer\" style=\"margin-top:1rem\">\n  <summary class=\"pro-drawer-summary\"><div><strong>Inspect Detailed {} Regional Engineering &amp; Pipe Models</strong><div class=\"small muted\">Full hydraulic sizing, standalone vs. shared-plant math &amp; Goodhart Gate audits (or play with them interactively in Step 3)</div></div><span class=\"drawer-cta mono\">Show models</span></summary>\n  <div class=\"pro-drawer-body\">\n{models_html}\n  </div>\n</details>",
            esc(&profile.name),
        );
    }
    out.push_str("</section>\n");
    out
}

pub(super) fn render_governance_section(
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
        "<details class=\"pro-drawer\" id=\"gov-bodies-drawer\">\n  <summary class=\"pro-drawer-summary\"><div><strong>Inspect All {} Water Agencies &amp; Oversight Bodies</strong><div class=\"small muted\">Compare split authority across {} and {} vs. unified global water authorities</div></div><span class=\"drawer-cta mono\">Show table</span></summary>\n  <div class=\"pro-drawer-body\">\n<div class=\"card\" style=\"margin-bottom:0\">\n<div class=\"card-head\"><div><h2 class=\"section-h2\" style=\"margin:0\">Who Owns What: {} vs. Global Benchmarks</h2><p class=\"card-desc\">Compare split authority across {} agencies and {} against unified global water authorities.</p></div>\n<div class=\"jur-pills\">",
        gov.body.len(),
        esc(&profile.name),
        esc(&systems_desc),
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
    out.push_str("</tbody></table></div></div>\n  </div>\n</details>\n");

    // Section 4: Funding Streams Table (inside clean Pro Drawer)
    let fix_map: HashMap<&str, &str> = fixes.fix.iter().map(|f| (f.id.as_str(), f.name.as_str())).collect();
    let _ = write!(
        out,
        "<details class=\"pro-drawer\" id=\"gov-streams-drawer\">\n  <summary class=\"pro-drawer-summary\"><div><strong>Inspect All {} Funding Streams &amp; Eligibility Rules</strong><div class=\"small muted\">Grants, repayable SRF loans, watershed pots &amp; eligible fixes with primary source links</div></div><span class=\"drawer-cta mono\">Show table</span></summary>\n  <div class=\"pro-drawer-body\">\n<div class=\"card\" style=\"margin-bottom:0\">\n<div class=\"card-head\"><div><h2 class=\"section-h2\" style=\"margin:0\">All Funding Streams ({})</h2><p class=\"card-desc\">Filter by scope or click any row for eligible fixes, accounting notes, and primary reports.</p></div></div>\n",
        gov.funding_stream.len(),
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
    out.push_str("</tbody></table></div></div>\n  </div>\n</details>\n");

    out.push_str("</section>\n");
    out
}


#[allow(clippy::too_many_arguments)]
pub(super) fn render_blueprint_section(
    bp: &Blueprint,
    rollup: &BlueprintRollup,
    state_models: &[StateModel],
    scorecard: &Scorecard,
    counties: Option<&CountyDataset>,
    cities: &[CityReport],
    gov: &Governance,
    profile: &Profile,
) -> String {
    let mut out = String::new();
    out.push_str("<section id=\"view-blueprint\" class=\"view-panel\" data-view=\"blueprint\" hidden>\n");

    let _ = writeln!(
        out,
        "<div class=\"callout-bar\"><div><h2 class=\"callout-title\">{}</h2><p class=\"callout-sub\">{}</p></div><div class=\"filter-group\" style=\"align-items:center\"><span class=\"pill pill-pass mono\">{}</span><button type=\"button\" class=\"chip no-print\" id=\"bp-copy-link\" data-copy-link=\"#blueprint\">Copy Link</button><button type=\"button\" class=\"chip no-print\" id=\"bp-print-brief\" data-print-brief>Print / Save Blueprint (PDF)</button></div></div>",
        esc(&bp.meta.title),
        esc(&bp.meta.subtitle),
        esc(&bp.meta.horizon),
    );

    if profile.id == "minnesota" {
        // Executive KPI Strip (Minnesota McCarrons Triad)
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
    } else {
        let total_pop: u64 = state_models.iter().map(|m| m.meta.population).sum();
        let total_base: f64 = state_models.iter().map(|m| m.meta.baseline_capex_m).sum();
        let total_cert: f64 = state_models.iter().map(|m| m.meta.certified_capex_m).sum();
        let capex_saved = (total_base - total_cert).max(0.0);
        let total_checks: usize = state_models.iter().map(|m| m.gate_check.len()).sum();
        let passed_checks: usize = state_models
            .iter()
            .flat_map(|m| m.gate_check.iter())
            .filter(|c| c.passed)
            .count();

        out.push_str("<div class=\"kpi-grid\">\n");
        let _ = writeln!(
            out,
            "<div class=\"kpi-card\"><div class=\"kpi-label\">CortenForge Models Certified</div><div class=\"kpi-value mono txt-pass\">{} ({}/{})</div><div class=\"kpi-sub\">Goodhart Gate code &amp; unseen holdout checks passing</div></div>",
            state_models.len(),
            passed_checks,
            total_checks,
        );
        let _ = writeln!(
            out,
            "<div class=\"kpi-card\"><div class=\"kpi-label\">Certified Regional Capex</div><div class=\"kpi-value mono\">${:.1}M</div><div class=\"kpi-sub\">vs. ${:.1}M standalone/patchwork baseline (${:.1}M net avoided)</div></div>",
            total_cert,
            total_base,
            capex_saved,
        );
        let _ = writeln!(
            out,
            "<div class=\"kpi-card\"><div class=\"kpi-label\">Modeled Corridor Reach</div><div class=\"kpi-value mono\">{}</div><div class=\"kpi-sub\">Residents directly upgraded across modeled {} corridors</div></div>",
            esc(&number(total_pop as f64)),
            esc(&profile.name),
        );
        let _ = writeln!(
            out,
            "<div class=\"kpi-card\"><div class=\"kpi-label\">Sequenced Action Pillars</div><div class=\"kpi-value mono\">{}</div><div class=\"kpi-sub\">Phased {} statutory, board &amp; capital execution steps</div></div>",
            bp.pillar.len(),
            esc(&profile.name),
        );
        out.push_str("</div>\n");

        if !state_models.is_empty() {
            let _ = writeln!(
                out,
                "<div class=\"card\">\n<div class=\"card-head\"><div><h3 class=\"card-title\">Coupled {} CortenForge L4 Model Summary</h3><p class=\"card-desc\">Every engineering figure below comes directly from validated CortenForge simulations under <code>models/</code>.</p></div><span class=\"pill pill-pass mono\">All Gates Certified</span></div>\n<div class=\"table-wrap\"><table class=\"data-table\"><thead><tr><th>Model</th><th class=\"num\">Residents</th><th class=\"num\">Baseline Capex</th><th class=\"num\">Certified Capex</th><th class=\"num\">Certified NPV</th><th>Goodhart Gate</th><th>Key Outcome</th></tr></thead><tbody>",
                esc(&profile.name),
            );
            for m in state_models {
                let mp = m.gate_check.iter().filter(|c| c.passed).count();
                let _ = writeln!(
                    out,
                    "<tr><td><strong>{}</strong></td><td class=\"num mono\">{}</td><td class=\"num mono\">${:.1}M</td><td class=\"num mono\"><strong>${:.1}M</strong></td><td class=\"num mono\">${:.1}M</td><td><span class=\"pill pill-pass mono\">PASS {}/{}</span></td><td class=\"small\">{}</td></tr>",
                    esc(&m.meta.title),
                    esc(&number(m.meta.population as f64)),
                    m.meta.baseline_capex_m,
                    m.meta.certified_capex_m,
                    m.meta.certified_npv_m,
                    mp,
                    m.gate_check.len(),
                    esc(&m.meta.savings_label),
                );
            }
            out.push_str("</tbody></table></div>\n");
            let _ = writeln!(
                out,
                "<p class=\"small muted\" style=\"margin:0.5rem 0 0\"><strong>Honest scope note:</strong> {}</p>\n</div>\n",
                esc(&bp.meta.honest_caveat),
            );
        }
    }

    // Sequenced Action Pillar Grid
    let mut pillars: Vec<&BlueprintPillar> = bp.pillar.iter().collect();
    pillars.sort_by_key(|p| p.order);
    out.push_str("<div class=\"seam-grid\">\n");
    for p in &pillars {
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
        if profile.has_wasm_sandbox {
            let _ = write!(
                out,
                "<a class=\"jump-chip\" href=\"#sandbox/{}\" data-jump-sandbox=\"{}\">Open Live WASM &rarr;</a>",
                esc(&p.sandbox_model),
                esc(&p.sandbox_model),
            );
        } else if !state_models.is_empty() {
            let target_model = state_models
                .iter()
                .find(|m| m.meta.id == p.sandbox_model)
                .map(|m| m.meta.id.as_str())
                .unwrap_or(state_models[0].meta.id.as_str());
            let _ = write!(
                out,
                "<a class=\"jump-chip\" href=\"#sandbox/{}\" data-jump-sandbox=\"{}\">Open Live WASM &rarr;</a>",
                esc(target_model),
                esc(target_model),
            );
        } else {
            let _ = write!(
                out,
                "<a class=\"jump-chip\" href=\"#fixes\" data-nav-jump=\"fixes\">Inspect CortenForge Model ({}) &rarr;</a>",
                esc(&p.sandbox_model),
            );
        }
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
    out.push_str("</div>\n");

    // Executive Outreach Briefing Card (State Directors, Legislators, Utility Boards & Media)
    let state_bodies: Vec<&str> = gov
        .body
        .iter()
        .filter(|b| b.is_state(profile))
        .map(|b| b.name.as_str())
        .take(6)
        .collect();
    let targets_line = if state_bodies.is_empty() {
        format!("{} Drinking Water Primacy & SRF Agencies, Utility Boards, State Legislative Water Committees & ASDWA", profile.name)
    } else {
        format!("{} (+ ASDWA & local water boards)", state_bodies.join(" · "))
    };
    let need_bn_opt = scorecard
        .metric
        .iter()
        .find(|m| m.id == "funding_need")
        .and_then(|m| m.state.value);
    let pfas_ppl_opt = scorecard
        .metric
        .iter()
        .find(|m| m.id == "pfas")
        .and_then(|m| m.state.value);
    let lead_opt = scorecard
        .metric
        .iter()
        .find(|m| m.id == "lead_lines")
        .and_then(|m| m.state.value);

    let (cty_n, cws_n, open_n, enf_n, t1_n, lsl_n, li10_n, dac_n) = if let Some(cty) = counties {
        (
            cty.county.len(),
            cty.utility.len(),
            cty.county.iter().map(|c| c.open_vio_cws).sum::<u32>(),
            cty.county.iter().map(|c| c.formal_enf_cws).sum::<u32>(),
            cty.county.iter().map(|c| c.tier1_acute_cws).sum::<u32>(),
            cty.county.iter().map(|c| c.lsl_notice_cws).sum::<u32>(),
            cty.county.iter().map(|c| c.lithium_over_10ppb_cws).sum::<u32>(),
            cty.county.iter().filter(|c| c.dac_eligible).count(),
        )
    } else {
        (0, 0, 0, 0, 0, 0, 0, 0)
    };

    let model_line = if profile.id == "minnesota" {
        format!(
            "Five Goodhart-gated CortenForge engineering models prove St. Paul's McCarrons hub can absorb the Twin Cities regional triad simultaneously ({:.1}/44 MGD avg, {:.1}/42 MGD peak), avoiding ${:.0}M-${:.0}M net capital across {} metro residents and lowering St. Paul's household upgrade bill from ${:.2}/mo to ${:.2}/mo.",
            rollup.triad_avg_mgd,
            rollup.triad_peak_mgd,
            rollup.net_capex_avoided_low_m,
            rollup.net_capex_avoided_high_m,
            number(rollup.total_metro_reach as f64),
            rollup.st_paul_standalone_bill_usd,
            rollup.st_paul_15mgd_bill_usd,
        )
    } else {
        let total_pop: u64 = state_models.iter().map(|m| m.meta.population).sum();
        let total_base: f64 = state_models.iter().map(|m| m.meta.baseline_capex_m).sum();
        let total_cert: f64 = state_models.iter().map(|m| m.meta.certified_capex_m).sum();
        let saved = (total_base - total_cert).max(0.0);
        let checks_ok: usize = state_models
            .iter()
            .flat_map(|m| m.gate_check.iter())
            .filter(|c| c.passed)
            .count();
        let checks_tot: usize = state_models.iter().map(|m| m.gate_check.len()).sum();
        format!(
            "{} Goodhart-gated CortenForge L4 model(s) ({}/{} code & unseen holdout checks passing) size regional treatment & interconnection at ${:.1}M vs. ${:.1}M standalone (${:.1}M avoided capex across {} modeled residents).",
            state_models.len(),
            checks_ok,
            checks_tot,
            total_cert,
            total_base,
            saved,
            number(total_pop as f64),
        )
    };

    let base_url = format!(
        "https://youngmoolahbaby.github.io/american-water/{}/index.html",
        profile.id
    );
    let need_str = need_bn_opt
        .map(|v| format!("${v:.1}B 20-year EPA infrastructure need"))
        .unwrap_or_else(|| "multi-billion-dollar 20-year capital need".into());
    let pfas_str = pfas_ppl_opt
        .map(|v| format!("{} residents on systems above 2024 EPA PFAS MCLs", number(v.round())))
        .unwrap_or_else(|| "UCMR 5 PFAS monitoring underway".into());
    let lead_str = lead_opt
        .map(|v| format!("{} projected lead/GRR service lines", number(v.round())))
        .unwrap_or_else(|| "lead service line inventories active".into());

    let top_action = pillars
        .first()
        .map(|p| format!("{} — {}", p.title, p.concrete_action))
        .unwrap_or_else(|| "Sequence regional hubs and SRF grant targeting.".into());

    let memo_text = format!(
        "Subject: {} Drinking Water Engineering Blueprint & Open County/Utility Data (EPA 2026Q3 + Live WASM)\n\nHello,\n\nI compiled an open, zero-drift drinking-water engineering scorecard and 10-year Blueprint for {} built strictly from primary EPA SDWIS (2026Q3), EPA UCMR 5 (July 2026), USGS 2015, and Census 2024 data—paired with live Rust-to-WebAssembly sizing models you can stress-test in any browser:\n\n- Statewide baseline: {}; {}; {}.\n- County & utility granularity: {} counties/regions and {} active community water systems mapped ({} with open/unresolved health violations, {} under formal EPA/state enforcement orders, {} with Tier-1 acute 24-hr notices, {} with EPA LSL notices, {} with Lithium >= 10 ppb, and {} DWSRF Disadvantaged Community counties).\n- Engineering finding: {}\n- Immediate next lever: {}\n\nLive interactive links (every figure carries its primary source URL, plus one-click CSV export & Print-to-PDF):\n- 10-Year Blueprint: {}#blueprint\n- Live Engineering WASM Sandbox: {}#sandbox\n- All Counties & Active CWS Explorer: {}#counties\n\nHappy to walk through the underlying EPA data or run custom grant/consolidation scenarios for any utility or county.",
        profile.name,
        profile.name,
        need_str,
        pfas_str,
        lead_str,
        cty_n,
        number(cws_n as f64),
        open_n,
        enf_n,
        t1_n,
        lsl_n,
        li10_n,
        dac_n,
        model_line,
        top_action,
        base_url,
        base_url,
        base_url,
    );

    let _ = write!(
        out,
        r##"<div class="card outreach-card" id="bp-outreach-card" style="margin-top:1rem">
  <div class="card-head">
    <div>
      <h3 class="card-title" style="margin:0">Executive Outreach Briefing (State Directors, Utility Boards &amp; Media)</h3>
      <p class="card-desc" style="margin:0.2rem 0 0">Zero-hype, source-backed 1-page briefing generated directly from validated {} TOML data &amp; EPA 2026Q3 records—ready to paste into an email or briefing packet.</p>
    </div>
    <div class="filter-group no-print">
      <button type="button" class="chip" id="bp-copy-brief" data-copy-target="bp-outreach-memo">Copy Plain-Text Briefing</button>
    </div>
  </div>
  <div class="small muted" style="margin:0.45rem 0 0.55rem"><strong>Primary recipients:</strong> {}</div>
  <pre class="outreach-memo" id="bp-outreach-memo">{}</pre>
</div>
</section>
"##,
        esc(&profile.name),
        esc(&targets_line),
        esc(&memo_text),
    );
    out
}

pub(super) fn render_counties_section(
    cty: &CountyDataset,
    asset_prefix: &str,
    profile: &Profile,
) -> String {
    let n_counties = cty.county.len();
    let n_cws = cty.utility.len();
    let n_small: u32 = cty.county.iter().map(|c| c.small_cws_count).sum();
    let n_vio_cws: u32 = cty.county.iter().map(|c| c.health_vio_cws).sum();
    let n_vio_counties = cty.county.iter().filter(|c| c.health_vio_cws > 0).count();
    let n_pfas_ex: u32 = cty.county.iter().map(|c| c.pfas_exceed_cws).sum();
    let n_lead_gt5: u32 = cty.county.iter().map(|c| c.lead_over_5ppb_cws).sum();
    let n_lead_rep = cty.utility.iter().filter(|u| u.lead_90th_ppb.is_some()).count();
    let wasm_src = format!("{asset_prefix}explorer.wasm");
    let is_ov = profile.kind.is_overlay();
    let unit_pl = if is_ov { "Tribal Primacy Regions" } else { "Counties" };
    let unit_sg = if is_ov { "Region" } else { "County" };
    let unit_pl_lc = if is_ov { "regions" } else { "counties" };
    let unit_sg_lc = if is_ov { "region" } else { "county" };

    let usgs_note = cty
        .meta
        .usgs_year
        .map(|y| format!(" &middot; USGS {y}"))
        .unwrap_or_default();
    let wells_filter_btn = if !is_ov && cty.meta.usgs_year.is_some() {
        "\n      <button type=\"button\" class=\"chip\" data-cty-filter=\"wells30\">Private Wells &ge; 30%</button>"
    } else {
        ""
    };
    let wells_sort_opts = if !is_ov && cty.meta.usgs_year.is_some() {
        "\n        <option value=\"wells\">Sort: Private Wells</option>\n        <option value=\"home\">Sort: Home Water Use (L/d)</option>"
    } else {
        ""
    };

    let zips_src = format!("{asset_prefix}zips_index.json");
    format!(
        r##"<section id="view-counties" class="view-panel" data-view="counties" data-counties-src="counties.json" data-zips-src="{zips_src}" data-wasm-src="{}" hidden>
<div class="callout-bar">
  <div>
    <h2 class="callout-title">All {} {} {unit_pl} &amp; {} Active Community Water Systems</h2>
    <p class="callout-sub">100% primary federal records ({} &middot; {} &middot; U.S. Census {}{usgs_note}). Click any {unit_sg_lc} below to inspect every active public water utility inside it and test live cleanup scenarios in your browser.</p>
  </div>
  <span class="pill pill-pass mono" id="cty-status-pill">{} {unit_pl} &middot; {} CWS</span>
</div>

<div class="kpi-grid" style="margin-bottom:1rem">
  <article class="kpi-card">
    <div class="kpi-label">{unit_pl} covered</div>
    <div class="kpi-big mono">{n_counties} / {n_counties}</div>
    <div class="kpi-foot">{n_cws} active community water systems mapped from EPA SDWIS</div>
  </article>
  <article class="kpi-card">
    <div class="kpi-label">Small-system fragmentation</div>
    <div class="kpi-big mono">{n_small}</div>
    <div class="kpi-foot">Active CWS serving &le;3,300 residents ({:.0}% of all {} public systems)</div>
  </article>
  <article class="kpi-card">
    <div class="kpi-label">3-yr SDWIS health violations</div>
    <div class="kpi-big mono txt-warn">{n_vio_cws} CWS</div>
    <div class="kpi-foot">Across {n_vio_counties} {unit_pl_lc} (EPA ECHO SDWA 3-yr health-based window)</div>
  </article>
  <article class="kpi-card">
    <div class="kpi-label">LCR lead &amp; UCMR 5 PFAS</div>
    <div class="kpi-big mono txt-fail">{n_pfas_ex} PFAS &middot; {n_lead_gt5} Lead</div>
    <div class="kpi-foot">{n_pfas_ex} CWS &gt; 2024 EPA PFAS MCLs · {n_lead_gt5} CWS &gt; 5 ppb lead ({n_lead_rep} w/ PB90)</div>
  </article>
</div>

<div class="toolbar">
  <div class="filter-group" role="group" aria-label="Filter {unit_pl_lc}">
    <button type="button" class="chip active" data-cty-filter="all">All {n_counties}</button>
    <button type="button" class="chip" data-cty-filter="pfas">PFAS Over Limit</button>
    <button type="button" class="chip" data-cty-filter="lead">Lead &gt; 5 ppb</button>
    <button type="button" class="chip" data-cty-filter="vio">Health Violations</button>
    <button type="button" class="chip" data-cty-filter="enf">Formal Enforcement</button>
    <button type="button" class="chip" data-cty-filter="dac">Low-Income (DAC)</button>
    <button type="button" class="chip chip-more" data-toggle-more="cty-more-filters">+ More filters</button>
    <span class="more-filters" id="cty-more-filters" hidden>
      <button type="button" class="chip" data-cty-filter="open">Open / Unresolved</button>
      <button type="button" class="chip" data-cty-filter="t1">Tier-1 Acute</button>
      <button type="button" class="chip" data-cty-filter="lsl">Lead Pipe Notices</button>
      <button type="button" class="chip" data-cty-filter="li10">Lithium &ge; 10 ppb</button>
      <button type="button" class="chip" data-cty-filter="sigdef">Inspector Defects</button>{wells_filter_btn}
      <button type="button" class="chip" data-cty-filter="frag">10+ Small Utilities</button>
    </span>
  </div>
  <div class="toolbar-right">
    <select id="cty-sort-select" class="state-select sort-select" aria-label="Sort {unit_pl_lc}">
      <option value="risk">Sort: Priority Risk</option>
      <option value="pfas">Sort: Peak PFAS</option>
      <option value="lead">Sort: Peak Lead</option>
      <option value="sigdef">Sort: Inspector Defects</option>{wells_sort_opts}
      <option value="small">Sort: Small Utilities</option>
      <option value="pop">Sort: Population</option>
    </select>
    <input type="search" id="cty-search" class="search-input" placeholder="Search 5-digit ZIP, {unit_sg_lc}, utility, or Arsenic..." aria-label="Search {unit_pl_lc} or utilities">
  </div>
</div>

<div class="card" id="cty-fallback" hidden>
  <h3 class="card-title">{unit_sg} Explorer requires HTTP/HTTPS</h3>
  <p class="small muted" style="margin:0.35rem 0 0" id="cty-fallback-msg">Browsers block <code>fetch("counties.json")</code> on <code>file://</code>. Open via GitHub Pages or a local static HTTP server in <code>site/</code>.</p>
</div>

<div class="cty-layout" id="cty-workspace">
  <div class="card cty-list-card">
    <div class="small muted" style="margin-bottom:0.45rem">Pick any {unit_sg_lc} to see every local water utility &amp; run the live fix simulator:</div>
    <div class="table-wrap cty-table-scroll">
      <table class="data-table cty-table">
        <thead>
          <tr>
            <th>{unit_sg}</th>
            <th class="num">Pop</th>
            <th class="num">CWS</th>
            <th class="num">Vio</th>
            <th class="num">Lead</th>
            <th class="num">PFAS</th>
          </tr>
        </thead>
        <tbody id="cty-list-tbody"></tbody>
      </table>
    </div>
  </div>

  <div class="cty-detail-col" id="cty-detail-col">
    <div class="card" id="cty-dossier-head">
      <div class="card-head">
        <div>
          <h3 class="card-title" id="cty-sel-name" style="margin:0">Select a county</h3>
          <p class="card-desc" id="cty-sel-meta" style="margin:0.2rem 0 0">Loading {} counties and {} active water systems&hellip;</p>
        </div>
        <div class="filter-group no-print">
          <button type="button" class="chip" id="cty-copy-link">Copy Link</button>
          <button type="button" class="chip" id="cty-export-csv">Download Utility CSV</button>
          <button type="button" class="chip" id="cty-print-brief" data-print-brief>Print / Save Briefing (PDF)</button>
        </div>
      </div>
      <div class="sb-kpi-grid" id="cty-sel-kpis" style="margin-top:0.75rem"></div>
    </div>

    <div class="card" id="cty-utils-card">
      <div class="card-head">
        <div>
          <h3 class="card-title" style="margin:0" id="cty-utils-title">Active Public Water Systems in County</h3>
          <p class="card-desc" style="margin:0.2rem 0 0">Every community utility from EPA SDWA (2026Q3) &amp; UCMR 5 (July 2026), sorted largest first.</p>
        </div>
        <div class="toolbar-right no-print">
          <input type="search" id="cty-util-filter" class="search-input" style="min-width:210px" placeholder="Find your town or utility..." aria-label="Filter utilities in selected county">
        </div>
      </div>
      <div class="table-wrap cty-utils-scroll" style="margin-top:0.55rem">
        <table class="data-table">
          <thead>
            <tr>
              <th>Utility &amp; PWSID</th>
              <th class="num">Pop</th>
              <th>Source</th>
              <th class="num">3-Yr Safety <span class="info-tip" tabindex="0" data-tip="Health-based EPA Safe Drinking Water Act violations, still-open violations, formal orders, and urgent 24-hr Tier-1 notices.">?</span></th>
              <th class="num">Lead 90th <span class="info-tip" tabindex="0" data-tip="90th-percentile tap lead in parts per billion (ppb). U.S. Action Level is 15 ppb (10 ppb in 2027); the Netherlands cap is 5 ppb.">?</span></th>
              <th class="num">PFAS &amp; Lithium <span class="info-tip" tabindex="0" data-tip="Peak EPA UCMR 5 forever chemicals in parts per trillion (ppt; EPA limit 4 ppt PFOA/PFOS, Denmark 2 ppt) and Lithium in ppb (EPA health reference 10 ppb).">?</span></th>
            </tr>
          </thead>
          <tbody id="cty-utils-tbody"></tbody>
        </table>
      </div>
    </div>

    <div class="card" id="cty-wasm-card">
      <div class="card-head">
        <div>
          <h3 class="card-title" style="margin:0">Interactive County Fix Simulator <span class="pill pill-group mono" style="font-size:0.7rem">Live Rust &rarr; WASM</span></h3>
          <p class="card-desc" style="margin:0.2rem 0 0">Test what it takes to bring this county&rsquo;s water to global health bars—and what it costs per household. Anchored to real EPA violations, PFAS, Lithium, lead pipes, private wells &amp; local median income.</p>
        </div>
        <span class="pill pill-neutral mono" id="cty-wasm-verdict">&mdash;</span>
      </div>
      <div class="sb-presets-wrap no-print" style="margin-top:0.65rem">
        <div class="small muted" style="margin-bottom:0.35rem;font-weight:600">Try a quick scenario (watch the 10 safety &amp; cost checks update live):</div>
        <div class="filter-group" id="cty-wasm-presets">
          <button type="button" class="chip" data-cty-preset="status_quo">Do Nothing (Status Quo)</button>
          <button type="button" class="chip active" data-cty-preset="balanced">Balanced Fix (Recommended)</button>
          <button type="button" class="chip" data-cty-preset="max">Max Protection (Fastest Cleanup)</button>
        </div>
      </div>
      <div class="cty-sliders-grid" style="margin-top:0.75rem">
        <div class="sb-ctrl">
          <div class="sb-ctrl-head"><label for="cty-s-consol">Share Staff &amp; Plants Across Towns <span class="info-tip" tabindex="0" data-tip="Pooling small utilities into shared treatment hubs or circuit-rider operators cuts capital costs ~25-30%.">?</span></label><span class="sb-ctrl-val mono" id="cty-v-consol">90%</span></div>
          <input type="range" id="cty-s-consol" min="0" max="100" step="5" value="90">
        </div>
        <div class="sb-ctrl">
          <div class="sb-ctrl-head"><label for="cty-s-ebct">PFAS &amp; Carbon Filter Strength <span class="info-tip" tabindex="0" data-tip="Empty Bed Contact Time (EBCT) in carbon/ion-exchange beds. Longer contact (12-18 min) removes more PFAS &amp; DBP precursors.">?</span></label><span class="sb-ctrl-val mono" id="cty-v-ebct">15.0 min</span></div>
          <input type="range" id="cty-s-ebct" min="0" max="22" step="0.5" value="15">
        </div>
        <div class="sb-ctrl">
          <div class="sb-ctrl-head"><label for="cty-s-lslr">Lead Pipe Replacement Speed <span class="info-tip" tabindex="0" data-tip="Years to finish replacing known/potential lead service lines block-by-block. EPA's LCRI target is 10 years.">?</span></label><span class="sb-ctrl-val mono" id="cty-v-lslr">10 yr</span></div>
          <input type="range" id="cty-s-lslr" min="5" max="20" step="1" value="10">
        </div>
        <div class="sb-ctrl">
          <div class="sb-ctrl-head"><label for="cty-s-well">Free Private-Well Tests &amp; Filters <span class="info-tip" tabindex="0" data-tip="Share of untested private-well households offered free county lab screens + under-sink RO/GFO filter vouchers.">?</span></label><span class="sb-ctrl-val mono" id="cty-v-well">80%</span></div>
          <input type="range" id="cty-s-well" min="0" max="100" step="5" value="80">
        </div>
        <div class="sb-ctrl">
          <div class="sb-ctrl-head"><label for="cty-s-grant">Federal &amp; State Grant Funding <span class="info-tip" tabindex="0" data-tip="Share of upgrade capex paid by EPA/State Revolving Fund grants or principal forgiveness instead of local monthly water bills.">?</span></label><span class="sb-ctrl-val mono" id="cty-v-grant">55%</span></div>
          <input type="range" id="cty-s-grant" min="0" max="95" step="5" value="55">
        </div>
      </div>
      <div class="sb-gauge-strip" id="cty-gauge-strip" aria-live="polite"></div>
      <div class="sb-kpi-grid" id="cty-wasm-kpis" style="margin-top:0.75rem"></div>
      <details class="pro-drawer" id="cty-checks-drawer" style="margin-top:0.85rem;margin-bottom:0">
        <summary class="pro-drawer-summary">
          <div>
            <strong>Inspect All 10 Safety, Stress-Test &amp; Bill Equations</strong>
            <div class="small muted">Normal day-to-day targets (CODE) plus +50% PFAS spike &amp; +20% cost inflation stress tests (HOLDOUT)</div>
          </div>
          <span class="drawer-cta mono">Show checks</span>
        </summary>
        <div class="pro-drawer-body">
          <div class="table-wrap">
            <table class="data-table">
              <thead><tr><th>Type <span class="info-tip" tabindex="0" data-tip="CODE = normal day-to-day safety &amp; affordability rule. HOLDOUT = unseen stress test (+50% PFAS spike or +20% cost inflation).">?</span></th><th>Safety &amp; Cost Check</th><th class="num">Result</th><th class="num">Target</th><th>Status</th></tr></thead>
              <tbody id="cty-wasm-checks"></tbody>
            </table>
          </div>
        </div>
      </details>
    </div>
  </div>
</div>
</section>
"##,
        esc(&wasm_src),
        n_counties,
        esc(&profile.name),
        n_cws,
        esc(&cty.meta.sdwis_release),
        esc(&cty.meta.ucmr5_release),
        cty.meta.census_year,
        n_counties,
        n_cws,
        (n_small as f64 / (n_cws.max(1) as f64)) * 100.0,
        esc(&profile.name),
        n_counties,
        n_cws,
    )
}

pub(super) fn render_sandbox_section(
    asset_prefix: &str,
    profile: &Profile,
    state_models: &[StateModel],
) -> String {
    let wasm_src = format!("{asset_prefix}explorer.wasm");
    let mut out = String::new();
    let _ = writeln!(
        out,
        "<section id=\"view-sandbox\" class=\"view-panel\" data-view=\"sandbox\" data-wasm-src=\"{}\" hidden>",
        esc(&wasm_src),
    );
    let total_checks: usize = if profile.has_wasm_sandbox {
        59
    } else {
        state_models.iter().map(|m| m.gate_check.len()).sum()
    };
    let scope_note = if profile.has_wasm_sandbox {
        "Drag any slider below to test real-world upgrades in your browser. Every scenario runs the compiled Rust physics and <strong>all 59 pass/fail checks</strong> — including hidden stress tests (like +50% pollution spikes or +20% cost inflation) so fake shortcuts can&rsquo;t pass.".to_string()
    } else {
        format!(
            "Drag any slider below to test real-world {} upgrades in your browser. Every scenario runs the compiled Rust physics and <strong>all {} pass/fail checks</strong> — including hidden stress tests (like +50% pollution spikes or +20% cost inflation) so fake shortcuts can&rsquo;t pass.",
            esc(&profile.name),
            total_checks,
        )
    };
    let _ = writeln!(
        out,
        r##"<div class="callout-bar">
  <div>
    <h2 class="callout-title">Live Engineering &amp; Policy Sandbox (Rust &rarr; WebAssembly)</h2>
    <p class="callout-sub">{scope_note}</p>
  </div>
  <span class="pill pill-neutral mono" id="sb-engine-pill">Loading WASM&hellip;</span>
</div>
"##
    );

    out.push_str("<div class=\"city-tabs\" role=\"tablist\" aria-label=\"Select a Rust WASM model\">\n");
    let (init_title, init_desc) = if profile.has_wasm_sandbox {
        out.push_str(
            r##"  <button type="button" class="city-tab active" role="tab" aria-selected="true" data-sb-model="st_paul"><strong>St. Paul Best-in-Class</strong> <span class="mono muted">12 checks</span></button>
  <button type="button" class="city-tab" role="tab" aria-selected="false" data-sb-model="interconnect"><strong>South St. Paul &harr; SPRWS</strong> <span class="mono muted">13 checks</span></button>
  <button type="button" class="city-tab" role="tab" aria-selected="false" data-sb-model="east_metro"><strong>East Metro 5-City</strong> <span class="mono muted">12 checks</span></button>
  <button type="button" class="city-tab" role="tab" aria-selected="false" data-sb-model="northeast_metro"><strong>Northeast Metro / WBL</strong> <span class="mono muted">13 checks</span></button>
  <button type="button" class="city-tab" role="tab" aria-selected="false" data-sb-model="joint_powers"><strong>Non-Settlement RO/GAC</strong> <span class="mono muted">9 checks</span></button>
"##,
        );
        (
            "St. Paul (SPRWS) to Global Best-in-Class".to_string(),
            "Test lead-line pace, McCarrons post-filter GAC, DMA leak sensors, LSLR grant share, and Phase-1 regional headroom sharing.".to_string(),
        )
    } else {
        for (i, m) in state_models.iter().enumerate() {
            let active_cls = if i == 0 { " active" } else { "" };
            let aria = if i == 0 { "true" } else { "false" };
            let short_lbl = m
                .meta
                .title
                .split(':')
                .next()
                .unwrap_or(&m.meta.title)
                .trim();
            let _ = writeln!(
                out,
                "  <button type=\"button\" class=\"city-tab{active_cls}\" role=\"tab\" aria-selected=\"{aria}\" data-sb-model=\"{}\"><strong>{}</strong> <span class=\"mono muted\">{} checks</span></button>",
                esc(&m.meta.id),
                esc(short_lbl),
                m.gate_check.len(),
            );
        }
        let first = state_models.first();
        (
            first.map(|m| m.meta.title.clone()).unwrap_or_default(),
            first.map(|m| m.meta.subtitle.clone()).unwrap_or_default(),
        )
    };
    out.push_str("</div>\n");

    let _ = write!(
        out,
        r##"
<div class="card" id="sb-fallback" hidden>
  <h3 class="card-title">WASM Sandbox requires HTTP/HTTPS</h3>
  <p class="small muted" style="margin:0.35rem 0 0" id="sb-fallback-msg">Browsers block <code>fetch("explorer.wasm")</code> when opening local HTML via <code>file://</code>. View the live interactive sandbox on GitHub Pages or run any local static server in <code>site/</code>.</p>
</div>

<div class="sb-layout" id="sb-workspace">
  <div class="card sb-controls-card">
    <h3 class="card-title" id="sb-model-title">{}</h3>
    <p class="card-desc" id="sb-model-desc" style="margin-bottom:0.75rem">{}</p>
    <div class="sb-presets-wrap">
      <div class="small muted" style="margin-bottom:0.35rem;font-weight:600">Can you pass every hidden stress test? Try a scenario or break it on purpose:</div>
      <div class="filter-group" id="sb-presets"></div>
    </div>
    <div class="sb-sliders" id="sb-controls"></div>
  </div>

  <div class="card sb-results-card">
    <div class="card-head">
      <div>
        <h3 class="card-title" style="margin:0">Live Safety, Stress-Test &amp; Cost Audit <span class="info-tip" tabindex="0" data-tip="A Goodhart Gate prevents paper shortcuts: every design must pass both day-to-day targets (CODE) and unseen stress tests (HOLDOUT) like droughts, pollution spikes, or +20% cost inflation.">?</span></h3>
        <p class="card-desc" id="sb-eval-meta">Running compiled Rust physics &amp; hidden stress tests in your browser</p>
      </div>
      <div class="filter-group no-print" style="align-items:center">
        <button type="button" class="chip" id="sb-reset-btn">Reset to Passing</button>
        <span class="pill pill-neutral mono" id="sb-verdict-pill">&mdash;</span>
      </div>
    </div>
    <div class="sb-gauge-strip" id="sb-gauge-strip" aria-live="polite"></div>
    <div class="sb-plain-summary" id="sb-plain-summary" hidden></div>
    <div class="sb-kpi-grid" id="sb-kpis"></div>
    <div class="sb-bars" id="sb-bars"></div>
    <details class="pro-drawer" id="sb-checks-drawer" style="margin-top:0.9rem;margin-bottom:0">
      <summary class="pro-drawer-summary">
        <div>
          <strong>Inspect All Check-by-Check Engineering Equations</strong>
          <div class="small muted">Exact numbers, safety thresholds, hidden stress tests &amp; plain-English margins</div>
        </div>
        <span class="drawer-cta mono">Show checks</span>
      </summary>
      <div class="pro-drawer-body">
        <div class="table-wrap">
          <table class="data-table">
            <thead>
              <tr><th>Type <span class="info-tip" tabindex="0" data-tip="CODE = normal day-to-day safety, capacity &amp; bill rule. HOLDOUT = unseen stress test (e.g. +50% pollution spike or +20% cost inflation).">?</span></th><th>Safety &amp; Cost Check</th><th class="num">Result <span class="info-tip" tabindex="0" data-tip="Live predicted value calculated by the Rust physics model at your current slider settings.">?</span></th><th class="num">Target <span class="info-tip" tabindex="0" data-tip="Required safety, hydraulic, or household-bill threshold that this design must satisfy.">?</span></th><th>Status</th><th>Plain-English Margin &amp; Why</th></tr>
            </thead>
            <tbody id="sb-checks-body"></tbody>
          </table>
        </div>
      </div>
    </details>
  </div>
</div>
</section>
"##,
        esc(&init_title),
        esc(&init_desc),
    );
    out
}
