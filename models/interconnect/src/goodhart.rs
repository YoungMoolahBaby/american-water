//! Independent Goodhart Gate & holdout stress-test suite.
//!
//! Any optimization objective is vulnerable to Goodhart's Law: minimizing raw
//! 20-year NPV on nominal average-day hydraulics incentivizes undersized pipes,
//! underpowered boosters, stagnant oversized pipes, or under-blended PFAS/radium
//! water. This module audits any candidate [`DesignVars`] independently against
//! Ten States Standards, Year-20 pipe aging, Minnesota 4 deg C winter viscosity
//! (Darcy-Weisbach cross-check), +25% dry-summer demand surge, -10 psi SPRWS
//! tie-in pressure sag, water-age chloramine decay limits, and drinking-water
//! quality standards.

use std::fmt;

use crate::physics::{
    BlendedQuality, CostBreakdown, DesignVars, FlowHydraulics, MGD_TO_GPM, NU_WATER_4C_FT2_S,
    NU_WATER_20C_FT2_S, SiteParams, eval_blended_quality, eval_costs, eval_flow_hydraulics,
};

/// Drinking-water quality policy enforced by the Goodhart Gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QualityPolicy {
    /// U.S. EPA legal limits (2029 PFOA <= 4.0 ppt, Gross Alpha <= 15.0 pCi/L, Radium <= 5.0 pCi/L).
    EpaLegal2029,
    /// Global best-in-class benchmark (Denmark's 2.0 ppt legal limit on sum-of-4-PFAS
    /// plus EPA health-protective low radionuclide target <= 5.0 pCi/L gross alpha).
    GlobalBestInClass,
}

impl QualityPolicy {
    /// Human-readable policy label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::EpaLegal2029 => "EPA 2029 Legal Bar (PFOA <= 4.0 ppt, Gross Alpha <= 15 pCi/L)",
            Self::GlobalBestInClass => {
                "Global Best-in-Class (Denmark Sum-4-PFAS <= 2.0 ppt, Gross Alpha <= 5 pCi/L)"
            }
        }
    }

    /// Maximum allowed blended PFOA (ppt).
    #[must_use]
    pub const fn max_pfoa_ppt(self) -> f64 {
        match self {
            Self::EpaLegal2029 => 4.0,
            Self::GlobalBestInClass => 1.0,
        }
    }

    /// Maximum allowed blended sum-of-4-PFAS (ppt).
    #[must_use]
    pub const fn max_sum4_pfas_ppt(self) -> f64 {
        match self {
            Self::EpaLegal2029 => 15.0,
            Self::GlobalBestInClass => 2.0,
        }
    }

    /// Maximum allowed blended gross alpha (pCi/L).
    #[must_use]
    pub const fn max_gross_alpha_pci_l(self) -> f64 {
        match self {
            Self::EpaLegal2029 => 15.0,
            Self::GlobalBestInClass => 5.0,
        }
    }
}

/// One individual Goodhart Gate check outcome.
#[derive(Debug, Clone)]
pub struct GateCheck {
    /// Short machine-friendly identifier.
    pub id: &'static str,
    /// Human-readable check name.
    pub name: &'static str,
    /// Whether this check is a holdout stress scenario (not nominal average-day).
    pub is_holdout: bool,
    /// Observed physical value.
    pub actual: f64,
    /// Required bound value.
    pub threshold: f64,
    /// Comparison operator (`">="` or `"<="`).
    pub op: &'static str,
    /// Physical unit label.
    pub unit: &'static str,
    /// Pass/fail verdict.
    pub passed: bool,
    /// Plain-language failure explanation if failed, or margin note if passed.
    pub note: String,
}

