use std::path::Path;

use american_water_co_north_front_pikes_peak::{
    render_toml, run_north_front_pikes_peak_co_design, NorthFrontPikesPeakParams,
};

fn main() {
    let write_toml = std::env::args().any(|a| a == "--write-toml");
    let p = NorthFrontPikesPeakParams::default();
    let snap = run_north_front_pikes_peak_co_design(&p)
        .expect("cortenforge North Front Range & Pikes Peak run");
    let toml = render_toml(&snap);

    if write_toml {
        let out = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../states/colorado/data/models/co_north_front_pikes_peak.toml");
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent).expect("create states/colorado/data/models");
        }
        std::fs::write(&out, &toml).expect("write co_north_front_pikes_peak.toml");
        println!(
            "wrote {} ({}/{} checks, capex ${:.2}M, NPV ${:.2}M)",
            out.display(),
            snap.gated.passed_count(),
            snap.gated.checks.len(),
            snap.gated.nominal.capex_m,
            snap.gated.nominal.npv_m
        );
    } else {
        print!("{toml}");
    }
}
