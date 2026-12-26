//! Zero-drift Rust -> WASM live physics & Goodhart Gate evaluator.
//!
//! Imports the exact physical solvers and independent Goodhart Gate auditors
//! from all five verified `models/*` workspace crates (`st_paul_upgrade`,
//! `interconnect`, `east_metro`, `northeast_metro`, `joint_powers`) with
//! zero duplicated equations, zero `unsafe` code, and zero JS toolchain deps.
//!
//! Browser JS calls any `eval_*` export, which writes compact UTF-8 JSON into
//! a static output buffer and returns its byte length; JS then reads the slice
//! from linear memory at `(out_ptr(), len)`.

#![deny(unsafe_op_in_unsafe_fn)]

use std::fmt::Write as _;
use std::sync::Mutex;

use american_water_east_metro::{
    AWWA_TRUNK_DIAMETERS_IN, BackboneDesign, BackboneParams, Coalition, EastMetroGoodhartGate,
};
use american_water_interconnect::{
    DesignVars, GoodhartGate, QualityPolicy, SiteParams, eval_standalone_baseline,
};
use american_water_joint_powers::{CASES, JointPowersGoodhartGate, PlantDesign, ProcessParams};
use american_water_northeast_metro::{
    NeCorridor, NeDesign, NeMetroGoodhartGate, NeMetroParams,
};
use american_water_st_paul_upgrade::{StPaulDesign, StPaulGoodhartGate, StPaulParams};

static OUT_BUF: Mutex<Vec<u8>> = Mutex::new(Vec::new());

fn store_json(s: String) -> usize {
    let mut guard = OUT_BUF.lock().unwrap_or_else(|e| e.into_inner());
    *guard = s.into_bytes();
    guard.len()
}

/// Pointer to the start of the most recent UTF-8 JSON output buffer in WASM linear memory.
#[unsafe(no_mangle)]
pub extern "C" fn out_ptr() -> *const u8 {
    let guard = OUT_BUF.lock().unwrap_or_else(|e| e.into_inner());
    guard.as_ptr()
}

/// Byte length of the most recent UTF-8 JSON output buffer.
#[unsafe(no_mangle)]
pub extern "C" fn out_len() -> usize {
    let guard = OUT_BUF.lock().unwrap_or_else(|e| e.into_inner());
    guard.len()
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

fn num_or_zero(v: f64) -> f64 {
    if v.is_finite() { v } else { 0.0 }
}

struct CheckRow<'a> {
    id: &'a str,
    name: &'a str,
    is_holdout: bool,
    actual: f64,
    threshold: f64,
    op: &'a str,
    unit: &'a str,
    passed: bool,
    note: &'a str,
}

fn append_checks(out: &mut String, checks: &[CheckRow<'_>]) {
    out.push_str("\"checks\":[");
    for (i, c) in checks.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(
            out,
            "{{\"id\":{},\"name\":{},\"holdout\":{},\"actual\":{:.3},\"threshold\":{:.3},\"op\":{},\"unit\":{},\"passed\":{},\"note\":{}}}",
            json_esc(c.id),
            json_esc(c.name),
            c.is_holdout,
            num_or_zero(c.actual),
            num_or_zero(c.threshold),
            json_esc(c.op),
            json_esc(c.unit),
            c.passed,
            json_esc(c.note),
        );
    }
    out.push(']');
}

// =========================================================================
// 1. St. Paul (SPRWS) to Global Best-in-Class (`models/st_paul_upgrade`)
// =========================================================================

#[allow(clippy::too_many_arguments)]
pub fn eval_st_paul_json(
    lsl_rate_per_yr: f64,
    interim_pou_pct: f64,
    gac_ebct_min: f64,
    gac_regen_years: f64,
    dma_pct: f64,
    main_renewal_mi_yr: f64,
    lsl_grant_pct: f64,
    regional_export_mgd: f64,
) -> String {
    let params = StPaulParams {
        lsl_grant_share: (lsl_grant_pct / 100.0).clamp(0.0, 1.0),
        regional_export_mgd: regional_export_mgd.clamp(0.0, 35.0),
        ..Default::default()
    };

    let design = StPaulDesign {
        lsl_rate_per_yr: lsl_rate_per_yr.clamp(800.0, 4_500.0),
        interim_pou_coverage: (interim_pou_pct / 100.0).clamp(0.0, 1.0),
        gac_ebct_min: gac_ebct_min.clamp(0.0, 22.0),
        gac_regen_years: gac_regen_years.clamp(0.4, 4.0),
        dma_sensor_coverage: (dma_pct / 100.0).clamp(0.0, 1.0),
        main_renewal_mi_yr: main_renewal_mi_yr.clamp(4.0, 26.0),
    };

    let rep = StPaulGoodhartGate::audit(&params, "Live St. Paul Sandbox", design);
    let n = rep.nominal;
    let checks: Vec<CheckRow<'_>> = rep
        .checks
        .iter()
        .map(|c| CheckRow {
            id: c.id,
            name: c.name,
            is_holdout: c.is_holdout,
            actual: c.actual,
            threshold: c.threshold,
            op: c.op,
            unit: c.unit,
            passed: c.passed,
            note: &c.note,
        })
        .collect();

    let mut out = String::with_capacity(2048);
    let _ = write!(
        out,
        "{{\"model\":\"st_paul\",\"passed\":{},\"passed_count\":{},\"total_checks\":{},\"kpis\":[{{\"label\":\"Net Household Bill\",\"value\":\"${:.2}/mo\",\"sub\":\"After {:.0}% LSLR grant + {:.0} MGD sharing\"}},{{\"label\":\"Non-Lead Modernization\",\"value\":\"${:.1}M\",\"sub\":\"${:.0}/person (GAC ${:.1}M + Grid ${:.1}M)\"}},{{\"label\":\"Total Program Capex\",\"value\":\"${:.1}M\",\"sub\":\"Incl. ${:.1}M Lead Free SPRWS ({:.1} yr)\"}},{{\"label\":\"Tap & Leaks\",\"value\":\"{:.2} ppt · {:.2}%\",\"sub\":\"Lead {:.1} ppb · TTHM {:.1} ppb · {:.1} brk/100mi\"}}],\"bars\":[{{\"label\":\"Lead 90th (ppb)\",\"now\":8.0,\"val\":{:.2},\"bar\":5.0,\"bar_lbl\":\"NL 5\"}},{{\"label\":\"Sum-4-PFAS (ppt)\",\"now\":3.38,\"val\":{:.2},\"bar\":2.0,\"bar_lbl\":\"DK 2\"}},{{\"label\":\"TTHM (ppb)\",\"now\":33.6,\"val\":{:.2},\"bar\":25.0,\"bar_lbl\":\"NL 25\"}},{{\"label\":\"Water Loss (%)\",\"now\":9.7,\"val\":{:.2},\"bar\":6.5,\"bar_lbl\":\"NL 6.5%\"}}],",
        rep.passed(),
        rep.passed_count(),
        rep.checks.len(),
        n.monthly_bill_impact_usd,
        lsl_grant_pct.clamp(0.0, 100.0),
        params.regional_export_mgd,
        n.non_lead_capex_m,
        n.non_lead_per_person_usd,
        n.gac_capex_m,
        n.leak_grid_capex_m,
        n.total_program_capex_m,
        n.lsl_capex_m,
        n.lsl_completion_years,
        n.finished_sum4_pfas_ppt,
        n.water_loss_pct,
        n.post_program_lead_90th_ppb,
        n.finished_tthm_ppb,
        n.breaks_per_100mi_yr,
        n.post_program_lead_90th_ppb,
        n.finished_sum4_pfas_ppt,
        n.finished_tthm_ppb,
        n.water_loss_pct,
    );
    append_checks(&mut out, &checks);
    out.push('}');
    out
}

#[allow(clippy::too_many_arguments)]
#[unsafe(no_mangle)]
pub extern "C" fn eval_st_paul(
    lsl_rate_per_yr: f64,
    interim_pou_pct: f64,
    gac_ebct_min: f64,
    gac_regen_years: f64,
    dma_pct: f64,
    main_renewal_mi_yr: f64,
    lsl_grant_pct: f64,
    regional_export_mgd: f64,
) -> usize {
    store_json(eval_st_paul_json(
        lsl_rate_per_yr,
        interim_pou_pct,
        gac_ebct_min,
        gac_regen_years,
        dma_pct,
        main_renewal_mi_yr,
        lsl_grant_pct,
        regional_export_mgd,
    ))
}

// =========================================================================
// 2. South St. Paul <-> SPRWS Interconnect (`models/interconnect`)
// =========================================================================

