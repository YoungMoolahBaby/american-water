//! CortenForge `0.10.0` hybrid RO/GAC brine-minimization & joint-powers co-design optimizer
//! with zero holdout leakage and commercial AWWA C151 pipe snapping.

use std::fmt;

use cortenforge::sim::codesign::{
    AdamConfig, AdamDesignOptimizer, FiniteDiffProblem, InfeasibleDesign, Normalized, OptError,
    OptResult, RunConfig, ScalarObjective,
};

use crate::goodhart::{JointPowersGoodhartGate, JpGoodhartReport};
use crate::process::{
    AWWA_PIPE_IN, NonSettlementCase, PlantDesign, ProcessParams, eval_process,
};

#[derive(Debug)]
pub enum JpOptError {
    Optimizer(OptError),
    InvalidParams,
    GateRejected(Box<JpGoodhartReport>),
}

impl fmt::Display for JpOptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Optimizer(e) => write!(f, "CortenForge error: {e}"),
            Self::InvalidParams => write!(f, "optimizer returned invalid parameters"),
            Self::GateRejected(r) => write!(
                f,
                "Joint-Powers Goodhart Gate REJECTED ({}/{}):\n{r}",
                r.passed_count(),
                r.checks.len()
            ),
        }
    }
}

impl std::error::Error for JpOptError {}

impl From<OptError> for JpOptError {
    fn from(value: OptError) -> Self {
        Self::Optimizer(value)
    }
}

/// Pipe diameter scale constant so `[ro_split, ro_recovery, pipe_diam / 30.0]` are all O(1).
const PIPE_SCALE: f64 = 30.0;

fn decode_scaled(x: &[f64]) -> Option<PlantDesign> {
    if x.len() != 3 || x.iter().any(|v| !v.is_finite()) {
        return None;
    }
    Some(PlantDesign {
        ro_split: x[0],
        ro_recovery: x[1],
        pipe_diameter_in: x[2] * PIPE_SCALE,
    })
}

fn encode_scaled(d: PlantDesign) -> Vec<f64> {
    vec![d.ro_split, d.ro_recovery, d.pipe_diameter_in / PIPE_SCALE]
}

/// Naive proxy optimizer: minimizes 20-year NPV checking only PFAS <= 2 ppt on nominal feed,
/// ignoring bedrock radium/gross alpha, RO silica scaling, sewer brine radium, and 4C winter pressure!
#[derive(Debug, Clone)]
pub struct NaiveJpObjective {
    pub params: ProcessParams,
    pub case: NonSettlementCase,
    /// Optional forced RO split (e.g. 1.0 to show naive recovery-cranking brine failure).
    pub min_ro_split: f64,
}

impl ScalarObjective for NaiveJpObjective {
    fn n_params(&self) -> usize {
        3
    }

    fn try_evaluate_loss(&self, x: &[f64]) -> Result<f64, InfeasibleDesign> {
        let design = decode_scaled(x).ok_or_else(|| InfeasibleDesign::new("invalid params"))?;
        let res = eval_process(&self.params, &self.case, design, 1.0, false);
        let sq = |v: f64| v * v;
        let pfas_pen = 500.0 * sq((res.finished_sum4_pfas_ppt - 2.0).max(0.0));
        Ok(res.total_npv_m + pfas_pen)
    }

    fn lower_bounds(&self) -> Option<Vec<f64>> {
        Some(vec![self.min_ro_split, 0.65, 12.0 / PIPE_SCALE])
    }

    fn upper_bounds(&self) -> Option<Vec<f64>> {
        Some(vec![1.0, 0.92, 48.0 / PIPE_SCALE])
    }

    fn loss_lower_bound(&self) -> Option<f64> {
        Some(0.0)
    }
}

/// Design-basis hybrid RO/GAC objective (ZERO holdout leakage: trains on nominal 20C feed
/// with standard chemical-engineering design margins — silica <= 118 mg/L, sewer radium <= 34 pCi/L,
/// 20C RO feed pressure <= 155 psi — never directly evaluating the unseen +20% spike or 4C winter!).
#[derive(Debug, Clone)]
pub struct GatedJpObjective {
    pub params: ProcessParams,
    pub case: NonSettlementCase,
    pub fixed_pipe_in: Option<f64>,
    pub fixed_ro_split: Option<f64>,
}

