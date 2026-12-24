//! Coupled Prairie du Chien-Jordan aquifer drawdown, White Bear Lake level,
//! branching SPRWS Vadnais/McCarrons trunk hydraulics, and GWMA cost-sharing physics
//! for the Northeast Metro corridor.
//!
//! Primary anchors come verbatim from:
//! - Metropolitan Council / SEH (Dec 2014), *Feasibility Assessment of Approaches
//!   to Water Sustainability in the Northeast Metro* (Minn. Pub. 15-0029):
//!   Core 5 non-NSP communities (Vadnais Heights, Shoreview, White Bear Lake,
//!   White Bear Township, Mahtomedi) = 11.0 MGD avg / 32.0 MGD peak; >20 ft aquifer
//!   head recovery upon full conversion; 31 BG/yr remaining North & East Metro GWMA
//!   groundwater withdrawals; Alt 1B ($155.4M 2014$), Alt 2B ($226.6M), Alt 2D ($163.9M).
//! - DNR / Ramsey County District Court White Bear Lake elevations:
//!   922.0 ft DNR ecological protective elevation; 923.5 ft court irrigation-ban trigger.
//! - `data/cities/white_bear_lake.toml` (pop 24,339), `data/cities/lino_lakes.toml`
//!   (pop 18,608, 293-479 ppb manganese), `data/fixes.toml` (Lino Lakes $32.5M-$34.0M
//!   8.6 MGD manganese plant), and `data/regional.toml` (SPRWS McCarrons 44 MGD avg /
//!   14 MGD firm peak / 42 MGD max peak headroom).

use std::f64::consts::PI;

pub const MGD_TO_CFS: f64 = 1.547_228_6;
pub const MGD_TO_GPM: f64 = 694.444_444_4;
pub const FT_PER_PSI: f64 = 2.306_7;
pub const GRAVITY_FT_S2: f64 = 32.174;
pub const NU_WATER_20C_FT2_S: f64 = 1.08e-5;
pub const NU_WATER_4C_FT2_S: f64 = 1.69e-5;

/// Commercial AWWA C151 / C200 transmission pipe nominal diameters (inches).
pub const AWWA_PIPE_IN: [f64; 12] = [
    12.0, 14.0, 16.0, 18.0, 20.0, 24.0, 30.0, 36.0, 42.0, 48.0, 54.0, 60.0,
];

#[must_use]
pub fn bracketing_awwa(d_in: f64) -> Vec<f64> {
    let mut out = Vec::with_capacity(2);
    let mut lo = AWWA_PIPE_IN[0];
    let mut hi = AWWA_PIPE_IN[AWWA_PIPE_IN.len() - 1];
    for &std_d in &AWWA_PIPE_IN {
        if std_d <= d_in {
            lo = std_d;
        }
        if std_d >= d_in {
            hi = std_d;
            break;
        }
    }
    out.push(lo);
    if (hi - lo).abs() > 1e-9 {
        out.push(hi);
    }
    out
}

/// Verified White Bear Lake regulatory elevation thresholds (ft MSL, NAVD88/NGVD29 basis).
pub const WBL_DNR_PROTECTIVE_ELEV_FT: f64 = 922.0;
pub const WBL_COURT_TRIGGER_ELEV_FT: f64 = 923.5;
/// Unmitigated baseline White Bear Lake elevation in a normal-precipitation year
/// under continued heavy Prairie du Chien-Jordan pumping (ft MSL).
pub const WBL_UNMITIGATED_NORMAL_ELEV_FT: f64 = 922.3;
/// Unseen multi-year drought holdout drop (2012-2013 historic drought analog: -2.4 ft).
pub const WBL_DROUGHT_SHOCK_FT: f64 = 2.4;

/// SPRWS McCarrons verified capacity headroom (`data/regional.toml`).
pub const MCCARRONS_AVG_HEADROOM_MGD: f64 = 44.0;
pub const MCCARRONS_FIRM_PEAK_HEADROOM_MGD: f64 = 14.0;
pub const MCCARRONS_MAX_PEAK_HEADROOM_MGD: f64 = 42.0;

/// Verified North & East Metro GWMA remaining groundwater use (billion gal/yr, Met Council 15-0029 p. 68).
pub const GWMA_REMAINING_GROUNDWATER_BG_YR: f64 = 31.0;

