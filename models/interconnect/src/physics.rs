//! Transparent hydraulic, water-quality, and 20-year lifecycle NPV physics
//! for the South St. Paul <-> SPRWS wholesale interconnection model.
//!
//! Verified municipal data (from `data/cities/south_st_paul.toml`,
//! `data/cities/st_paul.toml`, `data/fixes.toml`, and `data/regional.toml`)
//! are kept explicitly distinct from engineering assumptions.

use std::f64::consts::PI;

/// 1 MGD in cubic feet per second (`1_000_000 gal / 86_400 s / 7.48051948 gal/ft^3`).
pub const MGD_TO_CFS: f64 = 1.547_228_6;
/// 1 MGD in gallons per minute (`1_000_000 / 1_440`).
pub const MGD_TO_GPM: f64 = 694.444_444_4;
/// 1 cfs in gallons per minute.
pub const CFS_TO_GPM: f64 = 448.831_168_8;
/// Feet of water column per psi at 60 deg F.
pub const FT_PER_PSI: f64 = 2.306_7;
/// Standard gravity (ft/s^2).
pub const GRAVITY_FT_S2: f64 = 32.174;
/// Kinematic viscosity of water at 20 deg C / 68 deg F (ft^2/s).
pub const NU_WATER_20C_FT2_S: f64 = 1.08e-5;
/// Kinematic viscosity of water at 4 deg C / 39 deg F (Minnesota winter, ft^2/s).
pub const NU_WATER_4C_FT2_S: f64 = 1.69e-5;

/// Standard AWWA C151 commercial ductile-iron nominal pipe diameters (inches).
pub const AWWA_C151_DIAMETERS_IN: [f64; 10] = [
    8.0, 10.0, 12.0, 14.0, 16.0, 18.0, 20.0, 24.0, 30.0, 36.0,
];

/// Return the bracketing commercial AWWA C151 diameters `(floor, ceil)` around a
/// continuous diameter `d_in` (deduplicated if exact or at an endpoint).
#[must_use]
pub fn bracketing_awwa_c151(d_in: f64) -> Vec<f64> {
    let mut candidates = Vec::with_capacity(2);
    let mut lower = AWWA_C151_DIAMETERS_IN[0];
    let mut upper = AWWA_C151_DIAMETERS_IN[AWWA_C151_DIAMETERS_IN.len() - 1];
    for &std_d in &AWWA_C151_DIAMETERS_IN {
        if std_d <= d_in {
            lower = std_d;
        }
        if std_d >= d_in {
            upper = std_d;
            break;
        }
    }
    candidates.push(lower);
    if (upper - lower).abs() > 1e-9 {
        candidates.push(upper);
    }
    candidates
}

/// Continuous physical co-design variables optimized by CortenForge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DesignVars {
    /// Transmission main inside diameter (inches).
    pub diameter_in: f64,
    /// Rated booster station design head at peak-day flow (feet of water).
    pub booster_head_ft: f64,
    /// Fraction of South St. Paul's average-day water supplied by SPRWS (`0.0..=1.0`).
    /// The remainder `(1.0 - sprws_share)` continues to be pumped from South St. Paul's
    /// existing groundwater wells without constructing a new standalone PFAS plant.
    pub sprws_share: f64,
}

impl DesignVars {
    /// Convert to CortenForge parameter slice order: `[diameter_in, booster_head_ft, sprws_share]`.
    #[must_use]
    pub fn to_vec(self) -> Vec<f64> {
        vec![self.diameter_in, self.booster_head_ft, self.sprws_share]
    }

    /// Parse from CortenForge parameter slice.
    #[must_use]
    pub fn from_slice(params: &[f64]) -> Option<Self> {
        if params.len() != 3 || params.iter().any(|v| !v.is_finite()) {
            return None;
        }
        Some(Self {
            diameter_in: params[0],
            booster_head_ft: params[1],
            sprws_share: params[2],
        })
    }
}

