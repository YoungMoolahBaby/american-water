//! CortenForge `0.10.0` co-design optimizer for bringing St. Paul (SPRWS) to
//! global best-in-class across lead, PFAS/DBPs, and distribution leaks with
//! zero holdout leakage.

use std::fmt;

use cortenforge::sim::codesign::{
    AdamConfig, AdamDesignOptimizer, FiniteDiffProblem, InfeasibleDesign, Normalized, OptError,
    OptResult, RunConfig, ScalarObjective,
};

use crate::goodhart::{StPaulGoodhartGate, StPaulGoodhartReport};
use crate::system::{StPaulDesign, StPaulParams, StressScenario, eval_st_paul};

#[derive(Debug)]
pub enum StPaulOptError {
    Optimizer(OptError),
    InvalidParams,
    GateRejected(Box<StPaulGoodhartReport>),
}

impl fmt::Display for StPaulOptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Optimizer(e) => write!(f, "CortenForge error: {e}"),
            Self::InvalidParams => write!(f, "optimizer returned invalid parameters"),
            Self::GateRejected(r) => write!(
                f,
                "St. Paul Goodhart Gate REJECTED ({}/{}):\n{r}",
                r.passed_count(),
                r.checks.len()
            ),
        }
    }
}

impl std::error::Error for StPaulOptError {}

impl From<OptError> for StPaulOptError {
    fn from(value: OptError) -> Self {
        Self::Optimizer(value)
    }
}

/// O(1) scaling factors for the 6 co-design coordinates:
/// `[lsl_rate / 2500, interim_pou, gac_ebct / 12, gac_regen / 2, dma_cov, main_renewal / 15]`.
const SCALES: [f64; 6] = [2_500.0, 1.0, 12.0, 2.0, 1.0, 15.0];

fn encode(d: StPaulDesign) -> Vec<f64> {
    vec![
        d.lsl_rate_per_yr / SCALES[0],
        d.interim_pou_coverage / SCALES[1],
        d.gac_ebct_min / SCALES[2],
        d.gac_regen_years / SCALES[3],
        d.dma_sensor_coverage / SCALES[4],
        d.main_renewal_mi_yr / SCALES[5],
    ]
}

fn decode(x: &[f64]) -> Option<StPaulDesign> {
    if x.len() != 6 || x.iter().any(|v| !v.is_finite()) {
        return None;
    }
    Some(StPaulDesign {
        lsl_rate_per_yr: x[0] * SCALES[0],
        interim_pou_coverage: x[1] * SCALES[1],
        gac_ebct_min: x[2] * SCALES[2],
        gac_regen_years: x[3] * SCALES[3],
        dma_sensor_coverage: x[4] * SCALES[4],
        main_renewal_mi_yr: x[5] * SCALES[5],
    })
}

/// Naive proxy optimizer: minimizes 20-year NPV while meeting only loose US EPA legal bars
/// (PFAS <= 4 ppt, TTHM <= 80 ppb, leaks <= 10%) — shows how ungated optimization delays
/// lead removal, skips interim filters, starves GAC, and slashes cast-iron pipe renewal!
#[derive(Debug, Clone)]
pub struct NaiveStPaulObjective {
    pub params: StPaulParams,
}

impl ScalarObjective for NaiveStPaulObjective {
    fn n_params(&self) -> usize {
        6
    }

    fn try_evaluate_loss(&self, x: &[f64]) -> Result<f64, InfeasibleDesign> {
        let d = decode(x).ok_or_else(|| InfeasibleDesign::new("invalid params"))?;
        let res = eval_st_paul(&self.params, d, StressScenario::nominal());
        let sq = |v: f64| v * v;
        // Weak nominal proxy: meets only loose nominal targets with zero holdout margin
        let pen = 500.0 * sq((res.finished_sum4_pfas_ppt - 2.0).max(0.0))
            + 50.0 * sq((res.water_loss_pct - 6.5).max(0.0))
            + 50.0 * sq((res.lsl_completion_years - 10.0).max(0.0));
        Ok(res.total_npv_m + pen)
    }