pub fn eval_interconnect_json(
    wholesale_usd_per_kgal: f64,
    pipe_diam_in: f64,
    booster_head_ft: f64,
    sprws_share_pct: f64,
    policy_idx: u32,
) -> String {
    let site = SiteParams::south_st_paul(wholesale_usd_per_kgal.clamp(0.25, 8.0));
    let policy = match policy_idx {
        0 => QualityPolicy::EpaLegal2029,
        _ => QualityPolicy::GlobalBestInClass,
    };
    let design = DesignVars {
        diameter_in: pipe_diam_in.clamp(6.0, 30.0),
        booster_head_ft: booster_head_ft.clamp(10.0, 240.0),
        sprws_share: (sprws_share_pct / 100.0).clamp(0.05, 1.0),
    };
    let rep = GoodhartGate::new(policy).audit(&site, design);
    let base = eval_standalone_baseline(&site);
    let npv_m = rep.costs.total_npv_usd / 1_000_000.0;
    let capex_m = rep.costs.total_capex_usd / 1_000_000.0;
    let base_inc_m = base.incremental_npv_usd / 1_000_000.0;
    let base_all_m = base.all_in_npv_usd / 1_000_000.0;
    let delta_inc_m = npv_m - base_inc_m;
    let verdict_sub = if delta_inc_m <= 0.0 {
        format!("Saves ${:.1}M vs. ${:.1}M standalone PFAS", -delta_inc_m, base_inc_m)
    } else {
        format!("+${:.1}M over ${:.1}M standalone PFAS", delta_inc_m, base_inc_m)
    };

    let checks: Vec<CheckRow<'_>> = rep
        .checks
        .iter()
        .map(|c| CheckRow {
            id: c.id,
            name: c.name,
            is_holdout: c.is_holdout,
            actual: c.actual,
            threshold: c.threshold,
            op: c.op,
            unit: c.unit,
            passed: c.passed,
            note: &c.note,
        })
        .collect();

    let mut out = String::with_capacity(2048);
    let _ = write!(
        out,
        "{{\"model\":\"interconnect\",\"passed\":{},\"passed_count\":{},\"total_checks\":{},\"kpis\":[{{\"label\":\"20-Year Interconnect NPV\",\"value\":\"${:.2}M\",\"sub\":{}}},{{\"label\":\"Interconnect Capex\",\"value\":\"${:.2}M\",\"sub\":\"{:.0}\\\" main + {:.0} ft N+1 booster + corrosion\"}},{{\"label\":\"Blended Tap Quality\",\"value\":\"{:.2} ppt PFAS\",\"sub\":\"PFOA {:.2} ppt · Alpha {:.1} pCi/L ({:.0}% SPRWS)\"}},{{\"label\":\"Fire Flow Holdout (Yr-20)\",\"value\":\"{:.1} psi\",\"sub\":\"Min >= 20 psi (Ten States) · Vel {:.2} ft/s\"}}],\"bars\":[{{\"label\":\"Interconnect 20-yr NPV ($M)\",\"now\":{:.2},\"val\":{:.2},\"bar\":{:.2},\"bar_lbl\":\"Incr ${:.1}M\"}},{{\"label\":\"vs. All-In Standalone ($M)\",\"now\":{:.2},\"val\":{:.2},\"bar\":{:.2},\"bar_lbl\":\"All-In ${:.1}M\"}}],",
        rep.passed(),
        rep.passed_count(),
        rep.checks.len(),
        npv_m,
        json_esc(&verdict_sub),
        capex_m,
        design.diameter_in,
        design.booster_head_ft,
        rep.quality.sum4_pfas_ppt,
        rep.quality.pfoa_ppt,
        rep.quality.gross_alpha_pci_l,
        design.sprws_share * 100.0,
        rep.fire_aged_sag_hyd.delivery_psi_hw,
        rep.peak_aged_hyd.velocity_ft_s,
        base_all_m.max(npv_m),
        npv_m,
        base_inc_m,
        base_inc_m,
        base_all_m.max(npv_m),
        npv_m,
        base_all_m,
        base_all_m,
    );
    append_checks(&mut out, &checks);
    out.push('}');
    out
}

#[unsafe(no_mangle)]
pub extern "C" fn eval_interconnect(
    wholesale_usd_per_kgal: f64,
    pipe_diam_in: f64,
    booster_head_ft: f64,
    sprws_share_pct: f64,
    policy_idx: u32,
) -> usize {
    store_json(eval_interconnect_json(
        wholesale_usd_per_kgal,
        pipe_diam_in,
        booster_head_ft,
        sprws_share_pct,
        policy_idx,
    ))
}

// =========================================================================
// 3. East Metro 3M Plume 5-City Backbone (`models/east_metro`)
// =========================================================================

fn snap_awwa(d: f64) -> f64 {
    AWWA_TRUNK_DIAMETERS_IN
        .iter()
        .copied()
        .min_by(|a, b| (a - d).abs().total_cmp(&(b - d).abs()))
        .unwrap_or(24.0)
}

pub fn eval_east_metro_json(
    coalition_idx: u32,
    wholesale_usd_per_kgal: f64,
    peak_backbone_pct: f64,
    main_booster_ft: f64,
    pipe_size_offset_in: f64,
) -> String {
    let coalition = match coalition_idx {
        0 => Coalition::InnerPlume,
        1 => Coalition::CoreWoodbury,
        2 => Coalition::WashCoFourCity,
        _ => Coalition::FullFiveCity,
    };
    let params = BackboneParams::east_metro(wholesale_usd_per_kgal.clamp(0.25, 8.0));

    // Certified commercial AWWA baseline diameters per coalition
    let base_diams: [f64; 5] = match coalition {
        Coalition::InnerPlume => [30.0, 20.0, 24.0, 24.0, 24.0],
        Coalition::CoreWoodbury => [36.0, 16.0, 30.0, 24.0, 24.0],
        Coalition::WashCoFourCity => [36.0, 18.0, 42.0, 30.0, 24.0],
        Coalition::FullFiveCity => [36.0, 18.0, 48.0, 36.0, 24.0],
    };
    let diams = [
        snap_awwa(base_diams[0] + pipe_size_offset_in),
        snap_awwa(base_diams[1] + pipe_size_offset_in),
        snap_awwa(base_diams[2] + pipe_size_offset_in),
        snap_awwa(base_diams[3] + pipe_size_offset_in),
        snap_awwa(base_diams[4] + pipe_size_offset_in),
    ];
    let south_booster_ft = match coalition {
        Coalition::WashCoFourCity => 55.0,
        Coalition::FullFiveCity => 75.0,
        _ => 40.0,
    };
    let design = BackboneDesign {
        diameters_in: diams,
        main_booster_head_ft: main_booster_ft.clamp(30.0, 240.0),
        south_booster_head_ft: south_booster_ft,
        peak_backbone_share: (peak_backbone_pct / 100.0).clamp(0.25, 1.0),
    };

    let rep = EastMetroGoodhartGate::audit(&params, coalition, design);
    let c = rep.costs;
    let (st_lo, st_hi) = coalition.standalone_capex_m();
    let per_p = (c.total_capex_m * 1_000_000.0 / coalition.total_population() as f64).round();
    let checks: Vec<CheckRow<'_>> = rep
        .checks
        .iter()
        .map(|ck| CheckRow {
            id: ck.id,
            name: ck.name,
            is_holdout: ck.is_holdout,
            actual: ck.actual,
            threshold: ck.threshold,
            op: ck.op,
            unit: ck.unit,
            passed: ck.passed,
            note: &ck.note,
        })
        .collect();

    let mut out = String::with_capacity(2048);
    let _ = write!(
        out,
        "{{\"model\":\"east_metro\",\"passed\":{},\"passed_count\":{},\"total_checks\":{},\"kpis\":[{{\"label\":\"Backbone Capex\",\"value\":\"${:.1}M\",\"sub\":\"${:.0}/person vs. ${:.0}-${:.0}M standalone bids\"}},{{\"label\":\"20-Year Backbone NPV\",\"value\":\"${:.1}M\",\"sub\":\"vs. ${:.0}-${:.0}M standalone NPV (@ ${:.2}/kgal)\"}},{{\"label\":\"McCarrons Peak Draw\",\"value\":\"{:.1} MGD\",\"sub\":\"Cap 42 MGD max · Exp ${:.1}M · Shave ${:.1}M\"}},{{\"label\":\"Worst Node Pressure\",\"value\":\"{:.1} psi\",\"sub\":\"Peak nominal (min 35, max 115 psi)\"}}],\"bars\":[{{\"label\":\"Capex vs. Standalone Low ($M)\",\"now\":{:.1},\"val\":{:.1},\"bar\":{:.1},\"bar_lbl\":\"Bids ${:.0}M\"}},{{\"label\":\"20-yr NPV vs. Standalone ($M)\",\"now\":{:.1},\"val\":{:.1},\"bar\":{:.1},\"bar_lbl\":\"Base ${:.0}M\"}}],",
        rep.passed(),
        rep.passed_count(),
        rep.checks.len(),
        c.total_capex_m,
        per_p,
        st_lo,
        st_hi,
        c.total_npv_m,
        c.standalone_npv_low_m,
        c.standalone_npv_high_m,
        params.wholesale_usd_per_kgal,
        c.backbone_peak_mgd,
        c.mccarrons_expansion_capex_m,
        c.local_peak_shaving_capex_m,
        rep.peak_aged_hyd.min_node_psi_hw,
        st_hi.max(c.total_capex_m),
        c.total_capex_m,
        st_lo,
        st_lo,
        c.standalone_npv_high_m.max(c.total_npv_m),
        c.total_npv_m,
        c.standalone_npv_low_m,
        c.standalone_npv_low_m,
    );
    append_checks(&mut out, &checks);
    out.push('}');
    out
}

#[unsafe(no_mangle)]
pub extern "C" fn eval_east_metro(
    coalition_idx: u32,
    wholesale_usd_per_kgal: f64,
    peak_backbone_pct: f64,
    main_booster_ft: f64,
    pipe_size_offset_in: f64,
) -> usize {
    store_json(eval_east_metro_json(
        coalition_idx,
        wholesale_usd_per_kgal,
        peak_backbone_pct,
        main_booster_ft,
        pipe_size_offset_in,
    ))
}

// =========================================================================
// 4. Northeast Metro / White Bear Lake (`models/northeast_metro`)
// =========================================================================

