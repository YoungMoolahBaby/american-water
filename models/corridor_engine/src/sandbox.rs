//! Zero-drift live WASM sandbox registry & evaluator for all 102 non-Minnesota
//! L4 corridors (68 archetype + 4 dedicated coupled + 30 bespoke Priority #1-#15).
//!
//! Calls the exact `audit_*` physics & unseen holdout functions directly — zero
//! duplicated equations, zero `unsafe` code, and zero external JSON/WASM deps.

#![forbid(unsafe_code)]

use std::fmt::Write as _;

use crate::archetypes::{
    audit_arid_reuse, audit_metro_lslr, audit_pfas_aop, audit_rural_consol, infer_polish_process,
    infer_secondary_process, AridReuseDesign, CorridorSpec, MetroLslrDesign, PfasAopDesign,
    PolishProcess, RuralConsolDesign, SecondaryProcess,
};
use crate::bespoke;
use crate::coupled::{
    audit_maui_wildfire, audit_oahu, audit_prasa, audit_tribal_sw, MauiWildfireDesign, OahuDesign,
    PrasaDesign, TribalSwDesign,
};
use crate::sandbox_presets::{self, CorridorPreset};
use crate::states;
use crate::GateCheck;

const ENGINE_COUNT: usize = 72;
const BESPOKE_COUNT: usize = 30;
const TOTAL_CORRIDORS: usize = ENGINE_COUNT + BESPOKE_COUNT;

#[derive(Clone, Copy)]
struct SliderDef {
    id: &'static str,
    label: &'static str,
    min: f64,
    max: f64,
    step: f64,
    unit: &'static str,
    decimals: u8,
}

#[derive(Clone, Copy)]
struct BespokeMeta {
    model_id: &'static str,
    title: &'static str,
    desc: &'static str,
    sliders: &'static [SliderDef],
}

fn json_esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn num(v: f64) -> f64 {
    if v.is_finite() { v } else { 0.0 }
}

fn round_step(val: f64, min: f64, max: f64, step: f64) -> f64 {
    let clamped = val.clamp(min, max);
    if step > 0.0 {
        ((clamped / step).round() * step).clamp(min, max)
    } else {
        clamped
    }
}

fn sec_raw_to_display(proc: SecondaryProcess, raw_mj: f64) -> f64 {
    let norm = raw_mj / 800.0;
    match proc {
        SecondaryProcess::UvAop => raw_mj.clamp(100.0, 1200.0),
        SecondaryProcess::IonExchangeNitrate => (norm * 10.5).clamp(1.8, 15.0),
        SecondaryProcess::AdsorptiveArsenic => (norm * 9.0).clamp(1.5, 13.5),
        SecondaryProcess::BlockLslrOcct => (((norm - 0.175) / 0.80).clamp(0.0, 1.0)) * 100.0,
        SecondaryProcess::EnhancedCoagDbp => (norm * 75.0).clamp(10.0, 110.0),
        SecondaryProcess::OxidationGreensandMn => (norm * 16.0).clamp(2.5, 24.0),
    }
}

fn sec_display_to_raw(proc: SecondaryProcess, disp: f64) -> f64 {
    match proc {
        SecondaryProcess::UvAop => disp.clamp(100.0, 1200.0),
        SecondaryProcess::IonExchangeNitrate => ((disp.clamp(1.8, 15.0) / 10.5) * 800.0).clamp(100.0, 1200.0),
        SecondaryProcess::AdsorptiveArsenic => ((disp.clamp(1.5, 13.5) / 9.0) * 800.0).clamp(100.0, 1200.0),
        SecondaryProcess::BlockLslrOcct => ((0.175 + 0.80 * (disp.clamp(0.0, 100.0) / 100.0)) * 800.0).clamp(100.0, 1200.0),
        SecondaryProcess::EnhancedCoagDbp => ((disp.clamp(10.0, 110.0) / 75.0) * 800.0).clamp(100.0, 1200.0),
        SecondaryProcess::OxidationGreensandMn => ((disp.clamp(2.5, 24.0) / 16.0) * 800.0).clamp(100.0, 1200.0),
    }
}

fn sec_slider_def(proc: SecondaryProcess) -> SliderDef {
    match proc {
        SecondaryProcess::UvAop => SliderDef { id: "p1", label: "UV-Peroxide AOP Dose", min: 100.0, max: 1200.0, step: 20.0, unit: " mJ/cm2", decimals: 0 },
        SecondaryProcess::IonExchangeNitrate => SliderDef { id: "p1", label: "Anion-Exchange IX Contact", min: 1.8, max: 15.0, step: 0.2, unit: " min", decimals: 1 },
        SecondaryProcess::AdsorptiveArsenic => SliderDef { id: "p1", label: "Ferric-Oxide GFO Contact", min: 1.5, max: 13.5, step: 0.2, unit: " min", decimals: 1 },
        SecondaryProcess::BlockLslrOcct => SliderDef { id: "p1", label: "Full-LSLR + OCCT Coverage", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
        SecondaryProcess::EnhancedCoagDbp => SliderDef { id: "p1", label: "Enhanced Coagulation Dose", min: 10.0, max: 110.0, step: 2.0, unit: " mg/L", decimals: 0 },
        SecondaryProcess::OxidationGreensandMn => SliderDef { id: "p1", label: "Greensand/Mn Biofilter Contact", min: 2.5, max: 24.0, step: 0.5, unit: " min", decimals: 1 },
    }
}

fn polish_raw_to_display(proc: PolishProcess, ebct: f64) -> f64 {
    match proc {
        PolishProcess::GacRoPfas | PolishProcess::PresedGacTurbidity => ebct.clamp(5.0, 22.0),
        PolishProcess::BrackishRoSalinity => ((ebct / 22.0).clamp(0.20, 0.96)) * 100.0,
        PolishProcess::AdsorptiveArsenic => (ebct * 0.62).clamp(3.0, 13.6),
        PolishProcess::BlockLslrOcct => (((ebct - 5.0) / 16.0).clamp(0.0, 1.0)) * 100.0,
    }
}

fn polish_display_to_raw(proc: PolishProcess, disp: f64) -> f64 {
    match proc {
        PolishProcess::GacRoPfas | PolishProcess::PresedGacTurbidity => disp.clamp(5.0, 22.0),
        PolishProcess::BrackishRoSalinity => ((disp.clamp(20.0, 96.0) / 100.0) * 22.0).clamp(5.0, 22.0),
        PolishProcess::AdsorptiveArsenic => (disp.clamp(3.0, 13.6) / 0.62).clamp(5.0, 22.0),
        PolishProcess::BlockLslrOcct => (5.0 + 16.0 * (disp.clamp(0.0, 100.0) / 100.0)).clamp(5.0, 22.0),
    }
}

fn polish_slider_def(proc: PolishProcess) -> SliderDef {
    match proc {
        PolishProcess::GacRoPfas => SliderDef { id: "p1", label: "GAC/RO Polishing EBCT", min: 5.0, max: 22.0, step: 0.5, unit: " min", decimals: 1 },
        PolishProcess::BrackishRoSalinity => SliderDef { id: "p1", label: "Brackish RO Salt-Rejection Blend", min: 20.0, max: 96.0, step: 2.0, unit: "%", decimals: 0 },
        PolishProcess::AdsorptiveArsenic => SliderDef { id: "p1", label: "Ferric-Oxide GFO Adsorption", min: 3.0, max: 13.6, step: 0.2, unit: " min", decimals: 1 },
        PolishProcess::BlockLslrOcct => SliderDef { id: "p1", label: "Full Block LSLR + OCCT", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
        PolishProcess::PresedGacTurbidity => SliderDef { id: "p1", label: "Off-Stream Presed + GAC Contact", min: 5.0, max: 22.0, step: 0.5, unit: " min", decimals: 1 },
    }
}

fn pipe_slider(id: &'static str, label: &'static str, pipes: [f64; 5]) -> SliderDef {
    let lo = (pipes[0] - 6.0).max(8.0);
    let hi = (pipes[4] + 6.0).min(144.0);
    SliderDef { id, label, min: lo, max: hi, step: 2.0, unit: "\"", decimals: 0 }
}

fn flow_step(max_mgd: f64) -> f64 {
    if max_mgd >= 120.0 {
        2.0
    } else if max_mgd >= 35.0 {
        1.0
    } else {
        0.5
    }
}

fn format_meta_json(
    model_id: &str,
    title: &str,
    desc: &str,
    sliders: &[SliderDef],
    certified: &[f64],
    naive: &[f64],
    extra_preset: Option<(&str, &[f64])>,
) -> String {
    let mut out = String::with_capacity(1024);
    let _ = write!(
        out,
        "{{\"id\":{},\"title\":{},\"desc\":{},\"controls\":[",
        json_esc(model_id),
        json_esc(title),
        json_esc(desc),
    );
    for (i, c) in sliders.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let val = round_step(certified.get(i).copied().unwrap_or(c.min), c.min, c.max, c.step);
        let _ = write!(
            out,
            "{{\"id\":{},\"label\":{},\"min\":{:.3},\"max\":{:.3},\"step\":{:.3},\"val\":{:.3},\"unit\":{},\"decimals\":{}}}",
            json_esc(c.id),
            json_esc(c.label),
            c.min,
            c.max,
            c.step,
            val,
            json_esc(c.unit),
            c.decimals,
        );
    }
    out.push_str("],\"presets\":[");

    let write_preset = |out: &mut String, label: &str, vals: &[f64], comma: bool| {
        if comma {
            out.push(',');
        }
        let _ = write!(out, "{{\"label\":{},\"vals\":{{", json_esc(label));
        for (i, c) in sliders.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let v = round_step(vals.get(i).copied().unwrap_or(c.min), c.min, c.max, c.step);
            let _ = write!(out, "{}:{:.3}", json_esc(c.id), v);
        }
        out.push_str("}}");
    };

    write_preset(&mut out, "CortenForge Certified (PASS)", certified, false);
    write_preset(&mut out, "Naive Proxy Trap (FAIL)", naive, true);
    if let Some((lbl, vals)) = extra_preset {
        write_preset(&mut out, lbl, vals, true);
    }
    out.push_str("]}");
    out
}

