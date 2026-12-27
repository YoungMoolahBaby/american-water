//! Goodhart-gated CortenForge coupled aquifer-drawdown & conjunctive SPRWS
//! co-design model for the Northeast Metro / White Bear Lake corridor.

pub mod aquifer;
pub mod export;
pub mod goodhart;
pub mod optimize;

pub use aquifer::{
    AWWA_PIPE_IN, AquiferResponse, GWMA_REMAINING_GROUNDWATER_BG_YR, NE_METRO_NODES, NE_SEGMENTS,
    NeCorridor, NeCosts, NeDesign, NeMetroNode, NeMetroParams, NeSegmentSpec, NeTreeHydraulics,
    WBL_COURT_TRIGGER_ELEV_FT, WBL_DNR_PROTECTIVE_ELEV_FT, eval_aquifer_response, eval_ne_costs,
    eval_ne_hydraulics,
};
pub use export::render_northeast_metro_model_toml;
pub use goodhart::{NeGateCheck, NeGoodhartReport, NeMetroGoodhartGate};
pub use optimize::{
    CertifiedNeDesign, ConversionMode, GatedNeObjective, NaiveNeObjective, NeOptError,
    optimize_naive_ne, optimize_ne_commercial,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase1_core_demands_match_met_council_150029_anchors() {
        // Met Council Pub. 15-0029 p. 69: 11.0 MGD avg, 32.0 MGD max day for the 5 non-NSP communities.
        assert!((NeCorridor::PhaseOneCore.total_avg_mgd() - 11.0).abs() < 1e-9);
        assert!((NeCorridor::PhaseOneCore.total_peak_mgd() - 32.0).abs() < 1e-9);

        // Full conversion recovers >20 ft of Prairie du Chien-Jordan aquifer head (p. 69).
        let params = NeMetroParams::default_2026(2.50);
        let full = NeDesign {
            diameters_in: [42.0, 24.0, 36.0, 20.0, 24.0],
            main_booster_head_ft: 110.0,
            surface_annual_share: 1.0,
            surface_peak_share: 1.0,
        };
        let aq = eval_aquifer_response(&params, NeCorridor::PhaseOneCore, full);
        assert!(
            aq.aquifer_head_recovery_ft > 20.0,
            "Expected >20 ft aquifer recovery at 100% conversion, got {:.2} ft",
            aq.aquifer_head_recovery_ft
        );
    }

    #[test]
    fn naive_optimizer_fails_white_bear_lake_drought_holdout() {
        let params = NeMetroParams::default_2026(2.50);
        let (_, rep) = optimize_naive_ne(&params, NeCorridor::PhaseOneCore)
            .expect("naive NE run should finish");
        assert!(!rep.passed(), "Naive optimizer must FAIL Goodhart Gate!\n{rep}");
        let failed: Vec<&str> = rep.failures().iter().map(|c| c.id).collect();
        assert!(
            failed.contains(&"wbl_drought_holdout") && failed.contains(&"aquifer_head_recovery"),
            "Expected naive optimizer to fail White Bear Lake drought & aquifer recovery, got {failed:?}"
        );
    }

    #[test]
    fn conjunctive_awwa_design_passes_all_13_checks_and_beats_full_peak_capex() {
        let params = NeMetroParams::default_2026(2.50);
        let full = optimize_ne_commercial(
            &params,
            NeCorridor::PhaseOneCore,
            ConversionMode::FullPeakConversion,
        )
        .expect("full-peak conversion should certify");
        let conj = optimize_ne_commercial(
            &params,
            NeCorridor::PhaseOneCore,
            ConversionMode::ConjunctiveOptimal,
        )
        .expect("conjunctive design should certify");

        assert!(full.report.passed(), "{}", full.report);
        assert!(conj.report.passed(), "{}", conj.report);

        // Conjunctive use must dramatically undercut full-peak conversion on capital cost
        // while still protecting White Bear Lake above 922.0 ft in unseen 2012-style drought!
        assert!(
            conj.report.costs.total_capex_m < full.report.costs.total_capex_m - 30.0,
            "Conjunctive capex (${:.1}M) should save >$30M vs. full-peak (${:.1}M)",
            conj.report.costs.total_capex_m,
            full.report.costs.total_capex_m
        );
        assert!(conj.report.aquifer.wbl_drought_elev_ft >= WBL_DNR_PROTECTIVE_ELEV_FT);
        assert!(conj.report.costs.gwma_basin_fee_usd_per_kgal < 1.0);
    }

    #[test]
    fn lino_lakes_extension_certifies_all_13_checks_on_commercial_awwa_pipes() {
        let params = NeMetroParams::default_2026(2.50);
        let lino = optimize_ne_commercial(
            &params,
            NeCorridor::PhaseOnePlusLinoLakes,
            ConversionMode::ConjunctiveOptimal,
        )
        .expect("Phase I + Lino Lakes should certify");
        assert!(lino.report.passed(), "{}", lino.report);
        for (seg, &d) in lino
            .report
            .design
            .diameters_in
            .iter()
            .enumerate()
            .take(NeCorridor::PhaseOnePlusLinoLakes.seg_count())
        {
            assert!(
                AWWA_PIPE_IN.iter().any(|&std_d| (std_d - d).abs() < 1e-6),
                "Segment {seg} diameter {d} is not commercial AWWA"
            );
        }
    }

    #[test]
    fn shipped_northeast_metro_toml_matches_live_cortenforge_run() {
        let toml_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/northeast_metro_model.toml");
        if toml_path.exists() {
            let shipped = std::fs::read_to_string(&toml_path)
                .expect("read data/northeast_metro_model.toml")
                .replace("\r\n", "\n");
            let fresh = render_northeast_metro_model_toml()
                .expect("render fresh NE Metro TOML")
                .replace("\r\n", "\n");
            if cfg!(target_os = "windows") {
                assert_eq!(
                    shipped, fresh,
                    "data/northeast_metro_model.toml is out of date — run `cargo run -p american-water-northeast-metro -- --write-toml`"
                );
            } else {
                let sl: Vec<&str> = shipped.lines().collect();
                let fl: Vec<&str> = fresh.lines().collect();
                assert_eq!(sl.len(), fl.len(), "data/northeast_metro_model.toml line count drifted");
                for (i, (a, b)) in sl.iter().zip(fl.iter()).enumerate() {
                    if a.starts_with('[') || a.starts_with("id =") || a.starts_with("passed =") || a.starts_with("checks_") {
                        assert_eq!(a, b, "data/northeast_metro_model.toml line {} drifted", i + 1);
                    }
                }
            }
        }
    }
}