/// Site parameters combining verified Minnesota municipal anchors and explicit
/// engineering assumptions for the South St. Paul <-> SPRWS corridor.
#[derive(Debug, Clone)]
pub struct SiteParams {
    // --- Verified municipal anchors (2025/2026 primary sources) ---
    /// South St. Paul population (2025 CCR, PWSID MN1190020).
    pub population: u32,
    /// South St. Paul raw/current groundwater PFOA (ppt, 2025 CCR highest avg).
    pub well_pfoa_ppt: f64,
    /// South St. Paul raw/current groundwater sum-of-4-PFAS (PFOA 5.7 + PFOS 3.4 + PFHxS 5.1, ppt).
    pub well_sum4_pfas_ppt: f64,
    /// South St. Paul raw groundwater gross alpha (pCi/L, 2025 CCR).
    pub well_gross_alpha_pci_l: f64,
    /// South St. Paul combined radium (pCi/L, 2025 CCR).
    pub well_radium_pci_l: f64,
    /// SPRWS finished water PFOA (ppt, 2025 CCR: non-detect).
    pub sprws_pfoa_ppt: f64,
    /// SPRWS finished water sum-of-4-PFAS (ppt, 2025 CCR: non-detect for PFOA/PFOS/PFHxS/PFNA).
    pub sprws_sum4_pfas_ppt: f64,
    /// SPRWS finished water gross alpha (pCi/L, 2025 CCR: non-detect).
    pub sprws_gross_alpha_pci_l: f64,
    /// SPRWS finished water combined radium (pCi/L, 2025 CCR: non-detect).
    pub sprws_radium_pci_l: f64,
    /// Verified South St. Paul incremental standalone PFAS plant estimate ($M, Feb 2026 study).
    pub standalone_pfas_capex_m: f64,
    /// Verified South St. Paul Well #3 radium plant PFA loan ($M, Oct 2023 binding commitment).
    pub standalone_well3_capex_m: f64,

    // --- Explicit engineering assumptions (not publicly posted in summary docs) ---
    /// Average-day municipal demand (MGD). ~116 gpcd total across 20,664 residents + commercial.
    pub avg_demand_mgd: f64,
    /// Peak-day municipal demand (MGD). ~2.08x average day.
    pub peak_demand_mgd: f64,
    /// Fire flow demand added on peak day (gpm). Commercial/industrial small-city standard.
    pub fire_flow_gpm: f64,
    /// Border-crossing transmission main length from West St. Paul / St. Paul tie-in (ft).
    pub corridor_length_ft: f64,
    /// Net static elevation lift from SPRWS tie-in to South St. Paul upper zone HGL (ft).
    pub static_lift_ft: f64,
    /// Nominal SPRWS supply residual pressure at border master meter (psi).
    pub sprws_supply_psi: f64,
    /// Target residual delivery pressure at South St. Paul tie-in under normal operation (psi).
    pub target_delivery_psi: f64,
    /// Sum of minor loss coefficients (meter vault, check/isolation valves, bends, manifold).
    pub minor_loss_k: f64,
    /// New cement-mortar-lined ductile iron Hazen-Williams C factor.
    pub hw_c_new: f64,
    /// Aged Year-20 Hazen-Williams C factor (holdout & design-margin roughness).
    pub hw_c_aged: f64,
    /// New lined ductile iron absolute roughness (ft).
    pub dw_roughness_new_ft: f64,
    /// Aged Year-20 absolute roughness (ft).
    pub dw_roughness_aged_ft: f64,
    /// Wire-to-water combined pumping efficiency (pump 0.80 * motor 0.94 * VFD 0.96).
    pub wire_to_water_eff: f64,
    /// Electricity tariff ($/kWh, Minnesota industrial utility benchmark).
    pub electricity_usd_per_kwh: f64,
    /// SPRWS wholesale water commodity tariff ($/1,000 gal).
    /// Note: SPRWS 2025/2026 retail/suburban metered rate is ~$6.62-$6.83/1,000 gal;
    /// bulk master-meter wholesale rates depend on negotiation and are swept explicitly.
    pub wholesale_usd_per_kgal: f64,
    /// Existing groundwater well pumping + Well #3 treatment O&M ($/1,000 gal).
    pub existing_well_om_usd_per_kgal: f64,
    /// Incremental standalone PFAS GAC media + O&M on top of existing well O&M ($/1,000 gal).
    pub standalone_pfas_om_usd_per_kgal: f64,
    /// Analysis horizon (years).
    pub horizon_years: u32,
    /// Real discount rate (e.g. 0.035 = 3.5%/yr).
    pub real_discount_rate: f64,
    /// Engineering, permitting, and construction contingency factor (0.25 = 25%).
    pub contingency_fraction: f64,
    /// Locked Minnesota frost-depth cover (ft, non-optimizable floor >= 7.5 ft).
    pub frost_burial_depth_ft: f64,
    /// Locked N+1 booster pump redundancy enabled (non-optimizable integrity flag).
    pub n_plus_one_redundancy: bool,
    /// Locked upfront corrosion-control & chloramine-transition allowance ($).
    /// Protects South St. Paul's 473 remaining lead service lines during source transition.
    pub corrosion_control_capex_usd: f64,
    /// Locked annual corrosion-control & water-quality monitoring O&M ($/yr).
    pub corrosion_control_om_usd_yr: f64,
}

