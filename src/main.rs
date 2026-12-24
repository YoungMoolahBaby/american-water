#![forbid(unsafe_code)]

use mnwater::blueprint::{blueprint_report, compute_rollup, Blueprint};
use mnwater::fixes::{fixes_report, Fixes};
use mnwater::governance::{governance_report, Governance};
use mnwater::regional::{
    regional_report, EastMetroModel, InterconnectModel, JointPowersModel, NortheastMetroModel,
    Regional,
};
use mnwater::site::build_site;
use mnwater::standards::{standards_report, CityReport, StPaulUpgradeModel, Standards};
use mnwater::{normalize_newlines, report, Scorecard};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: mnwater <check | report | site | verify | audit> [--root <dir>]
  check   read data files and list any problems
  report  check, then write docs/SCORECARD.md (plus STANDARDS.md, FIXES.md and GOVERNANCE.md)
  site    check, then write the static website to site/ (index.html, style.css, app.js)
  verify  check, and fail if generated docs (or site/, if present) are out of date
  audit   check, then list remaining weak spots in the scorecard";

enum Command {
    Check,
    Report,
    Site,
    Verify,
    Audit,
}

fn parse_args() -> Result<(Command, Option<PathBuf>), String> {
    let mut args = std::env::args().skip(1);
    let Some(cmd) = args.next() else {
        return Err(USAGE.into());
    };
    let command = match cmd.as_str() {
        "check" => Command::Check,
        "report" => Command::Report,
        "site" => Command::Site,
        "verify" => Command::Verify,
        "audit" => Command::Audit,
        "-h" | "--help" => return Err(USAGE.into()),
        other => return Err(format!("unknown command: {other}\n\n{USAGE}")),
    };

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
    Ok((command, root))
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

fn report_is_current(page: &Path, expected: &str) -> Result<bool, std::io::Error> {
    let existing = std::fs::read_to_string(page)?;
    Ok(normalize_newlines(&existing) == normalize_newlines(expected))
}

struct ExtraData {
    standards: Standards,
    cities: Vec<CityReport>,
    fixes: Option<Fixes>,
    governance: Option<Governance>,
    regional: Option<Regional>,
    interconnect_model: Option<InterconnectModel>,
    east_metro_model: Option<EastMetroModel>,
    northeast_metro_model: Option<NortheastMetroModel>,
    joint_powers_model: Option<JointPowersModel>,
    st_paul_upgrade_model: Option<StPaulUpgradeModel>,
    blueprint: Option<Blueprint>,
}

fn load_extra(root: &Path) -> Result<Option<ExtraData>, String> {
    let std_path = root.join("data").join("standards.toml");
    if !std_path.is_file() {
        return Ok(None);
    }
    let std_text = std::fs::read_to_string(&std_path)
        .map_err(|e| format!("cannot read {}: {e}", std_path.display()))?;
    let standards = Standards::parse(&std_text)
        .map_err(|e| format!("{}: {e}", std_path.display()))?;

    let mut cities = Vec::new();
    let cities_dir = root.join("data").join("cities");
    if cities_dir.is_dir() {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(&cities_dir)
            .map_err(|e| format!("cannot read {}: {e}", cities_dir.display()))?
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("toml"))
            .collect();
        entries.sort();
        for path in entries {
            let text = std::fs::read_to_string(&path)
                .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
            let city = CityReport::parse(&text)
                .map_err(|e| format!("{}: {e}", path.display()))?;
            cities.push(city);
        }
    }

    let fixes_path = root.join("data").join("fixes.toml");
    let fixes = if fixes_path.is_file() {
        let text = std::fs::read_to_string(&fixes_path)
            .map_err(|e| format!("cannot read {}: {e}", fixes_path.display()))?;
        Some(Fixes::parse(&text).map_err(|e| format!("{}: {e}", fixes_path.display()))?)
    } else {
        None
    };

    let gov_path = root.join("data").join("governance.toml");
    let governance = if gov_path.is_file() {
        let text = std::fs::read_to_string(&gov_path)
            .map_err(|e| format!("cannot read {}: {e}", gov_path.display()))?;
        Some(Governance::parse(&text).map_err(|e| format!("{}: {e}", gov_path.display()))?)
    } else {
        None
    };

    let reg_path = root.join("data").join("regional.toml");
    let regional = if reg_path.is_file() {
        let text = std::fs::read_to_string(&reg_path)
            .map_err(|e| format!("cannot read {}: {e}", reg_path.display()))?;
        Some(Regional::parse(&text).map_err(|e| format!("{}: {e}", reg_path.display()))?)
    } else {
        None
    };

    let model_path = root.join("data").join("interconnect_model.toml");
    let interconnect_model = if model_path.is_file() {
        let text = std::fs::read_to_string(&model_path)
            .map_err(|e| format!("cannot read {}: {e}", model_path.display()))?;
        Some(
            InterconnectModel::parse(&text)
                .map_err(|e| format!("{}: {e}", model_path.display()))?,
        )
    } else {
        None
    };

    let em_path = root.join("data").join("east_metro_model.toml");
    let east_metro_model = if em_path.is_file() {
        let text = std::fs::read_to_string(&em_path)
            .map_err(|e| format!("cannot read {}: {e}", em_path.display()))?;
        Some(
            EastMetroModel::parse(&text)
                .map_err(|e| format!("{}: {e}", em_path.display()))?,
        )
    } else {
        None
    };

    let ne_path = root.join("data").join("northeast_metro_model.toml");
    let northeast_metro_model = if ne_path.is_file() {
        let text = std::fs::read_to_string(&ne_path)
            .map_err(|e| format!("cannot read {}: {e}", ne_path.display()))?;
        Some(
            NortheastMetroModel::parse(&text)
                .map_err(|e| format!("{}: {e}", ne_path.display()))?,
        )
    } else {
        None
    };

    let jp_path = root.join("data").join("joint_powers_model.toml");
    let joint_powers_model = if jp_path.is_file() {
        let text = std::fs::read_to_string(&jp_path)
            .map_err(|e| format!("cannot read {}: {e}", jp_path.display()))?;
        Some(
            JointPowersModel::parse(&text)
                .map_err(|e| format!("{}: {e}", jp_path.display()))?,
        )
    } else {
        None
    };

    let sp_path = root.join("data").join("st_paul_upgrade_model.toml");
    let st_paul_upgrade_model = if sp_path.is_file() {
        let text = std::fs::read_to_string(&sp_path)
            .map_err(|e| format!("cannot read {}: {e}", sp_path.display()))?;
        Some(
            StPaulUpgradeModel::parse(&text)
                .map_err(|e| format!("{}: {e}", sp_path.display()))?,
        )
    } else {
        None
    };

    let bp_path = root.join("data").join("blueprint.toml");
    let blueprint = if bp_path.is_file() {
        let text = std::fs::read_to_string(&bp_path)
            .map_err(|e| format!("cannot read {}: {e}", bp_path.display()))?;
        Some(Blueprint::parse(&text).map_err(|e| format!("{}: {e}", bp_path.display()))?)
    } else {
        None
    };

    Ok(Some(ExtraData {
        standards,
        cities,
        fixes,
        governance,
        regional,
        interconnect_model,
        east_metro_model,
        northeast_metro_model,
        joint_powers_model,
        st_paul_upgrade_model,
        blueprint,
    }))
}

