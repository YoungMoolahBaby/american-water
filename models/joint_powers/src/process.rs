//! Hybrid Reverse Osmosis (RO) + bypass GAC/IX process physics, landlocked
//! radioactive/PFAS concentrate brine accounting, and joint-powers economy-of-scale
//! cost modeling for non-3M-settlement Twin Cities suburbs:
//!   - Apple Valley (55,248 pop; $100M-$106M planned 22 MGD membrane/RO plant)
//!   - Burnsville (65,244 pop; adjacent Dakota County hybrid WTP, 41.1 ppm sodium)
//!   - Stillwater (20,600 pop; $40M for up to 3 decentralized PFAS plants)
//!   - Brooklyn Park (83,543 pop; $50M-$80M centralized PFAS upgrade, 23.47 ppt PFAS, 13 pCi/L alpha)

use std::f64::consts::PI;

pub const MGD_TO_CFS: f64 = 1.547_228_6;
pub const MGD_TO_GPM: f64 = 694.444_444_4;
pub const FT_PER_PSI: f64 = 2.306_7;
pub const GRAVITY_FT_S2: f64 = 32.174;
/// Dynamic viscosity ratio of 4 deg C Minnesota groundwater vs. 20 deg C standard RO rating
/// (1.567 cP / 1.002 cP = 1.564x — cold groundwater dramatically increases RO feed pressure!).
pub const RO_COLD_VISCOSITY_FACTOR_4C: f64 = 1.564;
/// Standard AWWA C151 commercial pipe sizes (inches).
pub const AWWA_PIPE_IN: [f64; 10] = [12.0, 14.0, 16.0, 18.0, 20.0, 24.0, 30.0, 36.0, 42.0, 48.0];

/// State PFA Emerging Contaminants (EC) grant cap per community ($M, `data/governance.toml`).
pub const MN_EC_GRANT_CAP_M: f64 = 5.0;

/// Verified non-settlement municipal anchors (`data/cities/*.toml` & `data/fixes.toml`).
#[derive(Debug, Clone, Copy)]
pub struct NonSettlementCase {
    pub id: &'static str,
    pub label: &'static str,
    pub population: u64,
    pub avg_demand_mgd: f64,
    pub peak_capacity_mgd: f64,
    /// Raw source water sum-of-4-PFAS (ppt, 2025/2024 CCR).
    pub raw_sum4_pfas_ppt: f64,
    /// Raw source water combined radium (pCi/L).
    pub raw_radium_pci_l: f64,
    /// Raw source water gross alpha (pCi/L).
    pub raw_gross_alpha_pci_l: f64,
    /// Raw source water TDS (mg/L, typical Twin Cities Jordan/Prairie du Chien aquifer).
    pub raw_tds_mg_l: f64,
    /// Raw source water silica SiO2 (mg/L, governs RO scaling ceiling).
    pub raw_silica_mg_l: f64,
    /// Verified standalone capital anchor low ($M, `data/fixes.toml`).
    pub standalone_capex_low_m: f64,
    /// Verified standalone capital anchor high ($M, `data/fixes.toml`).
    pub standalone_capex_high_m: f64,
    /// Inter-city or collector pipe length (miles; 0.0 for single-city centralized plant).
    pub interconnect_miles: f64,
    /// Number of separate cities pooling into this plant (for $5M EC cap / joint-powers grant math).
    pub participating_cities: u32,
}

