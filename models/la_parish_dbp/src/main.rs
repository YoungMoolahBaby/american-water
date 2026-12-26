#![forbid(unsafe_code)]

use american_water_la_parish_dbp::render_la_parish_dbp_toml;
use std::path::Path;

fn main() {
    let write = std::env::args().any(|a| a == "--write-toml");
    let toml = render_la_parish_dbp_toml().expect("CortenForge la_parish_dbp run failed");
    if write {
        let out = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../states/louisiana/data/models/la_parish_dbp.toml");
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent).expect("create data/models dir");
        }
        std::fs::write(&out, toml).expect("write la_parish_dbp.toml");
        println!("wrote {}", out.display());
    } else {
        print!("{toml}");
    }
}
