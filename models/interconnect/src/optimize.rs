//! CortenForge co-design objectives, true out-of-distribution Goodhart-guarded
//! optimization, AWWA C151 commercial pipe snapping, and SPRWS wholesale break-even sweep.

use std::fmt;

use cortenforge::sim::codesign::{
    AdamConfig, AdamDesignOptimizer, FdConfig, FdGradientDescent, FiniteDiffProblem,
    InfeasibleDesign, Normalized, OptError, OptResult, RunConfig, ScalarObjective, optimize_with,
};

use crate::goodhart::{GoodhartGate, GoodhartReport, QualityPolicy};
use crate::physics::{
    DesignVars, MGD_TO_GPM, NU_WATER_20C_FT2_S, SiteParams, StandaloneBaseline,
    bracketing_awwa_c151, eval_blended_quality, eval_costs, eval_flow_hydraulics,
    eval_standalone_baseline,
};

/// Parameter box bounds: `[diameter_in, booster_head_ft, sprws_share]`.
pub const LOWER_BOUNDS: [f64; 3] = [8.0, 2.0, 0.25];
pub const UPPER_BOUNDS: [f64; 3] = [36.0, 220.0, 1.0];

/// Which built-in CortenForge `DesignOptimizer` drives the co-design problem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptimizerEngine {
    /// Gradient-based `AdamDesignOptimizer` over `Normalized(FiniteDiffProblem)`.
    Adam,
    /// Derivative-free batched `FdGradientDescent` over `Normalized(FiniteDiffProblem)`.
    FdGradientDescent,
}

/// Failure returned when either CortenForge fails or the independent Goodhart Gate rejects a design.
#[derive(Debug)]
pub enum GoodhartOptError {
    /// CortenForge optimization driver error.
    Optimizer(OptError),
    /// Optimizer returned invalid/non-finite parameters.
    InvalidParams,
    /// Optimizer converged to a design that FAILED one or more independent Goodhart Gate checks.
    GateRejected(Box<GoodhartReport>),
}

impl fmt::Display for GoodhartOptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Optimizer(err) => write!(f, "CortenForge optimizer error: {err}"),
            Self::InvalidParams => write!(f, "optimizer returned invalid design parameters"),
            Self::GateRejected(report) => write!(
                f,
                "Goodhart Gate REJECTED candidate design ({}/{} checks passed):\n{report}",
                report.passed_count(),
                report.checks.len()
            ),
        }
    }
}

impl std::error::Error for GoodhartOptError {}

impl From<OptError> for GoodhartOptError {
    fn from(value: OptError) -> Self {
        Self::Optimizer(value)
    }
}

/// Failure Mode 1 — Naive proxy objective: minimizes raw 20-year NPV on nominal
/// average-day new-pipe hydraulics only. Deliberately omits peak/fire hydraulics,
/// scour velocity, pipe aging, supply sag, and drinking-water quality.
#[derive(Debug, Clone)]
pub struct NaiveNpvObjective {
    pub site: SiteParams,
}

impl NaiveNpvObjective {
    #[must_use]
    pub const fn new(site: SiteParams) -> Self {
        Self { site }
    }
}

impl ScalarObjective for NaiveNpvObjective {
    fn n_params(&self) -> usize {
        3
    }

    fn try_evaluate_loss(&self, params: &[f64]) -> Result<f64, InfeasibleDesign> {
        let design = DesignVars::from_slice(params)
            .ok_or_else(|| InfeasibleDesign::new("invalid or non-finite design parameters"))?;
        if design.diameter_in <= 0.0 || design.booster_head_ft < 0.0 || design.sprws_share <= 0.0 {
            return Err(InfeasibleDesign::new("non-positive physical dimension"));
        }

        let avg_pipe_mgd = design.sprws_share * self.site.avg_demand_mgd;
        let avg_hyd = eval_flow_hydraulics(
            &self.site,
            design,
            avg_pipe_mgd,
            self.site.hw_c_new,
            self.site.dw_roughness_new_ft,
            NU_WATER_20C_FT2_S,
            self.site.sprws_supply_psi,
        );
        if avg_hyd.delivery_psi_hw < 0.0 {
            return Err(InfeasibleDesign::new(
                "negative average-day delivery pressure",
            ));
        }

        let costs = eval_costs(&self.site, design);
        let npv_millions = costs.total_npv_usd / 1_000_000.0;
        let pressure_shortfall = (35.0 - avg_hyd.delivery_psi_hw).max(0.0);
        Ok(npv_millions + 5.0 * pressure_shortfall * pressure_shortfall)
    }

