//! Coupled physical, water-quality, distribution-leak, and lifecycle-cost model
//! for bringing St. Paul Regional Water Services (SPRWS) from "EPA legal" to
//! global best-in-class (Netherlands lead/TTHM/leak bars + Denmark 2 ppt PFAS bar)
//! while strictly obeying US EPA Surface Water Treatment Rule (SWTR) chloramine law.
//!
//! Verified primary anchors (`data/cities/st_paul.toml`, `data/standards.toml`,
//! `data/fixes.toml`, SPRWS 2026 Water Quality Report & Water Supply Plan):
//!   - 450,000 residents (~180,000 equivalent households) across 14 communities
//!   - 40 MGD avg / 70 MGD peak / 84 MGD firm / 112 MGD max at McCarrons (+44 MGD avg headroom)
//!   - Fall 2025 $250M McCarrons rebuild already online (lime softening, clarification, ozone)
//!   - 17,772 confirmed lead service lines + 6,084 unknown lines (Dec 4, 2025); ~$250M remaining
//!   - 2025 tap: 8.0 ppb lead (90th pct, 63.6 ppb peak), 3.38 ppt sum-PFAS (1.6 PFOA, 0.91 PFOS,
//!     0.87 PFHxS), 42.0 ppb TTHM, 29.4 ppb HAA5, 0.27 ppb peak anatoxin-a
//!   - Distribution grid: 1,200 mi water main (28% = 336 mi > 100 yrs old), ~9.7% 10-yr avg
//!     unaccounted-for water loss, ~11 breaks / 100 mi / yr, ~8 mi/yr baseline main renewal.

/// Verified SPRWS system constants.
pub const SPRWS_POPULATION: u64 = 450_000;
pub const SPRWS_EQ_HOUSEHOLDS: f64 = 180_000.0;
pub const SPRWS_AVG_MGD: f64 = 40.0;
pub const SPRWS_PEAK_MGD: f64 = 70.0;
pub const SPRWS_CONFIRMED_LSL: f64 = 17_772.0;
pub const SPRWS_UNKNOWN_LSL: f64 = 6_084.0;
pub const SPRWS_MAIN_MILES: f64 = 1_200.0;
pub const SPRWS_OVER_100YR_MILES: f64 = 336.0; // 28% of 1,200 mi
pub const SPRWS_BASELINE_RENEWAL_MI_YR: f64 = 8.0;
pub const SPRWS_BASELINE_LOSS_PCT: f64 = 9.7;
pub const SPRWS_BASELINE_BREAKS_PER_100MI: f64 = 11.0;

pub const MGD_TO_CFS: f64 = 1.547_228_6;
pub const MGD_TO_GPM: f64 = 694.444_444_4;
pub const FT_PER_PSI: f64 = 2.306_7;

/// Environmental and shock stress inputs (nominal vs. unseen out-of-distribution holdouts).
#[derive(Debug, Clone, Copy)]
pub struct StressScenario {
    /// Multiplier on raw Mississippi River / Chain of Lakes DOC & organic load (1.0 nominal; 1.40 drought/algae).
    pub doc_multiplier: f64,
    /// Multiplier on raw river PFAS concentration (1.0 nominal; 1.50 low-flow drought spike).
    pub pfas_multiplier: f64,
    /// Multiplier on raw algal toxin anatoxin-a peak (1.0 nominal; 2.00 severe summer bloom).
    pub algae_multiplier: f64,
    /// Winter kinetics slowdown on GAC adsorption (1.0 nominal; 1.15 cold-water mass-transfer penalty).
    pub winter_kinetics_mult: f64,
    /// Polar Vortex (-25 deg C) cast-iron main-break surge multiplier (1.0 nominal; 1.85 deep-freeze winter).
    pub freeze_break_mult: f64,
    /// Share of 6,084 unknown service lines that turn out to be lead (0.35 nominal; 0.55 unseen discovery shock).
    pub unknown_lead_fraction: f64,
}

