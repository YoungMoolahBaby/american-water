//! Unified multi-state workspace loader, validator, and report/site orchestrator.
//!
//! Shared by the `american-water` CLI and integration tests so discovery, cross-file
//! validation, Markdown generation, and site verification have one source of truth.

#![forbid(unsafe_code)]

use crate::blueprint::{blueprint_report_for, compute_rollup, Blueprint};
use crate::counties::{build_national_index_json, CountyDataset, ZipCrosswalk};
use crate::fixes::{fixes_report_for, Fixes};
use crate::governance::{governance_report_for, Governance};
use crate::profile::{Profile, PyramidTier};
use crate::regional::{
    regional_report_with_models, EastMetroModel, InterconnectModel, JointPowersModel,
    NortheastMetroModel, Regional, StateModel,
};
use crate::site::{
    build_national_directory_with_cities, build_site_full, compute_pyramid_tier,
    national_rank_contexts, state_links_for, NationalCityRow, NationalRankContext, SiteBundle,
    SiteStateLink, StateDirectoryRow,
};
use crate::standards::{
    standards_report_for, CityReport, CityStatus, StPaulUpgradeModel, Standards,
};
use crate::{normalize_newlines, report_for, Scorecard};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// Optional state data files beyond `scorecard.toml`.
pub struct ExtraData {
    pub standards: Standards,
    pub cities: Vec<CityReport>,
    pub fixes: Option<Fixes>,
    pub governance: Option<Governance>,
    pub regional: Option<Regional>,
    pub interconnect_model: Option<InterconnectModel>,
    pub east_metro_model: Option<EastMetroModel>,
    pub northeast_metro_model: Option<NortheastMetroModel>,
    pub joint_powers_model: Option<JointPowersModel>,
    pub st_paul_upgrade_model: Option<StPaulUpgradeModel>,
    pub state_models: Vec<StateModel>,
    pub blueprint: Option<Blueprint>,
    pub counties: Option<CountyDataset>,
}

/// One complete jurisdiction pack (Minnesota at root, or any child under `states/<id>/`).
pub struct StatePack {
    pub root: PathBuf,
    pub profile: Profile,
    pub card: Scorecard,
    pub extra: Option<ExtraData>,
}

/// Complete multi-state workspace: flagship root pack plus all discovered child states.
pub struct NationalWorkspace {
    pub root: PathBuf,
    pub primary: StatePack,
    pub children: Vec<StatePack>,
    pub zips: Option<ZipCrosswalk>,
}

fn load_optional_toml<T, E: std::fmt::Display>(
    path: &Path,
    parse: fn(&str) -> Result<T, E>,
) -> Result<Option<T>, String> {
    if !path.is_file() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let parsed = parse(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(Some(parsed))
}

fn load_profile(root: &Path) -> Result<Profile, String> {
    match load_optional_toml(&root.join("data").join("profile.toml"), Profile::parse)? {
        Some(p) => Ok(p),
        None => Ok(Profile::minnesota_default()),
    }
}

fn load_extra(root: &Path) -> Result<Option<ExtraData>, String> {
    let data = root.join("data");
    let Some(standards) = load_optional_toml(&data.join("standards.toml"), Standards::parse)?
    else {
        return Ok(None);
    };

    let mut cities = Vec::new();
    let cities_dir = data.join("cities");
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

    Ok(Some(ExtraData {
        standards,
        cities,
        fixes: load_optional_toml(&data.join("fixes.toml"), Fixes::parse)?,
        governance: load_optional_toml(&data.join("governance.toml"), Governance::parse)?,
        regional: load_optional_toml(&data.join("regional.toml"), Regional::parse)?,
        interconnect_model: load_optional_toml(
            &data.join("interconnect_model.toml"),
            InterconnectModel::parse,
        )?,
        east_metro_model: load_optional_toml(
            &data.join("east_metro_model.toml"),
            EastMetroModel::parse,
        )?,
        northeast_metro_model: load_optional_toml(
            &data.join("northeast_metro_model.toml"),
            NortheastMetroModel::parse,
        )?,
        joint_powers_model: load_optional_toml(
            &data.join("joint_powers_model.toml"),
            JointPowersModel::parse,
        )?,
        st_paul_upgrade_model: load_optional_toml(
            &data.join("st_paul_upgrade_model.toml"),
            StPaulUpgradeModel::parse,
        )?,
        state_models: load_state_models(&data.join("models"))?,
        blueprint: load_optional_toml(&data.join("blueprint.toml"), Blueprint::parse)?,
        counties: load_optional_toml(&data.join("counties.toml"), CountyDataset::parse)?,
    }))
}

fn load_state_models(models_dir: &Path) -> Result<Vec<StateModel>, String> {
    if !models_dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut entries: Vec<PathBuf> = std::fs::read_dir(models_dir)
        .map_err(|e| format!("cannot read {}: {e}", models_dir.display()))?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("toml"))
        .collect();
    entries.sort();
    let mut out = Vec::with_capacity(entries.len());
    for path in entries {
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let model = StateModel::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        out.push(model);
    }
    Ok(out)
}