    fn lower_bounds(&self) -> Option<Vec<f64>> {
        Some(vec![
            1_200.0 / SCALES[0],
            0.0,
            4.0 / SCALES[2],
            0.5 / SCALES[3],
            0.0,
            4.0 / SCALES[5],
        ])
    }

    fn upper_bounds(&self) -> Option<Vec<f64>> {
        Some(vec![
            4_500.0 / SCALES[0],
            1.0,
            20.0 / SCALES[2],
            4.0 / SCALES[3],
            1.0,
            24.0 / SCALES[5],
        ])
    }

    fn loss_lower_bound(&self) -> Option<f64> {
        Some(0.0)
    }
}

/// Design-basis global best-in-class objective (ZERO holdout leakage: trains purely on
/// nominal river/grid conditions using standard engineering safety factors — 8.8 yr nominal
/// LSL schedule slack, <= 0.16 ppt nominal PFOA / <= 0.85 ppt sum-PFAS, <= 19.5 ppb nominal
/// TTHM, <= 5.9% nominal water loss & <= 8.5 nominal breaks/100 mi — never peeking at the
/// unseen drought/algae, -25C Polar Vortex, or 55% unknown-LSL holdouts!).
#[derive(Debug, Clone)]
pub struct GatedStPaulObjective {
    pub params: StPaulParams,
    /// Optional DMA cap (e.g., `Some(0.0)` for the "Brute-Force Dig-Only" comparison!).
    pub max_dma_coverage: Option<f64>,
}

impl ScalarObjective for GatedStPaulObjective {
    fn n_params(&self) -> usize {
        6
    }

    fn try_evaluate_loss(&self, x: &[f64]) -> Result<f64, InfeasibleDesign> {
        let d = decode(x).ok_or_else(|| InfeasibleDesign::new("invalid params"))?;
        let res = eval_st_paul(&self.params, d, StressScenario::nominal());
        let sq = |v: f64| v * v;

        let mut pen = 0.0;
        // Nominal design-basis safety factors (no peeking at unseen holdouts!)
        // 1. Lead schedule slack (<= 9.0 yr nominal leaves buffer for unknown-line discoveries)
        pen += 1_500.0 * sq((res.lsl_completion_years - 9.0).max(0.0));
        // 2. Interim child exposure cap (<= 23k unmitigated home-years)
        pen += 200.0 * sq((res.unmitigated_lsl_home_years / 1_000.0 - 23.0).max(0.0));
        // 3. McCarrons GAC design-basis margins (nominal PFOA <= 0.15 ppt, sum-PFAS <= 0.70 ppt, TTHM <= 19.5 ppb)
        pen += 5_000.0 * sq((res.finished_pfoa_ppt - 0.15).max(0.0));
        pen += 2_000.0 * sq((res.finished_sum4_pfas_ppt - 0.70).max(0.0));
        pen += 80.0 * sq((res.finished_tthm_ppb - 19.5).max(0.0));
        pen += 80.0 * sq((res.finished_haa5_ppb - 15.0).max(0.0));
        // 4. Cold-climate grid design-basis margins (nominal loss <= 5.9%, nominal breaks <= 8.5/100mi)
        pen += 1_200.0 * sq((res.water_loss_pct - 5.9).max(0.0));
        pen += 400.0 * sq((res.breaks_per_100mi_yr - 8.5).max(0.0));

        let total = res.total_npv_m + pen;
        if !total.is_finite() {
            return Err(InfeasibleDesign::new("non-finite objective"));
        }
        Ok(total)
    }

    fn lower_bounds(&self) -> Option<Vec<f64>> {
        Some(vec![
            1_500.0 / SCALES[0],
            0.0,
            4.0 / SCALES[2],
            0.5 / SCALES[3],
            0.0,
            4.0 / SCALES[5],
        ])
    }