impl StressScenario {
    #[must_use]
    pub const fn nominal() -> Self {
        Self {
            doc_multiplier: 1.0,
            pfas_multiplier: 1.0,
            algae_multiplier: 1.0,
            winter_kinetics_mult: 1.0,
            freeze_break_mult: 1.0,
            unknown_lead_fraction: 0.35,
        }
    }

    /// Unseen Holdout 1: Summer Mississippi River drought + cyanobacteria algae bloom
    /// (+40% DOC competing for GAC sites, +50% PFAS concentration, 2x anatoxin-a bloom).
    #[must_use]
    pub const fn summer_drought_algae() -> Self {
        Self {
            doc_multiplier: 1.40,
            pfas_multiplier: 1.50,
            algae_multiplier: 2.00,
            winter_kinetics_mult: 1.0,
            freeze_break_mult: 1.0,
            unknown_lead_fraction: 0.35,
        }
    }

    /// Unseen Holdout 2: -25 deg C Minnesota Polar Vortex winter main-break surge
    /// + cold-water GAC kinetics penalty.
    #[must_use]
    pub const fn polar_vortex_winter() -> Self {
        Self {
            doc_multiplier: 1.0,
            pfas_multiplier: 1.0,
            algae_multiplier: 1.0,
            winter_kinetics_mult: 1.15,
            freeze_break_mult: 1.85,
            unknown_lead_fraction: 0.35,
        }
    }

    /// Unseen Holdout 3: Higher-than-expected lead discovery in the 6,084 unknown lines (55% vs 35%).
    #[must_use]
    pub const fn unknown_lead_shock() -> Self {
        Self {
            doc_multiplier: 1.0,
            pfas_multiplier: 1.0,
            algae_multiplier: 1.0,
            winter_kinetics_mult: 1.0,
            freeze_break_mult: 1.0,
            unknown_lead_fraction: 0.55,
        }
    }
}

/// System engineering & economic parameters calibrated to SPRWS disclosures.
#[derive(Debug, Clone)]
pub struct StPaulParams {
    /// Verified 2025 raw/pre-polishing SPRWS levels (after fall-2025 ozone baseline).
    pub raw_pfoa_ppt: f64,
    pub raw_pfos_ppt: f64,
    pub raw_pfhxs_ppt: f64,
    pub post_ozone_tthm_ppb: f64,
    pub post_ozone_haa5_ppb: f64,
    pub pre_ozone_peak_anatoxin_ppb: f64,
    /// Ozone alone cuts anatoxin-a ~75% (still > 0.10 ppb in a 2x bloom without GAC!).
    pub ozone_anatoxin_removal: f64,
    /// Locked US EPA SWTR chloramine disinfectant residual (mg/L, legally required >= 0.5 mg/L).
    pub swtr_chloramine_mg_l: f64,
    /// Locked MN frost burial depth for renewed mains (ft, >= 7.5 ft).
    pub frost_burial_depth_ft: f64,
    /// Full lead service line replacement base cost ($/line, calibrated to SPRWS $250M / 17.8k).
    pub lsl_unit_cost_usd: f64,
    /// Unknown service line verification (hydrovac / records) cost ($/line).
    pub unknown_verify_usd: f64,
    /// Interim NSF-53 filter upfront + annual cartridge cost ($/home, $/home/yr).
    pub pou_upfront_usd: f64,
    pub pou_annual_usd: f64,
    /// Share of LSL replacement capital covered by state/federal LSLR grants (for net bill math).
    pub lsl_grant_share: f64,
    /// Post-filter GAC reactivation + makeup carbon cost ($/lb carbon).
    pub gac_regen_usd_per_lb: f64,
    /// Electricity tariff ($/kWh).
    pub electricity_usd_per_kwh: f64,
    /// Urban main replacement/lining average cost ($M/mile).
    pub main_renewal_m_per_mi: f64,
    /// DMA + acoustic leak sensor + pressure management installed capex ($/mile) & annual O&M ($/mile/yr).
    pub dma_capex_usd_per_mi: f64,
    pub dma_om_usd_per_mi_yr: f64,
    /// Variable production cost of treated water saved by cutting leaks ($/1,000 gal).
    pub marginal_water_cost_usd_per_kgal: f64,
    /// Average emergency main break repair cost ($/break).
    pub break_repair_usd: f64,
    /// Optional regional wholesale export volume (MGD avg) & net margin ($/kgal) from Phase 1 headroom.
    pub regional_export_mgd: f64,
    pub regional_net_margin_usd_per_kgal: f64,
    pub horizon_years: u32,
    pub real_discount_rate: f64,
}