    fn lower_bounds(&self) -> Option<Vec<f64>> {
        Some(LOWER_BOUNDS.to_vec())
    }

    fn upper_bounds(&self) -> Option<Vec<f64>> {
        Some(UPPER_BOUNDS.to_vec())
    }

    fn loss_lower_bound(&self) -> Option<f64> {
        Some(0.0)
    }
}

/// Failure Mode 2 — Day-1 nominal-code-only objective: satisfies every code limit
/// on brand-new pipe (`C = 130`, `55 psi` supply) with zero aging or surge margin.
/// Demonstrates subtle Goodhart overfitting to day-1 conditions that passes nominal
/// code checks yet fails unseen Year-20 aging and summer supply-sag holdouts.
#[derive(Debug, Clone)]
pub struct NominalOnlyObjective {
    pub site: SiteParams,
    pub policy: QualityPolicy,
}

impl NominalOnlyObjective {
    #[must_use]
    pub const fn new(site: SiteParams, policy: QualityPolicy) -> Self {
        Self { site, policy }
    }
}

impl ScalarObjective for NominalOnlyObjective {
    fn n_params(&self) -> usize {
        3
    }

    fn try_evaluate_loss(&self, params: &[f64]) -> Result<f64, InfeasibleDesign> {
        let design = DesignVars::from_slice(params)
            .ok_or_else(|| InfeasibleDesign::new("invalid or non-finite design parameters"))?;
        if design.diameter_in <= 0.0 || design.booster_head_ft < 0.0 || design.sprws_share <= 0.0 {
            return Err(InfeasibleDesign::new("non-positive physical dimension"));
        }

        let avg_pipe_mgd = design.sprws_share * self.site.avg_demand_mgd;
        let fire_total_mgd = self.site.peak_demand_mgd + self.site.fire_flow_gpm / MGD_TO_GPM;

        let avg_hyd = eval_flow_hydraulics(
            &self.site,
            design,
            avg_pipe_mgd,
            self.site.hw_c_new,
            self.site.dw_roughness_new_ft,
            NU_WATER_20C_FT2_S,
            self.site.sprws_supply_psi,
        );
        let peak_new = eval_flow_hydraulics(
            &self.site,
            design,
            self.site.peak_demand_mgd,
            self.site.hw_c_new,
            self.site.dw_roughness_new_ft,
            NU_WATER_20C_FT2_S,
            self.site.sprws_supply_psi,
        );
        let fire_new = eval_flow_hydraulics(
            &self.site,
            design,
            fire_total_mgd,
            self.site.hw_c_new,
            self.site.dw_roughness_new_ft,
            NU_WATER_20C_FT2_S,
            self.site.sprws_supply_psi,
        );

        if avg_hyd.delivery_psi_hw < 0.0 || fire_new.velocity_ft_s > 14.0 {
            return Err(InfeasibleDesign::new("catastrophic hydraulic regime"));
        }

        let costs = eval_costs(&self.site, design);
        let quality = eval_blended_quality(&self.site, design.sprws_share);
        let sq = |v: f64| v * v;
        let mut penalty = 0.0;

        // Exact Day-1 new-pipe thresholds (zero holdout safety margin).
        penalty += 50.0 * sq((50.2 - avg_hyd.delivery_psi_hw).max(0.0));
        penalty += 50.0 * sq((35.2 - peak_new.delivery_psi_hw).max(0.0));
        penalty += 50.0 * sq((20.2 - fire_new.delivery_psi_hw).max(0.0));
        penalty += 2_500.0 * sq((peak_new.velocity_ft_s - 4.95).max(0.0));
        penalty += 2_500.0 * sq((fire_new.velocity_ft_s - 7.95).max(0.0));
        penalty += 2_500.0 * sq((0.77 - avg_hyd.velocity_ft_s).max(0.0));
        penalty += 50.0 * sq((avg_hyd.residence_time_hr - 23.5).max(0.0));
        penalty += 1_500.0 * sq((quality.pfoa_ppt - (self.policy.max_pfoa_ppt() - 0.05)).max(0.0));
        penalty += 1_500.0
            * sq((quality.sum4_pfas_ppt - (self.policy.max_sum4_pfas_ppt() - 0.05)).max(0.0));
        penalty += 400.0
            * sq((quality.gross_alpha_pci_l - (self.policy.max_gross_alpha_pci_l() - 0.1)).max(0.0));

        Ok(costs.total_npv_usd / 1_000_000.0 + penalty)
    }