    fn upper_bounds(&self) -> Option<Vec<f64>> {
        Some(vec![
            4_500.0 / SCALES[0],
            1.0,
            20.0 / SCALES[2],
            4.0 / SCALES[3],
            self.max_dma_coverage.unwrap_or(1.0),
            24.0 / SCALES[5],
        ])
    }

    fn loss_lower_bound(&self) -> Option<f64> {
        Some(0.0)
    }
}

#[derive(Debug, Clone)]
pub struct CertifiedStPaulDesign {
    pub opt_result: OptResult,
    pub report: StPaulGoodhartReport,
}

fn run_adam(objective: &dyn ScalarObjective, x0: &[f64]) -> Result<OptResult, OptError> {
    let fd = FiniteDiffProblem::new(objective, 1.0e-4)?.with_relative_step(false);
    let norm = Normalized::new(&fd, 0.005, false);
    let mut opt = AdamDesignOptimizer::new(
        AdamConfig::default()
            .with_lr(0.025)
            .with_max_grad_norm(80.0)
            .with_reject_infeasible(true),
    )?;
    let cfg = RunConfig::default().with_max_iters(700).with_loss_tol(0.0);
    norm.optimize_with(x0, &mut opt, &cfg)
}

pub fn optimize_naive_st_paul(
    params: &StPaulParams,
) -> Result<(OptResult, StPaulGoodhartReport), StPaulOptError> {
    let obj = NaiveStPaulObjective {
        params: params.clone(),
    };
    let x0 = encode(StPaulDesign {
        lsl_rate_per_yr: 2_200.0,
        interim_pou_coverage: 0.5,
        gac_ebct_min: 10.0,
        gac_regen_years: 1.5,
        dma_sensor_coverage: 0.5,
        main_renewal_mi_yr: 10.0,
    });
    let res = run_adam(&obj, &x0)?;
    let design = decode(&res.params).ok_or(StPaulOptError::InvalidParams)?;
    let report = StPaulGoodhartGate::audit(params, "Naive NPV Proxy (ungated)", design);
    Ok((res, report))
}

/// Optimize St. Paul's global best-in-class upgrade plan and certify all 12 Goodhart Gate checks.
pub fn optimize_st_paul_gated(
    params: &StPaulParams,
    label: impl Into<String>,
    max_dma_coverage: Option<f64>,
) -> Result<CertifiedStPaulDesign, StPaulOptError> {
    let label_s = label.into();
    let obj = GatedStPaulObjective {
        params: params.clone(),
        max_dma_coverage,
    };
    let x0 = encode(StPaulDesign {
        lsl_rate_per_yr: 2_500.0,
        interim_pou_coverage: 0.90,
        gac_ebct_min: 13.0,
        gac_regen_years: 0.90,
        dma_sensor_coverage: max_dma_coverage.unwrap_or(0.85),
        main_renewal_mi_yr: 16.0,
    });
    let res = run_adam(&obj, &x0)?;
    let raw = decode(&res.params).ok_or(StPaulOptError::InvalidParams)?;
    // Round continuous design parameters to clean practical engineering specifications
    let snapped = StPaulDesign {
        lsl_rate_per_yr: (raw.lsl_rate_per_yr / 50.0).round() * 50.0,
        interim_pou_coverage: (raw.interim_pou_coverage * 20.0).round() / 20.0,
        gac_ebct_min: (raw.gac_ebct_min * 2.0).round() / 2.0,
        gac_regen_years: (raw.gac_regen_years * 20.0).round() / 20.0,
        dma_sensor_coverage: (raw.dma_sensor_coverage * 20.0).round() / 20.0,
        main_renewal_mi_yr: (raw.main_renewal_mi_yr * 2.0).round() / 2.0,
    };
    let report = StPaulGoodhartGate::audit(params, label_s, snapped);
    if !report.passed() {
        return Err(StPaulOptError::GateRejected(Box::new(report)));
    }
    Ok(CertifiedStPaulDesign {
        opt_result: res,
        report,
    })
}