impl GatedJpObjective {
    #[must_use]
    pub const fn new(params: ProcessParams, case: NonSettlementCase) -> Self {
        Self {
            params,
            case,
            fixed_pipe_in: None,
            fixed_ro_split: None,
        }
    }

    #[must_use]
    pub const fn with_fixed_pipe(mut self, d_in: f64) -> Self {
        self.fixed_pipe_in = Some(d_in);
        self
    }

    #[must_use]
    pub const fn with_fixed_ro_split(mut self, split: f64) -> Self {
        self.fixed_ro_split = Some(split);
        self
    }
}

impl ScalarObjective for GatedJpObjective {
    fn n_params(&self) -> usize {
        3
    }

    fn try_evaluate_loss(&self, x: &[f64]) -> Result<f64, InfeasibleDesign> {
        let design = decode_scaled(x).ok_or_else(|| InfeasibleDesign::new("invalid params"))?;
        let res = eval_process(&self.params, &self.case, design, 1.0, false);

        if res.concentration_factor > 20.0 {
            return Err(InfeasibleDesign::new("physically infeasible RO recovery"));
        }

        let sq = |v: f64| v * v;
        let mut penalty = 0.0;

        // Finished drinking-water health & corrosion targets (design margins)
        penalty += 2_000.0 * sq((res.finished_sum4_pfas_ppt - 1.92).max(0.0));
        penalty += 2_000.0 * sq((res.finished_radium_pci_l - 1.92).max(0.0));
        penalty += 500.0 * sq((res.finished_gross_alpha_pci_l - 4.85).max(0.0));
        penalty += 20.0 * sq((65.0 - res.finished_tds_mg_l).max(0.0));

        // Standard process design-basis margins (at nominal 20C feed — NO peeking at unseen
        // +20% spike or 4C winter holdouts!):
        //   - Nominal brine silica <= 120 mg/L (standard 80% antiscalant design factor)
        //   - Nominal brine radium <= 35 pCi/L (standard sewer discharge design margin)
        //   - Nominal 20C RO feed pressure <= 155 psi (leaves cold-water hydraulic margin)
        penalty += 20.0 * sq((res.brine_silica_mg_l - 120.0).max(0.0));
        penalty += 200.0 * sq((res.brine_radium_pci_l - 35.0).max(0.0));
        penalty += 20.0 * sq((res.ro_feed_psi_20c - 155.0).max(0.0));

        if self.case.interconnect_miles > 0.0 {
            penalty += 2_000.0 * sq((res.pipe_peak_velocity_ft_s - 5.30).max(0.0));
        }

        let total = res.total_npv_m + penalty;
        if !total.is_finite() {
            return Err(InfeasibleDesign::new("non-finite objective"));
        }
        Ok(total)
    }

    fn lower_bounds(&self) -> Option<Vec<f64>> {
        let ro_lo = self.fixed_ro_split.unwrap_or(0.0);
        let pipe_lo = if self.case.interconnect_miles <= 0.0 {
            24.0 / PIPE_SCALE
        } else {
            self.fixed_pipe_in.unwrap_or(12.0) / PIPE_SCALE
        };
        Some(vec![ro_lo, 0.65, pipe_lo])
    }

    fn upper_bounds(&self) -> Option<Vec<f64>> {
        let ro_hi = self.fixed_ro_split.unwrap_or(1.0);
        let pipe_hi = if self.case.interconnect_miles <= 0.0 {
            24.0 / PIPE_SCALE
        } else {
            self.fixed_pipe_in.unwrap_or(48.0) / PIPE_SCALE
        };
        Some(vec![ro_hi, 0.92, pipe_hi])
    }

    fn loss_lower_bound(&self) -> Option<f64> {
        Some(0.0)
    }
}

#[derive(Debug, Clone)]
pub struct CertifiedJpDesign {
    pub opt_result: OptResult,
    pub report: JpGoodhartReport,
}

fn run_adam(objective: &dyn ScalarObjective, x0: &[f64]) -> Result<OptResult, OptError> {
    let fd = FiniteDiffProblem::new(objective, 1.0e-4)?.with_relative_step(false);
    let norm = Normalized::new(&fd, 0.005, false);
    let mut opt = AdamDesignOptimizer::new(
        AdamConfig::default()
            .with_lr(0.02)
            .with_max_grad_norm(50.0)
            .with_reject_infeasible(true),
    )?;
    let cfg = RunConfig::default().with_max_iters(500).with_loss_tol(0.0);
    norm.optimize_with(x0, &mut opt, &cfg)
}