    fn lower_bounds(&self) -> Option<Vec<f64>> {
        Some(LOWER_BOUNDS.to_vec())
    }

    fn upper_bounds(&self) -> Option<Vec<f64>> {
        Some(UPPER_BOUNDS.to_vec())
    }

    fn loss_lower_bound(&self) -> Option<f64> {
        Some(0.0)
    }
}

/// Design-basis co-design objective with fail-closed `InfeasibleDesign` guards
/// and standard AWWA / Ten States engineering margins — **without peeking** at
/// the independent Goodhart Gate's unseen out-of-distribution holdout shocks
/// (`C = 100`, `-10 psi` summer sag, `+25%` heatwave surge, `4 deg C` winter DW).
#[derive(Debug, Clone)]
pub struct GatedInterconnectObjective {
    pub site: SiteParams,
    pub policy: QualityPolicy,
    /// Optional minimum SPRWS share override (e.g., `Some(1.0)` for 100% full-switch).
    pub min_sprws_share: Option<f64>,
    /// Optional fixed AWWA C151 commercial diameter (pins `lb[0] == ub[0]` in CortenForge).
    pub fixed_diameter_in: Option<f64>,
}

impl GatedInterconnectObjective {
    #[must_use]
    pub const fn new(site: SiteParams, policy: QualityPolicy) -> Self {
        Self {
            site,
            policy,
            min_sprws_share: None,
            fixed_diameter_in: None,
        }
    }

    /// Force a minimum SPRWS supply share (e.g., `1.0` for full switch).
    #[must_use]
    pub const fn with_min_sprws_share(mut self, min_share: f64) -> Self {
        self.min_sprws_share = Some(min_share);
        self
    }

    /// Pin the pipe diameter to a standard commercial AWWA C151 nominal size (inches).
    #[must_use]
    pub const fn with_fixed_diameter_in(mut self, diameter_in: f64) -> Self {
        self.fixed_diameter_in = Some(diameter_in);
        self
    }
}

impl ScalarObjective for GatedInterconnectObjective {
    fn n_params(&self) -> usize {
        3
    }