impl Default for SiteParams {
    fn default() -> Self {
        Self::south_st_paul(2.50)
    }
}

impl SiteParams {
    /// South St. Paul <-> SPRWS baseline with a configurable wholesale rate (`$/1,000 gal`).
    #[must_use]
    pub fn south_st_paul(wholesale_usd_per_kgal: f64) -> Self {
        Self {
            // Verified anchors
            population: 20_664,
            well_pfoa_ppt: 5.7,
            well_sum4_pfas_ppt: 5.7 + 3.4 + 5.1, // PFOA + PFOS + PFHxS = 14.2 ppt
            well_gross_alpha_pci_l: 21.0,
            well_radium_pci_l: 3.9,
            sprws_pfoa_ppt: 0.0,
            sprws_sum4_pfas_ppt: 0.0,
            sprws_gross_alpha_pci_l: 0.0,
            sprws_radium_pci_l: 0.0,
            standalone_pfas_capex_m: 6.60,
            standalone_well3_capex_m: 9.99,

            // Explicit engineering assumptions
            avg_demand_mgd: 2.4,
            peak_demand_mgd: 5.0,
            fire_flow_gpm: 2_500.0,
            corridor_length_ft: 10_560.0, // 2.0 miles border tie-in
            static_lift_ft: 35.0,
            sprws_supply_psi: 55.0,
            target_delivery_psi: 52.0,
            minor_loss_k: 12.0,
            hw_c_new: 130.0,
            hw_c_aged: 100.0,
            dw_roughness_new_ft: 0.000_85,
            dw_roughness_aged_ft: 0.003_0,
            wire_to_water_eff: 0.72,
            electricity_usd_per_kwh: 0.11,
            wholesale_usd_per_kgal,
            existing_well_om_usd_per_kgal: 0.55,
            standalone_pfas_om_usd_per_kgal: 0.65,
            horizon_years: 20,
            real_discount_rate: 0.035,
            contingency_fraction: 0.25,
            frost_burial_depth_ft: 8.0,
            n_plus_one_redundancy: true,
            corrosion_control_capex_usd: 450_000.0,
            corrosion_control_om_usd_yr: 60_000.0,
        }
    }

    /// Return a clone with a different SPRWS wholesale rate (`$/1,000 gal`).
    #[must_use]
    pub fn with_wholesale_rate(&self, wholesale_usd_per_kgal: f64) -> Self {
        let mut copy = self.clone();
        copy.wholesale_usd_per_kgal = wholesale_usd_per_kgal;
        copy
    }

