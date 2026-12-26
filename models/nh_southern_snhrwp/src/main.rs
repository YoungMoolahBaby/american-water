use std::path::PathBuf;

use american_water_nh_southern_snhrwp::{
    SouthernSnhrwpParams, render_toml, run_southern_snhrwp_co_design,
};

fn main() {
    let write_toml = std::env::args().any(|a| a == "--write-toml");
    let params = SouthernSnhrwpParams::default();
    let snap = run_southern_snhrwp_co_design(&params).expect("cortenforge optimization failed");
    let toml = render_toml(&snap);

    if write_toml {
        let out = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../states/new_hampshire/data/models/nh_southern_snhrwp.toml");
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent).expect("create models dir");
        }
        std::fs::write(&out, &toml).expect("write nh_southern_snhrwp.toml");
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
