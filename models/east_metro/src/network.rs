//! Branching-tree hydraulic & 20-year lifecycle NPV physics for the
//! East Metro 3M PFAS Plume regional backbone (SPRWS McCarrons -> Oakdale,
//! Lake Elmo, Woodbury, Cottage Grove, Hastings).
//!
//! Verified anchors come verbatim from `data/cities/*.toml`, `data/fixes.toml`,
//! and `data/regional.toml`. Modeled demand, corridor lengths, and unit costs
//! are kept explicitly separate.

use std::f64::consts::PI;

pub const MGD_TO_CFS: f64 = 1.547_228_6;
pub const MGD_TO_GPM: f64 = 694.444_444_4;
pub const FT_PER_PSI: f64 = 2.306_7;
pub const GRAVITY_FT_S2: f64 = 32.174;
pub const NU_WATER_20C_FT2_S: f64 = 1.08e-5;
pub const NU_WATER_4C_FT2_S: f64 = 1.69e-5;

/// Commercial AWWA C151 (ductile iron) / AWWA C200 (large-diameter steel) transmission sizes (in).
pub const AWWA_TRUNK_DIAMETERS_IN: [f64; 12] = [
    12.0, 14.0, 16.0, 18.0, 20.0, 24.0, 30.0, 36.0, 42.0, 48.0, 54.0, 60.0,
];