    /// Present-value annuity factor over `horizon_years` at `real_discount_rate`.
    #[must_use]
    pub fn pv_factor(&self) -> f64 {
        let n = f64::from(self.horizon_years);
        if self.real_discount_rate <= 0.0 {
            n
        } else {
            (1.0 - (1.0 + self.real_discount_rate).powf(-n)) / self.real_discount_rate
        }
    }

    /// Annual municipal water volume in thousands of gallons (`kgal/yr`).
    #[must_use]
    pub fn annual_volume_kgal(&self) -> f64 {
        self.avg_demand_mgd * 365.0 * 1_000.0
    }
}

/// Hydraulic state at a single flow condition.
#[derive(Debug, Clone, Copy)]
pub struct FlowHydraulics {
    /// Flow through transmission main (MGD).
    pub flow_mgd: f64,
    /// Flow velocity (ft/s).
    pub velocity_ft_s: f64,
    /// Hazen-Williams friction head loss (ft).
    pub friction_loss_hw_ft: f64,
    /// Darcy-Weisbach friction head loss (ft) using Swamee-Jain.
    pub friction_loss_dw_ft: f64,
    /// Minor fitting/valve head loss (ft).
    pub minor_loss_ft: f64,
    /// Total head required from booster to hold `target_delivery_psi` (ft).
    pub required_boost_ft: f64,
    /// Maximum head the booster can physically deliver at this flow (ft, with pump-curve droop).
    pub available_boost_ft: f64,
    /// Actual booster lift applied (ft, VFD throttled to `required_boost_ft` up to `available_boost_ft`).
    pub actual_boost_ft: f64,
    /// Delivery residual pressure at South St. Paul tie-in using Hazen-Williams (psi).
    pub delivery_psi_hw: f64,
    /// Delivery residual pressure using Darcy-Weisbach (psi).
    pub delivery_psi_dw: f64,
    /// Electrical wire power drawn by booster station (kW).
    pub wire_power_kw: f64,
    /// Pipe residence time / water age through corridor (hours).
    pub residence_time_hr: f64,
}

/// Evaluate Hazen-Williams friction loss (ft) in US customary units.
#[must_use]
pub fn hazen_williams_head_loss_ft(
    flow_cfs: f64,
    length_ft: f64,
    diameter_ft: f64,
    c_factor: f64,
) -> f64 {
    if flow_cfs <= 0.0 {
        return 0.0;
    }
    4.727_0 * length_ft * flow_cfs.powf(1.852) / (c_factor.powf(1.852) * diameter_ft.powf(4.8704))
}

/// Evaluate Darcy-Weisbach friction loss (ft) via explicit Swamee-Jain friction factor.
#[must_use]
pub fn darcy_weisbach_head_loss_ft(
    flow_cfs: f64,
    length_ft: f64,
    diameter_ft: f64,
    roughness_ft: f64,
    kinematic_viscosity_ft2_s: f64,
) -> f64 {
    if flow_cfs <= 0.0 {
        return 0.0;
    }
    let area = 0.25 * PI * diameter_ft * diameter_ft;
    let vel = flow_cfs / area;
    let re = vel * diameter_ft / kinematic_viscosity_ft2_s;
    let f = if re < 2_300.0 {
        64.0 / re.max(1.0)
    } else {
        let term = (roughness_ft / diameter_ft) / 3.7 + 5.74 / re.powf(0.9);
        0.25 / term.log10().powi(2)
    };
    f * (length_ft / diameter_ft) * (vel * vel) / (2.0 * GRAVITY_FT_S2)
}