pub const CASES: [NonSettlementCase; 4] = [
    NonSettlementCase {
        id: "apple_valley_standalone",
        label: "Apple Valley Standalone Hybrid RO/GAC",
        population: 55_248,
        avg_demand_mgd: 7.2,
        peak_capacity_mgd: 22.0, // Verified 20-24 MGD planned plant (`data/fixes.toml`)
        raw_sum4_pfas_ppt: 7.03,
        raw_radium_pci_l: 4.6,
        raw_gross_alpha_pci_l: 12.0,
        raw_tds_mg_l: 420.0,
        raw_silica_mg_l: 22.0,
        standalone_capex_low_m: 100.0,
        standalone_capex_high_m: 106.0,
        interconnect_miles: 0.0,
        participating_cities: 1,
    },
    NonSettlementCase {
        id: "av_burnsville_joint_powers",
        label: "Apple Valley + Burnsville Joint-Powers Plant",
        population: 55_248 + 65_244, // 120,492 people
        avg_demand_mgd: 7.2 + 8.3,   // 15.5 MGD avg
        peak_capacity_mgd: 40.0,     // 22 + 18 MGD consolidated peak
        raw_sum4_pfas_ppt: 4.85,     // Flow-weighted AV (7.03) + BV (2.65)
        raw_radium_pci_l: 3.45,      // Flow-weighted AV (4.6) + BV (2.3)
        raw_gross_alpha_pci_l: 9.35, // Flow-weighted AV (12.0) + BV (6.7)
        raw_tds_mg_l: 450.0,
        raw_silica_mg_l: 21.0,
        // Published bids only: AV ($100-$106M) + BV-Savage rehab ($8.55M); Burnsville has no
        // published standalone PFAS/RO bid yet, so joint-powers is evaluated on $/person scale.
        standalone_capex_low_m: 108.55,
        standalone_capex_high_m: 114.55,
        interconnect_miles: 3.5, // Shared trunk linking adjacent Apple Valley & Burnsville systems
        participating_cities: 2,
    },
    NonSettlementCase {
        id: "stillwater_consolidated",
        label: "Stillwater Consolidated 1-Plant vs. 3 Plants",
        population: 20_600,
        avg_demand_mgd: 2.5,
        peak_capacity_mgd: 7.0,
        raw_sum4_pfas_ppt: 24.27, // 4 PFOA + 11 PFOS + 7.77 PFHxS + 1.5 PFNA
        raw_radium_pci_l: 0.0,    // Non-detect in 2025 CCR -> pure GAC/IX, zero RO needed!
        raw_gross_alpha_pci_l: 0.0,
        raw_tds_mg_l: 340.0,
        raw_silica_mg_l: 18.0,
        standalone_capex_low_m: 40.0, // Verified $40M for up to 3 decentralized plants
        standalone_capex_high_m: 40.0,
        interconnect_miles: 4.0, // Collector raw-water main tying decentralized wells to 1 central plant
        participating_cities: 1,
    },
    NonSettlementCase {
        id: "brooklyn_park_hybrid",
        label: "Brooklyn Park Hybrid RO/GAC (PFAS + Alpha)",
        population: 83_543,
        avg_demand_mgd: 10.5,
        peak_capacity_mgd: 28.0,
        raw_sum4_pfas_ppt: 23.47, // 8.3 PFOA + 8.4 PFOS + 5.25 PFHxS + 1.52 PFNA
        raw_radium_pci_l: 1.4,
        raw_gross_alpha_pci_l: 13.0,
        raw_tds_mg_l: 410.0,
        raw_silica_mg_l: 21.0,
        standalone_capex_low_m: 50.0, // Verified $50M-$80M centralized PFAS upgrade
        standalone_capex_high_m: 80.0,
        interconnect_miles: 0.0,
        participating_cities: 1,
    },
];

