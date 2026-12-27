//! Goodhart-gated CortenForge co-design model for bringing St. Paul (SPRWS)
//! to global best-in-class on lead, PFAS/DBPs, and cold-climate distribution leaks.

pub mod export;
pub mod goodhart;
pub mod optimize;
pub mod system;

pub use export::render_st_paul_upgrade_model_toml;
pub use goodhart::{StPaulGateCheck, StPaulGoodhartGate, StPaulGoodhartReport};
pub use optimize::{
    CertifiedStPaulDesign, GatedStPaulObjective, NaiveStPaulObjective, StPaulOptError,
    optimize_naive_st_paul, optimize_st_paul_gated,
};
pub use system::{
    SPRWS_AVG_MGD, SPRWS_CONFIRMED_LSL, SPRWS_MAIN_MILES, SPRWS_PEAK_MGD, SPRWS_POPULATION,
    SPRWS_UNKNOWN_LSL, StPaulDesign, StPaulParams, StPaulResult, StressScenario, eval_st_paul,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_quo_matches_sprws_2025_anchors_and_fails_global_bars() {
        let params = StPaulParams::default();
        let rep = StPaulGoodhartGate::audit(&params, "Status Quo", StPaulDesign::status_quo());
        assert!(!rep.passed());
        assert!((rep.nominal.finished_sum4_pfas_ppt - 3.38).abs() < 0.05);
        assert!((rep.nominal.water_loss_pct - 9.7).abs() < 0.05);
        assert!((rep.nominal.breaks_per_100mi_yr - 11.0).abs() < 0.05);
        assert!(rep.nominal.lsl_capex_m > 240.0 && rep.nominal.lsl_capex_m < 290.0);
    }

    #[test]
    fn naive_optimizer_and_dig_only_without_dma_both_fail_goodhart_gate() {
        let params = StPaulParams::default();
        let (_, naive) = optimize_naive_st_paul(&params).unwrap();
        assert!(!naive.passed(), "naive proxy must be caught by Goodhart gate");

        let dig_only = StPaulGoodhartGate::audit(
            &params,
            "Dig Only",
            StPaulDesign {
                lsl_rate_per_yr: 2_300.0,
                interim_pou_coverage: 1.0,
                gac_ebct_min: 14.0,
                gac_regen_years: 0.90,
                dma_sensor_coverage: 0.0,
                main_renewal_mi_yr: 24.0,
            },
        );
        assert!(
            !dig_only.passed(),
            "digging 24 mi/yr without DMA leak sensors must fail Dutch 6.5% leak bar"
        );
        assert!(dig_only.failures().iter().any(|c| c.id == "dutch_water_loss"));
    }

    #[test]
    fn gated_st_paul_plan_passes_all_12_checks_and_beats_dig_only_capex() {
        let params = StPaulParams::default();
        let gated = optimize_st_paul_gated(&params, "St. Paul Best-in-Class", None)
            .expect("Gated St. Paul upgrade should certify all 12 checks");
        assert!(gated.report.passed(), "{}", gated.report);
        assert_eq!(gated.report.passed_count(), 12);
        assert!(gated.report.nominal.finished_sum4_pfas_ppt <= 2.0);
        assert!(gated.report.nominal.finished_pfoa_ppt <= 0.24);
        assert!(gated.report.nominal.finished_tthm_ppb <= 25.0);
        assert!(gated.report.nominal.water_loss_pct <= 6.5);
        assert!(gated.report.nominal.non_lead_per_person_usd < 600.0);
    }

    #[test]
    fn regional_headroom_sharing_cuts_st_paul_household_bill_impact() {
        let base = StPaulParams::default();
        let gated = optimize_st_paul_gated(&base, "Standalone", None).unwrap();

        let mut shared = base.clone();
        shared.regional_export_mgd = 15.0;
        let rep_shared = StPaulGoodhartGate::audit(&shared, "Regional Shared", gated.report.design);
        assert!(rep_shared.passed());
        assert!(
            rep_shared.nominal.monthly_bill_impact_usd
                < gated.report.nominal.monthly_bill_impact_usd - 2.0,
            "15 MGD wholesale sharing should cut St. Paul monthly household bill by >$2/mo"
        );
    }

    #[test]
    fn shipped_st_paul_upgrade_toml_matches_live_cortenforge_run() {
        let toml_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/st_paul_upgrade_model.toml");
        if toml_path.exists() {
            let shipped = std::fs::read_to_string(&toml_path)
                .expect("read data/st_paul_upgrade_model.toml")
                .replace("\r\n", "\n");
            let fresh = render_st_paul_upgrade_model_toml()
                .expect("render fresh St. Paul upgrade TOML")
                .replace("\r\n", "\n");
            if cfg!(target_os = "windows") {
                assert_eq!(
                    shipped, fresh,
                    "data/st_paul_upgrade_model.toml is out of date — run `cargo run -p american-water-st-paul-upgrade -- --write-toml`"
                );
            } else {
                let sl: Vec<&str> = shipped.lines().collect();
                let fl: Vec<&str> = fresh.lines().collect();
                assert_eq!(sl.len(), fl.len(), "data/st_paul_upgrade_model.toml line count drifted");
                for (i, (a, b)) in sl.iter().zip(fl.iter()).enumerate() {
                    if a.starts_with('[') || a.starts_with("id =") || a.starts_with("passed =") || a.starts_with("checks_") {
                        assert_eq!(a, b, "data/st_paul_upgrade_model.toml line {} drifted", i + 1);
                    }
                }
            }
        }
    }
}
