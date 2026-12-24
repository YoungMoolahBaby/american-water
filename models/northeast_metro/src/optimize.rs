//! CortenForge `0.10.0` coupled aquifer-drawdown & conjunctive SPRWS trunk optimizer
//! for the Northeast Metro / White Bear Lake corridor.

use std::fmt;

use cortenforge::sim::codesign::{
    AdamConfig, AdamDesignOptimizer, FiniteDiffProblem, InfeasibleDesign, Normalized, OptError,
    OptResult, RunConfig, ScalarObjective,
};

use crate::aquifer::{
    AWWA_PIPE_IN, MCCARRONS_MAX_PEAK_HEADROOM_MGD, NU_WATER_20C_FT2_S, NeCorridor, NeDesign,
    NeMetroParams, WBL_COURT_TRIGGER_ELEV_FT, bracketing_awwa, corridor_flows,
    eval_aquifer_response, eval_ne_costs, eval_ne_hydraulics,
};
use crate::goodhart::{NeGoodhartReport, NeMetroGoodhartGate};

#[derive(Debug)]
pub enum NeOptError {
    Optimizer(OptError),
    InvalidParams,
    GateRejected(Box<NeGoodhartReport>),
}

impl fmt::Display for NeOptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Optimizer(e) => write!(f, "CortenForge error: {e}"),
            Self::InvalidParams => write!(f, "optimizer returned invalid parameters"),
            Self::GateRejected(r) => write!(
                f,
                "Northeast Metro Goodhart Gate REJECTED ({}/{}):\n{r}",
                r.passed_count(),
                r.checks.len()
            ),
        }
    }
}

impl std::error::Error for NeOptError {}

impl From<OptError> for NeOptError {
    fn from(value: OptError) -> Self {
        Self::Optimizer(value)
    }
}

/// Operating mode constraint for comparison: optimal conjunctive split vs. full-peak conversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversionMode {
    /// CortenForge co-designs both annual surface share and peak-day surface share.
    ConjunctiveOptimal,
    /// Full 100% annual + 100% peak-day conversion (Met Council Alt 1B/2B analog).
    FullPeakConversion,
}

/// Failure Mode 1 — Naive proxy optimizer (minimizes 20-yr NPV on nominal avg-day new pipe only,
/// ignoring aquifer drawdown, White Bear Lake elevation, peak aging, and drought holdouts).
#[derive(Debug, Clone)]
pub struct NaiveNeObjective {
    pub params: NeMetroParams,
    pub corridor: NeCorridor,
}

impl ScalarObjective for NaiveNeObjective {
    fn n_params(&self) -> usize {
        NeDesign::n_params_for(self.corridor)
    }

    fn try_evaluate_loss(&self, x: &[f64]) -> Result<f64, InfeasibleDesign> {
        let design = NeDesign::from_slice(self.corridor, x)
            .ok_or_else(|| InfeasibleDesign::new("invalid parameters"))?;
        let (avg_flows, _) = corridor_flows(self.corridor, design);
        let avg_hyd = eval_ne_hydraulics(
            &self.params,
            self.corridor,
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
        let costs = eval_ne_costs(&self.params, self.corridor, design);
        let short = (35.0 - avg_hyd.min_node_psi_hw).max(0.0);
        Ok(costs.total_npv_m + 5.0 * short * short)
    }

    fn lower_bounds(&self) -> Option<Vec<f64>> {
        let n = self.corridor.seg_count();
        let mut lb = vec![12.0; n];
        lb.extend_from_slice(&[10.0, 0.25, 0.25]);
        Some(lb)
    }

    fn upper_bounds(&self) -> Option<Vec<f64>> {
        let n = self.corridor.seg_count();
        let mut ub = vec![60.0; n];
        ub.extend_from_slice(&[240.0, 1.0, 1.0]);
        Some(ub)
    }

    fn loss_lower_bound(&self) -> Option<f64> {
        Some(0.0)
    }
}

/// Design-basis coupled aquifer + branching trunk objective (ZERO holdout leakage:
/// trains only on normal-year lake buffer & design-C=105 nominal supply; never sees
/// the Goodhart Gate's unseen -2.4 ft drought, C=100 aging, -10 psi sag, +20% surge,
/// or 4 deg C winter Darcy-Weisbach).
#[derive(Debug, Clone)]
pub struct GatedNeObjective {
    pub params: NeMetroParams,
    pub corridor: NeCorridor,
    pub mode: ConversionMode,
    pub fixed_diameters_in: Option<[f64; 5]>,
}

impl GatedNeObjective {
    #[must_use]
    pub const fn new(params: NeMetroParams, corridor: NeCorridor, mode: ConversionMode) -> Self {
        Self {
            params,
            corridor,
            mode,
            fixed_diameters_in: None,
        }
    }

