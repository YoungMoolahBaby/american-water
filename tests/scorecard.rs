use american_water::blueprint::{blueprint_report, compute_rollup, Blueprint};
use american_water::fixes::{fixes_report, Fixes};
use american_water::governance::{governance_report, Governance};
use american_water::profile::Profile;
use american_water::regional::{
    regional_report, EastMetroModel, InterconnectModel, JointPowersModel, NortheastMetroModel,
    Regional,
};
use american_water::standards::{
    concentration, standards_report, CityReport, CityStatus, GapKind, StPaulUpgradeModel, Standards,
};
use american_water::workspace::NationalWorkspace;
use american_water::{normalize_newlines, number, report, BubbleKind, Scorecard, Status};
use std::path::PathBuf;
use std::process::Command;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn shipped() -> Scorecard {
    let text = std::fs::read_to_string(repo_root().join("data").join("scorecard.toml")).unwrap();
    Scorecard::parse(&text).unwrap()
}

fn one(body: &str) -> Scorecard {
    let text = format!("[[metric]]\nid = \"x\"\ntheme = \"t\"\nname = \"n\"\nunit = \"%\"\n{body}");
    Scorecard::parse(&text).unwrap()
}

const SOURCED: &str =
    "low = 0\nhigh = 100\nyear = 2026\nconf = \"low\"\nsource = \"https://example.com/report\"";

#[test]
fn shipped_data_has_no_problems() {
    assert_eq!(shipped().check(), Vec::<String>::new());
}

#[test]
fn shipped_report_matches_data() {
    let generated = report(&shipped());
    let committed = std::fs::read_to_string(repo_root().join("docs").join("SCORECARD.md")).unwrap();
    assert_eq!(
        normalize_newlines(&committed),
        normalize_newlines(&generated),
        "docs/SCORECARD.md is out of date with data/scorecard.toml; run `cargo run -- report`"
    );
}

#[test]
fn report_names_every_measure() {
    let card = shipped();
    let page = report(&card);
    for m in &card.metric {
        assert!(page.contains(&m.name), "missing {}", m.id);
    }
}

#[test]
fn lower_is_better_and_above_target_is_behind() {
    let card = one(&format!(
        "better = \"lower\"\n[metric.target]\nvalue = 5\nfrom = \"standard\"\nwhy = \"w\"\n[metric.minnesota]\nvalue = 8\n{SOURCED}"
    ));
    assert_eq!(card.metric[0].status(), Status::Behind(3.0));
}

#[test]
fn higher_is_better_and_meeting_target_is_at_level() {
    let card = one(&format!(
        "better = \"higher\"\n[metric.target]\nvalue = 87\nfrom = \"standard\"\nwhy = \"w\"\n[metric.minnesota]\nvalue = 90\n{SOURCED}"
    ));
    assert_eq!(card.metric[0].status(), Status::AtLevel);
}

#[test]
fn no_value_is_not_measured_even_with_a_target() {
    let card = one("better = \"lower\"\n[metric.target]\nvalue = 5\nfrom = \"standard\"\nwhy = \"w\"\n[metric.minnesota]\nnote = \"looked, found none\"");
    assert_eq!(card.metric[0].status(), Status::NotMeasured);
    assert!(card.check().is_empty());
}

#[test]
fn value_without_a_source_is_a_problem() {
    let card = one("better = \"lower\"\n[metric.minnesota]\nvalue = 8\nlow = 0\nhigh = 10\nyear = 2026\nconf = \"low\"");
    assert_eq!(card.check(), vec!["x.minnesota: a value needs a source"]);
}

#[test]
fn benchmark_target_must_match_the_benchmark() {
    let card = one(&format!(
        "better = \"lower\"\n[metric.target]\nvalue = 5\nfrom = \"singapore\"\nwhy = \"w\"\n[metric.minnesota]\nnote = \"none\"\n[metric.benchmarks.singapore]\nvalue = 6\n{SOURCED}"
    ));
    assert_eq!(card.check().len(), 1);
}

#[test]
fn invalid_source_url_is_a_problem() {
    let card = one("better = \"lower\"\n[metric.minnesota]\nvalue = 8\nlow = 0\nhigh = 10\nyear = 2026\nconf = \"low\"\nsource = \"not a url\"");
    assert_eq!(
        card.check(),
        vec!["x.minnesota: source must be an http:// or https:// link with no spaces"]
    );
}

#[test]
fn blank_note_and_orphan_fields_without_value_are_problems() {
    let card = one("better = \"lower\"\n[metric.minnesota]\nnote = \"   \"\nyear = 2026");
    let problems = card.check();
    assert_eq!(problems.len(), 2);
    assert!(problems[0].contains("needs a note"));
    assert!(problems[1].contains("must be left out"));
}

#[test]
fn non_finite_numbers_and_bad_year_are_problems() {
    let card = one("better = \"lower\"\n[metric.target]\nvalue = nan\nfrom = \"standard\"\nwhy = \"\"\n[metric.minnesota]\nvalue = inf\nlow = 0\nhigh = 100\nyear = 26\nconf = \"low\"\nsource = \"https://example.com/a\"");
    let problems = card.check();
    assert!(problems.iter().any(|p| p.contains("target value must be a finite number")));
    assert!(problems.iter().any(|p| p.contains("target needs a non-empty why")));
    assert!(problems.iter().any(|p| p.contains("value must be a finite number")));
    assert!(problems.iter().any(|p| p.contains("year 26 looks wrong")));
}

#[test]
fn invalid_id_and_empty_fields_are_problems() {
    let text = "[[metric]]\nid = \"Bad-ID\"\ntheme = \"\"\nname = \"line1\\nline2\"\nunit = \"  \"\nbetter = \"lower\"\n[metric.minnesota]\nnote = \"none\"";
    let card = Scorecard::parse(text).unwrap();
    let problems = card.check();
    assert!(problems.iter().any(|p| p.contains("id must start with a lowercase letter")));
    assert!(problems.iter().any(|p| p.contains("theme must be a non-empty single line")));
    assert!(problems.iter().any(|p| p.contains("name must be a non-empty single line")));
    assert!(problems.iter().any(|p| p.contains("unit must be a non-empty single line")));
}

#[test]
fn empty_scorecard_is_a_problem() {
    let card = Scorecard::parse("metric = []").unwrap();
    assert_eq!(card.check(), vec!["scorecard has no measures"]);
}

#[test]
fn one_of_something_is_singular() {
    let page = report(&shipped());
    assert!(page.contains("1 agency"));
    assert!(page.contains("1 system "));
    assert!(!page.contains("1 agencies"));

    let card = Scorecard::parse(&format!(
        "[[metric]]\nid = \"p\"\ntheme = \"t\"\nname = \"Pipe | test\"\nunit = \"people\"\nbetter = \"lower\"\n[metric.target]\nvalue = 0\nfrom = \"standard\"\nwhy = \"zero\"\n[metric.minnesota]\nvalue = 1\n{SOURCED}"
    ))
    .unwrap();
    let rendered = report(&card);
    assert!(rendered.contains("1 person"));
    assert!(!rendered.contains("1 people"));
    assert!(rendered.contains("Pipe \\| test"));
}

#[test]
fn numbers_read_well() {
    assert_eq!(number(100000.0), "100,000");
    assert_eq!(number(1200000.0), "1,200,000");
    assert_eq!(number(12.3), "12.3");
    assert_eq!(number(5.0), "5");
    assert_eq!(number(6582.0), "6,582");
    assert_eq!(number(-0.01), "0");
    assert_eq!(number(-0.0), "0");
}

#[test]
fn audit_finds_every_bubble_kind_and_shipped_data_has_no_soft_citations() {
    let clean = one("better = \"lower\"\n[metric.target]\nvalue = 0\nfrom = \"standard\"\nwhy = \"zero\"\n[metric.minnesota]\nvalue = 0\nlow = 0\nhigh = 0\nyear = 2026\nconf = \"high\"\nsource = \"https://example.gov/report\"");
    assert!(clean.audit().is_empty());

    let bubbly = one("better = \"lower\"\n[metric.minnesota]\nnote = \"none\"\n[metric.benchmarks.israel]\nnote = \"not found\"\n[metric.benchmarks.singapore]\nvalue = 10\nlow = 10\nhigh = 10\nyear = 2025\nconf = \"low\"\nsource = \"https://en.wikipedia.org/wiki/Example\"");
    let kinds: Vec<BubbleKind> = bubbly.audit().into_iter().map(|b| b.kind).collect();
    assert!(kinds.contains(&BubbleKind::NotMeasured));
    assert!(kinds.contains(&BubbleKind::NoTarget));
    assert!(kinds.contains(&BubbleKind::UnresolvedBenchmark));
    assert!(kinds.contains(&BubbleKind::LowConfidence));
    assert!(kinds.contains(&BubbleKind::SecondarySource));

    // Shipped data should stay free of Wikipedia links, low-confidence values, and unresolved benchmarks.
    let bubbles = shipped().audit();
    assert!(!bubbles.iter().any(|b| b.kind == BubbleKind::SecondarySource));
    assert!(!bubbles.iter().any(|b| b.kind == BubbleKind::LowConfidence));
    assert!(!bubbles.iter().any(|b| b.kind == BubbleKind::UnresolvedBenchmark));
    assert!(bubbles.iter().any(|b| b.metric_id == "wells_nitrate" && b.kind == BubbleKind::NotMeasured));
    assert!(bubbles.iter().any(|b| b.metric_id == "funding_need" && b.kind == BubbleKind::NoTarget));
}

#[test]
fn cli_verify_report_and_audit_work_with_custom_root() {
    let bin = env!("CARGO_BIN_EXE_american-water");
    let unique = format!(
        "american-water-test-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let tmp = std::env::temp_dir().join(unique);
    std::fs::create_dir_all(tmp.join("data")).unwrap();
    let sample = "[[metric]]\nid = \"x\"\ntheme = \"t\"\nname = \"n\"\nunit = \"%\"\nbetter = \"lower\"\n[metric.target]\nvalue = 0\nfrom = \"standard\"\nwhy = \"zero\"\n[metric.minnesota]\nvalue = 5\nlow = 4\nhigh = 6\nyear = 2026\nconf = \"high\"\nsource = \"https://example.gov/data\"\n";
    std::fs::write(tmp.join("data").join("scorecard.toml"), sample).unwrap();

    // verify fails before report is generated
    let verify_missing = Command::new(bin)
        .args(["verify", "--root"])
        .arg(&tmp)
        .output()
        .unwrap();
    assert!(!verify_missing.status.success());

    // report generates docs/SCORECARD.md
    let gen = Command::new(bin)
        .args(["report", "--root"])
        .arg(&tmp)
        .output()
        .unwrap();
    assert!(gen.status.success(), "{}", String::from_utf8_lossy(&gen.stderr));

    // verify now passes
    let verify_ok = Command::new(bin)
        .args(["verify", "--root"])
        .arg(&tmp)
        .output()
        .unwrap();
    assert!(verify_ok.status.success(), "{}", String::from_utf8_lossy(&verify_ok.stderr));

    // audit succeeds and reports 0 weak spots
    let audit = Command::new(bin)
        .args(["audit", "--root"])
        .arg(&tmp)
        .output()
        .unwrap();
    assert!(audit.status.success());
    assert!(String::from_utf8_lossy(&audit.stdout).contains("0 weak spots"));

    let _ = std::fs::remove_dir_all(&tmp);
}

fn shipped_standards() -> Standards {
    let text = std::fs::read_to_string(repo_root().join("data").join("standards.toml")).unwrap();
    Standards::parse(&text).unwrap()
}

fn shipped_cities() -> Vec<CityReport> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(repo_root().join("data").join("cities"))
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("toml"))
        .collect();
    paths.sort();
    paths
        .into_iter()
        .map(|p| CityReport::parse(&std::fs::read_to_string(p).unwrap()).unwrap())
        .collect()
}

fn shipped_st_paul_upgrade_model() -> StPaulUpgradeModel {
    let text = std::fs::read_to_string(repo_root().join("data").join("st_paul_upgrade_model.toml")).unwrap();
    StPaulUpgradeModel::parse(&text).unwrap()
}

#[test]
fn shipped_standards_and_cities_have_no_problems_and_match_doc() {
    let standards = shipped_standards();
    assert_eq!(standards.check(), Vec::<String>::new());

    let cities = shipped_cities();
    assert!(!cities.is_empty());
    for c in &cities {
        assert_eq!(c.check(&standards), Vec::<String>::new(), "problems in {}", c.id);
    }

    let st_paul_upgrade = shipped_st_paul_upgrade_model();
    assert_eq!(st_paul_upgrade.check(&cities), Vec::<String>::new());

    let generated = standards_report(&standards, &cities, Some(&st_paul_upgrade));
    let committed = std::fs::read_to_string(repo_root().join("docs").join("STANDARDS.md")).unwrap();
    assert_eq!(
        normalize_newlines(&committed),
        normalize_newlines(&generated),
        "docs/STANDARDS.md is out of date; run `cargo run -- report`"
    );
}

#[test]
fn standards_check_catches_health_looser_than_legal_and_missing_health_note() {
    let bad = r#"
[[standard]]
id = "bad_order"
name = "Bad"
unit = "ppb"
why_gap = "test"
[standard.legal]
value = 5
label = "legal"
source = "https://example.gov/a"
[standard.health]
value = 10
label = "health"
source = "https://example.gov/b"

[[standard]]
id = "no_health_note"
name = "Missing"
unit = "ppb"
why_gap = "test"
[standard.legal]
value = 5
label = "legal"
source = "https://example.gov/a"
"#;
    let parsed = Standards::parse(bad).unwrap();
    let problems = parsed.check();
    assert!(problems.iter().any(|p| p.contains("cannot be looser than legal bar")));
    assert!(problems.iter().any(|p| p.contains("health_note is required")));
}

#[test]
fn city_check_catches_unit_mismatch_and_unknown_standard() {
    let standards = shipped_standards();
    let bad_city = r#"
id = "test_city"
name = "Test City"
utility = "Test Water"
pwsid = "MN0000001"
population = 1000
source_water = "Groundwater"
year = 2025
source = "https://example.gov/ccr"

[[reading]]
standard = "lead"
value = 5
unit = "ppm"

[[reading]]
standard = "made_up"
value = 1
unit = "ppb"
"#;
    let city = CityReport::parse(bad_city).unwrap();
    let problems = city.check(&standards);
    assert!(problems.iter().any(|p| p.contains("unit 'ppm' does not match standard unit 'ppb'")));
    assert!(problems.iter().any(|p| p.contains("unknown standard id")));
}

#[test]
fn st_paul_verdicts_separate_legal_compliance_from_health_goals() {
    let standards = shipped_standards();
    let st_paul = shipped_cities().into_iter().find(|c| c.id == "st_paul").unwrap();
    let verdict = |id: &str| {
        let r = st_paul.reading.iter().find(|r| r.standard == id).unwrap();
        r.evaluate(standards.by_id(id).unwrap())
    };
    assert_eq!(verdict("lead"), CityStatus::PassesLegalFailsHealth);
    assert_eq!(verdict("pfoa"), CityStatus::PassesLegalFailsHealth);
    assert_eq!(verdict("pfos"), CityStatus::PassesLegalFailsHealth);
    assert_eq!(verdict("sodium"), CityStatus::UnregulatedAboveHealth);
    assert_eq!(verdict("anatoxin_a"), CityStatus::PeakAboveHealth);
    assert_eq!(verdict("nitrate"), CityStatus::PassesBoth);
    assert_eq!(verdict("manganese"), CityStatus::NotDetected);
    assert_eq!(standards.by_id("manganese").unwrap().gap(), GapKind::Unregulated);
    assert_eq!(standards.by_id("lead").unwrap().gap(), GapKind::HealthIsZero { legal: 15.0 });
    assert_eq!(concentration(0.02), "0.02");
    assert_eq!(concentration(0.91), "0.91");
    assert_eq!(concentration(8.0), "8");
    assert_eq!(concentration(1300.0), "1,300");
}

#[test]
fn woodbury_verdicts_highlight_pfas_and_groundwater_radioactivity() {
    let standards = shipped_standards();
    let woodbury = shipped_cities().into_iter().find(|c| c.id == "woodbury").unwrap();
    let verdict = |id: &str| {
        let r = woodbury.reading.iter().find(|r| r.standard == id).unwrap();
        r.evaluate(standards.by_id(id).unwrap())
    };
    assert_eq!(verdict("pfoa"), CityStatus::FailsLegal);
    assert_eq!(verdict("pfos"), CityStatus::PassesLegalFailsHealth);
    assert_eq!(verdict("pfhxs"), CityStatus::PeakAboveHealth);
    assert_eq!(verdict("gross_alpha"), CityStatus::PassesLegalFailsHealth);
    assert_eq!(verdict("lead"), CityStatus::PassesLegalFailsHealth);
    assert_eq!(verdict("sodium"), CityStatus::UnregulatedAboveHealth);
    assert_eq!(verdict("nitrate"), CityStatus::PassesBoth);
    assert_eq!(verdict("copper"), CityStatus::PassesBoth);
    assert_eq!(verdict("anatoxin_a"), CityStatus::NotDetected);
}

#[test]
fn metro_bingo_card_covers_every_standard_with_real_detections() {
    let standards = shipped_standards();
    let cities = shipped_cities();
    assert!(cities.len() >= 6);

    // Every single hazard in data/standards.toml must be detected in at least one shipped city.
    for std in &standards.standard {
        let detected = cities.iter().any(|c| {
            c.reading
                .iter()
                .any(|r| r.standard == std.id && r.value.is_some())
        });
        assert!(detected, "standard '{}' has no real city detection yet", std.id);
    }

    let check = |city_id: &str, std_id: &str| {
        let c = cities.iter().find(|c| c.id == city_id).unwrap();
        let r = c.reading.iter().find(|r| r.standard == std_id).unwrap();
        r.evaluate(standards.by_id(std_id).unwrap())
    };
    assert_eq!(check("hastings", "pfoa"), CityStatus::FailsLegal);
    assert_eq!(check("hastings", "nitrate"), CityStatus::PassesBoth);
    assert_eq!(check("inver_grove_heights", "gross_alpha"), CityStatus::PassesLegalFailsHealth);
    assert_eq!(check("inver_grove_heights", "pfoa"), CityStatus::PassesLegalFailsHealth);
    assert_eq!(check("south_st_paul", "gross_alpha"), CityStatus::FailsLegal);
    assert_eq!(check("south_st_paul", "radium"), CityStatus::PassesLegalFailsHealth);
    assert_eq!(check("lino_lakes", "manganese"), CityStatus::UnregulatedAboveHealth);
    assert_eq!(check("coon_rapids", "arsenic"), CityStatus::PassesLegalFailsHealth);
    assert_eq!(check("coon_rapids", "copper"), CityStatus::PeakAboveHealth);
    assert_eq!(check("stillwater", "pfos"), CityStatus::FailsLegal);
    assert_eq!(check("stillwater", "pfoa"), CityStatus::PassesLegalFailsHealth);
    assert_eq!(check("oakdale", "sodium"), CityStatus::UnregulatedAboveHealth);
    assert_eq!(check("cottage_grove", "gross_alpha"), CityStatus::PassesLegalFailsHealth);
    assert_eq!(check("white_bear_lake", "radium"), CityStatus::PassesLegalFailsHealth);
    assert_eq!(check("brooklyn_park", "pfoa"), CityStatus::FailsLegal);
    assert_eq!(check("brooklyn_park", "pfos"), CityStatus::FailsLegal);
    assert_eq!(check("lake_elmo", "pfoa"), CityStatus::FailsLegal);
    assert_eq!(check("apple_valley", "radium"), CityStatus::PassesLegalFailsHealth);
    assert_eq!(check("burnsville", "sodium"), CityStatus::UnregulatedAboveHealth);
    assert_eq!(check("minneapolis", "anatoxin_a"), CityStatus::UnregulatedAboveHealth);
    assert_eq!(check("minneapolis", "lead"), CityStatus::PassesLegalFailsHealth);
    assert_eq!(check("minneapolis", "pfoa"), CityStatus::NotDetected);
}

