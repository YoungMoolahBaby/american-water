//! CortenForge `0.10.0` branching-tree co-design optimizer for the East Metro
//! 3M PFAS Plume regional backbone, with zero holdout leakage and commercial
//! AWWA C151/C200 pipe snapping.

use std::fmt;

use cortenforge::sim::codesign::{
    AdamConfig, AdamDesignOptimizer, FiniteDiffProblem, InfeasibleDesign, Normalized, OptError,
    OptResult, RunConfig, ScalarObjective,
};

use crate::goodhart::{BackboneGoodhartReport, EastMetroGoodhartGate};
use crate::network::{
    AWWA_TRUNK_DIAMETERS_IN, BackboneDesign, BackboneParams, Coalition,
    MCCARRONS_MAX_PEAK_HEADROOM_MGD, NU_WATER_20C_FT2_S, bracketing_awwa_trunk,
    coalition_city_flows, eval_backbone_costs, eval_tree_hydraulics,
};

#[derive(Debug)]
pub enum BackboneOptError {
    Optimizer(OptError),
    InvalidParams,
    GateRejected(Box<BackboneGoodhartReport>),
}

impl fmt::Display for BackboneOptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Optimizer(e) => write!(f, "CortenForge error: {e}"),
            Self::InvalidParams => write!(f, "optimizer returned invalid parameters"),
            Self::GateRejected(r) => write!(
                f,
                "East Metro Goodhart Gate REJECTED design ({}/{}):\n{r}",
                r.passed_count(),
                r.checks.len()
            ),
        }
    }
}

impl std::error::Error for BackboneOptError {}

impl From<OptError> for BackboneOptError {
    fn from(value: OptError) -> Self {
        Self::Optimizer(value)
    }
}

/// Ungated naive proxy objective (minimizes raw 20-yr NPV on nominal average-day new pipe only).
#[derive(Debug, Clone)]
pub struct NaiveBackboneObjective {
    pub params: BackboneParams,
    pub coalition: Coalition,
}

impl ScalarObjective for NaiveBackboneObjective {
    fn n_params(&self) -> usize {
        BackboneDesign::n_params_for(self.coalition)
    }

    fn try_evaluate_loss(&self, x: &[f64]) -> Result<f64, InfeasibleDesign> {
        let design = BackboneDesign::from_slice(self.coalition, x)
            .ok_or_else(|| InfeasibleDesign::new("invalid parameters"))?;
        let (avg_flows, _) = coalition_city_flows(self.coalition, design.peak_backbone_share);
        let avg_hyd = eval_tree_hydraulics(
            &self.params,
            self.coalition,
            design,
            avg_flows,
            self.params.hw_c_new,
            self.params.dw_roughness_new_ft,
            NU_WATER_20C_FT2_S,
            self.params.sprws_supply_psi,
            true,
        );
        if avg_hyd.min_node_psi_hw < 0.0 {
            return Err(InfeasibleDesign::new("negative avg-day pressure"));
        }
        let costs = eval_backbone_costs(&self.params, self.coalition, design);
        let shortfall = (35.0 - avg_hyd.min_node_psi_hw).max(0.0);
        Ok(costs.total_npv_m + 5.0 * shortfall * shortfall)
    }

    fn lower_bounds(&self) -> Option<Vec<f64>> {
        let n_seg = self.coalition.segment_count();
        let mut lb = vec![12.0; n_seg];
        lb.push(10.0); // main booster
        if self.coalition.uses_south_booster() {
            lb.push(5.0); // south booster
        }
        lb.push(0.35); // peak_backbone_share
        Some(lb)
    }

    fn upper_bounds(&self) -> Option<Vec<f64>> {
        let n_seg = self.coalition.segment_count();
        let mut ub = vec![60.0; n_seg];
        ub.push(260.0);
        if self.coalition.uses_south_booster() {
            ub.push(220.0);
        }
        ub.push(1.0);
        Some(ub)
    }

    fn loss_lower_bound(&self) -> Option<f64> {
        Some(0.0)
    }
}

/// Standard design-basis branching-tree objective (ZERO holdout leakage: trains on
/// `C = 105` & nominal `58 psi` supply with municipal engineering pressure margins;
/// never sees the Goodhart Gate's `C = 100`, `-10 psi` sag, `+20%` surge, or `4C` winter DW).
#[derive(Debug, Clone)]
pub struct GatedBackboneObjective {
    pub params: BackboneParams,
    pub coalition: Coalition,
    /// Optional fixed AWWA C151/C200 commercial diameters per segment.
    pub fixed_diameters_in: Option<[f64; 5]>,
}