/// Node specification along the Northeast Metro branching tree.
#[derive(Debug, Clone, Copy)]
pub struct NeMetroNode {
    pub id: &'static str,
    pub name: &'static str,
    pub population: u64,
    /// Average-day demand (MGD). Core 4 nodes sum to exact 11.0 MGD (Met Council 15-0029 p. 69).
    pub avg_demand_mgd: f64,
    /// Peak-day demand (MGD). Core 4 nodes sum to exact 32.0 MGD; Lino Lakes anchored to 8.6 MGD plant.
    pub peak_demand_mgd: f64,
    /// Weight in White Bear Lake 5-mile Prairie du Chien-Jordan cone of depression (`0.0..=1.0`).
    /// Core 5 communities sit directly on the lake cone (1.0); Lino Lakes sits ~6 miles north (0.45).
    pub wbl_aquifer_weight: f64,
    /// Avoided standalone treatment capex if converted ($M, 2026$ — Lino Lakes verified $32.5-$34M manganese plant).
    pub avoided_standalone_capex_m: f64,
}

/// Northeast Metro corridor nodes (`0..4` = Met Council Phase I core 5 non-NSP cities; `4` = Phase II Lino Lakes).
pub const NE_METRO_NODES: [NeMetroNode; 5] = [
    NeMetroNode {
        id: "vadnais_heights",
        name: "Vadnais Heights",
        population: 13_000,
        avg_demand_mgd: 1.5,
        peak_demand_mgd: 4.3,
        wbl_aquifer_weight: 0.90,
        avoided_standalone_capex_m: 12.0,
    },
    NeMetroNode {
        id: "shoreview",
        name: "Shoreview",
        population: 27_000,
        avg_demand_mgd: 3.1,
        peak_demand_mgd: 9.0,
        wbl_aquifer_weight: 0.85,
        avoided_standalone_capex_m: 22.0,
    },
    NeMetroNode {
        id: "wbl_and_wbt",
        name: "White Bear Lake & Township",
        population: 35_339, // 24,339 WBL (verified 2025 CCR) + ~11,000 WBT
        avg_demand_mgd: 4.9,
        peak_demand_mgd: 14.2,
        wbl_aquifer_weight: 1.00,
        avoided_standalone_capex_m: 26.0,
    },
    NeMetroNode {
        id: "mahtomedi",
        name: "Mahtomedi",
        population: 8_100,
        avg_demand_mgd: 1.5,
        peak_demand_mgd: 4.5,
        wbl_aquifer_weight: 1.00,
        avoided_standalone_capex_m: 10.0,
    },
    NeMetroNode {
        id: "lino_lakes",
        name: "Lino Lakes",
        population: 18_608, // Verified 2025 CCR
        avg_demand_mgd: 2.2,
        peak_demand_mgd: 8.6, // Verified 8.6 MGD iron & manganese WTP (`data/fixes.toml`)
        wbl_aquifer_weight: 0.45,
        avoided_standalone_capex_m: 33.25, // Midpoint of verified $32.5M-$34.0M manganese plant
    },
];

/// Branching trunk segments starting from SPRWS Vadnais/McCarrons corridor.
#[derive(Debug, Clone, Copy)]
pub struct NeSegmentSpec {
    pub id: &'static str,
    pub length_miles: f64,
    pub static_lift_ft: f64,
    pub minor_loss_k: f64,
}

pub const NE_SEGMENTS: [NeSegmentSpec; 5] = [
    NeSegmentSpec {
        id: "sprws_to_vadnais",
        length_miles: 2.5,
        static_lift_ft: 20.0,
        minor_loss_k: 10.0,
    },
    NeSegmentSpec {
        id: "vadnais_to_shoreview",
        length_miles: 3.0,
        static_lift_ft: 25.0,
        minor_loss_k: 8.0,
    },
    NeSegmentSpec {
        id: "vadnais_to_wbl",
        length_miles: 4.0,
        static_lift_ft: 30.0,
        minor_loss_k: 10.0,
    },
    NeSegmentSpec {
        id: "wbl_to_mahtomedi",
        length_miles: 3.5,
        static_lift_ft: 20.0,
        minor_loss_k: 8.0,
    },
    NeSegmentSpec {
        id: "wbl_to_lino_lakes",
        length_miles: 5.5,
        static_lift_ft: 10.0,
        minor_loss_k: 10.0,
    },
];

/// Corridor scope options for Northeast Metro modeling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NeCorridor {
    /// Met Council Phase I core 5 non-NSP communities (Vadnais Heights, Shoreview, WBL/WBT, Mahtomedi).
    PhaseOneCore,
    /// Phase I + Phase II north extension to Lino Lakes (testing avoided $32.5M-$34M manganese plant).
    PhaseOnePlusLinoLakes,
}