fn shipped_fixes() -> Fixes {
    let text = std::fs::read_to_string(repo_root().join("data").join("fixes.toml")).unwrap();
    Fixes::parse(&text).unwrap()
}

#[test]
fn shipped_fixes_have_no_problems_and_match_doc() {
    let standards = shipped_standards();
    let cities = shipped_cities();
    let fixes = shipped_fixes();
    assert_eq!(fixes.check(&standards, &cities), Vec::<String>::new());

    let generated = fixes_report(&fixes, &standards, &cities);
    let committed = std::fs::read_to_string(repo_root().join("docs").join("FIXES.md")).unwrap();
    assert_eq!(
        normalize_newlines(&committed),
        normalize_newlines(&generated),
        "docs/FIXES.md is out of date; run `cargo run -- report`"
    );
}

#[test]
fn fixes_check_catches_unknown_refs_and_uncovered_failing_hazards() {
    let standards = shipped_standards();
    let cities = shipped_cities();
    let bad = r#"
[[fix]]
id = "only_lead"
name = "Only lead"
scale = "pipe"
addresses = ["lead", "not_a_hazard"]
cost_low = 100
cost_high = 200
cost_unit = "per line"
years_low = 1
years_high = 2
tradeoffs = "none"
source = "https://example.gov/fix"

[[project]]
id = "bad_proj"
city = "atlantis"
name = "Bad"
fixes = ["missing_fix"]
cost_million_low = 10.0
cost_million_high = 20.0
target_year = 2028
status = "planned"
funding = "state"
source = "https://example.gov/proj"
"#;
    let parsed = Fixes::parse(bad).unwrap();
    let problems = parsed.check(&standards, &cities);
    assert!(problems.iter().any(|p| p.contains("unknown standard id 'not_a_hazard'")));
    assert!(problems.iter().any(|p| p.contains("unknown city id 'atlantis'")));
    assert!(problems.iter().any(|p| p.contains("unknown fix id 'missing_fix'")));
    assert!(problems.iter().any(|p| p.contains("failing hazard 'pfoa' has no fix")));
}

#[test]
fn city_plans_identify_what_planned_projects_close_and_leave_open() {
    let standards = shipped_standards();
    let cities = shipped_cities();
    let fixes = shipped_fixes();

    let woodbury = cities.iter().find(|c| c.id == "woodbury").unwrap();
    let w_plan = fixes.plan_for(woodbury, &standards);
    let closed_ids: Vec<&str> = w_plan.covered_by_projects.iter().map(|s| s.id.as_str()).collect();
    let open_ids: Vec<&str> = w_plan.still_open_after_projects.iter().map(|s| s.id.as_str()).collect();
    assert!(closed_ids.contains(&"pfoa"));
    assert!(closed_ids.contains(&"pfos"));
    assert!(closed_ids.contains(&"pfhxs"));
    assert!(open_ids.contains(&"gross_alpha"));
    assert!(open_ids.contains(&"lead"));
    assert!(open_ids.contains(&"sodium"));

    let lino = cities.iter().find(|c| c.id == "lino_lakes").unwrap();
    let l_plan = fixes.plan_for(lino, &standards);
    assert!(l_plan.covered_by_projects.iter().any(|s| s.id == "manganese"));
    assert!(l_plan.still_open_after_projects.iter().any(|s| s.id == "radium"));

    let ssp = cities.iter().find(|c| c.id == "south_st_paul").unwrap();
    let ssp_plan = fixes.plan_for(ssp, &standards);
    assert!(ssp_plan.covered_by_projects.iter().any(|s| s.id == "radium"));
    assert!(ssp_plan.covered_by_projects.iter().any(|s| s.id == "gross_alpha"));
    assert!(ssp_plan.covered_by_projects.iter().any(|s| s.id == "lead"));
    assert!(ssp_plan.still_open_after_projects.iter().any(|s| s.id == "pfoa"));
    assert!(ssp_plan.still_open_after_projects.iter().any(|s| s.id == "pfos"));

    let igh = cities.iter().find(|c| c.id == "inver_grove_heights").unwrap();
    let igh_plan = fixes.plan_for(igh, &standards);
    assert!(igh_plan.covered_by_projects.iter().any(|s| s.id == "radium"));
    assert!(igh_plan.covered_by_projects.iter().any(|s| s.id == "gross_alpha"));
    assert!(igh_plan.still_open_after_projects.iter().any(|s| s.id == "pfoa"));
    assert!(igh_plan.still_open_after_projects.iter().any(|s| s.id == "lead"));

    let cg = cities.iter().find(|c| c.id == "cottage_grove").unwrap();
    let cg_plan = fixes.plan_for(cg, &standards);
    assert!(cg_plan.covered_by_projects.iter().any(|s| s.id == "pfoa"));
    assert!(cg_plan.still_open_after_projects.iter().any(|s| s.id == "gross_alpha"));
    assert!(cg_plan.still_open_after_projects.iter().any(|s| s.id == "radium"));

    let stw = cities.iter().find(|c| c.id == "stillwater").unwrap();
    let stw_plan = fixes.plan_for(stw, &standards);
    assert!(stw_plan.covered_by_projects.iter().any(|s| s.id == "pfos"));
    assert!(stw_plan.covered_by_projects.iter().any(|s| s.id == "lead"));

    // At least 15 of 16 metro cities have anchored capital projects; cities without one (e.g. White Bear Lake) honestly show none yet.
    let with_projects = cities
        .iter()
        .filter(|c| !fixes.plan_for(c, &standards).projects.is_empty())
        .count();
    assert!(with_projects >= 15, "expected >=15 cities with anchored capital projects, got {with_projects}");
}

fn shipped_governance() -> Governance {
    let text = std::fs::read_to_string(repo_root().join("data").join("governance.toml")).unwrap();
    Governance::parse(&text).unwrap()
}

#[test]
fn shipped_governance_has_no_problems_and_matches_doc() {
    let card = shipped();
    let standards = shipped_standards();
    let cities = shipped_cities();
    let fixes = shipped_fixes();
    let gov = shipped_governance();
    assert_eq!(gov.check(&card, &standards, &cities, &fixes), Vec::<String>::new());

    let generated = governance_report(&gov, &card, &standards, &cities, &fixes);
    let committed = std::fs::read_to_string(repo_root().join("docs").join("GOVERNANCE.md")).unwrap();
    assert_eq!(
        normalize_newlines(&committed),
        normalize_newlines(&generated),
        "docs/GOVERNANCE.md is out of date; run `cargo run -- report`"
    );
}

#[test]
fn governance_funding_summary_keeps_grants_loans_watershed_and_onetime_separate() {
    let card = shipped();
    let gov = shipped_governance();
    let s = gov.funding_summary(&card);

    // $16.9B / 20 yrs = $845M/yr baseline need
    assert_eq!(s.annual_need_million, Some(845.0));
    // Recurring infrastructure grants (WIF + PSIG) stay separate from loans & watershed
    assert_eq!(s.recurring_infra_grants_low, 50.0);
    assert_eq!(s.recurring_infra_grants_high, 100.0);
    // Recurring SRF loans (DWSRF $64M + CWSRF $184M = $248M/yr) are never added to grants
    assert_eq!(s.recurring_infra_loans_low, 248.0);
    assert_eq!(s.recurring_infra_loans_high, 248.0);
    // Watershed Clean Water Fund ($152M/yr) is never counted against pipes & plants
    assert_eq!(s.recurring_watershed_low, 152.0);
    assert_eq!(s.recurring_watershed_high, 152.0);
    // Residual ratepayer burden = $845M - [$50M..$100M] = [$745M..$795M]
    assert_eq!(s.ratepayer_burden_million(), Some((745.0, 795.0)));
    // Finite one-time pots stay strictly separate
    assert!(s.one_time_infra_low > 1200.0);
}

#[test]
fn governance_check_catches_bad_cross_refs_and_cadence_mixing() {
    let card = shipped();
    let standards = shipped_standards();
    let cities = shipped_cities();
    let fixes = shipped_fixes();
    let bad = r#"
[[body]]
id = "mn_test"
jurisdiction = "minnesota"
name = "Test Agency"
role = "regulator"
owns = "Testing"
cannot_do = "Nothing"
source = "https://example.gov/agency"

[[funding_stream]]
id = "bad_stream"
name = "Bad Stream"
administrator = "ghost_agency"
scope = "infrastructure"
mechanism = "grant"
cadence = "recurring"
total_million_low = 10.0
total_million_high = 20.0
eligible_fixes = ["no_such_fix"]
bottleneck = "none"
source = "https://example.gov/stream"

[[seam]]
id = "bad_seam"
title = "Bad Seam"
bodies = ["ghost_agency"]
metrics = ["no_such_metric"]
standards = ["no_such_standard"]
fixes = ["no_such_fix"]
cities = ["atlantis"]
what_drops = "everything"
minnesota_lever = ""
benchmark_contrast = "none"
source = "https://example.gov/seam"
"#;
    let parsed = Governance::parse(bad).unwrap();
    let problems = parsed.check(&card, &standards, &cities, &fixes);
    assert!(problems.iter().any(|p| p.contains("unknown administrator body 'ghost_agency'")));
    assert!(problems.iter().any(|p| p.contains("recurring stream must use annual_million_*")));
    assert!(problems.iter().any(|p| p.contains("unknown fix id 'no_such_fix'")));
    assert!(problems.iter().any(|p| p.contains("unknown scorecard metric id 'no_such_metric'")));
    assert!(problems.iter().any(|p| p.contains("unknown standard id 'no_such_standard'")));
    assert!(problems.iter().any(|p| p.contains("unknown city id 'atlantis'")));
    assert!(problems.iter().any(|p| p.contains("minnesota_lever is blank")));
    assert!(problems.iter().any(|p| p.contains("not covered by any [[funding_stream]]")));
}

#[test]
fn extensible_benchmarks_support_additional_countries_and_validate_registry() {
    let custom = format!(
        r#"
[[benchmark]]
id = "netherlands"
name = "Netherlands"
context = "Cold-climate groundwater & zero-chlorine distribution leader."

[[benchmark]]
id = "denmark"
name = "Denmark"

[[metric]]
id = "water_loss"
theme = "Using it well"
name = "Distribution loss"
unit = "%"
better = "lower"
[metric.target]
value = 5.0
from = "netherlands"
why = "Netherlands level."
[metric.minnesota]
value = 6.6
{SOURCED}
[metric.benchmarks.netherlands]
value = 5.0
{SOURCED}
[metric.benchmarks.denmark]
value = 7.8
{SOURCED}
"#
    );
    let card = Scorecard::parse(&custom).unwrap();
    assert_eq!(card.check(), Vec::<String>::new());
    let md = report(&card);
    assert!(md.contains("| Measure | Minnesota | Netherlands | Denmark | Target | Status |"));
    assert!(md.contains("5% (2026)"));
    assert!(md.contains("7.8% (2026)"));

    let bad = format!(
        r#"
[[benchmark]]
id = "netherlands"
name = "Netherlands"

[[metric]]
id = "x"
theme = "t"
name = "n"
unit = "%"
better = "lower"
[metric.minnesota]
value = 5.0
{SOURCED}
[metric.benchmarks.unregistered_place]
value = 3.0
{SOURCED}
"#
    );
    let bad_card = Scorecard::parse(&bad).unwrap();
    assert!(bad_card
        .check()
        .iter()
        .any(|p| p.contains("unknown benchmark id")));
}

fn shipped_regional() -> Regional {
    let text = std::fs::read_to_string(repo_root().join("data").join("regional.toml")).unwrap();
    Regional::parse(&text).unwrap()
}

fn shipped_interconnect_model() -> InterconnectModel {
    let text = std::fs::read_to_string(repo_root().join("data").join("interconnect_model.toml"))
        .unwrap();
    InterconnectModel::parse(&text).unwrap()
}

fn shipped_east_metro_model() -> EastMetroModel {
    let text = std::fs::read_to_string(repo_root().join("data").join("east_metro_model.toml"))
        .unwrap();
    EastMetroModel::parse(&text).unwrap()
}

fn shipped_northeast_metro_model() -> NortheastMetroModel {
    let text = std::fs::read_to_string(
        repo_root().join("data").join("northeast_metro_model.toml"),
    )
    .unwrap();
    NortheastMetroModel::parse(&text).unwrap()
}

fn shipped_joint_powers_model() -> JointPowersModel {
    let text =
        std::fs::read_to_string(repo_root().join("data").join("joint_powers_model.toml")).unwrap();
    JointPowersModel::parse(&text).unwrap()
}

#[test]
fn shipped_regional_has_no_problems_and_matches_doc() {
    let cities = shipped_cities();
    let fixes = shipped_fixes();
    let regional = shipped_regional();
    let model = shipped_interconnect_model();
    let east_metro = shipped_east_metro_model();
    let northeast_metro = shipped_northeast_metro_model();
    let joint_powers = shipped_joint_powers_model();
    assert_eq!(regional.check(&cities, &fixes), Vec::<String>::new());
    assert_eq!(model.check(&regional), Vec::<String>::new());
    assert_eq!(east_metro.check(&regional), Vec::<String>::new());
    assert_eq!(northeast_metro.check(&regional), Vec::<String>::new());
    assert_eq!(joint_powers.check(&regional), Vec::<String>::new());

    let rollup = regional.scale_rollup(&cities, &fixes);
    let (hub_lo, _) = rollup.hub_per_resident();
    let (sub_lo, _) = rollup.suburb_per_resident();
    assert!(hub_lo > 0.0 && hub_lo < 500.0, "expected core hub $/person < $500, got {hub_lo}");
    assert!(sub_lo > hub_lo * 4.0, "expected standalone suburb $/person > 4x core hubs, got {sub_lo} vs {hub_lo}");
    assert!(rollup.east_metro_3m_capex_low > 500.0, "expected East Metro 3M bids > $500M");

    let generated = regional_report(
        &regional,
        &cities,
        &fixes,
        Some(&model),
        Some(&east_metro),
        Some(&northeast_metro),
        Some(&joint_powers),
    );
    assert!(generated.contains("CortenForge Goodhart-gated physical model"));
    assert!(generated.contains("East Metro 3M Backbone"));
    assert!(generated.contains("Northeast Metro / White Bear Lake"));
    assert!(generated.contains("Non-Settlement Joint-Powers & Brine Minimization"));
    let committed = std::fs::read_to_string(repo_root().join("docs").join("REGIONAL.md")).unwrap();
    assert_eq!(
        normalize_newlines(&committed),
        normalize_newlines(&generated),
        "docs/REGIONAL.md is out of date; run `cargo run -- report`"
    );
}

#[test]
fn regional_check_catches_unknown_city_and_project_refs() {
    let cities = shipped_cities();
    let fixes = shipped_fixes();
    let bad = r#"
[[hub]]
id = "bad_hub"
city = "atlantis"
name = "Bad Hub"
source_water = "Ocean"
communities_served = 0
avg_demand_mgd = 50.0
peak_demand_mgd = 30.0
design_capacity_mgd = 40.0
max_capacity_mgd = 20.0
anchor_project = "missing_proj"
source = "not-a-url"
note = ""

[[case_study]]
id = "bad_cs"
title = "Bad"
corridor = "Nowhere"
cities = ["atlantis"]
standalone_projects = ["missing_proj"]
study_year = 2026
standalone_label = "a"
standalone_estimate_million_low = 20.0
standalone_estimate_million_high = 10.0
regional_label = "b"
outcome = "c"
why_outcome = ""
cortenforge_hook = ""
source = "bad-url"
"#;
    let parsed = Regional::parse(bad).unwrap();
    let problems = parsed.check(&cities, &fixes);
    assert!(problems.iter().any(|p| p.contains("unknown city id 'atlantis'")));
    assert!(problems.iter().any(|p| p.contains("unknown anchor_project 'missing_proj'")));
    assert!(problems.iter().any(|p| p.contains("unknown standalone project id 'missing_proj'")));
    assert!(problems.iter().any(|p| p.contains("standalone_estimate_million_low..high")));
    assert!(problems.iter().any(|p| p.contains("cortenforge_hook cannot be blank")));
}

fn shipped_blueprint() -> Blueprint {
    let text = std::fs::read_to_string(repo_root().join("data").join("blueprint.toml")).unwrap();
    Blueprint::parse(&text).unwrap()
}

#[test]
fn shipped_blueprint_has_no_problems_fits_mccarrons_and_matches_doc() {
    let cities = shipped_cities();
    let gov = shipped_governance();
    let regional = shipped_regional();
    let model = shipped_interconnect_model();
    let east_metro = shipped_east_metro_model();
    let northeast_metro = shipped_northeast_metro_model();
    let joint_powers = shipped_joint_powers_model();
    let st_paul_upgrade = shipped_st_paul_upgrade_model();
    let bp = shipped_blueprint();

    assert_eq!(bp.check(&cities, &gov), Vec::<String>::new());

    let rollup = compute_rollup(
        Some(&regional),
        Some(&model),
        Some(&east_metro),
        Some(&northeast_metro),
        Some(&joint_powers),
        Some(&st_paul_upgrade),
    );
    assert!(
        rollup.triad_fits_mccarrons,
        "Core Triad ({:.1} avg / {:.1} peak) must fit McCarrons headroom",
        rollup.triad_avg_mgd,
        rollup.triad_peak_mgd
    );
    assert!(
        rollup.full_plus_outer_exceeds_ceiling,
        "Adding Hastings + Lino Lakes ({:.1} peak) should exceed 42 MGD ceiling",
        rollup.full_plus_outer_peak_mgd
    );
    assert!(rollup.net_capex_avoided_low_m > 210.0);
    assert!(rollup.shared_mccarrons_expansion_adj_m > 70.0);
    assert_eq!(rollup.total_metro_reach, 950_398);

    let generated = blueprint_report(&bp, &rollup, &cities, &gov);
    let committed = std::fs::read_to_string(repo_root().join("docs").join("BLUEPRINT.md")).unwrap();
    assert_eq!(
        normalize_newlines(&committed),
        normalize_newlines(&generated),
        "docs/BLUEPRINT.md is out of date; run `cargo run -- report`"
    );
}