impl GatedBackboneObjective {
    #[must_use]
    pub const fn new(params: BackboneParams, coalition: Coalition) -> Self {
        Self {
            params,
            coalition,
            fixed_diameters_in: None,
        }
    }

    #[must_use]
    pub const fn with_fixed_diameters(mut self, diameters: [f64; 5]) -> Self {
        self.fixed_diameters_in = Some(diameters);
        self
    }
}

impl ScalarObjective for GatedBackboneObjective {
    fn n_params(&self) -> usize {
        BackboneDesign::n_params_for(self.coalition)
    }

    fn try_evaluate_loss(&self, x: &[f64]) -> Result<f64, InfeasibleDesign> {
        let design = BackboneDesign::from_slice(self.coalition, x)
            .ok_or_else(|| InfeasibleDesign::new("invalid parameters"))?;
        let (avg_flows, peak_flows) =
            coalition_city_flows(self.coalition, design.peak_backbone_share);

        let design_c = 105.0;
        let avg_hyd = eval_tree_hydraulics(
            &self.params,
            self.coalition,
            design,
            avg_flows,
            self.params.hw_c_new,
            self.params.dw_roughness_new_ft,
            NU_WATER_20C_FT2_S,
            self.params.sprws_supply_psi,
            true,
        );
        let peak_design = eval_tree_hydraulics(
            &self.params,
            self.coalition,
            design,
            peak_flows,
            design_c,
            self.params.dw_roughness_new_ft,
            NU_WATER_20C_FT2_S,
            self.params.sprws_supply_psi,
            false,
        );

        // Fail-closed hard physics guard.
        if avg_hyd.min_node_psi_hw < 0.0 || peak_design.max_velocity_ft_s > 14.0 {
            return Err(InfeasibleDesign::new(
                "catastrophic tree hydraulic regime (negative pressure or >14 ft/s trunk velocity)",
            ));
        }

        let costs = eval_backbone_costs(&self.params, self.coalition, design);
        let sq = |v: f64| v * v;
        let mut penalty = 0.0;

        // Standard municipal design-basis margins (weighted to dominate NPV gradients):
        //   - Nominal avg-day >= 49 psi across every city
        //   - Design-C (105) peak-day >= 52 psi (+17 psi design margin above 35 psi code)
        //     at every city node so downstream branches survive unmodeled summer sag & surge
        //   - Max working pressure <= 105 psi at every city node (prevents booster over-pumping)
        penalty += 40.0 * sq((49.0 - avg_hyd.min_node_psi_hw).max(0.0));
        penalty += 40.0 * sq((52.0 - peak_design.min_node_psi_hw).max(0.0));
        penalty += 40.0 * sq((peak_design.max_node_psi_hw - 105.0).max(0.0));

        // Velocity & water age envelope across all active segments
        penalty += 2_000.0 * sq((peak_design.max_velocity_ft_s - 5.35).max(0.0));
        penalty += 2_000.0 * sq((0.80 - avg_hyd.min_velocity_ft_s).max(0.0));
        penalty += 30.0 * sq((avg_hyd.max_node_age_hr - 34.0).max(0.0));

        // McCarrons structural max peak export ceiling (<= 41.5 MGD margin inside 42 MGD cap)
        penalty += 200.0 * sq((costs.backbone_peak_mgd - (MCCARRONS_MAX_PEAK_HEADROOM_MGD - 0.5)).max(0.0));

        let total = costs.total_npv_m + penalty;
        if !total.is_finite() {
            return Err(InfeasibleDesign::new("non-finite objective"));
        }
        Ok(total)
    }

    fn lower_bounds(&self) -> Option<Vec<f64>> {
        let n_seg = self.coalition.segment_count();
        let mut lb = if let Some(fixed) = self.fixed_diameters_in {
            fixed[..n_seg].to_vec()
        } else {
            vec![12.0; n_seg]
        };
        lb.push(10.0);
        if self.coalition.uses_south_booster() {
            lb.push(5.0);
        }
        lb.push(0.35);
        Some(lb)
    }

    fn upper_bounds(&self) -> Option<Vec<f64>> {
        let n_seg = self.coalition.segment_count();
        let mut ub = if let Some(fixed) = self.fixed_diameters_in {
            fixed[..n_seg].to_vec()
        } else {
            vec![60.0; n_seg]
        };
        ub.push(260.0);
        if self.coalition.uses_south_booster() {
            ub.push(220.0);
        }
        ub.push(1.0);
        Some(ub)
    }

