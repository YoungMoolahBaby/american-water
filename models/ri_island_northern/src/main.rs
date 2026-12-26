#![forbid(unsafe_code)]

use american_water_ri_island_northern::{
    render_toml, run_island_northern_co_design, IslandNorthernParams,
};
use std::path::PathBuf;

fn main() {
    let write_toml = std::env::args().any(|a| a == "--write-toml");
    let p = IslandNorthernParams::default();
    let snap =
        run_island_northern_co_design(&p).expect("Island/Northern RI CortenForge run failed");
    let toml_out = render_toml(&snap);

    if write_toml {
        let out_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../states/rhode_island/data/models/ri_island_northern.toml");
        if let Some(parent) = out_path.parent() {
            std::fs::create_dir_all(parent).expect("create models dir");
        }
        std::fs::write(&out_path, &toml_out).expect("write ri_island_northern.toml");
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