#[test]
fn shipped_site_renders_all_four_views_and_matches_generated_files() {
    let ws = NationalWorkspace::load(repo_root()).unwrap();
    assert_eq!(ws.validate(), Vec::<String>::new());
    let ranks = ws.national_ranks();
    let links = ws.state_links(&ws.primary.profile.id);
    let bundle = ws
        .primary
        .build_site_bundle(
            &links,
            "../",
            "../index.html",
            ranks.get(&ws.primary.profile.id),
        )
        .unwrap();

    let card = &ws.primary.card;
    let ex = ws.primary.extra.as_ref().unwrap();
    let standards = &ex.standards;
    let cities = &ex.cities;
    let fixes = ex.fixes.as_ref().unwrap();
    let gov = ex.governance.as_ref().unwrap();
    let regional = ex.regional.as_ref().unwrap();
    let blueprint = ex.blueprint.as_ref().unwrap();
    assert!(
        bundle.index_html.contains("cortenforge-st-paul-upgrade"),
        "missing CortenForge Goodhart-gated St. Paul global best-in-class card in site/index.html"
    );
    assert!(
        bundle.index_html.contains("cortenforge-interconnect"),
        "missing CortenForge Goodhart-gated interconnect model card in site/index.html"
    );
    assert!(
        bundle.index_html.contains("cortenforge-east-metro"),
        "missing CortenForge Goodhart-gated East Metro backbone card in site/index.html"
    );
    assert!(
        bundle.index_html.contains("cortenforge-northeast-metro"),
        "missing CortenForge Goodhart-gated Northeast Metro aquifer card in site/index.html"
    );
    assert!(
        bundle.index_html.contains("cortenforge-joint-powers"),
        "missing CortenForge Goodhart-gated Joint-Powers card in site/index.html"
    );
    assert!(
        bundle.index_html.contains("<svg viewBox="),
        "missing inline SVG charts in site/index.html"
    );
    for view in [
        "view-scorecard",
        "view-tap",
        "view-fixes",
        "view-governance",
        "view-blueprint",
        "view-sandbox",
    ] {
        assert!(bundle.index_html.contains(view), "missing view {view}");
    }
    for p in &blueprint.pillar {
        assert!(bundle.index_html.contains(&p.id), "missing blueprint pillar {}", p.id);
    }
    assert!(
        bundle.app_js.contains("explorer.wasm"),
        "missing Rust->WASM loader in site/app.js"
    );
    assert!(
        repo_root().join("site").join("explorer.wasm").is_file(),
        "missing compiled site/explorer.wasm binary"
    );
    for m in &card.metric {
        assert!(bundle.index_html.contains(&m.id), "missing metric {}", m.id);
    }
    for c in cities {
        assert!(bundle.index_html.contains(&c.name), "missing city {}", c.name);
    }
    for f in &fixes.fix {
        assert!(bundle.index_html.contains(&f.id), "missing fix {}", f.id);
    }
    for sm in &gov.seam {
        assert!(bundle.index_html.contains(&sm.title), "missing seam {}", sm.id);
    }
    for gb in &standards.global_benchmark {
        assert!(bundle.index_html.contains(&gb.id), "missing global tap benchmark {}", gb.id);
    }
    for cs in &regional.case_study {
        assert!(bundle.index_html.contains(&cs.id), "missing regional case study {}", cs.id);
    }

    let site_dir = repo_root().join("site");
    let mn_on_disk = std::fs::read_to_string(site_dir.join("minnesota").join("index.html"))
        .unwrap_or_else(|e| panic!("missing site/minnesota/index.html ({e}); run `cargo run -- site`"));
    assert_eq!(
        normalize_newlines(&mn_on_disk),
        normalize_newlines(&bundle.index_html),
        "site/minnesota/index.html is out of date; run `cargo run -- site`"
    );
    for (name, expected) in [
        ("style.css", &bundle.style_css),
        ("app.js", &bundle.app_js),
    ] {
        let on_disk = std::fs::read_to_string(site_dir.join(name))
            .unwrap_or_else(|e| panic!("missing site/{name} ({e}); run `cargo run -- site`"));
        assert_eq!(
            normalize_newlines(&on_disk),
            normalize_newlines(expected),
            "site/{name} is out of date; run `cargo run -- site`"
        );
    }
}

#[test]
fn shipped_profile_is_valid_and_validation_catches_bad_profiles() {
    let text = std::fs::read_to_string(repo_root().join("data").join("profile.toml")).unwrap();
    let profile = Profile::parse(&text).unwrap();
    assert_eq!(profile.check(), Vec::<String>::new());
    assert_eq!(profile.id, "minnesota");
    assert!(profile.has_wasm_sandbox);

    let bad = Profile::parse(
        r#"
id = "state"
name = "   "
short_name = ""
metro_name = "Metro"
flagship_city = "City"
flagship_city_id = "Bad-City"
health_agency = "   "
"#,
    )
    .unwrap();
    let problems = bad.check();
    assert!(problems.iter().any(|p| p.contains("profile.id") && p.contains("reserved")));
    assert!(problems.iter().any(|p| p.contains("profile.name")));
    assert!(problems.iter().any(|p| p.contains("profile.short_name")));
    assert!(problems.iter().any(|p| p.contains("profile.flagship_city_id")));
    assert!(problems.iter().any(|p| p.contains("profile.health_agency")));
}