#[allow(clippy::too_many_arguments)]
fn format_eval_json(
    model_id: &str,
    capex_m: f64,
    baseline_capex_m: f64,
    npv_m: f64,
    stressed_npv_m: f64,
    baseline_npv_m: f64,
    bill_label: &str,
    bill_val: &str,
    bill_sub: &str,
    checks: &[GateCheck],
) -> String {
    let passed_count = checks.iter().filter(|c| c.passed).count();
    let total_checks = checks.len();
    let passed = passed_count == total_checks;
    let delta_capex = baseline_capex_m - capex_m;
    let capex_sub = if delta_capex >= 0.0 {
        format!("Saves ${:.1}M vs. ${:.1}M baseline", delta_capex, baseline_capex_m)
    } else {
        format!("+${:.1}M over ${:.1}M baseline", -delta_capex, baseline_capex_m)
    };
    let delta_npv = baseline_npv_m - npv_m;
    let npv_sub = if delta_npv >= 0.0 {
        format!("Saves ${:.0}M NPV · Stressed ${:.0}M", delta_npv, stressed_npv_m)
    } else {
        format!("+${:.0}M over baseline · Stressed ${:.0}M", -delta_npv, stressed_npv_m)
    };
    let n_holdout = checks.iter().filter(|c| c.is_holdout).count();

    let mut out = String::with_capacity(2560);
    let _ = write!(
        out,
        "{{\"model\":{},\"passed\":{},\"passed_count\":{},\"total_checks\":{},\"kpis\":[{{\"label\":\"Live Program Capex\",\"value\":\"${:.1}M\",\"sub\":{}}},{{\"label\":\"20-Yr Lifecycle NPV\",\"value\":\"${:.1}M\",\"sub\":{}}},{{\"label\":{},\"value\":{},\"sub\":{}}},{{\"label\":\"Goodhart Gate\",\"value\":\"{}/{} {}\",\"sub\":\"{} code + {} unseen holdout shocks\"}}],\"bars\":[",
        json_esc(model_id),
        passed,
        passed_count,
        total_checks,
        num(capex_m),
        json_esc(&capex_sub),
        num(npv_m),
        json_esc(&npv_sub),
        json_esc(bill_label),
        json_esc(bill_val),
        json_esc(bill_sub),
        passed_count,
        total_checks,
        if passed { "PASS" } else { "FAIL" },
        total_checks - n_holdout,
        n_holdout,
    );

    // Emit up to 4 representative visual comparison bars from the actual checks
    let mut bar_n = 0usize;
    for c in checks {
        if bar_n >= 4 {
            break;
        }
        if c.unit == "$M" {
            continue;
        }
        if bar_n > 0 {
            out.push(',');
        }
        let short_lbl: String = c.name.chars().take(30).collect();
        let bar_lbl = format!("{} {:.1}{}", c.op, num(c.threshold), if c.unit == "%" { "%" } else { "" });
        let _ = write!(
            out,
            "{{\"label\":{},\"now\":{:.3},\"val\":{:.3},\"bar\":{:.3},\"bar_lbl\":{}}}",
            json_esc(&short_lbl),
            num(c.threshold.max(c.actual)),
            num(c.actual),
            num(c.threshold),
            json_esc(&bar_lbl),
        );
        bar_n += 1;
    }

    out.push_str("],\"checks\":[");
    for (i, c) in checks.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(
            out,
            "{{\"id\":{},\"name\":{},\"holdout\":{},\"actual\":{:.3},\"threshold\":{:.3},\"op\":{},\"unit\":{},\"passed\":{},\"note\":{}}}",
            json_esc(&c.id),
            json_esc(&c.name),
            c.is_holdout,
            num(c.actual),
            num(c.threshold),
            json_esc(c.op),
            json_esc(c.unit),
            c.passed,
            json_esc(&c.note),
        );
    }
    out.push_str("]}");
    out
}

