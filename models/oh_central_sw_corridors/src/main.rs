use std::path::PathBuf;

use american_water_oh_central_sw_corridors::{
    CentralSwCorridorsParams, render_toml, run_central_sw_corridors_co_design,
};

fn main() {
    let write_toml = std::env::args().any(|a| a == "--write-toml");
    let params = CentralSwCorridorsParams::default();
    let snap =
        run_central_sw_corridors_co_design(&params).expect("cortenforge optimization failed");
    let toml = render_toml(&snap);

    if write_toml {
        let out = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../states/ohio/data/models/oh_central_sw_corridors.toml");
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent).expect("create models dir");
        }
        std::fs::write(&out, &toml).expect("write oh_central_sw_corridors.toml");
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
