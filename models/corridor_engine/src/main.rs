use std::path::Path;

use american_water_corridor_engine::{
    bespoke::bespoke_corridors,
    render_toml,
    states::{run_all_corridors, run_state_corridors},
};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let write_toml = args.iter().any(|a| a == "--write-toml");
    let state_filter = args
        .windows(2)
        .find(|w| w[0] == "--state")
        .map(|w| w[1].as_str());

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

    // Handle Priority #1-#15 bespoke state models when requested (or when exporting all).
    let bespoke_all = bespoke_corridors();
    let bespoke_hits: Vec<_> = match state_filter {
        Some(st) => bespoke_all.into_iter().filter(|(s, _, _)| *s == st).collect(),
        None => bespoke_all,
    };
    for (st_id, model_id, render_fn) in &bespoke_hits {
        let toml = render_fn().unwrap_or_else(|e| panic!("{model_id} failed: {e}"));
        if write_toml {
            let dest = root
                .join("states")
                .join(st_id)
                .join("data")
                .join("models")
                .join(format!("{model_id}.toml"));
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent).expect("create models dir");
            }
            std::fs::write(&dest, &toml).expect("write bespoke TOML");
            println!("wrote {} (bespoke)", dest.display());
        } else {
            println!("{toml}");
        }
    }
    if state_filter.is_some() && !bespoke_hits.is_empty() {
        return;
    }

    let outputs = match state_filter {
        Some(st) => run_state_corridors(st).expect("run state corridors"),
        None => run_all_corridors().expect("run all corridors"),
    };

    for out in &outputs {
        let toml = render_toml(out);
        if write_toml {
            let dest = root
                .join("states")
                .join(&out.state_id)
                .join("data")
                .join("models")
                .join(format!("{}.toml", out.model_id));
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent).expect("create models dir");
            }
            std::fs::write(&dest, &toml).expect("write corridor TOML");
            println!(
                "wrote {} ({}/{} checks, capex ${:.2}M, NPV ${:.2}M)",
                dest.display(),
                out.passed_count(),
                out.checks.len(),
                out.certified_capex_m,
                out.certified_npv_m
            );
        } else {
            println!("{toml}");
        }
    }
}