pub fn report_is_current(page: &Path, expected: &str) -> Result<bool, std::io::Error> {
    let existing = std::fs::read_to_string(page)?;
    Ok(normalize_newlines(&existing) == normalize_newlines(expected))
}

fn check_doc_sync(page: &Path, expected: &str, fail_on_drift: bool) -> bool {
    match report_is_current(page, expected) {
        Ok(true) => true,
        Ok(false) => {
            if fail_on_drift {
                eprintln!(
                    "problem: {} is out of date; run `cargo run -- report`",
                    page.display()
                );
            } else {
                eprintln!(
                    "note: {} is out of date; run `cargo run -- report`",
                    page.display()
                );
            }
            false
        }
        Err(e) => {
            if fail_on_drift {
                eprintln!("cannot read {}: {e}", page.display());
            } else {
                eprintln!(
                    "note: {} is missing; run `cargo run -- report`",
                    page.display()
                );
            }
            false
        }
    }
}

impl StatePack {
    pub fn load(root: PathBuf) -> Result<Self, String> {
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

    pub fn summary_line(&self) -> String {
        match &self.extra {
            None => format!("{} measures, no problems", self.card.metric.len()),
            Some(ex) => {
                let city_word = if ex.cities.len() == 1 { "city" } else { "cities" };
                match (&ex.fixes, &ex.governance) {
                    (None, _) => format!(
                        "{} measures, {} standards, {} {city_word}, no problems",
                        self.card.metric.len(),
                        ex.standards.standard.len(),
                        ex.cities.len()
                    ),
                    (Some(fx), None) => format!(
                        "{} measures, {} standards, {} {city_word}, {} fixes, {} projects, no problems",
                        self.card.metric.len(),
                        ex.standards.standard.len(),
                        ex.cities.len(),
                        fx.fix.len(),
                        fx.project.len()
                    ),
                    (Some(fx), Some(gov)) => format!(
                        "{} measures, {} standards, {} {city_word}, {} fixes, {} projects, {} bodies, {} streams, {} seams, no problems",
                        self.card.metric.len(),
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

    pub fn validate(&self) -> Vec<String> {
        let mut problems = self.profile.check();
        problems.extend(self.card.check_for(&self.profile));

        // Cross-check federal_triage against federal-sourced scorecard metrics so they never drift.
        if let Some(ft) = &self.profile.federal_triage {
            for m in &self.card.metric {
                let src = m.state.source.as_deref().unwrap_or("");
                if m.id == "pfas" && src.contains("ucmr5-occurrence-data.zip") {
                    if let Some(v) = m.state.value {
                        let expected = ft.ucmr5_pfas_exceed_pop as f64;
                        if (v - expected).abs() > 0.5 {
                            problems.push(format!(
                                "cross-check: scorecard pfas ({v}) does not match profile.federal_triage.ucmr5_pfas_exceed_pop ({expected})"
                            ));
                        }
                    }
                }
                if m.id == "meets_standards" && src.contains("echodata.epa.gov") {
                    if let Some(v) = m.state.value {
                        let expected = 100.0 - ft.health_vio_sys_pct();
                        if (v - expected).abs() > 0.15 {
                            problems.push(format!(
                                "cross-check: scorecard meets_standards ({v:.1}%) does not match profile.federal_triage compliance ({expected:.1}%)"
                            ));
                        }
                    }
                }
            }
        }

        if let Some(ex) = &self.extra {
            problems.extend(ex.standards.check());
            let mut seen_cities = HashSet::new();
            for city in &ex.cities {
                if !seen_cities.insert(city.id.as_str()) {
                    problems.push(format!(
                        "city.{}: id used twice across data/cities",
                        city.id
                    ));
                }
                problems.extend(city.check(&ex.standards));
            }
            if let Some(sp) = &ex.st_paul_upgrade_model {
                problems.extend(sp.check(&ex.cities));
            }
            if let Some(cty) = &ex.counties {
                problems.extend(cty.check(&self.profile.id));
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
                        problems.extend(bp.check_for(
                            &ex.cities,
                            gov,
                            &ex.state_models,
                            &self.profile,
                        ));
                    }
                } else if ex.blueprint.is_some() {
                    problems.push(
                        "blueprint: data/blueprint.toml requires data/governance.toml".into(),
                    );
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
                    for sm in &ex.state_models {
                        problems.extend(sm.check(reg));
                    }
                } else {
                    if !ex.state_models.is_empty() {
                        problems.push(
                            "state_models: data/models/*.toml requires data/regional.toml".into(),
                        );
                    }
                    if ex.interconnect_model.is_some() {
                        problems.push(
                            "interconnect_model: data/interconnect_model.toml requires data/regional.toml"
                                .into(),
                        );
                    }
                    if ex.east_metro_model.is_some() {
                        problems.push(
                            "east_metro_model: data/east_metro_model.toml requires data/regional.toml"
                                .into(),
                        );
                    }
                    if ex.northeast_metro_model.is_some() {
                        problems.push(
                            "northeast_metro_model: data/northeast_metro_model.toml requires data/regional.toml"
                                .into(),
                        );
                    }
                    if ex.joint_powers_model.is_some() {
                        problems.push(
                            "joint_powers_model: data/joint_powers_model.toml requires data/regional.toml"
                                .into(),
                        );
                    }
                }
            } else {
                if ex.governance.is_some() {
                    problems
                        .push("governance: data/governance.toml requires data/fixes.toml".into());
                }
                if ex.regional.is_some() {
                    problems.push("regional: data/regional.toml requires data/fixes.toml".into());
                }
            }
        }
        problems
    }

    pub fn check_docs(&self, fail_on_drift: bool) -> bool {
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
                            &blueprint_report_for(
                                bp,
                                &rollup,
                                &ex.state_models,
                                &ex.cities,
                                gov,
                                &self.profile,
                            ),
                            fail_on_drift,
                        );
                    }
                }
                if let Some(reg) = &ex.regional {
                    ok &= check_doc_sync(
                        &docs.join("REGIONAL.md"),
                        &regional_report_with_models(
                            reg,
                            &ex.cities,
                            fx,
                            ex.interconnect_model.as_ref(),
                            ex.east_metro_model.as_ref(),
                            ex.northeast_metro_model.as_ref(),
                            ex.joint_powers_model.as_ref(),
                            &ex.state_models,
                            &self.profile,
                        ),
                        fail_on_drift,
                    );
                }
            }
        }
        ok
    }

    pub fn write_docs(&self) -> Result<(), String> {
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
                        write_page(
                            "BLUEPRINT.md",
                            blueprint_report_for(
                                bp,
                                &rollup,
                                &ex.state_models,
                                &ex.cities,
                                gov,
                                &self.profile,
                            ),
                        )?;
                    }
                }
                if let Some(reg) = &ex.regional {
                    write_page(
                        "REGIONAL.md",
                        regional_report_with_models(
                            reg,
                            &ex.cities,
                            fx,
                            ex.interconnect_model.as_ref(),
                            ex.east_metro_model.as_ref(),
                            ex.northeast_metro_model.as_ref(),
                            ex.joint_powers_model.as_ref(),
                            &ex.state_models,
                            &self.profile,
                        ),
                    )?;
                }
            }
        }
        Ok(())
    }

    pub fn pyramid_tier(&self) -> PyramidTier {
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

    pub fn directory_row(&self, href: String) -> StateDirectoryRow {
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
            kind: self.profile.kind,
            climate: self.profile.climate,
            funding_need_bn: metric_val("funding_need"),
            lead_lines: metric_val("lead_lines"),
            water_systems: metric_val("water_systems"),
            private_well_people: metric_val("private_well_people"),
            home_use_l: metric_val("home_use"),
            cities_count: self.extra.as_ref().map_or(0, |ex| ex.cities.len()),
            counties_count: if self.profile.kind.is_overlay() {
                0
            } else {
                self.extra
                    .as_ref()
                    .and_then(|ex| ex.counties.as_ref())
                    .map_or(0, |cty| cty.county.len())
            },
            active_cws_count: self
                .extra
                .as_ref()
                .and_then(|ex| ex.counties.as_ref())
                .map_or(0, |cty| cty.utility.len()),
            projects_count: self
                .extra
                .as_ref()
                .and_then(|ex| ex.fixes.as_ref())
                .map_or(0, |fx| fx.project.len()),
            projects_capex_low_m: self
                .extra
                .as_ref()
                .and_then(|ex| ex.fixes.as_ref())
                .map_or(0.0, |fx| fx.project.iter().map(|p| p.cost_million_low).sum()),
            projects_capex_high_m: self
                .extra
                .as_ref()
                .and_then(|ex| ex.fixes.as_ref())
                .map_or(0.0, |fx| fx.project.iter().map(|p| p.cost_million_high).sum()),
            regional_hubs_count: self
                .extra
                .as_ref()
                .and_then(|ex| ex.regional.as_ref())
                .map_or(0, |r| r.hub.len()),
            regional_corridors_count: self
                .extra
                .as_ref()
                .and_then(|ex| ex.regional.as_ref())
                .map_or(0, |r| r.case_study.len()),
            regional_communities_served: self
                .extra
                .as_ref()
                .and_then(|ex| ex.regional.as_ref())
                .map_or(0, |r| r.hub.iter().map(|h| h.communities_served).sum()),
            regional_headroom_mgd: self
                .extra
                .as_ref()
                .and_then(|ex| ex.regional.as_ref())
                .map_or(0.0, |r| r.hub.iter().map(|h| h.avg_headroom_mgd()).sum()),
            l4_models_count: self.extra.as_ref().map_or(0, |ex| {
                let mn_count = usize::from(ex.interconnect_model.is_some())
                    + usize::from(ex.east_metro_model.is_some())
                    + usize::from(ex.northeast_metro_model.is_some())
                    + usize::from(ex.joint_powers_model.is_some())
                    + usize::from(ex.st_paul_upgrade_model.is_some());
                mn_count + ex.state_models.len()
            }),
            l4_checks_passed: self.extra.as_ref().map_or(0, |ex| {
                let ic = ex
                    .interconnect_model
                    .as_ref()
                    .map_or(0, |m| m.gate_check.iter().filter(|c| c.passed).count());
                let em = ex
                    .east_metro_model
                    .as_ref()
                    .map_or(0, |m| m.washco_gate_check.iter().filter(|c| c.passed).count());
                let ne = ex
                    .northeast_metro_model
                    .as_ref()
                    .map_or(0, |m| m.gate_check.iter().filter(|c| c.passed).count());
                let jp = ex
                    .joint_powers_model
                    .as_ref()
                    .map_or(0, |m| m.gate_check.iter().filter(|c| c.passed).count());
                let sp = ex
                    .st_paul_upgrade_model
                    .as_ref()
                    .map_or(0, |m| m.gate_check.iter().filter(|c| c.passed).count());
                let sm: usize = ex
                    .state_models
                    .iter()
                    .map(|m| m.gate_check.iter().filter(|c| c.passed).count())
                    .sum();
                ic + em + ne + jp + sp + sm
            }),
            l4_checks_total: self.extra.as_ref().map_or(0, |ex| {
                let ic = ex.interconnect_model.as_ref().map_or(0, |m| m.gate_check.len());
                let em = ex.east_metro_model.as_ref().map_or(0, |m| m.washco_gate_check.len());
                let ne = ex.northeast_metro_model.as_ref().map_or(0, |m| m.gate_check.len());
                let jp = ex.joint_powers_model.as_ref().map_or(0, |m| m.gate_check.len());
                let sp = ex.st_paul_upgrade_model.as_ref().map_or(0, |m| m.gate_check.len());
                let sm: usize = ex.state_models.iter().map(|m| m.gate_check.len()).sum();
                ic + em + ne + jp + sp + sm
            }),
            l4_modeled_pop: self.extra.as_ref().map_or(0, |ex| {
                if !ex.state_models.is_empty() {
                    ex.state_models.iter().map(|m| m.meta.population).sum()
                } else if ex.blueprint.is_some() && ex.interconnect_model.is_some() {
                    let r = compute_rollup(
                        ex.regional.as_ref(),
                        ex.interconnect_model.as_ref(),
                        ex.east_metro_model.as_ref(),
                        ex.northeast_metro_model.as_ref(),
                        ex.joint_powers_model.as_ref(),
                        ex.st_paul_upgrade_model.as_ref(),
                    );
                    r.total_metro_reach
                } else {
                    0
                }
            }),
            l4_baseline_capex_m: self.extra.as_ref().map_or(0.0, |ex| {
                if !ex.state_models.is_empty() {
                    ex.state_models
                        .iter()
                        .map(|m| m.meta.baseline_capex_m)
                        .sum()
                } else if ex.blueprint.is_some() && ex.interconnect_model.is_some() {
                    let washco_base = ex
                        .east_metro_model
                        .as_ref()
                        .and_then(|m| m.coalition.iter().find(|c| c.id == "washco_backbone_4city"))
                        .map_or(0.0, |c| c.standalone_capex_low_m);
                    let ne_base = ex
                        .northeast_metro_model
                        .as_ref()
                        .and_then(|m| m.scenario.iter().find(|s| s.id == "phase1_full_peak"))
                        .map_or(0.0, |s| s.capex_m);
                    let jp_base = ex
                        .joint_powers_model
                        .as_ref()
                        .map_or(0.0, |m| {
                            m.scenario
                                .iter()
                                .filter(|s| matches!(s.id.as_str(), "av_full_ro_gated" | "stillwater_central_gac" | "brooklyn_park_hybrid"))
                                .map(|s| s.standalone_anchor_low_m.max(s.capex_m))
                                .sum()
                        });
                    let sp_base = ex
                        .st_paul_upgrade_model
                        .as_ref()
                        .and_then(|m| m.scenario.last())
                        .map_or(0.0, |s| s.total_capex_m);
                    washco_base + ne_base + jp_base + sp_base
                } else {
                    0.0
                }
            }),
            l4_certified_capex_m: self.extra.as_ref().map_or(0.0, |ex| {
                if !ex.state_models.is_empty() {
                    ex.state_models
                        .iter()
                        .map(|m| m.meta.certified_capex_m)
                        .sum()
                } else if ex.blueprint.is_some() && ex.interconnect_model.is_some() {
                    let r = compute_rollup(
                        ex.regional.as_ref(),
                        ex.interconnect_model.as_ref(),
                        ex.east_metro_model.as_ref(),
                        ex.northeast_metro_model.as_ref(),
                        ex.joint_powers_model.as_ref(),
                        ex.st_paul_upgrade_model.as_ref(),
                    );
                    let washco_cert = ex
                        .east_metro_model
                        .as_ref()
                        .and_then(|m| m.coalition.iter().find(|c| c.id == "washco_backbone_4city"))
                        .map_or(0.0, |c| c.backbone_capex_m);
                    let ne_cert = ex
                        .northeast_metro_model
                        .as_ref()
                        .and_then(|m| m.scenario.iter().find(|s| s.id == "phase1_conjunctive"))
                        .map_or(0.0, |s| s.capex_m);
                    let jp_cert = ex
                        .joint_powers_model
                        .as_ref()
                        .map_or(0.0, |m| {
                            m.scenario
                                .iter()
                                .filter(|s| matches!(s.id.as_str(), "av_hybrid_gated" | "stillwater_central_gac" | "brooklyn_park_hybrid"))
                                .map(|s| s.capex_m)
                                .sum()
                        });
                    let sp_cert = ex
                        .st_paul_upgrade_model
                        .as_ref()
                        .and_then(|m| m.scenario.last())
                        .map_or(0.0, |s| s.total_capex_m);
                    washco_cert + ne_cert + jp_cert + sp_cert + r.shared_mccarrons_expansion_adj_m
                } else {
                    0.0
                }
            }),
            l4_capex_saved_m: self.extra.as_ref().map_or(0.0, |ex| {
                if !ex.state_models.is_empty() {
                    ex.state_models
                        .iter()
                        .map(|m| (m.meta.baseline_capex_m - m.meta.certified_capex_m).max(0.0))
                        .sum()
                } else if ex.blueprint.is_some() && ex.interconnect_model.is_some() {
                    let r = compute_rollup(
                        ex.regional.as_ref(),
                        ex.interconnect_model.as_ref(),
                        ex.east_metro_model.as_ref(),
                        ex.northeast_metro_model.as_ref(),
                        ex.joint_powers_model.as_ref(),
                        ex.st_paul_upgrade_model.as_ref(),
                    );
                    r.net_capex_avoided_low_m
                } else {
                    0.0
                }
            }),
            srf_base_fy26_m: {
                let from_gov = self
                    .extra
                    .as_ref()
                    .and_then(|ex| ex.governance.as_ref())
                    .map_or(0.0, |gov| {
                        gov.funding_stream
                            .iter()
                            .filter(|s| s.id.ends_with("_epa_srf_base_fy26"))
                            .filter_map(|s| s.annual_million_low)
                            .sum()
                    });
                if from_gov > 0.0 {
                    from_gov
                } else if self.profile.id == "minnesota" {
                    // Verified EPA FY 2026 Allotment Tables (Apr 2026): $5.812M DWSRF Base + $13.261M CWSRF Base
                    19.07
                } else {
                    0.0
                }
            },
            iija_fy26_m: {
                let from_gov = self
                    .extra
                    .as_ref()
                    .and_then(|ex| ex.governance.as_ref())
                    .map_or(0.0, |gov| {
                        gov.funding_stream
                            .iter()
                            .filter(|s| {
                                s.id.ends_with("_iija_gen_supp_fy26")
                                    || s.id.ends_with("_iija_ec_fy26")
                            })
                            .filter_map(|s| s.total_million_low)
                            .sum()
                    });
                if from_gov > 0.0 {
                    from_gov
                } else if self.profile.id == "minnesota" {
                    // Verified EPA FY 2026 Allotment Tables (Apr 2026): ($37.648M + $45.736M Gen Supp) + ($11.557M + $3.948M EC)
                    98.89
                } else {
                    0.0
                }
            },
            has_water_loss: metric_val("water_loss").is_some(),
            has_wastewater_reuse: metric_val("wastewater_reuse").is_some(),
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

    pub fn build_site_bundle(
        &self,
        states: &[SiteStateLink],
        asset_prefix: &str,
        directory_href: &str,
        national_rank: Option<&NationalRankContext>,
    ) -> Result<SiteBundle, String> {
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
        Ok(build_site_full(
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
            &ex.state_models,
            ex.blueprint.as_ref(),
            ex.counties.as_ref(),
            &self.profile,
            states,
            tier,
            asset_prefix,
            directory_href,
            national_rank,
        ))
    }

    pub fn write_site(
        &self,
        site_dir: &Path,
        states: &[SiteStateLink],
        shared_assets: bool,
        national_rank: Option<&NationalRankContext>,
    ) -> Result<(), String> {
        let asset_prefix = if shared_assets { "../" } else { "" };
        let directory_href = if shared_assets {
            "../index.html"
        } else {
            "index.html"
        };
        let bundle = self.build_site_bundle(states, asset_prefix, directory_href, national_rank)?;
        std::fs::create_dir_all(site_dir)
            .map_err(|e| format!("cannot create {}: {e}", site_dir.display()))?;
        let index_path = site_dir.join("index.html");
        std::fs::write(&index_path, &bundle.index_html)
            .map_err(|e| format!("cannot write {}: {e}", index_path.display()))?;
        println!("wrote {}", index_path.display());
        if let Some(cty) = self.extra.as_ref().and_then(|ex| ex.counties.as_ref()) {
            let cty_path = site_dir.join("counties.json");
            std::fs::write(&cty_path, cty.to_json())
                .map_err(|e| format!("cannot write {}: {e}", cty_path.display()))?;
            println!("wrote {}", cty_path.display());
        }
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

    pub fn verify_site(
        &self,
        site_dir: &Path,
        states: &[SiteStateLink],
        shared_assets: bool,
        national_rank: Option<&NationalRankContext>,
    ) -> bool {
        if !site_dir.join("index.html").is_file() {
            return true;
        }
        let asset_prefix = if shared_assets { "../" } else { "" };
        let directory_href = if shared_assets {
            "../index.html"
        } else {
            "index.html"
        };
        let Ok(bundle) =
            self.build_site_bundle(states, asset_prefix, directory_href, national_rank)
        else {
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
        if let Some(cty) = self.extra.as_ref().and_then(|ex| ex.counties.as_ref()) {
            let cty_path = site_dir.join("counties.json");
            let expected = cty.to_json();
            match report_is_current(&cty_path, &expected) {
                Ok(true) => {}
                Ok(false) => {
                    eprintln!(
                        "problem: {} is out of date; run `cargo run -- site`",
                        cty_path.display()
                    );
                    ok = false;
                }
                Err(e) => {
                    eprintln!("cannot read {}: {e}", cty_path.display());
                    ok = false;
                }
            }
        }
        ok
    }
}

impl NationalWorkspace {
    pub fn load(root: PathBuf) -> Result<Self, String> {
        let primary = StatePack::load(root.clone())?;
        let children = discover_child_states(&root)?;
        let zips_path = root.join("data").join("zips.tsv");
        let zips = if zips_path.is_file() {
            let text = std::fs::read_to_string(&zips_path)
                .map_err(|e| format!("cannot read {}: {e}", zips_path.display()))?;
            Some(ZipCrosswalk::parse_tsv(&text)?)
        } else {
            None
        };
        Ok(Self {
            root,
            primary,
            children,
            zips,
        })
    }

    pub fn validate(&self) -> Vec<String> {
        let mut problems = self.primary.validate();
        let mut seen_state_ids = HashSet::new();
        seen_state_ids.insert(self.primary.profile.id.clone());
        for child in &self.children {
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
        if let Some(zips) = &self.zips {
            let mut valid_fips: HashSet<&str> = HashSet::new();
            if let Some(cty) = self.primary.extra.as_ref().and_then(|e| e.counties.as_ref()) {
                for c in &cty.county {
                    valid_fips.insert(c.fips.as_str());
                }
            }
            for child in &self.children {
                if let Some(cty) = child.extra.as_ref().and_then(|e| e.counties.as_ref()) {
                    for c in &cty.county {
                        valid_fips.insert(c.fips.as_str());
                    }
                }
            }
            problems.extend(zips.check(&valid_fips));
        }
        problems
    }

    pub fn state_links(&self, active_id: &str) -> Vec<SiteStateLink> {
        let root_tier = self.primary.pyramid_tier();
        let child_meta: Vec<(&Profile, PyramidTier)> = self
            .children
            .iter()
            .map(|c| (&c.profile, c.pyramid_tier()))
            .collect();
        state_links_for(&self.primary.profile, root_tier, &child_meta, active_id)
    }

    pub fn directory_rows(&self) -> Vec<StateDirectoryRow> {
        let mut rows = Vec::with_capacity(1 + self.children.len());
        let primary_href = if self.children.is_empty() {
            "index.html".into()
        } else {
            format!("{}/index.html", self.primary.profile.id)
        };
        rows.push(self.primary.directory_row(primary_href));
        for child in &self.children {
            rows.push(child.directory_row(format!("{}/index.html", child.profile.id)));
        }
        rows
    }

    pub fn national_ranks(&self) -> HashMap<String, NationalRankContext> {
        if self.children.is_empty() {
            return HashMap::new();
        }
        let rows = self.directory_rows();
        national_rank_contexts(&rows)
    }

    pub fn national_cities(&self) -> Vec<NationalCityRow> {
        let mut out = Vec::new();
        let collect_pack = |pack: &StatePack, base_href: &str, out: &mut Vec<NationalCityRow>| {
            let Some(ex) = &pack.extra else {
                return;
            };
            for c in &ex.cities {
                let lead_ppb = c
                    .reading
                    .iter()
                    .find(|r| r.standard == "lead")
                    .and_then(|r| r.value);
                let mut peak_pfas: Option<(f64, String)> = None;
                let mut pfas_exceeds_epa = false;
                for r in &c.reading {
                    let Some(v) = r.value else { continue };
                    let (is_pfas, epa_mcl, label) = match r.standard.as_str() {
                        "pfoa" => (true, 4.0, "PFOA"),
                        "pfos" => (true, 4.0, "PFOS"),
                        "pfhxs" => (true, 10.0, "PFHxS"),
                        "pfna" => (true, 10.0, "PFNA"),
                        "hfpo_da" => (true, 10.0, "HFPO-DA"),
                        _ => (false, 0.0, ""),
                    };
                    if is_pfas {
                        if v > epa_mcl {
                            pfas_exceeds_epa = true;
                        }
                        if peak_pfas.as_ref().is_none_or(|(cur, _)| v > *cur) {
                            peak_pfas = Some((v, label.into()));
                        }
                    }
                }
                let mut legal_fails = 0usize;
                let mut health_gaps = 0usize;
                for r in &c.reading {
                    let Some(s) = ex.standards.by_id(&r.standard) else {
                        continue;
                    };
                    match r.evaluate(s) {
                        CityStatus::FailsLegal => legal_fails += 1,
                        CityStatus::UnregulatedAboveHealth
                        | CityStatus::PassesLegalFailsHealth
                        | CityStatus::PeakAboveHealth => {
                            health_gaps += 1;
                        }
                        _ => {}
                    }
                }
                let sdwis_violations = c.violation.len();
                let (status_label, status_cls) = if legal_fails > 0 {
                    ("over legal bar", "pill-fail")
                } else if sdwis_violations > 0 {
                    ("SDWIS health vio", "pill-fail")
                } else if pfas_exceeds_epa {
                    ("over 2029 PFAS", "pill-fail")
                } else if lead_ppb.is_some_and(|v| v > 10.0) {
                    ("over 2027 lead", "pill-fail")
                } else if lead_ppb.is_some_and(|v| v > 5.0) || health_gaps > 0 {
                    ("over health/EU", "pill-warn")
                } else {
                    ("clean tested", "pill-pass")
                };
                out.push(NationalCityRow {
                    state_id: pack.profile.id.clone(),
                    state_name: pack.profile.name.clone(),
                    state_short: pack.profile.short_name.clone(),
                    city_id: c.id.clone(),
                    city_name: c.name.clone(),
                    utility: c.utility.clone(),
                    href: format!("{base_href}#tap/{}", c.id),
                    population: c.population,
                    lead_ppb,
                    peak_pfas_ppt: peak_pfas.as_ref().map(|(v, _)| *v),
                    peak_pfas_name: peak_pfas.map(|(_, n)| n),
                    pfas_exceeds_epa,
                    sdwis_violations,
                    legal_fails,
                    health_gaps,
                    status_label,
                    status_cls,
                });
            }
        };
        let primary_base = if self.children.is_empty() {
            "index.html".to_string()
        } else {
            format!("{}/index.html", self.primary.profile.id)
        };
        collect_pack(&self.primary, &primary_base, &mut out);
        for child in &self.children {
            let base = format!("{}/index.html", child.profile.id);
            collect_pack(child, &base, &mut out);
        }
        // Default sort: highest-severity cities first (PFAS exceedance / lead > 10 / lead > 5 / population)
        out.sort_by(|a, b| {
            let score = |c: &NationalCityRow| -> f64 {
                let pfas_s = c.peak_pfas_ppt.unwrap_or(0.0) * if c.pfas_exceeds_epa { 2.5 } else { 0.8 };
                let lead_s = c.lead_ppb.unwrap_or(0.0) * if c.lead_ppb.unwrap_or(0.0) > 5.0 { 4.0 } else { 1.0 };
                let fail_s = (c.legal_fails as f64) * 35.0;
                let vio_s = (c.sdwis_violations as f64) * 28.0;
                fail_s + vio_s + pfas_s + lead_s
            };
            score(b)
                .partial_cmp(&score(a))
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| b.population.cmp(&a.population))
                .then_with(|| a.city_name.cmp(&b.city_name))
        });
        out
    }

    pub fn build_directory_html(&self) -> String {
        let rows = self.directory_rows();
        let cities = self.national_cities();
        let dir_links = self.state_links("__directory__");
        build_national_directory_with_cities(&rows, &cities, &dir_links)
    }

    pub fn build_counties_index_json(&self) -> Option<String> {
        let mut packs: Vec<(&str, &str, bool, &CountyDataset)> = Vec::new();
        if let Some(cty) = self.primary.extra.as_ref().and_then(|ex| ex.counties.as_ref()) {
            packs.push((
                self.primary.profile.id.as_str(),
                self.primary.profile.short_name.as_str(),
                self.primary.profile.kind.is_overlay(),
                cty,
            ));
        }
        for child in &self.children {
            if let Some(cty) = child.extra.as_ref().and_then(|ex| ex.counties.as_ref()) {
                packs.push((
                    child.profile.id.as_str(),
                    child.profile.short_name.as_str(),
                    child.profile.kind.is_overlay(),
                    cty,
                ));
            }
        }
        if packs.is_empty() {
            None
        } else {
            Some(build_national_index_json(&packs))
        }
    }

    pub fn build_zips_index_json(&self) -> Option<String> {
        self.zips.as_ref().map(ZipCrosswalk::to_json)
    }
}

pub fn discover_child_states(root: &Path) -> Result<Vec<StatePack>, String> {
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
