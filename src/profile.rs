//! Jurisdiction profile (`data/profile.toml`) making the scorecard, report,
//! and static site engine reusable across any U.S. state while keeping
//! Minnesota as the default root configuration.

use crate::{is_single_line_non_empty, is_valid_id};
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PyramidTier {
    /// L1: National federal baseline (EPA DWINSA, CWNS, SDWIS, USGS).
    L1Baseline = 1,
    /// L2: State regulatory overrides, agencies & funding streams.
    L2StateRules = 2,
    /// L3: Metro CCR city tap checks + auto-matched fix plans & state seams.
    L3MetroTaps = 3,
    /// L4: CortenForge physical models + 10-year Regional Blueprint + Live WASM Sandbox.
    L4Blueprint = 4,
}

impl PyramidTier {
    pub fn level(self) -> u8 {
        self as u8
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::L1Baseline => "L1",
            Self::L2StateRules => "L2",
            Self::L3MetroTaps => "L3",
            Self::L4Blueprint => "L4",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::L1Baseline => "Baseline",
            Self::L2StateRules => "State Rules",
            Self::L3MetroTaps => "City Taps",
            Self::L4Blueprint => "Blueprint",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::L1Baseline => "L1 · National Federal Baseline",
            Self::L2StateRules => "L2 · State Rules & Agencies",
            Self::L3MetroTaps => "L3 · Metro Tap Checks",
            Self::L4Blueprint => "L4 · Blueprint & Live WASM",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JurisdictionKind {
    #[default]
    State,
    Territory,
    TribalOverlay,
}

impl JurisdictionKind {
    pub fn is_overlay(self) -> bool {
        self == Self::TribalOverlay
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClimateProfile {
    #[default]
    WaterRich,
    Arid,
    Mixed,
}

impl ClimateProfile {
    pub fn label(self) -> &'static str {
        match self {
            Self::WaterRich => "water-rich / cold-climate",
            Self::Arid => "arid / water-scarce",
            Self::Mixed => "mixed supply / seasonal stress",
        }
    }

    pub fn global_peer_phrase(self) -> &'static str {
        match self {
            Self::WaterRich => "cold-climate global leaders",
            Self::Arid => "global water-scarcity leaders",
            Self::Mixed => "global best-in-class water leaders",
        }
    }
}

/// Uniform federal baseline indicators used for apples-to-apples 52-jurisdiction
/// priority triage ranking (Census Vintage 2025 + EPA ECHO/SDWIS + EPA UCMR 5).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FederalTriage {
    /// U.S. Census Bureau Vintage 2025 resident population estimate (July 1, 2025).
    pub population: u64,
    pub population_year: u16,
    pub population_source: String,
    /// Active Community Water Systems (EPA ECHO/SDWIS).
    pub cws_count: u32,
    /// Active CWS with at least one 3-year health-based SDWA violation (MCL, MRDL, TT).
    pub cws_health_vio_count: u32,
    /// Residents served by active CWS with 3-year health-based SDWA violations.
    pub cws_health_vio_pop: u64,
    /// Active CWS designated EPA Serious Violators (Enforcement Targeting Tool >= 11).
    pub cws_serious_vio_count: u32,
    pub echo_source: String,
    /// Utilities tested for PFAS in EPA UCMR 5 (July 2026 release).
    pub ucmr5_pfas_tested_pws: u32,
    /// Utilities with >=1 UCMR 5 entry-point sample above 2024 EPA PFAS MCLs.
    pub ucmr5_pfas_exceed_pws: u32,
    /// Residents served by UCMR 5 PFAS-tested CWS (joined to EPA ECHO).
    pub ucmr5_pfas_tested_pop: u64,
    /// Residents served by UCMR 5 utilities exceeding 2024 EPA PFAS MCLs.
    pub ucmr5_pfas_exceed_pop: u64,
    pub ucmr5_source: String,
}

impl FederalTriage {
    /// Share (%) of active community water systems with 3-year health violations.
    pub fn health_vio_sys_pct(&self) -> f64 {
        if self.cws_count == 0 {
            0.0
        } else {
            100.0 * (self.cws_health_vio_count as f64) / (self.cws_count as f64)
        }
    }

