#![forbid(unsafe_code)]

use american_water_wy_cheyenne_i80::{
    render_toml, run_cheyenne_i80_co_design, CheyenneI80Params,
};
use std::path::PathBuf;

fn main() {
    let write_toml = std::env::args().any(|a| a == "--write-toml");
    let p = CheyenneI80Params::default();
    let snap = run_cheyenne_i80_co_design(&p).expect("Cheyenne I-80 CortenForge run failed");
    let toml_out = render_toml(&snap);

    if write_toml {
        let out_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../states/wyoming/data/models/wy_cheyenne_i80.toml");
        if let Some(parent) = out_path.parent() {
            std::fs::create_dir_all(parent).expect("create models dir");
        }
        std::fs::write(&out_path, &toml_out).expect("write wy_cheyenne_i80.toml");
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
