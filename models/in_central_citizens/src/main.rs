#![forbid(unsafe_code)]

use american_water_in_central_citizens::{
    render_toml, run_central_citizens_co_design, CentralCitizensParams,
};
use std::path::PathBuf;

fn main() {
    let write_toml = std::env::args().any(|a| a == "--write-toml");
    let p = CentralCitizensParams::default();
    let snap =
        run_central_citizens_co_design(&p).expect("Central Indiana Citizens CortenForge run failed");
    let toml_out = render_toml(&snap);

    if write_toml {
        let out_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../states/indiana/data/models/in_central_citizens.toml");
        if let Some(parent) = out_path.parent() {
            std::fs::create_dir_all(parent).expect("create models dir");
        }
        std::fs::write(&out_path, &toml_out).expect("write in_central_citizens.toml");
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
