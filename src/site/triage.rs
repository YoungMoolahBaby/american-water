//! Uniform 6-pillar federal priority triage math for the 53-jurisdiction national directory (52 core jurisdictions + Tribal Nations Federal Overlay).

#![forbid(unsafe_code)]

use crate::number;
use crate::profile::{ClimateProfile, FederalTriage, JurisdictionKind, PyramidTier};
use std::collections::HashMap;

/// Compact national rank summary shown in each state page's header.
#[derive(Debug, Clone)]
pub struct NationalRankContext {
    pub rank: usize,
    pub total_states: usize,
    pub severity_score: f64,
    pub top_driver: &'static str,
    pub total_cities_nationwide: usize,
}

/// One city row for the cross-state National City Tap Explorer (`site/index.html`).
#[derive(Debug, Clone)]
pub struct NationalCityRow {
    pub state_id: String,
    pub state_name: String,
    pub state_short: String,
    pub city_id: String,
    pub city_name: String,
    pub utility: String,
    pub href: String,
    pub population: u64,
    pub lead_ppb: Option<f64>,
    pub peak_pfas_ppt: Option<f64>,
    pub peak_pfas_name: Option<String>,
    pub pfas_exceeds_epa: bool,
    pub sdwis_violations: usize,
    pub legal_fails: usize,
    pub health_gaps: usize,
    pub status_label: &'static str,
    pub status_cls: &'static str,
}

/// Compute national priority rank context keyed by `state_id` from non-overlay directory rows.
pub fn national_rank_contexts(rows: &[StateDirectoryRow]) -> HashMap<String, NationalRankContext> {
    let total_cities_nationwide: usize = rows.iter().map(|r| r.cities_count).sum();
    let core: Vec<StateDirectoryRow> = rows
        .iter()
        .filter(|r| !r.kind.is_overlay())
        .cloned()
        .collect();
    let triage = compute_triage(&core);
    let total_states = core.len();
    let mut out = HashMap::with_capacity(total_states);
    for t in &triage {
        let r = &core[t.idx];
        out.insert(
            r.id.clone(),
            NationalRankContext {
                rank: t.severity_rank,
                total_states,
                severity_score: t.severity_score,
                top_driver: t.top_driver,
                total_cities_nationwide,
            },
        );
    }
    out
}
#[derive(Debug, Clone)]
pub struct StateDirectoryRow {
    pub id: String,
    pub name: String,
    pub short_name: String,
    pub href: String,
    pub tier: PyramidTier,
    pub kind: JurisdictionKind,
    pub climate: ClimateProfile,
    pub funding_need_bn: Option<f64>,
    pub lead_lines: Option<f64>,
    pub water_systems: Option<f64>,
    pub private_well_people: Option<f64>,
    pub home_use_l: Option<f64>,
    pub cities_count: usize,
    pub counties_count: usize,
    pub active_cws_count: usize,
    pub projects_count: usize,
    pub projects_capex_low_m: f64,
    pub projects_capex_high_m: f64,
    pub regional_hubs_count: usize,
    pub regional_corridors_count: usize,
    pub regional_communities_served: u32,
    pub regional_headroom_mgd: f64,
    pub l4_models_count: usize,
    pub l4_checks_passed: usize,
    pub l4_checks_total: usize,
    pub l4_modeled_pop: u64,
    pub l4_baseline_capex_m: f64,
    pub l4_certified_capex_m: f64,
    pub l4_capex_saved_m: f64,
    pub srf_base_fy26_m: f64,
    pub iija_fy26_m: f64,
    pub has_water_loss: bool,
    pub has_wastewater_reuse: bool,
    pub measured_count: usize,
    pub total_metrics: usize,
    pub federal_triage: Option<FederalTriage>,
}


pub(crate) struct ComputedTriage {
    pub(crate) idx: usize,
    pub(crate) population: Option<u64>,
    pub(crate) health_vio_sys_pct: Option<f64>,
    pub(crate) health_vio_cws: u32,
    pub(crate) serious_vio_cws: u32,
    pub(crate) health_vio_pop: u64,
    pub(crate) pfas_exceed_pop_pct: Option<f64>,
    pub(crate) pfas_exceed_pop: u64,
    pub(crate) lead_per_1k: Option<f64>,
    pub(crate) need_per_cap: Option<f64>,
    pub(crate) well_pct: Option<f64>,
    pub(crate) home_use_l: Option<f64>,
    /// Equal-weighted 6-pillar per-resident severity score (0–100, higher = worse).
    pub(crate) severity_score: f64,
    /// Equal-weighted 5-pillar total people/dollars scale score (0–100, higher = larger).
    pub(crate) scale_score: f64,
    /// 1-based rank by `severity_score` descending (1 = highest priority).
    pub(crate) severity_rank: usize,
    /// Top single risk pillar name for quick triage scanning.
    pub(crate) top_driver: &'static str,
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

pub(crate) fn compute_triage(rows: &[StateDirectoryRow]) -> Vec<ComputedTriage> {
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

pub(crate) fn fmt_millions_people(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", (n as f64) / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{}k", number(((n as f64) / 1_000.0).round()))
    } else {
        number(n as f64)
    }
}