impl NeCorridor {
    pub const ALL: [Self; 2] = [Self::PhaseOneCore, Self::PhaseOnePlusLinoLakes];

    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::PhaseOneCore => "ne_phase1_core",
            Self::PhaseOnePlusLinoLakes => "ne_phase1_plus_lino",
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::PhaseOneCore => "Phase I Core (Vadnais Hts, Shoreview, WBL/WBT, Mahtomedi)",
            Self::PhaseOnePlusLinoLakes => "Phase I + Lino Lakes Extension (avoids $33M Mn plant)",
        }
    }

    #[must_use]
    pub const fn seg_count(self) -> usize {
        match self {
            Self::PhaseOneCore => 4,
            Self::PhaseOnePlusLinoLakes => 5,
        }
    }

    #[must_use]
    pub fn total_population(self) -> u64 {
        NE_METRO_NODES[..self.seg_count()]
            .iter()
            .map(|n| n.population)
            .sum()
    }

    #[must_use]
    pub fn total_avg_mgd(self) -> f64 {
        NE_METRO_NODES[..self.seg_count()]
            .iter()
            .map(|n| n.avg_demand_mgd)
            .sum()
    }

    #[must_use]
    pub fn total_peak_mgd(self) -> f64 {
        NE_METRO_NODES[..self.seg_count()]
            .iter()
            .map(|n| n.peak_demand_mgd)
            .sum()
    }

    #[must_use]
    pub fn avoided_standalone_capex_m(self) -> f64 {
        NE_METRO_NODES[..self.seg_count()]
            .iter()
            .map(|n| n.avoided_standalone_capex_m)
            .sum()
    }

    /// Cumulative downstream flow on each active trunk segment `[0..5]`.
    #[must_use]
    pub fn cumulative_flows(self, node_flows: [f64; 5]) -> [f64; 5] {
        let q_lino = if self.seg_count() >= 5 { node_flows[4] } else { 0.0 };
        let q_maht = node_flows[3];
        let q_wbl = node_flows[2] + q_maht + q_lino;
        let q_sv = node_flows[1];
        let q_vh = node_flows[0] + q_sv + q_wbl;
        [q_vh, q_sv, q_wbl, q_maht, q_lino]
    }
}

/// Physical, hydrogeologic, and economic parameters for Northeast Metro.
#[derive(Debug, Clone)]
pub struct NeMetroParams {
    pub sprws_supply_psi: f64,
    pub target_node_psi: f64,
    pub hw_c_new: f64,
    pub hw_c_aged: f64,
    pub dw_roughness_new_ft: f64,
    pub dw_roughness_aged_ft: f64,
    pub wire_to_water_eff: f64,
    pub electricity_usd_per_kwh: f64,
    /// SPRWS bulk wholesale commodity tariff ($/1,000 gal).
    pub wholesale_usd_per_kgal: f64,
    /// Existing groundwater pumping + local treatment O&M ($/1,000 gal).
    pub groundwater_om_usd_per_kgal: f64,
    /// McCarrons firm peak expansion cost above +14 MGD free peak headroom ($M/MGD, turnkey).
    pub mccarrons_expansion_m_per_mgd: f64,
    /// Local peak-shaving / existing wellhead conditioning capex ($M/MGD shaved, turnkey).
    /// Lower than East Metro 3M PFAS plume ($2.0M vs $3.2M/MGD) because NE Metro wells
    /// already exist and mostly need manganese/ASR conditioning rather than massive GAC plants.
    pub local_peak_well_conditioning_m_per_mgd: f64,
    /// Aquifer head recovery sensitivity (ft of Prairie du Chien-Jordan head recovery per
    /// 1.0 MGD of weighted annual groundwater withdrawal eliminated; calibrated to Met Council
    /// 15-0029 p. 69 finding of >20 ft recovery when 11 MGD core withdrawals cease).
    pub head_recovery_ft_per_weighted_mgd: f64,
    /// White Bear Lake level response (ft of lake elevation rise per 1.0 ft of Prairie du
    /// Chien-Jordan aquifer head recovery; USGS SIR 2013-5044 range ~0.14-0.18 ft/ft).
    pub lake_rise_ft_per_aquifer_ft: f64,
    /// Locked Minnesota frost burial depth (ft, >= 7.5 ft).
    pub frost_burial_depth_ft: f64,
    /// Locked N+1 booster redundancy.
    pub n_plus_one_redundancy: bool,
    /// Locked regional corrosion-control capex ($/person) & O&M ($/person/yr).
    pub corrosion_capex_usd_per_person: f64,
    pub corrosion_om_usd_per_person_yr: f64,
    pub horizon_years: u32,
    pub real_discount_rate: f64,
    pub contingency_fraction: f64,
}

