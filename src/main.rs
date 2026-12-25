#![forbid(unsafe_code)]

use mnwater::blueprint::{blueprint_report, compute_rollup, Blueprint};
use mnwater::fixes::{fixes_report_for, Fixes};
use mnwater::governance::{governance_report_for, Governance};
use mnwater::profile::{ClimateProfile, Profile, PyramidTier};
use mnwater::regional::{
    regional_report, EastMetroModel, InterconnectModel, JointPowersModel, NortheastMetroModel,
    Regional,
};
use mnwater::site::{
    build_national_directory, build_site_with_states, compute_pyramid_tier, state_links_for,
    SiteStateLink, StateDirectoryRow,
};
use mnwater::standards::{standards_report_for, CityReport, StPaulUpgradeModel, Standards};
use mnwater::template::{init_state, slugify_id, InitSpec};
use mnwater::{normalize_newlines, report_for, Scorecard};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: mnwater <check | report | site | verify | audit | init> [options]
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
            "--id" => id = Some(args.next().ok_or_else(|| format!("--id requires a value\n\n{USAGE}"))?),
            "--name" => name = Some(args.next().ok_or_else(|| format!("--name requires a value\n\n{USAGE}"))?),
            "--short" => short_name = Some(args.next().ok_or_else(|| format!("--short requires a value\n\n{USAGE}"))?),
            "--metro" => metro_name = Some(args.next().ok_or_else(|| format!("--metro requires a value\n\n{USAGE}"))?),
            "--city" => flagship_city = Some(args.next().ok_or_else(|| format!("--city requires a value\n\n{USAGE}"))?),
            "--city-id" => flagship_city_id = Some(args.next().ok_or_else(|| format!("--city-id requires a value\n\n{USAGE}"))?),
            "--agency" => health_agency = Some(args.next().ok_or_else(|| format!("--agency requires a value\n\n{USAGE}"))?),
            "--climate" => {
                let raw = args.next().ok_or_else(|| format!("--climate requires a value\n\n{USAGE}"))?;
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
        let letters: String = name.chars().filter(|c| c.is_ascii_alphabetic()).take(2).collect();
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

fn load_profile(root: &Path) -> Result<Profile, String> {
    let path = root.join("data").join("profile.toml");
    if !path.is_file() {
        return Ok(Profile::minnesota_default());
    }
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    Profile::parse(&text).map_err(|e| format!("{}: {e}", path.display()))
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

struct StatePack {
    root: PathBuf,
    profile: Profile,
    card: Scorecard,
    extra: Option<ExtraData>,
}

impl StatePack {
    fn load(root: PathBuf) -> Result<Self, String> {
        let profile = load_profile(&root)?;
        let data = root.join("data").join("scorecard.toml");
        let text = std::fs::read_to_string(&data)
            .map_err(|e| format!("cannot read {}: {e}", data.display()))?;
        let card = Scorecard::parse(&text).map_err(|e| format!("{}: {e}", data.display()))?;
        let extra = load_extra(&root)?;
        Ok(Self {
            root,
            profile,
            card,
            extra,
        })
    }

    fn validate(&self) -> Vec<String> {
        let mut problems = self.profile.check();
        problems.extend(self.card.check_for(&self.profile));
        if let Some(ex) = &self.extra {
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
                    problems.extend(gov.check_for(
                        &self.card,
                        &ex.standards,
                        &ex.cities,
                        fx,
                        &self.profile,
                    ));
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
        problems
    }

    fn check_docs(&self, fail_on_drift: bool) -> bool {
        let docs = self.root.join("docs");
        let mut ok = check_doc_sync(
            &docs.join("SCORECARD.md"),
            &report_for(&self.card, &self.profile),
            fail_on_drift,
        );
        if let Some(ex) = &self.extra {
            ok &= check_doc_sync(
                &docs.join("STANDARDS.md"),
                &standards_report_for(
                    &ex.standards,
                    &ex.cities,
                    ex.st_paul_upgrade_model.as_ref(),
                    &self.profile,
                ),
                fail_on_drift,
            );
            if let Some(fx) = &ex.fixes {
                ok &= check_doc_sync(
                    &docs.join("FIXES.md"),
                    &fixes_report_for(fx, &ex.standards, &ex.cities, &self.profile),
                    fail_on_drift,
                );
                if let Some(gov) = &ex.governance {
                    ok &= check_doc_sync(
                        &docs.join("GOVERNANCE.md"),
                        &governance_report_for(
                            gov,
                            &self.card,
                            &ex.standards,
                            &ex.cities,
                            fx,
                            &self.profile,
                        ),
                        fail_on_drift,
                    );
                    if let Some(bp) = &ex.blueprint {
                        let rollup = compute_rollup(
                            ex.regional.as_ref(),
                            ex.interconnect_model.as_ref(),
                            ex.east_metro_model.as_ref(),
                            ex.northeast_metro_model.as_ref(),
                            ex.joint_powers_model.as_ref(),
                            ex.st_paul_upgrade_model.as_ref(),
                        );
                        ok &= check_doc_sync(
                            &docs.join("BLUEPRINT.md"),
                            &blueprint_report(bp, &rollup, &ex.cities, gov),
                            fail_on_drift,
                        );
                    }
                }
                if let Some(reg) = &ex.regional {
                    ok &= check_doc_sync(
                        &docs.join("REGIONAL.md"),
                        &regional_report(
                            reg,
                            &ex.cities,
                            fx,
                            ex.interconnect_model.as_ref(),
                            ex.east_metro_model.as_ref(),
                            ex.northeast_metro_model.as_ref(),
                            ex.joint_powers_model.as_ref(),
                        ),
                        fail_on_drift,
                    );
                }
            }
        }
        ok
    }

    fn write_docs(&self) -> Result<(), String> {
        let docs = self.root.join("docs");
        std::fs::create_dir_all(&docs)
            .map_err(|e| format!("cannot create {}: {e}", docs.display()))?;
        let write_page = |name: &str, content: String| -> Result<(), String> {
            let path = docs.join(name);
            std::fs::write(&path, content)
                .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
            println!("wrote {}", path.display());
            Ok(())
        };

        write_page("SCORECARD.md", report_for(&self.card, &self.profile))?;
        if let Some(ex) = &self.extra {
            write_page(
                "STANDARDS.md",
                standards_report_for(
                    &ex.standards,
                    &ex.cities,
                    ex.st_paul_upgrade_model.as_ref(),
                    &self.profile,
                ),
            )?;
            if let Some(fx) = &ex.fixes {
                write_page(
                    "FIXES.md",
                    fixes_report_for(fx, &ex.standards, &ex.cities, &self.profile),
                )?;
                if let Some(gov) = &ex.governance {
                    write_page(
                        "GOVERNANCE.md",
                        governance_report_for(
                            gov,
                            &self.card,
                            &ex.standards,
                            &ex.cities,
                            fx,
                            &self.profile,
                        ),
                    )?;
                    if let Some(bp) = &ex.blueprint {
                        let rollup = compute_rollup(
                            ex.regional.as_ref(),
                            ex.interconnect_model.as_ref(),
                            ex.east_metro_model.as_ref(),
                            ex.northeast_metro_model.as_ref(),
                            ex.joint_powers_model.as_ref(),
                            ex.st_paul_upgrade_model.as_ref(),
                        );
                        write_page("BLUEPRINT.md", blueprint_report(bp, &rollup, &ex.cities, gov))?;
                    }
                }
                if let Some(reg) = &ex.regional {
                    write_page(
                        "REGIONAL.md",
                        regional_report(
                            reg,
                            &ex.cities,
                            fx,
                            ex.interconnect_model.as_ref(),
                            ex.east_metro_model.as_ref(),
                            ex.northeast_metro_model.as_ref(),
                            ex.joint_powers_model.as_ref(),
                        ),
                    )?;
                }
            }
        }
        Ok(())
    }

    fn pyramid_tier(&self) -> PyramidTier {
        match &self.extra {
            Some(ex) => match &ex.governance {
                Some(gov) => compute_pyramid_tier(
                    &self.profile,
                    &ex.cities,
                    gov,
                    ex.blueprint.as_ref(),
                ),
                None => PyramidTier::L1Baseline,
            },
            None => PyramidTier::L1Baseline,
        }
    }

    fn directory_row(&self, href: String) -> StateDirectoryRow {
        let metric_val = |id: &str| {
            self.card
                .metric
                .iter()
                .find(|m| m.id == id)
                .and_then(|m| m.state.value)
        };
        StateDirectoryRow {
            id: self.profile.id.clone(),
            name: self.profile.name.clone(),
            short_name: self.profile.short_name.clone(),
            href,
            tier: self.pyramid_tier(),
            climate: self.profile.climate,
            funding_need_bn: metric_val("funding_need"),
            lead_lines: metric_val("lead_lines"),
            water_systems: metric_val("water_systems"),
            private_well_people: metric_val("private_well_people"),
            home_use_l: metric_val("home_use"),
            cities_count: self.extra.as_ref().map_or(0, |ex| ex.cities.len()),
            measured_count: self
                .card
                .metric
                .iter()
                .filter(|m| m.state.value.is_some())
                .count(),
            total_metrics: self.card.metric.len(),
            federal_triage: self.profile.federal_triage.clone(),
        }
    }

    fn build_site_bundle(
        &self,
        states: &[SiteStateLink],
        asset_prefix: &str,
        directory_href: &str,
    ) -> Result<mnwater::site::SiteBundle, String> {
        let Some(ex) = &self.extra else {
            return Err(format!(
                "{}: site requires data/standards.toml, data/cities/*.toml, data/fixes.toml and data/governance.toml",
                self.profile.id
            ));
        };
        let (Some(fx), Some(gov)) = (&ex.fixes, &ex.governance) else {
            return Err(format!(
                "{}: site requires data/fixes.toml and data/governance.toml",
                self.profile.id
            ));
        };
        let tier = self.pyramid_tier();
        Ok(build_site_with_states(
            &self.card,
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
            &self.profile,
            states,
            tier,
            asset_prefix,
            directory_href,
        ))
    }

    fn write_site(
        &self,
        site_dir: &Path,
        states: &[SiteStateLink],
        shared_assets: bool,
    ) -> Result<(), String> {
        let asset_prefix = if shared_assets { "../" } else { "" };
        let directory_href = if shared_assets {
            "../states.html"
        } else {
            "states.html"
        };
        let bundle = self.build_site_bundle(states, asset_prefix, directory_href)?;
        std::fs::create_dir_all(site_dir)
            .map_err(|e| format!("cannot create {}: {e}", site_dir.display()))?;
        let index_path = site_dir.join("index.html");
        std::fs::write(&index_path, &bundle.index_html)
            .map_err(|e| format!("cannot write {}: {e}", index_path.display()))?;
        println!("wrote {}", index_path.display());
        if !shared_assets {
            for (name, content) in [("style.css", &bundle.style_css), ("app.js", &bundle.app_js)] {
                let path = site_dir.join(name);
                std::fs::write(&path, content)
                    .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
                println!("wrote {}", path.display());
            }
        }
        Ok(())
    }

    fn verify_site(
        &self,
        site_dir: &Path,
        states: &[SiteStateLink],
        shared_assets: bool,
    ) -> bool {
        if !site_dir.join("index.html").is_file() {
            return true;
        }
        let asset_prefix = if shared_assets { "../" } else { "" };
        let directory_href = if shared_assets {
            "../states.html"
        } else {
            "states.html"
        };
        let Ok(bundle) = self.build_site_bundle(states, asset_prefix, directory_href) else {
            return true;
        };
        let mut ok = true;
        let files: Vec<(&str, &str)> = if shared_assets {
            vec![("index.html", &bundle.index_html)]
        } else {
            vec![
                ("index.html", &bundle.index_html),
                ("style.css", &bundle.style_css),
                ("app.js", &bundle.app_js),
            ]
        };
        for (name, expected) in files {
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
        ok
    }
}

fn discover_child_states(root: &Path) -> Result<Vec<StatePack>, String> {
    let states_dir = root.join("states");
    if !states_dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(&states_dir)
        .map_err(|e| format!("cannot read {}: {e}", states_dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_dir() && p.join("data").join("scorecard.toml").is_file())
        .collect();
    dirs.sort();
    let mut packs = Vec::new();
    for dir in dirs {
        packs.push(StatePack::load(dir)?);
    }
    packs.sort_by(|a, b| a.profile.name.cmp(&b.profile.name));
    Ok(packs)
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
    let primary = match StatePack::load(root.clone()) {
        Ok(pack) => pack,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let children = match discover_child_states(&root) {
        Ok(packs) => packs,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };

    let mut problems = primary.validate();
    let mut seen_state_ids = HashSet::new();
    seen_state_ids.insert(primary.profile.id.clone());
    for child in &children {
        if !seen_state_ids.insert(child.profile.id.clone()) {
            problems.push(format!(
                "states/{}: duplicate state id '{}'",
                child.profile.id, child.profile.id
            ));
        }
        for p in child.validate() {
            problems.push(format!("[{}] {p}", child.profile.id));
        }
    }

    if !problems.is_empty() {
        for p in &problems {
            eprintln!("problem: {p}");
        }
        return ExitCode::FAILURE;
    }

    let root_tier = primary.pyramid_tier();
    let child_meta: Vec<(&Profile, PyramidTier)> = children
        .iter()
        .map(|c| (&c.profile, c.pyramid_tier()))
        .collect();
    let build_dir_html = || -> String {
        let mut rows = Vec::with_capacity(1 + children.len());
        rows.push(primary.directory_row("index.html".into()));
        for child in &children {
            rows.push(child.directory_row(format!("{}/index.html", child.profile.id)));
        }
        let dir_links = state_links_for(&primary.profile, root_tier, &child_meta, "__directory__");
        build_national_directory(&rows, &dir_links)
    };

    match command {
        Command::Check(_) => {
            println!("{}", summary_line(&primary.card, &primary.extra));
            primary.check_docs(false);
            for child in &children {
                println!("[{}] {}", child.profile.id, summary_line(&child.card, &child.extra));
                child.check_docs(false);
            }
        }
        Command::Report(_) => {
            println!("{}", summary_line(&primary.card, &primary.extra));
            if let Err(e) = primary.write_docs() {
                eprintln!("{e}");
                return ExitCode::FAILURE;
            }
            for child in &children {
                println!("[{}] {}", child.profile.id, summary_line(&child.card, &child.extra));
                if let Err(e) = child.write_docs() {
                    eprintln!("{e}");
                    return ExitCode::FAILURE;
                }
            }
        }
        Command::Site(_) => {
            let root_links = state_links_for(&primary.profile, root_tier, &child_meta, &primary.profile.id);
            if let Err(e) = primary.write_site(&root.join("site"), &root_links, false) {
                eprintln!("{e}");
                return ExitCode::FAILURE;
            }
            println!("{}", summary_line(&primary.card, &primary.extra));
            if !children.is_empty() {
                let dir_path = root.join("site").join("states.html");
                if let Err(e) = std::fs::write(&dir_path, build_dir_html()) {
                    eprintln!("cannot write {}: {e}", dir_path.display());
                    return ExitCode::FAILURE;
                }
                println!("wrote {}", dir_path.display());
            }
            for child in &children {
                let links = state_links_for(&primary.profile, root_tier, &child_meta, &child.profile.id);
                let child_site_dir = root.join("site").join(&child.profile.id);
                if let Err(e) = child.write_site(&child_site_dir, &links, true) {
                    eprintln!("{e}");
                    return ExitCode::FAILURE;
                }
                println!("[{}] {}", child.profile.id, summary_line(&child.card, &child.extra));
            }
        }
        Command::Verify(_) => {
            let mut ok = primary.check_docs(true);
            let root_links = state_links_for(&primary.profile, root_tier, &child_meta, &primary.profile.id);
            ok &= primary.verify_site(&root.join("site"), &root_links, false);
            if !children.is_empty() && root.join("site").join("index.html").is_file() {
                let dir_path = root.join("site").join("states.html");
                match report_is_current(&dir_path, &build_dir_html()) {
                    Ok(true) => {}
                    Ok(false) => {
                        eprintln!("problem: {} is out of date; run `cargo run -- site`", dir_path.display());
                        ok = false;
                    }
                    Err(e) => {
                        eprintln!("cannot read {}: {e}", dir_path.display());
                        ok = false;
                    }
                }
            }
            for child in &children {
                ok &= child.check_docs(true);
                let links = state_links_for(&primary.profile, root_tier, &child_meta, &child.profile.id);
                let child_site_dir = root.join("site").join(&child.profile.id);
                if root.join("site").join("index.html").is_file() {
                    if !child_site_dir.join("index.html").is_file() {
                        eprintln!(
                            "problem: {} is missing; run `cargo run -- site`",
                            child_site_dir.join("index.html").display()
                        );
                        ok = false;
                    } else {
                        ok &= child.verify_site(&child_site_dir, &links, true);
                    }
                }
            }
            if !ok {
                return ExitCode::FAILURE;
            }
            println!("{}, docs are up to date", summary_line(&primary.card, &primary.extra));
            for child in &children {
                println!(
                    "[{}] {}, docs are up to date",
                    child.profile.id,
                    summary_line(&child.card, &child.extra)
                );
            }
        }
        Command::Audit(_) => {
            let bubbles = primary.card.audit_for(&primary.profile);
            println!("{} measures, {} weak spots:", primary.card.metric.len(), bubbles.len());
            for b in &bubbles {
                println!("  - {}: {}", b.metric_id, b.detail);
            }
            for child in &children {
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
