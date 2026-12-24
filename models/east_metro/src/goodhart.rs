//! Independent out-of-distribution Goodhart Gate for the East Metro branching backbone.
//!
//! Audits any candidate [`BackboneDesign`] against Ten States pressures at every city
//! junction, unseen Year-20 roughness (`C = 100`), unseen `-10 psi` SPRWS summer sag +
//! `+20%` heatwave peak surge, unseen `4 deg C` Minnesota winter Darcy-Weisbach friction,
//! trunk scour & stagnation velocity bounds, transmission water age, **SPRWS McCarrons
//! 112 MGD structural peak ceiling (`<= 42 MGD` export)**, and locked MN frost-depth,
//! N+1 redundancy, and corrosion-control floors.

use std::fmt;

use crate::network::{
    BackboneCosts, BackboneDesign, BackboneParams, Coalition, MCCARRONS_AVG_HEADROOM_MGD,
    MCCARRONS_MAX_PEAK_HEADROOM_MGD, NU_WATER_4C_FT2_S, NU_WATER_20C_FT2_S, TreeHydraulics,
    coalition_city_flows, eval_backbone_costs, eval_tree_hydraulics,
};

#[derive(Debug, Clone)]
pub struct BackboneGateCheck {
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
pub struct BackboneGoodhartReport {
    pub coalition: Coalition,
    pub design: BackboneDesign,
    pub costs: BackboneCosts,
    /// Out-of-distribution economic stress NPV (+20% capex overrun & +40% electricity tariff, $M).
    pub stressed_npv_m: f64,
    pub avg_hyd: TreeHydraulics,
    pub peak_aged_hyd: TreeHydraulics,
    pub surge_sag_hyd: TreeHydraulics,
    pub winter_dw_hyd: TreeHydraulics,
    pub checks: Vec<BackboneGateCheck>,
}

impl BackboneGoodhartReport {
    #[must_use]
    pub fn passed(&self) -> bool {
        self.checks.iter().all(|c| c.passed)
    }

    #[must_use]
    pub fn passed_count(&self) -> usize {
        self.checks.iter().filter(|c| c.passed).count()
    }