pub fn eval_northeast_metro_json(
    corridor_idx: u32,
    wholesale_usd_per_kgal: f64,
    surface_annual_pct: f64,
    surface_peak_pct: f64,
    booster_head_ft: f64,
) -> String {
    let corridor = match corridor_idx {
        0 => NeCorridor::PhaseOneCore,
        _ => NeCorridor::PhaseOnePlusLinoLakes,
    };
    let params = NeMetroParams::default_2026(wholesale_usd_per_kgal.clamp(0.25, 8.0));

    // Scale commercial AWWA pipe set smoothly based on peak share so full-peak vs conjunctive both work
    let diams: [f64; 5] = if surface_peak_pct >= 75.0 {
        [48.0, 24.0, 42.0, 20.0, 24.0]
    } else if surface_peak_pct >= 50.0 {
        [36.0, 20.0, 30.0, 18.0, 24.0]
    } else if corridor == NeCorridor::PhaseOneCore {
        [30.0, 18.0, 24.0, 16.0, 20.0]
    } else {
        [30.0, 16.0, 30.0, 18.0, 20.0]
    };

    let design = NeDesign {
        diameters_in: diams,
        main_booster_head_ft: booster_head_ft.clamp(30.0, 240.0),
        surface_annual_share: (surface_annual_pct / 100.0).clamp(0.15, 1.0),
        surface_peak_share: (surface_peak_pct / 100.0).clamp(0.20, 1.0),
    };

    let rep = NeMetroGoodhartGate::audit(&params, corridor, design);
    let aq = rep.aquifer;
    let c = rep.costs;
    let checks: Vec<CheckRow<'_>> = rep
        .checks
        .iter()
        .map(|ck| CheckRow {
            id: ck.id,
            name: ck.name,
            is_holdout: ck.is_holdout,
            actual: ck.actual,
            threshold: ck.threshold,
            op: ck.op,
            unit: ck.unit,
            passed: ck.passed,
            note: &ck.note,
        })
        .collect();

    let mut out = String::with_capacity(2048);
    let _ = write!(
        out,
        "{{\"model\":\"northeast_metro\",\"passed\":{},\"passed_count\":{},\"total_checks\":{},\"kpis\":[{{\"label\":\"WBL Drought Floor\",\"value\":\"{:.2} ft\",\"sub\":\"DNR protective floor >= 922.0 ft (normal {:.2} ft)\"}},{{\"label\":\"Aquifer Head Recovery\",\"value\":\"+{:.1} ft\",\"sub\":\"Prairie du Chien-Jordan recovery (min +15 ft)\"}},{{\"label\":\"2026$ Capex\",\"value\":\"${:.1}M\",\"sub\":\"McCarrons exp ${:.1}M · Peak draw {:.1} MGD\"}},{{\"label\":\"GWMA Basin Fee\",\"value\":\"${:.2}/kgal\",\"sub\":\"Texas-style across 31 BG/yr vs. ${:.2}/kgal solo\"}}],\"bars\":[{{\"label\":\"Capex vs. Full-Peak ($174M)\",\"now\":174.4,\"val\":{:.1},\"bar\":94.7,\"bar_lbl\":\"Conj $95M\"}},{{\"label\":\"Aquifer Recovery (ft)\",\"now\":20.8,\"val\":{:.1},\"bar\":15.0,\"bar_lbl\":\"Min +15 ft\"}}],",
        rep.passed(),
        rep.passed_count(),
        rep.checks.len(),
        aq.wbl_drought_elev_ft,
        aq.wbl_normal_elev_ft,
        aq.aquifer_head_recovery_ft,
        c.total_capex_m,
        c.mccarrons_expansion_capex_m,
        c.backbone_peak_mgd,
        c.gwma_basin_fee_usd_per_kgal,
        c.solo_suburb_rate_usd_per_kgal,
        c.total_capex_m,
        aq.aquifer_head_recovery_ft,
    );
    append_checks(&mut out, &checks);
    out.push('}');
    out
}

#[unsafe(no_mangle)]
pub extern "C" fn eval_northeast_metro(
    corridor_idx: u32,
    wholesale_usd_per_kgal: f64,
    surface_annual_pct: f64,
    surface_peak_pct: f64,
    booster_head_ft: f64,
) -> usize {
    store_json(eval_northeast_metro_json(
        corridor_idx,
        wholesale_usd_per_kgal,
        surface_annual_pct,
        surface_peak_pct,
        booster_head_ft,
    ))
}

// =========================================================================
// 5. Non-Settlement Hybrid RO/GAC & Joint Powers (`models/joint_powers`)
// =========================================================================

pub fn eval_joint_powers_json(
    case_idx: u32,
    ro_split_pct: f64,
    ro_recovery_pct: f64,
    brine_disposal_usd_per_kgal: f64,
) -> String {
    let idx = (case_idx as usize).min(CASES.len() - 1);
    let case = &CASES[idx];
    let params = ProcessParams {
        brine_disposal_usd_per_kgal: brine_disposal_usd_per_kgal.clamp(1.5, 15.0),
        ..Default::default()
    };

    let pipe_d = match idx {
        1 => 30.0, // AV + Burnsville 40 MGD trunk
        2 => 20.0, // Stillwater 7 MGD collector
        _ => 24.0,
    };
    let design = PlantDesign {
        ro_split: (ro_split_pct / 100.0).clamp(0.0, 1.0),
        ro_recovery: (ro_recovery_pct / 100.0).clamp(0.60, 0.94),
        pipe_diameter_in: pipe_d,
    };

    let rep = JointPowersGoodhartGate::audit(&params, case, design);
    let n = rep.nominal;
    let checks: Vec<CheckRow<'_>> = rep
        .checks
        .iter()
        .map(|ck| CheckRow {
            id: ck.id,
            name: ck.name,
            is_holdout: ck.is_holdout,
            actual: ck.actual,
            threshold: ck.threshold,
            op: ck.op,
            unit: ck.unit,
            passed: ck.passed,
            note: &ck.note,
        })
        .collect();

    let mut out = String::with_capacity(2048);
    let _ = write!(
        out,
        "{{\"model\":\"joint_powers\",\"passed\":{},\"passed_count\":{},\"total_checks\":{},\"kpis\":[{{\"label\":\"Plant Capex\",\"value\":\"${:.1}M\",\"sub\":\"${:.0}/person · $5M EC cap covers {:.0}%\"}},{{\"label\":\"20-Year Lifecycle NPV\",\"value\":\"${:.1}M\",\"sub\":\"Brine disposal ${:.2}M/yr (@ ${:.2}/kgal)\"}},{{\"label\":\"Radioactive Brine Flow\",\"value\":\"{:.2} MGD\",\"sub\":\"Concentrate radium {:.1} pCi/L · Silica {:.0} mg/L\"}},{{\"label\":\"Finished Tap Water\",\"value\":\"{:.2} ppt PFAS\",\"sub\":\"Radium {:.2} pCi/L · Alpha {:.1} pCi/L · TDS {:.0}\"}}],\"bars\":[{{\"label\":\"Capex per Resident ($/p)\",\"now\":1942.0,\"val\":{:.0},\"bar\":1378.0,\"bar_lbl\":\"JP $1,378\"}},{{\"label\":\"Avg Brine vs. Full RO (MGD)\",\"now\":1.65,\"val\":{:.2},\"bar\":1.00,\"bar_lbl\":\"Hybrid 1.0\"}}],",
        rep.passed(),
        rep.passed_count(),
        rep.checks.len(),
        n.total_capex_m,
        n.capex_per_person_usd,
        n.ec_grant_coverage_pct,
        n.total_npv_m,
        n.annual_brine_cost_m,
        params.brine_disposal_usd_per_kgal,
        n.avg_brine_mgd,
        n.brine_radium_pci_l,
        n.brine_silica_mg_l,
        n.finished_sum4_pfas_ppt,
        n.finished_radium_pci_l,
        n.finished_gross_alpha_pci_l,
        n.finished_tds_mg_l,
        n.capex_per_person_usd,
        n.avg_brine_mgd,
    );
    append_checks(&mut out, &checks);
    out.push('}');
    out
}

#[unsafe(no_mangle)]
pub extern "C" fn eval_joint_powers(
    case_idx: u32,
    ro_split_pct: f64,
    ro_recovery_pct: f64,
    brine_disposal_usd_per_kgal: f64,
) -> usize {
    store_json(eval_joint_powers_json(
        case_idx,
        ro_split_pct,
        ro_recovery_pct,
        brine_disposal_usd_per_kgal,
    ))
}

// =========================================================================
// 6. All 102 Non-Minnesota L4 Corridors (`models/corridor_engine`)
// =========================================================================

/// Number of non-Minnesota L4 corridors registered in `models/corridor_engine` (102).
#[unsafe(no_mangle)]
pub extern "C" fn corridor_count() -> u32 {
    american_water_corridor_engine::sandbox::corridor_count()
}

/// Write metadata, slider definitions & verified Certified/Naive presets JSON for corridor `idx`.
#[unsafe(no_mangle)]
pub extern "C" fn corridor_meta(idx: u32) -> usize {
    store_json(american_water_corridor_engine::sandbox::corridor_meta_json(idx))
}

/// Evaluate live physics & Goodhart Gate checks for corridor `idx` at slider values `p0..p4`.
#[unsafe(no_mangle)]
pub extern "C" fn eval_corridor(idx: u32, p0: f64, p1: f64, p2: f64, p3: f64, p4: f64) -> usize {
    store_json(american_water_corridor_engine::sandbox::eval_corridor_json(
        idx, p0, p1, p2, p3, p4,
    ))
}

// =========================================================================
// 7. Screening-Level All-County Treatment, Violation & Private-Well Physics
// =========================================================================