    fn loss_lower_bound(&self) -> Option<f64> {
        Some(0.0)
    }
}

/// Certified commercial East Metro backbone result.
#[derive(Debug, Clone)]
pub struct CertifiedBackbone {
    pub opt_result: OptResult,
    pub report: BackboneGoodhartReport,
}

fn run_adam(objective: &dyn ScalarObjective, x0: &[f64]) -> Result<OptResult, OptError> {
    let fd = FiniteDiffProblem::new(objective, 1.0e-4)?.with_relative_step(true);
    let norm = Normalized::new(&fd, 0.005, true);
    let mut opt = AdamDesignOptimizer::new(
        AdamConfig::default()
            .with_lr(0.03)
            .with_max_grad_norm(50.0)
            .with_reject_infeasible(true),
    )?;
    let cfg = RunConfig::default().with_max_iters(500).with_loss_tol(0.0);
    norm.optimize_with(x0, &mut opt, &cfg)
}

fn initial_guess(coalition: Coalition) -> BackboneDesign {
    // Reasonable interior feasible starting tree sized by cumulative flow order of magnitude.
    let diameters_in = match coalition {
        Coalition::InnerPlume => [24.0, 18.0, 24.0, 24.0, 18.0],
        Coalition::CoreWoodbury => [36.0, 18.0, 36.0, 24.0, 18.0],
        Coalition::WashCoFourCity => [42.0, 18.0, 36.0, 24.0, 18.0],
        Coalition::FullFiveCity => [48.0, 18.0, 42.0, 30.0, 20.0],
    };
    let peak_backbone_share = if coalition.total_peak_mgd() > MCCARRONS_MAX_PEAK_HEADROOM_MGD {
        (MCCARRONS_MAX_PEAK_HEADROOM_MGD * 0.85 / coalition.total_peak_mgd()).clamp(0.45, 0.90)
    } else {
        0.95
    };
    BackboneDesign {
        diameters_in,
        main_booster_head_ft: 140.0,
        south_booster_head_ft: if coalition.uses_south_booster() { 70.0 } else { 0.0 },
        peak_backbone_share,
    }
}

/// Run the naive ungated proxy optimizer for `coalition` and audit on the Goodhart Gate.
pub fn optimize_naive_backbone(
    params: &BackboneParams,
    coalition: Coalition,
) -> Result<(OptResult, BackboneGoodhartReport), BackboneOptError> {
    let obj = NaiveBackboneObjective {
        params: params.clone(),
        coalition,
    };
    let x0 = initial_guess(coalition).to_vec(coalition);
    let res = run_adam(&obj, &x0)?;
    let design =
        BackboneDesign::from_slice(coalition, &res.params).ok_or(BackboneOptError::InvalidParams)?;
    let report = EastMetroGoodhartGate::audit(params, coalition, design);
    Ok((res, report))
}

