//! County & all-community-water-system (CWS) granularity layer.
//!
//! Stores verified bulk primary federal records (EPA ECHO/SDWIS active CWS,
//! 3-year health violations, LCR 90th-percentile lead, EPA UCMR 5 PFAS,
//! U.S. Census county population, and USGS county private-well / domestic use)
//! in `data/counties.toml`, validates them under `cargo run -- check`, and emits
//! compact lazy-loaded JSON (`site/data/counties/<state_id>.json`) for the
//! interactive County & Utility Explorer.

#![forbid(unsafe_code)]

use crate::is_valid_url;
use serde::Deserialize;
use std::collections::HashSet;
use std::fmt::Write as _;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CountyDataset {
    pub meta: CountyMeta,
    #[serde(default)]
    pub county: Vec<CountyRecord>,
    #[serde(default)]
    pub utility: Vec<UtilityRecord>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CountyMeta {
    pub state_id: String,
    pub state_name: String,
    pub sdwis_release: String,
    pub ucmr5_release: String,
    pub census_year: u16,
    pub usgs_year: Option<u16>,
    #[serde(default)]
    pub income_year: Option<u16>,
    #[serde(default)]
    pub state_mhi_usd: Option<u32>,
    pub source_sdwis: String,
    pub source_ucmr5: String,
    pub source_census: String,
    pub source_usgs: Option<String>,
    #[serde(default)]
    pub source_income: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CountyRecord {
    pub fips: String,
    pub name: String,
    pub population: u64,
    #[serde(default)]
    pub median_income_usd: Option<u32>,
    #[serde(default)]
    pub poverty_pct: Option<f64>,
    #[serde(default)]
    pub dac_eligible: bool,
    pub private_well_pop: Option<u64>,
    pub home_use_lpd: Option<f64>,
    pub cws_count: u32,
    pub small_cws_count: u32,
    pub cws_pop_served: u64,
    pub gw_cws_count: u32,
    pub sw_cws_count: u32,
    #[serde(default)]
    pub wholesale_buyers: u32,
    #[serde(default)]
    pub wholesale_hubs: u32,
    #[serde(default)]
    pub untreated_source_cws: u32,
    #[serde(default)]
    pub sig_def_cws: u32,
    #[serde(default)]
    pub top_def_areas: Vec<String>,
    pub health_vio_cws: u32,
    #[serde(default)]
    pub open_vio_cws: u32,
    pub serious_vio_cws: u32,
    pub health_vio_total: u32,
    #[serde(default)]
    pub top_vio_causes: Vec<String>,
    #[serde(default)]
    pub top_mcl_peaks: Vec<String>,
    pub max_lead_ppb: Option<f64>,
    pub lead_over_5ppb_cws: u32,
    pub max_pfas_ppt: Option<f64>,
    pub max_pfas_name: Option<String>,
    pub pfas_exceed_cws: u32,
    pub pfas_tested_cws: u32,
    #[serde(default)]
    pub unreg_pfas_cws: u32,
    #[serde(default)]
    pub max_unreg_pfas_ppt: Option<f64>,
    #[serde(default)]
    pub max_unreg_pfas_name: Option<String>,
    #[serde(default)]
    pub max_lithium_ppb: Option<f64>,
    #[serde(default)]
    pub lithium_over_10ppb_cws: u32,
    #[serde(default)]
    pub lsl_notice_cws: u32,
    #[serde(default)]
    pub formal_enf_cws: u32,
    #[serde(default)]
    pub tier1_acute_cws: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UtilityRecord {
    pub pwsid: String,
    pub name: String,
    pub county_fips: String,
    pub population: u64,
    pub source_type: String,
    #[serde(default)]
    pub seller_pwsid: Option<String>,
    #[serde(default)]
    pub seller_name: Option<String>,
    #[serde(default)]
    pub buyers_count: u32,
    #[serde(default)]
    pub untreated_source: bool,
    #[serde(default)]
    pub sig_def_areas: Vec<String>,
    pub health_vio_3yr: u32,
    #[serde(default)]
    pub open_vio: u32,
    pub serious_violator: bool,
    #[serde(default)]
    pub vio_causes: Vec<String>,
    #[serde(default)]
    pub mcl_peaks: Vec<String>,
    pub lead_90th_ppb: Option<f64>,
    pub lead_year: Option<u16>,
    pub pfas_peak_ppt: Option<f64>,
    pub pfas_peak_name: Option<String>,
    pub pfas_exceeds_epa: bool,
    #[serde(default)]
    pub unreg_pfas_count: u32,
    #[serde(default)]
    pub unreg_pfas_peak_ppt: Option<f64>,
    #[serde(default)]
    pub unreg_pfas_peak_name: Option<String>,
    #[serde(default)]
    pub lithium_peak_ppb: Option<f64>,
    #[serde(default)]
    pub lsl_notice: bool,
    #[serde(default)]
    pub formal_enf_3yr: u32,
    #[serde(default)]
    pub formal_enf_types: Vec<String>,
    #[serde(default)]
    pub tier1_acute_3yr: u32,
}

impl CountyDataset {
    pub fn parse(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    pub fn check(&self, expected_state_id: &str) -> Vec<String> {
        let mut problems = Vec::new();
        if self.meta.state_id != expected_state_id {
            problems.push(format!(
                "counties.meta.state_id '{}' does not match profile id '{}'",
                self.meta.state_id, expected_state_id
            ));
        }
        for (lbl, url) in [
            ("source_sdwis", &self.meta.source_sdwis),
            ("source_ucmr5", &self.meta.source_ucmr5),
            ("source_census", &self.meta.source_census),
        ] {
            if !is_valid_url(url) {
                problems.push(format!("counties.meta.{lbl}: invalid URL '{url}'"));
            }
        }
        if let Some(u) = &self.meta.source_usgs {
            if !is_valid_url(u) {
                problems.push(format!("counties.meta.source_usgs: invalid URL '{u}'"));
            }
        }
        if let Some(u) = &self.meta.source_income {
            if !is_valid_url(u) {
                problems.push(format!("counties.meta.source_income: invalid URL '{u}'"));
            }
        }
        if self.county.is_empty() {
            problems.push("counties: no [[county]] entries".into());
        }

        let mut fips_set = HashSet::new();
        for c in &self.county {
            if c.fips.len() != 5 || !c.fips.chars().all(|ch| ch.is_ascii_digit()) {
                problems.push(format!("county.{}: fips '{}' must be 5 digits", c.name, c.fips));
            }
            if !fips_set.insert(c.fips.as_str()) {
                problems.push(format!("county.{}: duplicate fips '{}'", c.name, c.fips));
            }
            if c.small_cws_count > c.cws_count {
                problems.push(format!(
                    "county.{}: small_cws_count ({}) > cws_count ({})",
                    c.name, c.small_cws_count, c.cws_count
                ));
            }
            if c.health_vio_cws > c.cws_count {
                problems.push(format!(
                    "county.{}: health_vio_cws ({}) > cws_count ({})",
                    c.name, c.health_vio_cws, c.cws_count
                ));
            }
            if c.serious_vio_cws > c.cws_count {
                problems.push(format!(
                    "county.{}: serious_vio_cws ({}) > cws_count ({})",
                    c.name, c.serious_vio_cws, c.cws_count
                ));
            }
            if c.lsl_notice_cws > c.cws_count {
                problems.push(format!(
                    "county.{}: lsl_notice_cws ({}) > cws_count ({})",
                    c.name, c.lsl_notice_cws, c.cws_count
                ));
            }
            if c.formal_enf_cws > c.cws_count {
                problems.push(format!(
                    "county.{}: formal_enf_cws ({}) > cws_count ({})",
                    c.name, c.formal_enf_cws, c.cws_count
                ));
            }
            if c.tier1_acute_cws > c.cws_count {
                problems.push(format!(
                    "county.{}: tier1_acute_cws ({}) > cws_count ({})",
                    c.name, c.tier1_acute_cws, c.cws_count
                ));
            }
            if let Some(v) = c.home_use_lpd {
                if !v.is_finite() || !(50.0..=1500.0).contains(&v) {
                    problems.push(format!(
                        "county.{}: implausible home_use_lpd {v} (expected 50..=1500 L/person/day)",
                        c.name
                    ));
                }
            }
            if let Some(v) = c.poverty_pct {
                if !v.is_finite() || !(0.0..=100.0).contains(&v) {
                    problems.push(format!("county.{}: invalid poverty_pct {v}", c.name));
                }
            }
            if let Some(v) = c.max_lead_ppb {
                if !v.is_finite() || !(0.0..=500.0).contains(&v) {
                    problems.push(format!("county.{}: implausible max_lead_ppb {v} (expected 0..=500 ppb)", c.name));
                }
            }
            if let Some(v) = c.max_pfas_ppt {
                if !v.is_finite() || v < 0.0 {
                    problems.push(format!("county.{}: invalid max_pfas_ppt {v}", c.name));
                }
            }
            if let Some(v) = c.max_lithium_ppb {
                if !v.is_finite() || !(0.0..=5000.0).contains(&v) {
                    problems.push(format!("county.{}: invalid max_lithium_ppb {v}", c.name));
                }
            }
        }

        let mut pwsids = HashSet::new();
        for u in &self.utility {
            if !pwsids.insert(u.pwsid.as_str()) {
                problems.push(format!("utility.{}: duplicate pwsid", u.pwsid));
            }
            if !fips_set.contains(u.county_fips.as_str()) {
                problems.push(format!(
                    "utility.{}: county_fips '{}' not found in [[county]]",
                    u.pwsid, u.county_fips
                ));
            }
        }
        problems
    }

    /// Emit compact UTF-8 JSON for lazy browser loading (`site/data/counties/<state_id>.json`).
    pub fn to_json(&self) -> String {
        let mut out = String::with_capacity(self.county.len() * 240 + self.utility.len() * 140);
        let _ = write!(
            out,
            "{{\"meta\":{{\"state_id\":{},\"state_name\":{},\"sdwis_release\":{},\"ucmr5_release\":{},\"census_year\":{},\"usgs_year\":{},\"income_year\":{},\"state_mhi\":{},\"source_sdwis\":{},\"source_ucmr5\":{},\"source_census\":{},\"source_usgs\":{},\"source_income\":{}}},\"counties\":[",
            json_str(&self.meta.state_id),
            json_str(&self.meta.state_name),
            json_str(&self.meta.sdwis_release),
            json_str(&self.meta.ucmr5_release),
            self.meta.census_year,
            opt_u16(self.meta.usgs_year),
            opt_u16(self.meta.income_year),
            opt_u32(self.meta.state_mhi_usd),
            json_str(&self.meta.source_sdwis),
            json_str(&self.meta.source_ucmr5),
            json_str(&self.meta.source_census),
            opt_str(self.meta.source_usgs.as_deref()),
            opt_str(self.meta.source_income.as_deref()),
        );
        for (i, c) in self.county.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let _ = write!(
                out,
                "{{\"fips\":{},\"name\":{},\"pop\":{},\"mhi\":{},\"pov\":{},\"dac\":{},\"wells\":{},\"home_l\":{},\"cws\":{},\"small_cws\":{},\"cws_pop\":{},\"gw\":{},\"sw\":{},\"wb\":{},\"wh\":{},\"ut\":{},\"sd\":{},\"da\":{},\"vio_cws\":{},\"ovio_cws\":{},\"sv_cws\":{},\"vio_tot\":{},\"vio_causes\":{},\"mcl_peaks\":{},\"lead\":{},\"lead_gt5\":{},\"pfas\":{},\"pfas_name\":{},\"pfas_ex\":{},\"pfas_test\":{},\"up_cws\":{},\"up_ppt\":{},\"up_name\":{},\"li\":{},\"li10\":{},\"lsl\":{},\"enf\":{},\"t1\":{}}}",
                json_str(&c.fips),
                json_str(&c.name),
                c.population,
                opt_u32(c.median_income_usd),
                opt_f64(c.poverty_pct, 1),
                c.dac_eligible,
                opt_u64(c.private_well_pop),
                opt_f64(c.home_use_lpd, 1),
                c.cws_count,
                c.small_cws_count,
                c.cws_pop_served,
                c.gw_cws_count,
                c.sw_cws_count,
                c.wholesale_buyers,
                c.wholesale_hubs,
                c.untreated_source_cws,
                c.sig_def_cws,
                json_str_array(&c.top_def_areas),
                c.health_vio_cws,
                c.open_vio_cws,
                c.serious_vio_cws,
                c.health_vio_total,
                json_str_array(&c.top_vio_causes),
                json_str_array(&c.top_mcl_peaks),
                opt_f64(c.max_lead_ppb, 2),
                c.lead_over_5ppb_cws,
                opt_f64(c.max_pfas_ppt, 2),
                opt_str(c.max_pfas_name.as_deref()),
                c.pfas_exceed_cws,
                c.pfas_tested_cws,
                c.unreg_pfas_cws,
                opt_f64(c.max_unreg_pfas_ppt, 1),
                opt_str(c.max_unreg_pfas_name.as_deref()),
                opt_f64(c.max_lithium_ppb, 1),
                c.lithium_over_10ppb_cws,
                c.lsl_notice_cws,
                c.formal_enf_cws,
                c.tier1_acute_cws,
            );
        }
        out.push_str("],\"utilities\":[");
        for (i, u) in self.utility.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let _ = write!(
                out,
                "{{\"pwsid\":{},\"name\":{},\"fips\":{},\"pop\":{},\"src\":{},\"seller_id\":{},\"seller\":{},\"buyers\":{},\"ut\":{},\"sd\":{},\"vio\":{},\"ovio\":{},\"sv\":{},\"vio_causes\":{},\"mp\":{},\"lead\":{},\"lead_yr\":{},\"pfas\":{},\"pfas_name\":{},\"pfas_ex\":{},\"up_n\":{},\"up_ppt\":{},\"up_nm\":{},\"li\":{},\"lsl\":{},\"enf\":{},\"enft\":{},\"t1\":{}}}",
                json_str(&u.pwsid),
                json_str(&u.name),
                json_str(&u.county_fips),
                u.population,
                json_str(&u.source_type),
                opt_str(u.seller_pwsid.as_deref()),
                opt_str(u.seller_name.as_deref()),
                u.buyers_count,
                u.untreated_source,
                json_str_array(&u.sig_def_areas),
                u.health_vio_3yr,
                u.open_vio,
                u.serious_violator,
                json_str_array(&u.vio_causes),
                json_str_array(&u.mcl_peaks),
                opt_f64(u.lead_90th_ppb, 2),
                opt_u16(u.lead_year),
                opt_f64(u.pfas_peak_ppt, 2),
                opt_str(u.pfas_peak_name.as_deref()),
                u.pfas_exceeds_epa,
                u.unreg_pfas_count,
                opt_f64(u.unreg_pfas_peak_ppt, 1),
                opt_str(u.unreg_pfas_peak_name.as_deref()),
                opt_f64(u.lithium_peak_ppb, 1),
                u.lsl_notice,
                u.formal_enf_3yr,
                json_str_array(&u.formal_enf_types),
                u.tier1_acute_3yr,
            );
        }
        out.push_str("]}");
        out
    }
}

/// Build the unified national all-county & Tribal region search index (`site/counties_index.json`)
/// across every jurisdiction that ships `data/counties.toml`.
pub fn build_national_index_json(packs: &[(&str, &str, bool, &CountyDataset)]) -> String {
    let mut rows: Vec<(&str, &str, bool, &CountyRecord, f64)> = Vec::new();
    let mut total_counties: usize = 0;
    let mut total_tribal_regions: usize = 0;
    let mut total_cws: usize = 0;
    let mut total_vio_cws: u64 = 0;
    let mut total_open_vio_cws: u64 = 0;
    let mut total_pfas_ex: u64 = 0;
    let mut total_lead_gt5: u64 = 0;
    let mut total_wells: u64 = 0;
    let mut total_buyers: u64 = 0;
    let mut total_hubs: u64 = 0;
    let mut total_untreated: u64 = 0;
    let mut total_sig_def: u64 = 0;
    let mut total_dac: u64 = 0;
    let mut total_li_over10: u64 = 0;
    let mut total_unreg_pfas_cws: u64 = 0;
    let mut total_lsl_notice_cws: u64 = 0;
    let mut total_formal_enf_cws: u64 = 0;
    let mut total_tier1_acute_cws: u64 = 0;

    for &(st_id, st_short, is_overlay, ds) in packs {
        total_cws += ds.utility.len();
        if is_overlay {
            total_tribal_regions += ds.county.len();
        } else {
            total_counties += ds.county.len();
        }
        for c in &ds.county {
            total_vio_cws += u64::from(c.health_vio_cws);
            total_open_vio_cws += u64::from(c.open_vio_cws);
            total_pfas_ex += u64::from(c.pfas_exceed_cws);
            total_lead_gt5 += u64::from(c.lead_over_5ppb_cws);
            total_buyers += u64::from(c.wholesale_buyers);
            total_hubs += u64::from(c.wholesale_hubs);
            total_untreated += u64::from(c.untreated_source_cws);
            total_sig_def += u64::from(c.sig_def_cws);
            total_li_over10 += u64::from(c.lithium_over_10ppb_cws);
            total_unreg_pfas_cws += u64::from(c.unreg_pfas_cws);
            total_lsl_notice_cws += u64::from(c.lsl_notice_cws);
            total_formal_enf_cws += u64::from(c.formal_enf_cws);
            total_tier1_acute_cws += u64::from(c.tier1_acute_cws);
            if c.dac_eligible && !is_overlay {
                total_dac += 1;
            }
            if let Some(w) = c.private_well_pop {
                total_wells += w;
            }
            let risk = f64::from(c.pfas_exceed_cws) * 50.0
                + f64::from(c.health_vio_cws) * 18.0
                + f64::from(c.open_vio_cws) * 16.0
                + f64::from(c.lead_over_5ppb_cws) * 14.0
                + c.max_pfas_ppt.unwrap_or(0.0).min(100.0) * 0.8
                + c.max_lead_ppb.unwrap_or(0.0).min(50.0) * 1.0
                + f64::from(c.small_cws_count) * 0.4;
            rows.push((st_id, st_short, is_overlay, c, risk));
        }
    }

    rows.sort_by(|a, b| {
        b.4.partial_cmp(&a.4)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| b.3.population.cmp(&a.3.population))
            .then_with(|| a.3.fips.cmp(&b.3.fips))
    });

    let mut out = String::with_capacity(rows.len() * 320 + 420);
    let _ = write!(
        out,
        "{{\"total_counties\":{},\"total_tribal_regions\":{},\"total_cws\":{},\"total_vio_cws\":{},\"total_open_vio_cws\":{},\"total_pfas_ex\":{},\"total_lead_gt5\":{},\"total_wells\":{},\"total_buyers\":{},\"total_hubs\":{},\"total_untreated\":{},\"total_sig_def\":{},\"total_dac\":{},\"total_li_over10\":{},\"total_unreg_pfas_cws\":{},\"total_lsl_notice_cws\":{},\"total_formal_enf_cws\":{},\"total_tier1_acute_cws\":{},\"counties\":[",
        total_counties,
        total_tribal_regions,
        total_cws,
        total_vio_cws,
        total_open_vio_cws,
        total_pfas_ex,
        total_lead_gt5,
        total_wells,
        total_buyers,
        total_hubs,
        total_untreated,
        total_sig_def,
        total_dac,
        total_li_over10,
        total_unreg_pfas_cws,
        total_lsl_notice_cws,
        total_formal_enf_cws,
        total_tier1_acute_cws,
    );
    for (i, &(st_id, st_short, is_overlay, c, _)) in rows.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(
            out,
            "{{\"fips\":{},\"name\":{},\"st\":{},\"sh\":{},\"ov\":{},\"pop\":{},\"mhi\":{},\"pov\":{},\"dac\":{},\"w\":{},\"hl\":{},\"cws\":{},\"sm\":{},\"wb\":{},\"wh\":{},\"ut\":{},\"sd\":{},\"da\":{},\"vio\":{},\"ovio\":{},\"vc\":{},\"mp\":{},\"lead\":{},\"l5\":{},\"pfas\":{},\"pn\":{},\"pex\":{},\"up\":{},\"up_ppt\":{},\"up_nm\":{},\"li\":{},\"li10\":{},\"lsl\":{},\"enf\":{},\"t1\":{}}}",
            json_str(&c.fips),
            json_str(&c.name),
            json_str(st_id),
            json_str(st_short),
            if is_overlay { 1 } else { 0 },
            c.population,
            opt_u32(c.median_income_usd),
            opt_f64(c.poverty_pct, 1),
            if c.dac_eligible { 1 } else { 0 },
            opt_u64(c.private_well_pop),
            opt_f64(c.home_use_lpd, 0),
            c.cws_count,
            c.small_cws_count,
            c.wholesale_buyers,
            c.wholesale_hubs,
            c.untreated_source_cws,
            c.sig_def_cws,
            json_str_array(&c.top_def_areas),
            c.health_vio_cws,
            c.open_vio_cws,
            json_str_array(&c.top_vio_causes),
            json_str_array(&c.top_mcl_peaks),
            opt_f64(c.max_lead_ppb, 1),
            c.lead_over_5ppb_cws,
            opt_f64(c.max_pfas_ppt, 1),
            opt_str(c.max_pfas_name.as_deref()),
            c.pfas_exceed_cws,
            c.unreg_pfas_cws,
            opt_f64(c.max_unreg_pfas_ppt, 1),
            opt_str(c.max_unreg_pfas_name.as_deref()),
            opt_f64(c.max_lithium_ppb, 1),
            c.lithium_over_10ppb_cws,
            c.lsl_notice_cws,
            c.formal_enf_cws,
            c.tier1_acute_cws,
        );
    }
    out.push_str("]}");
    out
}

