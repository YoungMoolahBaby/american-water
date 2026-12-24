//! Independent out-of-distribution Goodhart Gate for hybrid RO/GAC brine-minimization
//! and joint-powers consolidation plants.
//!
//! Catches every classic membrane/treatment optimizer loophole:
//!   - Bypassing RO to save capex -> fails radium / gross alpha / Denmark 2 ppt PFAS!
//!   - Cranking RO recovery to 92% to minimize sewer brine fees -> fails silica scaling
//!     (`> 150 mg/L` irreversible membrane fouling) and MCES radium sewer discharge cap
//!     (`> 50 pCi/L` under unseen +20% raw aquifer hardness/radium spike)!
//!   - Running 100% un-remineralized RO permeate -> corrosive low-TDS water (`< 60 mg/L`)!
//!   - Ignoring 4 deg C Minnesota groundwater viscosity -> exceeds 260 psi brackish RO vessel rating!

use std::fmt;

use crate::process::{NonSettlementCase, PlantDesign, ProcessParams, ProcessResult, eval_process};

#[derive(Debug, Clone)]
pub struct JpGateCheck {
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
pub struct JpGoodhartReport {
    pub case_id: &'static str,
    pub case_label: &'static str,
    pub design: PlantDesign,
    pub nominal: ProcessResult,
    pub stressed_npv_m: f64,
    pub checks: Vec<JpGateCheck>,
}

impl JpGoodhartReport {
    #[must_use]
    pub fn passed(&self) -> bool {
        self.checks.iter().all(|c| c.passed)
    }

    #[must_use]
    pub fn passed_count(&self) -> usize {
        self.checks.iter().filter(|c| c.passed).count()
    }