impl NeMetroParams {
    #[must_use]
    pub fn default_2026(wholesale_usd_per_kgal: f64) -> Self {
        Self {
            sprws_supply_psi: 58.0,
            target_node_psi: 50.0,
            hw_c_new: 130.0,
            hw_c_aged: 100.0,
            dw_roughness_new_ft: 0.000_85,
            dw_roughness_aged_ft: 0.003_0,
            wire_to_water_eff: 0.74,
            electricity_usd_per_kwh: 0.11,
            wholesale_usd_per_kgal,
            groundwater_om_usd_per_kgal: 0.80,
            mccarrons_expansion_m_per_mgd: 4.80,
            local_peak_well_conditioning_m_per_mgd: 2.00,
            // 10.37 weighted MGD across Phase I Core -> 10.37 * 2.0 = 20.7 ft recovery (>20 ft, matching Met Council!)
            head_recovery_ft_per_weighted_mgd: 2.00,
            // 20.7 ft aquifer recovery -> +3.1 ft WBL elevation buffer (protects lake through -2.4 ft drought!)
            lake_rise_ft_per_aquifer_ft: 0.15,
            frost_burial_depth_ft: 8.0,
            n_plus_one_redundancy: true,
            corrosion_capex_usd_per_person: 40.0,
            corrosion_om_usd_per_person_yr: 3.0,
            horizon_years: 20,
            real_discount_rate: 0.035,
            contingency_fraction: 0.25,
        }
    }

    #[must_use]
    pub fn pv_factor(&self) -> f64 {
        let n = f64::from(self.horizon_years);
        if self.real_discount_rate <= 0.0 {
            n
        } else {
            (1.0 - (1.0 + self.real_discount_rate).powf(-n)) / self.real_discount_rate
        }
    }

    /// Capital recovery factor (annualized debt service per $1 of capex).
    #[must_use]
    pub fn crf(&self) -> f64 {
        1.0 / self.pv_factor()
    }
}

/// Co-design decision variables for Northeast Metro conjunctive aquifer & trunk optimization.
#[derive(Debug, Clone, Copy)]
pub struct NeDesign {
    /// Segment inside diameters (in) for `0..5`.
    pub diameters_in: [f64; 5],
    /// Main Vadnais/McCarrons regional booster head (ft).
    pub main_booster_head_ft: f64,
    /// Fraction of **annual average-day demand** supplied by SPRWS surface water (`0.25..=1.0`).
    /// Directly governs Prairie du Chien-Jordan aquifer recovery and White Bear Lake elevation!
    pub surface_annual_share: f64,
    /// Fraction of **peak summer-day demand** supplied by SPRWS surface water (`0.25..=1.0`).
    /// Directly governs trunk pipe sizing and McCarrons peak expansion vs. local well peak-shaving!
    pub surface_peak_share: f64,
}

impl NeDesign {
    #[must_use]
    pub const fn n_params_for(corridor: NeCorridor) -> usize {
        corridor.seg_count() + 3
    }

    #[must_use]
    pub fn to_vec(self, corridor: NeCorridor) -> Vec<f64> {
        let n = corridor.seg_count();
        let mut v = Vec::with_capacity(n + 3);
        v.extend_from_slice(&self.diameters_in[..n]);
        v.push(self.main_booster_head_ft);
        v.push(self.surface_annual_share);
        v.push(self.surface_peak_share);
        v
    }

    #[must_use]
    pub fn from_slice(corridor: NeCorridor, x: &[f64]) -> Option<Self> {
        let n = corridor.seg_count();
        if x.len() != n + 3 || x.iter().any(|v| !v.is_finite()) {
            return None;
        }
        let mut diameters_in = [24.0; 5];
        diameters_in[..n].copy_from_slice(&x[..n]);
        Some(Self {
            diameters_in,
            main_booster_head_ft: x[n],
            surface_annual_share: x[n + 1],
            surface_peak_share: x[n + 2],
        })
    }
}