fn json_str_array(items: &[String]) -> String {
    if items.is_empty() {
        return "[]".into();
    }
    let mut out = String::with_capacity(items.len() * 12 + 2);
    out.push('[');
    for (i, s) in items.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&json_str(s));
    }
    out.push(']');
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

fn opt_u16(v: Option<u16>) -> String {
    match v {
        Some(n) => n.to_string(),
        None => "null".into(),
    }
}

fn opt_u32(v: Option<u32>) -> String {
    match v {
        Some(n) => n.to_string(),
        None => "null".into(),
    }
}

fn opt_u64(v: Option<u64>) -> String {
    match v {
        Some(n) => n.to_string(),
        None => "null".into(),
    }
}

fn opt_f64(v: Option<f64>, dec: usize) -> String {
    match v {
        Some(n) if n.is_finite() => format!("{n:.dec$}"),
        _ => "null".into(),
    }
}

fn opt_str(v: Option<&str>) -> String {
    match v {
        Some(s) => json_str(s),
        None => "null".into(),
    }
}

/// Compact U.S. 5-digit ZIP -> County FIPS & Tribal Region crosswalk (`data/zips.tsv`).
#[derive(Debug, Clone)]
pub struct ZipCrosswalk {
    pub entries: Vec<(String, Vec<String>)>,
}