// Violation-cause bitmask constants (matched against SDWIS 3-yr health violations)
const VIO_ARSENIC: u32 = 1 << 0; // Ferric-Oxide (GFO) adsorptive media
const VIO_NITRATE: u32 = 1 << 1; // Anion-Exchange (IX) + brine management
const VIO_DBP: u32 = 1 << 2; // TTHM / HAA5 / TOC -> Enhanced Coagulation + GAC
const VIO_RAD: u32 = 1 << 3; // Radium / Uranium / Gross Alpha -> Hybrid RO / HMO
const VIO_MICRO: u32 = 1 << 4; // SWTR / Coliform / GW Rule -> 4-Log UV/Disinfection
const VIO_LCR: u32 = 1 << 5; // Active LCR/LCRR compliance deficiency

#[allow(clippy::too_many_arguments)]
pub fn eval_county_screening_v3_json(
    cws_pop: f64,
    cws_count: f64,
    small_cws_count: f64,
    health_vio_cws: f64,
    max_lead_ppb: f64,
    max_pfas_ppt: f64,
    private_well_pop: f64,
    home_use_lpd: f64,
    median_income_usd: f64,
    vio_mask: u32,
    untreated_gw_cws: f64,
    sig_def_cws: f64,
    wholesale_hubs: f64,
    wholesale_buyers: f64,
    lsl_notice_cws: f64,
    open_or_enf_cws: f64,
    max_unreg_pfas_ppt: f64,
    max_lithium_ppb: f64,
    consolidate_pct: f64,
    gac_ebct_min: f64,
    lslr_years: f64,
    well_voucher_pct: f64,
    fed_grant_pct: f64,
) -> String {
    let pop = cws_pop.max(500.0);
    let households = (pop / 2.45).max(200.0);
    let well_pop = private_well_pop.max(0.0);
    let well_households = well_pop / 2.45;
    let total_households = (households + well_households * 0.25).max(households);
    let n_cws = cws_count.max(1.0);
    let n_small = small_cws_count.clamp(0.0, n_cws);
    let n_vio = health_vio_cws.clamp(0.0, n_cws);
    let n_untreated = untreated_gw_cws.clamp(0.0, n_cws);
    let n_sigdef = sig_def_cws.clamp(0.0, n_cws);
    let n_hubs = wholesale_hubs.clamp(0.0, n_cws);
    let n_buyers = wholesale_buyers.clamp(0.0, n_cws);
    let n_lsl = lsl_notice_cws.clamp(0.0, n_cws);
    let n_open_enf = open_or_enf_cws.clamp(0.0, n_cws);
    let raw_lead = max_lead_ppb.max(0.0);
    let raw_pfas = max_pfas_ppt.max(0.0);
    let raw_unreg_pfas = max_unreg_pfas_ppt.max(0.0);
    let raw_lithium = max_lithium_ppb.max(0.0);

    let consol = (consolidate_pct / 100.0).clamp(0.0, 1.0);
    let ebct = gac_ebct_min.clamp(0.0, 22.0);
    let lslr_yr = lslr_years.clamp(5.0, 20.0);
    let well_cov = (well_voucher_pct / 100.0).clamp(0.0, 1.0);
    let grant = (fed_grant_pct / 100.0).clamp(0.0, 0.95);

    // Real USGS 2015 county domestic use (L/person/day -> gpcd) * 1.35 commercial/fire factor,
    // falling back cleanly to 110 gpcd only when USGS county data is absent (e.g. Tribal overlay).
    let gpcd = if home_use_lpd > 10.0 {
        ((home_use_lpd / 3.785411784) * 1.35).clamp(60.0, 320.0)
    } else {
        110.0
    };
    let county_mgd = (pop * gpcd / 1_000_000.0).max(0.15);

    // Decode real EPA SDWIS health-violation chemistry flags
    let has_arsenic = (vio_mask & VIO_ARSENIC) != 0;
    let has_nitrate = (vio_mask & VIO_NITRATE) != 0;
    let has_dbp = (vio_mask & VIO_DBP) != 0;
    let has_rad = (vio_mask & VIO_RAD) != 0;
    let has_micro = (vio_mask & VIO_MICRO) != 0;
    let has_lcr = (vio_mask & VIO_LCR) != 0;
    let has_short_pfas = raw_unreg_pfas >= 10.0;
    let has_lithium = raw_lithium >= 10.0;
    let needs_lslr = raw_lead > 5.0 || has_lcr || n_lsl > 0.0;
    let sanitary_active = n_untreated > 0.0 || n_sigdef > 0.0;

    // Build honest matched treatment train label (zero misapplied technologies:
    // GAC+IX for regulated PFAS, Short-Chain IX for PFBA/PFBS, RO/Cation-IX for Lithium!)
    let mut train_parts: Vec<&'static str> = Vec::new();
    if raw_pfas > 0.1 {
        train_parts.push("GAC+IX (PFAS)");
    }
    if has_short_pfas {
        train_parts.push("Short-Chain IX (Unreg PFAS)");
    }
    if has_lithium {
        train_parts.push("RO/Cation-IX (Lithium)");
    }
    if has_arsenic {
        train_parts.push("Ferric GFO (Arsenic)");
    }
    if has_nitrate {
        train_parts.push("Anion-IX (Nitrate)");
    }
    if has_dbp {
        train_parts.push("Enh. Coag/GAC (DBP)");
    }
    if has_rad {
        train_parts.push("Hybrid RO/HMO (Rad)");
    }
    if has_micro || n_untreated > 0.0 {
        train_parts.push("4-Log UV/Disinf (SWTR/GW)");
    }
    if needs_lslr {
        train_parts.push("Block LSLR+OCCT (Lead)");
    }
    if n_sigdef > 0.0 {
        train_parts.push("Survey Rehab");
    }
    if well_pop >= 500.0 {
        train_parts.push("Well Test+POU");
    }
    let train_label = if train_parts.is_empty() {
        "Preventive Circuit-Rider & Asset Renewal".to_string()
    } else {
        train_parts.join(" + ")
    };

    // 1. PFAS kinetics (EPA/AWWA first-order GAC+IX breakthrough model)
    let pfas_active = raw_pfas > 0.1;
    let finished_pfas = if pfas_active {
        raw_pfas * (-0.165 * ebct).exp()
    } else {
        0.0
    };
    let surge_pfas = if pfas_active {
        (raw_pfas * 1.50) * (-0.165 * ebct).exp()
    } else {
        0.0
    };

    // 2. Lead service line & OCCT screening reduction (triggered by tap lead >5 ppb OR formal PBSL LSL notices!)
    let lead_active = raw_lead > 0.1;
    let pace_factor = (lslr_yr / 10.0).clamp(0.5, 2.0);
    let finished_lead = if lead_active {
        (raw_lead * (0.16 + 0.16 * pace_factor - 0.08 * consol)).clamp(0.5, raw_lead)
    } else {
        0.0
    };

    // 3. Small-system, health-violation & formal-enforcement circuit-rider readiness
    //    Active formal enforcement orders / open violations / Tier-1 acute notices tighten the floor to 90%.
    let readiness_req = if n_open_enf > 0.0 { 90.0 } else { 85.0 };
    let readiness_pct = if n_small < 1.0 && n_vio < 1.0 && n_open_enf < 1.0 {
        100.0
    } else {
        (25.0 + 75.0 * consol).clamp(0.0, 100.0)
    };

    // Existing wholesale interconnect credit: counties with active regional hubs & buyers
    // tie in neighboring small systems up to 18% cheaper than greenfield consolidation.
    let hub_tie_in_credit = 1.0
        - 0.18 * ((n_hubs + 0.35 * n_buyers) / n_cws).sqrt().clamp(0.0, 1.0);
    let independent_source_frac = (1.0 - 0.65 * (n_buyers / n_cws)).clamp(0.35, 1.0);

    // 4. Contaminant-specific SDWIS violation remediation readiness & capex
    //    (each chemistry uses its real engineering unit cost, scaled to violating-system flow share)
    let vio_flow_mgd = if n_vio > 0.0 {
        (county_mgd * (n_vio / n_cws).clamp(0.08, 0.75) * independent_source_frac).max(0.15)
    } else {
        0.0
    };
    let chem_units = u32::from(has_arsenic)
        + u32::from(has_nitrate)
        + u32::from(has_dbp)
        + u32::from(has_rad)
        + u32::from(has_micro);
    let chem_siloed_m = if chem_units > 0 {
        let mut s = 0.0;
        if has_arsenic {
            s += 1.4 * n_vio.min(6.0) + 2.6 * vio_flow_mgd; // GFO media vessels
        }
        if has_nitrate {
            s += 1.6 * n_vio.min(6.0) + 3.1 * vio_flow_mgd; // Anion-IX + brine haul/sewer
        }
        if has_dbp {
            s += 1.2 * n_vio.min(6.0) + 2.4 * vio_flow_mgd; // Enhanced coag + precursor GAC
        }
        if has_rad {
            s += 2.2 * n_vio.min(5.0) + 4.4 * vio_flow_mgd; // Hybrid RO / HMO + TENORM disposal
        }
        if has_micro {
            s += 0.9 * n_vio.min(8.0) + 1.5 * vio_flow_mgd; // 4-log UV + chlorination + SCADA
        }
        s
    } else {
        0.0
    };

    // 4b. Emerging UCMR 5 Lithium (RO/Cation-IX — GAC cannot remove Li+) & Short-Chain PFAS (Anion-IX polishing)
    let emerg_active = has_lithium || has_short_pfas;
    let emerg_flow_mgd = (county_mgd * 0.25 * independent_source_frac).max(0.15);
    let emerg_siloed_m = (if has_lithium {
        1.1 * n_cws.min(5.0) + 2.2 * emerg_flow_mgd // RO/Cation-IX sidestream for Li >= 10 ppb HRL
    } else {
        0.0
    }) + (if has_short_pfas {
        0.85 * n_cws.min(6.0) + 1.6 * emerg_flow_mgd // Short-chain anion-IX polishing (PFBA/PFBS)
    } else {
        0.0
    });

    // 4c. Untreated GW 4-Log Disinfection & Sanitary Survey Significant Deficiency Rehab
    let sanitary_siloed_m =
        n_untreated.min(20.0) * 0.55 + n_sigdef.min(25.0) * 0.48;

    // Regional pooling / joint-powers scale discount (0.72 power law -> up to ~28% savings)
    let scale_discount = 1.0 - 0.28 * consol * (n_small / n_cws).clamp(0.25, 1.0);
    let chem_capex_m = chem_siloed_m * scale_discount * (0.45 + 0.55 * consol);
    let emerg_capex_m = emerg_siloed_m * scale_discount * (0.45 + 0.55 * consol);
    let sanitary_capex_m = sanitary_siloed_m * scale_discount * hub_tie_in_credit;

    // SDWIS contaminant remediation compliance score: requires >=80% circuit-rider/pooling
    // AND adequate GAC contact (>=10 min) if DBP/TOC precursors are present
    let sdwis_remed_pct = if chem_units == 0 {
        100.0
    } else {
        let dbp_factor = if has_dbp {
            (ebct / 10.0).clamp(0.25, 1.0)
        } else {
            1.0
        };
        ((30.0 + 70.0 * consol) * dbp_factor).clamp(0.0, 100.0)
    };

    // Emerging UCMR 5 barrier score: requires >=80% pooled RO/IX readiness for Lithium (>=10 ppb)
    // and >=12 min GAC+IX EBCT when short-chain PFAS (>=10 ppt PFBA/PFBS) is present
    let emerg_readiness_pct = if !emerg_active {
        100.0
    } else {
        let sc_factor = if has_short_pfas {
            (ebct / 12.0).clamp(0.25, 1.0)
        } else {
            1.0
        };
        ((28.0 + 72.0 * consol) * sc_factor).clamp(0.0, 100.0)
    };

    // Untreated GW & Sanitary Survey barrier score
    let sanitary_readiness_pct = if !sanitary_active {
        100.0
    } else {
        (25.0 + 75.0 * consol).clamp(0.0, 100.0)
    };

    // 5. Private-well voluntary testing & POU voucher economics (USGS 2015 self-supplied headcount)
    //    $180 baseline lab test (nitrate/arsenic/bacteria/PFAS screen) + $950 POU RO/GFO voucher for ~18% exceeding health bars
    let wells_active = well_pop >= 500.0;
    let well_siloed_m = if wells_active {
        (well_households * (180.0 + 0.18 * 950.0) / 1_000_000.0).max(0.15)
    } else {
        0.0
    };
    let well_capex_m = if wells_active {
        well_siloed_m * well_cov * (1.0 - 0.18 * consol)
    } else {
        0.0
    };
    let well_readiness_pct = if wells_active { well_cov * 100.0 } else { 100.0 };

    // 6. First-principles scale economics across PFAS + Emerging UCMR5 + Lead/LSL + SDWIS Chem + Sanitary + Wells
    let pfas_siloed_m = if pfas_active {
        (1.8 * n_cws.min(8.0) + 3.6 * county_mgd * independent_source_frac)
            * (0.55 + 0.045 * ebct.max(10.0))
    } else {
        0.0
    };
    let lead_siloed_m = if needs_lslr {
        let lsl_frac = if raw_lead > 5.0 {
            0.065
        } else if n_lsl > 0.0 {
            (0.02 + 0.045 * (n_lsl / n_cws)).clamp(0.02, 0.065)
        } else {
            0.025
        };
        (households * lsl_frac * 0.011).max(0.8)
    } else {
        0.0
    };
    let small_sys_siloed_m = n_small * 1.35 + n_vio * 0.85;
    let siloed_capex_m = (pfas_siloed_m
        + emerg_siloed_m
        + lead_siloed_m
        + chem_siloed_m
        + sanitary_siloed_m
        + well_siloed_m
        + small_sys_siloed_m)
        .max(1.2);

    let pfas_capex_m = if pfas_active && ebct > 0.5 {
        (1.5 * n_cws.min(8.0) + 3.4 * county_mgd * independent_source_frac)
            * (0.45 + 0.048 * ebct)
            * scale_discount
    } else {
        0.0
    };
    let lead_capex_m = if needs_lslr {
        lead_siloed_m * (1.0 + 0.14 * (10.0 / lslr_yr - 1.0).max(0.0)) * (1.0 - 0.14 * consol)
    } else {
        0.0
    };
    let consol_capex_m =
        ((n_small * 0.85 + n_vio * 0.65) * consol * hub_tie_in_credit)
            + n_small * 0.25 * (1.0 - consol);
    let capex_m = pfas_capex_m
        + emerg_capex_m
        + lead_capex_m
        + chem_capex_m
        + sanitary_capex_m
        + well_capex_m
        + consol_capex_m;
    let saved_capex_m = (siloed_capex_m - capex_m).max(0.0);

    let chem_om_m = if chem_units > 0 {
        0.09 * vio_flow_mgd * f64::from(chem_units) * (1.0 - 0.22 * consol)
    } else {
        0.0
    };
    let emerg_om_m = if emerg_active {
        0.08 * emerg_flow_mgd
            * (if has_lithium { 1.2 } else { 0.0 } + if has_short_pfas { 0.8 } else { 0.0 })
            * (1.0 - 0.20 * consol)
    } else {
        0.0
    };
    let annual_om_m = (0.18 * county_mgd * independent_source_frac
        + 0.06 * ebct * if pfas_active || has_dbp { 1.0 } else { 0.0 }
        + chem_om_m
        + emerg_om_m
        + 0.05 * n_small * (1.0 - 0.35 * consol))
        .max(0.08);
    let pv = (1.0 - 1.04_f64.powi(-20)) / 0.04;
    let npv_m = capex_m + annual_om_m * pv;
    let stressed_npv_m = capex_m * 1.20 + annual_om_m * 1.25 * pv;
    let siloed_npv_m = siloed_capex_m + (annual_om_m * 1.25) * pv;

    let net_local_capex_m = capex_m * (1.0 - grant);
    let annual_ratepayer_m = net_local_capex_m / pv + annual_om_m;
    let monthly_bill_usd = (annual_ratepayer_m * 1_000_000.0) / (total_households * 12.0);
    // Real EPA-anchored incremental upgrade affordability cap: 0.35% of county MHI / 12
    // (clamped $6/mo..$35/mo; falls back to $18/mo only when MHI is absent, e.g. Tribal overlay)
    let bill_cap = if median_income_usd >= 10_000.0 {
        ((median_income_usd * 0.0035) / 12.0).clamp(6.0, 35.0)
    } else {
        18.0
    };
    let bill_note = if median_income_usd >= 10_000.0 {
        "MHI-anchored incremental bill cap (0.35% of county MHI / 12); low-MHI DAC counties require SRF principal forgiveness."
    } else {
        "Baseline $18/mo incremental cap; rural & Tribal communities require federal grants / principal forgiveness."
    };

    let checks = [
        CheckRow {
            id: "county_pfas_dk",
            name: "Finished Peak PFAS (Denmark 2.0 ppt Health Bar)",
            is_holdout: false,
            actual: finished_pfas,
            threshold: 2.0,
            op: "<=",
            unit: "ppt",
            passed: !pfas_active || finished_pfas <= 2.0,
            note: if pfas_active {
                "First-order GAC+IX kinetics on county UCMR 5 peak detection."
            } else {
                "No UCMR 5 regulated PFAS detections recorded in this county."
            },
        },
        CheckRow {
            id: "county_pfas_surge_holdout",
            name: "Unseen +50% PFAS Plume Surge Holdout (EPA 4.0 ppt MCL)",
            is_holdout: true,
            actual: surge_pfas,
            threshold: 4.0,
            op: "<=",
            unit: "ppt",
            passed: !pfas_active || surge_pfas <= 4.0,
            note: "Tests GAC+IX contact margin against an unseen +50% groundwater plume spike.",
        },
        CheckRow {
            id: "county_emerg_ucmr5",
            name: "Emerging UCMR 5 Lithium (>=10 ppb) & Short-Chain PFAS Barrier",
            is_holdout: false,
            actual: emerg_readiness_pct,
            threshold: 80.0,
            op: ">=",
            unit: "%",
            passed: !emerg_active || emerg_readiness_pct >= 80.0,
            note: if emerg_active {
                "Uses RO/Cation-IX for Lithium (GAC cannot remove Li+) and >=12 min IX polishing for short-chain PFAS (PFBA/PFBS)."
            } else {
                "No UCMR 5 Lithium >= 10 ppb HRL or short-chain PFAS >= 10 ppt detections in this county."
            },
        },
        CheckRow {
            id: "county_lead_nl",
            name: "Post-LSLR 90th-Percentile Lead & PBSL Pipe Removal (Dutch 5.0 ppb)",
            is_holdout: false,
            actual: finished_lead,
            threshold: 5.0,
            op: "<=",
            unit: "ppb",
            passed: !lead_active || finished_lead <= 5.0,
            note: if raw_lead > 5.0 {
                "Accelerated block LSLR & corrosion control across county utilities."
            } else if n_lsl > 0.0 {
                "Tap lead <= 5 ppb via OCCT, but EPA SDWIS PBSL notices confirm known/potential lead pipes requiring block LSLR."
            } else {
                "County peak SDWIS LCR lead is already <= 5.0 ppb."
            },
        },
        CheckRow {
            id: "county_sdwis_remediation",
            name: "Contaminant-Specific SDWIS Remediation Readiness",
            is_holdout: false,
            actual: sdwis_remed_pct,
            threshold: 80.0,
            op: ">=",
            unit: "%",
            passed: sdwis_remed_pct >= 80.0,
            note: if chem_units > 0 {
                "Matches real county violations to GFO (As), Anion-IX (NO3), Coag/GAC (DBP), RO/HMO (Rad), or 4-log UV."
            } else {
                "No non-PFAS/non-LCR SDWIS health violation chemistry flags active."
            },
        },
        CheckRow {
            id: "county_sanitary_barrier",
            name: "Untreated GW Disinfection & Sanitary Survey Rehab",
            is_holdout: false,
            actual: sanitary_readiness_pct,
            threshold: 80.0,
            op: ">=",
            unit: "%",
            passed: !sanitary_active || sanitary_readiness_pct >= 80.0,
            note: if sanitary_active {
                "Adds 4-log disinfection for explicit untreated-GW CWS and closes EPA/state sanitary survey significant deficiencies."
            } else {
                "No explicit untreated-GW CWS or recent sanitary survey significant deficiencies flagged."
            },
        },
        CheckRow {
            id: "county_private_well_coverage",
            name: "Unregulated Private-Well Testing & POU Coverage (USGS 2015)",
            is_holdout: false,
            actual: well_readiness_pct,
            threshold: 75.0,
            op: ">=",
            unit: "%",
            passed: !wells_active || well_readiness_pct >= 75.0,
            note: if wells_active {
                "Subsidizes lab tests + point-of-use nitrate/arsenic/PFAS filters for untested private wells."
            } else {
                "Fewer than 500 self-supplied private-well residents reported in USGS 2015."
            },
        },
        CheckRow {
            id: "county_small_sys_readiness",
            name: "Small-System & Enforcement Circuit-Rider Readiness",
            is_holdout: false,
            actual: readiness_pct,
            threshold: readiness_req,
            op: ">=",
            unit: "%",
            passed: readiness_pct >= readiness_req,
            note: if n_open_enf > 0.0 {
                "Tightened >=90% floor due to open violations, formal EPA/state enforcement orders, or Tier-1 acute notices."
            } else {
                "Covers small systems (<=3,300 pop) and 3-yr SDWIS health violators with shared operators."
            },
        },
        CheckRow {
            id: "county_bill_affordability",
            name: "Household Monthly Bill Affordability Cap (0.35% MHI)",
            is_holdout: false,
            actual: monthly_bill_usd,
            threshold: bill_cap,
            op: "<=",
            unit: "$/mo",
            passed: monthly_bill_usd <= bill_cap,
            note: bill_note,
        },
        CheckRow {
            id: "county_econ_holdout",
            name: "Unseen +20% Capex / +25% O&M vs. Siloed Wellheads",
            is_holdout: true,
            actual: stressed_npv_m,
            threshold: siloed_npv_m,
            op: "<=",
            unit: "$M",
            passed: stressed_npv_m <= siloed_npv_m,
            note: "Verifies pooled county approach beats siloed standalone small-system fixes even under inflation.",
        },
    ];
    let passed_count = checks.iter().filter(|c| c.passed).count();
    let total_checks = checks.len();
    let passed = passed_count == total_checks;

    let mut out = String::with_capacity(3200);
    let _ = write!(
        out,
        "{{\"model\":\"county_screening\",\"passed\":{},\"passed_count\":{},\"total_checks\":{},\"kpis\":[{{\"label\":\"Matched Treatment Train\",\"value\":{},\"sub\":\"Demand {:.1} MGD ({:.0} gpcd USGS) · Hubs {:.0} · Private wells ${:.1}M\"}},{{\"label\":\"Screening Capex\",\"value\":\"${:.1}M\",\"sub\":\"Saves ${:.1}M vs. ${:.1}M siloed (Chem+Emerg ${:.1}M · Survey ${:.1}M)\"}},{{\"label\":\"20-Yr Lifecycle NPV\",\"value\":\"${:.1}M\",\"sub\":\"Stressed ${:.1}M vs. ${:.1}M siloed NPV\"}},{{\"label\":\"Est. Household Bill\",\"value\":\"${:.2}/mo\",\"sub\":\"Cap <= ${:.2}/mo · At {:.0}% SRF grant ({:.0} hh)\"}},{{\"label\":\"Screening Gate\",\"value\":\"{}/{} {}\",\"sub\":\"Full 10-check federal bedrock (SDWIS, LSL, UCMR 5, USGS, MHI)\"}}],\"bars\":[{{\"label\":\"Finished PFAS (ppt)\",\"now\":{:.2},\"val\":{:.2},\"bar\":2.0,\"bar_lbl\":\"<= 2.0\"}},{{\"label\":\"Peak Tap Lead (ppb)\",\"now\":{:.2},\"val\":{:.2},\"bar\":5.0,\"bar_lbl\":\"<= 5.0\"}},{{\"label\":\"SDWIS Remediation (%)\",\"now\":100.0,\"val\":{:.1},\"bar\":80.0,\"bar_lbl\":\">= 80%\"}},{{\"label\":\"Household Bill ($/mo)\",\"now\":{:.2},\"val\":{:.2},\"bar\":{:.2},\"bar_lbl\":\"<= ${:.0}\"}}],",
        passed,
        passed_count,
        total_checks,
        json_esc(&train_label),
        num_or_zero(county_mgd),
        gpcd,
        n_hubs,
        num_or_zero(well_capex_m),
        num_or_zero(capex_m),
        num_or_zero(saved_capex_m),
        num_or_zero(siloed_capex_m),
        num_or_zero(chem_capex_m + emerg_capex_m),
        num_or_zero(sanitary_capex_m),
        num_or_zero(npv_m),
        num_or_zero(stressed_npv_m),
        num_or_zero(siloed_npv_m),
        num_or_zero(monthly_bill_usd),
        bill_cap,
        fed_grant_pct.clamp(0.0, 95.0),
        total_households,
        passed_count,
        total_checks,
        if passed { "PASS" } else { "FAIL" },
        num_or_zero(raw_pfas.max(2.0)),
        num_or_zero(finished_pfas),
        num_or_zero(raw_lead.max(5.0)),
        num_or_zero(finished_lead),
        num_or_zero(sdwis_remed_pct),
        num_or_zero(monthly_bill_usd.max(bill_cap)),
        num_or_zero(monthly_bill_usd),
        bill_cap,
        bill_cap,
    );
    append_checks(&mut out, &checks);
    out.push('}');
    out
}