impl Default for StPaulParams {
    fn default() -> Self {
        Self {
            raw_pfoa_ppt: 1.60,
            raw_pfos_ppt: 0.91,
            raw_pfhxs_ppt: 0.87,
            // Fall 2025 McCarrons ozone cuts pre-ozone 42.0 / 29.4 ppb by ~20% before post-filter GAC
            post_ozone_tthm_ppb: 33.6,
            post_ozone_haa5_ppb: 23.5,
            pre_ozone_peak_anatoxin_ppb: 0.27,
            ozone_anatoxin_removal: 0.75,
            swtr_chloramine_mg_l: 1.8, // US EPA SWTR requires detectable residual (cannot copy Dutch 0 mg/L)
            frost_burial_depth_ft: 8.0,
            lsl_unit_cost_usd: 13_800.0,
            unknown_verify_usd: 350.0,
            pou_upfront_usd: 120.0,
            pou_annual_usd: 90.0,
            lsl_grant_share: 0.50,
            gac_regen_usd_per_lb: 1.35,
            electricity_usd_per_kwh: 0.11,
            main_renewal_m_per_mi: 2.20,
            dma_capex_usd_per_mi: 22_000.0,
            dma_om_usd_per_mi_yr: 1_400.0,
            marginal_water_cost_usd_per_kgal: 0.75,
            break_repair_usd: 14_000.0,
            regional_export_mgd: 0.0,
            regional_net_margin_usd_per_kgal: 1.25, // $2.00/kgal wholesale - $0.75/kgal variable O&M
            horizon_years: 20,
            real_discount_rate: 0.035,
        }
    }
}

impl StPaulParams {
    #[must_use]
    pub fn pv_factor(&self) -> f64 {
        let n = f64::from(self.horizon_years);
        if self.real_discount_rate <= 0.0 {
            n
        } else {
            (1.0 - (1.0 + self.real_discount_rate).powf(-n)) / self.real_discount_rate
        }
    }

    #[must_use]
    pub fn crf(&self) -> f64 {
        1.0 / self.pv_factor()
    }
}

/// Six coupled co-design variables optimized by CortenForge `0.10.0`.
#[derive(Debug, Clone, Copy)]
pub struct StPaulDesign {
    /// Annual lead service line replacement capacity (lines/yr; 2026 plan is 2,249).
    pub lsl_rate_per_yr: f64,
    /// Interim NSF-53 filter coverage across remaining LSL homes during dig-out (`0.0..=1.0`).
    pub interim_pou_coverage: f64,
    /// Post-filter GAC polishing Empty Bed Contact Time at 70 MGD peak flow (`4.0..=20.0` min; 0.0 = status quo).
    pub gac_ebct_min: f64,
    /// Post-filter GAC thermal reactivation interval (`0.5..=4.0` years).
    pub gac_regen_years: f64,
    /// Share of 1,200-mi grid with District Metered Areas (DMAs) + acoustic leak sensors (`0.0..=1.0`).
    pub dma_sensor_coverage: f64,
    /// Annual renewal/relining of aging cast-iron mains (`4.0..=24.0` mi/yr; baseline 8.0).
    pub main_renewal_mi_yr: f64,
}

impl StPaulDesign {
    /// Status quo 2025/2026 baseline (before post-filter GAC polishing, DMA rollout, or accelerated LSL/mains).
    #[must_use]
    pub const fn status_quo() -> Self {
        Self {
            lsl_rate_per_yr: 1_400.0, // Slower long-run funding-constrained pace (~14 yr)
            interim_pou_coverage: 0.0,
            gac_ebct_min: 0.0, // Existing taste/odor filter cap only (saturated for PFAS)
            gac_regen_years: 4.0,
            dma_sensor_coverage: 0.0,
            main_renewal_mi_yr: SPRWS_BASELINE_RENEWAL_MI_YR,
        }
    }
}

