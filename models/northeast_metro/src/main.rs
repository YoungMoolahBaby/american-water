//! CLI runner for the Northeast Metro / White Bear Lake CortenForge model.
//!
//! Run with:
//! `cargo run -p american-water-northeast-metro`
//! `cargo run -p american-water-northeast-metro -- --write-toml`

use std::env;
use std::fs;
use std::path::PathBuf;

use american_water_northeast_metro::{
    ConversionMode, NeCorridor, NeMetroParams, optimize_naive_ne, optimize_ne_commercial,
    render_northeast_metro_model_toml,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "--write-toml") {
        let toml = render_northeast_metro_model_toml()?;
        let out_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/northeast_metro_model.toml");
        fs::write(&out_path, &toml)?;
        println!("Wrote {}", out_path.display());
        return Ok(());
    }

    let params = NeMetroParams::default_2026(2.50);
    let (_, naive) = optimize_naive_ne(&params, NeCorridor::PhaseOneCore)?;
    let full = optimize_ne_commercial(
        &params,
        NeCorridor::PhaseOneCore,
        ConversionMode::FullPeakConversion,
    )?;
    let conj = optimize_ne_commercial(
        &params,
        NeCorridor::PhaseOneCore,
        ConversionMode::ConjunctiveOptimal,
    )?;
    let lino = optimize_ne_commercial(
        &params,
        NeCorridor::PhaseOnePlusLinoLakes,
        ConversionMode::ConjunctiveOptimal,
    )?;

    println!("==================================================================================");
    println!("  AMERICAN WATER (MN L4) — PHASE 1A: NORTHEAST METRO / WHITE BEAR LAKE CO-DESIGN MODEL");
    println!("  Coupled Prairie du Chien-Jordan Aquifer Recovery + Conjunctive SPRWS Backbone");
    println!("==================================================================================\n");

    println!(
        "  {:<36} | {:>5} | {:>5} | {:>6} | {:>6} | {:>7} | {:>7} | {:>8} | {:>9}",
        "Scenario", "Ann%", "Pk%", "AqRec", "Drought", "Capex", "20y NPV", "GWMA Fee", "Goodhart"
    );
    println!("  {}", "-".repeat(110));
    for (label, rep) in [
        ("Naive Proxy (ungated)", &naive),
        ("Phase I Full-Peak 100% (Alt 1B)", &full.report),
        ("Phase I Conjunctive (Optimal)", &conj.report),
        ("Phase I + Lino Lakes Conjunctive", &lino.report),
    ] {
        let st = if rep.passed() {
            format!("PASS {}/{}", rep.passed_count(), rep.checks.len())
        } else {
            format!("FAIL {}/{}", rep.passed_count(), rep.checks.len())
        };
        println!(
            "  {:<36} | {:>4.0}% | {:>4.0}% | +{:>4.1}f | {:>6.1} | ${:>5.1}M | ${:>5.1}M | ${:>4.2}/kg | {:>9}",
            label,
            rep.design.surface_annual_share * 100.0,
            rep.design.surface_peak_share * 100.0,
            rep.aquifer.aquifer_head_recovery_ft,
            rep.aquifer.wbl_drought_elev_ft,
            rep.costs.total_capex_m,
            rep.costs.total_npv_m,
            rep.costs.gwma_basin_fee_usd_per_kgal,
            st,
        );
    }

    println!("\n{}", conj.report);
    Ok(())
}