/// Hydrogeologic response of Prairie du Chien-Jordan aquifer & White Bear Lake.
#[derive(Debug, Clone, Copy)]
pub struct AquiferResponse {
    /// Annual groundwater pumping eliminated (million gal/yr).
    pub groundwater_offset_mg_yr: f64,
    /// Share of corridor's total annual groundwater pumping eliminated (0..100%).
    pub groundwater_offset_pct: f64,
    /// Aquifer head recovery in White Bear Lake cone of depression (ft).
    pub aquifer_head_recovery_ft: f64,
    /// Projected White Bear Lake normal-year elevation (ft MSL).
    pub wbl_normal_elev_ft: f64,
    /// Projected White Bear Lake elevation under unseen 2012-style multi-year drought holdout (ft MSL).
    pub wbl_drought_elev_ft: f64,
}

#[must_use]
pub fn eval_aquifer_response(
    params: &NeMetroParams,
    corridor: NeCorridor,
    design: NeDesign,
) -> AquiferResponse {
    let n = corridor.seg_count();
    let mut offset_mgd = 0.0;
    let mut weighted_offset_mgd = 0.0;
    let mut total_avg_mgd = 0.0;
    let f_ann = design.surface_annual_share.clamp(0.0, 1.0);
    for node in &NE_METRO_NODES[..n] {
        total_avg_mgd += node.avg_demand_mgd;
        let off = node.avg_demand_mgd * f_ann;
        offset_mgd += off;
        weighted_offset_mgd += off * node.wbl_aquifer_weight;
    }
    let aquifer_head_recovery_ft = weighted_offset_mgd * params.head_recovery_ft_per_weighted_mgd;
    let lake_rise_ft = aquifer_head_recovery_ft * params.lake_rise_ft_per_aquifer_ft;
    let wbl_normal_elev_ft = WBL_UNMITIGATED_NORMAL_ELEV_FT + lake_rise_ft;
    let wbl_drought_elev_ft = wbl_normal_elev_ft - WBL_DROUGHT_SHOCK_FT;

    AquiferResponse {
        groundwater_offset_mg_yr: offset_mgd * 365.0,
        groundwater_offset_pct: if total_avg_mgd > 0.0 {
            (offset_mgd / total_avg_mgd) * 100.0
        } else {
            0.0
        },
        aquifer_head_recovery_ft,
        wbl_normal_elev_ft,
        wbl_drought_elev_ft,
    }
}

/// Hydraulic state along the Northeast Metro branching tree.
#[derive(Debug, Clone)]
pub struct NeTreeHydraulics {
    pub seg_flow_mgd: [f64; 5],
    pub seg_velocity_ft_s: [f64; 5],
    pub node_psi_hw: [f64; 5],
    pub node_psi_dw: [f64; 5],
    pub min_node_psi_hw: f64,
    pub max_node_psi_hw: f64,
    pub min_node_psi_dw: f64,
    pub max_node_psi_dw: f64,
    pub max_velocity_ft_s: f64,
    pub min_velocity_ft_s: f64,
    pub max_node_age_hr: f64,
    pub wire_kw: f64,
}

#[must_use]
pub fn hazen_williams_ft(q_cfs: f64, len_ft: f64, d_ft: f64, c: f64) -> f64 {
    if q_cfs <= 0.0 {
        return 0.0;
    }
    4.727_0 * len_ft * q_cfs.powf(1.852) / (c.powf(1.852) * d_ft.powf(4.8704))
}

#[must_use]
pub fn darcy_weisbach_ft(q_cfs: f64, len_ft: f64, d_ft: f64, eps_ft: f64, nu: f64) -> f64 {
    if q_cfs <= 0.0 {
        return 0.0;
    }
    let area = 0.25 * PI * d_ft * d_ft;
    let vel = q_cfs / area;
    let re = vel * d_ft / nu;
    let f = if re < 2_300.0 {
        64.0 / re.max(1.0)
    } else {
        let term = (eps_ft / d_ft) / 3.7 + 5.74 / re.powf(0.9);
        0.25 / term.log10().powi(2)
    };
    f * (len_ft / d_ft) * (vel * vel) / (2.0 * GRAVITY_FT_S2)
}