/// Process & economic parameters for hybrid RO/GAC + brine disposal modeling.
#[derive(Debug, Clone)]
pub struct ProcessParams {
    /// RO rejection efficiencies (realistic thin-film composite brackish-water membranes).
    pub ro_pfas_rejection: f64,
    pub ro_radium_rejection: f64,
    pub ro_alpha_rejection: f64,
    pub ro_tds_rejection: f64,
    /// GAC/IX bypass stream PFAS removal efficiency (95% average over media cycle).
    pub gac_pfas_removal: f64,
    /// Nominal RO transmembrane feed pressure at 20C (psi) at 80% recovery.
    pub ro_base_feed_psi_20c: f64,
    /// Wire-to-water efficiency of high-pressure RO feed pumps (with ERD recovery).
    pub ro_pump_eff: f64,
    /// Electricity tariff ($/kWh).
    pub electricity_usd_per_kwh: f64,
    /// MCES / municipal sanitary sewer brine disposal + pretreatment surcharge ($/1,000 gal concentrate).
    pub brine_disposal_usd_per_kgal: f64,
    /// RO membrane replacement + antiscalant + CIP chemical O&M ($/1,000 gal RO permeate).
    pub ro_om_usd_per_kgal: f64,
    /// GAC/IX media changeout + O&M ($/1,000 gal bypass treated).
    pub gac_om_usd_per_kgal: f64,
    /// Chemical-engineering plant capital scale exponent (`Capex ~ (Q / Q_ref)^alpha`, typical 0.72).
    pub scale_exponent: f64,
    /// Reference 20 MGD 100% RO plant capital ($M, calibrated to Apple Valley's real $100-$106M 22 MGD plant!).
    pub ro_ref_20mgd_capex_m: f64,
    /// Reference 20 MGD 100% GAC/IX plant capital ($M, calibrated to MN municipal GAC bids ~$2.4M/MGD at 20 MGD).
    pub gac_ref_20mgd_capex_m: f64,
    /// Locked MN frost burial depth for interconnect/collector mains (ft, >= 7.5 ft).
    pub frost_burial_depth_ft: f64,
    /// Locked remineralization / corrosion-control capex ($M, prevents aggressive RO permeate from leaching lead/copper!).
    pub remineralization_capex_m: f64,
    pub horizon_years: u32,
    pub real_discount_rate: f64,
}

impl Default for ProcessParams {
    fn default() -> Self {
        Self {
            ro_pfas_rejection: 0.985,
            ro_radium_rejection: 0.96,
            ro_alpha_rejection: 0.96,
            ro_tds_rejection: 0.96,
            gac_pfas_removal: 0.95,
            ro_base_feed_psi_20c: 135.0,
            ro_pump_eff: 0.76,
            electricity_usd_per_kwh: 0.11,
            brine_disposal_usd_per_kgal: 6.50, // High-strength industrial MCES sewer + radium/PFAS fee
            ro_om_usd_per_kgal: 0.85,
            gac_om_usd_per_kgal: 0.55,
            scale_exponent: 0.72,
            // Calibrated to Apple Valley's real $100M-$106M 22 MGD 100% RO plant (incl. brine & remin):
            ro_ref_20mgd_capex_m: 81.5,
            gac_ref_20mgd_capex_m: 44.0,
            frost_burial_depth_ft: 8.0,
            remineralization_capex_m: 3.5,
            horizon_years: 20,
            real_discount_rate: 0.035,
        }
    }
}

impl ProcessParams {
    #[must_use]
    pub fn pv_factor(&self) -> f64 {
        let n = f64::from(self.horizon_years);
        if self.real_discount_rate <= 0.0 {
            n
        } else {
            (1.0 - (1.0 + self.real_discount_rate).powf(-n)) / self.real_discount_rate
        }
    }
}

/// Co-design variables optimized by CortenForge `0.10.0` for a hybrid plant.
#[derive(Debug, Clone, Copy)]
pub struct PlantDesign {
    /// Share of finished water produced via Reverse Osmosis (`0.0..=1.0`);
    /// remainder `(1.0 - ro_split)` is treated via lower-pressure GAC/IX bypass.
    pub ro_split: f64,
    /// RO membrane recovery ratio `Q_permeate / Q_feed` (`0.65..=0.92`).
    /// Higher recovery cuts brine volume & raw well pumping, but spikes concentrate
    /// radium (`pCi/L`) and silica scaling (`mg/L`) by `CF = 1 / (1 - R)`!
    pub ro_recovery: f64,
    /// Inter-city or collector pipe diameter (in, snapped to AWWA C151; ignored when `interconnect_miles == 0`).
    pub pipe_diameter_in: f64,
}