    #[must_use]
    pub const fn with_fixed_diameters(mut self, diams: [f64; 5]) -> Self {
        self.fixed_diameters_in = Some(diams);
        self
    }
}

impl ScalarObjective for GatedNeObjective {
    fn n_params(&self) -> usize {
        NeDesign::n_params_for(self.corridor)
    }

    fn try_evaluate_loss(&self, x: &[f64]) -> Result<f64, InfeasibleDesign> {
        let design = NeDesign::from_slice(self.corridor, x)
            .ok_or_else(|| InfeasibleDesign::new("invalid parameters"))?;
        let aquifer = eval_aquifer_response(&self.params, self.corridor, design);
        let (avg_flows, peak_flows) = corridor_flows(self.corridor, design);

        let design_c = 105.0;
        let avg_hyd = eval_ne_hydraulics(
            &self.params,
            self.corridor,
            design,
            avg_flows,
            self.params.hw_c_new,
            self.params.dw_roughness_new_ft,
            NU_WATER_20C_FT2_S,
            self.params.sprws_supply_psi,
            true,
        );
        let peak_design = eval_ne_hydraulics(
            &self.params,
            self.corridor,
            design,
            peak_flows,
            design_c,
            self.params.dw_roughness_new_ft,
            NU_WATER_20C_FT2_S,
            self.params.sprws_supply_psi,
            false,
        );

        if avg_hyd.min_node_psi_hw < 0.0 || peak_design.max_velocity_ft_s > 14.0 {
            return Err(InfeasibleDesign::new("catastrophic hydraulic regime"));
        }

        let costs = eval_ne_costs(&self.params, self.corridor, design);
        let sq = |v: f64| v * v;
        let mut penalty = 0.0;

        // Design-basis hydrogeologic margin: +1.1 ft normal-year lake buffer above
        // 923.5 ft court trigger (standard lake-management buffer; does NOT peek at
        // the unseen -2.4 ft 2012 drought holdout!) + >= 15.5 ft aquifer head recovery.
        penalty += 4_000.0 * sq(((WBL_COURT_TRIGGER_ELEV_FT + 1.1) - aquifer.wbl_normal_elev_ft).max(0.0));
        penalty += 100.0 * sq((15.5 - aquifer.aquifer_head_recovery_ft).max(0.0));

        // Design-basis hydraulic pressure envelope (52..105 psi at C=105)
        penalty += 40.0 * sq((49.0 - avg_hyd.min_node_psi_hw).max(0.0));
        penalty += 40.0 * sq((52.0 - peak_design.min_node_psi_hw).max(0.0));
        penalty += 40.0 * sq((peak_design.max_node_psi_hw - 105.0).max(0.0));

        // Velocity & water-age envelope
        penalty += 2_000.0 * sq((peak_design.max_velocity_ft_s - 5.35).max(0.0));
        penalty += 2_000.0 * sq((0.80 - avg_hyd.min_velocity_ft_s).max(0.0));
        penalty += 30.0 * sq((avg_hyd.max_node_age_hr - 34.0).max(0.0));

        // McCarrons structural peak ceiling margin
        penalty += 200.0 * sq((costs.backbone_peak_mgd - (MCCARRONS_MAX_PEAK_HEADROOM_MGD - 0.5)).max(0.0));

        let total = costs.total_npv_m + penalty;
        if !total.is_finite() {
            return Err(InfeasibleDesign::new("non-finite objective"));
        }
        Ok(total)
    }