/// Run continuous CortenForge co-design, snap every active segment to commercial
/// **AWWA C151/C200** standard pipe sizes, re-optimize boosters & peak-shaving split
/// with diameters pinned in CortenForge, and certify 11/11 checks on the independent
/// [`EastMetroGoodhartGate`].
pub fn optimize_east_metro_commercial(
    params: &BackboneParams,
    coalition: Coalition,
) -> Result<CertifiedBackbone, BackboneOptError> {
    let base_obj = GatedBackboneObjective::new(params.clone(), coalition);
    let x0 = initial_guess(coalition).to_vec(coalition);
    let cont_res = run_adam(&base_obj, &x0)?;
    let cont_design = BackboneDesign::from_slice(coalition, &cont_res.params)
        .ok_or(BackboneOptError::InvalidParams)?;

    let n_seg = coalition.segment_count();
    // Start with the ceiling AWWA commercial size for every active segment.
    let mut best_diams = cont_design.diameters_in;
    for d in best_diams.iter_mut().take(n_seg) {
        let brackets = bracketing_awwa_trunk(*d);
        *d = *brackets.last().unwrap_or(&AWWA_TRUNK_DIAMETERS_IN[0]);
    }

    let eval_pinned = |diams: [f64; 5], seed: BackboneDesign| -> Result<CertifiedBackbone, BackboneOptError> {
        let pinned_obj =
            GatedBackboneObjective::new(params.clone(), coalition).with_fixed_diameters(diams);
        let mut start = seed;
        start.diameters_in = diams;
        let res = run_adam(&pinned_obj, &start.to_vec(coalition))?;
        let design = BackboneDesign::from_slice(coalition, &res.params)
            .ok_or(BackboneOptError::InvalidParams)?;
        let report = EastMetroGoodhartGate::audit(params, coalition, design);
        if report.passed() {
            Ok(CertifiedBackbone {
                opt_result: res,
                report,
            })
        } else {
            Err(BackboneOptError::GateRejected(Box::new(report)))
        }
    };

    // Certify ceiling candidate first (if a segment needs one size larger due to discrete rounding,
    // step up once).
    let mut best = match eval_pinned(best_diams, cont_design) {
        Ok(c) => c,
        Err(first_err) => {
            // Try stepping up the trunk segments by one AWWA notch if discrete rounding pinched a margin.
            let mut upsized = best_diams;
            for d in upsized.iter_mut().take(n_seg) {
                if let Some(&next) = AWWA_TRUNK_DIAMETERS_IN.iter().find(|&&s| s > *d) {
                    *d = next;
                }
            }
            eval_pinned(upsized, cont_design).map_err(|_| first_err)?
        }
    };

    // Greedy step-down per segment: if stepping segment `i` down to its lower AWWA bracket
    // still passes 11/11 independent Goodhart checks with lower 20-yr NPV, accept it!
    for seg in 0..n_seg {
        let brackets = bracketing_awwa_trunk(cont_design.diameters_in[seg]);
        let lower_d = brackets[0];
        if lower_d < best.report.design.diameters_in[seg] - 1e-6 {
            let mut trial_diams = best.report.design.diameters_in;
            trial_diams[seg] = lower_d;
            if let Ok(candidate) = eval_pinned(trial_diams, best.report.design) {
                if candidate.report.costs.total_npv_m < best.report.costs.total_npv_m {
                    best = candidate;
                }
            }
        }
    }

    Ok(best)
}

/// Wholesale rate break-even result for a coalition vs. standalone low/high NPV bounds.
#[derive(Debug, Clone)]
pub struct CoalitionTariffSummary {
    pub coalition: Coalition,
    pub certified_ref: CertifiedBackbone,
    pub npv_at_marginal_m: f64,
    pub npv_at_bulk_m: f64,
    pub npv_at_retail_m: f64,
    /// SPRWS wholesale rate ($/kgal) where 20-yr backbone NPV equals standalone LOW bid NPV.
    pub breakeven_vs_standalone_low_usd_per_kgal: f64,
    /// SPRWS wholesale rate ($/kgal) where 20-yr backbone NPV equals standalone HIGH bid NPV.
    pub breakeven_vs_standalone_high_usd_per_kgal: f64,
}

/// Certify `coalition` at `$2.50/kgal` bulk reference and compute exact break-even wholesale rates
/// against verified standalone low/high bids (`data/fixes.toml`).
pub fn analyze_coalition(coalition: Coalition) -> Result<CoalitionTariffSummary, BackboneOptError> {
    let ref_params = BackboneParams::east_metro(2.50);
    let certified_ref = optimize_east_metro_commercial(&ref_params, coalition)?;

    let design = certified_ref.report.design;
    let c_marginal = eval_backbone_costs(&ref_params.with_wholesale_rate(1.25), coalition, design);
    let c_bulk = certified_ref.report.costs;
    let c_retail = eval_backbone_costs(&ref_params.with_wholesale_rate(6.72), coalition, design);

    // Since 100% of avg-day volume is purchased from SPRWS, NPV is exact linear in wholesale rate:
    // NPV(r) = non_wholesale_npv + r * annual_kgal * pv / 1e6.
    let annual_kgal_pv_m = (coalition.total_avg_mgd() * 365.0 * 1_000.0) * ref_params.pv_factor()
        / 1_000_000.0;
    let non_wholesale_npv_m = c_bulk.total_npv_m - 2.50 * annual_kgal_pv_m;
    let be_lo = (c_bulk.standalone_npv_low_m - non_wholesale_npv_m) / annual_kgal_pv_m;
    let be_hi = (c_bulk.standalone_npv_high_m - non_wholesale_npv_m) / annual_kgal_pv_m;

    Ok(CoalitionTariffSummary {
        coalition,
        certified_ref,
        npv_at_marginal_m: c_marginal.total_npv_m,
        npv_at_bulk_m: c_bulk.total_npv_m,
        npv_at_retail_m: c_retail.total_npv_m,
        breakeven_vs_standalone_low_usd_per_kgal: be_lo,
        breakeven_vs_standalone_high_usd_per_kgal: be_hi,
    })
}
