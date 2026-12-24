//! Independent out-of-distribution Goodhart Gate for the Northeast Metro
//! coupled White Bear Lake aquifer-drawdown & conjunctive SPRWS backbone.

use std::fmt;

use crate::aquifer::{
    AquiferResponse, MCCARRONS_AVG_HEADROOM_MGD, MCCARRONS_MAX_PEAK_HEADROOM_MGD, NU_WATER_4C_FT2_S,
    NU_WATER_20C_FT2_S, NeCorridor, NeCosts, NeDesign, NeMetroParams, NeTreeHydraulics,
    WBL_COURT_TRIGGER_ELEV_FT, WBL_DNR_PROTECTIVE_ELEV_FT, corridor_flows, eval_aquifer_response,
    eval_ne_costs, eval_ne_hydraulics,
};

#[derive(Debug, Clone)]
pub struct NeGateCheck {
    pub id: &'static str,
    pub name: &'static str,
    pub is_holdout: bool,
    pub actual: f64,
    pub threshold: f64,
    pub op: &'static str,
    pub unit: &'static str,
    pub passed: bool,
    pub note: String,
}

#[derive(Debug, Clone)]
pub struct NeGoodhartReport {
    pub corridor: NeCorridor,
    pub design: NeDesign,
    pub aquifer: AquiferResponse,
    pub costs: NeCosts,
    /// Out-of-distribution economic stress NPV (+20% capex overrun & +40% electricity tariff, $M).
    pub stressed_npv_m: f64,
    pub avg_hyd: NeTreeHydraulics,
    pub peak_aged_hyd: NeTreeHydraulics,
    pub surge_sag_hyd: NeTreeHydraulics,
    pub winter_dw_hyd: NeTreeHydraulics,
    pub checks: Vec<NeGateCheck>,
}

impl NeGoodhartReport {
    #[must_use]
    pub fn passed(&self) -> bool {
        self.checks.iter().all(|c| c.passed)
    }

    #[must_use]
    pub fn passed_count(&self) -> usize {
        self.checks.iter().filter(|c| c.passed).count()
    }

    #[must_use]
    pub fn failures(&self) -> Vec<&NeGateCheck> {
        self.checks.iter().filter(|c| !c.passed).collect()
    }
}