    fn try_evaluate_loss(&self, params: &[f64]) -> Result<f64, InfeasibleDesign> {
        let design = DesignVars::from_slice(params)
            .ok_or_else(|| InfeasibleDesign::new("invalid or non-finite design parameters"))?;
        if design.diameter_in <= 0.0 || design.booster_head_ft < 0.0 || design.sprws_share <= 0.0 {
            return Err(InfeasibleDesign::new("non-positive physical dimension"));
        }

        let avg_pipe_mgd = design.sprws_share * self.site.avg_demand_mgd;
        let peak_mgd = self.site.peak_demand_mgd;
        let fire_total_mgd = self.site.peak_demand_mgd + self.site.fire_flow_gpm / MGD_TO_GPM;

        // Standard engineering design basis: C = 105 (typical 15-yr ductile-iron design C)
        // at nominal 20C supply pressure — does NOT directly evaluate the holdout shocks
        // (C = 100, -10 psi supply sag, +25% surge, or 4C winter Darcy-Weisbach).
        let design_c = 105.0;

        let avg_hyd = eval_flow_hydraulics(
            &self.site,
            design,
            avg_pipe_mgd,
            self.site.hw_c_new,
            self.site.dw_roughness_new_ft,
            NU_WATER_20C_FT2_S,
            self.site.sprws_supply_psi,
        );
        let peak_design = eval_flow_hydraulics(
            &self.site,
            design,
            peak_mgd,
            design_c,
            self.site.dw_roughness_new_ft,
            NU_WATER_20C_FT2_S,
            self.site.sprws_supply_psi,
        );
        let fire_design = eval_flow_hydraulics(
            &self.site,
            design,
            fire_total_mgd,
            design_c,
            self.site.dw_roughness_new_ft,
            NU_WATER_20C_FT2_S,
            self.site.sprws_supply_psi,
        );

        // Hard fail-closed physics guard: reject vacuum-collapsing or extreme-surge pipes.
        if avg_hyd.delivery_psi_hw < 0.0 || fire_design.velocity_ft_s > 14.0 {
            return Err(InfeasibleDesign::new(
                "catastrophic hydraulic regime (negative normal pressure or >14 ft/s surge velocity)",
            ));
        }

        let costs = eval_costs(&self.site, design);
        let quality = eval_blended_quality(&self.site, design.sprws_share);
        let npv_millions = costs.total_npv_usd / 1_000_000.0;

        // Standard municipal design-basis margins (weighted so physical/health limits
        // strictly dominate wholesale commodity NPV gradients):
        //   - Normal delivery >= 51 psi (+1 psi above 50 psi target)
        //   - Design-C peak delivery >= 45 psi (+10 psi margin above 35 psi working floor)
        //   - Design-C fire delivery >= 38 psi (+18 psi design margin above 20 psi fire floor)
        let mut penalty = 0.0;
        let sq = |v: f64| v * v;

        penalty += 50.0 * sq((51.0 - avg_hyd.delivery_psi_hw).max(0.0));
        penalty += 50.0 * sq((45.0 - peak_design.delivery_psi_hw).max(0.0));
        penalty += 50.0 * sq((38.0 - fire_design.delivery_psi_hw).max(0.0));

        // Velocity envelope (ft/s) & water age (hr)
        penalty += 2_500.0 * sq((peak_design.velocity_ft_s - 4.92).max(0.0));
        penalty += 2_500.0 * sq((fire_design.velocity_ft_s - 7.92).max(0.0));
        penalty += 2_500.0 * sq((0.79 - avg_hyd.velocity_ft_s).max(0.0));
        penalty += 50.0 * sq((avg_hyd.residence_time_hr - 23.0).max(0.0));

        // Drinking-water quality compliance
        penalty += 1_500.0 * sq((quality.pfoa_ppt - (self.policy.max_pfoa_ppt() - 0.08)).max(0.0));
        penalty += 1_500.0
            * sq((quality.sum4_pfas_ppt - (self.policy.max_sum4_pfas_ppt() - 0.08)).max(0.0));
        penalty += 400.0
            * sq((quality.gross_alpha_pci_l - (self.policy.max_gross_alpha_pci_l() - 0.15)).max(0.0));

        let total = npv_millions + penalty;
        if !total.is_finite() {
            return Err(InfeasibleDesign::new("non-finite objective value"));
        }
        Ok(total)
    }

    fn lower_bounds(&self) -> Option<Vec<f64>> {
        let mut lb = LOWER_BOUNDS.to_vec();
        if let Some(d) = self.fixed_diameter_in {
            lb[0] = d;
        }
        if let Some(min_share) = self.min_sprws_share {
            lb[2] = min_share.clamp(LOWER_BOUNDS[2], UPPER_BOUNDS[2]);
        }
        Some(lb)
    }

    fn upper_bounds(&self) -> Option<Vec<f64>> {
        let mut ub = UPPER_BOUNDS.to_vec();
        if let Some(d) = self.fixed_diameter_in {
            ub[0] = d;
        }
        Some(ub)
    }

    fn loss_lower_bound(&self) -> Option<f64> {
        Some(0.0)
    }
}

/// Certified output from [`optimize_goodhart_gated`] or [`optimize_goodhart_commercial`].
#[derive(Debug, Clone)]
pub struct CertifiedDesign {
    pub engine: OptimizerEngine,
    pub is_commercial_awwa_size: bool,
    pub continuous_diameter_in: f64,
    pub opt_result: OptResult,
    pub report: GoodhartReport,
}