fn check_doc_sync(page: &Path, expected: &str, fail_on_drift: bool) -> bool {
    match report_is_current(page, expected) {
        Ok(true) => true,
        Ok(false) => {
            if fail_on_drift {
                eprintln!("problem: {} is out of date; run `cargo run -- report`", page.display());
            } else {
                eprintln!("note: {} is out of date; run `cargo run -- report`", page.display());
            }
            false
        }
        Err(e) => {
            if fail_on_drift {
                eprintln!("cannot read {}: {e}", page.display());
            } else {
                eprintln!("note: {} is missing; run `cargo run -- report`", page.display());
            }
            false
        }
    }
}

fn summary_line(card: &Scorecard, extra: &Option<ExtraData>) -> String {
    match extra {
        None => format!("{} measures, no problems", card.metric.len()),
        Some(ex) => {
            let city_word = if ex.cities.len() == 1 { "city" } else { "cities" };
            match (&ex.fixes, &ex.governance) {
                (None, _) => format!(
                    "{} measures, {} standards, {} {city_word}, no problems",
                    card.metric.len(),
                    ex.standards.standard.len(),
                    ex.cities.len()
                ),
                (Some(fx), None) => format!(
                    "{} measures, {} standards, {} {city_word}, {} fixes, {} projects, no problems",
                    card.metric.len(),
                    ex.standards.standard.len(),
                    ex.cities.len(),
                    fx.fix.len(),
                    fx.project.len()
                ),
                (Some(fx), Some(gov)) => format!(
                    "{} measures, {} standards, {} {city_word}, {} fixes, {} projects, {} bodies, {} streams, {} seams, no problems",
                    card.metric.len(),
                    ex.standards.standard.len(),
                    ex.cities.len(),
                    fx.fix.len(),
                    fx.project.len(),
                    gov.body.len(),
                    gov.funding_stream.len(),
                    gov.seam.len()
                ),
            }
        }
    }
}