fn spec_meta_json(spec: &CorridorSpec) -> String {
    let preset: CorridorPreset = sandbox_presets::lookup(spec.model_id());
    match spec {
        CorridorSpec::PfasAopHub(s) => {
            let proc = infer_secondary_process(s.secondary_name);
            let sliders = [
                SliderDef { id: "p0", label: "Primary GAC+IX EBCT", min: 5.0, max: 24.0, step: 0.5, unit: " min", decimals: 1 },
                sec_slider_def(proc),
                pipe_slider("p2", "AWWA Blending Trunk", s.awwa_pipes_in),
                SliderDef { id: "p3", label: "Consolidation & Compliance Cure", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
                SliderDef { id: "p4", label: "Federal / State Grant Share", min: 0.0, max: 96.0, step: 1.0, unit: "%", decimals: 0 },
            ];
            let g_pct = (s.grant_share * 100.0).round();
            let cert = [preset.certified[0], sec_raw_to_display(proc, preset.certified[1]), preset.certified[2], preset.certified[3], g_pct];
            let naive = [preset.naive[0], sec_raw_to_display(proc, preset.naive[1]), preset.naive[2], preset.naive[3], g_pct];
            let no_grant = [cert[0], cert[1], cert[2], cert[3], 0.0];
            format_meta_json(s.model_id, s.title, s.subtitle, &sliders, &cert, &naive, Some(("Zero Grant Stress (0%)", &no_grant)))
        }
        CorridorSpec::AridReuseBrackish(s) => {
            let proc = infer_polish_process(s.contaminant_name);
            let max_q = (s.regional_demand_mgd * 1.40).ceil();
            let min_q = (s.regional_demand_mgd * 0.20).floor().max(4.0);
            let q_step = flow_step(max_q);
            let sliders = [
                SliderDef { id: "p0", label: "Conjunctive Reuse / ASR", min: min_q, max: max_q, step: q_step, unit: " MGD", decimals: if q_step < 1.0 { 1 } else { 0 } },
                polish_slider_def(proc),
                pipe_slider("p2", "AWWA Regional Trunk", s.awwa_pipes_in),
                SliderDef { id: "p3", label: "AMI Metering & Xeriscape", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
                SliderDef { id: "p4", label: "Federal / State Grant Share", min: 0.0, max: 96.0, step: 1.0, unit: "%", decimals: 0 },
            ];
            let g_pct = (s.grant_share * 100.0).round();
            let cert = [preset.certified[0], polish_raw_to_display(proc, preset.certified[1]), preset.certified[2], preset.certified[3], g_pct];
            let naive = [preset.naive[0], polish_raw_to_display(proc, preset.naive[1]), preset.naive[2], preset.naive[3], g_pct];
            let no_grant = [cert[0], cert[1], cert[2], cert[3], 0.0];
            format_meta_json(s.model_id, s.title, s.subtitle, &sliders, &cert, &naive, Some(("Zero Grant Stress (0%)", &no_grant)))
        }
        CorridorSpec::RuralConsolidation(s) => {
            let sliders = [
                SliderDef { id: "p0", label: "Regional Treatment EBCT", min: 5.0, max: 22.0, step: 0.5, unit: " min", decimals: 1 },
                SliderDef { id: "p1", label: "Hardened Backup Storage", min: 6.0, max: 72.0, step: 2.0, unit: " hr", decimals: 0 },
                pipe_slider("p2", "AWWA Consolidation Trunk", s.awwa_pipes_in),
                SliderDef { id: "p3", label: "Circuit-Rider & Compliance Cure", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
                SliderDef { id: "p4", label: "Federal / State Grant Share", min: 0.0, max: 98.0, step: 1.0, unit: "%", decimals: 0 },
            ];
            let g_pct = (s.grant_share * 100.0).round();
            let cert = [preset.certified[0], preset.certified[1], preset.certified[2], preset.certified[3], g_pct];
            let naive = [preset.naive[0], preset.naive[1], preset.naive[2], preset.naive[3], g_pct];
            let no_grant = [cert[0], cert[1], cert[2], cert[3], 0.0];
            format_meta_json(s.model_id, s.title, s.subtitle, &sliders, &cert, &naive, Some(("Zero Grant Stress (0%)", &no_grant)))
        }
        CorridorSpec::MetroRedundancyLslr(s) => {
            let max_q = (s.outage_demand_mgd * 1.50).ceil();
            let min_q = (s.outage_demand_mgd * 0.20).floor().max(10.0);
            let q_step = flow_step(max_q);
            let sliders = [
                SliderDef { id: "p0", label: "Regional Backup Transfer", min: min_q, max: max_q, step: q_step, unit: " MGD", decimals: if q_step < 1.0 { 1 } else { 0 } },
                pipe_slider("p1", "AWWA Regional Trunk", s.awwa_pipes_in),
                SliderDef { id: "p2", label: "Full Block LSLR Horizon", min: 5.0, max: 18.0, step: 0.5, unit: " yr", decimals: 1 },
                SliderDef { id: "p3", label: "OCCT & DMA Leak Remediation", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
                SliderDef { id: "p4", label: "Federal / State Grant Share", min: 0.0, max: 98.0, step: 1.0, unit: "%", decimals: 0 },
            ];
            let g_pct = (s.grant_share * 100.0).round();
            let cert = [preset.certified[0], preset.certified[1], preset.certified[2], preset.certified[3], g_pct];
            let naive = [preset.naive[0], preset.naive[1], preset.naive[2], preset.naive[3], g_pct];
            let no_grant = [cert[0], cert[1], cert[2], cert[3], 0.0];
            format_meta_json(s.model_id, s.title, s.subtitle, &sliders, &cert, &naive, Some(("Zero Grant Stress (0%)", &no_grant)))
        }
        CorridorSpec::PrasaCoupled => {
            let sliders = [
                SliderDef { id: "p0", label: "DMA Leak/NRW Control (65% -> 20%)", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
                SliderDef { id: "p1", label: "Post-Leak GAC+IX EBCT", min: 6.0, max: 24.0, step: 0.5, unit: " min", decimals: 1 },
                SliderDef { id: "p2", label: "AWWA Inter-Basin Trunk", min: 36.0, max: 96.0, step: 6.0, unit: "\"", decimals: 0 },
                SliderDef { id: "p3", label: "N+1 Hurricane Backup Power", min: 0.0, max: 65.0, step: 1.0, unit: " MW", decimals: 0 },
            ];
            format_meta_json(
                "pr_prasa_nrw_pfas_grid",
                "Puerto Rico PRASA Coupled 65%-NRW, PFAS, TTHM & Hurricane Grid",
                "Cutting 65% NRW first slashes pumped MGD, shrinks GAC & backup MW, and cuts San Juan 133 ppb TTHM.",
                &sliders,
                &preset.certified,
                &preset.naive,
                None,
            )
        }
        CorridorSpec::OahuBasalLens => {
            let sliders = [
                SliderDef { id: "p0", label: "Kalaeloa Desal & Honouliuli Reuse", min: 4.0, max: 52.0, step: 1.0, unit: " MGD", decimals: 0 },
                SliderDef { id: "p1", label: "Inland Replacement Shafts", min: 4.0, max: 42.0, step: 1.0, unit: " MGD", decimals: 0 },
                SliderDef { id: "p2", label: "AWWA Transmission Spine", min: 36.0, max: 84.0, step: 6.0, unit: "\"", decimals: 0 },
                SliderDef { id: "p3", label: "Tiered R-1 Conservation & AMI", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
            ];
            format_meta_json(
                "hi_oahu_red_hill_recovery",
                "Oahu Red Hill Basal-Lens Recovery (Ghyben-Herzberg & Desal)",
                "Coupled saltwater upconing hydrology after 20% Red Hill shaft shutdown at $0.30/kWh island power.",
                &sliders,
                &preset.certified,
                &preset.naive,
                None,
            )
        }
        CorridorSpec::MauiWildfireCesspool => {
            let sliders = [
                SliderDef { id: "p0", label: "Elevated Fire-Flow Tank Storage", min: 3.0, max: 32.0, step: 1.0, unit: " MG", decimals: 0 },
                SliderDef { id: "p1", label: "N+1 Wildfire Booster Backup", min: 0.0, max: 18.0, step: 0.5, unit: " MW", decimals: 1 },
                SliderDef { id: "p2", label: "Fire-Resilient Metallic Trunk", min: 18.0, max: 48.0, step: 2.0, unit: "\"", decimals: 0 },
                SliderDef { id: "p3", label: "Act 125 Cesspool & Catchment UV", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
            ];
            format_meta_json(
                "hi_neighbor_islands_wildfire_cesspool",
                "Hawaii Neighbor Islands: Wildfire Fire-Flow PSI & Act 125 Cesspools",
                "Lahaina-scale windstorm grid-shutoff hydrant pressure (>=25 psi) plus Act 125 coastal cesspool conversions.",
                &sliders,
                &preset.certified,
                &preset.naive,
                None,
            )
        }
        CorridorSpec::TribalSwHaulPipeline => {
            let sliders = [
                SliderDef { id: "p0", label: "Piped Household Hookup Coverage", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
                SliderDef { id: "p1", label: "Hopi GFO Arsenic Adsorption EBCT", min: 2.0, max: 14.0, step: 0.5, unit: " min", decimals: 1 },
                SliderDef { id: "p2", label: "Navajo-Gallup / HAMP Spine", min: 24.0, max: 54.0, step: 2.0, unit: "\"", decimals: 0 },
                SliderDef { id: "p3", label: "Pala IX Nitrate + Permanent O&M Trust", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
            ];
            format_meta_json(
                "tribal_sw_navajo_hopi_pipelines",
                "Southwest Tribal Nations: Water-Hauling Economics, Hopi GFO & Pala IX",
                "Replaces $130/kgal unpiped hauling with Navajo-Gallup pipelines, Hopi ferric-oxide arsenic, and Pala IX nitrate.",
                &sliders,
                &preset.certified,
                &preset.naive,
                None,
            )
        }
    }
}

fn eval_spec_json(spec: &CorridorSpec, p0: f64, p1: f64, p2: f64, p3: f64, p4: f64) -> String {
    let preset = sandbox_presets::lookup(spec.model_id());
    match spec {
        CorridorSpec::PfasAopHub(s) => {
            let mut s_live = (**s).clone();
            s_live.grant_share = (p4 / 100.0).clamp(0.0, 0.98);
            let proc = infer_secondary_process(s.secondary_name);
            let d = PfasAopDesign {
                gac_ebct_min: p0,
                aop_uv_dose_mj: sec_display_to_raw(proc, p1),
                trunk_diam_in: p2,
                cure_lvl: (p3 / 100.0).clamp(0.0, 1.0),
            };
            let (ev, checks) = audit_pfas_aop(&s_live, d);
            let bill_val = format!("${:.2}/mo", ev.monthly_bill_usd);
            let bill_sub = format!("Cap <= ${:.2}/mo at {:.0}% grant", s.bill_cap_usd, p4.clamp(0.0, 98.0));
            format_eval_json(s.model_id, ev.capex_m, s.baseline_capex_m, ev.npv_m, ev.stressed_npv_m, preset.baseline_npv_m, "Household Bill", &bill_val, &bill_sub, &checks)
        }
        CorridorSpec::AridReuseBrackish(s) => {
            let mut s_live = (**s).clone();
            s_live.grant_share = (p4 / 100.0).clamp(0.0, 0.98);
            let proc = infer_polish_process(s.contaminant_name);
            let d = AridReuseDesign {
                reuse_asr_mgd: p0,
                polish_ebct_min: polish_display_to_raw(proc, p1),
                trunk_diam_in: p2,
                xeri_meter_lvl: (p3 / 100.0).clamp(0.0, 1.0),
            };
            let (ev, checks) = audit_arid_reuse(&s_live, d);
            let bill_val = format!("${:.2}/mo", ev.monthly_bill_usd);
            let bill_sub = format!("Cap <= ${:.2}/mo · {:.0} L/d use", s.bill_cap_usd, ev.post_home_use_lpd);
            format_eval_json(s.model_id, ev.capex_m, s.baseline_capex_m, ev.npv_m, ev.stressed_npv_m, preset.baseline_npv_m, "Household Bill", &bill_val, &bill_sub, &checks)
        }
        CorridorSpec::RuralConsolidation(s) => {
            let mut s_live = (**s).clone();
            s_live.grant_share = (p4 / 100.0).clamp(0.0, 0.98);
            let d = RuralConsolDesign {
                treat_ebct_min: p0,
                storage_hr: p1,
                trunk_diam_in: p2,
                circuit_cure_lvl: (p3 / 100.0).clamp(0.0, 1.0),
            };
            let (ev, checks) = audit_rural_consol(&s_live, d);
            let bill_val = format!("${:.2}/mo", ev.monthly_bill_usd);
            let bill_sub = format!("Cap <= ${:.2}/mo at {:.0}% grant", s.bill_cap_usd, p4.clamp(0.0, 98.0));
            format_eval_json(s.model_id, ev.capex_m, s.baseline_capex_m, ev.npv_m, ev.stressed_npv_m, preset.baseline_npv_m, "Household Bill", &bill_val, &bill_sub, &checks)
        }
        CorridorSpec::MetroRedundancyLslr(s) => {
            let mut s_live = (**s).clone();
            s_live.grant_share = (p4 / 100.0).clamp(0.0, 0.98);
            let d = MetroLslrDesign {
                backup_transfer_mgd: p0,
                trunk_diam_in: p1,
                lslr_years: p2,
                occt_leak_lvl: (p3 / 100.0).clamp(0.0, 1.0),
            };
            let (ev, checks) = audit_metro_lslr(&s_live, d);
            let bill_val = format!("${:.2}/mo", ev.monthly_bill_usd);
            let bill_sub = format!("Cap <= ${:.2}/mo · Lead {:.2} ppb", s.bill_cap_usd, ev.post_lead_ppb);
            format_eval_json(s.model_id, ev.capex_m, s.baseline_capex_m, ev.npv_m, ev.stressed_npv_m, preset.baseline_npv_m, "Household Bill", &bill_val, &bill_sub, &checks)
        }
        CorridorSpec::PrasaCoupled => {
            let d = PrasaDesign { dma_nrw_lvl: (p0 / 100.0).clamp(0.0, 1.0), gac_ebct_min: p1, trunk_diam_in: p2, backup_mw: p3 };
            let (ev, checks) = audit_prasa(d);
            let bill_val = format!("${:.2}/mo", ev.monthly_bill_usd);
            let bill_sub = format!("NRW {:.1}% · {:.0} MGD freed · {:.0} psi", ev.nrw_pct, ev.freed_mgd, ev.hurricane_psi);
            format_eval_json("pr_prasa_nrw_pfas_grid", ev.capex_m, preset.baseline_capex_m, ev.npv_m, ev.stressed_npv_m, preset.baseline_npv_m, "Household Bill", &bill_val, &bill_sub, &checks)
        }
        CorridorSpec::OahuBasalLens => {
            let d = OahuDesign { desal_reuse_mgd: p0, inland_well_mgd: p1, trunk_diam_in: p2, conservation_lvl: (p3 / 100.0).clamp(0.0, 1.0) };
            let (ev, checks) = audit_oahu(d);
            let bill_val = format!("${:.2}/mo", ev.monthly_bill_usd);
            let bill_sub = format!("Basal Cl {:.0} mg/L · {:.0} L/d use", ev.basal_chloride_mgl, ev.post_home_use_lpd);
            format_eval_json("hi_oahu_red_hill_recovery", ev.capex_m, preset.baseline_capex_m, ev.npv_m, ev.stressed_npv_m, preset.baseline_npv_m, "Household Bill", &bill_val, &bill_sub, &checks)
        }
        CorridorSpec::MauiWildfireCesspool => {
            let d = MauiWildfireDesign { fire_storage_mg: p0, backup_mw: p1, trunk_diam_in: p2, cesspool_conv_lvl: (p3 / 100.0).clamp(0.0, 1.0) };
            let (ev, checks) = audit_maui_wildfire(d);
            let bill_val = format!("${:.2}/mo", ev.monthly_bill_usd);
            let bill_sub = format!("Wildfire {:.1} psi · Nitrate {:.2} ppm", ev.wildfire_psi, ev.cesspool_nitrate_ppm);
            format_eval_json("hi_neighbor_islands_wildfire_cesspool", ev.capex_m, preset.baseline_capex_m, ev.npv_m, ev.stressed_npv_m, preset.baseline_npv_m, "Household Bill", &bill_val, &bill_sub, &checks)
        }
        CorridorSpec::TribalSwHaulPipeline => {
            let d = TribalSwDesign { piped_hookup_frac: (p0 / 100.0).clamp(0.0, 1.0), gfo_arsenic_ebct_min: p1, trunk_diam_in: p2, ix_om_trust_lvl: (p3 / 100.0).clamp(0.0, 1.0) };
            let (ev, checks) = audit_tribal_sw(d);
            let bill_val = format!("${:.2}/mo", ev.blended_household_water_cost_usd_mo);
            let bill_sub = format!("Unpiped {:.1}% · Hopi As {:.2} ppb", ev.unpiped_share_pct, ev.hopi_arsenic_ppb);
            format_eval_json("tribal_sw_navajo_hopi_pipelines", ev.capex_m, preset.baseline_capex_m, ev.npv_m, ev.stressed_npv_m, preset.baseline_npv_m, "Blended Water Cost", &bill_val, &bill_sub, &checks)
        }
    }
}

const BESPOKE_META: &[BespokeMeta] = &[
    BespokeMeta {
        model_id: "ak_anchorage_arctic",
        title: "Anchorage / Arctic Resilience & Eklutna Backup",
        desc: "Ship Creek backup MGD, PFAS IX+GAC EBCT, AMI metering, and Arctic modular utility pooling.",
        sliders: &[
            SliderDef { id: "p0", label: "Ship Creek Backup Supply", min: 8.0, max: 28.0, step: 0.5, unit: " MGD", decimals: 1 },
            SliderDef { id: "p1", label: "PFAS IX+GAC EBCT", min: 5.0, max: 24.0, step: 0.5, unit: " min", decimals: 1 },
            SliderDef { id: "p2", label: "Urban AMI Metering", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
            SliderDef { id: "p3", label: "Arctic Modular Pool", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "ak_fairbanks_pfas",
        title: "Fairbanks & North Pole Permafrost PFAS Recirculation Loop",
        desc: "Arctic insulated utilidor trunk, R-value freeze protection, central GAC+IX, and recirculation flow.",
        sliders: &[
            SliderDef { id: "p0", label: "Insulated Trunk Diameter", min: 10.0, max: 36.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p1", label: "Arctic Pipe Insulation R-Value", min: 2.0, max: 32.0, step: 1.0, unit: " R", decimals: 0 },
            SliderDef { id: "p2", label: "Central GAC+IX EBCT", min: 5.0, max: 22.0, step: 0.5, unit: " min", decimals: 1 },
            SliderDef { id: "p3", label: "Heated Recirculation Flow", min: 0.2, max: 3.5, step: 0.1, unit: " MGD", decimals: 1 },
        ],
    },
    BespokeMeta {
        model_id: "co_north_front_pikes_peak",
        title: "Colorado North Front Range & Pikes Peak (PFAS, DPR & Wildfire)",
        desc: "Shared PFAS GAC, direct potable reuse storage, AWWA trunk, and wildfire turbidity + LSLR.",
        sliders: &[
            SliderDef { id: "p0", label: "PFAS GAC EBCT", min: 5.0, max: 22.0, step: 0.5, unit: " min", decimals: 1 },
            SliderDef { id: "p1", label: "DPR & Storage Capacity", min: 6.0, max: 42.0, step: 1.0, unit: " MGD", decimals: 0 },
            SliderDef { id: "p2", label: "AWWA Regional Trunk", min: 20.0, max: 54.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p3", label: "Wildfire Turbidity & LSLR", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "co_wise_front_range",
        title: "Denver & South Metro WISE Conjunctive Reuse & LSLR",
        desc: "WISE conjunctive reuse supply, AWWA trunk, Denver block LSLR horizon, and xeriscape/AMI.",
        sliders: &[
            SliderDef { id: "p0", label: "WISE Conjunctive Reuse", min: 8.0, max: 50.0, step: 1.0, unit: " MGD", decimals: 0 },
            SliderDef { id: "p1", label: "AWWA WISE Trunk", min: 24.0, max: 60.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p2", label: "Block LSLR Horizon", min: 5.0, max: 18.0, step: 0.5, unit: " yr", decimals: 1 },
            SliderDef { id: "p3", label: "Xeriscape & AMI Metering", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "ct_fairfield_swrp",
        title: "Connecticut Fairfield Southwest Regional Pipeline (SWRP)",
        desc: "Regional surface-water transfer, pooled PFAS GAC, AWWA SWRP trunk, and coastal conservation.",
        sliders: &[
            SliderDef { id: "p0", label: "SWRP Regional Transfer", min: 4.0, max: 28.0, step: 0.5, unit: " MGD", decimals: 1 },
            SliderDef { id: "p1", label: "Pooled PFAS GAC EBCT", min: 5.0, max: 22.0, step: 0.5, unit: " min", decimals: 1 },
            SliderDef { id: "p2", label: "SWRP Trunk Diameter", min: 20.0, max: 54.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p3", label: "Coastal Conservation", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "ct_north_central_wucc",
        title: "Connecticut North Central WUCC & MDC Wheeling",
        desc: "MDC surplus wheeling, core PFAS GAC, WUCC interconnect pipe, and micro-system consolidation.",
        sliders: &[
            SliderDef { id: "p0", label: "MDC Surplus Wheeling", min: 2.0, max: 24.0, step: 0.5, unit: " MGD", decimals: 1 },
            SliderDef { id: "p1", label: "Core PFAS GAC EBCT", min: 5.0, max: 22.0, step: 0.5, unit: " min", decimals: 1 },
            SliderDef { id: "p2", label: "WUCC Interconnect Trunk", min: 14.0, max: 48.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p3", label: "Micro-System Consolidation", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "fl_atlantic_coastal_ro",
        title: "Southeast Florida Atlantic Coastal Brackish RO & Hurricane Reuse",
        desc: "Brackish Floridan RO share (saltwater intrusion), PFAS GAC, regional trunk, and hurricane reuse.",
        sliders: &[
            SliderDef { id: "p0", label: "Brackish Floridan RO Share", min: 8.0, max: 78.0, step: 2.0, unit: "%", decimals: 0 },
            SliderDef { id: "p1", label: "PFAS GAC EBCT", min: 5.0, max: 24.0, step: 0.5, unit: " min", decimals: 1 },
            SliderDef { id: "p2", label: "Regional Intertie Trunk", min: 30.0, max: 66.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p3", label: "Hurricane Hardening & Reuse", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "fl_tampa_central_cfwi",
        title: "Tampa Bay & Central Florida CFWI Alternative Supply",
        desc: "Alternative surface/desal supply, ozone+GAC polishing, AWWA trunk, and reclaimed reservoir storage.",
        sliders: &[
            SliderDef { id: "p0", label: "Alternative Supply", min: 10.0, max: 48.0, step: 1.0, unit: " MGD", decimals: 0 },
            SliderDef { id: "p1", label: "Ozone + GAC EBCT", min: 5.0, max: 22.0, step: 0.5, unit: " min", decimals: 1 },
            SliderDef { id: "p2", label: "AWWA CFWI Trunk", min: 24.0, max: 60.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p3", label: "Reclaimed Reservoir Storage", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "in_central_citizens",
        title: "Central Indiana Citizens Regional Hub & LSLR",
        desc: "Suburban wholesale transfer, trunk sizing, block LSLR pace, and reservoir/AMI conservation.",
        sliders: &[
            SliderDef { id: "p0", label: "Suburban Wholesale Transfer", min: 6.0, max: 34.0, step: 1.0, unit: " MGD", decimals: 0 },
            SliderDef { id: "p1", label: "Wholesale Trunk Diameter", min: 20.0, max: 60.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p2", label: "Block LSLR Pace", min: 40.0, max: 105.0, step: 2.0, unit: "%", decimals: 0 },
            SliderDef { id: "p3", label: "Reservoir & AMI Level", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "in_northern_great_lakes",
        title: "Northern Indiana Great Lakes Compact & South Bend PFAS",
        desc: "Lake Michigan wholesale trunk, South Bend IX+GAC, northern LSLR pace, and Compact return/DMA.",
        sliders: &[
            SliderDef { id: "p0", label: "Wholesale Trunk Diameter", min: 14.0, max: 48.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p1", label: "South Bend IX+GAC EBCT", min: 5.0, max: 24.0, step: 0.5, unit: " min", decimals: 1 },
            SliderDef { id: "p2", label: "Northern Block LSLR Pace", min: 40.0, max: 105.0, step: 2.0, unit: "%", decimals: 0 },
            SliderDef { id: "p3", label: "Compact Return & DMA", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "la_new_orleans",
        title: "New Orleans SWBNO: Coupled 64%-NRW, PFAS, Saltwater Wedge & Hurricane Power",
        desc: "Fixing 64% NRW first shrinks SWBNO GAC sizing and pairs with Jefferson intertie & hurricane power.",
        sliders: &[
            SliderDef { id: "p0", label: "DMA Leak/NRW Coverage", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
            SliderDef { id: "p1", label: "Post-Leak GAC EBCT", min: 5.0, max: 22.0, step: 0.5, unit: " min", decimals: 1 },
            SliderDef { id: "p2", label: "Jefferson Intertie Trunk", min: 16.0, max: 60.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p3", label: "Hurricane Backup Power", min: 0.0, max: 32.0, step: 1.0, unit: " MW", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "la_parish_dbp",
        title: "Louisiana Rural Parish DBP & Water-Age Consolidation",
        desc: "Precursor GAC contact, consolidation trunk diameter, and chloramine booster mixing.",
        sliders: &[
            SliderDef { id: "p0", label: "Precursor GAC EBCT", min: 4.0, max: 22.0, step: 0.5, unit: " min", decimals: 1 },
            SliderDef { id: "p1", label: "Consolidation Trunk", min: 12.0, max: 42.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p2", label: "Chloramine Booster Mix", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "nh_seacoast_pfas",
        title: "New Hampshire Seacoast PFAS (Pease/Portsmouth) & Coastal Aquifer",
        desc: "Dual IX+GAC contact, regional interconnect MGD & pipe size, and coastal wellhead resting.",
        sliders: &[
            SliderDef { id: "p0", label: "Dual IX+GAC EBCT", min: 5.0, max: 22.0, step: 0.5, unit: " min", decimals: 1 },
            SliderDef { id: "p1", label: "Seacoast Interconnect Flow", min: 1.5, max: 8.0, step: 0.25, unit: " MGD", decimals: 2 },
            SliderDef { id: "p2", label: "Interconnect Trunk", min: 10.0, max: 32.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p3", label: "Coastal Wellhead Resting", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "nh_southern_snhrwp",
        title: "Southern New Hampshire Regional Water Project (SNHRWP) Phase 2",
        desc: "Manchester Massabesic Phase-2 expansion, trunk size, PFAS GAC, and collector AMI.",
        sliders: &[
            SliderDef { id: "p0", label: "SNHRWP Phase-2 Supply", min: 3.0, max: 12.0, step: 0.5, unit: " MGD", decimals: 1 },
            SliderDef { id: "p1", label: "SNHRWP Trunk Diameter", min: 14.0, max: 42.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p2", label: "PFAS GAC EBCT", min: 5.0, max: 22.0, step: 0.5, unit: " min", decimals: 1 },
            SliderDef { id: "p3", label: "Collector & AMI Level", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "nj_passaic_pfas",
        title: "Northern New Jersey Passaic Valley & Wanaque PFAS Hub",
        desc: "Wanaque surface blending, shared GAC contact, interconnect pipe, and regional carbon regeneration.",
        sliders: &[
            SliderDef { id: "p0", label: "Wanaque Surface Blend", min: 0.0, max: 68.0, step: 2.0, unit: " MGD", decimals: 0 },
            SliderDef { id: "p1", label: "Shared GAC EBCT", min: 5.0, max: 24.0, step: 0.5, unit: " min", decimals: 1 },
            SliderDef { id: "p2", label: "Interconnect Trunk", min: 20.0, max: 66.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p3", label: "Regional Carbon Regen Share", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "nj_trenton_mercer",
        title: "Trenton Water Works & Mercer Regional Loop, Storage & LSLR",
        desc: "GAC contact, regional loop diameter, covered storage/SCADA, and LSLR acceleration pace.",
        sliders: &[
            SliderDef { id: "p0", label: "PFAS/DBP GAC EBCT", min: 4.0, max: 22.0, step: 0.5, unit: " min", decimals: 1 },
            SliderDef { id: "p1", label: "Mercer Loop Diameter", min: 12.0, max: 42.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p2", label: "Covered Storage & SCADA", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
            SliderDef { id: "p3", label: "Block LSLR Pace", min: 35.0, max: 115.0, step: 2.0, unit: "%", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "nm_middle_rio_grande",
        title: "New Mexico Middle Rio Grande (Albuquerque & Santa Fe) Reuse & Arsenic",
        desc: "Conjunctive reuse/ASR, intertie pipe, ferric arsenic adsorption EBCT, and xeriscape/GWR cure.",
        sliders: &[
            SliderDef { id: "p0", label: "Conjunctive Reuse / ASR", min: 6.0, max: 36.0, step: 1.0, unit: " MGD", decimals: 0 },
            SliderDef { id: "p1", label: "Rio Grande Intertie Trunk", min: 16.0, max: 48.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p2", label: "Arsenic Adsorption EBCT", min: 3.0, max: 20.0, step: 0.5, unit: " min", decimals: 1 },
            SliderDef { id: "p3", label: "Xeriscape & GWR Cure", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "nm_southern_mdwca_brackish",
        title: "Southern New Mexico Brackish RO, Clovis/Roswell PFAS & MDWCA Consolidation",
        desc: "PFAS GAC EBCT, brackish RO recovery, regional trunk, and MDWCA circuit-rider compliance.",
        sliders: &[
            SliderDef { id: "p0", label: "PFAS GAC EBCT", min: 5.0, max: 22.0, step: 0.5, unit: " min", decimals: 1 },
            SliderDef { id: "p1", label: "Brackish RO Recovery", min: 65.0, max: 91.0, step: 1.0, unit: "%", decimals: 0 },
            SliderDef { id: "p2", label: "MDWCA Regional Trunk", min: 10.0, max: 36.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p3", label: "MDWCA Circuit-Rider Cure", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "oh_central_sw_corridors",
        title: "Central & Southwest Ohio (Columbus Home Rd, Dayton & Cincinnati)",
        desc: "Columbus Home Road plant sizing, pooled GAC+IX, wholesale trunk, and reservoir/AMI conservation.",
        sliders: &[
            SliderDef { id: "p0", label: "Home Road Plant Capacity", min: 38.0, max: 82.0, step: 1.0, unit: " MGD", decimals: 0 },
            SliderDef { id: "p1", label: "Pooled GAC+IX EBCT", min: 6.0, max: 24.0, step: 0.5, unit: " min", decimals: 1 },
            SliderDef { id: "p2", label: "Wholesale Trunk Diameter", min: 30.0, max: 66.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p3", label: "Reservoir & AMI Level", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "oh_lake_erie_corridor",
        title: "Lake Erie Corridor (Cleveland, Toledo & Akron): Microcystin HAB & LSLR",
        desc: "Ozone+BAC algal-toxin polishing, block LSLR pace, regional interconnect, and HAB intake telemetry.",
        sliders: &[
            SliderDef { id: "p0", label: "Ozone + BAC EBCT", min: 5.0, max: 22.0, step: 0.5, unit: " min", decimals: 1 },
            SliderDef { id: "p1", label: "Block LSLR Pace", min: 40.0, max: 105.0, step: 2.0, unit: "%", decimals: 0 },
            SliderDef { id: "p2", label: "Lake Erie Interconnect", min: 20.0, max: 54.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p3", label: "HAB Intake Telemetry", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "pa_se_delaware_pfas",
        title: "Southeast Pennsylvania & Delaware Valley PFAS & Salt-Line Hub",
        desc: "Pooled GAC+IX contact, regional wholesale export, trunk diameter, and salt-line/LSLR protection.",
        sliders: &[
            SliderDef { id: "p0", label: "Pooled GAC+IX EBCT", min: 5.0, max: 24.0, step: 0.5, unit: " min", decimals: 1 },
            SliderDef { id: "p1", label: "Regional Wholesale Export", min: 12.0, max: 62.0, step: 1.0, unit: " MGD", decimals: 0 },
            SliderDef { id: "p2", label: "Delaware Valley Trunk", min: 30.0, max: 66.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p3", label: "Salt-Line & LSLR Protection", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "pa_western_three_rivers",
        title: "Western Pennsylvania Three Rivers (PWSA): Clearwell, DMA Leaks & LSLR",
        desc: "Hardened clearwell storage, regional trunk, DMA/PRV leak cuts, and accelerated LSLR+OCCT.",
        sliders: &[
            SliderDef { id: "p0", label: "Clearwell Storage", min: 12.0, max: 50.0, step: 1.0, unit: " MG", decimals: 0 },
            SliderDef { id: "p1", label: "Three Rivers Trunk", min: 20.0, max: 54.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p2", label: "DMA & PRV Leak Control", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
            SliderDef { id: "p3", label: "Block LSLR + OCCT Pace", min: 40.0, max: 105.0, step: 2.0, unit: "%", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "ri_island_northern",
        title: "Rhode Island Aquidneck Island & Northern Corridors (TTHM & PFAS)",
        desc: "BAC+GAC DBP/PFAS polishing, interconnect diameter, mainland backup flow, and tank mixing/LSLR.",
        sliders: &[
            SliderDef { id: "p0", label: "BAC + GAC EBCT", min: 5.0, max: 22.0, step: 0.5, unit: " min", decimals: 1 },
            SliderDef { id: "p1", label: "Interconnect Trunk", min: 12.0, max: 36.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p2", label: "Mainland Backup Supply", min: 1.5, max: 11.0, step: 0.5, unit: " MGD", decimals: 1 },
            SliderDef { id: "p3", label: "Tank Mixing & LSLR", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "ri_scituate_lslr",
        title: "Providence Scituate Reservoir LSLR & Kent County Tie-In",
        desc: "Full block LSLR pace, Scituate-to-Kent PFAS shift, tie-in pipe diameter, and corrosion control.",
        sliders: &[
            SliderDef { id: "p0", label: "Block LSLR Pace", min: 35.0, max: 105.0, step: 2.0, unit: "%", decimals: 0 },
            SliderDef { id: "p1", label: "Scituate-to-Kent Shift", min: 0.0, max: 10.5, step: 0.5, unit: " MGD", decimals: 1 },
            SliderDef { id: "p2", label: "Kent Tie-In Diameter", min: 12.0, max: 36.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p3", label: "Corrosion Control Stability", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "wi_inland_pfas_fox_valley",
        title: "Wisconsin Inland PFAS (La Crosse/French Island, Wausau & Fox Valley)",
        desc: "Central IX+GAC contact, collector pipe, French Island/OCCT remediation, and central regen share.",
        sliders: &[
            SliderDef { id: "p0", label: "IX + GAC EBCT", min: 5.0, max: 24.0, step: 0.5, unit: " min", decimals: 1 },
            SliderDef { id: "p1", label: "Collector Trunk Diameter", min: 14.0, max: 42.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p2", label: "French Island & OCCT Cure", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
            SliderDef { id: "p3", label: "Central Carbon Regen Share", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "wi_milwaukee_great_lakes",
        title: "Milwaukee Great Lakes Wholesale Hub, Block LSLR & Waukesha Return",
        desc: "Lake Michigan wholesale expansion, trunk diameter, Milwaukee LSLR pace, and Compact return/AMI.",
        sliders: &[
            SliderDef { id: "p0", label: "Regional Wholesale Supply", min: 6.0, max: 32.0, step: 1.0, unit: " MGD", decimals: 0 },
            SliderDef { id: "p1", label: "Wholesale Trunk Diameter", min: 20.0, max: 54.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p2", label: "Block LSLR Pace", min: 40.0, max: 105.0, step: 2.0, unit: "%", decimals: 0 },
            SliderDef { id: "p3", label: "Compact Return & AMI", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "wv_kanawha",
        title: "West Virginia Kanawha Valley: Elk River Backup, 40%-Loss PSDs & TTHM",
        desc: "Redundant backup intake, mountain trunk diameter, PSD DMA/PRV leak cuts, and TTHM control.",
        sliders: &[
            SliderDef { id: "p0", label: "Backup Spill Intake", min: 0.0, max: 48.0, step: 1.0, unit: " MGD", decimals: 0 },
            SliderDef { id: "p1", label: "Mountain Trunk Diameter", min: 8.0, max: 36.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p2", label: "PSD DMA / PRV Leak Control", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
            SliderDef { id: "p3", label: "Outer-PSD TTHM Control", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "wv_ohio_pfas",
        title: "West Virginia Mid-Ohio Valley Regional PFAS GAC Hub",
        desc: "Shared regional GAC EBCT, thermal carbon regeneration cycle, and treated export pipe size.",
        sliders: &[
            SliderDef { id: "p0", label: "Peak GAC EBCT", min: 5.0, max: 24.0, step: 0.5, unit: " min", decimals: 1 },
            SliderDef { id: "p1", label: "Carbon Regen Interval", min: 4.0, max: 24.0, step: 0.5, unit: " mo", decimals: 1 },
            SliderDef { id: "p2", label: "Export Pipe Diameter", min: 8.0, max: 24.0, step: 2.0, unit: "\"", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "wy_central_basin_jpa",
        title: "Wyoming Central Basin JPA (Casper/Riverton/Wind River PFAS & Turbidity)",
        desc: "Regional JPA trunk, Riverton IX+GAC EBCT, shared operator/SCADA pool, and basin conservation.",
        sliders: &[
            SliderDef { id: "p0", label: "JPA Trunk Diameter", min: 10.0, max: 36.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p1", label: "Riverton IX+GAC EBCT", min: 5.0, max: 24.0, step: 0.5, unit: " min", decimals: 1 },
            SliderDef { id: "p2", label: "JPA Operator & SCADA Pool", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
            SliderDef { id: "p3", label: "Basin Conservation & Reuse", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
        ],
    },
    BespokeMeta {
        model_id: "wy_cheyenne_i80",
        title: "Wyoming Cheyenne / Laramie I-80 Corridor: Arid Use, LSLR & Drought Storage",
        desc: "Regional trunk sizing, arid xeriscape/AMI conservation, LSLR pace, and drought storage buffer.",
        sliders: &[
            SliderDef { id: "p0", label: "I-80 Trunk Diameter", min: 12.0, max: 42.0, step: 2.0, unit: "\"", decimals: 0 },
            SliderDef { id: "p1", label: "Arid Conservation & AMI", min: 0.0, max: 100.0, step: 2.0, unit: "%", decimals: 0 },
            SliderDef { id: "p2", label: "Accelerated LSLR Pace", min: 30.0, max: 105.0, step: 2.0, unit: "%", decimals: 0 },
            SliderDef { id: "p3", label: "Drought Storage Buffer", min: 5.0, max: 70.0, step: 1.0, unit: " MG", decimals: 0 },
        ],
    },
];

macro_rules! eval_bespoke_report {
    ($id:expr, $preset:expr, $rep:expr, $bill_lbl:expr, $bill_val:expr, $bill_sub:expr) => {{
        let checks: Vec<GateCheck> = $rep
            .checks
            .iter()
            .map(|c| GateCheck {
                id: c.id.to_string(),
                name: c.name.to_string(),
                is_holdout: c.is_holdout,
                actual: c.actual,
                threshold: c.threshold,
                op: c.op,
                unit: c.unit,
                passed: c.passed,
                note: c.note.clone(),
            })
            .collect();
        let n = $rep.nominal;
        format_eval_json(
            $id,
            n.capex_m,
            $preset.baseline_capex_m,
            n.npv_m,
            n.stressed_npv_m,
            $preset.baseline_npv_m,
            $bill_lbl,
            &$bill_val,
            &$bill_sub,
            &checks,
        )
    }};
}

fn eval_bespoke_json(b_idx: usize, p0: f64, p1: f64, p2: f64, p3: f64) -> String {
    let meta = &BESPOKE_META[b_idx];
    let preset = sandbox_presets::lookup(meta.model_id);
    let f = |v: f64| v / 100.0;

    macro_rules! std_bill {
        ($rep:expr) => {{
            let bv = format!("${:.2}/mo", $rep.nominal.monthly_bill_delta_usd);
            let bs = format!("${:.0}/person capex", $rep.nominal.capex_per_person);
            eval_bespoke_report!(meta.model_id, preset, $rep, "Household Bill", bv, bs)
        }};
    }

    match b_idx {
        0 => std_bill!(bespoke::ak_anchorage_arctic::audit_anchorage_arctic(&Default::default(), bespoke::ak_anchorage_arctic::AnchorageArcticDesign { ship_creek_backup_mgd: p0, pfas_ix_gac_ebct_min: p1, urban_ami_meter_frac: f(p2), arctic_modular_pool_frac: f(p3) })),
        1 => std_bill!(bespoke::ak_fairbanks_pfas::audit_fairbanks_pfas(&Default::default(), bespoke::ak_fairbanks_pfas::FairbanksPfasDesign { trunk_diam_in: p0, insulation_r_val: p1, central_gac_ix_ebct_min: p2, recirc_flow_mgd: p3 })),
        2 => std_bill!(bespoke::co_north_front_pikes_peak::audit_north_front_pikes_peak(&Default::default(), bespoke::co_north_front_pikes_peak::NorthFrontPikesPeakDesign { pfas_gac_ebct_min: p0, dpr_storage_mgd: p1, trunk_diam_in: p2, wildfire_lslr_lvl: f(p3) })),
        3 => std_bill!(bespoke::co_wise_front_range::audit_wise_front_range(&Default::default(), bespoke::co_wise_front_range::WiseFrontRangeDesign { wise_reuse_mgd: p0, trunk_diam_in: p1, lslr_years: p2, xeriscape_ami_lvl: f(p3) })),
        4 => std_bill!(bespoke::ct_fairfield_swrp::audit_fairfield_swrp(&Default::default(), bespoke::ct_fairfield_swrp::FairfieldSwrpDesign { swrp_transfer_mgd: p0, pooled_gac_ebct_min: p1, swrp_diam_in: p2, coastal_conservation_lvl: f(p3) })),
        5 => std_bill!(bespoke::ct_north_central_wucc::audit_north_central_wucc(&Default::default(), bespoke::ct_north_central_wucc::NorthCentralWuccDesign { mdc_wheel_mgd: p0, core_gac_ebct_min: p1, wucc_diam_in: p2, micro_system_absorb_frac: f(p3) })),
        6 => std_bill!(bespoke::fl_atlantic_coastal_ro::audit_atlantic_coastal_ro(&Default::default(), bespoke::fl_atlantic_coastal_ro::AtlanticCoastalRoDesign { brackish_ro_frac: f(p0), gac_ebct_min: p1, trunk_diam_in: p2, hurricane_reuse_lvl: f(p3) })),
        7 => std_bill!(bespoke::fl_tampa_central_cfwi::audit_tampa_central_cfwi(&Default::default(), bespoke::fl_tampa_central_cfwi::TampaCentralCfwiDesign { alt_supply_mgd: p0, ozone_gac_ebct_min: p1, trunk_diam_in: p2, reclaimed_reservoir_lvl: f(p3) })),
        8 => std_bill!(bespoke::in_central_citizens::audit_central_citizens(&Default::default(), bespoke::in_central_citizens::CentralCitizensDesign { suburban_wholesale_mgd: p0, wholesale_trunk_diam_in: p1, lslr_block_pace: f(p2), reservoir_ami_lvl: f(p3) })),
        9 => std_bill!(bespoke::in_northern_great_lakes::audit_northern_great_lakes(&Default::default(), bespoke::in_northern_great_lakes::NorthernGreatLakesDesign { wholesale_diam_in: p0, south_bend_ix_ebct_min: p1, northern_lslr_pace: f(p2), compact_return_dma_lvl: f(p3) })),
        10 => std_bill!(bespoke::la_new_orleans::audit_new_orleans(&Default::default(), bespoke::la_new_orleans::NewOrleansDesign { dma_leak_coverage: f(p0), gac_ebct_min: p1, interconnect_diam_in: p2, backup_power_mw: p3 })),
        11 => {
            let rep = bespoke::la_parish_dbp::audit_parish_dbp(&Default::default(), bespoke::la_parish_dbp::ParishDbpDesign { precursor_gac_ebct_min: p0, trunk_diameter_in: p1, chloramine_mix_lvl: f(p2) });
            let bv = format!("{:.1} ppb TTHM", rep.nominal.outer_tthm_ppb);
            let bs = format!("Age {:.1} d · Residual {:.2} mg/L", rep.nominal.total_water_age_days, rep.nominal.outer_residual_mgl);
            eval_bespoke_report!(meta.model_id, preset, rep, "Outer-Parish TTHM", bv, bs)
        }
        12 => std_bill!(bespoke::nh_seacoast_pfas::audit_seacoast_pfas(&Default::default(), bespoke::nh_seacoast_pfas::SeacoastPfasDesign { dual_ix_gac_ebct_min: p0, interconnect_mgd: p1, interconnect_diam_in: p2, coastal_rest_lvl: f(p3) })),
        13 => std_bill!(bespoke::nh_southern_snhrwp::audit_southern_snhrwp(&Default::default(), bespoke::nh_southern_snhrwp::SouthernSnhrwpDesign { snhrwp_phase2_mgd: p0, trunk_diam_in: p1, gac_ebct_min: p2, collector_ami_lvl: f(p3) })),
        14 => std_bill!(bespoke::nj_passaic_pfas::audit_passaic_pfas(&Default::default(), bespoke::nj_passaic_pfas::PassaicPfasDesign { wanaque_blend_mgd: p0, shared_gac_ebct_min: p1, interconnect_diam_in: p2, regional_regen_share: f(p3) })),
        15 => std_bill!(bespoke::nj_trenton_mercer::audit_trenton_mercer(&Default::default(), bespoke::nj_trenton_mercer::TrentonMercerDesign { gac_ebct_min: p0, loop_diam_in: p1, storage_cover_scada: f(p2), lslr_pace_frac: f(p3) })),
        16 => std_bill!(bespoke::nm_middle_rio_grande::audit_middle_rio_grande(&Default::default(), bespoke::nm_middle_rio_grande::MiddleRioGrandeDesign { reuse_asr_mgd: p0, intertie_diam_in: p1, arsenic_ebct_min: p2, xeriscape_gwr_lvl: f(p3) })),
        17 => std_bill!(bespoke::nm_southern_mdwca_brackish::audit_southern_mdwca_brackish(&Default::default(), bespoke::nm_southern_mdwca_brackish::SouthernMdwcaBrackishDesign { pfas_gac_ebct_min: p0, ro_recovery_frac: f(p1), trunk_diam_in: p2, gwr_circuit_lvl: f(p3) })),
        18 => std_bill!(bespoke::oh_central_sw_corridors::audit_central_sw_corridors(&Default::default(), bespoke::oh_central_sw_corridors::CentralSwCorridorsDesign { home_road_mgd: p0, gac_ix_ebct_min: p1, wholesale_diam_in: p2, reservoir_ami_lvl: f(p3) })),
        19 => std_bill!(bespoke::oh_lake_erie_corridor::audit_lake_erie_corridor(&Default::default(), bespoke::oh_lake_erie_corridor::LakeErieCorridorDesign { ozone_bac_ebct_min: p0, lslr_block_pace: f(p1), interconnect_diam_in: p2, hab_telemetry_lvl: f(p3) })),
        20 => std_bill!(bespoke::pa_se_delaware_pfas::audit_se_delaware_pfas(&Default::default(), bespoke::pa_se_delaware_pfas::SeDelawarePfasDesign { gac_ix_ebct_min: p0, wholesale_export_mgd: p1, trunk_diam_in: p2, salt_lslr_lvl: f(p3) })),
        21 => std_bill!(bespoke::pa_western_three_rivers::audit_western_three_rivers(&Default::default(), bespoke::pa_western_three_rivers::WesternThreeRiversDesign { clearwell_mg: p0, trunk_diam_in: p1, dma_prv_lvl: f(p2), lslr_occt_pace: f(p3) })),
        22 => std_bill!(bespoke::ri_island_northern::audit_island_northern(&Default::default(), bespoke::ri_island_northern::IslandNorthernDesign { bac_gac_ebct_min: p0, interconnect_diam_in: p1, mainland_backup_mgd: p2, tank_mix_lslr_lvl: f(p3) })),
        23 => std_bill!(bespoke::ri_scituate_lslr::audit_scituate_lslr(&Default::default(), bespoke::ri_scituate_lslr::ScituateLslrDesign { lslr_block_pace: f(p0), scituate_kent_shift_mgd: p1, kent_tiein_diam_in: p2, cct_stability_lvl: f(p3) })),
        24 => std_bill!(bespoke::wi_inland_pfas_fox_valley::audit_inland_pfas_fox_valley(&Default::default(), bespoke::wi_inland_pfas_fox_valley::InlandPfasFoxValleyDesign { ix_gac_ebct_min: p0, collector_diam_in: p1, french_island_occt_lvl: f(p2), central_regen_share: f(p3) })),
        25 => std_bill!(bespoke::wi_milwaukee_great_lakes::audit_milwaukee_great_lakes(&Default::default(), bespoke::wi_milwaukee_great_lakes::MilwaukeeGreatLakesDesign { regional_wholesale_mgd: p0, trunk_diam_in: p1, lslr_block_pace: f(p2), compact_return_ami: f(p3) })),
        26 => {
            let rep = bespoke::wv_kanawha::audit_kanawha(&Default::default(), bespoke::wv_kanawha::KanawhaDesign { backup_intake_mgd: p0, trunk_diameter_in: p1, dma_prv_coverage: f(p2), tthm_control_level: f(p3) });
            let bv = format!("${:.2}/mo", rep.nominal.rural_monthly_bill_delta_usd);
            let bs = format!("PSD loss {:.1}% · TTHM {:.1} ppb", rep.nominal.psd_loss_pct, rep.nominal.outer_tthm_ppb);
            eval_bespoke_report!(meta.model_id, preset, rep, "Rural Household Bill", bv, bs)
        }
        27 => {
            let rep = bespoke::wv_ohio_pfas::audit_ohio_pfas(&Default::default(), bespoke::wv_ohio_pfas::GacHubDesign { peak_ebct_min: p0, regen_months: p1, export_pipe_in: p2 });
            let bv = format!("${:.2}/mo", rep.nominal.monthly_om_per_hh_usd);
            let bs = format!("Finished PFOA {:.2} ppt · ${:.0}/p", rep.nominal.finished_pfoa_ppt, rep.nominal.capex_per_person);
            eval_bespoke_report!(meta.model_id, preset, rep, "Monthly O&M / HH", bv, bs)
        }
        28 => std_bill!(bespoke::wy_central_basin_jpa::audit_central_basin_jpa(&Default::default(), bespoke::wy_central_basin_jpa::CentralBasinJpaDesign { jpa_trunk_diam_in: p0, riverton_ix_gac_ebct_min: p1, jpa_operator_scada_frac: f(p2), basin_cons_reuse_frac: f(p3) })),
        29 => std_bill!(bespoke::wy_cheyenne_i80::audit_cheyenne_i80(&Default::default(), bespoke::wy_cheyenne_i80::CheyenneI80Design { trunk_diam_in: p0, arid_conservation_lvl: f(p1), lslr_accel_pace: f(p2), drought_buffer_mg: p3 })),
        _ => "{\"error\":\"unknown bespoke index\"}".to_string(),
    }
}

/// Total number of non-Minnesota L4 corridors registered in the live WASM sandbox (102).
pub fn corridor_count() -> u32 {
    TOTAL_CORRIDORS as u32
}

/// Metadata + slider definitions + verified Certified/Naive presets JSON for corridor `idx`.
pub fn corridor_meta_json(idx: u32) -> String {
    let i = idx as usize;
    let specs = states::all_specs();
    if i < specs.len() {
        spec_meta_json(&specs[i])
    } else if i < specs.len() + BESPOKE_META.len() {
        let m = &BESPOKE_META[i - specs.len()];
        let preset = sandbox_presets::lookup(m.model_id);
        let n = m.sliders.len();
        format_meta_json(m.model_id, m.title, m.desc, m.sliders, &preset.certified[..n], &preset.naive[..n], None)
    } else {
        "{\"error\":\"corridor index out of range\"}".to_string()
    }
}

/// Live physics & Goodhart Gate evaluation JSON for corridor `idx` at slider values `p0..p4`.
pub fn eval_corridor_json(idx: u32, p0: f64, p1: f64, p2: f64, p3: f64, p4: f64) -> String {
    let i = idx as usize;
    let specs = states::all_specs();
    if i < specs.len() {
        eval_spec_json(&specs[i], p0, p1, p2, p3, p4)
    } else if i < specs.len() + BESPOKE_META.len() {
        eval_bespoke_json(i - specs.len(), p0, p1, p2, p3)
    } else {
        "{\"error\":\"corridor index out of range\"}".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn extract_preset_vals(meta_json: &str, preset_idx: usize) -> [f64; 5] {
        // Lightweight zero-dep extractor for tests: grabs the Nth `"vals":{...}` object.
        let mut cursor = meta_json;
        for _ in 0..=preset_idx {
            let pos = cursor.find("\"vals\":{").expect("preset vals present");
            cursor = &cursor[pos + 8..];
        }
        let end = cursor.find('}').expect("closing brace");
        let body = &cursor[..end];
        let mut out = [0.0; 5];
        for pair in body.split(',') {
            let mut it = pair.split(':');
            let k = it.next().unwrap_or("").trim().trim_matches('"');
            let v: f64 = it.next().unwrap_or("0").trim().parse().unwrap_or(0.0);
            match k {
                "p0" => out[0] = v,
                "p1" => out[1] = v,
                "p2" => out[2] = v,
                "p3" => out[3] = v,
                "p4" => out[4] = v,
                _ => {}
            }
        }
        out
    }

    #[test]
    fn all_102_corridors_pass_certified_and_fail_naive_in_sandbox() {
        assert_eq!(corridor_count(), 102);
        assert_eq!(states::all_specs().len(), ENGINE_COUNT);
        assert_eq!(BESPOKE_META.len(), BESPOKE_COUNT);

        let mut ids = std::collections::HashSet::new();
        for idx in 0..corridor_count() {
            let meta = corridor_meta_json(idx);
            assert!(meta.starts_with("{\"id\":\""), "bad meta for idx {idx}");
            let id_end = meta[7..].find('"').unwrap() + 7;
            let model_id = &meta[7..id_end];
            assert!(ids.insert(model_id.to_string()), "duplicate model_id {model_id}");

            let cert = extract_preset_vals(&meta, 0);
            let cert_json = eval_corridor_json(idx, cert[0], cert[1], cert[2], cert[3], cert[4]);
            assert!(
                cert_json.contains("\"passed\":true"),
                "Certified preset FAILED in sandbox for {model_id} (idx {idx}) with {cert:?}: {cert_json}"
            );

            let naive = extract_preset_vals(&meta, 1);
            let naive_json = eval_corridor_json(idx, naive[0], naive[1], naive[2], naive[3], naive[4]);
            assert!(
                naive_json.contains("\"passed\":false"),
                "Naive preset unexpectedly PASSED in sandbox for {model_id} (idx {idx}) with {naive:?}: {naive_json}"
            );
        }
        assert_eq!(ids.len(), 102);
    }
}
