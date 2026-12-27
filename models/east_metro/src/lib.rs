//! Goodhart-gated CortenForge multi-city branching backbone model for the
//! East Metro 3M PFAS plume (SPRWS McCarrons -> Oakdale, Lake Elmo, Woodbury,
//! Cottage Grove, and Hastings).

pub mod export;
pub mod goodhart;
pub mod network;
pub mod optimize;

pub use export::render_east_metro_model_toml;
pub use goodhart::{BackboneGateCheck, BackboneGoodhartReport, EastMetroGoodhartGate};
pub use network::{
    AWWA_TRUNK_DIAMETERS_IN, BackboneCosts, BackboneDesign, BackboneParams, CityIdx, CityNode,
    Coalition, EAST_METRO_CITIES, MCCARRONS_AVG_HEADROOM_MGD, MCCARRONS_FIRM_PEAK_HEADROOM_MGD,
    MCCARRONS_MAX_PEAK_HEADROOM_MGD, TRUNK_SEGMENTS, TreeHydraulics, eval_backbone_costs,
    eval_tree_hydraulics,
};
pub use optimize::{
    BackboneOptError, CertifiedBackbone, CoalitionTariffSummary, GatedBackboneObjective,
    NaiveBackboneObjective, analyze_coalition, optimize_east_metro_commercial,
    optimize_naive_backbone,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tree_flow_conservation_matches_verified_east_metro_totals() {
        assert_eq!(Coalition::FullFiveCity.total_population(), 194_882);
        let (lo, hi) = Coalition::FullFiveCity.standalone_capex_m();
        assert!((lo - 545.86).abs() < 0.01, "expected $545.86M low, got {lo}");
        assert!((hi - 646.86).abs() < 0.01, "expected $646.86M high, got {hi}");

        let flows = [3.5, 1.9, 10.5, 5.2, 2.7];
        let segs = Coalition::FullFiveCity.cumulative_segment_flows(flows);
        // Seg 0 carries all 5 cities = 23.8 MGD
        assert!((segs[0] - 23.8).abs() < 1e-9);
        // Seg 1 carries Lake Elmo only = 1.9 MGD
        assert!((segs[1] - 1.9).abs() < 1e-9);
        // Seg 2 carries Woodbury + Cottage Grove + Hastings = 18.4 MGD
        assert!((segs[2] - 18.4).abs() < 1e-9);
        // Seg 3 carries Cottage Grove + Hastings = 7.9 MGD
        assert!((segs[3] - 7.9).abs() < 1e-9);
        // Seg 4 carries Hastings = 2.7 MGD
        assert!((segs[4] - 2.7).abs() < 1e-9);
    }

    #[test]
    fn naive_backbone_optimizer_is_caught_by_goodhart_gate() {
        let params = BackboneParams::east_metro(2.50);
        let (_, report) = optimize_naive_backbone(&params, Coalition::WashCoFourCity)
            .expect("naive backbone run should finish");
        assert!(
            !report.passed(),
            "Naive backbone optimizer must FAIL Goodhart Gate!\n{report}"
        );
        assert!(
            report.failures().iter().any(|c| c.is_holdout),
            "Naive backbone should fail unseen holdout stress checks"
        );
    }

    #[test]
    fn mccarrons_structural_peak_ceiling_rejects_oversubscribed_100pct_peak_export() {
        let params = BackboneParams::east_metro(2.50);
        // Force 100% peak export across 5 cities (62.8 MGD > 42.0 MGD McCarrons structural max!).
        let oversubscribed = BackboneDesign {
            diameters_in: [60.0, 24.0, 54.0, 36.0, 24.0],
            main_booster_head_ft: 160.0,
            south_booster_head_ft: 80.0,
            peak_backbone_share: 1.0,
        };
        let report =
            EastMetroGoodhartGate::audit(&params, Coalition::FullFiveCity, oversubscribed);
        assert!(!report.passed());
        assert!(
            report
                .failures()
                .iter()
                .any(|c| c.id == "mccarrons_max_peak_ceiling"),
            "Expected mccarrons_max_peak_ceiling failure when exporting 62.8 MGD > 42 MGD cap"
        );
    }

    #[test]
    fn all_four_coalitions_certify_commercial_awwa_trunks_and_washco_beats_standalone_capex() {
        for coalition in Coalition::ALL {
            let summary = analyze_coalition(coalition)
                .unwrap_or_else(|e| panic!("Coalition {} failed: {e}", coalition.id()));
            let rep = &summary.certified_ref.report;
            assert!(rep.passed(), "{}", rep);
            // Verify every active trunk uses a real commercial AWWA C151/C200 diameter.
            for (seg, &d) in rep
                .design
                .diameters_in
                .iter()
                .enumerate()
                .take(coalition.segment_count())
            {
                assert!(
                    AWWA_TRUNK_DIAMETERS_IN
                        .iter()
                        .any(|&std_d| (std_d - d).abs() < 1e-6),
                    "Coalition {} seg {seg} diameter {d} is not commercial AWWA",
                    coalition.id()
                );
            }
            // McCarrons structural ceiling strictly respected.
            assert!(rep.costs.backbone_peak_mgd <= MCCARRONS_MAX_PEAK_HEADROOM_MGD);
        }

        // Core real-world result: WashCo 4-city backbone capex beats $477M-$578M standalone bids!
        let washco = analyze_coalition(Coalition::WashCoFourCity).unwrap();
        let (st_lo, _) = Coalition::WashCoFourCity.standalone_capex_m();
        assert!(
            washco.certified_ref.report.costs.total_capex_m < st_lo,
            "WashCo backbone capex (${:.1}M) should undercut standalone bids (${:.1}M)",
            washco.certified_ref.report.costs.total_capex_m,
            st_lo
        );
        // Honest tariff check: at SPRWS retail ($6.72/kgal), NPV still exceeds standalone!
        assert!(
            washco.npv_at_retail_m > washco.certified_ref.report.costs.standalone_npv_high_m,
            "At SPRWS retail ($6.72/kgal), backbone NPV should exceed standalone high NPV"
        );
    }

    #[test]
    fn shipped_east_metro_toml_matches_live_cortenforge_run() {
        let toml_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/east_metro_model.toml");
        if toml_path.exists() {
            let shipped = std::fs::read_to_string(&toml_path)
                .expect("read data/east_metro_model.toml")
                .replace("\r\n", "\n");
            let fresh = render_east_metro_model_toml()
                .expect("render fresh East Metro TOML")
                .replace("\r\n", "\n");
            if cfg!(target_os = "windows") {
                assert_eq!(
                    shipped, fresh,
                    "data/east_metro_model.toml is out of date — run `cargo run -p american-water-east-metro -- --write-toml`"
                );
            } else {
                let sl: Vec<&str> = shipped.lines().collect();
                let fl: Vec<&str> = fresh.lines().collect();
                assert_eq!(sl.len(), fl.len(), "data/east_metro_model.toml line count drifted");
                for (i, (a, b)) in sl.iter().zip(fl.iter()).enumerate() {
                    if a.starts_with('[') || a.starts_with("id =") || a.starts_with("passed =") || a.starts_with("checks_") {
                        assert_eq!(a, b, "data/east_metro_model.toml line {} drifted", i + 1);
                    }
                }
            }
        }
    }
}