/// Evaluate transmission-main & booster hydraulics at a specified flow and operating environment.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn eval_flow_hydraulics(
    site: &SiteParams,
    design: DesignVars,
    flow_mgd: f64,
    hw_c: f64,
    dw_roughness_ft: f64,
    kinematic_viscosity_ft2_s: f64,
    supply_psi: f64,
) -> FlowHydraulics {
    let diameter_ft = design.diameter_in / 12.0;
    let area_ft2 = 0.25 * PI * diameter_ft * diameter_ft;
    let flow_cfs = flow_mgd * MGD_TO_CFS;
    let flow_gpm = flow_mgd * MGD_TO_GPM;
    let velocity_ft_s = if area_ft2 > 0.0 {
        flow_cfs / area_ft2
    } else {
        f64::INFINITY
    };

    let friction_loss_hw_ft =
        hazen_williams_head_loss_ft(flow_cfs, site.corridor_length_ft, diameter_ft, hw_c);
    let friction_loss_dw_ft = darcy_weisbach_head_loss_ft(
        flow_cfs,
        site.corridor_length_ft,
        diameter_ft,
        dw_roughness_ft,
        kinematic_viscosity_ft2_s,
    );
    let minor_loss_ft =
        site.minor_loss_k * velocity_ft_s * velocity_ft_s / (2.0 * GRAVITY_FT_S2);

    // Realistic centrifugal pump head droop above peak-day design flow (e.g., during fire flow):
    // at Q == peak_demand_mgd, available head == booster_head_ft; above peak day, head droops
    // quadratically down to a floor of 70% rated head.
    let overload_ratio = ((flow_mgd / site.peak_demand_mgd) - 1.0).max(0.0);
    let droop_factor = (1.0 - 0.22 * overload_ratio * overload_ratio).clamp(0.70, 1.0);
    let available_boost_ft = (design.booster_head_ft * droop_factor).max(0.0);

    let required_boost_ft = ((site.target_delivery_psi - supply_psi) * FT_PER_PSI
        + site.static_lift_ft
        + friction_loss_hw_ft
        + minor_loss_ft)
        .max(0.0);
    let actual_boost_ft = required_boost_ft.min(available_boost_ft);

    let delivery_psi_hw = supply_psi
        + (actual_boost_ft - site.static_lift_ft - friction_loss_hw_ft - minor_loss_ft)
            / FT_PER_PSI;
    let delivery_psi_dw = supply_psi
        + (actual_boost_ft - site.static_lift_ft - friction_loss_dw_ft - minor_loss_ft)
            / FT_PER_PSI;

    // Wire power: WHP = Q_gpm * H_ft / 3960; kW = WHP * 0.7457 / wire_to_water_eff
    let whp = flow_gpm * actual_boost_ft / 3_960.0;
    let wire_power_kw = whp * 0.745_7 / site.wire_to_water_eff;

    let residence_time_hr = if velocity_ft_s > 1e-9 {
        site.corridor_length_ft / velocity_ft_s / 3_600.0
    } else {
        f64::INFINITY
    };

    FlowHydraulics {
        flow_mgd,
        velocity_ft_s,
        friction_loss_hw_ft,
        friction_loss_dw_ft,
        minor_loss_ft,
        required_boost_ft,
        available_boost_ft,
        actual_boost_ft,
        delivery_psi_hw,
        delivery_psi_dw,
        wire_power_kw,
        residence_time_hr,
    }
}

/// Blended delivered drinking-water quality for South St. Paul.
#[derive(Debug, Clone, Copy)]
pub struct BlendedQuality {
    pub pfoa_ppt: f64,
    pub sum4_pfas_ppt: f64,
    pub gross_alpha_pci_l: f64,
    pub radium_pci_l: f64,
}

/// Mass-balance blended quality between SPRWS finished water (`sprws_share`)
/// and South St. Paul groundwater (`1 - sprws_share`).
#[must_use]
pub fn eval_blended_quality(site: &SiteParams, sprws_share: f64) -> BlendedQuality {
    let f = sprws_share.clamp(0.0, 1.0);
    let w = 1.0 - f;
    BlendedQuality {
        pfoa_ppt: f * site.sprws_pfoa_ppt + w * site.well_pfoa_ppt,
        sum4_pfas_ppt: f * site.sprws_sum4_pfas_ppt + w * site.well_sum4_pfas_ppt,
        gross_alpha_pci_l: f * site.sprws_gross_alpha_pci_l + w * site.well_gross_alpha_pci_l,
        radium_pci_l: f * site.sprws_radium_pci_l + w * site.well_radium_pci_l,
    }
}