/// Complete independent audit report produced by [`GoodhartGate::audit`].
#[derive(Debug, Clone)]
pub struct GoodhartReport {
    pub policy: QualityPolicy,
    pub design: DesignVars,
    pub costs: CostBreakdown,
    /// Out-of-distribution economic stress NPV: +20% capital overrun and +40% electricity rate ($).
    pub stressed_npv_usd: f64,
    pub quality: BlendedQuality,
    pub avg_hyd: FlowHydraulics,
    pub peak_aged_hyd: FlowHydraulics,
    pub fire_aged_sag_hyd: FlowHydraulics,
    pub winter_dw_peak_hyd: FlowHydraulics,
    pub checks: Vec<GateCheck>,
}

impl GoodhartReport {
    /// True only if EVERY engineering, water-quality, and holdout check passed.
    #[must_use]
    pub fn passed(&self) -> bool {
        self.checks.iter().all(|c| c.passed)
    }

    /// Count of passed checks.
    #[must_use]
    pub fn passed_count(&self) -> usize {
        self.checks.iter().filter(|c| c.passed).count()
    }

    /// All failed checks.
    #[must_use]
    pub fn failures(&self) -> Vec<&GateCheck> {
        self.checks.iter().filter(|c| !c.passed).collect()
    }
}

impl fmt::Display for GoodhartReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let verdict = if self.passed() { "PASS" } else { "REJECTED" };
        writeln!(
            f,
            "Goodhart Gate Verdict: {verdict} ({}/{} checks passed) [{}]",
            self.passed_count(),
            self.checks.len(),
            self.policy.label()
        )?;
        for c in &self.checks {
            let status = if c.passed { "PASS" } else { "FAIL" };
            let tag = if c.is_holdout { "[HOLDOUT]" } else { "[CODE]   " };
            writeln!(
                f,
                "  [{status}] {tag} {:<36} actual={:>7.2} {} {} {:>6.2} {}  ({})",
                c.name, c.actual, c.unit, c.op, c.threshold, c.unit, c.note
            )?;
        }
        Ok(())
    }
}

/// Independent Goodhart Gate auditor.
#[derive(Debug, Clone, Copy)]
pub struct GoodhartGate {
    pub policy: QualityPolicy,
}

impl GoodhartGate {
    /// Create a Goodhart Gate enforcing `policy`.
    #[must_use]
    pub const fn new(policy: QualityPolicy) -> Self {
        Self { policy }
    }