/// Return the bracketing commercial diameters `(floor, ceil)` for a continuous diameter.
#[must_use]
pub fn bracketing_awwa_trunk(d_in: f64) -> Vec<f64> {
    let mut out = Vec::with_capacity(2);
    let mut lo = AWWA_TRUNK_DIAMETERS_IN[0];
    let mut hi = AWWA_TRUNK_DIAMETERS_IN[AWWA_TRUNK_DIAMETERS_IN.len() - 1];
    for &std_d in &AWWA_TRUNK_DIAMETERS_IN {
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

/// Verified SPRWS McCarrons hub capacity constants (`data/regional.toml`).
pub const MCCARRONS_AVG_DEMAND_MGD: f64 = 40.0;
pub const MCCARRONS_PEAK_DEMAND_MGD: f64 = 70.0;
pub const MCCARRONS_FIRM_CAPACITY_MGD: f64 = 84.0;
pub const MCCARRONS_MAX_CAPACITY_MGD: f64 = 112.0;
/// Idle average-day firm headroom at McCarrons (`84 - 40 = 44 MGD`).
pub const MCCARRONS_AVG_HEADROOM_MGD: f64 = MCCARRONS_FIRM_CAPACITY_MGD - MCCARRONS_AVG_DEMAND_MGD;
/// Idle peak-day firm headroom without plant expansion (`84 - 70 = 14 MGD`).
pub const MCCARRONS_FIRM_PEAK_HEADROOM_MGD: f64 =
    MCCARRONS_FIRM_CAPACITY_MGD - MCCARRONS_PEAK_DEMAND_MGD;
/// Structural maximum peak headroom with McCarrons expansion (`112 - 70 = 42 MGD`).
pub const MCCARRONS_MAX_PEAK_HEADROOM_MGD: f64 =
    MCCARRONS_MAX_CAPACITY_MGD - MCCARRONS_PEAK_DEMAND_MGD;

/// Fixed 5-city topology indices along the East Metro branching tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CityIdx {
    Oakdale = 0,
    LakeElmo = 1,
    Woodbury = 2,
    CottageGrove = 3,
    Hastings = 4,
}

/// One East Metro city node with verified municipal anchors and modeled demand.
#[derive(Debug, Clone, Copy)]
pub struct CityNode {
    pub idx: CityIdx,
    pub id: &'static str,
    pub name: &'static str,
    /// Verified population from `data/cities/*.toml`.
    pub population: u64,
    /// Verified tracked standalone PFAS plant capex low ($M, `data/fixes.toml`).
    pub standalone_capex_low_m: f64,
    /// Verified tracked standalone PFAS plant capex high ($M, `data/fixes.toml`).
    pub standalone_capex_high_m: f64,
    /// Verified untreated non-PFAS health gap remaining under standalone PFAS-only plants.
    pub standalone_residual_gap: &'static str,
    /// Modeled average-day municipal demand (MGD).
    pub avg_demand_mgd: f64,
    /// Modeled peak-day municipal demand (MGD; Woodbury anchored to real 32 MGD plant rating).
    pub peak_demand_mgd: f64,
}

/// All 5 East Metro 3M PFAS plume cities from `data/cities/*.toml` and `data/fixes.toml`.
pub const EAST_METRO_CITIES: [CityNode; 5] = [
    CityNode {
        idx: CityIdx::Oakdale,
        id: "oakdale",
        name: "Oakdale",
        population: 30_047,
        standalone_capex_low_m: 2.50,
        standalone_capex_high_m: 2.50,
        standalone_residual_gap: "4.59 ppt sum-4-PFAS, 2,900 ppt PFBA, 36.4 ppm sodium",
        avg_demand_mgd: 3.5,
        peak_demand_mgd: 7.5,
    },
    CityNode {
        idx: CityIdx::LakeElmo,
        id: "lake_elmo",
        name: "Lake Elmo",
        population: 15_280,
        standalone_capex_low_m: 31.85,
        standalone_capex_high_m: 31.85,
        standalone_residual_gap: "11.07 ppt sum-4-PFAS, 180 ppt PFBA",
        avg_demand_mgd: 1.9,
        peak_demand_mgd: 4.8,
    },
    CityNode {
        idx: CityIdx::Woodbury,
        id: "woodbury",
        name: "Woodbury",
        population: 82_643,
        standalone_capex_low_m: 300.0,
        standalone_capex_high_m: 400.0,
        standalone_residual_gap: "8.8 pCi/L gross alpha, 23.6 ppm sodium",
        avg_demand_mgd: 10.5,
        peak_demand_mgd: 32.0, // Anchored to Woodbury's real 32 MGD permanent plant design
    },
    CityNode {
        idx: CityIdx::CottageGrove,
        id: "cottage_grove",
        name: "Cottage Grove",
        population: 43_690,
        standalone_capex_low_m: 142.61, // $41M Low Zone + $101.61M Intermediate Zone
        standalone_capex_high_m: 143.61, // $42M Low Zone + $101.61M Intermediate Zone
        standalone_residual_gap: "14.9 pCi/L gross alpha, 4.0 pCi/L radium, 58.7 ppb manganese",
        avg_demand_mgd: 5.2,
        peak_demand_mgd: 12.5,
    },
    CityNode {
        idx: CityIdx::Hastings,
        id: "hastings",
        name: "Hastings",
        population: 23_222,
        standalone_capex_low_m: 68.90,
        standalone_capex_high_m: 68.90,
        standalone_residual_gap: "8.8 ppm nitrate, 53 ppb TTHM (requires 3 separate plants)",
        avg_demand_mgd: 2.7,
        peak_demand_mgd: 6.0,
    },
];

/// One branching pipe trunk segment in the East Metro tree.
#[derive(Debug, Clone, Copy)]
pub struct TrunkSegmentSpec {
    pub id: &'static str,
    pub label: &'static str,
    /// Downstream endpoint city served by this segment.
    pub to_city: CityIdx,
    /// Corridor length (miles).
    pub length_miles: f64,
    /// Net static elevation lift along segment (ft; negative = downhill).
    pub static_lift_ft: f64,
    /// Sum of minor loss K factors along segment.
    pub minor_loss_k: f64,
    /// Fixed specialty crossing adder ($M, e.g., Mississippi River directional drill to Hastings).
    pub crossing_adder_m: f64,
}

/// Branching tree geometry from SPRWS eastern border tie-in through Washington County to Hastings.
pub const TRUNK_SEGMENTS: [TrunkSegmentSpec; 5] = [
    TrunkSegmentSpec {
        id: "sprws_to_oakdale",
        label: "SPRWS Tie-In -> Oakdale Junction",
        to_city: CityIdx::Oakdale,
        length_miles: 2.5,
        static_lift_ft: 25.0,
        minor_loss_k: 10.0,
        crossing_adder_m: 0.0,
    },
    TrunkSegmentSpec {
        id: "oakdale_to_lake_elmo",
        label: "Oakdale Junction -> Lake Elmo",
        to_city: CityIdx::LakeElmo,
        length_miles: 4.0,
        static_lift_ft: 35.0,
        minor_loss_k: 8.0,
        crossing_adder_m: 0.0,
    },
    TrunkSegmentSpec {
        id: "oakdale_to_woodbury",
        label: "Oakdale Junction -> Woodbury Hub",
        to_city: CityIdx::Woodbury,
        length_miles: 5.5,
        static_lift_ft: 45.0,
        minor_loss_k: 10.0,
        crossing_adder_m: 0.0,
    },
    TrunkSegmentSpec {
        id: "woodbury_to_cottage_grove",
        label: "Woodbury Hub -> Cottage Grove",
        to_city: CityIdx::CottageGrove,
        length_miles: 7.0,
        static_lift_ft: -30.0,
        minor_loss_k: 10.0,
        crossing_adder_m: 0.0,
    },
    TrunkSegmentSpec {
        id: "cottage_grove_to_hastings",
        label: "Cottage Grove -> Hastings (Mississippi crossing)",
        to_city: CityIdx::Hastings,
        length_miles: 7.5,
        static_lift_ft: -60.0,
        minor_loss_k: 14.0,
        crossing_adder_m: 22.0, // Major river crossing / HDD casing + river bluff vaults
    },
];

/// Four nested real-world East Metro coalitions evaluated along the branching backbone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Coalition {
    /// Oakdale + Lake Elmo (45,327 people; fits inside McCarrons +14 MGD free firm peak headroom).
    InnerPlume,
    /// Oakdale + Lake Elmo + Woodbury (127,970 people; replaces Woodbury's $300-$400M plant).
    CoreWoodbury,
    /// Oakdale + Lake Elmo + Woodbury + Cottage Grove (171,660 people; full Washington County).
    WashCoFourCity,
    /// All 5 East Metro 3M cities including Hastings across the Mississippi River (194,882 people).
    FullFiveCity,
}

