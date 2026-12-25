//! CLI runner for the Goodhart-gated East Metro 3M Plume branching backbone model.
//!
//! Run with:
//! `cargo run -p american-water-east-metro`
//! `cargo run -p american-water-east-metro -- --write-toml`

use std::env;
use std::fs;
use std::path::PathBuf;

use american_water_east_metro::{
    BackboneParams, Coalition, MCCARRONS_AVG_HEADROOM_MGD, MCCARRONS_FIRM_PEAK_HEADROOM_MGD,
    MCCARRONS_MAX_PEAK_HEADROOM_MGD, analyze_coalition, optimize_naive_backbone,
    render_east_metro_model_toml,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "--write-toml") {
        let toml = render_east_metro_model_toml()?;
        let out_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/east_metro_model.toml");
        fs::write(&out_path, &toml)?;
        println!("Wrote {}", out_path.display());
        return Ok(());
    }

    println!("=================================================================================");
    println!("  AMERICAN WATER (MN L4) — STEP 3B: CORTENFORGE EAST METRO 3M BACKBONE CO-DESIGN MODEL");
    println!("  Branching Tree: SPRWS McCarrons -> Oakdale, Lake Elmo, Woodbury, Cottage Grove, Hastings");
    println!("=================================================================================\n");
    println!(
        "SPRWS McCarrons Capacity Anchors: +{:.0} MGD avg firm headroom | +{:.0} MGD free firm peak | +{:.0} MGD structural max peak\n",
        MCCARRONS_AVG_HEADROOM_MGD,
        MCCARRONS_FIRM_PEAK_HEADROOM_MGD,
        MCCARRONS_MAX_PEAK_HEADROOM_MGD
    );

    let ref_params = BackboneParams::east_metro(2.50);
    let (_, naive_wc) = optimize_naive_backbone(&ref_params, Coalition::WashCoFourCity)?;
    println!(
        "Naive Proxy (WashCo 4-city ungated): Capex=${:.1}M, NPV=${:.1}M -> GOODHART FAIL ({}/{} checks)",
        naive_wc.costs.total_capex_m,
        naive_wc.costs.total_npv_m,
        naive_wc.passed_count(),
        naive_wc.checks.len()
    );
    for fail in naive_wc.failures() {
        println!(
            "  - [FAIL] {}: actual {:.2} {} (need {} {:.2} {})",
            fail.name, fail.actual, fail.unit, fail.op, fail.threshold, fail.unit
        );
    }

    println!("\nGOODHART-CERTIFIED COMMERCIAL AWWA COALITIONS (11/11 Code + Unseen Holdouts):");
    println!(
        "  {:<38} | {:>7} | {:>9} | {:>12} | {:>8} | {:>13} | {:>11}",
        "Coalition", "Pop", "Peak Exp", "Standalone", "Backbone", "BE Wholesale", "NPV @ $6.72"
    );
    println!("  {}", "-".repeat(112));

    for coalition in Coalition::ALL {
        let s = analyze_coalition(coalition)?;
        let c = s.certified_ref.report.costs;
        let (st_lo, st_hi) = coalition.standalone_capex_m();
        println!(
            "  {:<38} | {:>7} | {:>4.1}/{:>4.1}M | ${:>5.0}-${:>5.0}M | ${:>6.1}M | ${:>4.2}-${:>4.2}/kg | ${:>9.1}M",
            coalition.label(),
            coalition.total_population(),
            c.backbone_peak_mgd,
            coalition.total_peak_mgd(),
            st_lo,
            st_hi,
            c.total_capex_m,
            s.breakeven_vs_standalone_low_usd_per_kgal,
            s.breakeven_vs_standalone_high_usd_per_kgal,
            s.npv_at_retail_m,
        );
    }

    Ok(())
}
