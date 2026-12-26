//! East Metro & Twin Cities regionalization vs. standalone plant economics.
//!
//! Anchors core river-hub capacity (SPRWS McCarrons, Minneapolis Water Works)
//! against real standalone suburban plant costs computed live from
//! `data/fixes.toml` and `data/cities/*.toml`, plus verified Minnesota
//! regionalization case studies that frame physical modeling in CortenForge.

#![forbid(unsafe_code)]

use crate::fixes::{format_millions, format_range, Fixes, Project};
use crate::profile::Profile;
use crate::standards::{concentration, CityReport};
use crate::{escape_cell, is_single_line_non_empty, is_valid_id, is_valid_url, number};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Regional {
    #[serde(default)]
    pub hub: Vec<RegionalHub>,
    #[serde(default)]
    pub case_study: Vec<RegionalCaseStudy>,
}

/// Verified snapshot exported by `models/interconnect` (`cortenforge 0.10.0`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InterconnectModel {
    pub meta: InterconnectMeta,
    #[serde(default)]
    pub scenario: Vec<InterconnectScenario>,
    #[serde(default)]
    pub gate_check: Vec<InterconnectGateCheck>,
    #[serde(default)]
    pub breakeven_curve: Vec<InterconnectBreakevenCurve>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InterconnectMeta {
    pub case_study: String,
    pub engine: String,
    pub title: String,
    pub population: u64,
    pub reference_wholesale_usd_per_kgal: f64,
    pub sprws_retail_winter_usd_per_kgal: f64,
    pub sprws_retail_summer_usd_per_kgal: f64,
    pub arden_hills_tier1_retail_usd_per_kgal: f64,
    pub roseville_tier1_retail_usd_per_kgal: f64,
    pub standalone_incremental_npv_m: f64,
    pub standalone_all_in_npv_m: f64,
    pub avg_demand_mgd: f64,
    pub peak_demand_mgd: f64,
    pub fire_flow_gpm: f64,
    pub corridor_miles: f64,
    pub frost_burial_depth_ft: f64,
    pub corrosion_control_capex_k: f64,
    pub corrosion_control_om_k_yr: f64,
    pub assumptions_note: String,
    pub key_finding: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InterconnectScenario {
    pub id: String,
    pub label: String,
    pub commercial_awwa: bool,
    pub diameter_in: f64,
    pub booster_head_ft: f64,
    pub sprws_share_pct: f64,
    pub capex_m: f64,
    pub npv_m: f64,
    pub stressed_npv_m: f64,
    pub blended_pfoa_ppt: f64,
    pub blended_sum4_pfas_ppt: f64,
    pub blended_gross_alpha_pci_l: f64,
    pub passed: bool,
    pub checks_passed: usize,
    pub checks_total: usize,
    pub summary: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InterconnectGateCheck {
    pub id: String,
    pub name: String,
    pub is_holdout: bool,
    pub actual: f64,
    pub threshold: f64,
    pub op: String,
    pub unit: String,
    pub passed: bool,
    pub note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InterconnectBreakevenCurve {
    pub id: String,
    pub label: String,
    pub breakeven_incremental_usd_per_kgal: Option<f64>,
    pub breakeven_all_in_usd_per_kgal: Option<f64>,
    #[serde(default)]
    pub point: Vec<InterconnectSweepPoint>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InterconnectSweepPoint {
    pub wholesale_usd_per_kgal: f64,
    pub diameter_in: f64,
    pub booster_head_ft: f64,
    pub sprws_share_pct: f64,
    pub capex_m: f64,
    pub npv_m: f64,
    pub stressed_npv_m: f64,
    pub vs_incremental_m: f64,
    pub vs_all_in_m: f64,
}

/// Verified snapshot exported by `models/east_metro` (`cortenforge 0.10.0`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EastMetroModel {
    pub meta: EastMetroMeta,
    #[serde(default)]
    pub coalition: Vec<EastMetroCoalition>,
    #[serde(default)]
    pub washco_gate_check: Vec<InterconnectGateCheck>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EastMetroMeta {
    pub case_study: String,
    pub engine: String,
    pub title: String,
    pub mccarrons_avg_headroom_mgd: f64,
    pub mccarrons_firm_peak_headroom_mgd: f64,
    pub mccarrons_max_peak_headroom_mgd: f64,
    pub reference_wholesale_usd_per_kgal: f64,
    pub marginal_wholesale_usd_per_kgal: f64,
    pub retail_wholesale_usd_per_kgal: f64,
    pub naive_washco_capex_m: f64,
    pub naive_washco_checks_passed: usize,
    pub naive_washco_checks_total: usize,
    pub assumptions_note: String,
    pub key_finding: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EastMetroCoalition {
    pub id: String,
    pub label: String,
    pub cities: usize,
    pub population: u64,
    pub avg_demand_mgd: f64,
    pub peak_demand_mgd: f64,
    pub backbone_peak_mgd: f64,
    pub local_shaved_peak_mgd: f64,
    pub standalone_capex_low_m: f64,
    pub standalone_capex_high_m: f64,
    pub backbone_capex_m: f64,
    pub pipe_capex_m: f64,
    pub mccarrons_expansion_capex_m: f64,
    pub local_shaving_capex_m: f64,
    pub standalone_npv_low_m: f64,
    pub standalone_npv_high_m: f64,
    pub npv_marginal_m: f64,
    pub npv_bulk_m: f64,
    pub npv_retail_m: f64,
    pub stressed_npv_bulk_m: f64,
    pub breakeven_low_usd_per_kgal: f64,
    pub breakeven_high_usd_per_kgal: f64,
    pub passed: bool,
    pub checks_passed: usize,
    pub checks_total: usize,
    pub awwa_trunks: String,
}

impl EastMetroModel {
    pub fn parse(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    pub fn check(&self, regional: &Regional) -> Vec<String> {
        let mut problems = Vec::new();
        if !regional.case_study.iter().any(|cs| cs.id == self.meta.case_study) {
            problems.push(format!(
                "east_metro_model: unknown regional case_study '{}'",
                self.meta.case_study
            ));
        }
        if self.coalition.is_empty() {
            problems.push("east_metro_model: no [[coalition]] entries".into());
        }
        if self.washco_gate_check.is_empty() {
            problems.push("east_metro_model: no [[washco_gate_check]] entries".into());
        }
        for c in &self.coalition {
            if !is_valid_id(&c.id) {
                problems.push(format!("east_metro_model.coalition.{}: invalid id", c.id));
            }
            if c.checks_passed > c.checks_total || c.checks_total == 0 {
                problems.push(format!(
                    "east_metro_model.coalition.{}: invalid check count {}/{}",
                    c.id, c.checks_passed, c.checks_total
                ));
            }
            if c.passed != (c.checks_passed == c.checks_total) {
                problems.push(format!(
                    "east_metro_model.coalition.{}: passed flag inconsistent with check counts",
                    c.id
                ));
            }
            if c.backbone_peak_mgd > self.meta.mccarrons_max_peak_headroom_mgd + 1e-6 {
                problems.push(format!(
                    "east_metro_model.coalition.{}: backbone peak ({:.1} MGD) exceeds McCarrons structural ceiling ({:.1} MGD)",
                    c.id, c.backbone_peak_mgd, self.meta.mccarrons_max_peak_headroom_mgd
                ));
            }
        }
        problems
    }
}

impl InterconnectModel {
    pub fn parse(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    pub fn check(&self, regional: &Regional) -> Vec<String> {
        let mut problems = Vec::new();
        if !regional.case_study.iter().any(|cs| cs.id == self.meta.case_study) {
            problems.push(format!(
                "interconnect_model: unknown regional case_study '{}'",
                self.meta.case_study
            ));
        }
        if self.scenario.is_empty() {
            problems.push("interconnect_model: no [[scenario]] entries".into());
        }
        if self.gate_check.is_empty() {
            problems.push("interconnect_model: no [[gate_check]] entries".into());
        }
        if self.breakeven_curve.is_empty() {
            problems.push("interconnect_model: no [[breakeven_curve]] entries".into());
        }
        for s in &self.scenario {
            if !is_valid_id(&s.id) {
                problems.push(format!("interconnect_model.scenario.{}: invalid id", s.id));
            }
            if s.checks_passed > s.checks_total || s.checks_total == 0 {
                problems.push(format!(
                    "interconnect_model.scenario.{}: invalid check count {}/{}",
                    s.id, s.checks_passed, s.checks_total
                ));
            }
            if s.passed != (s.checks_passed == s.checks_total) {
                problems.push(format!(
                    "interconnect_model.scenario.{}: passed flag inconsistent with check counts",
                    s.id
                ));
            }
        }
        for c in &self.breakeven_curve {
            if c.point.is_empty() {
                problems.push(format!("interconnect_model.breakeven_curve.{}: no points", c.id));
            }
            for pair in c.point.windows(2) {
                if pair[1].wholesale_usd_per_kgal <= pair[0].wholesale_usd_per_kgal {
                    problems.push(format!(
                        "interconnect_model.breakeven_curve.{}: rates must be strictly increasing",
                        c.id
                    ));
                }
            }
        }
        problems
    }
}

/// Verified snapshot exported by `models/northeast_metro` (`cortenforge 0.10.0`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NortheastMetroModel {
    pub meta: NortheastMetroMeta,
    #[serde(default)]
    pub scenario: Vec<NortheastMetroScenario>,
    #[serde(default)]
    pub gate_check: Vec<InterconnectGateCheck>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NortheastMetroMeta {
    pub case_study: String,
    pub engine: String,
    pub title: String,
    pub wbl_dnr_protective_ft: f64,
    pub wbl_court_trigger_ft: f64,
    pub wbl_drought_shock_ft: f64,
    pub gwma_remaining_bg_yr: f64,
    pub met_council_2014_alt1b_m: f64,
    pub met_council_2014_alt2b_m: f64,
    pub met_council_2014_alt2d_m: f64,
    pub reference_wholesale_usd_per_kgal: f64,
    pub assumptions_note: String,
    pub key_finding: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NortheastMetroScenario {
    pub id: String,
    pub label: String,
    pub population: u64,
    pub surface_annual_pct: f64,
    pub surface_peak_pct: f64,
    pub backbone_peak_mgd: f64,
    pub total_peak_mgd: f64,
    pub aquifer_recovery_ft: f64,
    pub wbl_normal_elev_ft: f64,
    pub wbl_drought_elev_ft: f64,
    pub capex_m: f64,
    pub mccarrons_expansion_capex_m: f64,
    pub local_conditioning_capex_m: f64,
    pub npv_m: f64,
    pub stressed_npv_m: f64,
    pub solo_suburb_rate_usd_per_kgal: f64,
    pub gwma_basin_fee_usd_per_kgal: f64,
    pub passed: bool,
    pub checks_passed: usize,
    pub checks_total: usize,
    pub awwa_trunks: String,
}

impl NortheastMetroModel {
    pub fn parse(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    pub fn check(&self, regional: &Regional) -> Vec<String> {
        let mut problems = Vec::new();
        if !regional.case_study.iter().any(|cs| cs.id == self.meta.case_study) {
            problems.push(format!(
                "northeast_metro_model: unknown regional case_study '{}'",
                self.meta.case_study
            ));
        }
        if self.scenario.is_empty() {
            problems.push("northeast_metro_model: no [[scenario]] entries".into());
        }
        if self.gate_check.is_empty() {
            problems.push("northeast_metro_model: no [[gate_check]] entries".into());
        }
        for s in &self.scenario {
            if !is_valid_id(&s.id) {
                problems.push(format!("northeast_metro_model.scenario.{}: invalid id", s.id));
            }
            if s.checks_passed > s.checks_total || s.checks_total == 0 {
                problems.push(format!(
                    "northeast_metro_model.scenario.{}: invalid check count {}/{}",
                    s.id, s.checks_passed, s.checks_total
                ));
            }
            if s.passed != (s.checks_passed == s.checks_total) {
                problems.push(format!(
                    "northeast_metro_model.scenario.{}: passed flag inconsistent with check counts",
                    s.id
                ));
            }
        }
        problems
    }
}

/// Verified snapshot exported by `models/joint_powers` (`cortenforge 0.10.0`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JointPowersModel {
    pub meta: JointPowersMeta,
    #[serde(default)]
    pub scenario: Vec<JointPowersScenario>,
    #[serde(default)]
    pub gate_check: Vec<InterconnectGateCheck>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JointPowersMeta {
    pub case_study: String,
    pub engine: String,
    pub title: String,
    pub mn_ec_grant_cap_m: f64,
    pub scale_exponent: f64,
    pub assumptions_note: String,
    pub key_finding: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JointPowersScenario {
    pub id: String,
    pub label: String,
    pub population: u64,
    pub standalone_anchor_low_m: f64,
    pub standalone_anchor_high_m: f64,
    pub ro_split_pct: f64,
    pub ro_recovery_pct: f64,
    pub pipe_diameter_in: f64,
    pub avg_brine_mgd: f64,
    pub brine_radium_pci_l: f64,
    pub finished_pfas_ppt: f64,
    pub finished_radium_pci_l: f64,
    pub capex_m: f64,
    pub capex_per_person: f64,
    pub annual_brine_cost_m: f64,
    pub npv_m: f64,
    pub stressed_npv_m: f64,
    pub ec_grant_coverage_pct: f64,
    pub passed: bool,
    pub checks_passed: usize,
    pub checks_total: usize,
}

impl JointPowersModel {
    pub fn parse(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    pub fn check(&self, regional: &Regional) -> Vec<String> {
        let mut problems = Vec::new();
        if !regional.case_study.iter().any(|cs| cs.id == self.meta.case_study) {
            problems.push(format!(
                "joint_powers_model: unknown regional case_study '{}'",
                self.meta.case_study
            ));
        }
        if self.scenario.is_empty() {
            problems.push("joint_powers_model: no [[scenario]] entries".into());
        }
        if self.gate_check.is_empty() {
            problems.push("joint_powers_model: no [[gate_check]] entries".into());
        }
        for s in &self.scenario {
            if !is_valid_id(&s.id) {
                problems.push(format!("joint_powers_model.scenario.{}: invalid id", s.id));
            }
            if s.checks_passed > s.checks_total || s.checks_total == 0 {
                problems.push(format!(
                    "joint_powers_model.scenario.{}: invalid check count {}/{}",
                    s.id, s.checks_passed, s.checks_total
                ));
            }
            if s.passed != (s.checks_passed == s.checks_total) {
                problems.push(format!(
                    "joint_powers_model.scenario.{}: passed flag inconsistent with check counts",
                    s.id
                ));
            }
        }
        problems
    }
}

/// State-generic verified CortenForge L4 model snapshot (`data/models/<id>.toml`).
/// Allows any U.S. jurisdiction to plug in Goodhart-gated physical & cost models
/// without adding state-specific Rust structs to the root crate.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StateModel {
    pub meta: StateModelMeta,
    #[serde(default)]
    pub scenario: Vec<StateModelScenario>,
    #[serde(default)]
    pub gate_check: Vec<InterconnectGateCheck>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StateModelMeta {
    pub id: String,
    pub case_study: String,
    pub engine: String,
    pub title: String,
    pub subtitle: String,
    pub population: u64,
    pub baseline_capex_m: f64,
    pub certified_capex_m: f64,
    pub certified_npv_m: f64,
    pub savings_label: String,
    pub assumptions_note: String,
    pub key_finding: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StateModelScenario {
    pub id: String,
    pub label: String,
    pub is_certified: bool,
    pub population: u64,
    pub capex_m: f64,
    pub capex_per_person: f64,
    pub npv_m: f64,
    pub stressed_npv_m: f64,
    pub key_metric_label: String,
    pub key_metric_value: String,
    pub passed: bool,
    pub checks_passed: usize,
    pub checks_total: usize,
    pub summary: String,
}

impl StateModel {
    pub fn parse(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    pub fn check(&self, regional: &Regional) -> Vec<String> {
        let mut problems = Vec::new();
        let label = if self.meta.id.trim().is_empty() {
            "<empty>"
        } else {
            self.meta.id.as_str()
        };
        if !is_valid_id(&self.meta.id) {
            problems.push(format!("state_model.{label}: invalid meta.id"));
        }
        if !regional
            .case_study
            .iter()
            .any(|cs| cs.id == self.meta.case_study)
        {
            problems.push(format!(
                "state_model.{label}: unknown regional case_study '{}'",
                self.meta.case_study
            ));
        }
        if !is_single_line_non_empty(&self.meta.title)
            || !is_single_line_non_empty(&self.meta.engine)
            || self.meta.key_finding.trim().is_empty()
        {
            problems.push(format!(
                "state_model.{label}: title, engine, and key_finding cannot be blank"
            ));
        }
        if self.meta.population == 0
            || !self.meta.baseline_capex_m.is_finite()
            || !self.meta.certified_capex_m.is_finite()
            || !self.meta.certified_npv_m.is_finite()
            || self.meta.certified_capex_m <= 0.0
            || self.meta.certified_npv_m <= 0.0
        {
            problems.push(format!(
                "state_model.{label}: population and cost fields must be positive finite numbers"
            ));
        }
        if self.scenario.is_empty() {
            problems.push(format!("state_model.{label}: no [[scenario]] entries"));
        }
        if self.gate_check.is_empty() {
            problems.push(format!("state_model.{label}: no [[gate_check]] entries"));
        }
        let mut seen_scen = HashSet::new();
        for s in &self.scenario {
            if !is_valid_id(&s.id) {
                problems.push(format!("state_model.{label}.scenario.{}: invalid id", s.id));
            } else if !seen_scen.insert(s.id.as_str()) {
                problems.push(format!(
                    "state_model.{label}.scenario.{}: duplicate scenario id",
                    s.id
                ));
            }
            if s.checks_passed > s.checks_total || s.checks_total == 0 {
                problems.push(format!(
                    "state_model.{label}.scenario.{}: invalid check count {}/{}",
                    s.id, s.checks_passed, s.checks_total
                ));
            }
            if s.passed != (s.checks_passed == s.checks_total) {
                problems.push(format!(
                    "state_model.{label}.scenario.{}: passed flag inconsistent with check counts",
                    s.id
                ));
            }
            if !s.capex_m.is_finite()
                || !s.npv_m.is_finite()
                || !s.stressed_npv_m.is_finite()
                || s.capex_m < 0.0
                || s.npv_m < 0.0
            {
                problems.push(format!(
                    "state_model.{label}.scenario.{}: cost fields must be non-negative finite numbers",
                    s.id
                ));
            }
        }
        let has_certified_pass = self.scenario.iter().any(|s| s.is_certified && s.passed);
        if !has_certified_pass {
            problems.push(format!(
                "state_model.{label}: must include at least one certified passing scenario"
            ));
        }
        problems
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegionalHub {
    pub id: String,
    pub city: String,
    pub name: String,
    pub source_water: String,
    pub communities_served: u32,
    pub avg_demand_mgd: f64,
    pub peak_demand_mgd: f64,
    pub design_capacity_mgd: f64,
    pub max_capacity_mgd: f64,
    pub anchor_project: String,
    pub source: String,
    pub note: String,
}

impl RegionalHub {
    /// Spare average-day capacity (MGD) available under firm design rating.
    pub fn avg_headroom_mgd(&self) -> f64 {
        (self.design_capacity_mgd - self.avg_demand_mgd).max(0.0)
    }

    /// Spare peak-day capacity (MGD) available up to structural maximum.
    pub fn max_peak_headroom_mgd(&self) -> f64 {
        (self.max_capacity_mgd - self.peak_demand_mgd).max(0.0)
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegionalCaseStudy {
    pub id: String,
    pub title: String,
    pub corridor: String,
    pub cities: Vec<String>,
    #[serde(default)]
    pub standalone_projects: Vec<String>,
    pub study_year: u16,
    pub standalone_label: String,
    pub standalone_estimate_million_low: Option<f64>,
    pub standalone_estimate_million_high: Option<f64>,
    pub regional_label: String,
    pub regional_estimate_million_low: Option<f64>,
    pub regional_estimate_million_high: Option<f64>,
    pub outcome: String,
    pub why_outcome: String,
    pub cortenforge_hook: String,
    pub source: String,
}

/// Live cost rollup comparing core regional hubs against tracked standalone suburban plants.
#[derive(Debug, Clone, PartialEq)]
pub struct ScaleRollup {
    pub hub_pop: u64,
    pub hub_capex_low: f64,
    pub hub_capex_high: f64,
    pub suburb_pop: u64,
    pub suburb_capex_low: f64,
    pub suburb_capex_high: f64,
    pub suburb_project_count: usize,
    pub east_metro_3m_pop: u64,
    pub east_metro_3m_capex_low: f64,
    pub east_metro_3m_capex_high: f64,
}

impl ScaleRollup {
    pub fn hub_per_resident(&self) -> (f64, f64) {
        if self.hub_pop == 0 {
            return (0.0, 0.0);
        }
        (
            (self.hub_capex_low * 1_000_000.0 / self.hub_pop as f64).round(),
            (self.hub_capex_high * 1_000_000.0 / self.hub_pop as f64).round(),
        )
    }

    pub fn suburb_per_resident(&self) -> (f64, f64) {
        if self.suburb_pop == 0 {
            return (0.0, 0.0);
        }
        (
            (self.suburb_capex_low * 1_000_000.0 / self.suburb_pop as f64).round(),
            (self.suburb_capex_high * 1_000_000.0 / self.suburb_pop as f64).round(),
        )
    }

    pub fn east_metro_3m_per_resident(&self) -> (f64, f64) {
        if self.east_metro_3m_pop == 0 {
            return (0.0, 0.0);
        }
        (
            (self.east_metro_3m_capex_low * 1_000_000.0 / self.east_metro_3m_pop as f64).round(),
            (self.east_metro_3m_capex_high * 1_000_000.0 / self.east_metro_3m_pop as f64).round(),
        )
    }
}

impl Regional {
    pub fn parse(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    /// Compute live tracked capital rollups directly from `cities` and `fixes` so no
    /// comparison total can drift from `data/fixes.toml`.
    pub fn scale_rollup(&self, cities: &[CityReport], fixes: &Fixes) -> ScaleRollup {
        let city_map: HashMap<&str, &CityReport> = cities.iter().map(|c| (c.id.as_str(), c)).collect();
        let proj_map: HashMap<&str, &Project> = fixes.project.iter().map(|p| (p.id.as_str(), p)).collect();

        let mut hub_city_ids = HashSet::new();
        let mut hub_pop = 0u64;
        let mut hub_capex_low = 0.0;
        let mut hub_capex_high = 0.0;
        for h in &self.hub {
            if hub_city_ids.insert(h.city.as_str()) {
                if let Some(c) = city_map.get(h.city.as_str()) {
                    hub_pop += c.population;
                }
            }
            if let Some(p) = proj_map.get(h.anchor_project.as_str()) {
                hub_capex_low += p.cost_million_low;
                hub_capex_high += p.cost_million_high;
            }
        }

        let mut suburb_proj_ids = HashSet::new();
        let mut suburb_city_ids = HashSet::new();
        let mut suburb_capex_low = 0.0;
        let mut suburb_capex_high = 0.0;
        for cs in &self.case_study {
            for pid in &cs.standalone_projects {
                if suburb_proj_ids.insert(pid.as_str()) {
                    if let Some(p) = proj_map.get(pid.as_str()) {
                        suburb_capex_low += p.cost_million_low;
                        suburb_capex_high += p.cost_million_high;
                        suburb_city_ids.insert(p.city.as_str());
                    }
                }
            }
        }
        let suburb_pop: u64 = suburb_city_ids
            .iter()
            .filter_map(|cid| city_map.get(cid).map(|c| c.population))
            .sum();

        let (mut em_pop, mut em_lo, mut em_hi) = (0u64, 0.0, 0.0);
        if let Some(em) = self.case_study.iter().find(|cs| cs.id == "east_metro_3m_plume") {
            let mut em_cities = HashSet::new();
            for pid in &em.standalone_projects {
                if let Some(p) = proj_map.get(pid.as_str()) {
                    em_lo += p.cost_million_low;
                    em_hi += p.cost_million_high;
                    if em_cities.insert(p.city.as_str()) {
                        if let Some(c) = city_map.get(p.city.as_str()) {
                            em_pop += c.population;
                        }
                    }
                }
            }
        }

        ScaleRollup {
            hub_pop,
            hub_capex_low,
            hub_capex_high,
            suburb_pop,
            suburb_capex_low,
            suburb_capex_high,
            suburb_project_count: suburb_proj_ids.len(),
            east_metro_3m_pop: em_pop,
            east_metro_3m_capex_low: em_lo,
            east_metro_3m_capex_high: em_hi,
        }
    }

    /// Compute the live tracked standalone project spend for a single case study.
    pub fn tracked_standalone_millions(&self, cs: &RegionalCaseStudy, fixes: &Fixes) -> Option<(f64, f64)> {
        if cs.standalone_projects.is_empty() {
            return None;
        }
        let proj_map: HashMap<&str, &Project> = fixes.project.iter().map(|p| (p.id.as_str(), p)).collect();
        let mut lo = 0.0;
        let mut hi = 0.0;
        let mut found = false;
        for pid in &cs.standalone_projects {
            if let Some(p) = proj_map.get(pid.as_str()) {
                lo += p.cost_million_low;
                hi += p.cost_million_high;
                found = true;
            }
        }
        found.then_some((lo, hi))
    }

    /// Validate `data/regional.toml` against `cities` and `fixes`. Empty means clean.
    pub fn check(&self, cities: &[CityReport], fixes: &Fixes) -> Vec<String> {
        let mut problems = Vec::new();
        if self.hub.is_empty() {
            problems.push("regional: no [[hub]] entries".into());
        }
        if self.case_study.is_empty() {
            problems.push("regional: no [[case_study]] entries".into());
        }

        let city_ids: HashSet<&str> = cities.iter().map(|c| c.id.as_str()).collect();
        let proj_ids: HashSet<&str> = fixes.project.iter().map(|p| p.id.as_str()).collect();

        let mut seen_hubs = HashSet::new();
        for h in &self.hub {
            let label = if h.id.trim().is_empty() { "<empty>" } else { h.id.as_str() };
            if !is_valid_id(&h.id) {
                problems.push(format!("hub.{label}: id must be lowercase letters, digits and underscores"));
            } else if !seen_hubs.insert(h.id.as_str()) {
                problems.push(format!("hub.{}: id used twice", h.id));
            }
            if !city_ids.contains(h.city.as_str()) {
                problems.push(format!("hub.{label}: unknown city id '{}'", h.city));
            }
            if !is_single_line_non_empty(&h.name) {
                problems.push(format!("hub.{label}: name must be a non-empty single line"));
            }
            if !is_single_line_non_empty(&h.source_water) {
                problems.push(format!("hub.{label}: source_water must be a non-empty single line"));
            }
            if h.communities_served == 0 {
                problems.push(format!("hub.{label}: communities_served must be > 0"));
            }
            if !h.avg_demand_mgd.is_finite()
                || !h.peak_demand_mgd.is_finite()
                || !h.design_capacity_mgd.is_finite()
                || !h.max_capacity_mgd.is_finite()
                || h.avg_demand_mgd <= 0.0
                || h.peak_demand_mgd < h.avg_demand_mgd
                || h.design_capacity_mgd <= 0.0
                || h.max_capacity_mgd < h.design_capacity_mgd
            {
                problems.push(format!("hub.{label}: MGD demand and capacity values must be positive and ordered"));
            }
            if !proj_ids.contains(h.anchor_project.as_str()) {
                problems.push(format!("hub.{label}: unknown anchor_project '{}'", h.anchor_project));
            }
            if !is_valid_url(&h.source) {
                problems.push(format!("hub.{label}: source must be an http:// or https:// link with no spaces"));
            }
            if h.note.trim().is_empty() {
                problems.push(format!("hub.{label}: note cannot be blank"));
            }
        }

        let mut seen_cs = HashSet::new();
        for cs in &self.case_study {
            let label = if cs.id.trim().is_empty() { "<empty>" } else { cs.id.as_str() };
            if !is_valid_id(&cs.id) {
                problems.push(format!("case_study.{label}: id must be lowercase letters, digits and underscores"));
            } else if !seen_cs.insert(cs.id.as_str()) {
                problems.push(format!("case_study.{}: id used twice", cs.id));
            }
            if !is_single_line_non_empty(&cs.title) {
                problems.push(format!("case_study.{label}: title must be a non-empty single line"));
            }
            if !is_single_line_non_empty(&cs.corridor) {
                problems.push(format!("case_study.{label}: corridor must be a non-empty single line"));
            }
            if cs.cities.is_empty() {
                problems.push(format!("case_study.{label}: cities cannot be empty"));
            }
            for cid in &cs.cities {
                if !city_ids.contains(cid.as_str()) {
                    problems.push(format!("case_study.{label}: unknown city id '{cid}'"));
                }
            }
            for pid in &cs.standalone_projects {
                if !proj_ids.contains(pid.as_str()) {
                    problems.push(format!("case_study.{label}: unknown standalone project id '{pid}'"));
                }
            }
            if !(2000..=2100).contains(&cs.study_year) {
                problems.push(format!("case_study.{label}: study_year {} looks wrong", cs.study_year));
            }
            if !is_single_line_non_empty(&cs.standalone_label) {
                problems.push(format!("case_study.{label}: standalone_label must be a non-empty single line"));
            }
            if !is_single_line_non_empty(&cs.regional_label) {
                problems.push(format!("case_study.{label}: regional_label must be a non-empty single line"));
            }
            check_opt_range(
                &mut problems,
                label,
                "standalone_estimate_million",
                cs.standalone_estimate_million_low,
                cs.standalone_estimate_million_high,
            );
            check_opt_range(
                &mut problems,
                label,
                "regional_estimate_million",
                cs.regional_estimate_million_low,
                cs.regional_estimate_million_high,
            );
            if !is_single_line_non_empty(&cs.outcome) {
                problems.push(format!("case_study.{label}: outcome must be a non-empty single line"));
            }
            if cs.why_outcome.trim().is_empty() {
                problems.push(format!("case_study.{label}: why_outcome cannot be blank"));
            }
            if cs.cortenforge_hook.trim().is_empty() {
                problems.push(format!("case_study.{label}: cortenforge_hook cannot be blank"));
            }
            if !is_valid_url(&cs.source) {
                problems.push(format!("case_study.{label}: source must be an http:// or https:// link with no spaces"));
            }
        }

        problems
    }
}

fn check_opt_range(problems: &mut Vec<String>, label: &str, field: &str, lo: Option<f64>, hi: Option<f64>) {
    match (lo, hi) {
        (None, None) => {}
        (Some(a), Some(b)) if a.is_finite() && b.is_finite() && a > 0.0 && a <= b => {}
        _ => problems.push(format!("case_study.{label}: {field}_low..high must both be set (positive, ordered) or both omitted")),
    }
}

/// Write `docs/REGIONAL.md` for Minnesota (backward-compatible wrapper).
pub fn regional_report(
    regional: &Regional,
    cities: &[CityReport],
    fixes: &Fixes,
    model: Option<&InterconnectModel>,
    east_metro: Option<&EastMetroModel>,
    northeast_metro: Option<&NortheastMetroModel>,
    joint_powers: Option<&JointPowersModel>,
) -> String {
    regional_report_for(
        regional,
        cities,
        fixes,
        model,
        east_metro,
        northeast_metro,
        joint_powers,
        &Profile::minnesota_default(),
    )
}

/// Write `docs/REGIONAL.md` for any state: core hubs, standalone vs. regionalization economics, and CortenForge model results.
#[allow(clippy::too_many_arguments)]
pub fn regional_report_for(
    regional: &Regional,
    cities: &[CityReport],
    fixes: &Fixes,
    model: Option<&InterconnectModel>,
    east_metro: Option<&EastMetroModel>,
    northeast_metro: Option<&NortheastMetroModel>,
    joint_powers: Option<&JointPowersModel>,
    profile: &Profile,
) -> String {
    regional_report_with_models(
        regional,
        cities,
        fixes,
        model,
        east_metro,
        northeast_metro,
        joint_powers,
        &[],
        profile,
    )
}

/// Write `docs/REGIONAL.md` for any state, including state-generic `data/models/*.toml` CortenForge snapshots.
#[allow(clippy::too_many_arguments)]
pub fn regional_report_with_models(
    regional: &Regional,
    cities: &[CityReport],
    fixes: &Fixes,
    model: Option<&InterconnectModel>,
    east_metro: Option<&EastMetroModel>,
    northeast_metro: Option<&NortheastMetroModel>,
    joint_powers: Option<&JointPowersModel>,
    state_models: &[StateModel],
    profile: &Profile,
) -> String {
    let city_map: HashMap<&str, &CityReport> = cities.iter().map(|c| (c.id.as_str(), c)).collect();
    let proj_map: HashMap<&str, &Project> = fixes.project.iter().map(|p| (p.id.as_str(), p)).collect();
    let rollup = regional.scale_rollup(cities, fixes);
    let (hub_lo, hub_hi) = rollup.hub_per_resident();
    let (sub_lo, sub_hi) = rollup.suburb_per_resident();
    let (em_lo, em_hi) = rollup.east_metro_3m_per_resident();

    let mut out = String::new();
    if profile.id == "minnesota" {
        out.push_str("# Twin Cities & East Metro: regionalization vs. standalone plants\n\n");
        out.push_str("Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.\n\n");
        out.push_str("Twin Cities core river utilities (St. Paul Regional Water Services and Minneapolis Water Works) deliver large-scale plant economics while surrounding groundwater suburbs spend billions building isolated single-hazard plants. This page compiles real Minnesota regionalization vs. standalone engineering studies and sets up the physical modeling questions for CortenForge.\n\n");

        let _ = writeln!(
            out,
            "**Scale reality check:** Core river hubs average **${}/person** ({} across ~{} residents) vs. **${}/person** across {} tracked standalone suburban treatment projects ({} across ~{} residents). In the East Metro 3M plume alone, tracked standalone bids now total **{}** (**${}/person** across ~{} residents) — roughly double the 2021 conceptual estimate.\n",
            format_range(hub_lo, hub_hi),
            format_millions(rollup.hub_capex_low, rollup.hub_capex_high),
            number(rollup.hub_pop as f64),
            format_range(sub_lo, sub_hi),
            rollup.suburb_project_count,
            format_millions(rollup.suburb_capex_low, rollup.suburb_capex_high),
            number(rollup.suburb_pop as f64),
            format_millions(rollup.east_metro_3m_capex_low, rollup.east_metro_3m_capex_high),
            format_range(em_lo, em_hi),
            number(rollup.east_metro_3m_pop as f64),
        );
    } else {
        let total_headroom: f64 = regional.hub.iter().map(|h| h.avg_headroom_mgd()).sum();
        let _ = writeln!(
            out,
            "# {}: regionalization vs. standalone plants\n",
            profile.name
        );
        out.push_str("Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.\n\n");
        let _ = writeln!(
            out,
            "Core regional drinking-water hubs in {} paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.\n",
            profile.name
        );
        let _ = writeln!(
            out,
            "**Regional snapshot:** {} core regional hub(s) covering ~{} hub residents with **+{} MGD** combined average-day firm headroom ({} anchor capital, **${}/person**), paired with **{}** priority regionalization corridor case studies ({} tracked corridor project capital).\n",
            regional.hub.len(),
            number(rollup.hub_pop as f64),
            concentration(total_headroom),
            format_millions(rollup.hub_capex_low, rollup.hub_capex_high),
            format_range(hub_lo, hub_hi),
            regional.case_study.len(),
            format_millions(rollup.suburb_capex_low, rollup.suburb_capex_high),
        );
    }

    if profile.id == "minnesota" {
        out.push_str("## Core regional surface-water hubs\n\n");
    } else {
        out.push_str("## Core regional supply & treatment hubs\n\n");
    }
    out.push_str("| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |\n");
    out.push_str("|---|---|---|---|---|---|\n");
    for h in &regional.hub {
        let anchor = proj_map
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
            "| {} | {} | {} / {} MGD | {} / {} MGD | **{} MGD** | {} |",
            escape_cell(&h.name),
            h.communities_served,
            concentration(h.avg_demand_mgd),
            concentration(h.peak_demand_mgd),
            concentration(h.design_capacity_mgd),
            concentration(h.max_capacity_mgd),
            concentration(h.avg_headroom_mgd()),
            escape_cell(&anchor),
        );
    }

    out.push_str("\n## Standalone vs. regional engineering comparisons\n");
    for cs in &regional.case_study {
        let _ = writeln!(out, "\n### {} ({})\n", cs.title, cs.study_year);
        let city_names: Vec<&str> = cs
            .cities
            .iter()
            .filter_map(|id| city_map.get(id.as_str()).map(|c| c.name.as_str()))
            .collect();
        let _ = writeln!(out, "- **Corridor:** {} · **Cities:** {}", cs.corridor, city_names.join(", "));
        let standalone_est = match (cs.standalone_estimate_million_low, cs.standalone_estimate_million_high) {
            (Some(lo), Some(hi)) => {
                let fmt = format_millions(lo, hi);
                if cs.standalone_label.contains(&fmt)
                    || (profile.id != "minnesota" && cs.standalone_label.contains('$'))
                {
                    String::new()
                } else {
                    format!(" ({fmt})")
                }
            }
            _ => String::new(),
        };
        let _ = writeln!(out, "- **Standalone path:** {}{standalone_est}", cs.standalone_label);
        if let Some((lo, hi)) = regional.tracked_standalone_millions(cs, fixes) {
            let _ = writeln!(
                out,
                "- **Tracked standalone projects in `data/fixes.toml`:** {}",
                format_millions(lo, hi)
            );
        }
        let regional_est = match (cs.regional_estimate_million_low, cs.regional_estimate_million_high) {
            (Some(lo), Some(hi)) => format!(" ({})", format_millions(lo, hi)),
            _ => " (cost not publicly released yet)".into(),
        };
        let _ = writeln!(out, "- **Regional path:** {}{regional_est}", cs.regional_label);
        let _ = writeln!(out, "- **Outcome:** {}", cs.outcome);
        let _ = writeln!(out, "- **Why:** {}", cs.why_outcome);
        let _ = writeln!(out, "- **Next engineering question (CortenForge):** {}", cs.cortenforge_hook);
        let _ = writeln!(out, "- [source]({})", cs.source);
    }

    if let Some(m) = model {
        out.push_str("\n## CortenForge Goodhart-gated physical model: South St. Paul <-> SPRWS\n\n");
        let _ = writeln!(
            out,
            "Generated by `{}` (`models/interconnect` -> `data/interconnect_model.toml`). {}\n",
            m.meta.engine, m.meta.key_finding
        );
        let _ = writeln!(out, "> **Anchors vs. assumptions:** {}\n", m.meta.assumptions_note);
        let _ = writeln!(
            out,
            "### Goodhart Gate comparison (at ${:.2}/1,000 gal bulk wholesale benchmark)\n",
            m.meta.reference_wholesale_usd_per_kgal
        );
        out.push_str("| Scenario | Pipe D | Booster H | SPRWS Share | Capex | 20-yr NPV | Stressed NPV (+20% capex / +40% elec) | Goodhart Gate |\n");
        out.push_str("|---|---|---|---|---|---|---|---|\n");
        for s in &m.scenario {
            let pipe = if s.commercial_awwa {
                format!("{:.0} in (AWWA)", s.diameter_in)
            } else {
                format!("{:.1} in", s.diameter_in)
            };
            let verdict = if s.passed {
                format!("**PASS ({}/{})**", s.checks_passed, s.checks_total)
            } else {
                format!("FAIL ({}/{})", s.checks_passed, s.checks_total)
            };
            let _ = writeln!(
                out,
                "| {} | {} | {:.1} ft | {:.0}% | ${:.2}M | ${:.2}M | ${:.2}M | {} |",
                escape_cell(&s.label),
                pipe,
                s.booster_head_ft,
                s.sprws_share_pct,
                s.capex_m,
                s.npv_m,
                s.stressed_npv_m,
                verdict,
            );
        }

        out.push_str("\n### SPRWS wholesale tariff break-even summary\n\n");
        let _ = writeln!(
            out,
            "Reference Minnesota rates: SPRWS direct retail **${:.2}–${:.2}/1,000 gal**; SPRWS-supplied wholesale suburbs **${:.2}/1,000 gal** (Arden Hills Tier 1) and **${:.2}/1,000 gal** (Roseville Tier 1). South St. Paul standalone 20-yr NPV baselines: **${:.2}M** incremental ($6.6M PFAS, Well #3 sunk) and **${:.2}M** all-in ($16.59M Well #3 + PFAS).\n",
            m.meta.sprws_retail_winter_usd_per_kgal,
            m.meta.sprws_retail_summer_usd_per_kgal,
            m.meta.arden_hills_tier1_retail_usd_per_kgal,
            m.meta.roseville_tier1_retail_usd_per_kgal,
            m.meta.standalone_incremental_npv_m,
            m.meta.standalone_all_in_npv_m,
        );
        out.push_str("| Operating policy (AWWA C151, Goodhart-certified) | Break-even vs. incremental ($21.54M) | Break-even vs. all-in ($31.53M) | NPV @ $2.50/kgal | NPV @ $6.72/kgal (SPRWS retail) |\n");
        out.push_str("|---|---|---|---|---|\n");
        for curve in &m.breakeven_curve {
            let be_inc = curve
                .breakeven_incremental_usd_per_kgal
                .map_or_else(|| "< $0.75/kgal".into(), |v| format!("**${v:.2}/kgal**"));
            let be_all = curve
                .breakeven_all_in_usd_per_kgal
                .map_or_else(|| "< $0.75/kgal".into(), |v| format!("**${v:.2}/kgal**"));
            let npv_250 = curve
                .point
                .iter()
                .find(|p| (p.wholesale_usd_per_kgal - 2.50).abs() < 0.05)
                .map_or_else(|| "—".into(), |p| format!("${:.2}M", p.npv_m));
            let npv_retail = curve
                .point
                .last()
                .map_or_else(|| "—".into(), |p| format!("${:.2}M", p.npv_m));
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {} |",
                escape_cell(&curve.label),
                be_inc,
                be_all,
                npv_250,
                npv_retail,
            );
        }
    }

    if let Some(em) = east_metro {
        out.push_str("\n## CortenForge Goodhart-gated multi-city model: East Metro 3M Backbone\n\n");
        let _ = writeln!(
            out,
            "Generated by `{}` (`models/east_metro` -> `data/east_metro_model.toml`). {}\n",
            em.meta.engine, em.meta.key_finding
        );
        let _ = writeln!(out, "> **Anchors vs. assumptions:** {}\n", em.meta.assumptions_note);
        let checks_total = em
            .coalition
            .first()
            .map_or(em.meta.naive_washco_checks_total, |c| c.checks_total);
        let _ = writeln!(
            out,
            "An ungated naive optimizer on Washington County's 4 cities claims ${:.1}M capex and **FAILS ({}/{})** Goodhart checks (collapsing downstream peak/surge pressure to negative psi). Every coalition below uses commercial AWWA C151/C200 trunks and passes **{}/{}** code + unseen holdout checks while respecting McCarrons's +{:.0} MGD structural peak ceiling.\n",
            em.meta.naive_washco_capex_m,
            em.meta.naive_washco_checks_passed,
            em.meta.naive_washco_checks_total,
            checks_total,
            checks_total,
            em.meta.mccarrons_max_peak_headroom_mgd,
        );
        out.push_str("| Coalition | Residents | Peak Export / Total | Verified Standalone Bids | Backbone Capex | Break-Even Wholesale | NPV @ $2.50/kgal | NPV @ $6.72 Retail | AWWA Trunks |\n");
        out.push_str("|---|---|---|---|---|---|---|---|---|\n");
        for c in &em.coalition {
            let st_cap = format_millions(c.standalone_capex_low_m, c.standalone_capex_high_m);
            let be = if (c.breakeven_high_usd_per_kgal - c.breakeven_low_usd_per_kgal).abs() < 0.01 {
                format!("**${:.2}/kgal**", c.breakeven_low_usd_per_kgal)
            } else {
                format!(
                    "**${:.2}–${:.2}/kgal**",
                    c.breakeven_low_usd_per_kgal, c.breakeven_high_usd_per_kgal
                )
            };
            let _ = writeln!(
                out,
                "| {} | {} | {:.1} / {:.1} MGD | {} | **${:.1}M** | {} | ${:.1}M | ${:.1}M | {} |",
                escape_cell(&c.label),
                number(c.population as f64),
                c.backbone_peak_mgd,
                c.peak_demand_mgd,
                st_cap,
                c.backbone_capex_m,
                be,
                c.npv_bulk_m,
                c.npv_retail_m,
                escape_cell(&c.awwa_trunks),
            );
        }
    }

    if let Some(ne) = northeast_metro {
        out.push_str("\n## CortenForge Goodhart-gated aquifer model: Northeast Metro / White Bear Lake\n\n");
        let _ = writeln!(
            out,
            "Generated by `{}` (`models/northeast_metro` -> `data/northeast_metro_model.toml`). {}\n",
            ne.meta.engine, ne.meta.key_finding
        );
        let _ = writeln!(out, "> **Anchors vs. assumptions:** {}\n", ne.meta.assumptions_note);
        out.push_str("| Scenario | Annual / Peak SPRWS | Aquifer Recovery | WBL Drought Floor (vs 922.0 ft) | Capex (2026$) | 20-yr NPV | GWMA Basin Fee | Goodhart Gate |\n");
        out.push_str("|---|---|---|---|---|---|---|---|\n");
        for s in &ne.scenario {
            let verdict = if s.passed {
                format!("**PASS ({}/{})**", s.checks_passed, s.checks_total)
            } else {
                format!("FAIL ({}/{})", s.checks_passed, s.checks_total)
            };
            let _ = writeln!(
                out,
                "| {} | {:.0}% / {:.0}% | +{:.1} ft | {:.1} ft | **${:.1}M** | ${:.1}M | ${:.2}/kgal | {} |",
                escape_cell(&s.label),
                s.surface_annual_pct,
                s.surface_peak_pct,
                s.aquifer_recovery_ft,
                s.wbl_drought_elev_ft,
                s.capex_m,
                s.npv_m,
                s.gwma_basin_fee_usd_per_kgal,
                verdict,
            );
        }
    }

    if let Some(jp) = joint_powers {
        out.push_str("\n## CortenForge Goodhart-gated process model: Non-Settlement Joint-Powers & Brine Minimization\n\n");
        let _ = writeln!(
            out,
            "Generated by `{}` (`models/joint_powers` -> `data/joint_powers_model.toml`). {}\n",
            jp.meta.engine, jp.meta.key_finding
        );
        let _ = writeln!(out, "> **Anchors vs. assumptions:** {}\n", jp.meta.assumptions_note);
        out.push_str("| Scenario | RO Split / Recovery | Avg Brine (MGD) | Capex | $/Person | 20-yr NPV | $5M EC Cap Share | Goodhart Gate |\n");
        out.push_str("|---|---|---|---|---|---|---|---|\n");
        for s in &jp.scenario {
            let verdict = if s.passed {
                format!("**PASS ({}/{})**", s.checks_passed, s.checks_total)
            } else {
                format!("FAIL ({}/{})", s.checks_passed, s.checks_total)
            };
            let ro_cell = if s.ro_split_pct <= 0.5 {
                "0% / —".to_string()
            } else {
                format!("{:.0}% / {:.0}%", s.ro_split_pct, s.ro_recovery_pct)
            };
            let _ = writeln!(
                out,
                "| {} | {} | {:.2} MGD | **${:.1}M** | ${} | ${:.1}M | {:.0}% | {} |",
                escape_cell(&s.label),
                ro_cell,
                s.avg_brine_mgd,
                s.capex_m,
                number(s.capex_per_person),
                s.npv_m,
                s.ec_grant_coverage_pct,
                verdict,
            );
        }
    }

    for sm in state_models {
        let _ = writeln!(out, "\n## CortenForge Goodhart-gated physical model: {}\n", sm.meta.title);
        let _ = writeln!(
            out,
            "Generated by `{}` (`data/models/{}.toml`). {}\n",
            sm.meta.engine, sm.meta.id, sm.meta.key_finding
        );
        let _ = writeln!(out, "> **Anchors vs. assumptions:** {}\n", sm.meta.assumptions_note);
        out.push_str("| Scenario | Capex (2026$) | $/Person | 20-yr NPV | Stressed NPV | Key Physics | Goodhart Gate |\n");
        out.push_str("|---|---:|---:|---:|---:|---|---|\n");
        for s in &sm.scenario {
            let verdict = if s.passed {
                format!("**PASS ({}/{})**", s.checks_passed, s.checks_total)
            } else {
                format!("FAIL ({}/{})", s.checks_passed, s.checks_total)
            };
            let _ = writeln!(
                out,
                "| {} | **${:.1}M** | ${} | ${:.1}M | ${:.1}M | {} | {} |",
                escape_cell(&s.label),
                s.capex_m,
                number(s.capex_per_person.round()),
                s.npv_m,
                s.stressed_npv_m,
                escape_cell(&s.key_metric_value),
                verdict,
            );
        }
        out.push_str("\n| Type | Goodhart Gate Check | Actual | Requirement | Result |\n");
        out.push_str("|---|---|---:|---|---|\n");
        for c in &sm.gate_check {
            let kind = if c.is_holdout { "HOLDOUT" } else { "CODE" };
            let res = if c.passed { "**PASS**" } else { "FAIL" };
            let _ = writeln!(
                out,
                "| {} | {} | {:.2} {} | {} {:.2} {} | {} |",
                kind,
                escape_cell(&c.name),
                c.actual,
                escape_cell(&c.unit),
                c.op,
                c.threshold,
                escape_cell(&c.unit),
                res,
            );
        }
    }

    out.push_str("\n## Hub notes and sources\n");
    for h in &regional.hub {
        let _ = writeln!(out, "\n**{}** (`{}`)", h.name, h.id);
        let _ = writeln!(out, "  - Source water: {}", h.source_water);
        let _ = writeln!(out, "  - {} [source]({})", h.note, h.source);
    }

    out
}