    fn lower_bounds(&self) -> Option<Vec<f64>> {
        let n = self.corridor.seg_count();
        let mut lb = if let Some(f) = self.fixed_diameters_in {
            f[..n].to_vec()
        } else {
            vec![12.0; n]
        };
        lb.push(10.0);
        match self.mode {
            ConversionMode::ConjunctiveOptimal => {
                lb.push(0.25);
                lb.push(0.25);
            }
            ConversionMode::FullPeakConversion => {
                lb.push(1.0);
                lb.push(1.0);
            }
        }
        Some(lb)
    }

    fn upper_bounds(&self) -> Option<Vec<f64>> {
        let n = self.corridor.seg_count();
        let mut ub = if let Some(f) = self.fixed_diameters_in {
            f[..n].to_vec()
        } else {
            vec![60.0; n]
        };
        ub.push(240.0);
        ub.push(1.0);
        ub.push(1.0);
        Some(ub)
    }

    fn loss_lower_bound(&self) -> Option<f64> {
        Some(0.0)
    }
}

#[derive(Debug, Clone)]
pub struct CertifiedNeDesign {
    pub mode: ConversionMode,
    pub opt_result: OptResult,
    pub report: NeGoodhartReport,
}

fn run_adam(objective: &dyn ScalarObjective, x0: &[f64]) -> Result<OptResult, OptError> {
    let fd = FiniteDiffProblem::new(objective, 1.0e-4)?.with_relative_step(true);
    let norm = Normalized::new(&fd, 0.008, true);
    let mut opt = AdamDesignOptimizer::new(
        AdamConfig::default()
            .with_lr(0.03)
            .with_max_grad_norm(50.0)
            .with_reject_infeasible(true),
    )?;
    let cfg = RunConfig::default().with_max_iters(500).with_loss_tol(0.0);
    norm.optimize_with(x0, &mut opt, &cfg)
}

fn initial_guess(corridor: NeCorridor, mode: ConversionMode) -> NeDesign {
    let (diameters_in, f_ann, f_peak) = match (corridor, mode) {
        (NeCorridor::PhaseOneCore, ConversionMode::ConjunctiveOptimal) => {
            ([30.0, 18.0, 24.0, 16.0, 18.0], 0.85, 0.45)
        }
        (NeCorridor::PhaseOneCore, ConversionMode::FullPeakConversion) => {
            ([42.0, 24.0, 36.0, 20.0, 24.0], 1.0, 1.0)
        }
        (NeCorridor::PhaseOnePlusLinoLakes, ConversionMode::ConjunctiveOptimal) => {
            ([30.0, 18.0, 30.0, 16.0, 18.0], 0.85, 0.42)
        }
        (NeCorridor::PhaseOnePlusLinoLakes, ConversionMode::FullPeakConversion) => {
            ([48.0, 24.0, 42.0, 20.0, 24.0], 1.0, 1.0)
        }
    };
    NeDesign {
        diameters_in,
        main_booster_head_ft: 110.0,
        surface_annual_share: f_ann,
        surface_peak_share: f_peak,
    }
}

pub fn optimize_naive_ne(
    params: &NeMetroParams,
    corridor: NeCorridor,
) -> Result<(OptResult, NeGoodhartReport), NeOptError> {
    let obj = NaiveNeObjective {
        params: params.clone(),
        corridor,
    };
    let x0 = initial_guess(corridor, ConversionMode::ConjunctiveOptimal).to_vec(corridor);
    let res = run_adam(&obj, &x0)?;
    let design = NeDesign::from_slice(corridor, &res.params).ok_or(NeOptError::InvalidParams)?;
    let report = NeMetroGoodhartGate::audit(params, corridor, design);
    Ok((res, report))
}

/// Optimize coupled aquifer & branching trunk design, snap every active segment to
/// commercial **AWWA C151/C200** standard pipe sizes, re-optimize booster + conjunctive
/// shares with diameters pinned in CortenForge, and certify 13/13 Goodhart checks.
pub fn optimize_ne_commercial(
    params: &NeMetroParams,
    corridor: NeCorridor,
    mode: ConversionMode,
) -> Result<CertifiedNeDesign, NeOptError> {
    let base_obj = GatedNeObjective::new(params.clone(), corridor, mode);
    let x0 = initial_guess(corridor, mode).to_vec(corridor);
    let cont_res = run_adam(&base_obj, &x0)?;
    let cont_design =
        NeDesign::from_slice(corridor, &cont_res.params).ok_or(NeOptError::InvalidParams)?;

    let n = corridor.seg_count();
    let mut ceil_diams = cont_design.diameters_in;
    let mut floor_diams = cont_design.diameters_in;
    let mut nearest_diams = cont_design.diameters_in;
    for seg in 0..n {
        let d = cont_design.diameters_in[seg];
        let br = bracketing_awwa(d);
        let lo = br[0];
        let hi = *br.last().unwrap_or(&AWWA_PIPE_IN[0]);
        floor_diams[seg] = lo;
        ceil_diams[seg] = hi;
        nearest_diams[seg] = if (d - lo).abs() <= (hi - d).abs() { lo } else { hi };
    }

    let eval_pinned =
        |diams: [f64; 5], seed: NeDesign| -> Result<CertifiedNeDesign, NeOptError> {
            let obj = GatedNeObjective::new(params.clone(), corridor, mode)
                .with_fixed_diameters(diams);
            let mut start = seed;
            start.diameters_in = diams;
            let res = run_adam(&obj, &start.to_vec(corridor))?;
            let design =
                NeDesign::from_slice(corridor, &res.params).ok_or(NeOptError::InvalidParams)?;
            let report = NeMetroGoodhartGate::audit(params, corridor, design);
            if report.passed() {
                Ok(CertifiedNeDesign {
                    mode,
                    opt_result: res,
                    report,
                })
            } else {
                Err(NeOptError::GateRejected(Box::new(report)))
            }
        };

    // Build an extra mixed candidate that repairs any branch where `ceil` caused stagnation
    // (e.g. high-peaking branches like Mahtomedi stepping from 20" up to 24").
    let mut mixed_diams = ceil_diams;
    let (avg_flows_probe, _) = corridor_flows(corridor, cont_design);
    let probe_hyd = eval_ne_hydraulics(
        params,
        corridor,
        NeDesign {
            diameters_in: mixed_diams,
            ..cont_design
        },
        avg_flows_probe,
        params.hw_c_new,
        params.dw_roughness_new_ft,
        NU_WATER_20C_FT2_S,
        params.sprws_supply_psi,
        true,
    );
    for seg in 0..n {
        if probe_hyd.seg_velocity_ft_s[seg] < 0.78 {
            mixed_diams[seg] = floor_diams[seg];
        }
    }

    // Evaluate nearest, mixed, floor, and ceiling AWWA brackets (handling both under-sizing
    // on pressure and over-sizing on anti-stagnation velocity cleanly).
    let mut best: Option<CertifiedNeDesign> = None;
    let mut last_err: Option<NeOptError> = None;
    for seed_diams in [mixed_diams, nearest_diams, floor_diams, ceil_diams] {
        match eval_pinned(seed_diams, cont_design) {
            Ok(cand) => {
                if best
                    .as_ref()
                    .is_none_or(|b| cand.report.costs.total_npv_m < b.report.costs.total_npv_m)
                {
                    best = Some(cand);
                }
            }
            Err(e) => last_err = Some(e),
        }
    }
    let mut best = match best {
        Some(b) => b,
        None => return Err(last_err.unwrap_or(NeOptError::InvalidParams)),
    };

    for seg in 0..n {
        let lower_d = bracketing_awwa(cont_design.diameters_in[seg])[0];
        if lower_d < best.report.design.diameters_in[seg] - 1e-6 {
            let mut trial = best.report.design.diameters_in;
            trial[seg] = lower_d;
            if let Ok(cand) = eval_pinned(trial, best.report.design) {
                if cand.report.costs.total_npv_m < best.report.costs.total_npv_m {
                    best = cand;
                }
            }
        }
    }

    Ok(best)
}