impl Coalition {
    pub const ALL: [Self; 4] = [
        Self::InnerPlume,
        Self::CoreWoodbury,
        Self::WashCoFourCity,
        Self::FullFiveCity,
    ];

    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::InnerPlume => "inner_plume_2city",
            Self::CoreWoodbury => "core_plume_3city",
            Self::WashCoFourCity => "washco_backbone_4city",
            Self::FullFiveCity => "east_metro_full_5city",
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::InnerPlume => "Inner Plume (Oakdale + Lake Elmo)",
            Self::CoreWoodbury => "Core 3M Plume (+ Woodbury)",
            Self::WashCoFourCity => "Washington Co. 4-City (+ Cottage Grove)",
            Self::FullFiveCity => "Full 5-City East Metro (+ Hastings across river)",
        }
    }

    #[must_use]
    pub const fn active_mask(self) -> [bool; 5] {
        match self {
            Self::InnerPlume => [true, true, false, false, false],
            Self::CoreWoodbury => [true, true, true, false, false],
            Self::WashCoFourCity => [true, true, true, true, false],
            Self::FullFiveCity => [true, true, true, true, true],
        }
    }

    /// Number of active pipe segments (and active cities) in this coalition.
    #[must_use]
    pub const fn segment_count(self) -> usize {
        match self {
            Self::InnerPlume => 2,
            Self::CoreWoodbury => 3,
            Self::WashCoFourCity => 4,
            Self::FullFiveCity => 5,
        }
    }

    /// Whether the southern relay booster at Woodbury is needed (Cottage Grove / Hastings active).
    #[must_use]
    pub const fn uses_south_booster(self) -> bool {
        matches!(self, Self::WashCoFourCity | Self::FullFiveCity)
    }

    /// Total population served.
    #[must_use]
    pub fn total_population(self) -> u64 {
        let mask = self.active_mask();
        EAST_METRO_CITIES
            .iter()
            .enumerate()
            .filter(|(i, _)| mask[*i])
            .map(|(_, c)| c.population)
            .sum()
    }

    /// Total average-day demand (MGD).
    #[must_use]
    pub fn total_avg_mgd(self) -> f64 {
        let mask = self.active_mask();
        EAST_METRO_CITIES
            .iter()
            .enumerate()
            .filter(|(i, _)| mask[*i])
            .map(|(_, c)| c.avg_demand_mgd)
            .sum()
    }

    /// Total peak-day demand (MGD).
    #[must_use]
    pub fn total_peak_mgd(self) -> f64 {
        let mask = self.active_mask();
        EAST_METRO_CITIES
            .iter()
            .enumerate()
            .filter(|(i, _)| mask[*i])
            .map(|(_, c)| c.peak_demand_mgd)
            .sum()
    }

    /// Verified standalone capital expenditure range ($M low, $M high) from `data/fixes.toml`.
    #[must_use]
    pub fn standalone_capex_m(self) -> (f64, f64) {
        let mask = self.active_mask();
        let mut lo = 0.0;
        let mut hi = 0.0;
        for (i, c) in EAST_METRO_CITIES.iter().enumerate() {
            if mask[i] {
                lo += c.standalone_capex_low_m;
                hi += c.standalone_capex_high_m;
            }
        }
        (lo, hi)
    }

    /// Cumulative downstream flow on each segment (`[seg0..seg4]`) given per-city flows.
    #[must_use]
    pub fn cumulative_segment_flows(self, city_flows: [f64; 5]) -> [f64; 5] {
        let mask = self.active_mask();
        let f = |idx: usize| if mask[idx] { city_flows[idx] } else { 0.0 };
        let q_hast = f(4);
        let q_cg = f(3) + q_hast;
        let q_wood = f(2) + q_cg;
        let q_le = f(1);
        let q_oak = f(0) + q_le + q_wood;
        [q_oak, q_le, q_wood, q_cg, q_hast]
    }
}

/// Economic & physical environment parameters for the East Metro backbone model.
#[derive(Debug, Clone)]
pub struct BackboneParams {
    pub sprws_supply_psi: f64,
    pub target_node_psi: f64,
    pub hw_c_new: f64,
    pub hw_c_aged: f64,
    pub dw_roughness_new_ft: f64,
    pub dw_roughness_aged_ft: f64,
    pub wire_to_water_eff: f64,
    pub electricity_usd_per_kwh: f64,
    /// SPRWS wholesale commodity tariff ($/1,000 gal).
    pub wholesale_usd_per_kgal: f64,
    /// Standalone groundwater well pumping + PFAS GAC/IX media O&M ($/1,000 gal).
    pub standalone_om_usd_per_kgal: f64,
    /// McCarrons firm peak expansion cost above existing +14 MGD free headroom ($M per MGD).
    pub mccarrons_expansion_m_per_mgd: f64,
    /// Local peak-shaving storage / ASR / polished peak-well capex ($M per MGD shaved).
    pub local_peak_shaving_m_per_mgd: f64,
    /// Locked Minnesota frost-depth cover (ft, >= 7.5 ft).
    pub frost_burial_depth_ft: f64,
    /// Locked N+1 booster station redundancy.
    pub n_plus_one_redundancy: bool,
    /// Locked regional corrosion-control & chloramine transition capex ($ per resident).
    pub corrosion_capex_usd_per_person: f64,
    /// Locked annual corrosion-control monitoring O&M ($ per resident per year).
    pub corrosion_om_usd_per_person_yr: f64,
    pub horizon_years: u32,
    pub real_discount_rate: f64,
    pub contingency_fraction: f64,
}