fn main() -> ExitCode {
    let (command, explicit_root) = match parse_args() {
        Ok(parsed) => parsed,
        Err(msg) => {
            eprintln!("{msg}");
            return ExitCode::FAILURE;
        }
    };

    let root = find_root(explicit_root);
    let data = root.join("data").join("scorecard.toml");
    let text = match std::fs::read_to_string(&data) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("cannot read {}: {e}", data.display());
            return ExitCode::FAILURE;
        }
    };
    let card = match Scorecard::parse(&text) {
        Ok(card) => card,
        Err(e) => {
            eprintln!("{}: {e}", data.display());
            return ExitCode::FAILURE;
        }
    };
    let mut problems = card.check();

    let extra = match load_extra(&root) {
        Ok(loaded) => loaded,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    if let Some(ex) = &extra {
        problems.extend(ex.standards.check());
        let mut seen_cities = HashSet::new();
        for city in &ex.cities {
            if !seen_cities.insert(city.id.as_str()) {
                problems.push(format!("city.{}: id used twice across data/cities", city.id));
            }
            problems.extend(city.check(&ex.standards));
        }
        if let Some(sp) = &ex.st_paul_upgrade_model {
            problems.extend(sp.check(&ex.cities));
        }
        if let Some(fx) = &ex.fixes {
            problems.extend(fx.check(&ex.standards, &ex.cities));
            if let Some(gov) = &ex.governance {
                problems.extend(gov.check(&card, &ex.standards, &ex.cities, fx));
                if let Some(bp) = &ex.blueprint {
                    problems.extend(bp.check(&ex.cities, gov));
                }
            } else if ex.blueprint.is_some() {
                problems.push("blueprint: data/blueprint.toml requires data/governance.toml".into());
            }
            if let Some(reg) = &ex.regional {
                problems.extend(reg.check(&ex.cities, fx));
                if let Some(m) = &ex.interconnect_model {
                    problems.extend(m.check(reg));
                }
                if let Some(em) = &ex.east_metro_model {
                    problems.extend(em.check(reg));
                }
                if let Some(ne) = &ex.northeast_metro_model {
                    problems.extend(ne.check(reg));
                }
                if let Some(jp) = &ex.joint_powers_model {
                    problems.extend(jp.check(reg));
                }
            } else {
                if ex.interconnect_model.is_some() {
                    problems.push("interconnect_model: data/interconnect_model.toml requires data/regional.toml".into());
                }
                if ex.east_metro_model.is_some() {
                    problems.push("east_metro_model: data/east_metro_model.toml requires data/regional.toml".into());
                }
                if ex.northeast_metro_model.is_some() {
                    problems.push("northeast_metro_model: data/northeast_metro_model.toml requires data/regional.toml".into());
                }
                if ex.joint_powers_model.is_some() {
                    problems.push("joint_powers_model: data/joint_powers_model.toml requires data/regional.toml".into());
                }
            }
        } else {
            if ex.governance.is_some() {
                problems.push("governance: data/governance.toml requires data/fixes.toml".into());
            }
            if ex.regional.is_some() {
                problems.push("regional: data/regional.toml requires data/fixes.toml".into());
            }
        }
    }

    if !problems.is_empty() {
        for p in &problems {
            eprintln!("problem: {p}");
        }
        return ExitCode::FAILURE;
    }

    let docs = root.join("docs");
    let page = docs.join("SCORECARD.md");
    let std_page = docs.join("STANDARDS.md");
    let fix_page = docs.join("FIXES.md");
    let gov_page = docs.join("GOVERNANCE.md");
    let reg_page = docs.join("REGIONAL.md");
    let bp_page = docs.join("BLUEPRINT.md");
    match command {
        Command::Check => {
            println!("{}", summary_line(&card, &extra));
            check_doc_sync(&page, &report(&card), false);
            if let Some(ex) = &extra {
                check_doc_sync(
                    &std_page,
                    &standards_report(&ex.standards, &ex.cities, ex.st_paul_upgrade_model.as_ref()),
                    false,
                );
                if let Some(fx) = &ex.fixes {
                    check_doc_sync(&fix_page, &fixes_report(fx, &ex.standards, &ex.cities), false);
                    if let Some(gov) = &ex.governance {
                        check_doc_sync(&gov_page, &governance_report(gov, &card, &ex.standards, &ex.cities, fx), false);
                        if let Some(bp) = &ex.blueprint {
                            let rollup = compute_rollup(
                                ex.regional.as_ref(),
                                ex.interconnect_model.as_ref(),
                                ex.east_metro_model.as_ref(),
                                ex.northeast_metro_model.as_ref(),
                                ex.joint_powers_model.as_ref(),
                                ex.st_paul_upgrade_model.as_ref(),
                            );
                            check_doc_sync(&bp_page, &blueprint_report(bp, &rollup, &ex.cities, gov), false);
                        }
                    }
                    if let Some(reg) = &ex.regional {
                        check_doc_sync(
                            &reg_page,
                            &regional_report(
                                reg,
                                &ex.cities,
                                fx,
                                ex.interconnect_model.as_ref(),
                                ex.east_metro_model.as_ref(),
                                ex.northeast_metro_model.as_ref(),
                                ex.joint_powers_model.as_ref(),
                            ),
                            false,
                        );
                    }
                }
            }
        }
        Command::Report => {
            if let Err(e) = std::fs::create_dir_all(&docs) {
                eprintln!("cannot create {}: {e}", docs.display());
                return ExitCode::FAILURE;
            }
            if let Err(e) = std::fs::write(&page, report(&card)) {
                eprintln!("cannot write {}: {e}", page.display());
                return ExitCode::FAILURE;
            }
            println!("{}", summary_line(&card, &extra));
            println!("wrote {}", page.display());
            if let Some(ex) = &extra {
                if let Err(e) = std::fs::write(
                    &std_page,
                    standards_report(&ex.standards, &ex.cities, ex.st_paul_upgrade_model.as_ref()),
                ) {
                    eprintln!("cannot write {}: {e}", std_page.display());
                    return ExitCode::FAILURE;
                }
                println!("wrote {}", std_page.display());
                if let Some(fx) = &ex.fixes {
                    if let Err(e) = std::fs::write(&fix_page, fixes_report(fx, &ex.standards, &ex.cities)) {
                        eprintln!("cannot write {}: {e}", fix_page.display());
                        return ExitCode::FAILURE;
                    }
                    println!("wrote {}", fix_page.display());
                    if let Some(gov) = &ex.governance {
                        if let Err(e) = std::fs::write(&gov_page, governance_report(gov, &card, &ex.standards, &ex.cities, fx)) {
                            eprintln!("cannot write {}: {e}", gov_page.display());
                            return ExitCode::FAILURE;
                        }
                        println!("wrote {}", gov_page.display());
                        if let Some(bp) = &ex.blueprint {
                            let rollup = compute_rollup(
                                ex.regional.as_ref(),
                                ex.interconnect_model.as_ref(),
                                ex.east_metro_model.as_ref(),
                                ex.northeast_metro_model.as_ref(),
                                ex.joint_powers_model.as_ref(),
                                ex.st_paul_upgrade_model.as_ref(),
                            );
                            if let Err(e) = std::fs::write(&bp_page, blueprint_report(bp, &rollup, &ex.cities, gov)) {
                                eprintln!("cannot write {}: {e}", bp_page.display());
                                return ExitCode::FAILURE;
                            }
                            println!("wrote {}", bp_page.display());
                        }
                    }
                    if let Some(reg) = &ex.regional {
                        if let Err(e) = std::fs::write(
                            &reg_page,
                            regional_report(
                                reg,
                                &ex.cities,
                                fx,
                                ex.interconnect_model.as_ref(),
                                ex.east_metro_model.as_ref(),
                                ex.northeast_metro_model.as_ref(),
                                ex.joint_powers_model.as_ref(),
                            ),
                        ) {
                            eprintln!("cannot write {}: {e}", reg_page.display());
                            return ExitCode::FAILURE;
                        }
                        println!("wrote {}", reg_page.display());
                    }
                }
            }
        }
        Command::Site => {
            let Some(ex) = &extra else {
                eprintln!("site requires data/standards.toml, data/cities/*.toml, data/fixes.toml and data/governance.toml");
                return ExitCode::FAILURE;
            };
            let (Some(fx), Some(gov)) = (&ex.fixes, &ex.governance) else {
                eprintln!("site requires data/fixes.toml and data/governance.toml");
                return ExitCode::FAILURE;
            };
            let bundle = build_site(
                &card,
                &ex.standards,
                &ex.cities,
                fx,
                gov,
                ex.regional.as_ref(),
                ex.interconnect_model.as_ref(),
                ex.east_metro_model.as_ref(),
                ex.northeast_metro_model.as_ref(),
                ex.joint_powers_model.as_ref(),
                ex.st_paul_upgrade_model.as_ref(),
                ex.blueprint.as_ref(),
            );
            let site_dir = root.join("site");
            if let Err(e) = std::fs::create_dir_all(&site_dir) {
                eprintln!("cannot create {}: {e}", site_dir.display());
                return ExitCode::FAILURE;
            }
            for (name, content) in [
                ("index.html", &bundle.index_html),
                ("style.css", &bundle.style_css),
                ("app.js", &bundle.app_js),
            ] {
                let path = site_dir.join(name);
                if let Err(e) = std::fs::write(&path, content) {
                    eprintln!("cannot write {}: {e}", path.display());
                    return ExitCode::FAILURE;
                }
                println!("wrote {}", path.display());
            }
            println!("{}", summary_line(&card, &extra));
        }
        Command::Verify => {
            let mut ok = check_doc_sync(&page, &report(&card), true);
            if let Some(ex) = &extra {
                ok &= check_doc_sync(
                    &std_page,
                    &standards_report(&ex.standards, &ex.cities, ex.st_paul_upgrade_model.as_ref()),
                    true,
                );
                if let Some(fx) = &ex.fixes {
                    ok &= check_doc_sync(&fix_page, &fixes_report(fx, &ex.standards, &ex.cities), true);
                    if let Some(gov) = &ex.governance {
                        ok &= check_doc_sync(&gov_page, &governance_report(gov, &card, &ex.standards, &ex.cities, fx), true);
                        if let Some(bp) = &ex.blueprint {
                            let rollup = compute_rollup(
                                ex.regional.as_ref(),
                                ex.interconnect_model.as_ref(),
                                ex.east_metro_model.as_ref(),
                                ex.northeast_metro_model.as_ref(),
                                ex.joint_powers_model.as_ref(),
                                ex.st_paul_upgrade_model.as_ref(),
                            );
                            ok &= check_doc_sync(&bp_page, &blueprint_report(bp, &rollup, &ex.cities, gov), true);
                        }
                        if let Some(reg) = &ex.regional {
                            ok &= check_doc_sync(
                                &reg_page,
                                &regional_report(
                                    reg,
                                    &ex.cities,
                                    fx,
                                    ex.interconnect_model.as_ref(),
                                    ex.east_metro_model.as_ref(),
                                    ex.northeast_metro_model.as_ref(),
                                    ex.joint_powers_model.as_ref(),
                                ),
                                true,
                            );
                        }
                        let site_dir = root.join("site");
                        if site_dir.join("index.html").is_file() {
                            let bundle = build_site(
                                &card,
                                &ex.standards,
                                &ex.cities,
                                fx,
                                gov,
                                ex.regional.as_ref(),
                                ex.interconnect_model.as_ref(),
                                ex.east_metro_model.as_ref(),
                                ex.northeast_metro_model.as_ref(),
                                ex.joint_powers_model.as_ref(),
                                ex.st_paul_upgrade_model.as_ref(),
                                ex.blueprint.as_ref(),
                            );
                            for (name, expected) in [
                                ("index.html", &bundle.index_html),
                                ("style.css", &bundle.style_css),
                                ("app.js", &bundle.app_js),
                            ] {
                                let p = site_dir.join(name);
                                match report_is_current(&p, expected) {
                                    Ok(true) => {}
                                    Ok(false) => {
                                        eprintln!("problem: {} is out of date; run `cargo run -- site`", p.display());
                                        ok = false;
                                    }
                                    Err(e) => {
                                        eprintln!("cannot read {}: {e}", p.display());
                                        ok = false;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if !ok {
                return ExitCode::FAILURE;
            }
            println!("{}, docs are up to date", summary_line(&card, &extra));
        }
        Command::Audit => {
            let bubbles = card.audit();
            println!("{} measures, {} weak spots:", card.metric.len(), bubbles.len());
            for b in &bubbles {
                println!("  - {}: {}", b.metric_id, b.detail);
            }
        }
    }
    ExitCode::SUCCESS
}