#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn eval_ne_hydraulics(
    params: &NeMetroParams,
    corridor: NeCorridor,
    design: NeDesign,
    node_flows_mgd: [f64; 5],
    hw_c: f64,
    dw_eps: f64,
    nu: f64,
    supply_psi: f64,
    use_vfd_throttle: bool,
) -> NeTreeHydraulics {
    let n = corridor.seg_count();
    let seg_flow_mgd = corridor.cumulative_flows(node_flows_mgd);
    let mut seg_velocity_ft_s = [0.0; 5];
    let mut loss_hw = [0.0; 5];
    let mut loss_dw = [0.0; 5];
    let mut seg_age = [0.0; 5];

    for i in 0..n {
        let spec = NE_SEGMENTS[i];
        let d_ft = design.diameters_in[i] / 12.0;
        let area = 0.25 * PI * d_ft * d_ft;
        let q_cfs = seg_flow_mgd[i] * MGD_TO_CFS;
        let vel = q_cfs / area;
        let len_ft = spec.length_miles * 5_280.0;
        let minor = spec.minor_loss_k * vel * vel / (2.0 * GRAVITY_FT_S2);
        seg_velocity_ft_s[i] = vel;
        loss_hw[i] = hazen_williams_ft(q_cfs, len_ft, d_ft, hw_c) + minor;
        loss_dw[i] = darcy_weisbach_ft(q_cfs, len_ft, d_ft, dw_eps, nu) + minor;
        seg_age[i] = if vel > 1e-9 {
            len_ft / vel / 3_600.0
        } else {
            f64::INFINITY
        };
    }

    // Head required at SPRWS entry to satisfy target_node_psi at the worst active node.
    let head_base = (params.target_node_psi - supply_psi) * FT_PER_PSI;
    let h0 = NE_SEGMENTS[0].static_lift_ft + loss_hw[0];
    let h1 = h0 + NE_SEGMENTS[1].static_lift_ft + loss_hw[1];
    let h2 = h0 + NE_SEGMENTS[2].static_lift_ft + loss_hw[2];
    let h3 = h2 + NE_SEGMENTS[3].static_lift_ft + loss_hw[3];
    let mut worst_path = h0.max(h1).max(h2).max(h3);
    if n >= 5 {
        let h4 = h2 + NE_SEGMENTS[4].static_lift_ft + loss_hw[4];
        worst_path = worst_path.max(h4);
    }
    let req_head = (head_base + worst_path).max(0.0);
    let actual_head = if use_vfd_throttle {
        req_head.min(design.main_booster_head_ft.max(0.0))
    } else {
        design.main_booster_head_ft.max(0.0)
    };

    let mut node_psi_hw = [0.0; 5];
    let mut node_psi_dw = [0.0; 5];
    let mut node_age = [0.0; 5];

    node_psi_hw[0] = supply_psi + (actual_head - NE_SEGMENTS[0].static_lift_ft - loss_hw[0]) / FT_PER_PSI;
    node_psi_dw[0] = supply_psi + (actual_head - NE_SEGMENTS[0].static_lift_ft - loss_dw[0]) / FT_PER_PSI;
    node_age[0] = seg_age[0];

    node_psi_hw[1] = node_psi_hw[0] - (NE_SEGMENTS[1].static_lift_ft + loss_hw[1]) / FT_PER_PSI;
    node_psi_dw[1] = node_psi_dw[0] - (NE_SEGMENTS[1].static_lift_ft + loss_dw[1]) / FT_PER_PSI;
    node_age[1] = node_age[0] + seg_age[1];

    node_psi_hw[2] = node_psi_hw[0] - (NE_SEGMENTS[2].static_lift_ft + loss_hw[2]) / FT_PER_PSI;
    node_psi_dw[2] = node_psi_dw[0] - (NE_SEGMENTS[2].static_lift_ft + loss_dw[2]) / FT_PER_PSI;
    node_age[2] = node_age[0] + seg_age[2];

    node_psi_hw[3] = node_psi_hw[2] - (NE_SEGMENTS[3].static_lift_ft + loss_hw[3]) / FT_PER_PSI;
    node_psi_dw[3] = node_psi_dw[2] - (NE_SEGMENTS[3].static_lift_ft + loss_dw[3]) / FT_PER_PSI;
    node_age[3] = node_age[2] + seg_age[3];

    if n >= 5 {
        node_psi_hw[4] = node_psi_hw[2] - (NE_SEGMENTS[4].static_lift_ft + loss_hw[4]) / FT_PER_PSI;
        node_psi_dw[4] = node_psi_dw[2] - (NE_SEGMENTS[4].static_lift_ft + loss_dw[4]) / FT_PER_PSI;
        node_age[4] = node_age[2] + seg_age[4];
    }

    let mut min_hw = f64::INFINITY;
    let mut max_hw = f64::NEG_INFINITY;
    let mut min_dw = f64::INFINITY;
    let mut max_dw = f64::NEG_INFINITY;
    let mut max_v = 0.0_f64;
    let mut min_v = f64::INFINITY;
    let mut max_age = 0.0_f64;

    for i in 0..n {
        min_hw = min_hw.min(node_psi_hw[i]);
        max_hw = max_hw.max(node_psi_hw[i]);
        min_dw = min_dw.min(node_psi_dw[i]);
        max_dw = max_dw.max(node_psi_dw[i]);
        max_v = max_v.max(seg_velocity_ft_s[i]);
        min_v = min_v.min(seg_velocity_ft_s[i]);
        max_age = max_age.max(node_age[i]);
    }

    let wire_kw =
        (seg_flow_mgd[0] * MGD_TO_GPM * actual_head / 3_960.0) * 0.745_7 / params.wire_to_water_eff;

    NeTreeHydraulics {
        seg_flow_mgd,
        seg_velocity_ft_s,
        node_psi_hw,
        node_psi_dw,
        min_node_psi_hw: min_hw,
        max_node_psi_hw: max_hw,
        min_node_psi_dw: min_dw,
        max_node_psi_dw: max_dw,
        max_velocity_ft_s: max_v,
        min_velocity_ft_s: min_v,
        max_node_age_hr: max_age,
        wire_kw,
    }
}

