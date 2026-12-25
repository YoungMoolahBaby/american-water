//! CLI runner for the Non-Settlement Suburbs Hybrid RO/GAC & Joint-Powers CortenForge model.
//!
//! Run with:
//! `cargo run -p american-water-joint-powers`
//! `cargo run -p american-water-joint-powers -- --write-toml`

use std::env;
use std::fs;
use std::path::PathBuf;

use american_water_joint_powers::{
    CASES, ProcessParams, optimize_jp_commercial, optimize_naive_jp, render_joint_powers_model_toml,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "--write-toml") {
        let toml = render_joint_powers_model_toml()?;
        let out_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/joint_powers_model.toml");
        fs::write(&out_path, &toml)?;
        println!("Wrote {}", out_path.display());
        return Ok(());
    }

    let params = ProcessParams::default();
    let (_, naive_av) = optimize_naive_jp(&params, &CASES[0], 0.0)?;
    let (_, naive_brine) = optimize_naive_jp(&params, &CASES[0], 1.0)?;
    let av_100 = optimize_jp_commercial(&params, &CASES[0], Some(1.0))?;
    let av_hyb = optimize_jp_commercial(&params, &CASES[0], None)?;
    let jp_av_bv = optimize_jp_commercial(&params, &CASES[1], None)?;
    let still = optimize_jp_commercial(&params, &CASES[2], None)?;
    let bp = optimize_jp_commercial(&params, &CASES[3], None)?;

    println!("===================================================================================");
    println!("  AMERICAN WATER (MN L4) — PHASE 1B: NON-SETTLEMENT HYBRID RO/GAC & JOINT-POWERS MODEL");
    println!("  Apple Valley, Burnsville, Stillwater & Brooklyn Park (CortenForge 0.10.0)");
    println!("===================================================================================\n");

    println!(
        "  {:<42} | {:>5} | {:>5} | {:>6} | {:>7} | {:>7} | {:>6} | {:>9}",
        "Scenario", "RO%", "Rec%", "Brine", "Capex", "$/Pers", "EC%", "Goodhart"
    );
    println!("  {}", "-".repeat(108));
    for (label, rep) in [
        ("Naive Proxy — AV (drops RO)", &naive_av),
        ("Naive 100% RO — AV (cranks recovery)", &naive_brine),
        ("Apple Valley 100% RO (Planned Baseline)", &av_100.report),
        ("Apple Valley Hybrid RO/GAC (Optimal)", &av_hyb.report),
        ("Apple Valley + Burnsville Joint-Powers", &jp_av_bv.report),
        ("Stillwater Consolidated 1-Plant GAC", &still.report),
        ("Brooklyn Park Hybrid RO/GAC", &bp.report),
    ] {
        let st = if rep.passed() {
            format!("PASS {}/{}", rep.passed_count(), rep.checks.len())
        } else {
            format!("FAIL {}/{}", rep.passed_count(), rep.checks.len())
        };
        println!(
            "  {:<42} | {:>4.0}% | {:>4.0}% | {:>4.2}M | ${:>5.1}M | ${:>5.0} | {:>4.0}% | {:>9}",
            label,
            rep.design.ro_split * 100.0,
            rep.design.ro_recovery * 100.0,
            rep.nominal.avg_brine_mgd,
            rep.nominal.total_capex_m,
            rep.nominal.capex_per_person_usd,
            rep.nominal.ec_grant_coverage_pct,
            st,
        );
    }

    println!("\n{}", av_hyb.report);
    Ok(())
}