pub fn optimize_naive_jp(
    params: &ProcessParams,
    case: &NonSettlementCase,
    min_ro_split: f64,
) -> Result<(OptResult, JpGoodhartReport), JpOptError> {
    let obj = NaiveJpObjective {
        params: params.clone(),
        case: *case,
        min_ro_split,
    };
    let x0 = encode_scaled(PlantDesign {
        ro_split: min_ro_split.max(0.70),
        ro_recovery: 0.80,
        pipe_diameter_in: 24.0,
    });
    let res = run_adam(&obj, &x0)?;
    let design = decode_scaled(&res.params).ok_or(JpOptError::InvalidParams)?;
    let report = JointPowersGoodhartGate::audit(params, case, design);
    Ok((res, report))
}

/// Optimize a non-settlement hybrid RO/GAC or joint-powers design, snap any
/// interconnect/collector pipe to commercial AWWA C151 sizes, and certify 9/9 checks.
pub fn optimize_jp_commercial(
    params: &ProcessParams,
    case: &NonSettlementCase,
    fixed_ro_split: Option<f64>,
) -> Result<CertifiedJpDesign, JpOptError> {
    let mut base_obj = GatedJpObjective::new(params.clone(), *case);
    if let Some(split) = fixed_ro_split {
        base_obj = base_obj.with_fixed_ro_split(split);
    }
    let init_ro = fixed_ro_split.unwrap_or(if case.raw_radium_pci_l > 0.1 || case.raw_gross_alpha_pci_l > 1.0 {
        0.75
    } else {
        0.05
    });
    let x0 = encode_scaled(PlantDesign {
        ro_split: init_ro,
        ro_recovery: 0.78,
        pipe_diameter_in: 24.0,
    });
    let cont_res = run_adam(&base_obj, &x0)?;
    let cont_design = decode_scaled(&cont_res.params).ok_or(JpOptError::InvalidParams)?;

    if case.interconnect_miles <= 0.0 {
        let report = JointPowersGoodhartGate::audit(params, case, cont_design);
        return if report.passed() {
            Ok(CertifiedJpDesign {
                opt_result: cont_res,
                report,
            })
        } else {
            Err(JpOptError::GateRejected(Box::new(report)))
        };
    }

    // Snap interconnect/collector pipe to commercial AWWA C151 diameters!
    let mut lo = AWWA_PIPE_IN[0];
    let mut hi = AWWA_PIPE_IN[AWWA_PIPE_IN.len() - 1];
    for &std_d in &AWWA_PIPE_IN {
        if std_d <= cont_design.pipe_diameter_in {
            lo = std_d;
        }
        if std_d >= cont_design.pipe_diameter_in {
            hi = std_d;
            break;
        }
    }
    let mut candidates = vec![hi];
    if (hi - lo).abs() > 1e-9 {
        candidates.push(lo);
    }

    let mut best: Option<CertifiedJpDesign> = None;
    let mut last_err: Option<JpOptError> = None;
    for std_d in candidates {
        let mut obj = GatedJpObjective::new(params.clone(), *case).with_fixed_pipe(std_d);
        if let Some(split) = fixed_ro_split {
            obj = obj.with_fixed_ro_split(split);
        }
        let seed = encode_scaled(PlantDesign {
            pipe_diameter_in: std_d,
            ..cont_design
        });
        let res = run_adam(&obj, &seed)?;
        let design = decode_scaled(&res.params).ok_or(JpOptError::InvalidParams)?;
        let report = JointPowersGoodhartGate::audit(params, case, design);
        if report.passed() {
            if best
                .as_ref()
                .is_none_or(|b| report.nominal.total_npv_m < b.report.nominal.total_npv_m)
            {
                best = Some(CertifiedJpDesign {
                    opt_result: res,
                    report,
                });
            }
        } else {
            last_err = Some(JpOptError::GateRejected(Box::new(report)));
        }
    }

    best.ok_or_else(|| last_err.unwrap_or(JpOptError::InvalidParams))
}