#[test]
fn cli_init_bootstraps_arid_and_water_rich_states_with_zero_minnesota_leaks() {
    let bin = env!("CARGO_BIN_EXE_american-water");
    let unique = format!(
        "american-water-init-test-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let tmp = std::env::temp_dir().join(unique);
    let az_dir = tmp.join("arizona");
    let mi_dir = tmp.join("michigan");

    let run = |args: &[&str]| Command::new(bin).args(args).output().unwrap();

    // 1. Bootstrap Arizona (arid) and Michigan (water_rich)
    let az_init = run(&[
        "init",
        az_dir.to_str().unwrap(),
        "--id",
        "arizona",
        "--name",
        "Arizona",
        "--short",
        "AZ",
        "--metro",
        "Phoenix Metro",
        "--city",
        "Phoenix",
        "--climate",
        "arid",
        "--agency",
        "Arizona Department of Environmental Quality (ADEQ)",
    ]);
    assert!(
        az_init.status.success(),
        "az init failed: {}",
        String::from_utf8_lossy(&az_init.stderr)
    );

    // Refuses overwrite without --force, succeeds with --force
    let az_dup = run(&[
        "init",
        az_dir.to_str().unwrap(),
        "--id",
        "arizona",
        "--name",
        "Arizona",
    ]);
    assert!(!az_dup.status.success());
    let az_force = run(&[
        "init",
        az_dir.to_str().unwrap(),
        "--id",
        "arizona",
        "--name",
        "Arizona",
        "--short",
        "AZ",
        "--metro",
        "Phoenix Metro",
        "--city",
        "Phoenix",
        "--climate",
        "arid",
        "--agency",
        "Arizona Department of Environmental Quality (ADEQ)",
        "--force",
    ]);
    assert!(az_force.status.success());

    let mi_init = run(&[
        "init",
        mi_dir.to_str().unwrap(),
        "--id",
        "michigan",
        "--name",
        "Michigan",
        "--short",
        "MI",
        "--metro",
        "Detroit Metro",
        "--city",
        "Detroit",
        "--climate",
        "water_rich",
        "--agency",
        "Michigan Department of Environment, Great Lakes, and Energy (EGLE)",
    ]);
    assert!(
        mi_init.status.success(),
        "mi init failed: {}",
        String::from_utf8_lossy(&mi_init.stderr)
    );

    // 2. Climate-specific targets: arid Arizona gets Israel 87% reuse + Singapore 141 L/day;
    // water-rich Michigan leaves wastewater reuse untargeted and uses Denmark 97 L/day.
    let az_card = Scorecard::parse(
        &std::fs::read_to_string(az_dir.join("data").join("scorecard.toml")).unwrap(),
    )
    .unwrap();
    let az_reuse = az_card.metric.iter().find(|m| m.id == "wastewater_reuse").unwrap();
    assert_eq!(az_reuse.target.as_ref().map(|t| (t.from.as_str(), t.value)), Some(("israel", 87.0)));
    let az_home = az_card.metric.iter().find(|m| m.id == "home_use").unwrap();
    assert_eq!(az_home.target.as_ref().map(|t| (t.from.as_str(), t.value)), Some(("singapore", 141.0)));

    let mi_card = Scorecard::parse(
        &std::fs::read_to_string(mi_dir.join("data").join("scorecard.toml")).unwrap(),
    )
    .unwrap();
    let mi_reuse = mi_card.metric.iter().find(|m| m.id == "wastewater_reuse").unwrap();
    assert!(mi_reuse.target.is_none());
    let mi_home = mi_card.metric.iter().find(|m| m.id == "home_use").unwrap();
    assert_eq!(mi_home.target.as_ref().map(|t| (t.from.as_str(), t.value)), Some(("denmark", 97.0)));

    // 3. Add a sample city tap report to Arizona to test city ordering, heatmap, and verification.
    std::fs::write(
        az_dir.join("data").join("cities").join("phoenix.toml"),
        r#"id = "phoenix"
name = "Phoenix"
utility = "City of Phoenix Water Services"
pwsid = "AZ0407025"
population = 1700000
source_water = "Salt/Verde rivers, Colorado River (CAP), and groundwater wells"
year = 2025
source = "https://www.phoenix.gov/waterservices/waterquality"

[[reading]]
standard = "arsenic"
value = 5.4
low = 1.0
high = 8.2
unit = "ppb"
basis = "system average"
"#,
    )
    .unwrap();

    // 4. Full pipeline (`check`, `report`, `site`, `verify`, `audit`) must pass for both states.
    for (label, dir, state_name, short_name, city_name) in [
        ("arizona", &az_dir, "Arizona", "AZ", "Phoenix"),
        ("michigan", &mi_dir, "Michigan", "MI", "Detroit"),
    ] {
        let dir_s = dir.to_str().unwrap();
        for cmd in ["check", "report", "site", "verify", "audit"] {
            let out = run(&[cmd, "--root", dir_s]);
            assert!(
                out.status.success(),
                "{label} `{cmd}` failed:\nstdout: {}\nstderr: {}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
        }

        let sc_md = std::fs::read_to_string(dir.join("docs").join("SCORECARD.md")).unwrap();
        let std_md = std::fs::read_to_string(dir.join("docs").join("STANDARDS.md")).unwrap();
        let fix_md = std::fs::read_to_string(dir.join("docs").join("FIXES.md")).unwrap();
        let gov_md = std::fs::read_to_string(dir.join("docs").join("GOVERNANCE.md")).unwrap();
        let html = std::fs::read_to_string(dir.join("site").join("index.html")).unwrap();

        assert!(sc_md.contains(&format!("# {state_name} water scorecard")));
        assert!(std_md.contains(&format!("Legal bar ({short_name} city must meet)")));
        assert!(fix_md.contains(&format!("# {state_name} drinking water: fixes, tradeoffs and costs")));
        assert!(gov_md.contains(&format!("# {state_name} water: governance, funding and structural seams")));
        assert!(html.contains(&format!("<div class=\"brand\">{state_name} Water</div>")));
        assert!(html.contains(city_name) || label == "michigan");
        assert!(!html.contains("view-blueprint"), "{label} should omit blueprint tab when absent");
        assert!(!html.contains("view-sandbox"), "{label} should omit WASM sandbox tab when disabled");

        for (fname, body) in [
            ("SCORECARD.md", &sc_md),
            ("STANDARDS.md", &std_md),
            ("FIXES.md", &fix_md),
            ("GOVERNANCE.md", &gov_md),
            ("site/index.html", &html),
        ] {
            for leak in [
                "Minnesota",
                "St. Paul",
                "Legacy Clean Water Fund",
                "3M East Metro",
            ] {
                assert!(
                    !body.contains(leak),
                    "{label} {fname} leaked Minnesota-specific string '{leak}'"
                );
            }
        }
    }

    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn shipped_multi_state_site_links_minnesota_arizona_and_michigan() {
    let dir_html = std::fs::read_to_string(repo_root().join("site").join("index.html")).unwrap();
    let states_redirect = std::fs::read_to_string(repo_root().join("site").join("states.html")).unwrap();
    let mn_html = std::fs::read_to_string(repo_root().join("site").join("minnesota").join("index.html")).unwrap();
    let az_html = std::fs::read_to_string(repo_root().join("site").join("arizona").join("index.html")).unwrap();
    let mi_html = std::fs::read_to_string(repo_root().join("site").join("michigan").join("index.html")).unwrap();
    let wv_html = std::fs::read_to_string(repo_root().join("site").join("west_virginia").join("index.html")).unwrap();
    let la_html = std::fs::read_to_string(repo_root().join("site").join("louisiana").join("index.html")).unwrap();
    let nj_html = std::fs::read_to_string(repo_root().join("site").join("new_jersey").join("index.html")).unwrap();
    let ct_html = std::fs::read_to_string(repo_root().join("site").join("connecticut").join("index.html")).unwrap();
    let wy_html = std::fs::read_to_string(repo_root().join("site").join("wyoming").join("index.html")).unwrap();
    let ri_html = std::fs::read_to_string(repo_root().join("site").join("rhode_island").join("index.html")).unwrap();
    let in_html = std::fs::read_to_string(repo_root().join("site").join("indiana").join("index.html")).unwrap();
    let nh_html = std::fs::read_to_string(repo_root().join("site").join("new_hampshire").join("index.html")).unwrap();
    let wi_html = std::fs::read_to_string(repo_root().join("site").join("wisconsin").join("index.html")).unwrap();
    let oh_html = std::fs::read_to_string(repo_root().join("site").join("ohio").join("index.html")).unwrap();
    let pa_html = std::fs::read_to_string(repo_root().join("site").join("pennsylvania").join("index.html")).unwrap();
    let fl_html = std::fs::read_to_string(repo_root().join("site").join("florida").join("index.html")).unwrap();
    let nm_html = std::fs::read_to_string(repo_root().join("site").join("new_mexico").join("index.html")).unwrap();
    let ny_html = std::fs::read_to_string(repo_root().join("site").join("new_york").join("index.html")).unwrap();
    let ia_html = std::fs::read_to_string(repo_root().join("site").join("iowa").join("index.html")).unwrap();
    let co_html = std::fs::read_to_string(repo_root().join("site").join("colorado").join("index.html")).unwrap();
    let id_html = std::fs::read_to_string(repo_root().join("site").join("idaho").join("index.html")).unwrap();
    let va_html = std::fs::read_to_string(repo_root().join("site").join("virginia").join("index.html")).unwrap();
    let sc_html = std::fs::read_to_string(repo_root().join("site").join("south_carolina").join("index.html")).unwrap();
    let or_html = std::fs::read_to_string(repo_root().join("site").join("oregon").join("index.html")).unwrap();
    let wa_html = std::fs::read_to_string(repo_root().join("site").join("washington").join("index.html")).unwrap();
    let ma_html = std::fs::read_to_string(repo_root().join("site").join("massachusetts").join("index.html")).unwrap();
    let ca_html = std::fs::read_to_string(repo_root().join("site").join("california").join("index.html")).unwrap();
    let de_html = std::fs::read_to_string(repo_root().join("site").join("delaware").join("index.html")).unwrap();
    let al_html = std::fs::read_to_string(repo_root().join("site").join("alabama").join("index.html")).unwrap();
    let mo_html = std::fs::read_to_string(repo_root().join("site").join("missouri").join("index.html")).unwrap();
    let me_html = std::fs::read_to_string(repo_root().join("site").join("maine").join("index.html")).unwrap();
    let nc_html = std::fs::read_to_string(repo_root().join("site").join("north_carolina").join("index.html")).unwrap();
    let ga_html = std::fs::read_to_string(repo_root().join("site").join("georgia").join("index.html")).unwrap();
    let ms_html = std::fs::read_to_string(repo_root().join("site").join("mississippi").join("index.html")).unwrap();
    let mt_html = std::fs::read_to_string(repo_root().join("site").join("montana").join("index.html")).unwrap();
    let il_html = std::fs::read_to_string(repo_root().join("site").join("illinois").join("index.html")).unwrap();
    let tx_html = std::fs::read_to_string(repo_root().join("site").join("texas").join("index.html")).unwrap();
    let ar_html = std::fs::read_to_string(repo_root().join("site").join("arkansas").join("index.html")).unwrap();
    let ks_html = std::fs::read_to_string(repo_root().join("site").join("kansas").join("index.html")).unwrap();
    let md_html = std::fs::read_to_string(repo_root().join("site").join("maryland").join("index.html")).unwrap();
    let tn_html = std::fs::read_to_string(repo_root().join("site").join("tennessee").join("index.html")).unwrap();
    let ok_html = std::fs::read_to_string(repo_root().join("site").join("oklahoma").join("index.html")).unwrap();
    let nv_html = std::fs::read_to_string(repo_root().join("site").join("nevada").join("index.html")).unwrap();
    let vt_html = std::fs::read_to_string(repo_root().join("site").join("vermont").join("index.html")).unwrap();
    let ky_html = std::fs::read_to_string(repo_root().join("site").join("kentucky").join("index.html")).unwrap();
    let nd_html = std::fs::read_to_string(repo_root().join("site").join("north_dakota").join("index.html")).unwrap();
    let ut_html = std::fs::read_to_string(repo_root().join("site").join("utah").join("index.html")).unwrap();
    let ne_html = std::fs::read_to_string(repo_root().join("site").join("nebraska").join("index.html")).unwrap();
    let sd_html = std::fs::read_to_string(repo_root().join("site").join("south_dakota").join("index.html")).unwrap();
    let ak_html = std::fs::read_to_string(repo_root().join("site").join("alaska").join("index.html")).unwrap();
    let hi_html = std::fs::read_to_string(repo_root().join("site").join("hawaii").join("index.html")).unwrap();
    let dc_html = std::fs::read_to_string(repo_root().join("site").join("district_of_columbia").join("index.html")).unwrap();
    let pr_html = std::fs::read_to_string(repo_root().join("site").join("puerto_rico").join("index.html")).unwrap();
    let trb_html = std::fs::read_to_string(repo_root().join("site").join("tribal_nations").join("index.html")).unwrap();

    // All 50 U.S. states, D.C., and Puerto Rico (52 jurisdictions) stay apples-to-apples in the ranking table & SVG map,
    // while Indian Country / Tribal Nations renders as a dedicated Federal Overlay spotlight (zero double-counting).
    let dir_row_count = dir_html.matches("data-dir-row").count();
    assert_eq!(dir_row_count, 52, "expected all 52 core U.S. jurisdictions in site/index.html");
    assert!(dir_html.contains("American Water"));
    assert!(dir_html.contains("50 States, DC, PR &amp; Tribal"));
    assert!(dir_html.contains("id=\"state-jump\""));
    assert!(!dir_html.contains("meta-pills"), "Layer 0 header must omit meta-pill stat spam");
    assert!(!dir_html.contains("vision-banner"), "Layer 0 must omit redundant vision banners");
    assert!(!mn_html.contains("meta-pills"), "Layer 0 state header must omit meta-pill stat spam");
    assert!(!mn_html.contains("vision-banner"), "Layer 0 state page must omit redundant vision banner");
    assert!(!mn_html.contains("pyramid-steps"), "Layer 0 state header must omit internal L1-L4 pyramid pills");
    assert!(
        dir_html.contains("national-l4-rollup"),
        "expected National L4 Blueprint Rollup section in site/index.html"
    );
    assert!(dir_html.contains("Priority Triage: Highest-Severity U.S. Jurisdictions (All 53/53 L4 Blueprints Live)"));
    assert!(dir_html.contains("L4 · Blueprint Live"));
    assert_eq!(
        dir_html.matches("data-us-tile").count(),
        52,
        "expected all 52 U.S. jurisdictions (50 states + D.C. & PR) on the interactive U.S. SVG tile map"
    );
    assert_eq!(
        dir_html.matches("data-tribal-overlay").count(),
        1,
        "expected Indian Country / Tribal Nations federal overlay spotlight on site/index.html"
    );
    assert_eq!(
        dir_html.matches("data-nc-row").count(),
        277,
        "expected all 277 checked utilities (269 state/territory + 8 Tribal) in the National Utility Tap Explorer"
    );
    assert!(
        dir_html.matches("data-nc-vio=\"1\"").count() >= 21,
        "expected structured EPA SDWIS health-violation rows in the National Utility Tap Explorer"
    );
    assert!(states_redirect.contains("url=index.html"), "legacy states.html should redirect cleanly to root index.html");
    assert!(dir_html.contains("minnesota/index.html#tap/st_paul"));
    assert!(dir_html.contains("arizona/index.html#tap/tempe"));
    assert!(dir_html.contains("nebraska/index.html#tap/omaha"));
    assert!(dir_html.contains("oklahoma/index.html#tap/broken_arrow"));
    assert!(dir_html.contains("alaska/index.html#tap/anchorage"));
    assert!(dir_html.contains("hawaii/index.html#tap/honolulu"));
    assert!(dir_html.contains("district_of_columbia/index.html#tap/washington_dc"));
    assert!(dir_html.contains("puerto_rico/index.html#tap/san_juan_metro"));
    assert!(dir_html.contains("tribal_nations/index.html#tap/hopi_polacca"));
    assert!(mn_html.contains("class=\"back-pill\" href=\"../index.html\""), "Minnesota page should link cleanly back to All U.S.");
    assert!(mn_html.contains("data-wasm-src=\"../explorer.wasm\""), "Minnesota L4 sandbox must point to root ../explorer.wasm");
    assert!(mn_html.contains("id=\"view-counties\""), "Minnesota page must render All-87-County & Utility Explorer tab");
    assert!(mn_html.contains("data-counties-src=\"counties.json\""), "Minnesota county explorer must reference lazy-loaded counties.json");
    let mn_cty_json = std::fs::read_to_string(repo_root().join("site").join("minnesota").join("counties.json")).expect("read site/minnesota/counties.json");
    assert!(mn_cty_json.contains("\"fips\":\"27123\""), "Minnesota counties.json must include Ramsey County (27123)");
    assert!(mn_cty_json.contains("\"pwsid\":\"MN1620026\""), "Minnesota counties.json must include St. Paul Regional Water Services");
    assert!(ca_html.contains("id=\"view-counties\""), "California page must render All-County & Utility Explorer tab");
    assert!(tx_html.contains("id=\"view-counties\""), "Texas page must render All-County & Utility Explorer tab");
    assert!(pr_html.contains("id=\"view-counties\""), "Puerto Rico page must render All-Municipio & Utility Explorer tab");
    assert!(trb_html.contains("id=\"view-counties\""), "Tribal Nations overlay must render All-Tribal-Regions & 748-CWS tab");
    let ca_cty_json = std::fs::read_to_string(repo_root().join("site").join("california").join("counties.json")).expect("read site/california/counties.json");
    assert!(ca_cty_json.contains("\"fips\":\"06037\""), "California counties.json must include Los Angeles County (06037)");
    assert!(ca_cty_json.contains("\"vio_causes\":["), "California counties.json must include SDWIS health-violation causes");
    let trb_cty_json = std::fs::read_to_string(repo_root().join("site").join("tribal_nations").join("counties.json")).expect("read site/tribal_nations/counties.json");
    assert!(trb_cty_json.contains("\"fips\":\"99000\""), "Tribal counties.json must include Navajo Nation EPA (99000)");
    let nat_cty_idx = std::fs::read_to_string(repo_root().join("site").join("counties_index.json")).expect("read site/counties_index.json");
    assert!(nat_cty_idx.contains("\"total_counties\":3221"), "counties_index.json must cover all 3,221 U.S. counties/municipios");
    assert!(nat_cty_idx.contains("\"total_tribal_regions\":10"), "counties_index.json must cover all 10 Tribal primacy regions");
    assert!(nat_cty_idx.contains("\"total_cws\":49213"), "counties_index.json must cover all 49,213 mapped active CWS");
    assert!(nat_cty_idx.contains("\"total_wells\":42449742"), "counties_index.json must carry exact USGS 2015 private-well total (42,449,742 across 3,219 counties)");
    assert!(nat_cty_idx.contains("\"total_buyers\":11104") && nat_cty_idx.contains("\"total_hubs\":4594"), "counties_index.json must carry real EPA SDWA wholesale buyer/hub totals");
    assert!(nat_cty_idx.contains("\"total_untreated\":4958") && nat_cty_idx.contains("\"total_sig_def\":8813"), "counties_index.json must carry untreated-GW and latest-survey significant deficiency totals");
    assert!(nat_cty_idx.contains("\"total_open_vio_cws\":2357") && nat_cty_idx.contains("\"mp\":["), "counties_index.json must carry still-open health violation CWS count and measured MCL exceedance peaks");
    assert!(nat_cty_idx.contains("\"total_dac\":1136") && mn_cty_json.contains("\"income_year\":2024"), "counties_index.json & counties.json must carry 2024 Census MHI/poverty and 1,136 DWSRF DAC counties");
    assert!(nat_cty_idx.contains("\"total_li_over10\":3409") && nat_cty_idx.contains("\"total_unreg_pfas_cws\":3166"), "counties_index.json must carry full UCMR 5 Lithium >=10 ppb and 24 unregulated PFAS counts");
    assert!(mn_cty_json.contains("\"usgs_year\":2015"), "Minnesota counties.json must carry USGS 2015 metadata");
    let zips_idx = std::fs::read_to_string(repo_root().join("site").join("zips_index.json")).expect("read site/zips_index.json");
    assert!(zips_idx.contains("\"55101\":\"27123\""), "zips_index.json must map St. Paul 55101 -> Ramsey County 27123");
    assert!(zips_idx.contains("\"77002\":\"48201\""), "zips_index.json must map Houston 77002 -> Harris County 48201");
    assert!(zips_idx.contains("\"00901\":\"72127\""), "zips_index.json must map San Juan 00901 -> San Juan Municipio 72127");
    assert!(zips_idx.contains("\"86515\":\"35031,99009\""), "zips_index.json must map Window Rock 86515 -> McKinley County + Tribal Region 9");
    assert!(nat_cty_idx.contains("\"fips\":\"27123\"") && nat_cty_idx.contains("\"fips\":\"06037\"") && nat_cty_idx.contains("\"fips\":\"48201\"") && nat_cty_idx.contains("\"fips\":\"72127\"") && nat_cty_idx.contains("\"fips\":\"99000\""), "counties_index.json must include MN, CA, TX, PR, and Tribal Navajo Nation");
    assert!(nat_cty_idx.contains("\"vc\":["), "counties_index.json must include health-violation cause arrays");
    assert!(dir_html.contains("id=\"national-county-search\""), "site/index.html must render National All-County Search");
    assert!(ne_html.contains("data-wasm-src=\"../explorer.wasm\""), "Child L4 state pages must point to root ../explorer.wasm");
    assert!(ne_html.contains("data-sb-model="), "Child L4 state pages must render live WASM model tabs");
    assert!(trb_html.contains("data-wasm-src=\"../explorer.wasm\""), "Tribal Nations overlay must expose live WASM sandbox");
    assert!(trb_html.contains("data-sb-model=\"tribal_sw_navajo_hopi_pipelines\""), "Tribal Nations overlay must expose coupled SW pipeline WASM tab");
    assert!(mn_html.contains("rank-pill-link"), "Minnesota header should display national priority rank pill");
    assert!(mn_html.contains("States &amp; Territories (52)"));
    assert!(!mn_html.contains("L3 · Metro Tap States"));
    assert!(mn_html.contains("Tribal Nations (1)"));
    assert!(ne_html.contains("rank-pill-link"), "Child state pages should display national priority rank pill");
    assert!(!trb_html.contains("rank-pill-link"), "Tribal overlay should not receive a distorted 52-state rank pill");
    assert!(dir_html.contains("data-dir-lens=\"scale\""));
    assert!(dir_html.contains("id=\"national-funding-tool\""), "National directory must render Comparison & Federal Funding Allocator");
    assert!(dir_html.contains("id=\"nat-tool-data\""), "National directory must embed validated 53-jurisdiction JSON dataset");
    assert!(dir_html.contains("id=\"nt-budget\""), "Funding allocator must include annual federal budget slider");
    assert!(dir_html.contains("id=\"nt-tribal\""), "Funding allocator must include Tribal Nations trust set-aside slider");
    assert!(dir_html.contains("id=\"nt-cmp-3\""), "Head-to-head comparator must include 4 jurisdiction selectors");
    assert!(dir_html.contains("\"id\":\"minnesota\"") && dir_html.contains("\"srf_base_m\":19.07"), "Embedded dataset must include Minnesota's exact verified FY26 EPA Base SRF ($19.07M)");
    assert!(dir_html.contains("\"id\":\"tribal_nations\"") && dir_html.contains("\"srf_base_m\":22.87"), "Embedded dataset must include Tribal Nations' exact verified FY26 EPA Base SRF ($22.87M)");
    assert!(dir_html.contains("$149.0B total"), "EPA need total should align to one decimal place");
    assert!(dir_html.contains("sort-btn sort-active"), "default priority sort should be highlighted");
    assert!(dir_html.contains("West Virginia"), "West Virginia should appear in Priority Triage");
    assert!(dir_html.contains("Puerto Rico"), "Puerto Rico should appear in Priority Triage");
    assert!(dir_html.contains("78.5%"), "New Jersey UCMR 5 PFAS exceedance should render");

    // State switcher dropdown lists all 52 core jurisdictions + 1 Tribal Federal Overlay (53 total, zero duplicates)
    let select_start = mn_html.find("id=\"state-jump\"").unwrap();
    let select_end = mn_html[select_start..].find("</select>").unwrap() + select_start;
    let select_block = &mn_html[select_start..select_end];
    assert_eq!(
        select_block.matches("<option ").count(),
        53,
        "state switcher dropdown should list all 52 jurisdictions + 1 Tribal overlay exactly once"
    );

    // State switcher dropdown & directory links resolve cleanly from root hub and all 48 state subdirs
    assert!(dir_html.contains("value=\"minnesota/index.html\""));
    assert!(dir_html.contains("value=\"arizona/index.html\""));
    assert!(mn_html.contains("href=\"../index.html\""));
    assert!(mn_html.contains("href=\"../style.css\""));
    assert!(mn_html.contains("value=\"../arizona/index.html\""));
    assert!(mn_html.contains("value=\"../michigan/index.html\""));
    assert!(az_html.contains("href=\"../index.html\""));
    assert!(az_html.contains("href=\"../style.css\""));
    assert!(az_html.contains("value=\"../minnesota/index.html\""));
    assert!(az_html.contains("value=\"../michigan/index.html\""));
    assert!(mi_html.contains("href=\"../index.html\""));
    assert!(mi_html.contains("value=\"../minnesota/index.html\""));
    assert!(mi_html.contains("value=\"../arizona/index.html\""));

    // State-specific facts rendered cleanly with zero misleading $0M/yr or grammar glitches
    assert!(mn_html.contains("6,582 <span class=\"kpi-sub\">systems</span>"));
    assert!(!mn_html.contains("systems systems"));
    assert!(az_html.contains("Arizona Water"));
    assert!(az_html.contains("Phoenix"));
    assert!(az_html.contains("Tucson"));
    assert!(az_html.contains("Mesa"));
    assert!(az_html.contains("Gilbert"));
    assert!(az_html.contains("Tempe"));
    assert!(az_html.contains("70.5 ppt"));
    assert!(az_html.contains("553 L/day"));
    assert!(!az_html.contains("$0M/yr"), "Arizona should say 'not yet cataloged', never $0M/yr");
    assert!(!az_html.contains("systems systems"));
    assert!(!az_html.contains("Minnesota Water"));
    assert!(mi_html.contains("Michigan Water"));
    assert!(mi_html.contains("Detroit"));
    assert!(mi_html.contains("Flint"));
    assert!(mi_html.contains("Grand Rapids"));
    assert!(mi_html.contains("Kalamazoo"));
    assert!(mi_html.contains("Lansing"));
    assert!(mi_html.contains("6.98 ppb"));
    assert!(mi_html.contains("Michigan LCR Action Level"));
    assert!(mi_html.contains("PFNA (PFAS)"));
    assert!(!mi_html.contains("$0M/yr"), "Michigan should say 'not yet cataloged', never $0M/yr");
    assert!(!mi_html.contains("systems separate public systems"));
    assert!(!mn_html.contains("1 seams"), "singular '1 seam' required if ever rendered");
    assert!(wv_html.contains("West Virginia Water"));
    assert!(wv_html.contains("Charleston (Kanawha Valley)"));
    assert!(wv_html.contains("Huntington"));
    assert!(wv_html.contains("Parkersburg"));
    assert!(wv_html.contains("Morgantown"));
    assert!(wv_html.contains("Wheeling"));
    assert!(wv_html.contains("vio-alert"));
    assert!(wv_html.contains("29.1 ppt"));
    assert!(wv_html.contains("WV Bureau for Public Health"));
    assert!(!wv_html.contains("$0M/yr"), "West Virginia must never fabricate $0M/yr");
    assert!(la_html.contains("Louisiana Water"));
    assert!(la_html.contains("New Orleans (SWBNO)"));
    assert!(la_html.contains("Baton Rouge"));
    assert!(la_html.contains("Shreveport"));
    assert!(la_html.contains("Tangipahoa Parish"));
    assert!(la_html.contains("East Jefferson Parish"));
    assert!(la_html.contains("95 ppb"));
    assert!(la_html.contains("4.1 ppt"));
    assert!(la_html.contains("$75M/yr"));
    assert!(!la_html.contains("$0M/yr"), "Louisiana must never fabricate $0M/yr");
    assert!(nj_html.contains("New Jersey Water"));
    assert!(nj_html.contains("Newark"));
    assert!(nj_html.contains("Hackensack / Bergen (Veolia NJ)"));
    assert!(nj_html.contains("Raritan / Central NJ (NJAW)"));
    assert!(nj_html.contains("Passaic Valley (Paterson / Clifton)"));
    assert!(nj_html.contains("Trenton (Trenton Water Works)"));
    assert!(nj_html.contains("NJDEP MCL (2x stricter than EPA 10 ppb)"));
    assert!(nj_html.contains("9.9 ppt"));
    assert!(nj_html.contains("99 ppm"));
    assert!(!nj_html.contains("$0M/yr"), "New Jersey must never fabricate $0M/yr");
    assert!(ct_html.contains("Connecticut Water"));
    assert!(ct_html.contains("Hartford (MDC)"));
    assert!(ct_html.contains("New Haven (Regional Water Authority)"));
    assert!(ct_html.contains("Bridgeport / E. Fairfield (Aquarion)"));
    assert!(ct_html.contains("Stamford (Aquarion)"));
    assert!(ct_html.contains("Northern CT (CT Water Co.)"));
    assert!(ct_html.contains("7.7 ppt"));
    assert!(!ct_html.contains("$0M/yr"), "Connecticut must never fabricate $0M/yr");
    assert!(wy_html.contains("Wyoming Water"));
    assert!(wy_html.contains("Cheyenne"));
    assert!(wy_html.contains("Riverton"));
    assert!(wy_html.contains("37 ppt"));
    assert!(wy_html.contains("EPA Region 8"));
    assert!(!wy_html.contains("$0M/yr"), "Wyoming must never fabricate $0M/yr");
    assert!(ri_html.contains("Rhode Island Water"));
    assert!(ri_html.contains("Providence (Providence Water)"));
    assert!(ri_html.contains("Kent County (Warwick / Coventry)"));
    assert!(ri_html.contains("6.3 ppt"));
    assert!(ri_html.contains("7.6 ppb"));
    assert!(!ri_html.contains("$0M/yr"), "Rhode Island must never fabricate $0M/yr");
    assert!(in_html.contains("Indiana Water"));
    assert!(in_html.contains("Indianapolis (Citizens Water)"));
    assert!(in_html.contains("South Bend"));
    assert!(in_html.contains("8.3 ppt"));
    assert!(!in_html.contains("$0M/yr"), "Indiana must never fabricate $0M/yr");
    assert!(nh_html.contains("New Hampshire Water"));
    assert!(nh_html.contains("Manchester"));
    assert!(nh_html.contains("Portsmouth"));
    assert!(nh_html.contains("NHDES MCL (2x stricter than EPA 10 ppb)"));
    assert!(nh_html.contains("5.4 ppt"));
    assert!(!nh_html.contains("$0M/yr"), "New Hampshire must never fabricate $0M/yr");
    assert!(wi_html.contains("Wisconsin Water"));
    assert!(wi_html.contains("Milwaukee"));
    assert!(wi_html.contains("Eau Claire"));
    assert!(wi_html.contains("La Crosse"));
    assert!(wi_html.contains("11 ppt"));
    assert!(wi_html.contains("5.3 ppb"));
    assert!(!wi_html.contains("$0M/yr"), "Wisconsin must never fabricate $0M/yr");
    assert!(oh_html.contains("Ohio Water"));
    assert!(oh_html.contains("Columbus"));
    assert!(oh_html.contains("Cleveland"));
    assert!(oh_html.contains("Cincinnati"));
    assert!(oh_html.contains("Akron"));
    assert!(oh_html.contains("7.3 ppt"));
    assert!(oh_html.contains("6.1 ppt"));
    assert!(!oh_html.contains("$0M/yr"), "Ohio must never fabricate $0M/yr");
    assert!(pa_html.contains("Pennsylvania Water"));
    assert!(pa_html.contains("Philadelphia"));
    assert!(pa_html.contains("SE PA Suburbs (Aqua PA Main)"));
    assert!(pa_html.contains("Pittsburgh (PWSA)"));
    assert!(pa_html.contains("12.6 ppt"));
    assert!(pa_html.contains("12 ppt"));
    assert!(!pa_html.contains("$0M/yr"), "Pennsylvania must never fabricate $0M/yr");
    assert!(fl_html.contains("Florida Water"));
    assert!(fl_html.contains("Miami-Dade (MDWASA)"));
    assert!(fl_html.contains("Jacksonville (JEA Major Grid)"));
    assert!(fl_html.contains("Palm Beach County"));
    assert!(fl_html.contains("33 ppt"));
    assert!(fl_html.contains("20 ppt"));
    assert!(!fl_html.contains("$0M/yr"), "Florida must never fabricate $0M/yr");
    assert!(nm_html.contains("New Mexico Water"));
    assert!(nm_html.contains("Albuquerque"));
    assert!(nm_html.contains("Roswell"));
    assert!(nm_html.contains("Alamogordo"));
    assert!(nm_html.contains("7.4 ppt"));
    assert!(!nm_html.contains("$0M/yr"), "New Mexico must never fabricate $0M/yr");
    assert!(ny_html.contains("New York Water"));
    assert!(ny_html.contains("New York City"));
    assert!(ny_html.contains("Suffolk County (Long Island)"));
    assert!(ny_html.contains("Rockland County (Veolia NY)"));
    assert!(ny_html.contains("10 ppb"));
    assert!(ny_html.contains("17.4 ppt"));
    assert!(ny_html.contains("14 ppt"));
    assert!(!ny_html.contains("$0M/yr"), "New York must never fabricate $0M/yr");
    assert!(ia_html.contains("Iowa Water"));
    assert!(ia_html.contains("Des Moines"));
    assert!(ia_html.contains("Sioux City"));
    assert!(ia_html.contains("Waterloo"));
    assert!(ia_html.contains("35 ppt"));
    assert!(ia_html.contains("13 ppt"));
    assert!(!ia_html.contains("$0M/yr"), "Iowa must never fabricate $0M/yr");
    assert!(co_html.contains("Colorado Water"));
    assert!(co_html.contains("Denver"));
    assert!(co_html.contains("Colorado Springs"));
    assert!(co_html.contains("Thornton"));
    assert!(co_html.contains("5.7 ppb"));
    assert!(co_html.contains("7.1 ppt"));
    assert!(!co_html.contains("$0M/yr"), "Colorado must never fabricate $0M/yr");
    assert!(id_html.contains("Idaho Water"));
    assert!(id_html.contains("Boise (Veolia Water Idaho)"));
    assert!(id_html.contains("Meridian"));
    assert!(id_html.contains("4.9 ppt"));
    assert!(!id_html.contains("$0M/yr"), "Idaho must never fabricate $0M/yr");
    assert!(va_html.contains("Virginia Water"));
    assert!(va_html.contains("Richmond"));
    assert!(va_html.contains("Fairfax County / Northern VA (Fairfax Water)"));
    assert!(va_html.contains("Roanoke (Western VA Water Authority)"));
    assert!(va_html.contains("8.9 ppt"));
    assert!(va_html.contains("7.4 ppt"));
    assert!(!va_html.contains("$0M/yr"), "Virginia must never fabricate $0M/yr");
    assert!(sc_html.contains("South Carolina Water"));
    assert!(sc_html.contains("Columbia"));
    assert!(sc_html.contains("Myrtle Beach / Grand Strand (GSWSA)"));
    assert!(sc_html.contains("Charleston"));
    assert!(sc_html.contains("11.5 ppt"));
    assert!(sc_html.contains("8.6 ppt"));
    assert!(!sc_html.contains("$0M/yr"), "South Carolina must never fabricate $0M/yr");
    assert!(or_html.contains("Oregon Water"));
    assert!(or_html.contains("Portland"));
    assert!(or_html.contains("Tualatin Valley (Beaverton / Aloha)"));
    assert!(or_html.contains("Bend"));
    assert!(or_html.contains("5.3 ppb"));
    assert!(or_html.contains("7.9 ppt"));
    assert!(!or_html.contains("$0M/yr"), "Oregon must never fabricate $0M/yr");
    assert!(wa_html.contains("Washington Water"));
    assert!(wa_html.contains("Seattle"));
    assert!(wa_html.contains("Vancouver, WA"));
    assert!(wa_html.contains("Spokane"));
    assert!(wa_html.contains("18.6 ppt"));
    assert!(wa_html.contains("11.5 ppt"));
    assert!(!wa_html.contains("$0M/yr"), "Washington must never fabricate $0M/yr");
    assert!(ma_html.contains("Massachusetts Water"));
    assert!(ma_html.contains("Boston (BWSC / MWRA)"));
    assert!(ma_html.contains("Cambridge"));
    assert!(ma_html.contains("Springfield"));
    assert!(ma_html.contains("5.8 ppb"));
    assert!(ma_html.contains("8 ppb"));
    assert!(!ma_html.contains("$0M/yr"), "Massachusetts must never fabricate $0M/yr");
    assert!(ca_html.contains("California Water"));
    assert!(ca_html.contains("Los Angeles (LADWP)"));
    assert!(ca_html.contains("Sacramento"));
    assert!(ca_html.contains("Fresno"));
    assert!(ca_html.contains("41.4 ppt"));
    assert!(ca_html.contains("30 ppt"));
    assert!(!ca_html.contains("$0M/yr"), "California must never fabricate $0M/yr");
    assert!(de_html.contains("Delaware Water"));
    assert!(de_html.contains("Wilmington"));
    assert!(de_html.contains("Artesian Water (New Castle County)"));
    assert!(de_html.contains("Veolia Water Delaware (New Castle County)"));
    assert!(de_html.contains("25.3 ppt"));
    assert!(de_html.contains("24.4 ppt"));
    assert!(de_html.contains("11.6 ppt"));
    assert!(!de_html.contains("$0M/yr"), "Delaware must never fabricate $0M/yr");
    assert!(al_html.contains("Alabama Water"));
    assert!(al_html.contains("Birmingham (Central Alabama Water)"));
    assert!(al_html.contains("Florence (Tennessee River)"));
    assert!(al_html.contains("Huntsville"));
    assert!(al_html.contains("17 ppt"));
    assert!(al_html.contains("9.7 ppt"));
    assert!(!al_html.contains("$0M/yr"), "Alabama must never fabricate $0M/yr");
    assert!(mo_html.contains("Missouri Water"));
    assert!(mo_html.contains("Kansas City (KC Water)"));
    assert!(mo_html.contains("St. Louis &amp; St. Charles Counties (Missouri American Water)"));
    assert!(mo_html.contains("Springfield, MO"));
    assert!(mo_html.contains("5.1 ppb"));
    assert!(mo_html.contains("4.3 ppt"));
    assert!(!mo_html.contains("$0M/yr"), "Missouri must never fabricate $0M/yr");
    assert!(me_html.contains("Maine Water"));
    assert!(me_html.contains("Portland, ME"));
    assert!(me_html.contains("Bangor"));
    assert!(me_html.contains("Sanford"));
    assert!(me_html.contains("7.45 ppb"));
    assert!(me_html.contains("7.1 ppt"));
    assert!(!me_html.contains("$0M/yr"), "Maine must never fabricate $0M/yr");
    assert!(nc_html.contains("North Carolina Water"));
    assert!(nc_html.contains("Charlotte (Charlotte Water)"));
    assert!(nc_html.contains("Greensboro"));
    assert!(nc_html.contains("Fayetteville (PWC — Cape Fear River)"));
    assert!(nc_html.contains("35.6 ppt"));
    assert!(nc_html.contains("21.8 ppt"));
    assert!(!nc_html.contains("$0M/yr"), "North Carolina must never fabricate $0M/yr");
    assert!(ga_html.contains("Georgia Water"));
    assert!(ga_html.contains("Atlanta"));
    assert!(ga_html.contains("Augusta (Richmond County)"));
    assert!(ga_html.contains("Columbus, GA"));
    assert!(ga_html.contains("51.2 ppt"));
    assert!(ga_html.contains("33.9 ppt"));
    assert!(!ga_html.contains("$0M/yr"), "Georgia must never fabricate $0M/yr");
    assert!(ms_html.contains("Mississippi Water"));
    assert!(ms_html.contains("Jackson (JXN Water)"));
    assert!(ms_html.contains("Hattiesburg"));
    assert!(ms_html.contains("Oxford"));
    assert!(ms_html.contains("10.4 ppb"));
    assert!(ms_html.contains("72.2 ppt"));
    assert!(!ms_html.contains("$0M/yr"), "Mississippi must never fabricate $0M/yr");
    assert!(mt_html.contains("Montana Water"));
    assert!(mt_html.contains("Billings"));
    assert!(mt_html.contains("Great Falls"));
    assert!(mt_html.contains("Kalispell"));
    assert!(mt_html.contains("12 ppb"));
    assert!(mt_html.contains("6.6 ppt"));
    assert!(!mt_html.contains("$0M/yr"), "Montana must never fabricate $0M/yr");
    assert!(il_html.contains("Illinois Water"));
    assert!(il_html.contains("Chicago"));
    assert!(il_html.contains("Aurora, IL"));
    assert!(il_html.contains("Peoria (Illinois American Water)"));
    assert!(il_html.contains("25.7 ppb"));
    assert!(il_html.contains("11 ppb"));
    assert!(il_html.contains("6.4 ppb"));
    assert!(il_html.contains("6.5 ppt"));
    assert!(!il_html.contains("$0M/yr"), "Illinois must never fabricate $0M/yr");
    assert!(tx_html.contains("Texas Water"));
    assert!(tx_html.contains("Houston"));
    assert!(tx_html.contains("vio-alert"));
    assert!(tx_html.contains("Dallas"));
    assert!(tx_html.contains("Fort Worth"));
    assert!(tx_html.contains("25.8 ppt"));
    assert!(tx_html.contains("8.3 ppt"));
    assert!(!tx_html.contains("$0M/yr"), "Texas must never fabricate $0M/yr");
    assert!(ar_html.contains("Arkansas Water"));
    assert!(ar_html.contains("Little Rock (Central Arkansas Water)"));
    assert!(ar_html.contains("Fayetteville, AR"));
    assert!(ar_html.contains("Fort Smith"));
    assert!(ar_html.contains("Jonesboro"));
    assert!(!ar_html.contains("$0M/yr"), "Arkansas must never fabricate $0M/yr");
    assert!(ks_html.contains("Kansas Water"));
    assert!(ks_html.contains("Wichita"));
    assert!(ks_html.contains("Johnson County (WaterOne)"));
    assert!(ks_html.contains("Fort Riley (FRUSI WTP)"));
    assert!(ks_html.contains("7.5 ppb"));
    assert!(ks_html.contains("6.48 ppb"));
    assert!(ks_html.contains("21.1 ppt"));
    assert!(ks_html.contains("20.1 ppt"));
    assert!(!ks_html.contains("$0M/yr"), "Kansas must never fabricate $0M/yr");
    assert!(md_html.contains("Maryland Water"));
    assert!(md_html.contains("Baltimore"));
    assert!(md_html.contains("vio-alert"));
    assert!(md_html.contains("Suburban DC (WSSC Water)"));
    assert!(md_html.contains("Howard County (Columbia / Ellicott City)"));
    assert!(md_html.contains("2.74 ppb"));
    assert!(!md_html.contains("$0M/yr"), "Maryland must never fabricate $0M/yr");
    assert!(tn_html.contains("Tennessee Water"));
    assert!(tn_html.contains("Nashville"));
    assert!(tn_html.contains("Memphis"));
    assert!(tn_html.contains("Jackson, TN"));
    assert!(tn_html.contains("20 ppt"));
    assert!(tn_html.contains("16.3 ppt"));
    assert!(tn_html.contains("4.73 ppb"));
    assert!(!tn_html.contains("$0M/yr"), "Tennessee must never fabricate $0M/yr");
    assert!(ok_html.contains("Oklahoma Water"));
    assert!(ok_html.contains("Oklahoma City"));
    assert!(ok_html.contains("Tulsa"));
    assert!(ok_html.contains("Broken Arrow"));
    assert!(ok_html.contains("Stillwater"));
    assert!(ok_html.contains("51.3 ppt"));
    assert!(ok_html.contains("15.2 ppt"));
    assert!(ok_html.contains("8.6 ppt"));
    assert!(!ok_html.contains("$0M/yr"), "Oklahoma must never fabricate $0M/yr");
    assert!(nv_html.contains("Nevada Water"));
    assert!(nv_html.contains("Las Vegas (LVVWD)"));
    assert!(nv_html.contains("Reno / Sparks (TMWA)"));
    assert!(nv_html.contains("Elko"));
    assert!(nv_html.contains("46 ppt"));
    assert!(nv_html.contains("29 ppt"));
    assert!(nv_html.contains("20 ppt"));
    assert!(nv_html.contains("15 ppt"));
    assert!(!nv_html.contains("$0M/yr"), "Nevada must never fabricate $0M/yr");
    assert!(vt_html.contains("Vermont Water"));
    assert!(vt_html.contains("Burlington"));
    assert!(vt_html.contains("Rutland"));
    assert!(vt_html.contains("Bennington"));
    assert!(vt_html.contains("Sum of 5 PFAS (VT State MCL)"));
    assert!(vt_html.contains("1.4 ppb"));
    assert!(!vt_html.contains("$0M/yr"), "Vermont must never fabricate $0M/yr");
    assert!(ky_html.contains("Kentucky Water"));
    assert!(ky_html.contains("Louisville (Louisville Water Co.)"));
    assert!(ky_html.contains("Lexington (Kentucky American Water)"));
    assert!(ky_html.contains("Elizabethtown (Hardin County WD #2)"));
    assert!(ky_html.contains("Georgetown, KY"));
    assert!(ky_html.contains("7.5 ppt"));
    assert!(ky_html.contains("12 ppt"));
    assert!(ky_html.contains("9.3 ppt"));
    assert!(ky_html.contains("6 ppb"));
    assert!(!ky_html.contains("$0M/yr"), "Kentucky must never fabricate $0M/yr");
    assert!(nd_html.contains("North Dakota Water"));
    assert!(nd_html.contains("Fargo"));
    assert!(nd_html.contains("Bismarck"));
    assert!(nd_html.contains("Grand Forks"));
    assert!(nd_html.contains("Minot"));
    assert!(nd_html.contains("13.5 ppb"));
    assert!(nd_html.contains("8.91 ppb"));
    assert!(!nd_html.contains("$0M/yr"), "North Dakota must never fabricate $0M/yr");
    assert!(ut_html.contains("Utah Water"));
    assert!(ut_html.contains("Salt Lake City"));
    assert!(ut_html.contains("West Valley City (Granger-Hunter ID)"));
    assert!(ut_html.contains("St. George"));
    assert!(ut_html.contains("18.2 ppt"));
    assert!(ut_html.contains("7.1 ppt"));
    assert!(!ut_html.contains("$0M/yr"), "Utah must never fabricate $0M/yr");
    assert!(ne_html.contains("Nebraska Water"));
    assert!(ne_html.contains("Omaha (M.U.D.)"));
    assert!(ne_html.contains("Grand Island"));
    assert!(ne_html.contains("North Platte"));
    assert!(ne_html.contains("Hastings, NE"));
    assert!(ne_html.contains("12.3 ppb"));
    assert!(ne_html.contains("24.6 ppt"));
    assert!(ne_html.contains("17 ppt"));
    assert!(!ne_html.contains("$0M/yr"), "Nebraska must never fabricate $0M/yr");
    assert!(sd_html.contains("South Dakota Water"));
    assert!(sd_html.contains("Sioux Falls"));
    assert!(sd_html.contains("Rapid City"));
    assert!(sd_html.contains("Aberdeen, SD"));
    assert!(sd_html.contains("Brookings"));
    assert!(sd_html.contains("Rapid Valley (Ellsworth Corridor)"));
    assert!(sd_html.contains("8 ppb"));
    assert!(sd_html.contains("5.7 ppt"));
    assert!(!sd_html.contains("$0M/yr"), "South Dakota must never fabricate $0M/yr");
    assert!(ak_html.contains("Alaska Water"));
    assert!(ak_html.contains("Anchorage (AWWU)"));
    assert!(ak_html.contains("Utqiagvik / Barrow (BUECI)"));
    assert!(ak_html.contains("46.3 ppt"));
    assert!(ak_html.contains("11.2 ppt"));
    assert!(ak_html.contains("vio-alert"));
    assert!(!ak_html.contains("$0M/yr"), "Alaska must never fabricate $0M/yr");
    assert!(hi_html.contains("Hawaii Water"));
    assert!(hi_html.contains("Honolulu–Windward–Pearl Harbor (BWS)"));
    assert!(hi_html.contains("Wailuku / Central Maui"));
    assert!(hi_html.contains("3 ppt"));
    assert!(!hi_html.contains("$0M/yr"), "Hawaii must never fabricate $0M/yr");
    assert!(dc_html.contains("District of Columbia Water"));
    assert!(dc_html.contains("Washington, D.C. (DC Water)"));
    assert!(dc_html.contains("Washington Navy Yard (NSF)"));
    assert!(dc_html.contains("85 ppb"));
    assert!(dc_html.contains("vio-alert"));
    assert!(!dc_html.contains("$0M/yr"), "District of Columbia must never fabricate $0M/yr");
    assert!(pr_html.contains("Puerto Rico Water"));
    assert!(pr_html.contains("San Juan Metro (PRASA Metropolitano)"));
    assert!(pr_html.contains("Ponce (PRASA Ponce Urbano)"));
    assert!(pr_html.contains("Caguas Norte (PRASA)"));
    assert!(pr_html.contains("25.6 ppt"));
    assert!(pr_html.contains("7 ppb"));
    assert!(pr_html.contains("vio-alert"));
    assert!(!pr_html.contains("$0M/yr"), "Puerto Rico must never fabricate $0M/yr");
    assert!(trb_html.contains("Tribal Nations (Indian Country) Water"));
    assert!(trb_html.contains("Navajo Nation — Window Rock / Fort Defiance (NTUA)"));
    assert!(trb_html.contains("Hopi Tribe — Polacca (AZ)"));
    assert!(trb_html.contains("Pala Band of Mission Indians — Pala North (CA)"));
    assert!(trb_html.contains("Warm Springs Reservation — Warm Springs WTP (OR)"));
    assert!(trb_html.contains("Standing Rock Sioux Tribe — Standing Rock RWS (ND/SD)"));
    assert!(trb_html.contains("18 ppb"));
    assert!(trb_html.contains("12.5 ppm"));
    assert!(trb_html.contains("14 ppb"));
    assert!(trb_html.contains("9.3 ppt"));
    assert!(trb_html.contains("vio-alert"));
    assert!(!trb_html.contains("$0M/yr"), "Tribal Nations must never fabricate $0M/yr");
    assert!(wv_html.contains("Parkersburg Utility Board"));
    assert!(la_html.contains("Citywide Lead Service Line Replacement"));
    assert!(nj_html.contains("Newark — Full Lead Service Line Replacement"));
    assert!(dc_html.contains("Lead Free DC Program"));
    assert!(trb_html.contains("Navajo-Gallup Water Supply Project"));
    assert!(trb_html.contains("Hopi Arsenic Mitigation Project"));
    assert!(!ut_html.contains("Not Yet Cataloged"), "FY26 EPA SRF stacks should replace all funding placeholders");
    assert!(ut_html.contains("60.1%"), "Utah EPA ATTAINS impaired_waters should render");

    // CLI `verify` passes across root + 51 child jurisdictions + 1 Tribal Federal Overlay (52 children)
    let bin = env!("CARGO_BIN_EXE_american-water");
    let out = Command::new(bin).arg("verify").output().unwrap();
    assert!(
        out.status.success(),
        "american-water verify failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn workspace_cross_check_catches_triage_scorecard_drift() {
    let mut ws = NationalWorkspace::load(repo_root()).unwrap();
    assert_eq!(ws.children.len(), 52, "expected 51 core child jurisdictions + 1 Tribal overlay");
    assert_eq!(ws.validate(), Vec::<String>::new());

    // Foundation degassing guarantees:
    // 1. All 52 core jurisdictions measure impaired_waters from EPA ATTAINS / state IR.
    // 2. All 53 jurisdictions carry >=4 structured funding streams with zero uncataloged placeholders.
    // 3. All 53 jurisdictions carry verified real-world [[project]] capital cost anchors.
    // 4. Structured EPA SDWIS health-violation parity across all 277 utilities (>=63 cities),
    //    100% UCMR 5 PFAS coverage (277/277 utilities), and <=3 unreported SDWIS LCR lead utilities (PR only).
    let mut jurisdictions_with_projects = 0usize;
    let mut cities_with_violations = 0usize;
    let mut total_cities = 0usize;
    let mut cities_with_pfas = 0usize;
    let mut cities_missing_lead = 0usize;
    for pack in std::iter::once(&ws.primary).chain(ws.children.iter()) {
        if !pack.profile.kind.is_overlay() {
            let imp = pack.card.metric.iter().find(|m| m.id == "impaired_waters").unwrap();
            assert!(
                imp.state.value.is_some(),
                "{}: impaired_waters must be measured from EPA ATTAINS / state IR",
                pack.profile.id
            );
        }
        if let Some(ex) = &pack.extra {
            total_cities += ex.cities.len();
            cities_with_violations += ex.cities.iter().filter(|c| !c.violation.is_empty()).count();
            cities_with_pfas += ex
                .cities
                .iter()
                .filter(|c| {
                    c.reading
                        .iter()
                        .any(|r| matches!(r.standard.as_str(), "pfoa" | "pfos" | "pfhxs" | "pfna"))
                })
                .count();
            cities_missing_lead += ex
                .cities
                .iter()
                .filter(|c| {
                    !c.reading
                        .iter()
                        .any(|r| r.standard == "lead" && r.value.is_some())
                })
                .count();
            if let Some(gov) = &ex.governance {
                assert!(
                    gov.funding_stream.len() >= 4,
                    "{}: expected >=4 funding streams (FY26 EPA SRF stack + local rates), got {}",
                    pack.profile.id,
                    gov.funding_stream.len()
                );
                assert!(
                    !gov.funding_stream.iter().any(|s| {
                        s.name.contains("Not Yet Cataloged") || s.name.contains("Uncataloged Split")
                    }),
                    "{}: funding_stream still contains an uncataloged placeholder",
                    pack.profile.id
                );
            }
            if let Some(fixes) = &ex.fixes {
                assert!(
                    !fixes.project.is_empty(),
                    "{}: expected at least one verified [[project]] capital cost anchor",
                    pack.profile.id
                );
                jurisdictions_with_projects += 1;
            }
        }
    }
    assert_eq!(
        jurisdictions_with_projects, 53,
        "expected all 53 jurisdictions to have verified [[project]] anchors"
    );
    assert!(
        cities_with_violations >= 63,
        "expected >=63 utilities with structured SDWIS [[violation]] records, got {cities_with_violations}"
    );
    assert_eq!(
        cities_with_pfas, total_cities,
        "expected 100% UCMR 5 PFAS coverage across all {total_cities} utilities, got {cities_with_pfas}"
    );
    assert!(
        cities_missing_lead <= 3,
        "expected <=3 utilities missing measured SDWIS LCR lead (Puerto Rico only), got {cities_missing_lead}"
    );

    // Spot-check newly enriched EPA SDWIS non-lead/PFAS measured exceedances & violations
    let la = ws.children.iter().find(|c| c.profile.id == "louisiana").unwrap();
    let shreveport = la.extra.as_ref().unwrap().cities.iter().find(|c| c.id == "shreveport").unwrap();
    let shreveport_tthm = shreveport.reading.iter().find(|r| r.standard == "tthm").unwrap();
    assert_eq!(shreveport_tthm.value, Some(157.0));
    assert!(!shreveport.violation.is_empty());

    let oh = ws.children.iter().find(|c| c.profile.id == "ohio").unwrap();
    let akron = oh.extra.as_ref().unwrap().cities.iter().find(|c| c.id == "akron").unwrap();
    assert_eq!(akron.reading.iter().find(|r| r.standard == "haa5").unwrap().value, Some(62.0));

    let ny = ws.children.iter().find(|c| c.profile.id == "new_york").unwrap();
    let veolia = ny.extra.as_ref().unwrap().cities.iter().find(|c| c.id == "veolia_ny").unwrap();
    assert_eq!(veolia.reading.iter().find(|r| r.standard == "pfos").unwrap().value, Some(15.5));
    assert!(!veolia.violation.is_empty());

    let md = ws.children.iter().find(|c| c.profile.id == "maryland").unwrap();
    let baltimore = md.extra.as_ref().unwrap().cities.iter().find(|c| c.id == "baltimore").unwrap();
    assert_eq!(baltimore.reading.iter().find(|r| r.standard == "tthm").unwrap().value, Some(83.0));

    let ms = ws.children.iter().find(|c| c.profile.id == "mississippi").unwrap();
    let jackson = ms.extra.as_ref().unwrap().cities.iter().find(|c| c.id == "jackson").unwrap();
    assert_eq!(jackson.reading.iter().find(|r| r.standard == "tthm").unwrap().value, Some(92.0));
    assert_eq!(jackson.reading.iter().find(|r| r.standard == "haa5").unwrap().value, Some(69.0));

    let ne = ws.children.iter().find(|c| c.profile.id == "nebraska").unwrap();
    let hastings = ne.extra.as_ref().unwrap().cities.iter().find(|c| c.id == "hastings_ne").unwrap();
    assert_eq!(hastings.reading.iter().find(|r| r.standard == "nitrate").unwrap().value, Some(11.0));

    let index_html = std::fs::read_to_string(repo_root().join("site").join("index.html")).unwrap();
    assert!(
        index_html.contains("public-data-blind-spots"),
        "expected Public Data Blind Spots section in site/index.html"
    );
    assert!(
        index_html.contains("capital projects ($"),
        "expected verified capital projects summary in site/index.html"
    );
    assert!(
        index_html.contains("national-regional-snapshot"),
        "expected National Regionalization Snapshot (L3.5) section in site/index.html"
    );
    assert!(
        index_html.contains("72 regional hubs"),
        "expected live 72 regional hubs count in site/index.html"
    );

    // Verify ALL 52 child jurisdictions (+ flagship Minnesota = 53/53 nationwide) have validated L3.5 regional.toml packs
    assert_eq!(ws.children.len(), 52, "expected 52 child jurisdictions (49 states + DC + PR + Tribal Nations)");
    for child in &ws.children {
        let st = child.profile.id.as_str();
        let reg = child
            .extra
            .as_ref()
            .and_then(|ex| ex.regional.as_ref())
            .unwrap_or_else(|| panic!("{st}: expected L3.5 data/regional.toml"));
        assert!(!reg.hub.is_empty(), "{st}: regional.toml needs >=1 hub");
        assert!(!reg.case_study.is_empty(), "{st}: regional.toml needs >=1 case_study");
        let reg_md = repo_root().join("states").join(st).join("docs").join("REGIONAL.md");
        assert!(reg_md.exists(), "{st}: expected synced states/{st}/docs/REGIONAL.md");
        let reg_md_txt = std::fs::read_to_string(&reg_md).unwrap();
        assert!(
            !reg_md_txt.contains(") ($"),
            "{st}: states/{st}/docs/REGIONAL.md has duplicate dollar parenthetical"
        );
        let html = std::fs::read_to_string(repo_root().join("site").join(st).join("index.html"))
            .unwrap();
        assert!(
            html.contains("Regionalization vs. Standalone Plants (L3.5)"),
            "{st}: site/{st}/index.html missing state-aware L3.5 regionalization section"
        );
        assert!(
            !html.contains("East Metro Regionalization"),
            "{st}: site/{st}/index.html leaked Minnesota East Metro heading"
        );
    }

    // Verify Priority #1 West Virginia has graduated to L4 with 2 verified CortenForge models & 10-yr Blueprint
    let wv = ws.children.iter().find(|c| c.profile.id == "west_virginia").unwrap();
    assert_eq!(
        wv.pyramid_tier(),
        american_water::profile::PyramidTier::L4Blueprint,
        "West Virginia should graduate to L4"
    );
    let wv_ex = wv.extra.as_ref().unwrap();
    assert_eq!(wv_ex.state_models.len(), 2, "expected 2 CortenForge models for West Virginia");
    assert!(wv_ex.blueprint.is_some(), "expected data/blueprint.toml for West Virginia");
    assert!(
        repo_root().join("states/west_virginia/docs/BLUEPRINT.md").exists(),
        "expected synced states/west_virginia/docs/BLUEPRINT.md"
    );
    let wv_html = std::fs::read_to_string(repo_root().join("site/west_virginia/index.html")).unwrap();
    assert!(wv_html.contains("data-state-model=\"wv_kanawha\""), "WV site missing wv_kanawha model card");
    assert!(wv_html.contains("data-state-model=\"wv_ohio_pfas\""), "WV site missing wv_ohio_pfas model card");
    assert!(wv_html.contains("data-view=\"blueprint\""), "WV site missing L4 Blueprint view");
    assert!(!wv_html.contains("McCarrons Triad Fit"), "WV site leaked Minnesota McCarrons KPI");

    // Verify Priority #2 Louisiana has graduated to L4 with 2 verified CortenForge models & 10-yr Blueprint
    let la = ws.children.iter().find(|c| c.profile.id == "louisiana").unwrap();
    assert_eq!(
        la.pyramid_tier(),
        american_water::profile::PyramidTier::L4Blueprint,
        "Louisiana should graduate to L4"
    );
    let la_ex = la.extra.as_ref().unwrap();
    assert_eq!(la_ex.state_models.len(), 2, "expected 2 CortenForge models for Louisiana");
    assert!(la_ex.blueprint.is_some(), "expected data/blueprint.toml for Louisiana");
    assert!(
        repo_root().join("states/louisiana/docs/BLUEPRINT.md").exists(),
        "expected synced states/louisiana/docs/BLUEPRINT.md"
    );
    let la_html = std::fs::read_to_string(repo_root().join("site/louisiana/index.html")).unwrap();
    assert!(la_html.contains("data-state-model=\"la_new_orleans\""), "LA site missing la_new_orleans model card");
    assert!(la_html.contains("data-state-model=\"la_parish_dbp\""), "LA site missing la_parish_dbp model card");
    assert!(la_html.contains("data-view=\"blueprint\""), "LA site missing L4 Blueprint view");
    assert!(!la_html.contains("McCarrons Triad Fit"), "LA site leaked Minnesota McCarrons KPI");

    // Verify Priority #3 New Jersey has graduated to L4 with 2 verified CortenForge models & 10-yr Blueprint
    let nj = ws.children.iter().find(|c| c.profile.id == "new_jersey").unwrap();
    assert_eq!(
        nj.pyramid_tier(),
        american_water::profile::PyramidTier::L4Blueprint,
        "New Jersey should graduate to L4"
    );
    let nj_ex = nj.extra.as_ref().unwrap();
    assert_eq!(nj_ex.state_models.len(), 2, "expected 2 CortenForge models for New Jersey");
    assert!(nj_ex.blueprint.is_some(), "expected data/blueprint.toml for New Jersey");
    assert!(
        repo_root().join("states/new_jersey/docs/BLUEPRINT.md").exists(),
        "expected synced states/new_jersey/docs/BLUEPRINT.md"
    );
    let nj_html = std::fs::read_to_string(repo_root().join("site/new_jersey/index.html")).unwrap();
    assert!(nj_html.contains("data-state-model=\"nj_trenton_mercer\""), "NJ site missing nj_trenton_mercer model card");
    assert!(nj_html.contains("data-state-model=\"nj_passaic_pfas\""), "NJ site missing nj_passaic_pfas model card");
    assert!(nj_html.contains("data-view=\"blueprint\""), "NJ site missing L4 Blueprint view");
    assert!(!nj_html.contains("McCarrons Triad Fit"), "NJ site leaked Minnesota McCarrons KPI");

    // Verify Priority #4 Connecticut has graduated to L4 with 2 verified CortenForge models & 10-yr Blueprint
    let ct = ws.children.iter().find(|c| c.profile.id == "connecticut").unwrap();
    assert_eq!(
        ct.pyramid_tier(),
        american_water::profile::PyramidTier::L4Blueprint,
        "Connecticut should graduate to L4"
    );
    let ct_ex = ct.extra.as_ref().unwrap();
    assert_eq!(ct_ex.state_models.len(), 2, "expected 2 CortenForge models for Connecticut");
    assert!(ct_ex.blueprint.is_some(), "expected data/blueprint.toml for Connecticut");
    assert!(
        repo_root().join("states/connecticut/docs/BLUEPRINT.md").exists(),
        "expected synced states/connecticut/docs/BLUEPRINT.md"
    );
    let ct_html = std::fs::read_to_string(repo_root().join("site/connecticut/index.html")).unwrap();
    assert!(ct_html.contains("data-state-model=\"ct_fairfield_swrp\""), "CT site missing ct_fairfield_swrp model card");
    assert!(ct_html.contains("data-state-model=\"ct_north_central_wucc\""), "CT site missing ct_north_central_wucc model card");
    assert!(ct_html.contains("data-view=\"blueprint\""), "CT site missing L4 Blueprint view");
    assert!(!ct_html.contains("McCarrons Triad Fit"), "CT site leaked Minnesota McCarrons KPI");

    // Verify Priority #5 Alaska has graduated to L4 with 2 verified CortenForge models & 10-yr Blueprint
    let ak = ws.children.iter().find(|c| c.profile.id == "alaska").unwrap();
    assert_eq!(
        ak.pyramid_tier(),
        american_water::profile::PyramidTier::L4Blueprint,
        "Alaska should graduate to L4"
    );
    let ak_ex = ak.extra.as_ref().unwrap();
    assert_eq!(ak_ex.state_models.len(), 2, "expected 2 CortenForge models for Alaska");
    assert!(ak_ex.blueprint.is_some(), "expected data/blueprint.toml for Alaska");
    assert!(
        repo_root().join("states/alaska/docs/BLUEPRINT.md").exists(),
        "expected synced states/alaska/docs/BLUEPRINT.md"
    );
    let ak_html = std::fs::read_to_string(repo_root().join("site/alaska/index.html")).unwrap();
    assert!(ak_html.contains("data-state-model=\"ak_fairbanks_pfas\""), "AK site missing ak_fairbanks_pfas model card");
    assert!(ak_html.contains("data-state-model=\"ak_anchorage_arctic\""), "AK site missing ak_anchorage_arctic model card");
    assert!(ak_html.contains("data-view=\"blueprint\""), "AK site missing L4 Blueprint view");
    assert!(!ak_html.contains("McCarrons Triad Fit"), "AK site leaked Minnesota McCarrons KPI");

    // Verify Priority #6 Wyoming has graduated to L4 with 2 verified CortenForge models & 10-yr Blueprint
    let wy = ws.children.iter().find(|c| c.profile.id == "wyoming").unwrap();
    assert_eq!(
        wy.pyramid_tier(),
        american_water::profile::PyramidTier::L4Blueprint,
        "Wyoming should graduate to L4"
    );
    let wy_ex = wy.extra.as_ref().unwrap();
    assert_eq!(wy_ex.state_models.len(), 2, "expected 2 CortenForge models for Wyoming");
    assert!(wy_ex.blueprint.is_some(), "expected data/blueprint.toml for Wyoming");
    assert!(
        repo_root().join("states/wyoming/docs/BLUEPRINT.md").exists(),
        "expected synced states/wyoming/docs/BLUEPRINT.md"
    );
    let wy_html = std::fs::read_to_string(repo_root().join("site/wyoming/index.html")).unwrap();
    assert!(wy_html.contains("data-state-model=\"wy_cheyenne_i80\""), "WY site missing wy_cheyenne_i80 model card");
    assert!(wy_html.contains("data-state-model=\"wy_central_basin_jpa\""), "WY site missing wy_central_basin_jpa model card");
    assert!(wy_html.contains("data-view=\"blueprint\""), "WY site missing L4 Blueprint view");
    assert!(!wy_html.contains("McCarrons Triad Fit"), "WY site leaked Minnesota McCarrons KPI");

    // Verify Priority #7 Rhode Island has graduated to L4 with 2 verified CortenForge models & 10-yr Blueprint
    let ri = ws.children.iter().find(|c| c.profile.id == "rhode_island").unwrap();
    assert_eq!(
        ri.pyramid_tier(),
        american_water::profile::PyramidTier::L4Blueprint,
        "Rhode Island should graduate to L4"
    );
    let ri_ex = ri.extra.as_ref().unwrap();
    assert_eq!(ri_ex.state_models.len(), 2, "expected 2 CortenForge models for Rhode Island");
    assert!(ri_ex.blueprint.is_some(), "expected data/blueprint.toml for Rhode Island");
    assert!(
        repo_root().join("states/rhode_island/docs/BLUEPRINT.md").exists(),
        "expected synced states/rhode_island/docs/BLUEPRINT.md"
    );
    let ri_html = std::fs::read_to_string(repo_root().join("site/rhode_island/index.html")).unwrap();
    assert!(ri_html.contains("data-state-model=\"ri_scituate_lslr\""), "RI site missing ri_scituate_lslr model card");
    assert!(ri_html.contains("data-state-model=\"ri_island_northern\""), "RI site missing ri_island_northern model card");
    assert!(ri_html.contains("data-view=\"blueprint\""), "RI site missing L4 Blueprint view");
    assert!(!ri_html.contains("McCarrons Triad Fit"), "RI site leaked Minnesota McCarrons KPI");

    // Verify Priority #8 Indiana has graduated to L4 with 2 verified CortenForge models & 10-yr Blueprint
    let ind = ws.children.iter().find(|c| c.profile.id == "indiana").unwrap();
    assert_eq!(
        ind.pyramid_tier(),
        american_water::profile::PyramidTier::L4Blueprint,
        "Indiana should graduate to L4"
    );
    let ind_ex = ind.extra.as_ref().unwrap();
    assert_eq!(ind_ex.state_models.len(), 2, "expected 2 CortenForge models for Indiana");
    assert!(ind_ex.blueprint.is_some(), "expected data/blueprint.toml for Indiana");
    assert!(
        repo_root().join("states/indiana/docs/BLUEPRINT.md").exists(),
        "expected synced states/indiana/docs/BLUEPRINT.md"
    );
    let ind_html = std::fs::read_to_string(repo_root().join("site/indiana/index.html")).unwrap();
    assert!(ind_html.contains("data-state-model=\"in_central_citizens\""), "IN site missing in_central_citizens model card");
    assert!(ind_html.contains("data-state-model=\"in_northern_great_lakes\""), "IN site missing in_northern_great_lakes model card");
    assert!(ind_html.contains("data-view=\"blueprint\""), "IN site missing L4 Blueprint view");
    assert!(!ind_html.contains("McCarrons Triad Fit"), "IN site leaked Minnesota McCarrons KPI");

    // Verify Priority #9 New Hampshire has graduated to L4 with 2 verified CortenForge models & 10-yr Blueprint
    let nh = ws.children.iter().find(|c| c.profile.id == "new_hampshire").unwrap();
    assert_eq!(
        nh.pyramid_tier(),
        american_water::profile::PyramidTier::L4Blueprint,
        "New Hampshire should graduate to L4"
    );
    let nh_ex = nh.extra.as_ref().unwrap();
    assert_eq!(nh_ex.state_models.len(), 2, "expected 2 CortenForge models for New Hampshire");
    assert!(nh_ex.blueprint.is_some(), "expected data/blueprint.toml for New Hampshire");
    assert!(
        repo_root().join("states/new_hampshire/docs/BLUEPRINT.md").exists(),
        "expected synced states/new_hampshire/docs/BLUEPRINT.md"
    );
    let nh_html = std::fs::read_to_string(repo_root().join("site/new_hampshire/index.html")).unwrap();
    assert!(nh_html.contains("data-state-model=\"nh_southern_snhrwp\""), "NH site missing nh_southern_snhrwp model card");
    assert!(nh_html.contains("data-state-model=\"nh_seacoast_pfas\""), "NH site missing nh_seacoast_pfas model card");
    assert!(nh_html.contains("data-view=\"blueprint\""), "NH site missing L4 Blueprint view");
    assert!(!nh_html.contains("McCarrons Triad Fit"), "NH site leaked Minnesota McCarrons KPI");

    // Verify Priority #10 Wisconsin has graduated to L4 with 2 verified CortenForge models & 10-yr Blueprint
    let wi = ws.children.iter().find(|c| c.profile.id == "wisconsin").unwrap();
    assert_eq!(
        wi.pyramid_tier(),
        american_water::profile::PyramidTier::L4Blueprint,
        "Wisconsin should graduate to L4"
    );
    let wi_ex = wi.extra.as_ref().unwrap();
    assert_eq!(wi_ex.state_models.len(), 2, "expected 2 CortenForge models for Wisconsin");
    assert!(wi_ex.blueprint.is_some(), "expected data/blueprint.toml for Wisconsin");
    assert!(
        repo_root().join("states/wisconsin/docs/BLUEPRINT.md").exists(),
        "expected synced states/wisconsin/docs/BLUEPRINT.md"
    );
    let wi_html = std::fs::read_to_string(repo_root().join("site/wisconsin/index.html")).unwrap();
    assert!(wi_html.contains("data-state-model=\"wi_milwaukee_great_lakes\""), "WI site missing wi_milwaukee_great_lakes model card");
    assert!(wi_html.contains("data-state-model=\"wi_inland_pfas_fox_valley\""), "WI site missing wi_inland_pfas_fox_valley model card");
    assert!(wi_html.contains("data-view=\"blueprint\""), "WI site missing L4 Blueprint view");
    assert!(!wi_html.contains("McCarrons Triad Fit"), "WI site leaked Minnesota McCarrons KPI");

    // Verify Priority #11 Ohio has graduated to L4 with 2 verified CortenForge models & 10-yr Blueprint
    let oh = ws.children.iter().find(|c| c.profile.id == "ohio").unwrap();
    assert_eq!(
        oh.pyramid_tier(),
        american_water::profile::PyramidTier::L4Blueprint,
        "Ohio should graduate to L4"
    );
    let oh_ex = oh.extra.as_ref().unwrap();
    assert_eq!(oh_ex.state_models.len(), 2, "expected 2 CortenForge models for Ohio");
    assert!(oh_ex.blueprint.is_some(), "expected data/blueprint.toml for Ohio");
    assert!(
        repo_root().join("states/ohio/docs/BLUEPRINT.md").exists(),
        "expected synced states/ohio/docs/BLUEPRINT.md"
    );
    let oh_html = std::fs::read_to_string(repo_root().join("site/ohio/index.html")).unwrap();
    assert!(oh_html.contains("data-state-model=\"oh_lake_erie_corridor\""), "OH site missing oh_lake_erie_corridor model card");
    assert!(oh_html.contains("data-state-model=\"oh_central_sw_corridors\""), "OH site missing oh_central_sw_corridors model card");
    assert!(oh_html.contains("data-view=\"blueprint\""), "OH site missing L4 Blueprint view");
    assert!(!oh_html.contains("McCarrons Triad Fit"), "OH site leaked Minnesota McCarrons KPI");

    // Verify Priority #12 Florida has graduated to L4 with 2 verified CortenForge models & 10-yr Blueprint
    let fl = ws.children.iter().find(|c| c.profile.id == "florida").unwrap();
    assert_eq!(
        fl.pyramid_tier(),
        american_water::profile::PyramidTier::L4Blueprint,
        "Florida should graduate to L4"
    );
    let fl_ex = fl.extra.as_ref().unwrap();
    assert_eq!(fl_ex.state_models.len(), 2, "expected 2 CortenForge models for Florida");
    assert!(fl_ex.blueprint.is_some(), "expected data/blueprint.toml for Florida");
    assert!(
        repo_root().join("states/florida/docs/BLUEPRINT.md").exists(),
        "expected synced states/florida/docs/BLUEPRINT.md"
    );
    let fl_html = std::fs::read_to_string(repo_root().join("site/florida/index.html")).unwrap();
    assert!(fl_html.contains("data-state-model=\"fl_atlantic_coastal_ro\""), "FL site missing fl_atlantic_coastal_ro model card");
    assert!(fl_html.contains("data-state-model=\"fl_tampa_central_cfwi\""), "FL site missing fl_tampa_central_cfwi model card");
    assert!(fl_html.contains("data-view=\"blueprint\""), "FL site missing L4 Blueprint view");
    assert!(!fl_html.contains("McCarrons Triad Fit"), "FL site leaked Minnesota McCarrons KPI");

    // Verify Priority #13 Pennsylvania has graduated to L4 with 2 verified CortenForge models & 10-yr Blueprint
    let pa = ws.children.iter().find(|c| c.profile.id == "pennsylvania").unwrap();
    assert_eq!(
        pa.pyramid_tier(),
        american_water::profile::PyramidTier::L4Blueprint,
        "Pennsylvania should graduate to L4"
    );
    let pa_ex = pa.extra.as_ref().unwrap();
    assert_eq!(pa_ex.state_models.len(), 2, "expected 2 CortenForge models for Pennsylvania");
    assert!(pa_ex.blueprint.is_some(), "expected data/blueprint.toml for Pennsylvania");
    assert!(
        repo_root().join("states/pennsylvania/docs/BLUEPRINT.md").exists(),
        "expected synced states/pennsylvania/docs/BLUEPRINT.md"
    );
    let pa_html = std::fs::read_to_string(repo_root().join("site/pennsylvania/index.html")).unwrap();
    assert!(pa_html.contains("data-state-model=\"pa_se_delaware_pfas\""), "PA site missing pa_se_delaware_pfas model card");
    assert!(pa_html.contains("data-state-model=\"pa_western_three_rivers\""), "PA site missing pa_western_three_rivers model card");
    assert!(pa_html.contains("data-view=\"blueprint\""), "PA site missing L4 Blueprint view");
    assert!(!pa_html.contains("McCarrons Triad Fit"), "PA site leaked Minnesota McCarrons KPI");

    // Verify Priority #14 New Mexico has graduated to L4 with 2 verified CortenForge models & 10-yr Blueprint
    let nm = ws.children.iter().find(|c| c.profile.id == "new_mexico").unwrap();
    assert_eq!(
        nm.pyramid_tier(),
        american_water::profile::PyramidTier::L4Blueprint,
        "New Mexico should graduate to L4"
    );
    let nm_ex = nm.extra.as_ref().unwrap();
    assert_eq!(nm_ex.state_models.len(), 2, "expected 2 CortenForge models for New Mexico");
    assert!(nm_ex.blueprint.is_some(), "expected data/blueprint.toml for New Mexico");
    assert!(
        repo_root().join("states/new_mexico/docs/BLUEPRINT.md").exists(),
        "expected synced states/new_mexico/docs/BLUEPRINT.md"
    );
    let nm_html = std::fs::read_to_string(repo_root().join("site/new_mexico/index.html")).unwrap();
    assert!(nm_html.contains("data-state-model=\"nm_middle_rio_grande\""), "NM site missing nm_middle_rio_grande model card");
    assert!(nm_html.contains("data-state-model=\"nm_southern_mdwca_brackish\""), "NM site missing nm_southern_mdwca_brackish model card");
    assert!(nm_html.contains("data-view=\"blueprint\""), "NM site missing L4 Blueprint view");
    assert!(!nm_html.contains("McCarrons Triad Fit"), "NM site leaked Minnesota McCarrons KPI");

    // Verify Priority #15 Colorado has graduated to L4 with 2 verified CortenForge models & 10-yr Blueprint
    let co = ws.children.iter().find(|c| c.profile.id == "colorado").unwrap();
    assert_eq!(
        co.pyramid_tier(),
        american_water::profile::PyramidTier::L4Blueprint,
        "Colorado should graduate to L4"
    );
    let co_ex = co.extra.as_ref().unwrap();
    assert_eq!(co_ex.state_models.len(), 2, "expected 2 CortenForge models for Colorado");
    assert!(co_ex.blueprint.is_some(), "expected data/blueprint.toml for Colorado");
    assert!(
        repo_root().join("states/colorado/docs/BLUEPRINT.md").exists(),
        "expected synced states/colorado/docs/BLUEPRINT.md"
    );
    let co_html = std::fs::read_to_string(repo_root().join("site/colorado/index.html")).unwrap();
    assert!(co_html.contains("data-state-model=\"co_wise_front_range\""), "CO site missing co_wise_front_range model card");
    assert!(co_html.contains("data-state-model=\"co_north_front_pikes_peak\""), "CO site missing co_north_front_pikes_peak model card");
    assert!(co_html.contains("data-view=\"blueprint\""), "CO site missing L4 Blueprint view");
    assert!(!co_html.contains("McCarrons Triad Fit"), "CO site leaked Minnesota McCarrons KPI");

    // Verify Priority #16 New York has graduated to L4 via shared `models/corridor_engine` & 10-yr Blueprint
    let ny = ws.children.iter().find(|c| c.profile.id == "new_york").unwrap();
    assert_eq!(
        ny.pyramid_tier(),
        american_water::profile::PyramidTier::L4Blueprint,
        "New York should graduate to L4"
    );
    let ny_ex = ny.extra.as_ref().unwrap();
    assert_eq!(ny_ex.state_models.len(), 2, "expected 2 CortenForge models for New York");
    assert!(ny_ex.blueprint.is_some(), "expected data/blueprint.toml for New York");
    assert!(
        repo_root().join("states/new_york/docs/BLUEPRINT.md").exists(),
        "expected synced states/new_york/docs/BLUEPRINT.md"
    );
    let ny_html = std::fs::read_to_string(repo_root().join("site/new_york/index.html")).unwrap();
    assert!(ny_html.contains("data-state-model=\"ny_long_island_pfas_aop\""), "NY site missing ny_long_island_pfas_aop model card");
    assert!(ny_html.contains("data-state-model=\"ny_nyc_upstate_lslr_grid\""), "NY site missing ny_nyc_upstate_lslr_grid model card");
    assert!(ny_html.contains("data-view=\"blueprint\""), "NY site missing L4 Blueprint view");
    assert!(!ny_html.contains("McCarrons Triad Fit"), "NY site leaked Minnesota McCarrons KPI");

    // Verify ALL remaining Priority #17–#52 + Indian Country / Tribal Nations Overlay graduated to L4 via `models/corridor_engine`
    for (st_id, expected_models) in [
        ("idaho", vec!["id_treasure_valley_conjunctive", "id_snake_plain_nitrate_arsenic"]),
        ("iowa", vec!["ia_ciww_des_moines_nitrate", "ia_alluvial_pfas_and_lslr"]),
        ("virginia", vec!["va_nova_fairfax_potomac_pfas", "va_richmond_hampton_resilience"]),
        ("south_carolina", vec!["sc_lowcountry_coastal_pfas", "sc_upstate_midlands_wholesale"]),
        ("district_of_columbia", vec!["dc_potomac_lead_free_grid"]),
        ("washington", vec!["wa_clark_county_pfas_hub", "wa_puget_cascade_and_spokane"]),
        ("delaware", vec!["de_new_castle_pfas_grid", "de_kent_sussex_nitrate_pfas"]),
        ("oregon", vec!["or_portland_willamette_dual", "or_willamette_deschutes_resilience"]),
        ("massachusetts", vec!["ma_mwra_metro_pfas_and_lead", "ma_merrimack_gateway_hubs"]),
        ("california", vec!["ca_socal_pure_water_reuse", "ca_central_valley_bay_pfas"]),
        ("alabama", vec!["al_tennessee_valley_pfas", "al_central_gulf_consolidation"]),
        ("missouri", vec!["mo_st_louis_regional_lslr", "mo_kc_ozarks_karst_hub"]),
        ("maine", vec!["me_southern_sebago_pfas", "me_central_north_districts"]),
        ("north_carolina", vec!["nc_cape_fear_haw_pfas", "nc_piedmont_viable_utility"]),
        ("georgia", vec!["ga_metro_atlanta_lanier_grid", "ga_coastal_fall_line_pfas"]),
        ("montana", vec!["mt_yellowstone_gallatin_hub", "mt_western_hiline_lead_pfas"]),
        ("mississippi", vec!["ms_jackson_jxn_turnaround", "ms_delta_gulf_oxford_pfas"]),
        ("illinois", vec!["il_chicagoland_lake_lslr", "il_downstate_pfas_lead_hub"]),
        ("arkansas", vec!["ar_central_ozarks_wholesale", "ar_delta_river_valley_consol"]),
        ("michigan", vec!["mi_se_glwa_detroit_flint_lslr", "mi_west_mid_pfas_lake_hub"]),
        ("texas", vec!["tx_triangle_subsidence_reuse", "tx_dfw_pfas_and_rural_hubs"]),
        ("kansas", vec!["ks_wichita_equus_asr_hub", "ks_ne_waterone_lslr_pfas"]),
        ("maryland", vec!["md_central_baltimore_wssc_grid"]),
        ("puerto_rico", vec!["pr_prasa_nrw_pfas_grid", "pr_non_prasa_mountain_hubs"]),
        ("oklahoma", vec!["ok_central_atoka_drought_hub", "ok_tulsa_ne_pfas_rural_hub"]),
        ("tennessee", vec!["tn_middle_cumberland_hub", "tn_west_east_pfas_aquifer"]),
        ("nevada", vec!["nv_southern_snwa_reuse", "nv_northern_tmwa_elko_pfas"]),
        ("arizona", vec!["az_phoenix_valley_awp_reuse", "az_tucson_pfas_rural_arsenic"]),
        ("vermont", vec!["vt_bennington_pfoa_extension", "vt_champlain_rural_districts"]),
        ("kentucky", vec!["ky_golden_triangle_ohio_pfas", "ky_eastern_appalachian_districts"]),
        ("utah", vec!["ut_wasatch_front_gsl_conservation", "ut_st_george_virgin_reuse"]),
        ("north_dakota", vec!["nd_red_river_valley_rrvwsp", "nd_missouri_souris_minot_lslr"]),
        ("nebraska", vec!["ne_omaha_lincoln_i80_lslr", "ne_central_nitrate_pfas_hub"]),
        ("south_dakota", vec!["sd_lewis_clark_tri_state", "sd_west_river_black_hills"]),
        ("hawaii", vec!["hi_oahu_red_hill_recovery", "hi_neighbor_islands_wildfire_cesspool"]),
        ("tribal_nations", vec!["tribal_sw_navajo_hopi_pipelines", "tribal_plains_nw_om_hubs"]),
    ] {
        let pack = ws.children.iter().find(|c| c.profile.id == st_id).unwrap();
        assert_eq!(
            pack.pyramid_tier(),
            american_water::profile::PyramidTier::L4Blueprint,
            "{st_id} should graduate to L4"
        );
        let ex = pack.extra.as_ref().unwrap();
        assert_eq!(
            ex.state_models.len(),
            expected_models.len(),
            "expected {} CortenForge model(s) for {st_id}",
            expected_models.len()
        );
        assert!(ex.blueprint.is_some(), "expected data/blueprint.toml for {st_id}");
        assert!(
            repo_root().join(format!("states/{st_id}/docs/BLUEPRINT.md")).exists(),
            "expected synced states/{st_id}/docs/BLUEPRINT.md"
        );
        let html = std::fs::read_to_string(repo_root().join(format!("site/{st_id}/index.html"))).unwrap();
        for mid in expected_models {
            assert!(html.contains(&format!("data-state-model=\"{mid}\"")), "{st_id} site missing {mid}");
        }
        assert!(html.contains("data-view=\"blueprint\""), "{st_id} site missing L4 Blueprint view");
        assert!(!html.contains("McCarrons Triad Fit"), "{st_id} site leaked Minnesota McCarrons KPI");
    }

    // Permanent zero-mojibake guard across all workspace TOML files and generated HTML
    let mojibake_markers = ["\u{00e2}\u{20ac}", "\u{00c2}\u{00b3}", "\u{00c2}\u{00b5}", "\u{fffd}"];
    let mut toml_dirs = vec![repo_root().join("data")];
    for entry in std::fs::read_dir(repo_root().join("states")).unwrap() {
        let p = entry.unwrap().path().join("data");
        if p.is_dir() {
            toml_dirs.push(p);
        }
    }
    for dir in toml_dirs {
        for sub in [dir.clone(), dir.join("cities")] {
            if !sub.is_dir() {
                continue;
            }
            for entry in std::fs::read_dir(&sub).unwrap() {
                let path = entry.unwrap().path();
                if path.extension().and_then(|e| e.to_str()) == Some("toml") {
                    let raw = std::fs::read_to_string(&path).unwrap();
                    for m in mojibake_markers {
                        assert!(
                            !raw.contains(m),
                            "UTF-8 mojibake detected in {}",
                            path.display()
                        );
                    }
                    for line in raw.lines() {
                        if line.trim_start().starts_with('#') {
                            continue;
                        }
                        for leak in ["Override `[standard.legal]`", "Not yet researched", "will be added"] {
                            assert!(
                                !line.contains(leak),
                                "template/placeholder text '{leak}' leaked into {}",
                                path.display()
                            );
                        }
                    }
                }
            }
        }
    }
    for m in mojibake_markers {
        assert!(
            !index_html.contains(m),
            "UTF-8 mojibake detected in site/index.html"
        );
    }

    // One-click CSV export, Print-to-PDF board briefing, Shareable Deep Links, Outreach Memo, ZIP Quote Hero & 2-4 County Comparator hooks
    assert!(
        index_html.contains("id=\"zip-hero\"")
            && index_html.contains("id=\"zip-hero-input\"")
            && index_html.contains("id=\"zip-quote-card\"")
            && index_html.contains("id=\"us-map-preview\"")
            && index_html.contains("id=\"us-map-random\"")
            && index_html.contains("id=\"dir-triage-drawer\"")
            && index_html.contains("id=\"dir-table-drawer\"")
            && index_html.contains("id=\"hub-nav-bar\"")
            && index_html.contains("id=\"ncs-sort-select\"")
            && index_html.contains("id=\"ncs-export-csv\"")
            && index_html.contains("id=\"nt-export-csv\"")
            && index_html.contains("id=\"nt-alloc-copy-link\"")
            && index_html.contains("id=\"nt-cmp-copy-link\"")
            && index_html.contains("id=\"nt-cmp-export-csv\"")
            && index_html.contains("id=\"ncs-panel-compare\"")
            && index_html.contains("id=\"ncs-cmp-copy-link\"")
            && index_html.contains("id=\"ncs-cmp-export-csv\"")
            && index_html.contains("id=\"ncs-cmp-datalist\"")
            && index_html.contains("id=\"national-outreach-card\"")
            && index_html.contains("id=\"nat-copy-brief\""),
        "site/index.html missing ZIP Quote Hero, Hub tabs, CSV export, share-link, outreach briefing, or 2-4 County Comparator hooks"
    );
    let mn_html = std::fs::read_to_string(repo_root().join("site/minnesota/index.html")).unwrap();
    assert!(
        mn_html.contains("data-step-tab=\"water\"")
            && mn_html.contains("data-step-tab=\"fixes\"")
            && mn_html.contains("data-step-tab=\"plan\"")
            && mn_html.contains("id=\"step-subnav\"")
            && mn_html.contains("id=\"top-gaps-grid\"")
            && mn_html.contains("id=\"sc-ledger-drawer\"")
            && mn_html.contains("id=\"tap-matrix-drawer\"")
            && mn_html.contains("id=\"fixes-models-drawer\"")
            && mn_html.contains("id=\"gov-bodies-drawer\"")
            && mn_html.contains("id=\"state-hero\"")
            && mn_html.contains("id=\"st-hero-search\"")
            && mn_html.contains("class=\"sc-meter\"")
            && mn_html.contains("class=\"tap-meter\"")
            && mn_html.contains("id=\"sb-plain-summary\"")
            && mn_html.contains("id=\"sb-gauge-strip\"")
            && mn_html.contains("id=\"sb-reset-btn\"")
            && mn_html.contains("id=\"sb-checks-drawer\"")
            && mn_html.contains("id=\"cty-gauge-strip\"")
            && mn_html.contains("id=\"cty-checks-drawer\"")
            && mn_html.contains("id=\"cty-export-csv\"")
            && mn_html.contains("id=\"cty-copy-link\"")
            && mn_html.contains("id=\"cty-print-brief\"")
            && mn_html.contains("id=\"cty-util-filter\"")
            && mn_html.contains("id=\"cty-sort-select\"")
            && mn_html.contains("id=\"cty-wasm-presets\"")
            && mn_html.contains("id=\"bp-copy-link\"")
            && mn_html.contains("id=\"bp-copy-brief\"")
            && mn_html.contains("id=\"bp-outreach-card\"")
            && mn_html.contains("id=\"bp-print-brief\""),
        "site/minnesota/index.html missing 3-step nav, progressive drawers, state hero, visual meters, sandbox summary, county/blueprint UX controls, share-link, outreach briefing, export & print buttons"
    );
    let app_js = std::fs::read_to_string(repo_root().join("site/app.js")).unwrap();
    assert!(
        app_js.contains("function downloadCsv(")
            && app_js.contains("function copyTextWithFeedback(")
            && app_js.contains("compare-counties=")
            && app_js.contains("compare-states=")
            && app_js.contains("alloc=")
            && app_js.contains("data-print-brief")
            && app_js.contains("eval_county_screening_v3")
            && app_js.contains("function renderNcsCompare("),
        "site/app.js missing RFC-4180 downloadCsv, deep-link share handlers, print handler, v3 WASM hook, or County Comparator"
    );
    let idx_json = std::fs::read_to_string(repo_root().join("site/counties_index.json")).unwrap();
    assert!(
        idx_json.contains("\"total_lsl_notice_cws\":12304")
            && idx_json.contains("\"total_formal_enf_cws\":4009")
            && idx_json.contains("\"total_tier1_acute_cws\":1296"),
        "site/counties_index.json missing verified LSL notice, formal enforcement, or Tier-1 acute totals"
    );

    // Spot-check state-published water_loss (CA, PR) & wastewater_reuse (FL, CA) audits
    let fl = ws.children.iter().find(|c| c.profile.id == "florida").unwrap();
    let fl_reuse = fl.card.metric.iter().find(|m| m.id == "wastewater_reuse").unwrap();
    assert_eq!(fl_reuse.state.value, Some(58.0));
    let ca = ws.children.iter().find(|c| c.profile.id == "california").unwrap();
    let ca_loss = ca.card.metric.iter().find(|m| m.id == "water_loss").unwrap();
    assert_eq!(ca_loss.state.value, Some(8.5));
    let ca_reuse = ca.card.metric.iter().find(|m| m.id == "wastewater_reuse").unwrap();
    assert_eq!(ca_reuse.state.value, Some(24.0));
    let pr = ws.children.iter().find(|c| c.profile.id == "puerto_rico").unwrap();
    let pr_loss = pr.card.metric.iter().find(|m| m.id == "water_loss").unwrap();
    assert_eq!(pr_loss.state.value, Some(65.0));
    let ind = ws.children.iter().find(|c| c.profile.id == "indiana").unwrap();
    assert_eq!(ind.card.metric.iter().find(|m| m.id == "water_loss").unwrap().state.value, Some(20.9));
    let ga = ws.children.iter().find(|c| c.profile.id == "georgia").unwrap();
    assert_eq!(ga.card.metric.iter().find(|m| m.id == "water_loss").unwrap().state.value, Some(24.5));
    let ma = ws.children.iter().find(|c| c.profile.id == "massachusetts").unwrap();
    assert_eq!(ma.card.metric.iter().find(|m| m.id == "water_loss").unwrap().state.value, Some(13.8));

    // Introduce intentional drift between federal_triage and a federal-sourced scorecard metric
    let child = ws.children.iter_mut().find(|c| c.profile.id == "nebraska").unwrap();
    let pfas = child.card.metric.iter_mut().find(|m| m.id == "pfas").unwrap();
    pfas.state.value = Some(999_999.0);
    pfas.state.high = Some(999_999.0);
    let problems = child.validate();
    assert!(
        problems
            .iter()
            .any(|p| p.contains("cross-check: scorecard pfas")),
        "expected cross-check failure on drifted PFAS count, got: {problems:?}"
    );
}

#[test]
fn city_check_catches_invalid_health_violation() {
    let standards = Standards::parse(
        &std::fs::read_to_string(repo_root().join("data").join("standards.toml")).unwrap(),
    )
    .unwrap();
    let bad_city = CityReport::parse(
        r#"
id = "test_city"
name = "Test City"
utility = "Test Water"
pwsid = "XX0000001"
population = 10000
source_water = "Surface water"
year = 2025
source = "https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/XX0000001/JSON"
note = "Synthetic violation check."

[[reading]]
standard = "lead"
value = 1.0
unit = "ppb"
year = 2025
basis = "90th percentile"
note = "Low lead."

[[violation]]
date = ""
rule = "IESWTR"
contaminant = "Turbidity"
summary = "   "
source = "not-a-url"
"#,
    )
    .unwrap();
    let problems = bad_city.check(&standards);
    assert!(
        problems
            .iter()
            .any(|p| p.contains("violation[0]: date must be a non-empty single line")),
        "expected missing date error, got: {problems:?}"
    );
    assert!(
        problems
            .iter()
            .any(|p| p.contains("violation[0]: summary must be a non-empty single line")),
        "expected missing summary error, got: {problems:?}"
    );
    assert!(
        problems
            .iter()
            .any(|p| p.contains("violation[0]: source must be an http:// or https:// link")),
        "expected bad source URL error, got: {problems:?}"
    );
}

// =========================================================================
// Live JS / JSON / WASM Runtime Contract Gate (Zero External Dependencies)
// =========================================================================

fn validate_rfc8259_json(input: &str) -> Result<(), String> {
    let b = input.as_bytes();
    let mut i = 0usize;

    fn skip_ws(b: &[u8], i: &mut usize) {
        while *i < b.len() && matches!(b[*i], b' ' | b'\t' | b'\r' | b'\n') {
            *i += 1;
        }
    }

    fn parse_str(b: &[u8], i: &mut usize) -> Result<(), String> {
        if *i >= b.len() || b[*i] != b'"' {
            return Err(format!("expected '\"' at byte {}", *i));
        }
        *i += 1;
        while *i < b.len() {
            match b[*i] {
                b'"' => {
                    *i += 1;
                    return Ok(());
                }
                b'\\' => {
                    *i += 1;
                    if *i >= b.len() {
                        return Err("unterminated escape".into());
                    }
                    match b[*i] {
                        b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't' => *i += 1,
                        b'u' => {
                            *i += 1;
                            if *i + 4 > b.len() || !b[*i..*i + 4].iter().all(|c| c.is_ascii_hexdigit()) {
                                return Err(format!("invalid \\u escape at byte {}", *i));
                            }
                            *i += 4;
                        }
                        other => return Err(format!("bad escape \\{} at byte {}", other as char, *i)),
                    }
                }
                c if c < 0x20 => return Err(format!("unescaped control char 0x{c:02x} at byte {}", *i)),
                _ => *i += 1,
            }
        }
        Err("unterminated string".into())
    }

    fn parse_val(b: &[u8], i: &mut usize, depth: usize) -> Result<(), String> {
        if depth > 32 {
            return Err("JSON nesting too deep".into());
        }
        skip_ws(b, i);
        if *i >= b.len() {
            return Err("unexpected EOF".into());
        }
        match b[*i] {
            b'"' => parse_str(b, i),
            b'{' => {
                *i += 1;
                skip_ws(b, i);
                if *i < b.len() && b[*i] == b'}' {
                    *i += 1;
                    return Ok(());
                }
                loop {
                    skip_ws(b, i);
                    parse_str(b, i)?;
                    skip_ws(b, i);
                    if *i >= b.len() || b[*i] != b':' {
                        return Err(format!("expected ':' at byte {}", *i));
                    }
                    *i += 1;
                    parse_val(b, i, depth + 1)?;
                    skip_ws(b, i);
                    if *i < b.len() && b[*i] == b',' {
                        *i += 1;
                        continue;
                    }
                    if *i < b.len() && b[*i] == b'}' {
                        *i += 1;
                        return Ok(());
                    }
                    return Err(format!("expected ',' or '}}' at byte {}", *i));
                }
            }
            b'[' => {
                *i += 1;
                skip_ws(b, i);
                if *i < b.len() && b[*i] == b']' {
                    *i += 1;
                    return Ok(());
                }
                loop {
                    parse_val(b, i, depth + 1)?;
                    skip_ws(b, i);
                    if *i < b.len() && b[*i] == b',' {
                        *i += 1;
                        continue;
                    }
                    if *i < b.len() && b[*i] == b']' {
                        *i += 1;
                        return Ok(());
                    }
                    return Err(format!("expected ',' or ']' at byte {}", *i));
                }
            }
            b't' if b[*i..].starts_with(b"true") => {
                *i += 4;
                Ok(())
            }
            b'f' if b[*i..].starts_with(b"false") => {
                *i += 5;
                Ok(())
            }
            b'n' if b[*i..].starts_with(b"null") => {
                *i += 4;
                Ok(())
            }
            b'-' | b'0'..=b'9' => {
                if b[*i] == b'-' {
                    *i += 1;
                }
                if *i >= b.len() || !b[*i].is_ascii_digit() {
                    return Err(format!("invalid number at byte {}", *i));
                }
                if b[*i] == b'0' {
                    *i += 1;
                } else {
                    while *i < b.len() && b[*i].is_ascii_digit() {
                        *i += 1;
                    }
                }
                if *i < b.len() && b[*i] == b'.' {
                    *i += 1;
                    if *i >= b.len() || !b[*i].is_ascii_digit() {
                        return Err(format!("invalid fraction at byte {}", *i));
                    }
                    while *i < b.len() && b[*i].is_ascii_digit() {
                        *i += 1;
                    }
                }
                if *i < b.len() && matches!(b[*i], b'e' | b'E') {
                    *i += 1;
                    if *i < b.len() && matches!(b[*i], b'+' | b'-') {
                        *i += 1;
                    }
                    if *i >= b.len() || !b[*i].is_ascii_digit() {
                        return Err(format!("invalid exponent at byte {}", *i));
                    }
                    while *i < b.len() && b[*i].is_ascii_digit() {
                        *i += 1;
                    }
                }
                Ok(())
            }
            other => Err(format!("unexpected byte '{}' at byte {}", other as char, *i)),
        }
    }

    parse_val(b, &mut i, 0)?;
    skip_ws(b, &mut i);
    if i != b.len() {
        return Err(format!("trailing bytes starting at byte {i}"));
    }
    Ok(())
}

fn parse_wasm_export_arities(bytes: &[u8]) -> std::collections::HashMap<String, usize> {
    fn read_u32_leb(b: &[u8], pos: &mut usize) -> u32 {
        let mut res = 0u32;
        let mut shift = 0u32;
        loop {
            let byte = b[*pos];
            *pos += 1;
            res |= u32::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                return res;
            }
            shift += 7;
        }
    }
    let mut pos = 8usize;
    let mut type_arities: Vec<usize> = Vec::new();
    let mut func_type_idxs: Vec<usize> = Vec::new();
    let mut out = std::collections::HashMap::new();
    while pos < bytes.len() {
        let sec_id = bytes[pos];
        pos += 1;
        let size = read_u32_leb(bytes, &mut pos) as usize;
        let end = pos + size;
        let mut p = pos;
        match sec_id {
            1 => {
                let n = read_u32_leb(bytes, &mut p);
                for _ in 0..n {
                    p += 1; // 0x60
                    let np = read_u32_leb(bytes, &mut p) as usize;
                    p += np;
                    let nr = read_u32_leb(bytes, &mut p) as usize;
                    p += nr;
                    type_arities.push(np);
                }
            }
            3 => {
                let n = read_u32_leb(bytes, &mut p);
                for _ in 0..n {
                    func_type_idxs.push(read_u32_leb(bytes, &mut p) as usize);
                }
            }
            7 => {
                let n = read_u32_leb(bytes, &mut p);
                for _ in 0..n {
                    let nl = read_u32_leb(bytes, &mut p) as usize;
                    let name = String::from_utf8(bytes[p..p + nl].to_vec()).unwrap();
                    p += nl;
                    let kind = bytes[p];
                    p += 1;
                    let idx = read_u32_leb(bytes, &mut p) as usize;
                    if kind == 0 {
                        out.insert(name, type_arities[func_type_idxs[idx]]);
                    }
                }
            }
            _ => {}
        }
        pos = end;
    }
    out
}

#[test]
fn runtime_contract_gate_validates_all_55_json_files_and_js_wasm_abi() {
    // 1. Strict RFC-8259 validation of ALL 55 shipped JSON payloads
    let root = repo_root();
    let mut json_paths = vec![
        root.join("site/counties_index.json"),
        root.join("site/zips_index.json"),
        root.join("site/minnesota/counties.json"),
    ];
    for entry in std::fs::read_dir(root.join("states")).unwrap() {
        let st = entry.unwrap().file_name().to_string_lossy().to_string();
        json_paths.push(root.join(format!("site/{st}/counties.json")));
    }
    assert_eq!(json_paths.len(), 55, "expected 55 generated JSON files");
    for p in &json_paths {
        let raw = std::fs::read_to_string(p)
            .unwrap_or_else(|e| panic!("failed reading {}: {e}", p.display()));
        validate_rfc8259_json(&raw)
            .unwrap_or_else(|e| panic!("invalid JSON in {}: {e}", p.display()));
    }

    // 2. Lex site/app.js for balanced delimiters and zero unterminated strings/comments
    let js = std::fs::read_to_string(root.join("site/app.js")).unwrap();
    let jb = js.as_bytes();
    let mut i = 0usize;
    let mut stack: Vec<u8> = Vec::new();
    let mut prev_non_ws: u8 = b';';
    while i < jb.len() {
        let c = jb[i];
        if c == b'/' && i + 1 < jb.len() && jb[i + 1] == b'/' {
            while i < jb.len() && jb[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if c == b'/' && i + 1 < jb.len() && jb[i + 1] == b'*' {
            i += 2;
            while i + 1 < jb.len() && !(jb[i] == b'*' && jb[i + 1] == b'/') {
                i += 1;
            }
            assert!(i + 1 < jb.len(), "unterminated /* block comment in site/app.js");
            i += 2;
            continue;
        }
        if c == b'\'' || c == b'"' || c == b'`' {
            let q = c;
            i += 1;
            let mut closed = false;
            while i < jb.len() {
                if jb[i] == b'\\' {
                    i += 2;
                    continue;
                }
                if jb[i] == q {
                    i += 1;
                    closed = true;
                    break;
                }
                i += 1;
            }
            assert!(closed, "unterminated string literal ({}) in site/app.js", q as char);
            prev_non_ws = q;
            continue;
        }
        // Regex literal heuristic after operator/delimiter
        if c == b'/' && matches!(prev_non_ws, b'(' | b'=' | b',' | b':' | b'!' | b'?' | b'[' | b'{' | b';' | b'&' | b'|') {
            i += 1;
            let mut in_class = false;
            let mut closed = false;
            while i < jb.len() && jb[i] != b'\n' {
                if jb[i] == b'\\' {
                    i += 2;
                    continue;
                }
                if jb[i] == b'[' {
                    in_class = true;
                } else if jb[i] == b']' {
                    in_class = false;
                } else if jb[i] == b'/' && !in_class {
                    i += 1;
                    closed = true;
                    break;
                }
                i += 1;
            }
            assert!(closed, "unterminated regex literal in site/app.js near byte {i}");
            prev_non_ws = b'/';
            continue;
        }
        match c {
            b'(' | b'{' | b'[' => stack.push(c),
            b')' => assert_eq!(stack.pop(), Some(b'('), "unmatched ')' in site/app.js at byte {i}"),
            b'}' => assert_eq!(stack.pop(), Some(b'{'), "unmatched '}}' in site/app.js at byte {i}"),
            b']' => assert_eq!(stack.pop(), Some(b'['), "unmatched ']' in site/app.js at byte {i}"),
            _ => {}
        }
        if !c.is_ascii_whitespace() {
            prev_non_ws = c;
        }
        i += 1;
    }
    assert!(stack.is_empty(), "unclosed delimiters in site/app.js: {stack:?}");

    // 3. Cross-check every WASM call site (`wasmExports.<fn>(...)` & `w.eval_<fn>(...)`) in site/app.js against site/explorer.wasm ABI!
    let wasm_bytes = std::fs::read(root.join("site/explorer.wasm")).unwrap();
    let wasm_arities = parse_wasm_export_arities(&wasm_bytes);
    let mut call_checks = 0usize;
    for prefix in ["wasmExports.", "w.eval_"] {
        let mut search = 0usize;
        while let Some(rel) = js[search..].find(prefix) {
            let sym_start = if prefix == "w.eval_" {
                search + rel + "w.".len()
            } else {
                search + rel + prefix.len()
            };
            let mut end = sym_start;
            while end < jb.len() && (jb[end].is_ascii_alphanumeric() || jb[end] == b'_') {
                end += 1;
            }
            let sym = &js[sym_start..end];
            search = end;
            if end < jb.len() && jb[end] == b'(' {
                let mut p = end + 1;
                let mut depth = 1usize;
                let mut commas = 0usize;
                let mut has_token = false;
                while p < jb.len() && depth > 0 {
                    match jb[p] {
                        b'(' | b'[' | b'{' => {
                            depth += 1;
                            has_token = true;
                        }
                        b')' | b']' | b'}' => depth -= 1,
                        b',' if depth == 1 => commas += 1,
                        c if !c.is_ascii_whitespace() => has_token = true,
                        _ => {}
                    }
                    p += 1;
                }
                let js_args = if has_token { commas + 1 } else { 0 };
                let &wasm_arity = wasm_arities
                    .get(sym)
                    .unwrap_or_else(|| panic!("site/app.js calls missing WASM export '{sym}'"));
                assert_eq!(
                    js_args, wasm_arity,
                    "JS->WASM ABI mismatch on {sym}: app.js passes {js_args} args, explorer.wasm expects {wasm_arity}"
                );
                call_checks += 1;
            }
        }
    }
    assert!(
        call_checks >= 12,
        "expected >=12 WASM call sites verified in site/app.js, checked {call_checks}"
    );
}

#[test]
fn all_277_flagship_cities_align_with_counties_sdwis_and_ucmr5() {
    let ws = NationalWorkspace::load(repo_root()).unwrap();
    let mut cws_by_pwsid = std::collections::HashMap::new();
    for pack in std::iter::once(&ws.primary).chain(ws.children.iter()) {
        if let Some(cty) = pack.extra.as_ref().and_then(|e| e.counties.as_ref()) {
            for u in &cty.utility {
                cws_by_pwsid.insert(u.pwsid.as_str(), u);
            }
        }
    }
    let mut checked = 0usize;
    for pack in std::iter::once(&ws.primary).chain(ws.children.iter()) {
        let Some(ex) = pack.extra.as_ref() else { continue };
        for city in &ex.cities {
            checked += 1;
            let u = cws_by_pwsid.get(city.pwsid.as_str()).unwrap_or_else(|| {
                panic!(
                    "flagship city {}/{} PWSID '{}' not found in counties.toml",
                    pack.profile.id, city.id, city.pwsid
                )
            });
            if u.health_vio_3yr > 0 {
                assert!(
                    !city.violation.is_empty(),
                    "flagship city {}/{} ({}) has {} 3-yr SDWIS health violations in counties.toml but no [[violation]] entries",
                    pack.profile.id,
                    city.id,
                    city.pwsid,
                    u.health_vio_3yr
                );
            }
            if u.pfas_exceeds_epa {
                let has_pfas_val = city.reading.iter().any(|r| {
                    matches!(
                        r.standard.as_str(),
                        "pfoa" | "pfos" | "pfhxs" | "pfna" | "hfpo_da" | "pfas" | "pfas_sum4"
                    ) && r.value.is_some()
                });
                assert!(
                    has_pfas_val,
                    "flagship city {}/{} ({}) exceeds EPA PFAS MCL ({:?} {:?} ppt in counties.toml) but has no PFAS value in city.toml",
                    pack.profile.id,
                    city.id,
                    city.pwsid,
                    u.pfas_peak_ppt,
                    u.pfas_peak_name
                );
            }
        }
    }
    assert_eq!(checked, 277, "expected all 277 flagship utilities checked");
}