/// Output from an ungated or nominal-only run (audited on the independent Goodhart Gate).
#[derive(Debug, Clone)]
pub struct AuditedRunResult {
    pub opt_result: OptResult,
    pub report: GoodhartReport,
}

fn run_cortenforge(
    objective: &dyn ScalarObjective,
    x0: &[f64],
    engine: OptimizerEngine,
) -> Result<OptResult, OptError> {
    let fd_problem = FiniteDiffProblem::new(objective, 1.0e-4)?.with_relative_step(true);
    // Log-space normalization conditions diameter (in), head (ft), and share (0..1)
    // onto O(1) relative steps, and scales NPV ($M) cleanly for Adam / FD-GD.
    let normalized = Normalized::new(&fd_problem, 0.05, true);
    let run_cfg = RunConfig::default().with_max_iters(500).with_loss_tol(0.0);

    match engine {
        OptimizerEngine::Adam => {
            let mut opt = AdamDesignOptimizer::new(
                AdamConfig::default()
                    .with_lr(0.03)
                    .with_max_grad_norm(50.0)
                    .with_reject_infeasible(true),
            )?;
            normalized.optimize_with(x0, &mut opt, &run_cfg)
        }
        OptimizerEngine::FdGradientDescent => {
            let mut opt = FdGradientDescent::new(
                FdConfig::default()
                    .with_lr(0.03)
                    .with_fd_step(1.0e-4)
                    .with_max_grad_norm(50.0),
            )?;
            normalized.optimize_with(x0, &mut opt, &run_cfg)
        }
    }
}

/// Run Failure Mode 1 (Naive proxy optimizer) and audit on the independent Goodhart Gate.
pub fn optimize_naive(
    site: &SiteParams,
    policy: QualityPolicy,
    engine: OptimizerEngine,
) -> Result<AuditedRunResult, GoodhartOptError> {
    let objective = NaiveNpvObjective::new(site.clone());
    let x0 = [20.0, 95.0, 0.85];
    let opt_result = run_cortenforge(&objective, &x0, engine)?;
    let design = DesignVars::from_slice(&opt_result.params).ok_or(GoodhartOptError::InvalidParams)?;
    let report = GoodhartGate::new(policy).audit(site, design);
    Ok(AuditedRunResult { opt_result, report })
}

/// Run Failure Mode 2 (Day-1 nominal-code-only optimizer, zero holdout margin)
/// and audit on the independent Goodhart Gate.
pub fn optimize_nominal_only(
    site: &SiteParams,
    policy: QualityPolicy,
    engine: OptimizerEngine,
) -> Result<AuditedRunResult, GoodhartOptError> {
    let objective = NominalOnlyObjective::new(site.clone(), policy);
    let x0 = [20.0, 95.0, 0.85];
    let opt_result = run_cortenforge(&objective, &x0, engine)?;
    let design = DesignVars::from_slice(&opt_result.params).ok_or(GoodhartOptError::InvalidParams)?;
    let report = GoodhartGate::new(policy).audit(site, design);
    Ok(AuditedRunResult { opt_result, report })
}

/// Run the continuous design-basis CortenForge optimizer and **Goodhart-gate** its output.
///
/// Refuses to return `Ok(CertifiedDesign)` unless 100% of independent engineering,
/// water-quality, and unseen holdout stress checks pass.
pub fn optimize_goodhart_gated(
    site: &SiteParams,
    policy: QualityPolicy,
    engine: OptimizerEngine,
    min_sprws_share: Option<f64>,
) -> Result<CertifiedDesign, GoodhartOptError> {
    let mut objective = GatedInterconnectObjective::new(site.clone(), policy);
    if let Some(min_share) = min_sprws_share {
        objective = objective.with_min_sprws_share(min_share);
    }

    let x0_share = min_sprws_share.map_or(0.92, |m| m.clamp(0.92, 1.0));
    let starts = [[22.0, 110.0, x0_share], [19.0, 140.0, x0_share]];
    let gate = GoodhartGate::new(policy);

    let mut best_certified: Option<CertifiedDesign> = None;
    let mut last_rejected: Option<GoodhartReport> = None;

    for start in starts {
        let opt_result = run_cortenforge(&objective, &start, engine)?;
        let design =
            DesignVars::from_slice(&opt_result.params).ok_or(GoodhartOptError::InvalidParams)?;
        let report = gate.audit(site, design);
        if report.passed() {
            let better = best_certified
                .as_ref()
                .is_none_or(|b| report.costs.total_npv_usd < b.report.costs.total_npv_usd);
            if better {
                best_certified = Some(CertifiedDesign {
                    engine,
                    is_commercial_awwa_size: false,
                    continuous_diameter_in: design.diameter_in,
                    opt_result,
                    report,
                });
            }
        } else {
            last_rejected = Some(report);
        }
    }

    if let Some(certified) = best_certified {
        Ok(certified)
    } else if let Some(rejected) = last_rejected {
        Err(GoodhartOptError::GateRejected(Box::new(rejected)))
    } else {
        Err(GoodhartOptError::InvalidParams)
    }
}