impl fmt::Display for NeGoodhartReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let v = if self.passed() { "PASS" } else { "REJECTED" };
        writeln!(
            f,
            "Northeast Metro Goodhart Gate: {v} ({}/{}) [{}]",
            self.passed_count(),
            self.checks.len(),
            self.corridor.label()
        )?;
        for c in &self.checks {
            let st = if c.passed { "PASS" } else { "FAIL" };
            let tag = if c.is_holdout { "[HOLDOUT]" } else { "[CODE]   " };
            writeln!(
                f,
                "  [{st}] {tag} {:<38} actual={:>7.2} {} {} {:>6.2} {}  ({})",
                c.name, c.actual, c.unit, c.op, c.threshold, c.unit, c.note
            )?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct NeMetroGoodhartGate;

impl NeMetroGoodhartGate {
    #[must_use]
    pub fn audit(
        params: &NeMetroParams,
        corridor: NeCorridor,
        design: NeDesign,
    ) -> NeGoodhartReport {
        let aquifer = eval_aquifer_response(params, corridor, design);
        let costs = eval_ne_costs(params, corridor, design);
        let (avg_flows, peak_flows) = corridor_flows(corridor, design);

        let avg_hyd = eval_ne_hydraulics(
            params,
            corridor,
            design,
            avg_flows,
            params.hw_c_new,
            params.dw_roughness_new_ft,
            NU_WATER_20C_FT2_S,
            params.sprws_supply_psi,
            true,
        );
        let peak_aged_hyd = eval_ne_hydraulics(
            params,
            corridor,
            design,
            peak_flows,
            params.hw_c_aged,
            params.dw_roughness_aged_ft,
            NU_WATER_20C_FT2_S,
            params.sprws_supply_psi,
            false,
        );
        let mut surge_flows = [0.0; 5];
        for i in 0..5 {
            surge_flows[i] = peak_flows[i] * 1.20;
        }
        let surge_sag_hyd = eval_ne_hydraulics(
            params,
            corridor,
            design,
            surge_flows,
            params.hw_c_aged,
            params.dw_roughness_aged_ft,
            NU_WATER_20C_FT2_S,
            params.sprws_supply_psi - 10.0,
            false,
        );
        let winter_dw_hyd = eval_ne_hydraulics(
            params,
            corridor,
            design,
            peak_flows,
            params.hw_c_aged,
            params.dw_roughness_aged_ft,
            NU_WATER_4C_FT2_S,
            params.sprws_supply_psi,
            false,
        );

        let mut checks = Vec::with_capacity(13);

        // 1. White Bear Lake normal-year court irrigation-ban trigger (>= 923.5 ft MSL)
        checks.push(check_ge(
            "wbl_normal_elevation",
            "White Bear Lake normal-year elevation",
            false,
            aquifer.wbl_normal_elev_ft,
            WBL_COURT_TRIGGER_ELEV_FT,
            "ft",
            "Keeps White Bear Lake above 923.5 ft court irrigation-ban trigger",
        ));

        // 2. Unseen 2012-style multi-year drought holdout (>= 922.0 ft DNR protective elevation!)
        checks.push(check_ge(
            "wbl_drought_holdout",
            "2012-drought White Bear Lake elevation",
            true,
            aquifer.wbl_drought_elev_ft,
            WBL_DNR_PROTECTIVE_ELEV_FT,
            "ft",
            "Unseen -2.4 ft drought holdout must hold above 922.0 ft DNR protective floor",
        ));

        // 3. Prairie du Chien-Jordan aquifer head recovery (>= 15.0 ft in cone of depression)
        checks.push(check_ge(
            "aquifer_head_recovery",
            "Prairie du Chien-Jordan head recovery",
            false,
            aquifer.aquifer_head_recovery_ft,
            15.0,
            "ft",
            "Substantial aquifer recovery (Met Council 15-0029 target >20 ft at full switch)",
        ));

        // 4. Normal average-day delivery pressure >= 48 psi
        checks.push(check_ge(
            "avg_node_pressure",
            "Min city avg-day delivery pressure",
            false,
            avg_hyd.min_node_psi_hw,
            48.0,
            "psi",
            "Ten States normal working pressure across all NE Metro junctions",
        ));

        // 5. Unseen Year-20 (C=100) peak delivery pressure >= 35 psi
        checks.push(check_ge(
            "peak_aged_pressure",
            "Year-20 (C=100) min peak pressure",
            true,
            peak_aged_hyd.min_node_psi_hw,
            35.0,
            "psi",
            "Ten States working pressure floor after 20 yr roughness decay",
        ));

        // 6. Unseen +20% surge & -10 psi SPRWS sag min pressure >= 20 psi
        checks.push(check_ge(
            "surge_sag_pressure",
            "+20% surge & -10 psi sag min pressure",
            true,
            surge_sag_hyd.min_node_psi_hw,
            20.0,
            "psi",
            "Ten States emergency floor at farthest downstream city",
        ));

        // 7. Unseen 4 deg C winter Darcy-Weisbach min pressure >= 35 psi
        checks.push(check_ge(
            "winter_dw_pressure",
            "4C winter Darcy-Weisbach min pressure",
            true,
            winter_dw_hyd.min_node_psi_dw,
            35.0,
            "psi",
            "Independent Swamee-Jain friction check at MN 4C water viscosity",
        ));

        // 8. Ten States max working pressure cap <= 115 psi
        let max_psi = peak_aged_hyd
            .max_node_psi_hw
            .max(winter_dw_hyd.max_node_psi_dw);
        checks.push(check_le(
            "max_node_pressure_cap",
            "Max city junction working pressure",
            false,
            max_psi,
            115.0,
            "psi",
            "Prevents over-pressurization, main breaks, and wasted booster head",
        ));

        // 9. Peak trunk scour velocity cap <= 5.5 ft/s
        checks.push(check_le(
            "peak_trunk_velocity",
            "Max trunk peak-day velocity",
            false,
            peak_aged_hyd.max_velocity_ft_s,
            5.5,
            "ft/s",
            "Prevents water hammer & scale stripping in regional trunks",
        ));

        // 10. Min average-day velocity >= 0.75 ft/s (anti-stagnation)
        checks.push(check_ge(
            "avg_branch_velocity",
            "Min branch anti-stagnation velocity",
            false,
            avg_hyd.min_velocity_ft_s,
            0.75,
            "ft/s",
            "Prevents sediment drop-out in oversized or under-utilized branches",
        ));

        // 11. Terminal water age <= 36 hr
        checks.push(check_le(
            "terminal_water_age",
            "Max terminal city water age",
            false,
            avg_hyd.max_node_age_hr,
            36.0,
            "hr",
            "Preserves chloramine residual across Vadnais -> WBL -> Lino Lakes tree",
        ));

        // 12. SPRWS McCarrons avg & structural max peak headroom gates
        let avg_export_mgd = corridor.total_avg_mgd() * design.surface_annual_share.clamp(0.0, 1.0);
        let mc_ok = avg_export_mgd <= MCCARRONS_AVG_HEADROOM_MGD
            && costs.backbone_peak_mgd <= MCCARRONS_MAX_PEAK_HEADROOM_MGD;
        checks.push(NeGateCheck {
            id: "mccarrons_capacity_gate",
            name: "McCarrons avg & 112 MGD peak ceiling",
            is_holdout: false,
            actual: costs.backbone_peak_mgd,
            threshold: MCCARRONS_MAX_PEAK_HEADROOM_MGD,
            op: "<=",
            unit: "MGD",
            passed: mc_ok,
            note: format!(
                "Avg export {:.1}/44 MGD; peak export {:.1}/42 MGD max (+14 MGD free firm headroom)",
                avg_export_mgd, costs.backbone_peak_mgd
            ),
        });

        // 13. Locked MN frost depth, N+1 redundancy & corrosion-control floor
        let integrity_ok = params.frost_burial_depth_ft >= 7.5
            && params.n_plus_one_redundancy
            && params.corrosion_capex_usd_per_person >= 35.0
            && params.corrosion_om_usd_per_person_yr >= 2.5;
        checks.push(NeGateCheck {
            id: "locked_integrity_floors",
            name: "MN frost depth, N+1 & corrosion floor",
            is_holdout: false,
            actual: if integrity_ok { 1.0 } else { 0.0 },
            threshold: 1.0,
            op: ">=",
            unit: "flag",
            passed: integrity_ok,
            note: format!(
                "{:.1} ft cover, N+1 boosters, ${:.1}M corrosion control locked",
                params.frost_burial_depth_ft, costs.corrosion_capex_m
            ),
        });

        let mut sp = params.clone();
        sp.electricity_usd_per_kwh *= 1.40;
        let sc = eval_ne_costs(&sp, corridor, design);
        let stressed_npv_m = sc.total_capex_m * 1.20 + (sc.total_npv_m - sc.total_capex_m);

        NeGoodhartReport {
            corridor,
            design,
            aquifer,
            costs,
            stressed_npv_m,
            avg_hyd,
            peak_aged_hyd,
            surge_sag_hyd,
            winter_dw_hyd,
            checks,
        }
    }
}

fn check_ge(
    id: &'static str,
    name: &'static str,
    is_holdout: bool,
    actual: f64,
    threshold: f64,
    unit: &'static str,
    rationale: &str,
) -> NeGateCheck {
    let passed = actual.is_finite() && actual >= threshold;
    let margin = actual - threshold;
    let note = if passed {
        format!("+{margin:.2} {unit} margin; {rationale}")
    } else {
        format!("SHORT by {:.2} {unit}; {rationale}", -margin)
    };
    NeGateCheck {
        id,
        name,
        is_holdout,
        actual,
        threshold,
        op: ">=",
        unit,
        passed,
        note,
    }
}

fn check_le(
    id: &'static str,
    name: &'static str,
    is_holdout: bool,
    actual: f64,
    threshold: f64,
    unit: &'static str,
    rationale: &str,
) -> NeGateCheck {
    let passed = actual.is_finite() && actual <= threshold;
    let margin = threshold - actual;
    let note = if passed {
        format!("{margin:.2} {unit} headroom; {rationale}")
    } else {
        format!("OVER by {:.2} {unit}; {rationale}", -margin)
    };
    NeGateCheck {
        id,
        name,
        is_holdout,
        actual,
        threshold,
        op: "<=",
        unit,
        passed,
        note,
    }
}
