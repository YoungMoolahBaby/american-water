use std::path::PathBuf;
use std::process::ExitCode;

use american_water_st_paul_upgrade::render_st_paul_upgrade_model_toml;

fn main() -> ExitCode {
    let write_toml = std::env::args().any(|a| a == "--write-toml");
    let toml = match render_st_paul_upgrade_model_toml() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };

    if write_toml {
        let out = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/st_paul_upgrade_model.toml");
        if let Err(e) = std::fs::write(&out, &toml) {
            eprintln!("error writing {}: {e}", out.display());
            return ExitCode::FAILURE;
        }
        println!("Wrote {}", out.display());
    } else {
        print!("{toml}");
    }
    ExitCode::SUCCESS
}