/// Complete physical, health, leak, cost, and household-bill evaluation.
#[derive(Debug, Clone, Copy)]
pub struct StPaulResult {
    // Lead outcomes
    pub total_lead_lines: f64,
    pub lsl_completion_years: f64,
    pub unmitigated_lsl_home_years: f64,
    pub post_program_lead_90th_ppb: f64,
    // Plant water quality outcomes
    pub finished_pfoa_ppt: f64,
    pub finished_sum4_pfas_ppt: f64,
    pub finished_tthm_ppb: f64,
    pub finished_haa5_ppb: f64,
    pub finished_peak_anatoxin_ppb: f64,
    pub gac_bed_volumes_per_cycle: f64,
    // Distribution grid outcomes (at Year 10 modernization completion)
    pub water_loss_pct: f64,
    pub breaks_per_100mi_yr: f64,
    pub remaining_over_100yr_miles: f64,
    // Capital & 20-year NPV breakdown ($M)
    pub lsl_capex_m: f64,
    pub gac_capex_m: f64,
    pub leak_grid_capex_m: f64, // DMA + incremental main renewal above 8 mi/yr baseline
    pub total_program_capex_m: f64,
    pub non_lead_capex_m: f64,
    pub non_lead_per_person_usd: f64,
    pub total_per_person_usd: f64,
    pub annual_net_opex_m: f64,
    pub regional_offset_annual_m: f64,
    pub total_npv_m: f64, // Full societal NPV (includes baseline + upgrade renewal so naive cannot cheat!)
    pub incremental_net_npv_m: f64, // Incremental ratepayer NPV after LSLR grants & optional wholesale offset
    pub monthly_bill_impact_usd: f64, // Honest net ratepayer monthly bill delta per household
}

fn sigmoid(z: f64) -> f64 {
    1.0 / (1.0 + (-z.clamp(-40.0, 40.0)).exp())
}