impl ZipCrosswalk {
    pub fn parse_tsv(text: &str) -> Result<Self, String> {
        let mut entries = Vec::with_capacity(35_000);
        for (idx, raw_line) in text.lines().enumerate() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((zip, rhs)) = line.split_once('\t') else {
                return Err(format!("zips.tsv:{}: expected <zip>\\t<fips,...>", idx + 1));
            };
            let fips_list: Vec<String> = rhs
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            if fips_list.is_empty() {
                return Err(format!("zips.tsv:{}: empty FIPS list for ZIP '{zip}'", idx + 1));
            }
            entries.push((zip.trim().to_string(), fips_list));
        }
        Ok(Self { entries })
    }

    pub fn check(&self, valid_fips: &HashSet<&str>) -> Vec<String> {
        let mut problems = Vec::new();
        if self.entries.is_empty() {
            problems.push("zips.tsv: no ZIP entries".into());
            return problems;
        }
        let mut seen = HashSet::with_capacity(self.entries.len());
        for (zip, fips_list) in &self.entries {
            if zip.len() != 5 || !zip.chars().all(|c| c.is_ascii_digit()) {
                problems.push(format!("zips.tsv: invalid 5-digit ZIP '{zip}'"));
            }
            if !seen.insert(zip.as_str()) {
                problems.push(format!("zips.tsv: duplicate ZIP '{zip}'"));
            }
            for f in fips_list {
                if !valid_fips.contains(f.as_str()) {
                    problems.push(format!("zips.tsv: ZIP '{zip}' references unknown county/region FIPS '{f}'"));
                }
            }
        }
        problems
    }

    /// Emit compact UTF-8 JSON (`site/zips_index.json`): `{"55101":"27123","86515":"35031,99009",...}`.
    pub fn to_json(&self) -> String {
        let mut out = String::with_capacity(self.entries.len() * 18 + 2);
        out.push('{');
        for (i, (zip, fips_list)) in self.entries.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push('"');
            out.push_str(zip);
            out.push_str("\":\"");
            for (j, f) in fips_list.iter().enumerate() {
                if j > 0 {
                    out.push(',');
                }
                out.push_str(f);
            }
            out.push('"');
        }
        out.push('}');
        out
    }
}
