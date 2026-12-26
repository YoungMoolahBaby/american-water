#![forbid(unsafe_code)]

use american_water::profile::ClimateProfile;
use american_water::site::{build_states_redirect_html, site_css, site_js};
use american_water::template::{init_state, slugify_id, InitSpec};
use american_water::workspace::{report_is_current, NationalWorkspace};
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "usage: american-water <check | report | site | verify | audit | init> [options]
  check   [--root <dir>]  read data files and list any problems
  report  [--root <dir>]  check, then write docs/*.md
  site    [--root <dir>]  check, then write the static website to site/
  verify  [--root <dir>]  check, and fail if generated docs (or site/, if present) are out of date
  audit   [--root <dir>]  check, then list remaining weak spots in the scorecard
  init    <dir> --id <state_id> --name <Name> [--short <ST>] [--metro <Metro>] [--city <City>] [--city-id <id>] [--climate <water_rich|arid|mixed>] [--agency <Agency>] [--force]
                          bootstrap a new state data pack with federal EPA standards and global benchmarks";

enum Command {
    Check(Option<PathBuf>),
    Report(Option<PathBuf>),
    Site(Option<PathBuf>),
    Verify(Option<PathBuf>),
    Audit(Option<PathBuf>),
    Init {
        dir: PathBuf,
        spec: InitSpec,
        force: bool,
    },
}

fn parse_root_args(mut args: impl Iterator<Item = String>) -> Result<Option<PathBuf>, String> {
    let mut root = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--root" => {
                let Some(dir) = args.next() else {
                    return Err(format!("--root requires a directory\n\n{USAGE}"));
                };
                if root.is_some() {
                    return Err(format!("--root given more than once\n\n{USAGE}"));
                }
                root = Some(PathBuf::from(dir));
            }
            other => return Err(format!("unexpected argument: {other}\n\n{USAGE}")),
        }
    }
    Ok(root)
}

fn parse_init_args(mut args: impl Iterator<Item = String>) -> Result<Command, String> {
    let Some(dir_str) = args.next() else {
        return Err(format!("init requires a target directory\n\n{USAGE}"));
    };
    if dir_str == "-h" || dir_str == "--help" {
        return Err(USAGE.into());
    }
    let dir = PathBuf::from(dir_str);

    let mut id: Option<String> = None;
    let mut name: Option<String> = None;
    let mut short_name: Option<String> = None;
    let mut metro_name: Option<String> = None;
    let mut flagship_city: Option<String> = None;
    let mut flagship_city_id: Option<String> = None;
    let mut climate = ClimateProfile::WaterRich;
    let mut health_agency: Option<String> = None;
    let mut force = false;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--id" => {
                id = Some(
                    args.next()
                        .ok_or_else(|| format!("--id requires a value\n\n{USAGE}"))?,
                )
            }
            "--name" => {
                name = Some(
                    args.next()
                        .ok_or_else(|| format!("--name requires a value\n\n{USAGE}"))?,
                )
            }
            "--short" => {
                short_name = Some(
                    args.next()
                        .ok_or_else(|| format!("--short requires a value\n\n{USAGE}"))?,
                )
            }
            "--metro" => {
                metro_name = Some(
                    args.next()
                        .ok_or_else(|| format!("--metro requires a value\n\n{USAGE}"))?,
                )
            }
            "--city" => {
                flagship_city = Some(
                    args.next()
                        .ok_or_else(|| format!("--city requires a value\n\n{USAGE}"))?,
                )
            }
            "--city-id" => {
                flagship_city_id = Some(
                    args.next()
                        .ok_or_else(|| format!("--city-id requires a value\n\n{USAGE}"))?,
                )
            }
            "--agency" => {
                health_agency = Some(
                    args.next()
                        .ok_or_else(|| format!("--agency requires a value\n\n{USAGE}"))?,
                )
            }
            "--climate" => {
                let raw = args
                    .next()
                    .ok_or_else(|| format!("--climate requires a value\n\n{USAGE}"))?;
                climate = match raw.as_str() {
                    "water_rich" => ClimateProfile::WaterRich,
                    "arid" => ClimateProfile::Arid,
                    "mixed" => ClimateProfile::Mixed,
                    other => {
                        return Err(format!(
                            "unknown --climate '{other}' (expected water_rich, arid, or mixed)\n\n{USAGE}"
                        ))
                    }
                };
            }
            "--force" => force = true,
            other => return Err(format!("unexpected argument for init: {other}\n\n{USAGE}")),
        }
    }

    let id = id.ok_or_else(|| format!("init requires --id <state_id>\n\n{USAGE}"))?;
    let name = name.ok_or_else(|| format!("init requires --name <State Name>\n\n{USAGE}"))?;
    let short_name = short_name.unwrap_or_else(|| {
        let letters: String = name
            .chars()
            .filter(|c| c.is_ascii_alphabetic())
            .take(2)
            .collect();
        if letters.is_empty() {
            "ST".into()
        } else {
            letters.to_ascii_uppercase()
        }
    });
    let flagship_city = flagship_city.unwrap_or_else(|| format!("{name} Core City"));
    let flagship_city_id = flagship_city_id.unwrap_or_else(|| slugify_id(&flagship_city));
    let metro_name = metro_name.unwrap_or_else(|| format!("{flagship_city} Metro"));

    Ok(Command::Init {
        dir,
        spec: InitSpec {
            id,
            name,
            short_name,
            metro_name,
            flagship_city,
            flagship_city_id,
            climate,
            health_agency,
        },
        force,
    })
}

fn parse_args() -> Result<Command, String> {
    let mut args = std::env::args().skip(1);
    let Some(cmd) = args.next() else {
        return Err(USAGE.into());
    };
    match cmd.as_str() {
        "check" => Ok(Command::Check(parse_root_args(args)?)),
        "report" => Ok(Command::Report(parse_root_args(args)?)),
        "site" => Ok(Command::Site(parse_root_args(args)?)),
        "verify" => Ok(Command::Verify(parse_root_args(args)?)),
        "audit" => Ok(Command::Audit(parse_root_args(args)?)),
        "init" => parse_init_args(args),
        "-h" | "--help" => Err(USAGE.into()),
        other => Err(format!("unknown command: {other}\n\n{USAGE}")),
    }
}

fn find_root(explicit: Option<PathBuf>) -> PathBuf {
    if let Some(dir) = explicit {
        return dir;
    }
    if let Ok(cwd) = std::env::current_dir() {
        for ancestor in cwd.ancestors() {
            if ancestor.join("data").join("scorecard.toml").is_file() {
                return ancestor.to_path_buf();
            }
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn main() -> ExitCode {
    let command = match parse_args() {
        Ok(parsed) => parsed,
        Err(msg) => {
            eprintln!("{msg}");
            return ExitCode::FAILURE;
        }
    };

    if let Command::Init { dir, spec, force } = command {
        match init_state(&dir, &spec, force) {
            Ok(written) => {
                println!(
                    "initialized {} ({}) in {}:",
                    spec.name,
                    spec.climate.label(),
                    dir.display()
                );
                for p in written {
                    println!("  wrote {}", p.display());
                }
                println!(
                    "next: run `cargo run -- check --root {}` and `cargo run -- audit --root {}`",
                    dir.display(),
                    dir.display()
                );
                return ExitCode::SUCCESS;
            }
            Err(e) => {
                eprintln!("problem: {e}");
                return ExitCode::FAILURE;
            }
        }
    }

    let explicit_root = match &command {
        Command::Check(r)
        | Command::Report(r)
        | Command::Site(r)
        | Command::Verify(r)
        | Command::Audit(r) => r.clone(),
        Command::Init { .. } => unreachable!(),
    };

    let root = find_root(explicit_root);
    let ws = match NationalWorkspace::load(root) {
        Ok(ws) => ws,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };

    let problems = ws.validate();
    if !problems.is_empty() {
        for p in &problems {
            eprintln!("problem: {p}");
        }
        return ExitCode::FAILURE;
    }

    match command {
        Command::Check(_) => {
            println!("{}", ws.primary.summary_line());
            ws.primary.check_docs(false);
            for child in &ws.children {
                println!("[{}] {}", child.profile.id, child.summary_line());
                child.check_docs(false);
            }
        }
        Command::Report(_) => {
            println!("{}", ws.primary.summary_line());
            if let Err(e) = ws.primary.write_docs() {
                eprintln!("{e}");
                return ExitCode::FAILURE;
            }
            for child in &ws.children {
                println!("[{}] {}", child.profile.id, child.summary_line());
                if let Err(e) = child.write_docs() {
                    eprintln!("{e}");
                    return ExitCode::FAILURE;
                }
            }
        }
        Command::Site(_) => {
            let ranks = ws.national_ranks();
            let site_root = ws.root.join("site");
            if ws.children.is_empty() {
                let root_links = ws.state_links(&ws.primary.profile.id);
                if let Err(e) = ws.primary.write_site(
                    &site_root,
                    &root_links,
                    false,
                    ranks.get(&ws.primary.profile.id),
                ) {
                    eprintln!("{e}");
                    return ExitCode::FAILURE;
                }
                println!("{}", ws.primary.summary_line());
            } else {
                if let Err(e) = std::fs::create_dir_all(&site_root) {
                    eprintln!("cannot create {}: {e}", site_root.display());
                    return ExitCode::FAILURE;
                }
                for (name, content) in [
                    ("index.html", ws.build_directory_html()),
                    ("states.html", build_states_redirect_html()),
                    ("style.css", site_css().to_string()),
                    ("app.js", site_js().to_string()),
                ] {
                    let path = site_root.join(name);
                    if let Err(e) = std::fs::write(&path, content) {
                        eprintln!("cannot write {}: {e}", path.display());
                        return ExitCode::FAILURE;
                    }
                    println!("wrote {}", path.display());
                }
                if let Some(idx_json) = ws.build_counties_index_json() {
                    let path = site_root.join("counties_index.json");
                    if let Err(e) = std::fs::write(&path, idx_json) {
                        eprintln!("cannot write {}: {e}", path.display());
                        return ExitCode::FAILURE;
                    }
                    println!("wrote {}", path.display());
                }
                if let Some(zips_json) = ws.build_zips_index_json() {
                    let path = site_root.join("zips_index.json");
                    if let Err(e) = std::fs::write(&path, zips_json) {
                        eprintln!("cannot write {}: {e}", path.display());
                        return ExitCode::FAILURE;
                    }
                    println!("wrote {}", path.display());
                }
                let primary_links = ws.state_links(&ws.primary.profile.id);
                let primary_site_dir = site_root.join(&ws.primary.profile.id);
                if let Err(e) = ws.primary.write_site(
                    &primary_site_dir,
                    &primary_links,
                    true,
                    ranks.get(&ws.primary.profile.id),
                ) {
                    eprintln!("{e}");
                    return ExitCode::FAILURE;
                }
                println!("{}", ws.primary.summary_line());
                for child in &ws.children {
                    let links = ws.state_links(&child.profile.id);
                    let child_site_dir = site_root.join(&child.profile.id);
                    if let Err(e) = child.write_site(
                        &child_site_dir,
                        &links,
                        true,
                        ranks.get(&child.profile.id),
                    ) {
                        eprintln!("{e}");
                        return ExitCode::FAILURE;
                    }
                    println!("[{}] {}", child.profile.id, child.summary_line());
                }
            }
        }
        Command::Verify(_) => {
            let ranks = ws.national_ranks();
            let mut ok = ws.primary.check_docs(true);
            let site_root = ws.root.join("site");
            if ws.children.is_empty() {
                let root_links = ws.state_links(&ws.primary.profile.id);
                ok &= ws.primary.verify_site(
                    &site_root,
                    &root_links,
                    false,
                    ranks.get(&ws.primary.profile.id),
                );
            } else {
                if site_root.join("index.html").is_file() {
                    let root_files = [
                        ("index.html", ws.build_directory_html()),
                        ("states.html", build_states_redirect_html()),
                        ("style.css", site_css().to_string()),
                        ("app.js", site_js().to_string()),
                    ];
                    for (name, expected) in &root_files {
                        let p = site_root.join(name);
                        match report_is_current(&p, expected) {
                            Ok(true) => {}
                            Ok(false) => {
                                eprintln!(
                                    "problem: {} is out of date; run `cargo run -- site`",
                                    p.display()
                                );
                                ok = false;
                            }
                            Err(e) => {
                                eprintln!("cannot read {}: {e}", p.display());
                                ok = false;
                            }
                        }
                    }
                    if let Some(expected_idx) = ws.build_counties_index_json() {
                        let p = site_root.join("counties_index.json");
                        match report_is_current(&p, &expected_idx) {
                            Ok(true) => {}
                            Ok(false) => {
                                eprintln!(
                                    "problem: {} is out of date; run `cargo run -- site`",
                                    p.display()
                                );
                                ok = false;
                            }
                            Err(e) => {
                                eprintln!("cannot read {}: {e}", p.display());
                                ok = false;
                            }
                        }
                    }
                    if let Some(expected_zips) = ws.build_zips_index_json() {
                        let p = site_root.join("zips_index.json");
                        match report_is_current(&p, &expected_zips) {
                            Ok(true) => {}
                            Ok(false) => {
                                eprintln!(
                                    "problem: {} is out of date; run `cargo run -- site`",
                                    p.display()
                                );
                                ok = false;
                            }
                            Err(e) => {
                                eprintln!("cannot read {}: {e}", p.display());
                                ok = false;
                            }
                        }
                    }
                    let primary_links = ws.state_links(&ws.primary.profile.id);
                    let primary_site_dir = site_root.join(&ws.primary.profile.id);
                    if !primary_site_dir.join("index.html").is_file() {
                        eprintln!(
                            "problem: {} is missing; run `cargo run -- site`",
                            primary_site_dir.join("index.html").display()
                        );
                        ok = false;
                    } else {
                        ok &= ws.primary.verify_site(
                            &primary_site_dir,
                            &primary_links,
                            true,
                            ranks.get(&ws.primary.profile.id),
                        );
                    }
                }
                for child in &ws.children {
                    ok &= child.check_docs(true);
                    let links = ws.state_links(&child.profile.id);
                    let child_site_dir = site_root.join(&child.profile.id);
                    if site_root.join("index.html").is_file() {
                        if !child_site_dir.join("index.html").is_file() {
                            eprintln!(
                                "problem: {} is missing; run `cargo run -- site`",
                                child_site_dir.join("index.html").display()
                            );
                            ok = false;
                        } else {
                            ok &= child.verify_site(
                                &child_site_dir,
                                &links,
                                true,
                                ranks.get(&child.profile.id),
                            );
                        }
                    }
                }
            }
            if !ok {
                return ExitCode::FAILURE;
            }
            println!("{}, docs are up to date", ws.primary.summary_line());
            for child in &ws.children {
                println!(
                    "[{}] {}, docs are up to date",
                    child.profile.id,
                    child.summary_line()
                );
            }
        }
        Command::Audit(_) => {
            let bubbles = ws.primary.card.audit_for(&ws.primary.profile);
            println!(
                "{} measures, {} weak spots:",
                ws.primary.card.metric.len(),
                bubbles.len()
            );
            for b in &bubbles {
                println!("  - {}: {}", b.metric_id, b.detail);
            }
            for child in &ws.children {
                let cb = child.card.audit_for(&child.profile);
                println!(
                    "\n[{}] {} measures, {} weak spots:",
                    child.profile.id,
                    child.card.metric.len(),
                    cb.len()
                );
                for b in &cb {
                    println!("  - {}: {}", b.metric_id, b.detail);
                }
            }
        }
        Command::Init { .. } => unreachable!(),
    }
    ExitCode::SUCCESS
}
