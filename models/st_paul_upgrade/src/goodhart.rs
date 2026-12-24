//! Independent out-of-distribution Goodhart Gate for bringing St. Paul (SPRWS)
//! to global best-in-class while complying with US EPA SWTR disinfection law.
//!
//! Catches every classic urban-utility optimizer shortcut:
//!   - Delaying lead service line dig-out to exploit the 3.5% discount rate -> fails
//!     cumulative child lead-exposure cap & EPA LCRI 10-year deadline under unseen
//!     unknown-line discovery shock (55% vs 35% of 6,084 unknowns)!
//!   - Undersizing McCarrons post-filter GAC or stretching carbon changeout -> fails
//!     Denmark 2.0 ppt PFAS, MDH 0.24 ppt PFOA, Dutch 25 ppb TTHM, and MDH 0.10 ppb
//!     anatoxin-a under unseen summer drought/algae spike (+40% DOC, +50% PFAS, 2x bloom)!
//!   - Using acoustic leak sensors alone while slashing 100-year cast-iron main renewal ->
//!     fails unseen -25 deg C Minnesota Polar Vortex winter main-break surge!
//!   - Trying to mimic Dutch 0 mg/L chlorine distribution -> rejected by locked US EPA SWTR
//!     chloramine residual floor (`>= 0.5 mg/L`)!

use std::fmt;

use crate::system::{StPaulDesign, StPaulParams, StPaulResult, StressScenario, eval_st_paul};

#[derive(Debug, Clone)]
pub struct StPaulGateCheck {
    pub id: &'static str,
    pub name: &'static str,
    pub is_holdout: bool,
    pub actual: f64,
    pub threshold: f64,
    pub op: &'static str,
    pub unit: &'static str,
    pub passed: bool,
    pub note: String,
}

#[derive(Debug, Clone)]
pub struct StPaulGoodhartReport {
    pub label: String,
    pub design: StPaulDesign,
    pub nominal: StPaulResult,
    pub drought_holdout: StPaulResult,
    pub winter_holdout: StPaulResult,
    pub unknown_lsl_holdout: StPaulResult,
    pub stressed_npv_m: f64,
    pub checks: Vec<StPaulGateCheck>,
}

impl StPaulGoodhartReport {
    #[must_use]
    pub fn passed(&self) -> bool {
        self.checks.iter().all(|c| c.passed)
    }

    #[must_use]
    pub fn passed_count(&self) -> usize {
        self.checks.iter().filter(|c| c.passed).count()
    }

    #[must_use]
    pub fn failures(&self) -> Vec<&StPaulGateCheck> {
        self.checks.iter().filter(|c| !c.passed).collect()
    }
}