    #[must_use]
    pub fn failures(&self) -> Vec<&BackboneGateCheck> {
        self.checks.iter().filter(|c| !c.passed).collect()
    }
}

impl fmt::Display for BackboneGoodhartReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let verdict = if self.passed() { "PASS" } else { "REJECTED" };
        writeln!(
            f,
            "East Metro Goodhart Gate: {verdict} ({}/{}) [{}]",
            self.passed_count(),
            self.checks.len(),
            self.coalition.label()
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

/// Independent East Metro Goodhart Gate auditor.
#[derive(Debug, Clone, Copy, Default)]
pub struct EastMetroGoodhartGate;

impl EastMetroGoodhartGate {
    #[must_use]
    pub fn audit(
        params: &BackboneParams,
        coalition: Coalition,
        design: BackboneDesign,
    ) -> BackboneGoodhartReport {
        let costs = eval_backbone_costs(params, coalition, design);
        let (avg_flows, peak_flows) = coalition_city_flows(coalition, design.peak_backbone_share);

        // Nominal average-day (new pipe, 20C, nominal supply)
        let avg_hyd = eval_tree_hydraulics(
            params,
            coalition,
            design,
            avg_flows,
            params.hw_c_new,
            params.dw_roughness_new_ft,
            NU_WATER_20C_FT2_S,
            params.sprws_supply_psi,
            true,
        );

        // Holdout 1: Year-20 degraded roughness (C=100) at peak backbone flow
        let peak_aged_hyd = eval_tree_hydraulics(
            params,
            coalition,
            design,
            peak_flows,
            params.hw_c_aged,
            params.dw_roughness_aged_ft,
            NU_WATER_20C_FT2_S,
            params.sprws_supply_psi,
            false,
        );

        // Holdout 2: Unseen +20% heatwave surge + -10 psi SPRWS summer supply sag at Year-20 C=100
        let mut surge_flows = [0.0; 5];
        for i in 0..5 {
            surge_flows[i] = peak_flows[i] * 1.20;
        }
        let surge_sag_hyd = eval_tree_hydraulics(
            params,
            coalition,
            design,
            surge_flows,
            params.hw_c_aged,
            params.dw_roughness_aged_ft,
            NU_WATER_20C_FT2_S,
            params.sprws_supply_psi - 10.0,
            false,
        );

        // Holdout 3: Unseen 4 deg C Minnesota winter water Darcy-Weisbach cross-check
        let winter_dw_hyd = eval_tree_hydraulics(
            params,
            coalition,
            design,
            peak_flows,
            params.hw_c_aged,
            params.dw_roughness_aged_ft,
            NU_WATER_4C_FT2_S,
            params.sprws_supply_psi,
            false,
        );

        let mut checks = Vec::with_capacity(11);

        // 1. Nominal avg-day delivery pressure across all coalition cities >= 48 psi
        checks.push(check_ge(
            "avg_node_pressure",
            "Min city avg-day delivery pressure",
            false,
            avg_hyd.min_node_psi_hw,
            48.0,
            "psi",
            "Normal working pressure across every active East Metro junction",
        ));

        // 2. Unseen Year-20 (C=100) peak-day min city pressure >= 35 psi
        checks.push(check_ge(
            "peak_aged_node_pressure",
            "Year-20 (C=100) min peak pressure",
            true,
            peak_aged_hyd.min_node_psi_hw,
            35.0,
            "psi",
            "Ten States working pressure floor across all nodes after 20 yr aging",
        ));

        // 3. Unseen +20% dry-summer surge + -10 psi SPRWS sag min pressure >= 20 psi
        checks.push(check_ge(
            "surge_sag_node_pressure",
            "+20% surge & -10 psi sag min pressure",
            true,
            surge_sag_hyd.min_node_psi_hw,
            20.0,
            "psi",
            "Ten States absolute emergency floor across farthest downstream city",
        ));

        // 4. Unseen 4 deg C winter Darcy-Weisbach min pressure >= 35 psi
        checks.push(check_ge(
            "winter_dw_node_pressure",
            "4C winter Darcy-Weisbach min pressure",
            true,
            winter_dw_hyd.min_node_psi_dw,
            35.0,
            "psi",
            "Independent Swamee-Jain check at MN 4C water viscosity",
        ));

        // 5. Ten States maximum working pressure cap (<= 115 psi max at any delivery junction)
        let max_junction_psi = peak_aged_hyd
            .max_node_psi_hw
            .max(winter_dw_hyd.max_node_psi_dw);
        checks.push(check_le(
            "max_node_pressure_cap",
            "Max city junction working pressure",
            false,
            max_junction_psi,
            115.0,
            "psi",
            "Prevents over-pressurization, main breaks, and wasted booster head",
        ));

        // 5. Peak trunk velocity <= 5.5 ft/s (large transmission main scour/surge ceiling)
        checks.push(check_le(
            "peak_trunk_velocity",
            "Max trunk peak-day velocity",
            false,
            peak_aged_hyd.max_velocity_ft_s,
            5.5,
            "ft/s",
            "Prevents water hammer & scale stripping across large transmission mains",
        ));

        // 6. Average-day minimum velocity >= 0.75 ft/s across every active branch
        checks.push(check_ge(
            "avg_branch_velocity",
            "Min branch anti-stagnation velocity",
            false,
            avg_hyd.min_velocity_ft_s,
            0.75,
            "ft/s",
            "Prevents sediment drop-out in every regional trunk and branch",
        ));

        // 7. Max terminal water age <= 36 hr across up to 22.5-mile regional tree
        checks.push(check_le(
            "terminal_water_age",
            "Max terminal city water age",
            false,
            avg_hyd.max_node_age_hr,
            36.0,
            "hr",
            "Keeps chloramine residual intact to farthest East Metro delivery point",
        ));

        // 8. SPRWS McCarrons average-day firm headroom gate (<= 44 MGD)
        checks.push(check_le(
            "mccarrons_avg_headroom",
            "McCarrons avg-day headroom budget",
            false,
            coalition.total_avg_mgd(),
            MCCARRONS_AVG_HEADROOM_MGD,
            "MGD",
            "Fits inside McCarrons's verified 44 MGD idle average firm headroom",
        ));

        // 9. SPRWS McCarrons structural max peak headroom gate (<= 42 MGD export; 112 MGD plant max)
        checks.push(check_le(
            "mccarrons_max_peak_ceiling",
            "McCarrons 112 MGD structural ceiling",
            false,
            costs.backbone_peak_mgd,
            MCCARRONS_MAX_PEAK_HEADROOM_MGD,
            "MGD",
            "Cannot exceed McCarrons 112 MGD structural max (+42 MGD above 70 MGD peak)",
        ));

        // 10. Peak-day export at least covers average-day base-load (no hidden under-delivery)
        checks.push(check_ge(
            "baseload_peak_continuity",
            "Peak export >= avg base-load",
            false,
            costs.backbone_peak_mgd,
            coalition.total_avg_mgd(),
            "MGD",
            "Regional backbone never drops below year-round base-load supply on peak days",
        ));

        // 11. Locked MN frost-depth, N+1 redundancy & corrosion-control floor
        let integrity_ok = params.frost_burial_depth_ft >= 7.5
            && params.n_plus_one_redundancy
            && params.corrosion_capex_usd_per_person >= 35.0
            && params.corrosion_om_usd_per_person_yr >= 2.5;
        checks.push(BackboneGateCheck {
            id: "locked_integrity_floors",
            name: "MN frost depth, N+1 & corrosion floor",
            is_holdout: false,
            actual: if integrity_ok { 1.0 } else { 0.0 },
            threshold: 1.0,
            op: ">=",
            unit: "flag",
            passed: integrity_ok,
            note: if integrity_ok {
                format!(
                    "{:.1} ft cover, N+1 boosters, ${:.1}M regional corrosion control locked",
                    params.frost_burial_depth_ft, costs.corrosion_capex_m
                )
            } else {
                "Violated locked MN frost-depth, N+1, or regional corrosion-control floor".to_owned()
            },
        });

        // Out-of-distribution economic stress: +20% capital overrun & +40% electricity tariff
        let mut stressed_params = params.clone();
        stressed_params.electricity_usd_per_kwh *= 1.40;
        let sc = eval_backbone_costs(&stressed_params, coalition, design);
        let stressed_npv_m = sc.total_capex_m * 1.20 + (sc.total_npv_m - sc.total_capex_m);

        BackboneGoodhartReport {
            coalition,
            design,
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
) -> BackboneGateCheck {
    let passed = actual.is_finite() && actual >= threshold;
    let margin = actual - threshold;
    let note = if passed {
        format!("+{margin:.2} {unit} margin; {rationale}")
    } else {
        format!("SHORT by {:.2} {unit}; {rationale}", -margin)
    };
    BackboneGateCheck {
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
) -> BackboneGateCheck {
    let passed = actual.is_finite() && actual <= threshold;
    let margin = threshold - actual;
    let note = if passed {
        format!("{margin:.2} {unit} headroom; {rationale}")
    } else {
        format!("OVER by {:.2} {unit}; {rationale}", -margin)
    };
    BackboneGateCheck {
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