    /// Share (%) of active community water systems flagged as EPA Serious Violators.
    pub fn serious_vio_sys_pct(&self) -> f64 {
        if self.cws_count == 0 {
            0.0
        } else {
            100.0 * (self.cws_serious_vio_count as f64) / (self.cws_count as f64)
        }
    }

    /// Share (%) of UCMR 5 tested utilities exceeding 2024 EPA PFAS MCLs.
    pub fn pfas_exceed_sys_pct(&self) -> f64 {
        if self.ucmr5_pfas_tested_pws == 0 {
            0.0
        } else {
            100.0 * (self.ucmr5_pfas_exceed_pws as f64) / (self.ucmr5_pfas_tested_pws as f64)
        }
    }

    /// Share (%) of UCMR 5 tested population served by utilities exceeding 2024 EPA PFAS MCLs.
    pub fn pfas_exceed_pop_pct(&self) -> f64 {
        if self.ucmr5_pfas_tested_pop == 0 {
            0.0
        } else {
            100.0 * (self.ucmr5_pfas_exceed_pop as f64) / (self.ucmr5_pfas_tested_pop as f64)
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub short_name: String,
    pub metro_name: String,
    pub metro_tap_label: Option<String>,
    pub flagship_city: String,
    pub flagship_city_id: String,
    #[serde(default)]
    pub secondary_city_ids: Vec<String>,
    #[serde(default)]
    pub kind: JurisdictionKind,
    #[serde(default)]
    pub climate: ClimateProfile,
    pub health_agency: Option<String>,
    pub utilities_label: Option<String>,
    pub site_title: Option<String>,
    pub site_description: Option<String>,
    pub tagline: Option<String>,
    #[serde(default)]
    pub has_wasm_sandbox: bool,
    pub grants_label: Option<String>,
    pub grants_report_label: Option<String>,
    pub loans_label: Option<String>,
    pub loans_report_label: Option<String>,
    pub loans_short_label: Option<String>,
    pub watershed_title: Option<String>,
    pub watershed_report_label: Option<String>,
    pub watershed_note: Option<String>,
    pub watershed_payer: Option<String>,
    pub one_time_title: Option<String>,
    pub one_time_report_label: Option<String>,
    pub one_time_note: Option<String>,
    pub one_time_payer: Option<String>,
    #[serde(default)]
    pub federal_triage: Option<FederalTriage>,
}

impl Profile {
    pub fn parse(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    /// Built-in Minnesota profile used when `data/profile.toml` is omitted.
    pub fn minnesota_default() -> Self {
        Self {
            id: "minnesota".into(),
            name: "Minnesota".into(),
            short_name: "MN".into(),
            metro_name: "St. Paul Metro".into(),
            metro_tap_label: Some("St. Paul / East & North Metro".into()),
            flagship_city: "St. Paul".into(),
            flagship_city_id: "st_paul".into(),
            secondary_city_ids: vec!["minneapolis".into()],
            kind: JurisdictionKind::State,
            climate: ClimateProfile::WaterRich,
            health_agency: Some("Minnesota Department of Health".into()),
            utilities_label: Some("965 community utilities".into()),
            site_title: Some(
                "Minnesota Water — St. Paul Metro & Statewide Global Benchmark Scorecard".into(),
            ),
            site_description: Some(
                "Sourced, zero-drift scorecard of Minnesota and St. Paul metro drinking water against global best-in-class benchmarks, health standards, project costs, and governance."
                    .into(),
            ),
            tagline: Some(
                "St. Paul Metro & Statewide Scorecard — Measuring the Gap to Global Best-in-Class"
                    .into(),
            ),
            has_wasm_sandbox: true,
            grants_label: Some("Recurring grants (WIF + PSIG)".into()),
            grants_report_label: Some("Recurring state infrastructure grants (WIF + PSIG)".into()),
            loans_label: Some("Sustainable PFA loans (DWSRF + CWSRF)".into()),
            loans_report_label: Some(
                "Recurring low-interest loans (DWSRF + CWSRF sustainable capacity)".into(),
            ),
            loans_short_label: Some("sustainable PFA loans".into()),
            watershed_title: Some(
                "Recurring Watershed & Source Protection (Legacy Clean Water Fund)".into(),
            ),
            watershed_report_label: Some(
                "*Separate:* Recurring watershed & source protection (Clean Water Fund)".into(),
            ),
            watershed_note: Some(
                "Dedicated 3/8% sales tax split across 7 agencies for lakes, rivers, farm buffers & monitoring — not municipal drinking-water treatment plants or lead lines."
                    .into(),
            ),
            watershed_payer: Some("State Legacy 3/8% sales tax".into()),
            one_time_title: Some("Finite One-Time Infrastructure Pots".into()),
            one_time_report_label: Some(
                "*Separate:* Finite one-time infrastructure pots (LSLR, 3M settlement, IIJA EC)"
                    .into(),
            ),
            one_time_note: Some(
                "Lead Service Line Replacement ($527M committed vs. $1.5B need), 3M East Metro PFAS Settlement ($720M–$820M, East Metro only), and IIJA Emerging Contaminants ($40.4M–$65M)."
                    .into(),
            ),
            one_time_payer: Some("State GF/bonds, federal IIJA, 3M settlement".into()),
            federal_triage: None,
        }
    }

    pub fn check(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if !is_valid_id(&self.id) {
            problems.push(format!(
                "profile.id: '{}' must start with a lowercase letter and use only a-z, 0-9 and _",
                self.id
            ));
        } else if matches!(self.id.as_str(), "standard" | "state" | "local") {
            problems.push(format!("profile.id: '{}' is reserved", self.id));
        }
        if !is_single_line_non_empty(&self.name) {
            problems.push("profile.name: must be a non-empty single line".into());
        }
        if !is_single_line_non_empty(&self.short_name) {
            problems.push("profile.short_name: must be a non-empty single line".into());
        }
        if !is_single_line_non_empty(&self.metro_name) {
            problems.push("profile.metro_name: must be a non-empty single line".into());
        }
        if !is_single_line_non_empty(&self.flagship_city) {
            problems.push("profile.flagship_city: must be a non-empty single line".into());
        }
        if !is_valid_id(&self.flagship_city_id) {
            problems.push(format!(
                "profile.flagship_city_id: '{}' must be lowercase letters, digits and underscores",
                self.flagship_city_id
            ));
        }
        for cid in &self.secondary_city_ids {
            if !is_valid_id(cid) {
                problems.push(format!(
                    "profile.secondary_city_ids: '{cid}' must be lowercase letters, digits and underscores"
                ));
            }
        }
        for (field, val) in [
            ("metro_tap_label", &self.metro_tap_label),
            ("health_agency", &self.health_agency),
            ("utilities_label", &self.utilities_label),
            ("site_title", &self.site_title),
            ("site_description", &self.site_description),
            ("tagline", &self.tagline),
            ("grants_label", &self.grants_label),
            ("grants_report_label", &self.grants_report_label),
            ("loans_label", &self.loans_label),
            ("loans_report_label", &self.loans_report_label),
            ("loans_short_label", &self.loans_short_label),
            ("watershed_title", &self.watershed_title),
            ("watershed_report_label", &self.watershed_report_label),
            ("watershed_note", &self.watershed_note),
            ("watershed_payer", &self.watershed_payer),
            ("one_time_title", &self.one_time_title),
            ("one_time_report_label", &self.one_time_report_label),
            ("one_time_note", &self.one_time_note),
            ("one_time_payer", &self.one_time_payer),
        ] {
            if let Some(s) = val {
                if s.trim().is_empty() {
                    problems.push(format!("profile.{field}: cannot be blank"));
                }
            }
        }
        if let Some(ft) = &self.federal_triage {
            if ft.population == 0 {
                problems.push("profile.federal_triage.population: must be > 0".into());
            }
            if ft.cws_health_vio_count > ft.cws_count {
                problems.push(
                    "profile.federal_triage.cws_health_vio_count: exceeds cws_count".into(),
                );
            }
            if ft.cws_serious_vio_count > ft.cws_count {
                problems.push(
                    "profile.federal_triage.cws_serious_vio_count: exceeds cws_count".into(),
                );
            }
            if ft.ucmr5_pfas_exceed_pws > ft.ucmr5_pfas_tested_pws {
                problems.push(
                    "profile.federal_triage.ucmr5_pfas_exceed_pws: exceeds ucmr5_pfas_tested_pws"
                        .into(),
                );
            }
            if ft.ucmr5_pfas_exceed_pop > ft.ucmr5_pfas_tested_pop {
                problems.push(
                    "profile.federal_triage.ucmr5_pfas_exceed_pop: exceeds ucmr5_pfas_tested_pop"
                        .into(),
                );
            }
            for (field, url) in [
                ("population_source", &ft.population_source),
                ("echo_source", &ft.echo_source),
                ("ucmr5_source", &ft.ucmr5_source),
            ] {
                if !url.starts_with("https://") && !url.starts_with("http://") {
                    problems.push(format!(
                        "profile.federal_triage.{field}: must be an http(s) URL"
                    ));
                }
            }
        }
        problems
    }

    pub fn metro_tap_label(&self) -> &str {
        self.metro_tap_label.as_deref().unwrap_or(&self.metro_name)
    }

    pub fn health_agency_label(&self) -> String {
        self.health_agency
            .clone()
            .unwrap_or_else(|| format!("{} state health/environmental agency", self.name))
    }

    pub fn site_title(&self) -> String {
        self.site_title.clone().unwrap_or_else(|| {
            format!(
                "{} Water — {} & Statewide Global Benchmark Scorecard",
                self.name, self.metro_name
            )
        })
    }

    pub fn site_description(&self) -> String {
        self.site_description.clone().unwrap_or_else(|| {
            format!(
                "Sourced, zero-drift scorecard of {} and {} drinking water against global best-in-class benchmarks, health standards, project costs, and governance.",
                self.name, self.metro_name
            )
        })
    }

    pub fn tagline(&self) -> String {
        self.tagline.clone().unwrap_or_else(|| {
            format!(
                "{} & Statewide Scorecard — Measuring the Gap to Global Best-in-Class",
                self.metro_name
            )
        })
    }

    pub fn grants_label(&self) -> &str {
        self.grants_label
            .as_deref()
            .unwrap_or("Recurring state infrastructure grants")
    }

    pub fn grants_report_label(&self) -> &str {
        self.grants_report_label
            .as_deref()
            .unwrap_or("Recurring state infrastructure grants")
    }

    pub fn loans_label(&self) -> &str {
        self.loans_label
            .as_deref()
            .unwrap_or("Sustainable SRF loans (DWSRF + CWSRF)")
    }

    pub fn loans_report_label(&self) -> &str {
        self.loans_report_label
            .as_deref()
            .unwrap_or("Recurring low-interest loans (DWSRF + CWSRF sustainable capacity)")
    }

    pub fn loans_short_label(&self) -> &str {
        self.loans_short_label
            .as_deref()
            .unwrap_or("sustainable SRF loans")
    }

    pub fn watershed_title(&self) -> &str {
        self.watershed_title
            .as_deref()
            .unwrap_or("Recurring Watershed & Source Protection")
    }

    pub fn watershed_report_label(&self) -> &str {
        self.watershed_report_label
            .as_deref()
            .unwrap_or("*Separate:* Recurring watershed & source protection")
    }

    pub fn watershed_note(&self) -> &str {
        self.watershed_note.as_deref().unwrap_or(
            "Dedicated watershed, aquifer, and source-protection programs — kept separate from municipal treatment plants and distribution pipes.",
        )
    }

    pub fn watershed_payer(&self) -> &str {
        self.watershed_payer
            .as_deref()
            .unwrap_or("State / regional watershed funding")
    }

    pub fn one_time_title(&self) -> &str {
        self.one_time_title
            .as_deref()
            .unwrap_or("Finite One-Time Infrastructure Pots")
    }

    pub fn one_time_report_label(&self) -> &str {
        self.one_time_report_label
            .as_deref()
            .unwrap_or("*Separate:* Finite one-time infrastructure pots")
    }

    pub fn one_time_note(&self) -> &str {
        self.one_time_note.as_deref().unwrap_or(
            "Temporary federal IIJA grants, one-time state appropriations, or legal settlements that cannot be counted as permanent annual funding.",
        )
    }

    pub fn one_time_payer(&self) -> &str {
        self.one_time_payer
            .as_deref()
            .unwrap_or("State appropriations, federal IIJA, or settlements")
    }
}