impl PlantDesign {
    #[must_use]
    pub fn to_vec(self) -> Vec<f64> {
        vec![self.ro_split, self.ro_recovery, self.pipe_diameter_in]
    }

    #[must_use]
    pub fn from_slice(x: &[f64]) -> Option<Self> {
        if x.len() != 3 || x.iter().any(|v| !v.is_finite()) {
            return None;
        }
        Some(Self {
            ro_split: x[0],
            ro_recovery: x[1],
            pipe_diameter_in: x[2],
        })
    }
}

/// Complete physical, water-quality, brine, and 20-year lifecycle NPV evaluation.
#[derive(Debug, Clone, Copy)]
pub struct ProcessResult {
    /// Finished drinking water sum-of-4-PFAS (ppt).
    pub finished_sum4_pfas_ppt: f64,
    /// Finished drinking water combined radium (pCi/L).
    pub finished_radium_pci_l: f64,
    /// Finished drinking water gross alpha (pCi/L).
    pub finished_gross_alpha_pci_l: f64,
    /// Finished drinking water TDS (mg/L — must stay >= 60 mg/L for corrosion stability!).
    pub finished_tds_mg_l: f64,
    /// RO concentration factor `CF = 1 / (1 - R)`.
    pub concentration_factor: f64,
    /// Concentrate (brine) flow rate on average day (MGD).
    pub avg_brine_mgd: f64,
    /// Concentrate (brine) combined radium (pCi/L — subject to MCES/MPCA sewer cap!).
    pub brine_radium_pci_l: f64,
    /// Concentrate (brine) silica SiO2 (mg/L — governs irreversible membrane scaling!).
    pub brine_silica_mg_l: f64,
    /// Concentrate (brine) sum-of-4-PFAS (ppt).
    pub brine_pfas_ppt: f64,
    /// RO feed pressure at 20 deg C nominal (psi) and 4 deg C winter holdout (psi).
    pub ro_feed_psi_20c: f64,
    pub ro_feed_psi_4c: f64,
    /// Interconnect/collector pipe peak velocity (ft/s; 0 when no pipe).
    pub pipe_peak_velocity_ft_s: f64,
    /// Total capital expenditure ($M).
    pub total_capex_m: f64,
    /// Per-resident capital expenditure ($/person).
    pub capex_per_person_usd: f64,
    /// Annual pumping + brine + media/membrane O&M ($M/yr).
    pub annual_opex_m: f64,
    /// Annual brine disposal cost alone ($M/yr).
    pub annual_brine_cost_m: f64,
    /// Total 20-year lifecycle NPV ($M).
    pub total_npv_m: f64,
    /// Share of capex covered by MN's $5M/city Emerging Contaminants grant cap (%).
    pub ec_grant_coverage_pct: f64,
}

