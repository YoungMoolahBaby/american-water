//! Goodhart-gated CortenForge hydraulic and 20-year lifecycle NPV co-design model
//! for the South St. Paul <-> St. Paul Regional Water Services (SPRWS)
//! wholesale interconnection vs. standalone PFAS/radium treatment decision.

pub mod export;
pub mod goodhart;
pub mod optimize;
pub mod physics;

pub use export::{
    EXPORT_SWEEP_RATES, REFERENCE_WHOLESALE_USD_PER_KGAL, render_interconnect_model_toml,
};
pub use goodhart::{GateCheck, GoodhartGate, GoodhartReport, QualityPolicy};
pub use optimize::{
    AuditedRunResult, CertifiedDesign, GatedInterconnectObjective, GoodhartOptError,
    NaiveNpvObjective, NominalOnlyObjective, OptimizerEngine, WholesaleSweepRow,
    WholesaleSweepSummary, optimize_goodhart_commercial, optimize_goodhart_gated, optimize_naive,
    optimize_nominal_only, wholesale_breakeven_sweep,
};
pub use physics::{
    AWWA_C151_DIAMETERS_IN, BlendedQuality, CostBreakdown, DesignVars, FlowHydraulics, SiteParams,
    StandaloneBaseline, bracketing_awwa_c151, darcy_weisbach_head_loss_ft, eval_blended_quality,
    eval_costs, eval_flow_hydraulics, eval_standalone_baseline, hazen_williams_head_loss_ft,
    pipe_unit_cost_usd_per_ft,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::{MGD_TO_CFS, NU_WATER_4C_FT2_S, NU_WATER_20C_FT2_S};

    #[test]
    fn hazen_williams_and_darcy_weisbach_agree_on_ductile_iron() {
        let q_cfs = 5.0 * MGD_TO_CFS;
        let length_ft = 10_560.0;
        let d_ft = 20.0 / 12.0;

        let hf_hw = hazen_williams_head_loss_ft(q_cfs, length_ft, d_ft, 130.0);
        let hf_dw_summer =
            darcy_weisbach_head_loss_ft(q_cfs, length_ft, d_ft, 0.000_85, NU_WATER_20C_FT2_S);
        let hf_dw_winter =
            darcy_weisbach_head_loss_ft(q_cfs, length_ft, d_ft, 0.000_85, NU_WATER_4C_FT2_S);

        assert!(hf_hw > 18.0 && hf_hw < 30.0, "unexpected HW head loss: {hf_hw}");
        let rel_diff = (hf_hw - hf_dw_summer).abs() / hf_hw;
        assert!(
            rel_diff < 0.25,
            "HW ({hf_hw:.2} ft) and DW ({hf_dw_summer:.2} ft) diverged by {:.1}%",
            rel_diff * 100.0
        );
        assert!(
            hf_dw_winter > hf_dw_summer,
            "4C winter head loss ({hf_dw_winter:.3}) should exceed 20C summer ({hf_dw_summer:.3})"
        );
    }

    #[test]
    fn naive_optimizer_games_proxy_and_is_caught_by_goodhart_gate() {
        let site = SiteParams::south_st_paul(2.50);
        let naive = optimize_naive(&site, QualityPolicy::EpaLegal2029, OptimizerEngine::Adam)
            .expect("naive optimization should run");

        assert!(
            !naive.report.passed(),
            "Naive optimizer should NOT pass Goodhart Gate!\n{}",
            naive.report
        );
        let failed_ids: Vec<&str> = naive.report.failures().iter().map(|c| c.id).collect();
        assert!(
            failed_ids.contains(&"fire_aged_sag_pressure")
                && failed_ids.contains(&"peak_velocity_max")
                && failed_ids.contains(&"blended_pfoa"),
            "Expected naive optimizer to fail fire/scour/quality checks, failed: {failed_ids:?}"
        );
    }

    #[test]
    fn day1_nominal_optimizer_passes_code_but_is_caught_by_unseen_holdouts() {
        let site = SiteParams::south_st_paul(2.50);
        let nominal =
            optimize_nominal_only(&site, QualityPolicy::EpaLegal2029, OptimizerEngine::Adam)
                .expect("nominal-only optimization should run");

        // Must fail the independent Goodhart Gate specifically on unseen holdout stress scenarios!
        assert!(
            !nominal.report.passed(),
            "Day-1 nominal-only design should fail unseen Year-20/sag holdouts!\n{}",
            nominal.report
        );
        assert!(
            nominal.report.failures().iter().any(|c| c.is_holdout),
            "Expected at least one unseen [HOLDOUT] check failure, got:\n{}",
            nominal.report
        );
    }

    #[test]
    fn gated_adam_and_fd_gd_both_pass_unseen_holdouts_without_leakage() {
        let site = SiteParams::south_st_paul(2.50);

        let adam = optimize_goodhart_gated(
            &site,
            QualityPolicy::EpaLegal2029,
            OptimizerEngine::Adam,
            None,
        )
        .expect("Goodhart-gated Adam should pass all unseen holdouts");
        assert!(adam.report.passed(), "{}", adam.report);

        let fd = optimize_goodhart_gated(
            &site,
            QualityPolicy::EpaLegal2029,
            OptimizerEngine::FdGradientDescent,
            None,
        )
        .expect("Goodhart-gated FdGradientDescent should pass all unseen holdouts");
        assert!(fd.report.passed(), "{}", fd.report);

        let rel_npv = (adam.report.costs.total_npv_usd - fd.report.costs.total_npv_usd).abs()
            / adam.report.costs.total_npv_usd;
        assert!(
            rel_npv < 0.05,
            "Adam (${:.2}M) and FdGD (${:.2}M) diverged by {:.1}%",
            adam.report.costs.total_npv_usd / 1e6,
            fd.report.costs.total_npv_usd / 1e6,
            rel_npv * 100.0
        );
    }

    #[test]
    fn commercial_awwa_c151_snapping_certifies_real_pipe_sizes() {
        let site = SiteParams::south_st_paul(2.50);
        let certified = optimize_goodhart_commercial(
            &site,
            QualityPolicy::GlobalBestInClass,
            OptimizerEngine::Adam,
            None,
        )
        .expect("Commercial AWWA C151 design should certify under GlobalBestInClass");

        assert!(certified.is_commercial_awwa_size);
        assert!(certified.report.passed(), "{}", certified.report);
        assert!(
            AWWA_C151_DIAMETERS_IN
                .iter()
                .any(|&d| (d - certified.report.design.diameter_in).abs() < 1e-6),
            "Diameter {:.2} in is not a standard AWWA C151 nominal pipe size",
            certified.report.design.diameter_in
        );
        assert!(certified.report.quality.sum4_pfas_ppt <= 2.0);
        assert!(certified.report.stressed_npv_usd > certified.report.costs.total_npv_usd);
    }

    #[test]
    fn locked_integrity_floor_cannot_be_silently_bypassed() {
        let mut tampered = SiteParams::south_st_paul(2.50);
        tampered.frost_burial_depth_ft = 4.0;

        let err = optimize_goodhart_commercial(
            &tampered,
            QualityPolicy::EpaLegal2029,
            OptimizerEngine::Adam,
            None,
        )
        .expect_err("Goodhart Gate must reject shallow non-frost-depth pipe config");

        match err {
            GoodhartOptError::GateRejected(report) => {
                assert!(
                    report
                        .failures()
                        .iter()
                        .any(|c| c.id == "locked_integrity_floors"),
                    "Expected locked_integrity_floors failure"
                );
            }
            other => panic!("Expected GateRejected, got {other}"),
        }
    }

    #[test]
    fn wholesale_sweep_is_monotonic_and_finds_honest_breakeven() {
        let site = SiteParams::south_st_paul(2.50);
        let rates = [1.00, 1.50, 2.00, 3.00, 5.00, 6.72];

        let sweep = wholesale_breakeven_sweep(
            &site,
            QualityPolicy::GlobalBestInClass,
            &rates,
            Some(1.0),
        )
        .expect("100% SPRWS wholesale sweep should certify at all rates");

        assert!(sweep.rows.iter().all(|r| r.gate_passed));
        for pair in sweep.rows.windows(2) {
            assert!(
                pair[1].npv_m > pair[0].npv_m,
                "NPV should rise with wholesale rate: ${:.2}M @ ${:.2} vs ${:.2}M @ ${:.2}",
                pair[0].npv_m,
                pair[0].wholesale_usd_per_kgal,
                pair[1].npv_m,
                pair[1].wholesale_usd_per_kgal
            );
        }

        let retail_row = sweep.rows.last().unwrap();
        assert!(
            retail_row.vs_all_in_standalone_m > 30.0,
            "At retail tariff ($6.72/kgal), 100% interconnect should clearly exceed standalone all-in NPV"
        );
    }

    #[test]
    fn shipped_interconnect_toml_matches_live_cortenforge_run() {
        let toml_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/interconnect_model.toml");
        if toml_path.exists() {
            let shipped = std::fs::read_to_string(&toml_path)
                .expect("read data/interconnect_model.toml")
                .replace("\r\n", "\n");
            let fresh = render_interconnect_model_toml()
                .expect("render fresh TOML")
                .replace("\r\n", "\n");
            if cfg!(target_os = "windows") {
                assert_eq!(
                    shipped, fresh,
                    "data/interconnect_model.toml is out of date — run `cargo run -p american-water-interconnect -- --write-toml`"
                );
            } else {
                let sl: Vec<&str> = shipped.lines().collect();
                let fl: Vec<&str> = fresh.lines().collect();
                assert_eq!(sl.len(), fl.len(), "data/interconnect_model.toml line count drifted");
                for (i, (a, b)) in sl.iter().zip(fl.iter()).enumerate() {
                    if a.starts_with('[') || a.starts_with("id =") || a.starts_with("passed =") || a.starts_with("checks_") {
                        assert_eq!(a, b, "data/interconnect_model.toml line {} drifted", i + 1);
                    }
                }
            }
        }
    }
}