impl BackboneParams {
    #[must_use]
    pub fn east_metro(wholesale_usd_per_kgal: f64) -> Self {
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
            standalone_om_usd_per_kgal: 1.25, // Deep Jordan well lift + GAC/IX media changeout
            mccarrons_expansion_m_per_mgd: 4.80,
            local_peak_shaving_m_per_mgd: 3.20,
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
    pub fn with_wholesale_rate(&self, rate: f64) -> Self {
        let mut copy = self.clone();
        copy.wholesale_usd_per_kgal = rate;
        copy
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
}

/// Complete continuous/commercial design vector for an East Metro coalition.
#[derive(Debug, Clone, Copy)]
pub struct BackboneDesign {
    /// Segment inside diameters (in) for segments `0..5` (inactive segments ignored).
    pub diameters_in: [f64; 5],
    /// Main regional booster station rated head at SPRWS tie-in (ft).
    pub main_booster_head_ft: f64,
    /// Southern relay booster rated head at Woodbury hub (ft; 0 when unused).
    pub south_booster_head_ft: f64,
    /// Fraction of coalition peak-day demand carried by the SPRWS backbone (`0.35..=1.0`).
    /// Average-day base-load is ALWAYS 100% SPRWS (eliminating year-round PFAS/radium/nitrate).
    /// Peak-day demand above `max(Q_avg, peak_backbone_share * Q_peak)` is handled via
    /// paid local peak-shaving storage / ASR / polished peak wells.
    pub peak_backbone_share: f64,
}

impl BackboneDesign {
    /// Number of CortenForge decision variables for `coalition`:
    /// `segment_count` diameters + `main_booster_head_ft` + optional `south_booster_head_ft` + `peak_backbone_share`.
    #[must_use]
    pub const fn n_params_for(coalition: Coalition) -> usize {
        coalition.segment_count() + if coalition.uses_south_booster() { 3 } else { 2 }
    }

    /// Encode active design variables into a flat CortenForge parameter vector.
    #[must_use]
    pub fn to_vec(self, coalition: Coalition) -> Vec<f64> {
        let n_seg = coalition.segment_count();
        let mut v = Vec::with_capacity(Self::n_params_for(coalition));
        for i in 0..n_seg {
            v.push(self.diameters_in[i]);
        }
        v.push(self.main_booster_head_ft);
        if coalition.uses_south_booster() {
            v.push(self.south_booster_head_ft);
        }
        v.push(self.peak_backbone_share);
        v
    }

    /// Decode a flat CortenForge parameter vector for `coalition`.
    #[must_use]
    pub fn from_slice(coalition: Coalition, params: &[f64]) -> Option<Self> {
        let expected = Self::n_params_for(coalition);
        if params.len() != expected || params.iter().any(|v| !v.is_finite()) {
            return None;
        }
        let n_seg = coalition.segment_count();
        let mut diameters_in = [24.0; 5];
        diameters_in[..n_seg].copy_from_slice(&params[..n_seg]);
        let main_booster_head_ft = params[n_seg];
        let (south_booster_head_ft, peak_backbone_share) = if coalition.uses_south_booster() {
            (params[n_seg + 1], params[n_seg + 2])
        } else {
            (0.0, params[n_seg + 1])
        };
        Some(Self {
            diameters_in,
            main_booster_head_ft,
            south_booster_head_ft,
            peak_backbone_share,
        })
    }
}

/// Hydraulic state along the active East Metro tree at one demand scenario.
#[derive(Debug, Clone)]
pub struct TreeHydraulics {
    pub seg_flow_mgd: [f64; 5],
    pub seg_velocity_ft_s: [f64; 5],
    pub seg_loss_hw_ft: [f64; 5],
    pub seg_loss_dw_ft: [f64; 5],
    pub seg_age_hr: [f64; 5],
    /// Residual pressure at each city node using Hazen-Williams (psi).
    pub node_psi_hw: [f64; 5],
    /// Residual pressure at each city node using Darcy-Weisbach (psi).
    pub node_psi_dw: [f64; 5],
    /// Cumulative water age from SPRWS tie-in to each city node (hours).
    pub node_age_hr: [f64; 5],
    /// Minimum residual pressure across active cities (Hazen-Williams, psi).
    pub min_node_psi_hw: f64,
    /// Maximum residual pressure across active cities (Hazen-Williams, psi).
    pub max_node_psi_hw: f64,
    /// Minimum residual pressure across active cities (Darcy-Weisbach, psi).
    pub min_node_psi_dw: f64,
    /// Maximum residual pressure across active cities (Darcy-Weisbach, psi).
    pub max_node_psi_dw: f64,
    /// Maximum velocity across active segments (ft/s).
    pub max_velocity_ft_s: f64,
    /// Minimum velocity across active segments (ft/s).
    pub min_velocity_ft_s: f64,
    /// Maximum cumulative water age at any active terminal city (hours).
    pub max_node_age_hr: f64,
    /// Combined wire power drawn by active booster stations (kW).
    pub total_wire_kw: f64,
}

#[must_use]
pub fn hazen_williams_ft(flow_cfs: f64, length_ft: f64, diameter_ft: f64, c_factor: f64) -> f64 {
    if flow_cfs <= 0.0 {
        return 0.0;
    }
    4.727_0 * length_ft * flow_cfs.powf(1.852) / (c_factor.powf(1.852) * diameter_ft.powf(4.8704))
}

#[must_use]
pub fn darcy_weisbach_ft(
    flow_cfs: f64,
    length_ft: f64,
    diameter_ft: f64,
    roughness_ft: f64,
    nu_ft2_s: f64,
) -> f64 {
    if flow_cfs <= 0.0 {
        return 0.0;
    }
    let area = 0.25 * PI * diameter_ft * diameter_ft;
    let vel = flow_cfs / area;
    let re = vel * diameter_ft / nu_ft2_s;
    let f = if re < 2_300.0 {
        64.0 / re.max(1.0)
    } else {
        let term = (roughness_ft / diameter_ft) / 3.7 + 5.74 / re.powf(0.9);
        0.25 / term.log10().powi(2)
    };
    f * (length_ft / diameter_ft) * (vel * vel) / (2.0 * GRAVITY_FT_S2)
}

/// Evaluate hydraulics across the full branching tree at a given per-city flow vector.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn eval_tree_hydraulics(
    params: &BackboneParams,
    coalition: Coalition,
    design: BackboneDesign,
    city_flows_mgd: [f64; 5],
    hw_c: f64,
    dw_roughness_ft: f64,
    nu_ft2_s: f64,
    supply_psi: f64,
    use_vfd_throttle: bool,
) -> TreeHydraulics {
    let mask = coalition.active_mask();
    let seg_flow_mgd = coalition.cumulative_segment_flows(city_flows_mgd);
    let mut seg_velocity_ft_s = [0.0; 5];
    let mut seg_loss_hw_ft = [0.0; 5];
    let mut seg_loss_dw_ft = [0.0; 5];
    let mut seg_age_hr = [0.0; 5];

    for i in 0..5 {
        if !mask[i] {
            continue;
        }
        let spec = TRUNK_SEGMENTS[i];
        let d_ft = design.diameters_in[i] / 12.0;
        let area = 0.25 * PI * d_ft * d_ft;
        let q_cfs = seg_flow_mgd[i] * MGD_TO_CFS;
        let vel = q_cfs / area;
        let len_ft = spec.length_miles * 5_280.0;
        let minor_ft = spec.minor_loss_k * vel * vel / (2.0 * GRAVITY_FT_S2);
        seg_velocity_ft_s[i] = vel;
        seg_loss_hw_ft[i] = hazen_williams_ft(q_cfs, len_ft, d_ft, hw_c) + minor_ft;
        seg_loss_dw_ft[i] =
            darcy_weisbach_ft(q_cfs, len_ft, d_ft, dw_roughness_ft, nu_ft2_s) + minor_ft;
        seg_age_hr[i] = if vel > 1e-9 {
            len_ft / vel / 3_600.0
        } else {
            f64::INFINITY
        };
    }

    // Determine effective main & south booster lifts (with VFD throttling on normal/avg days
    // so energy isn't wasted over-pressurizing low-flow days).
    let req_main_ft = {
        // Head needed at SPRWS entry to hold `target_node_psi` at Oakdale, Lake Elmo, and Woodbury.
        let mut need = (params.target_node_psi - supply_psi) * FT_PER_PSI
            + TRUNK_SEGMENTS[0].static_lift_ft
            + seg_loss_hw_ft[0];
        if mask[1] {
            let need_le = (params.target_node_psi - supply_psi) * FT_PER_PSI
                + TRUNK_SEGMENTS[0].static_lift_ft
                + seg_loss_hw_ft[0]
                + TRUNK_SEGMENTS[1].static_lift_ft
                + seg_loss_hw_ft[1];
            need = need.max(need_le);
        }
        if mask[2] {
            let need_wood = (params.target_node_psi - supply_psi) * FT_PER_PSI
                + TRUNK_SEGMENTS[0].static_lift_ft
                + seg_loss_hw_ft[0]
                + TRUNK_SEGMENTS[2].static_lift_ft
                + seg_loss_hw_ft[2];
            need = need.max(need_wood);
        }
        need.max(0.0)
    };
    let actual_main_ft = if use_vfd_throttle {
        req_main_ft.min(design.main_booster_head_ft.max(0.0))
    } else {
        design.main_booster_head_ft.max(0.0)
    };

    // Propagate pressures through the tree (Hazen-Williams & Darcy-Weisbach in parallel).
    let mut node_psi_hw = [0.0; 5];
    let mut node_psi_dw = [0.0; 5];
    let mut node_age_hr = [0.0; 5];

    // Node 0: Oakdale Junction
    node_psi_hw[0] = supply_psi
        + (actual_main_ft - TRUNK_SEGMENTS[0].static_lift_ft - seg_loss_hw_ft[0]) / FT_PER_PSI;
    node_psi_dw[0] = supply_psi
        + (actual_main_ft - TRUNK_SEGMENTS[0].static_lift_ft - seg_loss_dw_ft[0]) / FT_PER_PSI;
    node_age_hr[0] = seg_age_hr[0];

    // Node 1: Lake Elmo (branch from Oakdale)
    if mask[1] {
        node_psi_hw[1] = node_psi_hw[0]
            - (TRUNK_SEGMENTS[1].static_lift_ft + seg_loss_hw_ft[1]) / FT_PER_PSI;
        node_psi_dw[1] = node_psi_dw[0]
            - (TRUNK_SEGMENTS[1].static_lift_ft + seg_loss_dw_ft[1]) / FT_PER_PSI;
        node_age_hr[1] = node_age_hr[0] + seg_age_hr[1];
    }

    // Node 2: Woodbury Hub (trunk from Oakdale)
    if mask[2] {
        node_psi_hw[2] = node_psi_hw[0]
            - (TRUNK_SEGMENTS[2].static_lift_ft + seg_loss_hw_ft[2]) / FT_PER_PSI;
        node_psi_dw[2] = node_psi_dw[0]
            - (TRUNK_SEGMENTS[2].static_lift_ft + seg_loss_dw_ft[2]) / FT_PER_PSI;
        node_age_hr[2] = node_age_hr[0] + seg_age_hr[2];
    }

    // South relay booster at Woodbury for Cottage Grove & Hastings
    let mut actual_south_ft = 0.0;
    if coalition.uses_south_booster() {
        let mut req_south_ft = ((params.target_node_psi - node_psi_hw[2]) * FT_PER_PSI
            + TRUNK_SEGMENTS[3].static_lift_ft
            + seg_loss_hw_ft[3])
            .max(0.0);
        if mask[4] {
            let need_hast = ((params.target_node_psi - node_psi_hw[2]) * FT_PER_PSI
                + TRUNK_SEGMENTS[3].static_lift_ft
                + seg_loss_hw_ft[3]
                + TRUNK_SEGMENTS[4].static_lift_ft
                + seg_loss_hw_ft[4])
                .max(0.0);
            req_south_ft = req_south_ft.max(need_hast);
        }
        actual_south_ft = if use_vfd_throttle {
            req_south_ft.min(design.south_booster_head_ft.max(0.0))
        } else {
            design.south_booster_head_ft.max(0.0)
        };

        // Node 3: Cottage Grove
        if mask[3] {
            node_psi_hw[3] = node_psi_hw[2]
                + (actual_south_ft - TRUNK_SEGMENTS[3].static_lift_ft - seg_loss_hw_ft[3])
                    / FT_PER_PSI;
            node_psi_dw[3] = node_psi_dw[2]
                + (actual_south_ft - TRUNK_SEGMENTS[3].static_lift_ft - seg_loss_dw_ft[3])
                    / FT_PER_PSI;
            node_age_hr[3] = node_age_hr[2] + seg_age_hr[3];
        }

        // Node 4: Hastings
        if mask[4] {
            node_psi_hw[4] = node_psi_hw[3]
                - (TRUNK_SEGMENTS[4].static_lift_ft + seg_loss_hw_ft[4]) / FT_PER_PSI;
            node_psi_dw[4] = node_psi_dw[3]
                - (TRUNK_SEGMENTS[4].static_lift_ft + seg_loss_dw_ft[4]) / FT_PER_PSI;
            node_age_hr[4] = node_age_hr[3] + seg_age_hr[4];
        }
    }

    let mut min_node_psi_hw = f64::INFINITY;
    let mut max_node_psi_hw = f64::NEG_INFINITY;
    let mut min_node_psi_dw = f64::INFINITY;
    let mut max_node_psi_dw = f64::NEG_INFINITY;
    let mut max_velocity_ft_s = 0.0_f64;
    let mut min_velocity_ft_s = f64::INFINITY;
    let mut max_node_age_hr = 0.0_f64;

    for i in 0..5 {
        if !mask[i] {
            continue;
        }
        min_node_psi_hw = min_node_psi_hw.min(node_psi_hw[i]);
        max_node_psi_hw = max_node_psi_hw.max(node_psi_hw[i]);
        min_node_psi_dw = min_node_psi_dw.min(node_psi_dw[i]);
        max_node_psi_dw = max_node_psi_dw.max(node_psi_dw[i]);
        max_velocity_ft_s = max_velocity_ft_s.max(seg_velocity_ft_s[i]);
        min_velocity_ft_s = min_velocity_ft_s.min(seg_velocity_ft_s[i]);
        max_node_age_hr = max_node_age_hr.max(node_age_hr[i]);
    }

    let main_kw =
        (seg_flow_mgd[0] * MGD_TO_GPM * actual_main_ft / 3_960.0) * 0.745_7 / params.wire_to_water_eff;
    let south_kw = if coalition.uses_south_booster() {
        (seg_flow_mgd[3] * MGD_TO_GPM * actual_south_ft / 3_960.0) * 0.745_7
            / params.wire_to_water_eff
    } else {
        0.0
    };

    TreeHydraulics {
        seg_flow_mgd,
        seg_velocity_ft_s,
        seg_loss_hw_ft,
        seg_loss_dw_ft,
        seg_age_hr,
        node_psi_hw,
        node_psi_dw,
        node_age_hr,
        min_node_psi_hw,
        max_node_psi_hw,
        min_node_psi_dw,
        max_node_psi_dw,
        max_velocity_ft_s,
        min_velocity_ft_s,
        max_node_age_hr,
        total_wire_kw: main_kw + south_kw,
    }
}

/// Build per-city flow arrays for average-day and backbone peak-day operation.
#[must_use]
pub fn coalition_city_flows(coalition: Coalition, peak_backbone_share: f64) -> ([f64; 5], [f64; 5]) {
    let mask = coalition.active_mask();
    let mut avg = [0.0; 5];
    let mut peak = [0.0; 5];
    for i in 0..5 {
        if mask[i] {
            avg[i] = EAST_METRO_CITIES[i].avg_demand_mgd;
            // Backbone always carries at least average-day base-load; on peak summer days
            // it carries `peak_backbone_share` of each city's peak demand (clamped >= avg).
            peak[i] = (EAST_METRO_CITIES[i].peak_demand_mgd * peak_backbone_share).max(avg[i]);
        }
    }
    (avg, peak)
}

/// Installed buried large-diameter transmission main unit cost ($/ft) at MN frost depth.
#[must_use]
pub fn trunk_pipe_cost_per_ft(diameter_in: f64, frost_depth_ft: f64) -> f64 {
    let depth_factor = 1.0 + 0.04 * (frost_depth_ft - 6.0).max(0.0);
    // Realistic 2026 Twin Cities large-diameter transmission main installed cost:
    // 18" ~$380/ft, 24" ~$540/ft, 36" ~$920/ft, 48" ~$1,390/ft, 54" ~$1,660/ft.
    (85.0 + 11.0 * diameter_in + 0.30 * diameter_in * diameter_in) * depth_factor
}

/// Complete capital & 20-year lifecycle NPV breakdown for a regional East Metro backbone.
#[derive(Debug, Clone, Copy)]
pub struct BackboneCosts {
    pub pipe_and_crossing_capex_m: f64,
    pub booster_capex_m: f64,
    pub corrosion_capex_m: f64,
    pub contingency_m: f64,
    /// McCarrons firm peak plant expansion capex ($M) when peak export exceeds +14 MGD free headroom.
    pub mccarrons_expansion_capex_m: f64,
    /// Local peak-shaving storage / ASR / polished peak-well capex ($M) for shaved summer peak.
    pub local_peak_shaving_capex_m: f64,
    /// Total upfront regional capital expenditure ($M).
    pub total_capex_m: f64,
    /// Peak-day MGD exported from SPRWS McCarrons.
    pub backbone_peak_mgd: f64,
    /// Peak-day MGD shaved locally via storage / polished peak wells.
    pub local_shaved_peak_mgd: f64,
    /// Annual booster pumping electricity ($M/yr).
    pub annual_energy_m: f64,
    /// Annual SPRWS wholesale commodity purchase ($M/yr).
    pub annual_wholesale_m: f64,
    /// Annual station & corrosion-control O&M ($M/yr).
    pub annual_om_m: f64,
    /// Total 20-year regional lifecycle NPV ($M).
    pub total_npv_m: f64,
    /// Standalone coalition 20-yr NPV low/high ($M) using verified `data/fixes.toml` capex.
    pub standalone_npv_low_m: f64,
    pub standalone_npv_high_m: f64,
}

/// Evaluate complete regional backbone costs vs. verified standalone coalition costs.
#[must_use]
pub fn eval_backbone_costs(
    params: &BackboneParams,
    coalition: Coalition,
    design: BackboneDesign,
) -> BackboneCosts {
    let mask = coalition.active_mask();
    let (avg_flows, peak_flows) = coalition_city_flows(coalition, design.peak_backbone_share);
    let peak_seg_flows = coalition.cumulative_segment_flows(peak_flows);

    let mut pipe_usd = 0.0;
    let mut crossing_m = 0.0;
    for i in 0..5 {
        if !mask[i] {
            continue;
        }
        let spec = TRUNK_SEGMENTS[i];
        let len_ft = spec.length_miles * 5_280.0;
        pipe_usd += len_ft * trunk_pipe_cost_per_ft(design.diameters_in[i], params.frost_burial_depth_ft);
        crossing_m += spec.crossing_adder_m;
    }
    let pipe_and_crossing_capex_m = pipe_usd / 1_000_000.0 + crossing_m;

    // Installed rated booster capex (main station + optional south relay station, N+1 firm).
    let mult = if params.n_plus_one_redundancy { 1.35 } else { 1.0 };
    let main_rated_kw = (peak_seg_flows[0] * MGD_TO_GPM * design.main_booster_head_ft.max(0.0)
        / 3_960.0)
        * 0.745_7
        / params.wire_to_water_eff;
    let mut booster_usd = 2_400_000.0 + 3_800.0 * main_rated_kw * mult;
    if coalition.uses_south_booster() {
        let south_rated_kw =
            (peak_seg_flows[3] * MGD_TO_GPM * design.south_booster_head_ft.max(0.0) / 3_960.0)
                * 0.745_7
                / params.wire_to_water_eff;
        booster_usd += 1_800_000.0 + 3_800.0 * south_rated_kw * mult;
    }
    let booster_capex_m = booster_usd / 1_000_000.0;

    let pop = coalition.total_population() as f64;
    let corrosion_capex_m = pop * params.corrosion_capex_usd_per_person / 1_000_000.0;
    let direct_conveyance_m = pipe_and_crossing_capex_m + booster_capex_m + corrosion_capex_m;
    let contingency_m = direct_conveyance_m * params.contingency_fraction;

    // McCarrons firm peak capacity accounting (no free expansion above +14 MGD!).
    let backbone_peak_mgd = peak_seg_flows[0];
    let total_peak_mgd = coalition.total_peak_mgd();
    let local_shaved_peak_mgd = (total_peak_mgd - backbone_peak_mgd).max(0.0);
    let mccarrons_needed_exp_mgd = (backbone_peak_mgd - MCCARRONS_FIRM_PEAK_HEADROOM_MGD).max(0.0);
    let mccarrons_expansion_capex_m = mccarrons_needed_exp_mgd * params.mccarrons_expansion_m_per_mgd;
    let local_peak_shaving_capex_m = local_shaved_peak_mgd * params.local_peak_shaving_m_per_mgd;

    let total_capex_m = direct_conveyance_m
        + contingency_m
        + mccarrons_expansion_capex_m
        + local_peak_shaving_capex_m;

    // 3-tier annual pumping energy curve (avg flow conserved: 0.70*0.85 + 0.25*1.25 + 0.05*1.85 = 1.0)
    let mut annual_kwh = 0.0;
    for (frac_yr, mult_flow) in [(0.70, 0.85), (0.25, 1.25), (0.05, 1.85)] {
        let mut tier_flows = [0.0; 5];
        for i in 0..5 {
            tier_flows[i] = (avg_flows[i] * mult_flow).min(peak_flows[i]);
        }
        let hyd = eval_tree_hydraulics(
            params,
            coalition,
            design,
            tier_flows,
            params.hw_c_new,
            params.dw_roughness_new_ft,
            NU_WATER_20C_FT2_S,
            params.sprws_supply_psi,
            true,
        );
        annual_kwh += hyd.total_wire_kw * (8_760.0 * frac_yr);
    }
    let annual_energy_m = annual_kwh * params.electricity_usd_per_kwh / 1_000_000.0;

    // Year-round SPRWS wholesale commodity volume (100% of average-day demand = 365 * total_avg_mgd).
    let annual_kgal = coalition.total_avg_mgd() * 365.0 * 1_000.0;
    let annual_wholesale_m = annual_kgal * params.wholesale_usd_per_kgal / 1_000_000.0;
    let annual_om_m = 0.02 * booster_capex_m
        + (pop * params.corrosion_om_usd_per_person_yr) / 1_000_000.0
        + 0.015 * local_peak_shaving_capex_m;

    let pv = params.pv_factor();
    let total_npv_m = total_capex_m + (annual_energy_m + annual_wholesale_m + annual_om_m) * pv;

    // Standalone coalition 20-year NPV using verified `data/fixes.toml` capex + standalone O&M.
    let (st_cap_lo, st_cap_hi) = coalition.standalone_capex_m();
    let st_annual_om_m = annual_kgal * params.standalone_om_usd_per_kgal / 1_000_000.0;
    let standalone_npv_low_m = st_cap_lo + st_annual_om_m * pv;
    let standalone_npv_high_m = st_cap_hi + st_annual_om_m * pv;

    BackboneCosts {
        pipe_and_crossing_capex_m,
        booster_capex_m,
        corrosion_capex_m,
        contingency_m,
        mccarrons_expansion_capex_m,
        local_peak_shaving_capex_m,
        total_capex_m,
        backbone_peak_mgd,
        local_shaved_peak_mgd,
        annual_energy_m,
        annual_wholesale_m,
        annual_om_m,
        total_npv_m,
        standalone_npv_low_m,
        standalone_npv_high_m,
    }
}
