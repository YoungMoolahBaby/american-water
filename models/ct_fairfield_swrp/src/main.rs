#![forbid(unsafe_code)]

use american_water_ct_fairfield_swrp::{
    render_toml, run_fairfield_swrp_co_design, FairfieldSwrpParams,
};
use std::path::PathBuf;

fn main() {
    let write_toml = std::env::args().any(|a| a == "--write-toml");
    let p = FairfieldSwrpParams::default();
    let snap = run_fairfield_swrp_co_design(&p).expect("Fairfield SWRP CortenForge run failed");
    let toml_out = render_toml(&snap);

    if write_toml {
        let out_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../states/connecticut/data/models/ct_fairfield_swrp.toml");
        if let Some(parent) = out_path.parent() {
            std::fs::create_dir_all(parent).expect("create models dir");
        }
        std::fs::write(&out_path, &toml_out).expect("write ct_fairfield_swrp.toml");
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
