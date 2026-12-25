//! CLI runner for the Goodhart-gated South St. Paul <-> SPRWS CortenForge co-design model.
//!
//! Run with:
//! `cargo run -p american-water-interconnect`
//! `cargo run -p american-water-interconnect -- --write-toml`

use std::env;
use std::fs;
use std::path::PathBuf;

use american_water_interconnect::{
    EXPORT_SWEEP_RATES, OptimizerEngine, QualityPolicy, REFERENCE_WHOLESALE_USD_PER_KGAL,
    SiteParams, eval_standalone_baseline, optimize_goodhart_commercial, optimize_naive,
    optimize_nominal_only, render_interconnect_model_toml, wholesale_breakeven_sweep,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "--write-toml") {
        let toml = render_interconnect_model_toml()?;
        let out_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/interconnect_model.toml");
        fs::write(&out_path, &toml)?;
        println!("Wrote {}", out_path.display());
        return Ok(());
    }

    let site = SiteParams::south_st_paul(REFERENCE_WHOLESALE_USD_PER_KGAL);
    let standalone = eval_standalone_baseline(&site);

    println!("==============================================================================");
    println!("  AMERICAN WATER (MN L4) — STEP 3: CORTENFORGE GOODHART-GATED CO-DESIGN MODEL");
    println!("  Case Study: South St. Paul (MN1190020) <-> SPRWS Wholesale Interconnection");
    println!("==============================================================================\n");

    println!("1. ANCHORS VS. MODEL ASSUMPTIONS");
    println!(
        "   Verified anchors:  Pop = {}, Raw PFOA = {:.1} ppt, Sum-4-PFAS = {:.1} ppt,",
        site.population, site.well_pfoa_ppt, site.well_sum4_pfas_ppt
    );
    println!(
        "                      Raw Gross Alpha = {:.1} pCi/L, Radium = {:.1} pCi/L;",
        site.well_gross_alpha_pci_l, site.well_radium_pci_l
    );
    println!(
        "                      Well #3 Radium Plant = ${:.2}M (built/sunk PFA loan),",
        site.standalone_well3_capex_m
    );
    println!(
        "                      Incremental PFAS Plant = ${:.2}M (Feb 2026 feasibility study);",
        site.standalone_pfas_capex_m
    );
    println!(
        "                      SPRWS retail = $6.62-$6.83/kgal; SPRWS wholesale suburbs: Arden Hills $3.70, Roseville $4.34 Tier 1."
    );
    println!(
        "   Model assumptions: Avg = {:.1} MGD, Peak = {:.1} MGD, Fire = {:.0} gpm, Corridor = {:.1} mi,",
        site.avg_demand_mgd,
        site.peak_demand_mgd,
        site.fire_flow_gpm,
        site.corridor_length_ft / 5_280.0
    );
    println!(
        "                      Static lift = {:.0} ft, Frost burial = {:.1} ft (locked), N+1 pumps (locked),",
        site.static_lift_ft, site.frost_burial_depth_ft
    );
    println!(
        "                      Corrosion-control floor = ${:.0}k + ${:.0}k/yr (473 SSP lead lines),",
        site.corrosion_control_capex_usd / 1_000.0,
        site.corrosion_control_om_usd_yr / 1_000.0
    );
    println!(
        "                      20-yr horizon @ {:.1}% real discount rate (PV factor = {:.2}x).",
        site.real_discount_rate * 100.0,
        site.pv_factor()
    );
    println!(
        "   Standalone 20-yr NPV baselines: Incremental (PFAS only) = ${:.2}M | All-in (Well #3 + PFAS) = ${:.2}M\n",
        standalone.incremental_npv_usd / 1_000_000.0,
        standalone.all_in_npv_usd / 1_000_000.0
    );

    println!(
        "2. GOODHART GATE COMPARISON (True Out-of-Distribution Holdouts @ ${:.2}/kgal)",
        REFERENCE_WHOLESALE_USD_PER_KGAL
    );
    let naive = optimize_naive(&site, QualityPolicy::EpaLegal2029, OptimizerEngine::Adam)?;
    let nominal = optimize_nominal_only(&site, QualityPolicy::EpaLegal2029, OptimizerEngine::Adam)?;
    let gated_epa = optimize_goodhart_commercial(
        &site,
        QualityPolicy::EpaLegal2029,
        OptimizerEngine::Adam,
        None,
    )?;
    let gated_global = optimize_goodhart_commercial(
        &site,
        QualityPolicy::GlobalBestInClass,
        OptimizerEngine::Adam,
        None,
    )?;
    let gated_full = optimize_goodhart_commercial(
        &site,
        QualityPolicy::GlobalBestInClass,
        OptimizerEngine::Adam,
        Some(1.0),
    )?;

    println!(
        "   {:<36} | {:>7} | {:>7} | {:>6} | {:>8} | {:>8} | {:>12}",
        "Scenario", "Pipe D", "Boost H", "SPRWS", "Capex", "20y NPV", "Goodhart"
    );
    println!("   {}", "-".repeat(100));
    for (label, rep) in [
        ("Naive Proxy (ungated)", &naive.report),
        ("Day-1 Code Only (no holdout margin)", &nominal.report),
        ("Gated AWWA (EPA 2029 Blend)", &gated_epa.report),
        ("Gated AWWA (Denmark 2 ppt PFAS)", &gated_global.report),
        ("Gated AWWA (100% SPRWS Switch)", &gated_full.report),
    ] {
        let status = if rep.passed() {
            format!("PASS ({}/{})", rep.passed_count(), rep.checks.len())
        } else {
            format!("FAIL ({}/{})", rep.passed_count(), rep.checks.len())
        };
        println!(
            "   {:<36} | {:>5.1} in | {:>5.1} ft | {:>5.0}% | ${:>6.2}M | ${:>6.2}M | {:>12}",
            label,
            rep.design.diameter_in,
            rep.design.booster_head_ft,
            rep.design.sprws_share * 100.0,
            rep.costs.total_capex_usd / 1_000_000.0,
            rep.costs.total_npv_usd / 1_000_000.0,
            status
        );
    }

    println!("\n   Why Day-1 Nominal Code-Only Failed Unseen Holdouts:");
    for fail in nominal.report.failures() {
        println!(
            "     - [FAIL] {}: actual {:.2} {} (need {} {:.2} {}) — {}",
            fail.name, fail.actual, fail.unit, fail.op, fail.threshold, fail.unit, fail.note
        );
    }

    println!("\n3. FULL GOODHART GATE AUDIT (Commercial AWWA C151 — Denmark 2 ppt PFAS)");
    println!("{}", gated_global.report);

    println!("4. SPRWS WHOLESALE TARIFF BREAK-EVEN SWEEP (Commercial AWWA C151, Goodhart-Gated)");
    for (title, policy, min_share) in [
        (
            "A) 100% Full SPRWS Switch (Zero PFAS / Zero Radium)",
            QualityPolicy::GlobalBestInClass,
            Some(1.0),
        ),
        (
            "B) Optimal Conjunctive Blend (EPA 2029 Legal Bar)",
            QualityPolicy::EpaLegal2029,
            None,
        ),
        (
            "C) Optimal Conjunctive Blend (Denmark 2 ppt Sum-4-PFAS Bar)",
            QualityPolicy::GlobalBestInClass,
            None,
        ),
    ] {
        let sweep = wholesale_breakeven_sweep(&site, policy, &EXPORT_SWEEP_RATES, min_share)?;
        println!("   {title}");
        println!(
            "   {:>10} | {:>7} | {:>7} | {:>6} | {:>8} | {:>8} | {:>11} | {:>11}",
            "SPRWS Rate", "AWWA D", "Boost H", "SPRWS", "Capex", "20y NPV", "vs Inc($21.5)", "vs All($31.5)"
        );
        println!("   {}", "-".repeat(86));
        for row in &sweep.rows {
            println!(
                "   ${:>6.2}/kg | {:>5.0} in | {:>5.1} ft | {:>5.0}% | ${:>6.2}M | ${:>6.2}M | {:>+10.2}M | {:>+10.2}M",
                row.wholesale_usd_per_kgal,
                row.design.diameter_in,
                row.design.booster_head_ft,
                row.design.sprws_share * 100.0,
                row.capex_m,
                row.npv_m,
                row.vs_incremental_standalone_m,
                row.vs_all_in_standalone_m
            );
        }
        println!(
            "   -> Break-even vs. incremental PFAS standalone: {}",
            sweep
                .breakeven_incremental_usd_per_kgal
                .map_or_else(|| "below $0.75/kgal".to_owned(), |v| format!("${v:.2}/1,000 gal"))
        );
        println!(
            "   -> Break-even vs. all-in Well #3 + PFAS:       {}\n",
            sweep
                .breakeven_all_in_usd_per_kgal
                .map_or_else(|| "below $0.75/kgal".to_owned(), |v| format!("${v:.2}/1,000 gal"))
        );
    }

    Ok(())
}