impl fmt::Display for StPaulGoodhartReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let v = if self.passed() { "PASS" } else { "REJECTED" };
        writeln!(
            f,
            "St. Paul Global Best-in-Class Gate: {v} ({}/{}) [{}]",
            self.passed_count(),
            self.checks.len(),
            self.label
        )?;
        for c in &self.checks {
            let st = if c.passed { "PASS" } else { "FAIL" };
            let tag = if c.is_holdout { "[HOLDOUT]" } else { "[CODE]   " };
            writeln!(
                f,
                "  [{st}] {tag} {:<40} actual={:>7.2} {} {} {:>6.2} {}  ({})",
                c.name, c.actual, c.unit, c.op, c.threshold, c.unit, c.note
            )?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct StPaulGoodhartGate;

impl StPaulGoodhartGate {
    #[must_use]
    pub fn audit(
        params: &StPaulParams,
        label: impl Into<String>,
        design: StPaulDesign,
    ) -> StPaulGoodhartReport {
        let nominal = eval_st_paul(params, design, StressScenario::nominal());
        let drought = eval_st_paul(params, design, StressScenario::summer_drought_algae());
        let winter = eval_st_paul(params, design, StressScenario::polar_vortex_winter());
        let unknown_shock = eval_st_paul(params, design, StressScenario::unknown_lead_shock());

        let mut checks = Vec::with_capacity(12);

        // 1. Dutch 5 ppb lead bar (post-program 90th pct)
        checks.push(check_le(
            "dutch_lead_bar",
            "Post-program lead 90th pct (Dutch bar)",
            false,
            nominal.post_program_lead_90th_ppb,
            5.0,
            "ppb",
            "Beats Netherlands 5 ppb statutory lead limit (down from 8.0 ppb today)",
        ));

        // 2. Cumulative unmitigated LSL exposure cap (prevents delaying dig-out without interim filters)
        checks.push(check_le(
            "interim_lead_exposure",
            "Unmitigated LSL exposure during dig-out",
            false,
            nominal.unmitigated_lsl_home_years / 1_000.0,
            25.0,
            "k home-yr",
            "Caps cumulative lead-pipe exposure via fast dig-out + interim NSF-53 filters",
        ));

        // 3. Denmark 2.0 ppt legal sum-of-4-PFAS bar
        checks.push(check_le(
            "denmark_pfas_bar",
            "Finished Sum-4-PFAS (Denmark bar)",
            false,
            nominal.finished_sum4_pfas_ppt,
            2.0,
            "ppt",
            "Beats Denmark's 2.0 ppt legal sum-of-4-PFAS bar (down from 3.38 ppt)",
        ));

        // 4. MDH 0.24 ppt PFOA Health-Based Value (nominal)
        checks.push(check_le(
            "mdh_pfoa_hbv",
            "Finished PFOA (MDH 2024 HBV)",
            false,
            nominal.finished_pfoa_ppt,
            0.24,
            "ppt",
            "Meets Minnesota Dept. of Health's 0.24 ppt PFOA health-based value",
        ));

        // 5. Dutch 25 ppb TTHM cap (while maintaining US EPA SWTR chloramine residual!)
        checks.push(check_le(
            "dutch_tthm_bar",
            "Finished TTHM (Dutch 25 ppb cap)",
            false,
            nominal.finished_tthm_ppb,
            25.0,
            "ppb",
            "Beats Dutch 25 ppb TTHM cap while keeping US EPA SWTR chloramine residual",
        ));

        // 6. Low HAA5 health bar (<= 18 ppb, 70% below EPA's 60 ppb legal limit)
        checks.push(check_le(
            "low_haa5_bar",
            "Finished HAA5 (low-DBP target)",
            false,
            nominal.finished_haa5_ppb,
            18.0,
            "ppb",
            "Cuts haloacetic acids ~50% below today's 29.4 ppb level",
        ));

        // 7. Dutch 6.5% cold-climate water-loss benchmark
        checks.push(check_le(
            "dutch_water_loss",
            "Distribution water loss (Dutch bar)",
            false,
            nominal.water_loss_pct,
            6.5,
            "%",
            "Matches Netherlands 6.5% cold-climate water-loss benchmark (down from 9.7%)",
        ));

        // 8. Locked US EPA SWTR chloramine + MN frost-depth integrity floor
        let integrity_ok =
            params.swtr_chloramine_mg_l >= 0.5 && params.frost_burial_depth_ft >= 7.5;
        checks.push(StPaulGateCheck {
            id: "swtr_and_frost_floor",
            name: "US EPA SWTR residual & MN frost depth",
            is_holdout: false,
            actual: if integrity_ok { 1.0 } else { 0.0 },
            threshold: 1.0,
            op: ">=",
            unit: "flag",
            passed: integrity_ok,
            note: format!(
                "{:.1} mg/L chloramine locked (US law bars Dutch 0-chlorine) & {:.1} ft frost cover",
                params.swtr_chloramine_mg_l, params.frost_burial_depth_ft
            ),
        });

        // 9. UNSEEN HOLDOUT: Summer drought + algae bloom (+40% DOC, +50% PFAS) -> PFAS <= 2.0 ppt
        checks.push(check_le(
            "drought_pfas_holdout",
            "Summer drought (+50% PFAS/+40% DOC)",
            true,
            drought.finished_sum4_pfas_ppt,
            2.0,
            "ppt",
            "Unseen drought/algae spike must still beat Denmark's 2.0 ppt PFAS legal bar",
        ));

        // 10. UNSEEN HOLDOUT: Summer drought + 2x algae bloom -> TTHM <= 25 ppb & anatoxin <= 0.10 ppb
        let bloom_ratio = (drought.finished_tthm_ppb / 25.0).max(drought.finished_peak_anatoxin_ppb / 0.10);
        checks.push(check_le(
            "bloom_dbp_toxin_holdout",
            "2x algae bloom TTHM & anatoxin-a index",
            true,
            bloom_ratio,
            1.0,
            "x cap",
            &format!(
                "Unseen bloom: TTHM={:.1}<=25 ppb, anatoxin={:.3}<=0.10 ppb",
                drought.finished_tthm_ppb, drought.finished_peak_anatoxin_ppb
            ),
        ));

        // 11. UNSEEN HOLDOUT: -25C Polar Vortex main-break surge -> breaks <= 14/100mi & loss <= 7.0%
        let vortex_index = (winter.breaks_per_100mi_yr / 14.0).max(winter.water_loss_pct / 7.0);
        checks.push(check_le(
            "polar_vortex_holdout",
            "-25C Polar Vortex breaks & leak surge",
            true,
            vortex_index,
            1.0,
            "x cap",
            &format!(
                "Unseen deep freeze: {:.1}<=14 breaks/100mi, {:.2}%<=7.0% loss",
                winter.breaks_per_100mi_yr, winter.water_loss_pct
            ),
        ));

        // 12. UNSEEN HOLDOUT: 55% of 6,084 unknown lines are lead (+1,217 surprise lines) -> <= 10.0 yr LCRI
        checks.push(check_le(
            "unknown_lsl_shock_holdout",
            "55% unknown-line lead shock deadline",
            true,
            unknown_shock.lsl_completion_years,
            10.0,
            "yr",
            "Unseen +1,217 surprise lead lines must still finish within 10-yr EPA LCRI window",
        ));

        // Out-of-distribution economic stress: +20% incremental capex & +40% carbon/power O&M
        let mut sp = params.clone();
        sp.gac_regen_usd_per_lb *= 1.40;
        sp.electricity_usd_per_kwh *= 1.40;
        let sc = eval_st_paul(&sp, design, StressScenario::nominal());
        let stressed_npv_m = sc.incremental_net_npv_m * 1.20;

        StPaulGoodhartReport {
            label: label.into(),
            design,
            nominal,
            drought_holdout: drought,
            winter_holdout: winter,
            unknown_lsl_holdout: unknown_shock,
            stressed_npv_m,
            checks,
        }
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
) -> StPaulGateCheck {
    let passed = actual.is_finite() && actual <= threshold;
    let margin = threshold - actual;
    let note = if passed {
        format!("+{margin:.2} {unit} margin; {rationale}")
    } else {
        format!("EXCEEDED by {:.2} {unit}; {rationale}", -margin)
    };
    StPaulGateCheck {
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