/// Build per-node flow arrays for average-day base-load and peak-day trunk export.
#[must_use]
pub fn corridor_flows(corridor: NeCorridor, design: NeDesign) -> ([f64; 5], [f64; 5]) {
    let n = corridor.seg_count();
    let mut avg = [0.0; 5];
    let mut peak = [0.0; 5];
    for i in 0..n {
        avg[i] = NE_METRO_NODES[i].avg_demand_mgd * design.surface_annual_share.clamp(0.0, 1.0);
        peak[i] = (NE_METRO_NODES[i].peak_demand_mgd * design.surface_peak_share.clamp(0.0, 1.0))
            .max(avg[i]);
    }
    (avg, peak)
}

#[must_use]
pub fn pipe_cost_per_ft(diameter_in: f64, frost_depth_ft: f64) -> f64 {
    let depth_factor = 1.0 + 0.04 * (frost_depth_ft - 6.0).max(0.0);
    (85.0 + 11.0 * diameter_in + 0.30 * diameter_in * diameter_in) * depth_factor
}

/// Complete capital, 20-year NPV, and Houston/GWMA regional cost-sharing breakdown.
#[derive(Debug, Clone, Copy)]
pub struct NeCosts {
    pub pipe_capex_m: f64,
    pub booster_capex_m: f64,
    pub corrosion_capex_m: f64,
    pub contingency_m: f64,
    pub mccarrons_expansion_capex_m: f64,
    pub local_peak_conditioning_capex_m: f64,
    pub total_capex_m: f64,
    pub backbone_peak_mgd: f64,
    pub local_shaved_peak_mgd: f64,
    pub annual_energy_m: f64,
    pub annual_wholesale_m: f64,
    pub annual_groundwater_om_m: f64,
    pub annual_station_om_m: f64,
    pub total_npv_m: f64,
    /// Annualized total project debt + incremental O&M ($M/yr).
    pub annualized_total_cost_m_yr: f64,
    /// Unit cost if paid ONLY by converted NE Metro suburbs ($/1,000 gal delivered).
    pub solo_suburb_rate_usd_per_kgal: f64,
    /// Houston / San Jacinto-style basin-wide GWMA groundwater fee ($/1,000 gal across
    /// 31 BG/yr remaining North & East Metro GWMA pumping) needed to subsidize the
    /// capital debt service so converted suburbs pay parity with SPRWS bulk rates!
    pub gwma_basin_fee_usd_per_kgal: f64,
}