#[must_use]
pub fn eval_process(
    params: &ProcessParams,
    case: &NonSettlementCase,
    design: PlantDesign,
    raw_hardness_multiplier: f64,
    cold_winter: bool,
) -> ProcessResult {
    let f_ro = design.ro_split.clamp(0.0, 1.0);
    let f_gac = 1.0 - f_ro;
    let rec = design.ro_recovery.clamp(0.50, 0.95);
    let cf = 1.0 / (1.0 - rec);

    // Finished water quality (blend of RO permeate + GAC/IX bypass)
    let ro_pfas = case.raw_sum4_pfas_ppt * (1.0 - params.ro_pfas_rejection);
    let gac_pfas = case.raw_sum4_pfas_ppt * (1.0 - params.gac_pfas_removal);
    let finished_sum4_pfas_ppt = f_ro * ro_pfas + f_gac * gac_pfas;

    // GAC/IX does not remove cation radium or gross alpha! Only RO removes them.
    let finished_radium_pci_l =
        case.raw_radium_pci_l * (f_ro * (1.0 - params.ro_radium_rejection) + f_gac);
    let finished_gross_alpha_pci_l =
        case.raw_gross_alpha_pci_l * (f_ro * (1.0 - params.ro_alpha_rejection) + f_gac);
    // Calcite / lime remineralization adds ~50 mg/L alkalinity/calcium to RO permeate for corrosion stability
    let finished_tds_mg_l = case.raw_tds_mg_l * raw_hardness_multiplier
        * (f_ro * (1.0 - params.ro_tds_rejection) + f_gac)
        + f_ro * 50.0;

    // Brine mass balance (zero brine if f_ro == 0)
    let avg_ro_perm_mgd = case.avg_demand_mgd * f_ro;
    let avg_ro_feed_mgd = if f_ro > 1e-6 { avg_ro_perm_mgd / rec } else { 0.0 };
    let avg_brine_mgd = (avg_ro_feed_mgd - avg_ro_perm_mgd).max(0.0);

    let brine_radium_pci_l = if f_ro > 1e-4 {
        case.raw_radium_pci_l * raw_hardness_multiplier * (1.0 - rec * (1.0 - params.ro_radium_rejection)) / (1.0 - rec)
    } else {
        0.0
    };
    let brine_silica_mg_l = if f_ro > 1e-4 {
        case.raw_silica_mg_l * raw_hardness_multiplier * cf
    } else {
        0.0
    };
    let brine_pfas_ppt = if f_ro > 1e-4 {
        case.raw_sum4_pfas_ppt * cf
    } else {
        0.0
    };

    // RO feed pressure: base net driving pressure scales with osmotic pressure (TDS * CF)
    // and cold groundwater viscosity at 4 deg C!
    let osmotic_factor = 0.70 + 0.30 * (cf / 5.0) * raw_hardness_multiplier;
    let ro_feed_psi_20c = if f_ro > 1e-4 {
        params.ro_base_feed_psi_20c * osmotic_factor
    } else {
        0.0
    };
    let ro_feed_psi_4c = ro_feed_psi_20c * RO_COLD_VISCOSITY_FACTOR_4C;
    let active_ro_psi = if cold_winter {
        ro_feed_psi_4c
    } else {
        ro_feed_psi_20c
    };

    // Capital expenditure with chemical-engineering scale exponent (Q^0.72)
    let peak_ro_mgd = case.peak_capacity_mgd * f_ro;
    let peak_gac_mgd = case.peak_capacity_mgd * f_gac;
    let ro_capex_m = if peak_ro_mgd > 0.05 {
        // High recovery (>82%) requires a 2nd/3rd-stage concentrate array (+12% membrane train cost)
        let stage_mult = 1.0 + 0.8 * (rec - 0.80).max(0.0);
        params.ro_ref_20mgd_capex_m * (peak_ro_mgd / 20.0).powf(params.scale_exponent) * stage_mult
    } else {
        0.0
    };
    let gac_capex_m = if peak_gac_mgd > 0.05 {
        params.gac_ref_20mgd_capex_m * (peak_gac_mgd / 20.0).powf(params.scale_exponent)
    } else {
        0.0
    };
    // Brine equalization & sewer discharge metering tank scales with peak brine MGD
    let peak_brine_mgd = if f_ro > 1e-4 {
        peak_ro_mgd * (1.0 - rec) / rec
    } else {
        0.0
    };
    let brine_infra_m = if peak_brine_mgd > 0.01 {
        2.5 + 1.8 * peak_brine_mgd
    } else {
        0.0
    };
    let remin_m = if f_ro > 0.05 {
        params.remineralization_capex_m * (case.peak_capacity_mgd / 22.0).powf(0.6)
    } else {
        0.0
    };

    // Inter-city or collector main capex (MN 8 ft frost depth + 25% contingency)
    let mut pipe_capex_m = 0.0;
    let mut pipe_peak_velocity_ft_s = 0.0;
    if case.interconnect_miles > 0.0 {
        let len_ft = case.interconnect_miles * 5_280.0;
        let depth_mult = 1.0 + 0.04 * (params.frost_burial_depth_ft - 6.0).max(0.0);
        let unit_ft = (85.0 + 11.0 * design.pipe_diameter_in + 0.30 * design.pipe_diameter_in.powi(2))
            * depth_mult;
        pipe_capex_m = (len_ft * unit_ft / 1_000_000.0) * 1.25 + 2.2; // incl. meter/booster tie-in
        let d_ft = design.pipe_diameter_in / 12.0;
        let area = 0.25 * PI * d_ft * d_ft;
        // Transfer flow is ~half of consolidated peak (or full Stillwater 7 MGD collector flow)
        let xfer_mgd = if case.participating_cities > 1 {
            case.peak_capacity_mgd * 0.45
        } else {
            case.peak_capacity_mgd
        };
        pipe_peak_velocity_ft_s = (xfer_mgd * MGD_TO_CFS) / area;
    }

    let total_capex_m = ro_capex_m + gac_capex_m + brine_infra_m + remin_m + pipe_capex_m;
    let capex_per_person_usd = (total_capex_m * 1_000_000.0 / case.population as f64).round();

    // Annual energy (RO high-pressure feed pumps at MN avg groundwater temp ~10C -> 1.30x 20C pressure
    // + low-pressure GAC vessel head ~25 psi)
    let annual_ro_feed_gpm = avg_ro_feed_mgd * MGD_TO_GPM;
    let avg_annual_ro_psi = active_ro_psi * if cold_winter { 1.0 } else { 1.25 };
    let ro_kw = (annual_ro_feed_gpm * (avg_annual_ro_psi * FT_PER_PSI) / 3_960.0) * 0.745_7
        / params.ro_pump_eff;
    let gac_kw = (case.avg_demand_mgd * f_gac * MGD_TO_GPM * (25.0 * FT_PER_PSI) / 3_960.0) * 0.745_7
        / 0.74;
    let annual_energy_m = (ro_kw + gac_kw) * 8_760.0 * params.electricity_usd_per_kwh / 1_000_000.0;

    let annual_ro_kgal = avg_ro_perm_mgd * 365.0 * 1_000.0;
    let annual_gac_kgal = case.avg_demand_mgd * f_gac * 365.0 * 1_000.0;
    let annual_brine_kgal = avg_brine_mgd * 365.0 * 1_000.0;

    let annual_brine_cost_m = annual_brine_kgal * params.brine_disposal_usd_per_kgal / 1_000_000.0;
    let annual_media_m = (annual_ro_kgal * params.ro_om_usd_per_kgal
        + annual_gac_kgal * params.gac_om_usd_per_kgal)
        / 1_000_000.0;
    let annual_opex_m = annual_energy_m + annual_brine_cost_m + annual_media_m;
    let total_npv_m = total_capex_m + annual_opex_m * params.pv_factor();

    let max_ec_grant_m = f64::from(case.participating_cities) * MN_EC_GRANT_CAP_M;
    let ec_grant_coverage_pct = if total_capex_m > 0.0 {
        ((max_ec_grant_m / total_capex_m) * 100.0).min(100.0)
    } else {
        0.0
    };

    ProcessResult {
        finished_sum4_pfas_ppt,
        finished_radium_pci_l,
        finished_gross_alpha_pci_l,
        finished_tds_mg_l,
        concentration_factor: cf,
        avg_brine_mgd,
        brine_radium_pci_l,
        brine_silica_mg_l,
        brine_pfas_ppt,
        ro_feed_psi_20c,
        ro_feed_psi_4c,
        pipe_peak_velocity_ft_s,
        total_capex_m,
        capex_per_person_usd,
        annual_opex_m,
        annual_brine_cost_m,
        total_npv_m,
        ec_grant_coverage_pct,
    }
}
