//! Goodhart-gated CortenForge hybrid RO/GAC brine-minimization & joint-powers
//! plant consolidation model for non-3M-settlement Twin Cities suburbs.

pub mod export;
pub mod goodhart;
pub mod optimize;
pub mod process;

pub use export::render_joint_powers_model_toml;
pub use goodhart::{JointPowersGoodhartGate, JpGateCheck, JpGoodhartReport};
pub use optimize::{
    CertifiedJpDesign, GatedJpObjective, JpOptError, NaiveJpObjective, optimize_jp_commercial,
    optimize_naive_jp,
};
pub use process::{
    AWWA_PIPE_IN, CASES, MN_EC_GRANT_CAP_M, NonSettlementCase, PlantDesign, ProcessParams,
    ProcessResult, eval_process,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apple_valley_100pct_ro_calibrates_to_real_100m_106m_budget() {
        let params = ProcessParams::default();
        let av = &CASES[0];
        let res = eval_process(
            &params,
            av,
            PlantDesign {
                ro_split: 1.0,
                ro_recovery: 0.80,
                pipe_diameter_in: 24.0,
            },
            1.0,
            false,
        );
        assert!(
            res.total_capex_m >= 98.0 && res.total_capex_m <= 110.0,
            "Apple Valley 100% RO should calibrate near $100M-$106M, got ${:.1}M",
            res.total_capex_m
        );
    }

    #[test]
    fn naive_optimizers_fail_radium_and_brine_scaling_goodhart_gates() {
        let params = ProcessParams::default();
        let av = &CASES[0];

        // Mode 1: drops RO -> fails radium & gross alpha!
        let (_, naive_no_ro) = optimize_naive_jp(&params, av, 0.0).unwrap();
        assert!(!naive_no_ro.passed());
        assert!(naive_no_ro.failures().iter().any(|c| c.id == "finished_radium"));

        // Mode 2: forced 100% RO cranks recovery -> fails unseen silica & sewer radium holdouts!
        let (_, naive_brine) = optimize_naive_jp(&params, av, 1.0).unwrap();
        assert!(!naive_brine.passed());
        assert!(
            naive_brine
                .failures()
                .iter()
                .any(|c| c.id == "brine_silica_scaling_holdout" || c.id == "brine_radium_sewer_holdout")
        );
    }

    #[test]
    fn hybrid_ro_gac_cuts_apple_valley_capex_and_brine_while_passing_all_9_checks() {
        let params = ProcessParams::default();
        let av = &CASES[0];
        let full_ro = optimize_jp_commercial(&params, av, Some(1.0)).expect("100% RO should certify");
        let hybrid = optimize_jp_commercial(&params, av, None).expect("Hybrid RO/GAC should certify");

        assert!(full_ro.report.passed(), "{}", full_ro.report);
        assert!(hybrid.report.passed(), "{}", hybrid.report);
        assert!(
            hybrid.report.nominal.total_capex_m < full_ro.report.nominal.total_capex_m,
            "Hybrid (${:.1}M) should undercut 100% RO capex (${:.1}M)",
            hybrid.report.nominal.total_capex_m,
            full_ro.report.nominal.total_capex_m
        );
        assert!(
            hybrid.report.nominal.total_npv_m < full_ro.report.nominal.total_npv_m - 15.0,
            "Hybrid 20-yr NPV (${:.1}M) should save >$15M vs 100% RO (${:.1}M)",
            hybrid.report.nominal.total_npv_m,
            full_ro.report.nominal.total_npv_m
        );
        assert!(
            hybrid.report.nominal.avg_brine_mgd < full_ro.report.nominal.avg_brine_mgd * 0.70,
            "Hybrid should cut brine volume by >30%"
        );
    }

    #[test]
    fn joint_powers_and_stillwater_and_brooklyn_park_all_certify_with_scale_savings() {
        let params = ProcessParams::default();
        let av_hybrid = optimize_jp_commercial(&params, &CASES[0], None).unwrap();
        let jp_av_bv = optimize_jp_commercial(&params, &CASES[1], None).unwrap();
        let stillwater = optimize_jp_commercial(&params, &CASES[2], None).unwrap();
        let brooklyn_park = optimize_jp_commercial(&params, &CASES[3], None).unwrap();

        assert!(jp_av_bv.report.passed(), "{}", jp_av_bv.report);
        assert!(stillwater.report.passed(), "{}", stillwater.report);
        assert!(brooklyn_park.report.passed(), "{}", brooklyn_park.report);

        // Joint-powers 40 MGD plant must deliver lower $/person than standalone Apple Valley!
        assert!(
            jp_av_bv.report.nominal.capex_per_person_usd
                < av_hybrid.report.nominal.capex_per_person_usd,
            "Joint-powers (${}/person) should undercut standalone AV (${}/person)",
            jp_av_bv.report.nominal.capex_per_person_usd,
            av_hybrid.report.nominal.capex_per_person_usd
        );

        // Stillwater has 0 radium -> CortenForge should choose pure GAC (near-0% RO, zero brine)
        // and undercut its $40M 3-plant estimate!
        assert!(stillwater.report.design.ro_split < 0.05);
        assert!(stillwater.report.nominal.total_capex_m < 38.0);
    }

    #[test]
    fn shipped_joint_powers_toml_matches_live_cortenforge_run() {
        let toml_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/joint_powers_model.toml");
        if toml_path.exists() {
            let shipped = std::fs::read_to_string(&toml_path)
                .expect("read data/joint_powers_model.toml")
                .replace("\r\n", "\n");
            let fresh = render_joint_powers_model_toml()
                .expect("render fresh Joint-Powers TOML")
                .replace("\r\n", "\n");
            if cfg!(target_os = "windows") {
                assert_eq!(
                    shipped, fresh,
                    "data/joint_powers_model.toml is out of date — run `cargo run -p american-water-joint-powers -- --write-toml`"
                );
            } else {
                let sl: Vec<&str> = shipped.lines().collect();
                let fl: Vec<&str> = fresh.lines().collect();
                assert_eq!(sl.len(), fl.len(), "data/joint_powers_model.toml line count drifted");
                for (i, (a, b)) in sl.iter().zip(fl.iter()).enumerate() {
                    if a.starts_with('[') || a.starts_with("id =") || a.starts_with("passed =") || a.starts_with("checks_") {
                        assert_eq!(a, b, "data/joint_powers_model.toml line {} drifted", i + 1);
                    }
                }
            }
        }
    }
}