#[must_use]
pub fn eval_ne_costs(
    params: &NeMetroParams,
    corridor: NeCorridor,
    design: NeDesign,
) -> NeCosts {
    let n = corridor.seg_count();
    let (avg_flows, peak_flows) = corridor_flows(corridor, design);
    let peak_segs = corridor.cumulative_flows(peak_flows);

    let mut pipe_usd = 0.0;
    for (seg, &d_in) in NE_SEGMENTS.iter().zip(design.diameters_in.iter()).take(n) {
        let len_ft = seg.length_miles * 5_280.0;
        pipe_usd += len_ft * pipe_cost_per_ft(d_in, params.frost_burial_depth_ft);
    }
    let pipe_capex_m = pipe_usd / 1_000_000.0;

    let mult = if params.n_plus_one_redundancy { 1.35 } else { 1.0 };
    let rated_kw = (peak_segs[0] * MGD_TO_GPM * design.main_booster_head_ft.max(0.0) / 3_960.0)
        * 0.745_7
        / params.wire_to_water_eff;
    let booster_capex_m = (2_200_000.0 + 3_800.0 * rated_kw * mult) / 1_000_000.0;

    let pop = corridor.total_population() as f64;
    let corrosion_capex_m = pop * params.corrosion_capex_usd_per_person / 1_000_000.0;
    let direct_conv = pipe_capex_m + booster_capex_m + corrosion_capex_m;
    let contingency_m = direct_conv * params.contingency_fraction;

    let backbone_peak_mgd = peak_segs[0];
    let local_shaved_peak_mgd = (corridor.total_peak_mgd() - backbone_peak_mgd).max(0.0);
    let exp_mgd = (backbone_peak_mgd - MCCARRONS_FIRM_PEAK_HEADROOM_MGD).max(0.0);
    let mccarrons_expansion_capex_m = exp_mgd * params.mccarrons_expansion_m_per_mgd;
    let local_peak_conditioning_capex_m =
        local_shaved_peak_mgd * params.local_peak_well_conditioning_m_per_mgd;

    let total_capex_m = direct_conv
        + contingency_m
        + mccarrons_expansion_capex_m
        + local_peak_conditioning_capex_m;

    let mut annual_kwh = 0.0;
    for (frac_yr, mult_f) in [(0.70, 0.85), (0.25, 1.25), (0.05, 1.85)] {
        let mut tier = [0.0; 5];
        for i in 0..n {
            tier[i] = (avg_flows[i] * mult_f).min(peak_flows[i]);
        }
        let hyd = eval_ne_hydraulics(
            params,
            corridor,
            design,
            tier,
            params.hw_c_new,
            params.dw_roughness_new_ft,
            NU_WATER_20C_FT2_S,
            params.sprws_supply_psi,
            true,
        );
        annual_kwh += hyd.wire_kw * (8_760.0 * frac_yr);
    }
    let annual_energy_m = annual_kwh * params.electricity_usd_per_kwh / 1_000_000.0;

    let total_kgal = corridor.total_avg_mgd() * 365.0 * 1_000.0;
    let f_ann = design.surface_annual_share.clamp(0.0, 1.0);
    let annual_wholesale_m = total_kgal * f_ann * params.wholesale_usd_per_kgal / 1_000_000.0;
    let annual_groundwater_om_m =
        total_kgal * (1.0 - f_ann) * params.groundwater_om_usd_per_kgal / 1_000_000.0;
    let annual_station_om_m = 0.02 * booster_capex_m
        + (pop * params.corrosion_om_usd_per_person_yr) / 1_000_000.0
        + 0.015 * local_peak_conditioning_capex_m;

    let pv = params.pv_factor();
    let annual_opex_m =
        annual_energy_m + annual_wholesale_m + annual_groundwater_om_m + annual_station_om_m;
    let total_npv_m = total_capex_m + annual_opex_m * pv;

    // Rate-impact & Houston/GWMA basin-wide cost-sharing fee (Met Council 15-0029 Ch. 7):
    let annualized_capex_m = total_capex_m * params.crf();
    let annualized_total_cost_m_yr = annualized_capex_m + annual_opex_m;
    let solo_suburb_rate_usd_per_kgal =
        (annualized_total_cost_m_yr * 1_000_000.0) / total_kgal;
    // Basin fee across 31 BG/yr (31,000,000 kgal/yr) of remaining GWMA groundwater pumpers
    // required to retire the regional transition capital debt service:
    let gwma_basin_fee_usd_per_kgal =
        (annualized_capex_m * 1_000_000.0) / (GWMA_REMAINING_GROUNDWATER_BG_YR * 1_000_000.0);

    NeCosts {
        pipe_capex_m,
        booster_capex_m,
        corrosion_capex_m,
        contingency_m,
        mccarrons_expansion_capex_m,
        local_peak_conditioning_capex_m,
        total_capex_m,
        backbone_peak_mgd,
        local_shaved_peak_mgd,
        annual_energy_m,
        annual_wholesale_m,
        annual_groundwater_om_m,
        annual_station_om_m,
        total_npv_m,
        annualized_total_cost_m_yr,
        solo_suburb_rate_usd_per_kgal,
        gwma_basin_fee_usd_per_kgal,
    }
}
