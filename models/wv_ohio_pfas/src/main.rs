#![forbid(unsafe_code)]

use american_water_wv_ohio_pfas::render_wv_ohio_pfas_toml;
use std::path::Path;

fn main() {
    let write = std::env::args().any(|a| a == "--write-toml");
    let toml = render_wv_ohio_pfas_toml().expect("CortenForge wv_ohio_pfas run failed");
    if write {
        let out = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../states/west_virginia/data/models/wv_ohio_pfas.toml");
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent).expect("create data/models dir");
        }
        std::fs::write(&out, toml).expect("write wv_ohio_pfas.toml");
        println!("wrote {}", out.display());
    } else {
        print!("{toml}");
    }
}