    /// Independently audit a candidate design across nominal, code, and holdout stress scenarios.
    #[must_use]
    pub fn audit(&self, site: &SiteParams, design: DesignVars) -> GoodhartReport {
        let costs = eval_costs(site, design);
        let quality = eval_blended_quality(site, design.sprws_share);

        let avg_pipe_mgd = design.sprws_share * site.avg_demand_mgd;
        let peak_mgd = site.peak_demand_mgd;
        let fire_total_mgd = site.peak_demand_mgd + site.fire_flow_gpm / MGD_TO_GPM;

        // Nominal average-day (new pipe, 20C, nominal supply)
        let avg_hyd = eval_flow_hydraulics(
            site,
            design,
            avg_pipe_mgd,
            site.hw_c_new,
            site.dw_roughness_new_ft,
            NU_WATER_20C_FT2_S,
            site.sprws_supply_psi,
        );

        // Holdout 1: Year-20 degraded roughness (C=100) at peak day
        let peak_aged_hyd = eval_flow_hydraulics(
            site,
            design,
            peak_mgd,
            site.hw_c_aged,
            site.dw_roughness_aged_ft,
            NU_WATER_20C_FT2_S,
            site.sprws_supply_psi,
        );

        // Holdout 2: Year-20 degraded roughness + -10 psi SPRWS summer supply sag at peak + fire flow
        let sag_supply_psi = site.sprws_supply_psi - 10.0;
        let fire_aged_sag_hyd = eval_flow_hydraulics(
            site,
            design,
            fire_total_mgd,
            site.hw_c_aged,
            site.dw_roughness_aged_ft,
            NU_WATER_20C_FT2_S,
            sag_supply_psi,
        );

        // Holdout 3: +25% dry-summer demand surge at aged pipe roughness
        let surge_peak_mgd = peak_mgd * 1.25;
        let surge_hyd = eval_flow_hydraulics(
            site,
            design,
            surge_peak_mgd,
            site.hw_c_aged,
            site.dw_roughness_aged_ft,
            NU_WATER_20C_FT2_S,
            sag_supply_psi,
        );

        // Holdout 4: Minnesota 4 deg C winter water Darcy-Weisbach independent friction cross-check
        let winter_dw_peak_hyd = eval_flow_hydraulics(
            site,
            design,
            peak_mgd,
            site.hw_c_aged,
            site.dw_roughness_aged_ft,
            NU_WATER_4C_FT2_S,
            site.sprws_supply_psi,
        );

        let mut checks = Vec::with_capacity(12);

        // 1. Ten States normal average-day delivery pressure >= 50 psi
        checks.push(check_ge(
            "normal_pressure",
            "Normal-day delivery pressure",
            false,
            avg_hyd.delivery_psi_hw,
            50.0,
            "psi",
            "Ten States normal service target",
        ));

        // 2. Year-20 aged pipe peak-day delivery pressure >= 35 psi
        checks.push(check_ge(
            "peak_aged_pressure",
            "Year-20 (C=100) peak-day pressure",
            true,
            peak_aged_hyd.delivery_psi_hw,
            35.0,
            "psi",
            "Ten States min working pressure after 20 yr roughness decay",
        ));

        // 3. Year-20 aged pipe + -10 psi SPRWS sag fire-flow residual >= 20 psi
        checks.push(check_ge(
            "fire_aged_sag_pressure",
            "Year-20 + -10 psi sag fire pressure",
            true,
            fire_aged_sag_hyd.delivery_psi_hw,
            20.0,
            "psi",
            "Ten States fire-flow floor under regional summer pressure sag",
        ));

        // 4. Dry-summer +25% demand surge + sag pressure >= 30 psi
        checks.push(check_ge(
            "dry_summer_surge_pressure",
            "+25% dry-summer surge pressure",
            true,
            surge_hyd.delivery_psi_hw,
            30.0,
            "psi",
            "Out-of-distribution heatwave demand & tie-in pressure sag",
        ));

        // 5. 4 deg C winter Darcy-Weisbach cross-check >= 35 psi
        checks.push(check_ge(
            "winter_dw_pressure",
            "4C winter Darcy-Weisbach pressure",
            true,
            winter_dw_peak_hyd.delivery_psi_dw,
            35.0,
            "psi",
            "Independent Swamee-Jain friction check at MN 4C water viscosity",
        ));

        // 6. Peak-day velocity <= 5.0 ft/s (scour / water-hammer / lead-scale protection)
        checks.push(check_le(
            "peak_velocity_max",
            "Peak-day scour velocity cap",
            false,
            peak_aged_hyd.velocity_ft_s,
            5.0,
            "ft/s",
            "Limits surge & scale stripping into SSP lead/iron mains",
        ));

        // 7. Fire-flow velocity <= 8.0 ft/s
        checks.push(check_le(
            "fire_velocity_max",
            "Fire-flow velocity cap",
            false,
            fire_aged_sag_hyd.velocity_ft_s,
            8.0,
            "ft/s",
            "Structural & transient-surge ceiling during 2,500 gpm fire",
        ));

        // 8. Average-day minimum velocity >= 0.75 ft/s (prevents stagnation / oversized pipe gaming)
        checks.push(check_ge(
            "avg_velocity_min",
            "Average-day anti-stagnation velocity",
            false,
            avg_hyd.velocity_ft_s,
            0.75,
            "ft/s",
            "Prevents sediment drop-out in oversized or under-utilized mains",
        ));

        // 9. Transmission-main water age <= 24 hr (chloramine / nitrification guard)
        checks.push(check_le(
            "water_age_max",
            "Corridor water age (chloramine)",
            false,
            avg_hyd.residence_time_hr,
            24.0,
            "hr",
            "Prevents chloramine decay and nitrification in corridor main",
        ));

        // 10. Blended drinking-water PFOA compliance
        checks.push(check_le(
            "blended_pfoa",
            "Blended PFOA compliance",
            false,
            quality.pfoa_ppt,
            self.policy.max_pfoa_ppt(),
            "ppt",
            "No untreated groundwater PFAS loophole",
        ));

        // 11. Blended drinking-water sum-of-4-PFAS compliance
        checks.push(check_le(
            "blended_sum4_pfas",
            "Blended Sum-4-PFAS compliance",
            false,
            quality.sum4_pfas_ppt,
            self.policy.max_sum4_pfas_ppt(),
            "ppt",
            "Checked against policy PFAS ceiling (Denmark 2 ppt in global mode)",
        ));

        // 12. Blended gross alpha compliance
        checks.push(check_le(
            "blended_gross_alpha",
            "Blended Gross Alpha compliance",
            false,
            quality.gross_alpha_pci_l,
            self.policy.max_gross_alpha_pci_l(),
            "pCi/L",
            "SSP raw wells reached 21 pCi/L in 2025",
        ));

        // 13. Locked Minnesota frost-depth & corrosion-control integrity floor
        let integrity_ok = site.frost_burial_depth_ft >= 7.5
            && site.n_plus_one_redundancy
            && site.corrosion_control_capex_usd >= 400_000.0
            && site.corrosion_control_om_usd_yr >= 50_000.0;
        checks.push(GateCheck {
            id: "locked_integrity_floors",
            name: "MN frost depth, N+1 & corrosion floor",
            is_holdout: false,
            actual: if integrity_ok { 1.0 } else { 0.0 },
            threshold: 1.0,
            op: ">=",
            unit: "flag",
            passed: integrity_ok,
            note: if integrity_ok {
                format!(
                    "{:.1} ft cover, N+1 pumps, ${:.0}k corrosion capex locked",
                    site.frost_burial_depth_ft,
                    site.corrosion_control_capex_usd / 1_000.0
                )
            } else {
                "Optimizer/config violated locked MN frost-depth, N+1, or lead corrosion-control floor"
                    .to_owned()
            },
        });

        // Out-of-distribution economic stress: +20% capital overrun & +40% electricity tariff
        let mut stressed_site = site.clone();
        stressed_site.electricity_usd_per_kwh *= 1.40;
        let stressed_costs = eval_costs(&stressed_site, design);
        let stressed_npv_usd =
            stressed_costs.total_capex_usd * 1.20 + stressed_costs.pv_opex_usd;

        GoodhartReport {
            policy: self.policy,
            design,
            costs,
            stressed_npv_usd,
            quality,
            avg_hyd,
            peak_aged_hyd,
            fire_aged_sag_hyd,
            winter_dw_peak_hyd,
            checks,
        }
    }
}

fn check_ge(
    id: &'static str,
    name: &'static str,
    is_holdout: bool,
    actual: f64,
    threshold: f64,
    unit: &'static str,
    rationale: &str,
) -> GateCheck {
    let passed = actual.is_finite() && actual >= threshold;
    let margin = actual - threshold;
    let note = if passed {
        format!("+{margin:.2} {unit} margin; {rationale}")
    } else {
        format!("SHORT by {:.2} {unit}; {rationale}", -margin)
    };
    GateCheck {
        id,
        name,
        is_holdout,
        actual,
        threshold,
        op: ">=",
        unit,
        passed,
        note,
    }
}

fn check_le(
    id: &'static str,
    name: &'static str,
    is_holdout: bool,
    actual: f64,
    threshold: f64,
    unit: &'static str,
    rationale: &str,
) -> GateCheck {
    let passed = actual.is_finite() && actual <= threshold;
    let margin = threshold - actual;
    let note = if passed {
        format!("{margin:.2} {unit} headroom; {rationale}")
    } else {
        format!("OVER by {:.2} {unit}; {rationale}", -margin)
    };
    GateCheck {
        id,
        name,
        is_holdout,
        actual,
        threshold,
        op: "<=",
        unit,
        passed,
        note,
    }
}