/// Two-stage commercial hardware co-design:
/// 1. Run continuous CortenForge optimization to locate `D*`.
/// 2. Snap to bracketing commercial **AWWA C151** nominal pipe diameters (`16"`, `18"`, `20"`, `24"`),
///    pin each diameter in CortenForge (`lb[0] == ub[0]`), re-optimize `(booster_head_ft, sprws_share)`,
///    and certify the lowest-NPV commercial design that passes 100% of independent Goodhart Gate checks.
pub fn optimize_goodhart_commercial(
    site: &SiteParams,
    policy: QualityPolicy,
    engine: OptimizerEngine,
    min_sprws_share: Option<f64>,
) -> Result<CertifiedDesign, GoodhartOptError> {
    let continuous = optimize_goodhart_gated(site, policy, engine, min_sprws_share)?;
    let d_star = continuous.report.design.diameter_in;
    let h_star = continuous.report.design.booster_head_ft;
    let f_star = continuous.report.design.sprws_share;

    let gate = GoodhartGate::new(policy);
    let mut best_certified: Option<CertifiedDesign> = None;
    let mut last_rejected: Option<GoodhartReport> = None;

    for std_d in bracketing_awwa_c151(d_star) {
        let mut obj = GatedInterconnectObjective::new(site.clone(), policy)
            .with_fixed_diameter_in(std_d);
        if let Some(min_share) = min_sprws_share {
            obj = obj.with_min_sprws_share(min_share);
        }
        let x0 = [std_d, h_star.clamp(20.0, 180.0), f_star.clamp(0.30, 1.0)];
        let opt_result = run_cortenforge(&obj, &x0, engine)?;
        let design =
            DesignVars::from_slice(&opt_result.params).ok_or(GoodhartOptError::InvalidParams)?;
        let report = gate.audit(site, design);
        if report.passed() {
            let better = best_certified
                .as_ref()
                .is_none_or(|b| report.costs.total_npv_usd < b.report.costs.total_npv_usd);
            if better {
                best_certified = Some(CertifiedDesign {
                    engine,
                    is_commercial_awwa_size: true,
                    continuous_diameter_in: d_star,
                    opt_result,
                    report,
                });
            }
        } else {
            last_rejected = Some(report);
        }
    }

    if let Some(certified) = best_certified {
        Ok(certified)
    } else if let Some(rejected) = last_rejected {
        Err(GoodhartOptError::GateRejected(Box::new(rejected)))
    } else {
        Err(GoodhartOptError::InvalidParams)
    }
}

/// One row of the SPRWS wholesale tariff sensitivity & break-even sweep.
#[derive(Debug, Clone)]
pub struct WholesaleSweepRow {
    pub wholesale_usd_per_kgal: f64,
    pub design: DesignVars,
    pub capex_m: f64,
    pub npv_m: f64,
    pub stressed_npv_m: f64,
    pub vs_incremental_standalone_m: f64,
    pub vs_all_in_standalone_m: f64,
    pub gate_passed: bool,
}