    #[must_use]
    pub fn failures(&self) -> Vec<&JpGateCheck> {
        self.checks.iter().filter(|c| !c.passed).collect()
    }
}

impl fmt::Display for JpGoodhartReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let v = if self.passed() { "PASS" } else { "REJECTED" };
        writeln!(
            f,
            "Joint-Powers Goodhart Gate: {v} ({}/{}) [{}]",
            self.passed_count(),
            self.checks.len(),
            self.case_label
        )?;
        for c in &self.checks {
            let st = if c.passed { "PASS" } else { "FAIL" };
            let tag = if c.is_holdout { "[HOLDOUT]" } else { "[CODE]   " };
            writeln!(
                f,
                "  [{st}] {tag} {:<38} actual={:>7.2} {} {} {:>6.2} {}  ({})",
                c.name, c.actual, c.unit, c.op, c.threshold, c.unit, c.note
            )?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct JointPowersGoodhartGate;

impl JointPowersGoodhartGate {
    #[must_use]
    pub fn audit(
        params: &ProcessParams,
        case: &NonSettlementCase,
        design: PlantDesign,
    ) -> JpGoodhartReport {
        let nominal = eval_process(params, case, design, 1.0, false);
        // Unseen Holdout 1: +20% seasonal raw-well hardness, silica & radium spike
        let spike = eval_process(params, case, design, 1.20, false);
        // Unseen Holdout 2: 4 deg C Minnesota deep-winter groundwater viscosity + 20% spike
        let winter_4c = eval_process(params, case, design, 1.20, true);

        let mut checks = Vec::with_capacity(10);

        // 1. Denmark global best-in-class sum-of-4-PFAS <= 2.0 ppt
        checks.push(check_le(
            "finished_pfas",
            "Finished Sum-4-PFAS (Denmark bar)",
            false,
            nominal.finished_sum4_pfas_ppt,
            2.0,
            "ppt",
            "Meets Denmark's 2.0 ppt legal sum-of-4-PFAS global benchmark",
        ));

        // 2. Health-protective combined radium <= 2.0 pCi/L (well below 5.0 EPA legal bar)
        checks.push(check_le(
            "finished_radium",
            "Finished Combined Radium",
            false,
            nominal.finished_radium_pci_l,
            2.0,
            "pCi/L",
            "Cuts bedrock radium well below EPA's 5 pCi/L legal ceiling",
        ));

        // 3. Health-protective gross alpha <= 5.0 pCi/L (1/3 of EPA's 15 pCi/L legal bar)
        checks.push(check_le(
            "finished_gross_alpha",
            "Finished Gross Alpha",
            false,
            nominal.finished_gross_alpha_pci_l,
            5.0,
            "pCi/L",
            "Eliminates deep-aquifer alpha radiation left open by GAC-only plants",
        ));

        // 4. Corrosion / mineral stability floor: finished TDS >= 60 mg/L
        checks.push(check_ge(
            "mineral_stability_tds",
            "Finished mineral stability (TDS)",
            false,
            nominal.finished_tds_mg_l,
            60.0,
            "mg/L",
            "Prevents aggressive demineralized RO water from leaching plumbing metals",
        ));

        // 5. Unseen +20% raw-silica holdout: RO concentrate silica <= 150 mg/L (antiscalant ceiling)
        checks.push(check_le(
            "brine_silica_scaling_holdout",
            "+20% raw spike RO silica scaling cap",
            true,
            spike.brine_silica_mg_l,
            150.0,
            "mg/L",
            "Unseen +20% raw silica spike must stay under antiscalant fouling limit",
        ));

        // 6. Unseen +20% raw-radium holdout: landlocked sewer concentrate radium <= 45 pCi/L
        checks.push(check_le(
            "brine_radium_sewer_holdout",
            "+20% spike sewer brine radium cap",
            true,
            spike.brine_radium_pci_l,
            45.0,
            "pCi/L",
            "Unseen +20% radium spike must stay under sanitary sewer discharge ceiling",
        ));

        // 7. Unseen 4 deg C winter viscosity holdout: RO feed pressure <= 260 psi brackish vessel rating
        checks.push(check_le(
            "ro_winter_4c_pressure_holdout",
            "4C winter RO vessel pressure cap",
            true,
            winter_4c.ro_feed_psi_4c,
            260.0,
            "psi",
            "Cold 4C MN groundwater increases RO pressure 1.56x (brackish vessel limit 260 psi)",
        ));

        // 8. Interconnect / collector pipe velocity <= 5.5 ft/s (when pipe exists)
        checks.push(check_le(
            "interconnect_velocity",
            "Collector/interconnect peak velocity",
            false,
            nominal.pipe_peak_velocity_ft_s,
            5.5,
            "ft/s",
            "Ten States transmission scour ceiling on shared or collector mains",
        ));

        // 9. Locked MN frost depth & remineralization integrity floor
        let integrity_ok = params.frost_burial_depth_ft >= 7.5
            && params.remineralization_capex_m >= 3.0;
        checks.push(JpGateCheck {
            id: "locked_integrity_floors",
            name: "MN frost depth & RO remineralization",
            is_holdout: false,
            actual: if integrity_ok { 1.0 } else { 0.0 },
            threshold: 1.0,
            op: ">=",
            unit: "flag",
            passed: integrity_ok,
            note: format!(
                "{:.1} ft frost cover & ${:.1}M remineralization floor locked",
                params.frost_burial_depth_ft, params.remineralization_capex_m
            ),
        });

        // Out-of-distribution economic stress: +20% capex & +40% electricity/brine disposal
        let mut sp = params.clone();
        sp.electricity_usd_per_kwh *= 1.40;
        sp.brine_disposal_usd_per_kgal *= 1.40;
        let sc = eval_process(&sp, case, design, 1.0, false);
        let stressed_npv_m = sc.total_capex_m * 1.20 + (sc.total_npv_m - sc.total_capex_m);

        JpGoodhartReport {
            case_id: case.id,
            case_label: case.label,
            design,
            nominal,
            stressed_npv_m,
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
) -> JpGateCheck {
    let passed = actual.is_finite() && actual >= threshold;
    let margin = actual - threshold;
    let note = if passed {
        format!("+{margin:.2} {unit} margin; {rationale}")
    } else {
        format!("SHORT by {:.2} {unit}; {rationale}", -margin)
    };
    JpGateCheck {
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
) -> JpGateCheck {
    let passed = actual.is_finite() && actual <= threshold;
    let margin = threshold - actual;
    let note = if passed {
        format!("{margin:.2} {unit} headroom; {rationale}")
    } else {
        format!("OVER by {:.2} {unit}; {rationale}", -margin)
    };
    JpGateCheck {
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