#[must_use]
pub fn eval_st_paul(
    params: &StPaulParams,
    design: StPaulDesign,
    stress: StressScenario,
) -> StPaulResult {
    let lsl_rate = design.lsl_rate_per_yr.max(200.0);
    let pou = design.interim_pou_coverage.clamp(0.0, 1.0);
    let ebct = design.gac_ebct_min.max(0.0);
    let regen = design.gac_regen_years.clamp(0.35, 5.0);
    let dma = design.dma_sensor_coverage.clamp(0.0, 1.0);
    let renewal = design.main_renewal_mi_yr.clamp(2.0, 30.0);

    // ----------------------------------------------------------------- 1. Lead
    let total_lead_lines = SPRWS_CONFIRMED_LSL + SPRWS_UNKNOWN_LSL * stress.unknown_lead_fraction;
    let lsl_completion_years = total_lead_lines / lsl_rate;
    // Area under remaining-LSL triangle = 0.5 * N * T; certified NSF-53 filters cut ~78% of interim risk
    let unmitigated_lsl_home_years =
        0.5 * total_lead_lines * lsl_completion_years * (1.0 - 0.78 * pou);
    // EPA LCR/LCRI requires Tier-1 sampling at homes WITH lead service lines, so the
    // 90th percentile stays near ~8.0 ppb as long as significant LSLs remain at Year 10,
    // dropping to ~1.8 ppb (indoor brass/solder under orthophosphate) only upon full removal.
    let post_program_lead_90th_ppb = if lsl_completion_years <= 10.0 {
        1.8
    } else {
        1.8 + 6.2 * ((lsl_completion_years - 10.0) / 3.0).clamp(0.0, 1.0)
    };

    // Contractor-capacity surge premium above 2,500 lines/yr (realistic Twin Cities excavation market)
    let pace_mult = 1.0 + 0.08 * ((lsl_rate - 2_500.0).max(0.0) / 1_000.0).powi(2);
    let lsl_capex_m = (total_lead_lines * params.lsl_unit_cost_usd * pace_mult
        + SPRWS_UNKNOWN_LSL * params.unknown_verify_usd)
        / 1_000_000.0;

    // Present value of LSL capex spread uniformly across lsl_completion_years (discounted at r)
    let r = params.real_discount_rate;
    let t_lsl = lsl_completion_years;
    let lsl_annuity = if r > 0.0 {
        (1.0 - (1.0 + r).powf(-t_lsl)) / (r * t_lsl)
    } else {
        1.0
    };
    let lsl_pv_m = lsl_capex_m * lsl_annuity;

    // Interim NSF-53 filter program cost (upfront + annual cartridges while lines remain)
    let pou_pv_m = (pou * total_lead_lines * params.pou_upfront_usd
        + pou * 0.5 * total_lead_lines * t_lsl * params.pou_annual_usd * lsl_annuity)
        / 1_000_000.0;

    // --------------------------------------------------------- 2. McCarrons GAC
    let (finished_pfoa_ppt, finished_sum4_pfas_ppt, finished_tthm_ppb, finished_haa5_ppb, finished_peak_anatoxin_ppb, bv_cycle, gac_capex_m, gac_annual_opex_m) =
        if ebct < 0.1 {
            // Status quo: existing filter cap provides zero new PFAS/TOC polishing beyond fall-2025 ozone
            let pfoa = params.raw_pfoa_ppt * stress.pfas_multiplier;
            let pfos = params.raw_pfos_ppt * stress.pfas_multiplier;
            let pfhxs = params.raw_pfhxs_ppt * stress.pfas_multiplier;
            let tthm = params.post_ozone_tthm_ppb * (0.4 + 0.6 * stress.doc_multiplier);
            let haa5 = params.post_ozone_haa5_ppb * (0.4 + 0.6 * stress.doc_multiplier);
            let anatoxin = params.pre_ozone_peak_anatoxin_ppb
                * stress.algae_multiplier
                * (1.0 - params.ozone_anatoxin_removal);
            (pfoa, pfoa + pfos + pfhxs, tthm, haa5, anatoxin, 0.0, 0.0, 0.0)
        } else {
            let avg_ebct_min = ebct * (SPRWS_PEAK_MGD / SPRWS_AVG_MGD);
            let bv_cycle = (regen * 365.0 * 1_440.0) / avg_ebct_min;
            let eta_contact = 1.0 - (-ebct / 3.8).exp();
            let comp = stress.doc_multiplier * stress.winter_kinetics_mult;

            let bt_pfoa = sigmoid(3.8 * (bv_cycle / (52_000.0 / comp) - 1.0));
            let bt_pfos = sigmoid(3.8 * (bv_cycle / (64_000.0 / comp) - 1.0));
            let bt_pfhxs = sigmoid(3.8 * (bv_cycle / (34_000.0 / comp) - 1.0));
            let bt_toc = sigmoid(3.2 * (bv_cycle / (30_000.0 / comp) - 1.0));

            let rem_pfoa = (eta_contact * (0.97 - 0.85 * bt_pfoa)).clamp(0.0, 0.96);
            let rem_pfos = (eta_contact * (0.98 - 0.85 * bt_pfos)).clamp(0.0, 0.97);
            let rem_pfhxs = (eta_contact * (0.95 - 0.85 * bt_pfhxs)).clamp(0.0, 0.94);
            let rem_toc = (eta_contact * (0.62 - 0.48 * bt_toc)).clamp(0.0, 0.60);
            let rem_anatoxin = (eta_contact * (0.90 - 0.50 * bt_toc)).clamp(0.0, 0.88);

            let pfoa = params.raw_pfoa_ppt * stress.pfas_multiplier * (1.0 - rem_pfoa);
            let pfos = params.raw_pfos_ppt * stress.pfas_multiplier * (1.0 - rem_pfos);
            let pfhxs = params.raw_pfhxs_ppt * stress.pfas_multiplier * (1.0 - rem_pfhxs);
            let tthm = params.post_ozone_tthm_ppb
                * (0.4 + 0.6 * stress.doc_multiplier)
                * (1.0 - rem_toc);
            let haa5 = params.post_ozone_haa5_ppb
                * (0.4 + 0.6 * stress.doc_multiplier)
                * (1.0 - rem_toc);
            let anatoxin = params.pre_ozone_peak_anatoxin_ppb
                * stress.algae_multiplier
                * (1.0 - params.ozone_anatoxin_removal)
                * (1.0 - rem_anatoxin);

            // Contactor volume at 70 MGD peak design flow + 15% N+1 backwash/offline redundancy
            let gac_vol_ft3 = (SPRWS_PEAK_MGD * MGD_TO_CFS) * (ebct * 60.0) * 1.15;
            let gac_mass_lb = gac_vol_ft3 * 30.0; // bituminous GAC bulk density ~30 lb/ft3
            // Turnkey post-filter contactor capex (civil + stainless underdrains + tie-in + initial fill)
            let gac_capex_m = 16.0 + 3.4 * ebct;
            // Annual thermal reactivation + 12 psi low-head transfer pumping
            let regen_m = (gac_mass_lb / regen) * params.gac_regen_usd_per_lb / 1_000_000.0;
            let gac_kw = (SPRWS_AVG_MGD * MGD_TO_GPM * (12.0 * FT_PER_PSI) / 3_960.0) * 0.745_7 / 0.78;
            let gac_pwr_m = gac_kw * 8_760.0 * params.electricity_usd_per_kwh / 1_000_000.0;

            (
                pfoa,
                pfoa + pfos + pfhxs,
                tthm,
                haa5,
                anatoxin,
                bv_cycle,
                gac_capex_m,
                regen_m + gac_pwr_m,
            )
        };

    // --------------------------------------------------- 3. Distribution Leaks
    // 8.0 mi/yr of 90-year-old mains naturally cross the 100-year mark each year
    // (matching SPRWS's current ~8 mi/yr baseline replacement pace at steady state)
    let remaining_over_100yr_miles =
        (SPRWS_OVER_100YR_MILES + 10.0 * SPRWS_BASELINE_RENEWAL_MI_YR - 10.0 * renewal)
            .clamp(40.0, 480.0);
    let old_ratio = remaining_over_100yr_miles / SPRWS_OVER_100YR_MILES;

    // 9.7% baseline = 2.2% unavoidable/metering + 4.0% hidden leaks + 3.5% aging-main structural leaks
    let hidden_loss_pct = 4.0 * (1.0 - 0.68 * dma);
    let structural_loss_pct =
        3.5 * old_ratio * (1.0 - 0.35 * dma) * (1.0 + 0.35 * (stress.freeze_break_mult - 1.0));
    let water_loss_pct = 2.2 + hidden_loss_pct + structural_loss_pct;

    // 11.0 baseline = 3.2 non-age + 7.8 aging cast-iron breaks / 100 mi / yr
    let breaks_per_100mi_yr =
        3.2 + 7.8 * old_ratio * stress.freeze_break_mult * (1.0 - 0.15 * dma);

    // DMA instrumentation + 10-year main renewal capital (with MN frost depth multiplier)
    let depth_mult = 1.0 + 0.04 * (params.frost_burial_depth_ft - 6.0).max(0.0);
    let dma_capex_m = dma * SPRWS_MAIN_MILES * params.dma_capex_usd_per_mi / 1_000_000.0;
    let total_10yr_renewal_capex_m = 10.0 * renewal * params.main_renewal_m_per_mi * depth_mult;
    let baseline_10yr_renewal_capex_m =
        10.0 * SPRWS_BASELINE_RENEWAL_MI_YR * params.main_renewal_m_per_mi * depth_mult;
    let incremental_renewal_capex_m = (total_10yr_renewal_capex_m - baseline_10yr_renewal_capex_m).max(0.0);
    let leak_grid_capex_m = dma_capex_m + incremental_renewal_capex_m;

    let renewal_pv_10yr_factor = if r > 0.0 {
        (1.0 - (1.0 + r).powf(-10.0)) / (r * 10.0)
    } else {
        1.0
    };
    let dma_om_m = dma * SPRWS_MAIN_MILES * params.dma_om_usd_per_mi_yr / 1_000_000.0;

    // Annual savings from avoided water loss & avoided emergency main breaks
    let loss_saved_frac = ((SPRWS_BASELINE_LOSS_PCT - water_loss_pct) / 100.0).max(0.0);
    let saved_water_m =
        loss_saved_frac * SPRWS_AVG_MGD * 365.0 * 1_000.0 * params.marginal_water_cost_usd_per_kgal
            / 1_000_000.0;
    let breaks_saved =
        ((SPRWS_BASELINE_BREAKS_PER_100MI - breaks_per_100mi_yr) * (SPRWS_MAIN_MILES / 100.0))
            .max(0.0);
    let saved_breaks_m = breaks_saved * params.break_repair_usd / 1_000_000.0;

    // --------------------------------------------------- 4. Totals & Bill Math
    let total_program_capex_m = lsl_capex_m + gac_capex_m + leak_grid_capex_m;
    let non_lead_capex_m = gac_capex_m + leak_grid_capex_m;
    let non_lead_per_person_usd = (non_lead_capex_m * 1_000_000.0 / SPRWS_POPULATION as f64).round();
    let total_per_person_usd = (total_program_capex_m * 1_000_000.0 / SPRWS_POPULATION as f64).round();

    let annual_net_opex_m = gac_annual_opex_m + dma_om_m - saved_water_m - saved_breaks_m;
    let regional_offset_annual_m =
        params.regional_export_mgd * 365.0 * 1_000.0 * params.regional_net_margin_usd_per_kgal
            / 1_000_000.0;

    let pv_f = params.pv_factor();
    // Full societal NPV includes full 10-yr main renewal so the optimizer genuinely trades
    // main renewal vs. DMA sensors instead of treating baseline renewal as "free"
    let total_npv_m = lsl_pv_m
        + pou_pv_m
        + gac_capex_m
        + dma_capex_m
        + total_10yr_renewal_capex_m * renewal_pv_10yr_factor
        + annual_net_opex_m * pv_f;

    // Honest incremental net ratepayer NPV (after LSLR grants + optional regional wholesale offset)
    let net_lsl_pv_m = lsl_pv_m * (1.0 - params.lsl_grant_share);
    let incremental_net_npv_m = (net_lsl_pv_m
        + pou_pv_m
        + gac_capex_m
        + dma_capex_m
        + incremental_renewal_capex_m * renewal_pv_10yr_factor
        + (annual_net_opex_m - regional_offset_annual_m) * pv_f)
        .max(0.0);

    let annual_ratepayer_burden_m = incremental_net_npv_m * params.crf();
    let monthly_bill_impact_usd =
        (annual_ratepayer_burden_m * 1_000_000.0) / (SPRWS_EQ_HOUSEHOLDS * 12.0);

    StPaulResult {
        total_lead_lines,
        lsl_completion_years,
        unmitigated_lsl_home_years,
        post_program_lead_90th_ppb,
        finished_pfoa_ppt,
        finished_sum4_pfas_ppt,
        finished_tthm_ppb,
        finished_haa5_ppb,
        finished_peak_anatoxin_ppb,
        gac_bed_volumes_per_cycle: bv_cycle,
        water_loss_pct,
        breaks_per_100mi_yr,
        remaining_over_100yr_miles,
        lsl_capex_m,
        gac_capex_m,
        leak_grid_capex_m,
        total_program_capex_m,
        non_lead_capex_m,
        non_lead_per_person_usd,
        total_per_person_usd,
        annual_net_opex_m,
        regional_offset_annual_m,
        total_npv_m,
        incremental_net_npv_m,
        monthly_bill_impact_usd,
    }
}
