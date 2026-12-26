#![forbid(unsafe_code)]

use american_water_in_northern_great_lakes::{
    render_toml, run_northern_great_lakes_co_design, NorthernGreatLakesParams,
};
use std::path::PathBuf;

fn main() {
    let write_toml = std::env::args().any(|a| a == "--write-toml");
    let p = NorthernGreatLakesParams::default();
    let snap = run_northern_great_lakes_co_design(&p)
        .expect("Northern Indiana Great Lakes CortenForge run failed");
    let toml_out = render_toml(&snap);

    if write_toml {
        let out_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../states/indiana/data/models/in_northern_great_lakes.toml");
        if let Some(parent) = out_path.parent() {
            std::fs::create_dir_all(parent).expect("create models dir");
        }
        std::fs::write(&out_path, &toml_out).expect("write in_northern_great_lakes.toml");
        println!(
            "wrote {} ({}/{} checks, capex ${:.2}M, NPV ${:.2}M)",
            out_path.display(),
            snap.gated.passed_count(),
            snap.gated.checks.len(),
            snap.gated.nominal.capex_m,
            snap.gated.nominal.npv_m
        );
    } else {
        println!("{}", toml_out);
    }
}