/// Complete 20-year lifecycle cost breakdown for an interconnection design.
#[derive(Debug, Clone, Copy)]
pub struct CostBreakdown {
    /// Installed transmission main capex ($, MN frost depth).
    pub pipe_capex_usd: f64,
    /// Booster station + master meter vault capex ($, N+1 firm capacity).
    pub booster_capex_usd: f64,
    /// Locked corrosion-control & blending transition capex ($).
    pub corrosion_capex_usd: f64,
    /// Engineering, permitting, and construction contingency ($).
    pub contingency_usd: f64,
    /// Total upfront capital expenditure ($).
    pub total_capex_usd: f64,
    /// Annual booster pumping electricity cost ($/yr).
    pub annual_energy_usd: f64,
    /// Annual SPRWS wholesale commodity purchase ($/yr).
    pub annual_wholesale_usd: f64,
    /// Annual retained groundwater well pumping & O&M ($/yr).
    pub annual_well_om_usd: f64,
    /// Annual booster & corrosion-control O&M ($/yr).
    pub annual_station_om_usd: f64,
    /// Total annual operating cost ($/yr).
    pub total_annual_opex_usd: f64,
    /// Present value of 20-year operating costs ($).
    pub pv_opex_usd: f64,
    /// Total 20-year lifecycle NPV (capex + PV of opex, $).
    pub total_npv_usd: f64,
    /// Annual booster energy consumption (MWh/yr).
    pub annual_energy_mwh: f64,
}

/// Standalone South St. Paul treatment NPV baselines for honest comparison.
#[derive(Debug, Clone, Copy)]
pub struct StandaloneBaseline {
    /// Incremental 20-yr NPV: assumes $9.99M Well #3 radium plant is sunk,
    /// adds $6.6M standalone PFAS plant + 20-yr well & PFAS GAC O&M.
    pub incremental_npv_usd: f64,
    /// All-in greenfield 20-yr NPV: includes both $9.99M Well #3 radium plant
    /// and $6.6M PFAS plant ($16.59M combined capex) + 20-yr O&M.
    pub all_in_npv_usd: f64,
    /// Annual standalone O&M ($/yr).
    pub annual_opex_usd: f64,
}

/// Compute South St. Paul standalone groundwater treatment NPV baselines.
#[must_use]
pub fn eval_standalone_baseline(site: &SiteParams) -> StandaloneBaseline {
    let annual_kgal = site.annual_volume_kgal();
    let annual_opex_usd =
        annual_kgal * (site.existing_well_om_usd_per_kgal + site.standalone_pfas_om_usd_per_kgal);
    let pv_opex = annual_opex_usd * site.pv_factor();
    let pfas_capex = site.standalone_pfas_capex_m * 1_000_000.0;
    let well3_capex = site.standalone_well3_capex_m * 1_000_000.0;
    StandaloneBaseline {
        incremental_npv_usd: pfas_capex + pv_opex,
        all_in_npv_usd: pfas_capex + well3_capex + pv_opex,
        annual_opex_usd,
    }
}

/// Installed buried ductile-iron pipe unit cost ($/ft) at Minnesota frost depth (>= 7.5 ft cover).
#[must_use]
pub fn pipe_unit_cost_usd_per_ft(diameter_in: f64, frost_depth_ft: f64) -> f64 {
    let depth_factor = 1.0 + 0.04 * (frost_depth_ft - 6.0).max(0.0);
    (95.0 + 11.5 * diameter_in + 0.22 * diameter_in * diameter_in) * depth_factor
}