#[allow(clippy::too_many_arguments)]
pub fn eval_county_screening_v2_json(
    cws_pop: f64,
    cws_count: f64,
    small_cws_count: f64,
    health_vio_cws: f64,
    max_lead_ppb: f64,
    max_pfas_ppt: f64,
    private_well_pop: f64,
    home_use_lpd: f64,
    median_income_usd: f64,
    vio_mask: u32,
    consolidate_pct: f64,
    gac_ebct_min: f64,
    lslr_years: f64,
    well_voucher_pct: f64,
    fed_grant_pct: f64,
) -> String {
    eval_county_screening_v3_json(
        cws_pop,
        cws_count,
        small_cws_count,
        health_vio_cws,
        max_lead_ppb,
        max_pfas_ppt,
        private_well_pop,
        home_use_lpd,
        median_income_usd,
        vio_mask,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        consolidate_pct,
        gac_ebct_min,
        lslr_years,
        well_voucher_pct,
        fed_grant_pct,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn eval_county_screening_json(
    cws_pop: f64,
    cws_count: f64,
    small_cws_count: f64,
    health_vio_cws: f64,
    max_lead_ppb: f64,
    max_pfas_ppt: f64,
    consolidate_pct: f64,
    gac_ebct_min: f64,
    lslr_years: f64,
    fed_grant_pct: f64,
) -> String {
    eval_county_screening_v2_json(
        cws_pop,
        cws_count,
        small_cws_count,
        health_vio_cws,
        max_lead_ppb,
        max_pfas_ppt,
        0.0,
        0.0,
        0.0,
        0,
        consolidate_pct,
        gac_ebct_min,
        lslr_years,
        80.0,
        fed_grant_pct,
    )
}

#[allow(clippy::too_many_arguments)]
#[unsafe(no_mangle)]
pub extern "C" fn eval_county_screening(
    cws_pop: f64,
    cws_count: f64,
    small_cws_count: f64,
    health_vio_cws: f64,
    max_lead_ppb: f64,
    max_pfas_ppt: f64,
    consolidate_pct: f64,
    gac_ebct_min: f64,
    lslr_years: f64,
    fed_grant_pct: f64,
) -> usize {
    store_json(eval_county_screening_json(
        cws_pop,
        cws_count,
        small_cws_count,
        health_vio_cws,
        max_lead_ppb,
        max_pfas_ppt,
        consolidate_pct,
        gac_ebct_min,
        lslr_years,
        fed_grant_pct,
    ))
}

#[allow(clippy::too_many_arguments)]
#[unsafe(no_mangle)]
pub extern "C" fn eval_county_screening_v2(
    cws_pop: f64,
    cws_count: f64,
    small_cws_count: f64,
    health_vio_cws: f64,
    max_lead_ppb: f64,
    max_pfas_ppt: f64,
    private_well_pop: f64,
    home_use_lpd: f64,
    median_income_usd: f64,
    vio_mask: u32,
    consolidate_pct: f64,
    gac_ebct_min: f64,
    lslr_years: f64,
    well_voucher_pct: f64,
    fed_grant_pct: f64,
) -> usize {
    store_json(eval_county_screening_v2_json(
        cws_pop,
        cws_count,
        small_cws_count,
        health_vio_cws,
        max_lead_ppb,
        max_pfas_ppt,
        private_well_pop,
        home_use_lpd,
        median_income_usd,
        vio_mask,
        consolidate_pct,
        gac_ebct_min,
        lslr_years,
        well_voucher_pct,
        fed_grant_pct,
    ))
}

#[allow(clippy::too_many_arguments)]
#[unsafe(no_mangle)]
pub extern "C" fn eval_county_screening_v3(
    cws_pop: f64,
    cws_count: f64,
    small_cws_count: f64,
    health_vio_cws: f64,
    max_lead_ppb: f64,
    max_pfas_ppt: f64,
    private_well_pop: f64,
    home_use_lpd: f64,
    median_income_usd: f64,
    vio_mask: u32,
    untreated_gw_cws: f64,
    sig_def_cws: f64,
    wholesale_hubs: f64,
    wholesale_buyers: f64,
    lsl_notice_cws: f64,
    open_or_enf_cws: f64,
    max_unreg_pfas_ppt: f64,
    max_lithium_ppb: f64,
    consolidate_pct: f64,
    gac_ebct_min: f64,
    lslr_years: f64,
    well_voucher_pct: f64,
    fed_grant_pct: f64,
) -> usize {
    store_json(eval_county_screening_v3_json(
        cws_pop,
        cws_count,
        small_cws_count,
        health_vio_cws,
        max_lead_ppb,
        max_pfas_ppt,
        private_well_pop,
        home_use_lpd,
        median_income_usd,
        vio_mask,
        untreated_gw_cws,
        sig_def_cws,
        wholesale_hubs,
        wholesale_buyers,
        lsl_notice_cws,
        open_or_enf_cws,
        max_unreg_pfas_ppt,
        max_lithium_ppb,
        consolidate_pct,
        gac_ebct_min,
        lslr_years,
        well_voucher_pct,
        fed_grant_pct,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_five_wasm_evaluators_certify_optimal_presets_and_catch_bad_presets() {
        // 1. St. Paul: certified passes 12/12, status quo fails
        let sp_ok = eval_st_paul_json(2200.0, 95.0, 15.0, 0.95, 100.0, 14.0, 50.0, 15.0);
        assert!(sp_ok.contains("\"passed\":true"), "{sp_ok}");
        assert!(sp_ok.contains("\"passed_count\":12"), "{sp_ok}");
        let sp_bad = eval_st_paul_json(1400.0, 0.0, 0.0, 4.0, 0.0, 8.0, 50.0, 0.0);
        assert!(sp_bad.contains("\"passed\":false"), "{sp_bad}");

        // 2. Interconnect: certified 20" passes 13/13, undersized 8" fails
        let ic_ok = eval_interconnect_json(1.25, 20.0, 110.0, 100.0, 1);
        assert!(ic_ok.contains("\"passed\":true"), "{ic_ok}");
        assert!(ic_ok.contains("\"passed_count\":13"), "{ic_ok}");
        let ic_bad = eval_interconnect_json(2.50, 8.0, 25.0, 25.0, 0);
        assert!(ic_bad.contains("\"passed\":false"), "{ic_bad}");

        // 3. East Metro: WashCo 4-city passes 12/12, 100% peak oversubscribed fails
        let em_ok = eval_east_metro_json(2, 2.50, 38.4, 155.0, 0.0);
        assert!(em_ok.contains("\"passed\":true"), "{em_ok}");
        assert!(em_ok.contains("\"passed_count\":12"), "{em_ok}");
        let em_bad = eval_east_metro_json(3, 2.50, 100.0, 155.0, 0.0);
        assert!(em_bad.contains("\"passed\":false"), "{em_bad}");

        // 4. Northeast Metro: conjunctive passes 13/13, 25% naive fails WBL drought
        let ne_ok = eval_northeast_metro_json(0, 2.50, 74.4, 33.9, 155.0);
        assert!(ne_ok.contains("\"passed\":true"), "{ne_ok}");
        assert!(ne_ok.contains("\"passed_count\":13"), "{ne_ok}");
        let ne_bad = eval_northeast_metro_json(0, 2.50, 25.0, 40.0, 80.0);
        assert!(ne_bad.contains("\"passed\":false"), "{ne_bad}");

        // 5. Joint Powers: Apple Valley hybrid passes 9/9, 92% recovery fails brine scaling
        let jp_ok = eval_joint_powers_json(0, 62.0, 82.0, 6.50);
        assert!(jp_ok.contains("\"passed\":true"), "{jp_ok}");
        assert!(jp_ok.contains("\"passed_count\":9"), "{jp_ok}");
        let jp_bad = eval_joint_powers_json(0, 100.0, 92.0, 6.50);
        assert!(jp_bad.contains("\"passed\":false"), "{jp_bad}");
    }

    #[test]
    fn every_ui_sandbox_preset_matches_expected_pass_or_fail_verdict() {
        // St. Paul UI presets
        for (name, json, expect_pass) in [
            ("sp_sharing", eval_st_paul_json(2200.0, 95.0, 15.0, 0.95, 100.0, 14.0, 50.0, 15.0), true),
            ("sp_standalone", eval_st_paul_json(2200.0, 95.0, 15.0, 0.95, 100.0, 14.0, 50.0, 0.0), true),
            ("sp_0pct_grant", eval_st_paul_json(2200.0, 95.0, 15.0, 0.95, 100.0, 14.0, 0.0, 0.0), true),
            ("sp_no_dma", eval_st_paul_json(2300.0, 100.0, 14.0, 0.90, 0.0, 24.0, 50.0, 0.0), false),
            ("sp_status_quo", eval_st_paul_json(1400.0, 0.0, 0.0, 4.0, 0.0, 8.0, 50.0, 0.0), false),
            // Interconnect UI presets
            ("ic_marginal", eval_interconnect_json(1.25, 20.0, 110.0, 100.0, 1), true),
            ("ic_retail", eval_interconnect_json(6.72, 20.0, 110.0, 100.0, 1), true),
            ("ic_denmark_blend", eval_interconnect_json(0.90, 20.0, 105.0, 86.0, 1), true),
            ("ic_naive", eval_interconnect_json(2.50, 8.0, 25.0, 25.0, 0), false),
            // East Metro UI presets
            ("em_washco_bulk", eval_east_metro_json(2, 2.50, 38.0, 155.0, 0.0), true),
            ("em_washco_retail", eval_east_metro_json(2, 6.72, 38.0, 155.0, 0.0), true),
            ("em_full5", eval_east_metro_json(3, 2.50, 39.0, 165.0, 0.0), true),
            ("em_oversub", eval_east_metro_json(3, 2.50, 100.0, 165.0, 0.0), false),
            ("em_undersized", eval_east_metro_json(2, 2.50, 38.0, 155.0, -12.0), false),
            // Northeast Metro UI presets
            ("ne_conj", eval_northeast_metro_json(0, 2.50, 74.0, 34.0, 155.0), true),
            ("ne_full", eval_northeast_metro_json(0, 2.50, 100.0, 100.0, 135.0), true),
            ("ne_lino", eval_northeast_metro_json(1, 2.50, 68.0, 32.0, 165.0), true),
            ("ne_naive", eval_northeast_metro_json(0, 2.50, 25.0, 44.0, 110.0), false),
            // Joint Powers UI presets
            ("jp_av_hybrid", eval_joint_powers_json(0, 62.0, 82.0, 6.50), true),
            ("jp_av_bv", eval_joint_powers_json(1, 50.0, 82.0, 6.50), true),
            ("jp_stillwater", eval_joint_powers_json(2, 0.0, 80.0, 6.50), true),
            ("jp_bp", eval_joint_powers_json(3, 65.0, 82.0, 6.50), true),
            ("jp_naive_brine", eval_joint_powers_json(0, 100.0, 92.0, 6.50), false),
            ("jp_naive_noro", eval_joint_powers_json(0, 0.0, 80.0, 6.50), false),
        ] {
            let needle = if expect_pass { "\"passed\":true" } else { "\"passed\":false" };
            assert!(json.contains(needle), "Preset '{name}' failed expectation (expect_pass={expect_pass}):\n{json}");
        }
    }

    #[test]
    fn shipped_explorer_wasm_has_zero_host_imports_and_exact_abi_exports() {
        let wasm_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../site/explorer.wasm");
        if !wasm_path.is_file() {
            return;
        }
        let bytes = std::fs::read(&wasm_path).expect("read site/explorer.wasm");
        assert!(bytes.len() > 8 && &bytes[..8] == b"\0asm\x01\0\0\0", "invalid wasm header");

        fn read_u32_leb(b: &[u8], pos: &mut usize) -> u32 {
            let mut res = 0u32;
            let mut shift = 0u32;
            loop {
                let byte = b[*pos];
                *pos += 1;
                res |= u32::from(byte & 0x7f) << shift;
                if byte & 0x80 == 0 {
                    return res;
                }
                shift += 7;
            }
        }

        let mut pos = 8usize;
        let mut has_imports = false;
        let mut func_types: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
        let mut func_type_idxs: Vec<usize> = Vec::new();
        let mut exports: std::collections::HashMap<String, (u8, usize)> =
            std::collections::HashMap::new();

        while pos < bytes.len() {
            let sec_id = bytes[pos];
            pos += 1;
            let size = read_u32_leb(&bytes, &mut pos) as usize;
            let end = pos + size;
            let mut p = pos;
            match sec_id {
                1 => {
                    let n = read_u32_leb(&bytes, &mut p);
                    for _ in 0..n {
                        assert_eq!(bytes[p], 0x60, "expected functype tag 0x60");
                        p += 1;
                        let np = read_u32_leb(&bytes, &mut p) as usize;
                        let params = bytes[p..p + np].to_vec();
                        p += np;
                        let nr = read_u32_leb(&bytes, &mut p) as usize;
                        let results = bytes[p..p + nr].to_vec();
                        p += nr;
                        func_types.push((params, results));
                    }
                }
                2 => has_imports = true,
                3 => {
                    let n = read_u32_leb(&bytes, &mut p);
                    for _ in 0..n {
                        func_type_idxs.push(read_u32_leb(&bytes, &mut p) as usize);
                    }
                }
                7 => {
                    let n = read_u32_leb(&bytes, &mut p);
                    for _ in 0..n {
                        let name_len = read_u32_leb(&bytes, &mut p) as usize;
                        let name = String::from_utf8(bytes[p..p + name_len].to_vec())
                            .expect("utf8 export name");
                        p += name_len;
                        let kind = bytes[p];
                        p += 1;
                        let idx = read_u32_leb(&bytes, &mut p) as usize;
                        exports.insert(name, (kind, idx));
                    }
                }
                _ => {}
            }
            pos = end;
        }
        assert!(
            !has_imports,
            "site/explorer.wasm must have zero external host imports for standalone browser WebAssembly.instantiate(bytes, {{}})"
        );
        assert_eq!(exports.get("memory").map(|x| x.0), Some(2), "missing exported memory");

        // Verify exact exported function ABI (param count + types: 0x7f=i32, 0x7c=f64)
        let expected_sigs: &[(&str, usize)] = &[
            ("out_ptr", 0),
            ("out_len", 0),
            ("eval_st_paul", 8),
            ("eval_interconnect", 5),
            ("eval_east_metro", 5),
            ("eval_northeast_metro", 5),
            ("eval_joint_powers", 4),
            ("corridor_count", 0),
            ("corridor_meta", 1),
            ("eval_corridor", 6),
            ("eval_county_screening", 10),
            ("eval_county_screening_v2", 15),
            ("eval_county_screening_v3", 23),
        ];
        for &(sym, expected_arity) in expected_sigs {
            let &(kind, func_idx) = exports
                .get(sym)
                .unwrap_or_else(|| panic!("missing WASM export '{sym}'"));
            assert_eq!(kind, 0, "export '{sym}' must be a function");
            let type_idx = func_type_idxs[func_idx];
            let (params, results) = &func_types[type_idx];
            assert_eq!(
                params.len(),
                expected_arity,
                "WASM export '{sym}' param count mismatch: got {}, expected {expected_arity}",
                params.len()
            );
            assert_eq!(results.as_slice(), &[0x7f], "WASM export '{sym}' must return i32");
        }
        // Verify eval_county_screening_v3 specifically has i32 for vio_mask at arg index 9
        let v3_idx = func_type_idxs[exports["eval_county_screening_v3"].1];
        assert_eq!(func_types[v3_idx].0[9], 0x7f, "vio_mask (arg 9) must be i32");
        assert_eq!(func_types[v3_idx].0[0], 0x7c, "cws_pop (arg 0) must be f64");
        assert_eq!(func_types[v3_idx].0[22], 0x7c, "fed_grant_pct (arg 22) must be f64");
    }

    #[test]
    fn all_102_corridors_emit_clean_finite_json_at_defaults() {
        let n = corridor_count();
        assert_eq!(n, 102, "expected 102 consolidated non-MN corridors");
        for i in 0..n {
            let meta = american_water_corridor_engine::sandbox::corridor_meta_json(i);
            assert!(meta.starts_with('{') && meta.ends_with('}'), "corridor {i} bad meta");
            assert!(
                !meta.contains(":NaN") && !meta.contains(":inf") && !meta.contains(":-inf"),
                "corridor {i} non-finite meta"
            );
            // Extract default slider values from "val":<num> inside "sliders":[...]
            let sliders_str = meta
                .split("\"presets\":")
                .next()
                .unwrap_or(meta.as_str());
            let mut defs = Vec::new();
            let mut rest = sliders_str;
            while let Some(pos) = rest.find("\"val\":") {
                rest = &rest[pos + 6..];
                let end = rest
                    .find(|c: char| !c.is_ascii_digit() && c != '.' && c != '-')
                    .unwrap_or(rest.len());
                defs.push(rest[..end].parse::<f64>().expect("valid val f64"));
            }
            assert!(
                (3..=5).contains(&defs.len()),
                "corridor {i} expected 3..=5 slider defaults, got {}",
                defs.len()
            );
            let out = american_water_corridor_engine::sandbox::eval_corridor_json(
                i,
                defs.first().copied().unwrap_or(0.0),
                defs.get(1).copied().unwrap_or(0.0),
                defs.get(2).copied().unwrap_or(0.0),
                defs.get(3).copied().unwrap_or(0.0),
                defs.get(4).copied().unwrap_or(0.0),
            );
            assert!(out.starts_with('{') && out.ends_with('}'), "corridor {i} bad eval JSON");
            assert!(
                !out.contains(":NaN") && !out.contains(":inf") && !out.contains(":-inf") && !out.contains(":Infinity"),
                "corridor {i} emitted non-finite number: {out}"
            );
            assert!(out.contains("\"passed\":true"), "corridor {i} failed at certified defaults: {out}");
        }
    }

    #[test]
    fn county_screening_v2_matches_real_sdwis_chemistry_and_private_wells() {
        // Kern-like county: Arsenic + Nitrate violations + 55k private wells + 280 L/d + $68k MHI
        let mask = VIO_ARSENIC | VIO_NITRATE | VIO_DBP;
        let ok = eval_county_screening_v2_json(
            850_000.0, 140.0, 110.0, 28.0, 8.5, 22.0, 55_000.0, 280.0, 68_000.0, mask,
            85.0, 16.0, 10.0, 80.0, 55.0,
        );
        assert!(ok.contains("\"passed\":true"), "{ok}");
        assert!(ok.contains("\"passed_count\":10"), "{ok}");
        assert!(ok.contains("Ferric GFO (Arsenic)"), "{ok}");
        assert!(ok.contains("Anion-IX (Nitrate)"), "{ok}");
        assert!(ok.contains("Enh. Coag/GAC (DBP)"), "{ok}");
        assert!(ok.contains("Well Test+POU"), "{ok}");

        // v3: UCMR 5 Lithium (RO/Cation-IX) + Short-Chain PFBA + PBSL LSL notices + Untreated GW + Formal Enf
        let ok_v3 = eval_county_screening_v3_json(
            260_000.0, 35.0, 22.0, 4.0, 2.5, 12.0, 35_000.0, 210.0, 92_000.0, VIO_ARSENIC,
            4.0, 6.0, 3.0, 8.0, 12.0, 2.0, 1_700.0, 45.0,
            90.0, 15.0, 10.0, 80.0, 55.0,
        );
        assert!(ok_v3.contains("\"passed\":true"), "{ok_v3}");
        assert!(ok_v3.contains("\"passed_count\":10"), "{ok_v3}");
        assert!(ok_v3.contains("RO/Cation-IX (Lithium)"), "{ok_v3}");
        assert!(ok_v3.contains("Short-Chain IX (Unreg PFAS)"), "{ok_v3}");
        assert!(ok_v3.contains("Block LSLR+OCCT (Lead)"), "{ok_v3}");
        assert!(ok_v3.contains("Survey Rehab"), "{ok_v3}");

        // Under-contacting short-chain PFAS (6 min EBCT) must fail county_emerg_ucmr5
        let bad_sc = eval_county_screening_v3_json(
            260_000.0, 35.0, 22.0, 0.0, 1.0, 0.0, 0.0, 210.0, 92_000.0, 0,
            0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 400.0, 0.0,
            90.0, 6.0, 10.0, 80.0, 55.0,
        );
        assert!(bad_sc.contains("\"passed\":false"), "{bad_sc}");

        // Formal enforcement active -> 85% consolidation fails tightened 90% circuit-rider floor
        let bad_enf = eval_county_screening_v3_json(
            120_000.0, 20.0, 15.0, 5.0, 2.0, 0.0, 0.0, 200.0, 75_000.0, 0,
            0.0, 0.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0,
            80.0, 15.0, 10.0, 80.0, 55.0,
        );
        assert!(bad_enf.contains("\"passed\":false"), "{bad_enf}");

        // Under-funding private-well vouchers (20%) must fail county_private_well_coverage
        let bad_wells = eval_county_screening_v2_json(
            850_000.0, 140.0, 110.0, 28.0, 8.5, 22.0, 55_000.0, 280.0, 68_000.0, mask,
            85.0, 16.0, 10.0, 20.0, 55.0,
        );
        assert!(bad_wells.contains("\"passed\":false"), "{bad_wells}");

        // Ignoring DBP precursor contact (4 min EBCT) must fail county_sdwis_remediation
        let bad_dbp = eval_county_screening_v2_json(
            200_000.0, 30.0, 20.0, 8.0, 2.0, 0.0, 0.0, 220.0, 75_000.0, VIO_DBP,
            85.0, 4.0, 10.0, 80.0, 55.0,
        );
        assert!(bad_dbp.contains("\"passed\":false"), "{bad_dbp}");

        // Low-MHI DAC county ($22k MHI -> $6.42/mo cap) with 0% grant must fail affordability
        let bad_dac = eval_county_screening_v2_json(
            25_000.0, 14.0, 12.0, 5.0, 12.0, 15.0, 8_000.0, 210.0, 22_000.0, VIO_ARSENIC,
            85.0, 15.0, 10.0, 80.0, 0.0,
        );
        assert!(bad_dac.contains("\"passed\":false"), "{bad_dac}");
    }
}