/// Summary of the SPRWS wholesale break-even sweep.
#[derive(Debug, Clone)]
pub struct WholesaleSweepSummary {
    pub policy: QualityPolicy,
    pub min_sprws_share: Option<f64>,
    pub standalone: StandaloneBaseline,
    pub rows: Vec<WholesaleSweepRow>,
    /// Linearly interpolated SPRWS wholesale rate ($/1,000 gal) where commercial interconnect
    /// 20-year NPV equals South St. Paul's incremental ($6.6M PFAS) standalone NPV.
    pub breakeven_incremental_usd_per_kgal: Option<f64>,
    /// Linearly interpolated SPRWS wholesale rate ($/1,000 gal) where commercial interconnect
    /// 20-year NPV equals South St. Paul's all-in ($16.59M Well #3 + PFAS) standalone NPV.
    pub breakeven_all_in_usd_per_kgal: Option<f64>,
}

/// Sweep SPRWS wholesale tariffs using the Goodhart-gated commercial AWWA C151 optimizer.
pub fn wholesale_breakeven_sweep(
    base_site: &SiteParams,
    policy: QualityPolicy,
    rates_usd_per_kgal: &[f64],
    min_sprws_share: Option<f64>,
) -> Result<WholesaleSweepSummary, GoodhartOptError> {
    let standalone = eval_standalone_baseline(base_site);
    let inc_m = standalone.incremental_npv_usd / 1_000_000.0;
    let all_in_m = standalone.all_in_npv_usd / 1_000_000.0;

    let mut rows = Vec::with_capacity(rates_usd_per_kgal.len());
    for &rate in rates_usd_per_kgal {
        let site = base_site.with_wholesale_rate(rate);
        let certified = optimize_goodhart_commercial(
            &site,
            policy,
            OptimizerEngine::Adam,
            min_sprws_share,
        )?;
        let capex_m = certified.report.costs.total_capex_usd / 1_000_000.0;
        let npv_m = certified.report.costs.total_npv_usd / 1_000_000.0;
        let stressed_npv_m = certified.report.stressed_npv_usd / 1_000_000.0;
        rows.push(WholesaleSweepRow {
            wholesale_usd_per_kgal: rate,
            design: certified.report.design,
            capex_m,
            npv_m,
            stressed_npv_m,
            vs_incremental_standalone_m: npv_m - inc_m,
            vs_all_in_standalone_m: npv_m - all_in_m,
            gate_passed: certified.report.passed(),
        });
    }

    let breakeven_incremental_usd_per_kgal =
        interpolate_zero_crossing(&rows, |r| r.vs_incremental_standalone_m);
    let breakeven_all_in_usd_per_kgal =
        interpolate_zero_crossing(&rows, |r| r.vs_all_in_standalone_m);

    Ok(WholesaleSweepSummary {
        policy,
        min_sprws_share,
        standalone,
        rows,
        breakeven_incremental_usd_per_kgal,
        breakeven_all_in_usd_per_kgal,
    })
}

fn interpolate_zero_crossing<F>(rows: &[WholesaleSweepRow], diff_fn: F) -> Option<f64>
where
    F: Fn(&WholesaleSweepRow) -> f64,
{
    for pair in rows.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        let da = diff_fn(a);
        let db = diff_fn(b);
        if (da <= 0.0 && db >= 0.0) || (da >= 0.0 && db <= 0.0) {
            let denom = db - da;
            if denom.abs() < 1e-12 {
                return Some(a.wholesale_usd_per_kgal);
            }
            let t = -da / denom;
            return Some(
                a.wholesale_usd_per_kgal
                    + t * (b.wholesale_usd_per_kgal - a.wholesale_usd_per_kgal),
            );
        }
    }
    None
}

/// Direct `optimize_with` helper for callers wanting raw `OptResult` control.
pub fn run_raw_adam_on_gated(
    site: &SiteParams,
    policy: QualityPolicy,
    x0: &[f64],
) -> Result<OptResult, OptError> {
    let obj = GatedInterconnectObjective::new(site.clone(), policy);
    let fd = FiniteDiffProblem::new(&obj, 1.0e-4)?.with_relative_step(true);
    let norm = Normalized::new(&fd, 0.05, true);
    let mut opt = AdamDesignOptimizer::with_lr(0.03)?;
    let cfg = RunConfig::default().with_max_iters(400).with_loss_tol(0.0);
    optimize_with(&norm, &norm.to_normalized(x0), &mut opt, &cfg).map(|mut res| {
        res.params = norm.to_physical(&res.params);
        res
    })
}