/// Evaluate complete 20-year lifecycle costs for a candidate interconnection design.
#[must_use]
pub fn eval_costs(site: &SiteParams, design: DesignVars) -> CostBreakdown {
    let pipe_capex_usd =
        site.corridor_length_ft * pipe_unit_cost_usd_per_ft(design.diameter_in, site.frost_burial_depth_ft);

    // Size booster station + VFDs + standby generator for installed rated capacity
    // at design fire flow and rated booster head (you pay for the installed pump/motor
    // rating even when VFDs throttle back on day-1 new pipe).
    let fire_total_mgd = site.peak_demand_mgd + site.fire_flow_gpm / MGD_TO_GPM;
    let fire_total_gpm = fire_total_mgd * MGD_TO_GPM;
    let rated_whp = fire_total_gpm * design.booster_head_ft.max(0.0) / 3_960.0;
    let rated_kw = rated_whp * 0.745_7 / site.wire_to_water_eff;
    let redundancy_mult = if site.n_plus_one_redundancy { 1.35 } else { 1.0 };
    let booster_capex_usd = 1_350_000.0 + 4_200.0 * rated_kw * redundancy_mult;

    let corrosion_capex_usd = site.corrosion_control_capex_usd;
    let direct_capex = pipe_capex_usd + booster_capex_usd + corrosion_capex_usd;
    let contingency_usd = direct_capex * site.contingency_fraction;
    let total_capex_usd = direct_capex + contingency_usd;

    // 3-tier annual flow-duration curve (weights sum to 1.0; flow-weighted average == f * Q_avg):
    // 70% base days @ 0.85x, 25% warm days @ 1.25x, 5% peak summer days @ 1.85x.
    // Check mean: 0.70*0.85 + 0.25*1.25 + 0.05*1.85 = 0.595 + 0.3125 + 0.0925 = 1.000!
    let base_flow_mgd = design.sprws_share * site.avg_demand_mgd;
    let tiers = [
        (0.70, 0.85 * base_flow_mgd),
        (0.25, 1.25 * base_flow_mgd),
        (0.05, 1.85 * base_flow_mgd),
    ];
    let mut annual_kwh = 0.0;
    for (fraction_of_year, tier_mgd) in tiers {
        let hyd = eval_flow_hydraulics(
            site,
            design,
            tier_mgd,
            site.hw_c_new,
            site.dw_roughness_new_ft,
            NU_WATER_20C_FT2_S,
            site.sprws_supply_psi,
        );
        annual_kwh += hyd.wire_power_kw * (8_760.0 * fraction_of_year);
    }
    let annual_energy_mwh = annual_kwh / 1_000.0;
    let annual_energy_usd = annual_kwh * site.electricity_usd_per_kwh;

    let annual_kgal = site.annual_volume_kgal();
    let annual_wholesale_usd = annual_kgal * design.sprws_share * site.wholesale_usd_per_kgal;
    let annual_well_om_usd =
        annual_kgal * (1.0 - design.sprws_share) * site.existing_well_om_usd_per_kgal;
    // Routine mechanical/electrical O&M (2% of booster capex) + locked corrosion-control O&M.
    let annual_station_om_usd = 0.02 * booster_capex_usd + site.corrosion_control_om_usd_yr;

    let total_annual_opex_usd =
        annual_energy_usd + annual_wholesale_usd + annual_well_om_usd + annual_station_om_usd;
    let pv_opex_usd = total_annual_opex_usd * site.pv_factor();
    let total_npv_usd = total_capex_usd + pv_opex_usd;

    CostBreakdown {
        pipe_capex_usd,
        booster_capex_usd,
        corrosion_capex_usd,
        contingency_usd,
        total_capex_usd,
        annual_energy_usd,
        annual_wholesale_usd,
        annual_well_om_usd,
        annual_station_om_usd,
        total_annual_opex_usd,
        pv_opex_usd,
        total_npv_usd,
        annual_energy_mwh,
    }
}
