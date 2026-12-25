//! State water scorecard template generator (`american-water init`).
//!
//! Bootstraps a new U.S. state data pack pre-populated with verified global
//! benchmarks (Israel, Singapore, Netherlands, Denmark), U.S. federal EPA
//! drinking-water standards, generic treatment technologies, and global
//! governance peers. Every state-specific reading starts honestly unmeasured
//! so `check`, `report`, `site`, `verify`, and `audit` pass cleanly on day one.

use crate::is_valid_id;
use crate::profile::ClimateProfile;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct InitSpec {
    pub id: String,
    pub name: String,
    pub short_name: String,
    pub metro_name: String,
    pub flagship_city: String,
    pub flagship_city_id: String,
    pub climate: ClimateProfile,
    pub health_agency: Option<String>,
}

impl InitSpec {
    pub fn validate(&self) -> Result<(), String> {
        if !is_valid_id(&self.id) || matches!(self.id.as_str(), "standard" | "state" | "local") {
            return Err(format!(
                "invalid state id '{}': use lowercase letters, digits, and underscores (not reserved)",
                self.id
            ));
        }
        if self.name.trim().is_empty() {
            return Err("state --name cannot be empty".into());
        }
        if self.short_name.trim().is_empty() {
            return Err("state --short cannot be empty".into());
        }
        if self.metro_name.trim().is_empty() {
            return Err("state --metro cannot be empty".into());
        }
        if self.flagship_city.trim().is_empty() {
            return Err("state --city cannot be empty".into());
        }
        if !is_valid_id(&self.flagship_city_id) {
            return Err(format!(
                "invalid flagship city id '{}': use lowercase letters, digits, and underscores",
                self.flagship_city_id
            ));
        }
        Ok(())
    }
}

pub fn slugify_id(input: &str) -> String {
    let mut out = String::new();
    let mut last_sep = true;
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_sep = false;
        } else if !last_sep {
            out.push('_');
            last_sep = true;
        }
    }
    while out.ends_with('_') {
        out.pop();
    }
    if out.is_empty() || !out.chars().next().is_some_and(|c| c.is_ascii_lowercase()) {
        format!("city_{out}")
    } else {
        out
    }
}

fn toml_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Write a ready-to-fill state data pack under `<dir>/data/`.
pub fn init_state(dir: &Path, spec: &InitSpec, force: bool) -> Result<Vec<PathBuf>, String> {
    spec.validate()?;
    let data_dir = dir.join("data");
    let cities_dir = data_dir.join("cities");

    let files: Vec<(&str, String)> = vec![
        ("profile.toml", render_profile_toml(spec)),
        ("scorecard.toml", render_scorecard_toml(spec)),
        ("standards.toml", render_standards_toml(spec)),
        ("fixes.toml", render_fixes_toml(spec)),
        ("governance.toml", render_governance_toml(spec)),
    ];

    if !force {
        for (name, _) in &files {
            let path = data_dir.join(name);
            if path.exists() {
                return Err(format!(
                    "{} already exists (pass --force to overwrite)",
                    path.display()
                ));
            }
        }
    }

    std::fs::create_dir_all(&cities_dir)
        .map_err(|e| format!("cannot create {}: {e}", cities_dir.display()))?;

    let mut written = Vec::new();
    for (name, content) in files {
        let path = data_dir.join(name);
        std::fs::write(&path, content)
            .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
        written.push(path);
    }

    let cities_readme = cities_dir.join("README.txt");
    if force || !cities_readme.exists() {
        std::fs::write(&cities_readme, render_cities_readme(spec))
            .map_err(|e| format!("cannot write {}: {e}", cities_readme.display()))?;
        written.push(cities_readme);
    }

    Ok(written)
}

fn render_profile_toml(spec: &InitSpec) -> String {
    let climate_key = match spec.climate {
        ClimateProfile::WaterRich => "water_rich",
        ClimateProfile::Arid => "arid",
        ClimateProfile::Mixed => "mixed",
    };
    let mut out = String::new();
    let _ = writeln!(out, "# Jurisdiction profile for {}.", spec.name);
    out.push_str("# Edit metadata and funding labels below as state research is filled in.\n\n");
    let _ = writeln!(out, "id = \"{}\"", toml_escape(&spec.id));
    let _ = writeln!(out, "name = \"{}\"", toml_escape(&spec.name));
    let _ = writeln!(out, "short_name = \"{}\"", toml_escape(&spec.short_name));
    let _ = writeln!(out, "metro_name = \"{}\"", toml_escape(&spec.metro_name));
    let _ = writeln!(out, "flagship_city = \"{}\"", toml_escape(&spec.flagship_city));
    let _ = writeln!(
        out,
        "flagship_city_id = \"{}\"",
        toml_escape(&spec.flagship_city_id)
    );
    out.push_str("secondary_city_ids = []\n");
    let _ = writeln!(out, "climate = \"{climate_key}\"");
    if let Some(agency) = &spec.health_agency {
        let _ = writeln!(out, "health_agency = \"{}\"", toml_escape(agency));
    }
    out.push_str("has_wasm_sandbox = false\n");
    out
}

fn render_scorecard_toml(spec: &InitSpec) -> String {
    let state = toml_escape(&spec.name);
    let (reuse_note, reuse_target) = match spec.climate {
        ClimateProfile::Arid => (
            "In arid states facing river or groundwater overdraft, Israel's 87% wastewater reuse (for agriculture and aquifer recharge) and Singapore's NEWater program are direct operational benchmarks.",
            "\n[metric.target]\nvalue = 87\nfrom = \"israel\"\nwhy = \"Arid-climate benchmark: Israel reuses ~87% of treated wastewater for irrigation and recharge.\"",
        ),
        ClimateProfile::WaterRich | ClimateProfile::Mixed => (
            "Honest caveat: states that return treated wastewater to rivers do not automatically need desert-scale farm reuse (Israel's 87%). Leave without a target unless local groundwater depletion or drought risk makes reuse a priority.",
            "",
        ),
    };
    let (home_target_val, home_target_from, home_target_why) = match spec.climate {
        ClimateProfile::Arid => (
            141,
            "singapore",
            "Singapore's 141 L/person/day household benchmark (global arid/urban best practice; Denmark reaches 97 L/day).",
        ),
        ClimateProfile::WaterRich | ClimateProfile::Mixed => (
            97,
            "denmark",
            "Denmark's 97 L/person/day household benchmark (vs. 123 L in the Netherlands and 141 L in Singapore).",
        ),
    };
    let (loss_target_val, loss_target_from, loss_target_why) = match spec.climate {
        ClimateProfile::Arid => (
            7.2,
            "singapore",
            "Singapore's audited 7.2% drinking-water distribution loss (Netherlands reaches 6.5%).",
        ),
        ClimateProfile::WaterRich | ClimateProfile::Mixed => (
            6.5,
            "netherlands",
            "Netherlands' 6.5% unbilled water benchmark across 121,565 km of cold-climate pipes.",
        ),
    };

    format!(
        r#"# {state} water scorecard: the numbers.
#
# Pre-populated with verified global benchmarks (Israel, Singapore, Netherlands,
# Denmark). Replace each `[metric.state]` note with sourced statewide readings
# (`value`, `low`, `high`, `year`, `conf`, `source`). Never guess: leave `value`
# out when no statewide figure exists.
#
# Run `cargo run -- check --root <dir>`, `report`, `site`, and `audit`.

# ------------------------------------------------------------ Global benchmarks

[[benchmark]]
id = "israel"
name = "Israel"
context = "Arid national grid; benchmark for unified water authority, bulk carrier, low leaks, and wastewater reuse."

[[benchmark]]
id = "singapore"
name = "Singapore"
context = "Island city-state; benchmark for one full-loop agency (PUB), 100% WHO tap compliance, and low home water use."

[[benchmark]]
id = "netherlands"
name = "Netherlands"
context = "Cold-climate river and groundwater leader; 10 consolidated public regional utilities, chlorine-free distribution, 6.5% unbilled water, and 99.8% tap compliance."

[[benchmark]]
id = "denmark"
name = "Denmark"
context = "Cold-climate ~99% groundwater leader; 97 L/day home use and 6.9% leaks enforced by a >10% water-loss penalty tax."

# ---------------------------------------------------------------- Safe to drink

[[metric]]
id = "meets_standards"
theme = "Safe to drink"
name = "Public water systems meeting every federal health standard"
unit = "%"
better = "higher"
note = "Covers public systems only, not private wells. Federal standards do not cover every contaminant."
[metric.target]
value = 100
from = "standard"
why = "Every public system meets every federal health standard."
[metric.state]
note = "Not yet researched for {state}. Check the state's annual Safe Drinking Water Act compliance report."
[metric.benchmarks.israel]
value = 99.5
low = 99.5
high = 99.5
year = 2024
conf = "high"
source = "https://www.cbs.gov.il/he/publications/doclib/2025/23.shnatonwaterandsewage/st23_03.pdf"
note = "A different measure: share of 109,166 routine microbiological tests in the supply network that met the standard."
[metric.benchmarks.singapore]
value = 100
low = 100
high = 100
year = 2025
conf = "high"
source = "https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf"
note = "A different measure: share of water tests meeting World Health Organization guidelines (100% for ten straight years)."
[metric.benchmarks.netherlands]
value = 99.8
low = 99.8
high = 99.9
year = 2025
conf = "high"
source = "https://www.ilent.nl/documenten/drinkwater/drinkwater/rapporten/drinkwaterkwaliteit-2025"
note = "A different measure: share of statutory drinking-water measurements meeting Dutch Drinking Water Decree limits (99.83% in 2025)."
[metric.benchmarks.denmark]
value = 99.5
low = 99.5
high = 99.5
year = 2025
conf = "medium"
source = "https://www.danva.dk/vandital"
note = "A different measure: share of accredited microbiological samples meeting Danish quality requirements."

[[metric]]
id = "lead_lines"
theme = "Safe to drink"
name = "Lead service lines still in the ground"
unit = "lines"
better = "lower"
note = "EPA's Lead and Copper Rule Improvements set a national 2037 deadline for replacing lead service lines."
[metric.target]
value = 0
from = "standard"
why = "Federal goal: zero lead service lines remaining."
[metric.state]
note = "Not yet researched for {state}. Check EPA's 7th DWINSA lead service line projection and the state's LSL inventory."

[[metric]]
id = "pfas"
theme = "Safe to drink"
name = "People served by water systems that tested above the federal PFAS limits"
unit = "people"
better = "lower"
note = "Tracks residents served by public water systems exceeding EPA's 2024 PFAS MCLs (or stricter state PFAS MCLs where applicable)."
[metric.target]
value = 0
from = "standard"
why = "Nobody drinks water above enforceable PFAS limits."
[metric.state]
note = "Not yet researched for {state}. Check EPA UCMR 5 data and the state's PFAS sampling dashboard."

[[metric]]
id = "private_well_people"
theme = "Safe to drink"
name = "People drinking from private wells"
unit = "people"
better = "lower"
note = "Private domestic wells are exempt from the federal Safe Drinking Water Act."
[metric.state]
note = "Not yet researched for {state}. Check USGS domestic self-supplied water estimates or state well records."

# ------------------------------------------------- Rivers, lakes and groundwater

[[metric]]
id = "impaired_waters"
theme = "Rivers, lakes and groundwater"
name = "Assessed water bodies that fail at least one standard"
unit = "%"
better = "lower"
note = "Clean Water Act Section 305(b) / 303(d) integrated water quality assessment."
[metric.target]
value = 0
from = "standard"
why = "Clean Water Act goal: every assessed water body meets its standards."
[metric.state]
note = "Not yet researched for {state}. Check EPA ATTAINS or the state's biennial Integrated Report."

[[metric]]
id = "weather_proof_supply"
theme = "Rivers, lakes and groundwater"
name = "Supply that does not depend on the weather"
unit = "%"
better = "higher"
note = "Desalination and reclaimed water as a share of supply. Directly relevant in arid states; in water-rich states track sustainable non-overdrafted supply instead."
[metric.state]
note = "Not yet researched for {state}."
[metric.benchmarks.israel]
value = 43.6
low = 43.6
high = 46.0
year = 2024
conf = "high"
source = "https://www.cbs.gov.il/he/publications/doclib/2025/23.shnatonwaterandsewage/st23_06.pdf"
note = "Desalinated seawater (21.1%) plus reclaimed effluents (22.5%) out of total national production in 2024."
[metric.benchmarks.singapore]
value = 65
low = 65
high = 65
year = 2017
conf = "medium"
source = "https://www.pub.gov.sg/-/media/PUB/Publications/Brochure/PDF/corporatebrochure2017.pdf"
note = "Capacity share: NEWater (up to 40%) plus desalination (up to 25%), targeting 85% by 2060."

# --------------------------------------------------------------- Using it well

[[metric]]
id = "water_loss"
theme = "Using it well"
name = "Treated water lost between the plant and the customer"
unit = "%"
better = "lower"
note = "Real physical leaks plus meter error and unbilled consumption."
[metric.target]
value = {loss_target_val}
from = "{loss_target_from}"
why = "{loss_target_why}"
[metric.state]
note = "Not yet researched for {state}. Check state AWWA water-loss audit reports."
[metric.benchmarks.israel]
value = 6
low = 6
high = 18
year = 2021
conf = "medium"
source = "https://library.mevaker.gov.il/sites/DigitalLibrary/Documents/2024/2024.01-74A/EN/2024-74A-305-Water-Taagid-Taktzir-EN.pdf"
note = "State Comptroller: 6% average in ordinary corporations, 18% in weaker ones."
[metric.benchmarks.singapore]
value = 7.2
low = 7.1
high = 7.2
year = 2025
conf = "high"
source = "https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf"
note = "Distribution loss in the drinking water network (7.2% in 2025)."
[metric.benchmarks.netherlands]
value = 6.5
low = 6.5
high = 6.7
year = 2024
conf = "high"
source = "https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf"
note = "Unbilled/non-revenue water across 121,565 km of pipes (Vewin 2025)."
[metric.benchmarks.denmark]
value = 6.9
low = 6.8
high = 7.5
year = 2025
conf = "medium"
source = "https://www.danva.dk/vandital"
note = "6.85% average distribution water loss enforced by Denmark's >10% water-loss penalty tax."

[[metric]]
id = "wastewater_reuse"
theme = "Using it well"
name = "Treated wastewater that is used again"
unit = "%"
better = "higher"
note = "{reuse_note}"{reuse_target}
[metric.state]
note = "Not yet researched for {state}."
[metric.benchmarks.israel]
value = 87
low = 82
high = 90
year = 2021
conf = "medium"
source = "https://www.oecd.org/en/publications/ipac-policies-in-practice_22632907-en/israel-s-sustainable-water-management-plans_d81db5f5-en.html"
note = "Mostly reused for agriculture and recharge."
[metric.benchmarks.singapore]
value = 40
low = 23
high = 40
year = 2017
conf = "medium"
source = "https://www.pub.gov.sg/-/media/PUB/Publications/Brochure/PDF/corporatebrochure2017.pdf"
note = "A different measure: NEWater capacity as a share of total demand (up to 40%)."

[[metric]]
id = "home_use"
theme = "Using it well"
name = "Water used at home, per person per day"
unit = "L"
better = "lower"
note = "Convert U.S. gallons per capita per day (GPCD) by multiplying by 3.785."
[metric.target]
value = {home_target_val}
from = "{home_target_from}"
why = "{home_target_why}"
[metric.state]
note = "Not yet researched for {state}. Check USGS public-supply domestic GPCD or state conservation reports."
[metric.benchmarks.singapore]
value = 141
low = 141
high = 142
year = 2025
conf = "high"
source = "https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf"
[metric.benchmarks.israel]
value = 152
low = 152
high = 152
year = 2020
conf = "medium"
source = "https://jerusaleminstitute.org.il/en/blog/water_consumption/"
note = "55.7 m³ per person in 2020 (152 L/day) from Israel CBS household data."
[metric.benchmarks.netherlands]
value = 123
low = 117
high = 123
year = 2025
conf = "high"
source = "https://www.vewin.nl/nieuws/watergebruik-thuis-2025-totaal-drinkwatergebruik-daalt-buitengebruik-stijgt/"
note = "Vewin/CBS household survey (target: 100 L/day by 2035)."
[metric.benchmarks.denmark]
value = 97
low = 97
high = 108
year = 2025
conf = "medium"
source = "https://www.danva.dk/vandital"
note = "DANVA 2025 data: 97 L/person/day driven by universal metering and volumetric tariffs."

# ----------------------------------------------------------- Running the system

[[metric]]
id = "state_agencies"
theme = "Running the system"
name = "State and regional bodies that share responsibility for water"
unit = "agencies"
better = "lower"
note = "Count distinct state agencies and regional authorities splitting water quality, allocation, and financing."
[metric.target]
value = 1
from = "singapore"
why = "Singapore's PUB runs the full water loop under one statutory agency."
[metric.state]
note = "Not yet researched for {state}."
[metric.benchmarks.israel]
value = 1
low = 1
high = 1
year = 2007
conf = "medium"
source = "https://documents1.worldbank.org/curated/en/657531504204943236/pdf/Water-management-in-Israel-key-innovations-and-lessons-learned-for-water-scarce-countries.pdf"
note = "Single Israel Water Authority since 2007."
[metric.benchmarks.singapore]
value = 1
low = 1
high = 1
year = 2025
conf = "high"
source = "https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf"
note = "PUB runs catchments, treatment, taps, sewers, recycling, and desalination."

[[metric]]
id = "water_systems"
theme = "Running the system"
name = "Separate public water systems"
unit = "systems"
better = "lower"
note = "Check EPA SDWIS for total active public water systems and community water systems."
[metric.state]
note = "Not yet researched for {state}. Check EPA SDWIS state inventory."
[metric.benchmarks.israel]
value = 56
low = 56
high = 56
year = 2021
conf = "medium"
source = "https://library.mevaker.gov.il/sites/DigitalLibrary/Documents/2024/2024.01-74A/EN/2024-74A-305-Water-Taagid-Taktzir-EN.pdf"
note = "Municipal water corporations under one national regulator."
[metric.benchmarks.singapore]
value = 1
low = 1
high = 1
year = 2025
conf = "high"
source = "https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf"
note = "Single national piped network serving 100% of residents."
[metric.benchmarks.netherlands]
value = 10
low = 10
high = 10
year = 2024
conf = "high"
source = "https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf"
note = "Consolidated from >200 utilities down to 10 publicly owned regional companies."
[metric.benchmarks.denmark]
value = 2300
low = 2300
high = 2600
year = 2025
conf = "medium"
source = "https://www.danva.dk/vandital"
note = "Decentralized waterworks paired with a >10% water-loss penalty tax and national aquifer mapping."

[[metric]]
id = "funding_need"
theme = "Running the system"
name = "Drinking water and wastewater work needed over 20 years"
unit = "$ bn"
better = "lower"
note = "Sum of EPA 7th Drinking Water Infrastructure Needs Survey (DWINSA) and 2022 Clean Watersheds Needs Survey (CWNS) 20-year state totals."
[metric.state]
note = "Not yet researched for {state}. Sum EPA 7th DWINSA + 2022 CWNS state totals."
"#
    )
}

fn render_standards_toml(spec: &InitSpec) -> String {
    let state = toml_escape(&spec.name);
    format!(
        r#"# {state} drinking water: federal legal bar vs. health bar.
#
# Pre-populated with U.S. federal EPA limits (MCLs / action levels) and health
# goals (MCLGs). Override `[standard.legal]` wherever {state} enforces a
# stricter state MCL (for example, state PFAS, arsenic, or chromium-6 limits),
# and add `[[global_benchmark]]` rows once flagship metro data is gathered.

[[standard]]
id = "lead"
name = "Lead"
unit = "ppb"
why_gap = "Federal rules only trigger action when more than 10% of sampled homes exceed 15 ppb (dropping to 10 ppb in November 2027), even though EPA states there is no safe level of lead."
[standard.legal]
value = 15.0
label = "EPA Action Level, 90th pct"
source = "https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations"
note = "EPA's Lead and Copper Rule Improvements lower the action level to 10 ppb in November 2027."
[standard.health]
value = 0.0
label = "EPA health goal (MCLG)"
source = "https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations"
note = "No known safe blood lead level."

[[standard]]
id = "copper"
name = "Copper"
unit = "ppb"
why_gap = "EPA sets both the action level and health goal at 1,300 ppb (1.3 ppm) based on short-term gastrointestinal risk."
[standard.legal]
value = 1300.0
label = "EPA Action Level, 90th pct"
source = "https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations"
[standard.health]
value = 1300.0
label = "EPA health goal (MCLG)"
source = "https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations"

[[standard]]
id = "pfoa"
name = "PFOA (PFAS)"
unit = "ppt"
why_gap = "EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if {state} enforces a stricter or earlier state MCL."
[standard.legal]
value = 4.0
label = "EPA MCL, effective 2029"
source = "https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos"
[standard.health]
value = 0.0
label = "EPA health goal (MCLG)"
source = "https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations"

[[standard]]
id = "pfos"
name = "PFOS (PFAS)"
unit = "ppt"
why_gap = "EPA's health goal is 0 ppt, while the enforceable federal limit is 4 ppt (effective 2029)."
[standard.legal]
value = 4.0
label = "EPA MCL, effective 2029"
source = "https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos"
[standard.health]
value = 0.0
label = "EPA health goal (MCLG)"
source = "https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations"

[[standard]]
id = "pfhxs"
name = "PFHxS (PFAS)"
unit = "ppt"
why_gap = "EPA finalized a 10 ppt MCL and MCLG in 2024 (reconsideration announced May 2025). Some states enforce stricter state PFHxS MCLs."
[standard.legal]
value = 10.0
label = "EPA MCL, effective 2029"
source = "https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos"
[standard.health]
value = 10.0
label = "EPA health goal (MCLG)"
source = "https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations"

[[standard]]
id = "arsenic"
name = "Arsenic"
unit = "ppb"
why_gap = "EPA's health goal is 0 ppb (cancer risk), but the federal legal limit is 10 ppb as a cost-and-feasibility compromise."
[standard.legal]
value = 10.0
label = "EPA MCL"
source = "https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations"
[standard.health]
value = 0.0
label = "EPA health goal (MCLG)"
source = "https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations"

[[standard]]
id = "nitrate"
name = "Nitrate (as N)"
unit = "ppm"
why_gap = "Federal legal limit and health goal are both 10 ppm to prevent infant methemoglobinemia (blue baby syndrome), though epidemiology flags lower chronic risks."
[standard.legal]
value = 10.0
label = "EPA MCL"
source = "https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations"
[standard.health]
value = 10.0
label = "EPA health goal (MCLG)"
source = "https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations"

[[standard]]
id = "manganese"
name = "Manganese"
unit = "ppb"
why_gap = "There is no enforceable federal health limit for manganese; EPA sets only an unenforceable 50 ppb Secondary MCL for taste and staining and a 300 ppb lifetime health advisory (100 ppb infant guidance in several states)."
[standard.health]
value = 300.0
label = "EPA lifetime health advisory"
source = "https://www.epa.gov/sdwa/drinking-water-health-advisories-has"
note = "Many state health agencies advise 100 ppb for bottle-fed infants."

[[standard]]
id = "radium"
name = "Combined Radium (226 + 228)"
unit = "pCi/L"
why_gap = "EPA's health goal for radioactive radium is 0 pCi/L, while the legal limit allows up to 5 pCi/L."
[standard.legal]
value = 5.0
label = "EPA MCL"
source = "https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations"
[standard.health]
value = 0.0
label = "EPA health goal (MCLG)"
source = "https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations"

[[standard]]
id = "gross_alpha"
name = "Gross Alpha Particle Activity"
unit = "pCi/L"
why_gap = "EPA's health goal is 0 pCi/L (cancer risk), while the legal limit is 15 pCi/L."
[standard.legal]
value = 15.0
label = "EPA MCL"
source = "https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations"
[standard.health]
value = 0.0
label = "EPA health goal (MCLG)"
source = "https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations"

[[standard]]
id = "tthm"
name = "Total Trihalomethanes (TTHM)"
unit = "ppb"
why_gap = "Regulated as a four-compound disinfection byproduct group at 80 ppb even though individual compounds (like bromodichloromethane and bromoform) carry an EPA health goal of 0 ppb."
health_note = "No single group MCLG; individual THM compounds carry EPA MCLGs down to 0 ppb."
[standard.legal]
value = 80.0
label = "EPA MCL (LRAA)"
source = "https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations"

[[standard]]
id = "haa5"
name = "Haloacetic Acids (HAA5)"
unit = "ppb"
why_gap = "Regulated as a five-compound disinfection byproduct group at 60 ppb even though dichloroacetic acid has an EPA health goal of 0 ppb."
health_note = "No single group MCLG; dichloroacetic acid carries an EPA MCLG of 0 ppb."
[standard.legal]
value = 60.0
label = "EPA MCL (LRAA)"
source = "https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations"
"#
    )
}

fn render_fixes_toml(spec: &InitSpec) -> String {
    let state = toml_escape(&spec.name);
    format!(
        r#"# {state} drinking water: treatment fixes, tradeoffs, and local project costs.
#
# Pre-populated with physics-based treatment, pipe, source, and home fixes.
# Append real `[[project]]` anchors once cities are added under `data/cities/`.

[[fix]]
id = "lead_line_replacement"
name = "Full lead service line replacement"
scale = "pipe"
addresses = ["lead"]
cost_low = 10000
cost_high = 15000
cost_unit = "per service line"
years_low = 5
years_high = 10
tradeoffs = "Permanently removes buried lead pipes, but does not remove indoor lead solder/brass fixtures and requires property-owner consent and street excavation."
source = "https://www.epa.gov/ground-water-and-drinking-water/lead-and-copper-rule-improvements"

[[fix]]
id = "corrosion_control"
name = "Corrosion control treatment (orthophosphate / pH)"
scale = "plant"
addresses = ["lead", "copper"]
cost_low = 1
cost_high = 5
cost_unit = "per person/yr (est.)"
years_low = 1
years_high = 2
tradeoffs = "Coats pipes to reduce leaching quickly, but leaves lead pipes in the ground and adds phosphorus to wastewater."
source = "https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations"

[[fix]]
id = "gac_filtration"
name = "Granular Activated Carbon (GAC) plant"
scale = "plant"
addresses = ["pfoa", "pfos", "pfhxs", "tthm", "haa5"]
cost_low = 1000
cost_high = 4500
cost_unit = "per person capex"
years_low = 3
years_high = 5
tradeoffs = "EPA Best Available Technology for PFAS and DBP precursors, but does not remove nitrate, arsenic, radium, or manganese; spent media requires reactivation or disposal."
source = "https://www.epa.gov/system/files/documents/2024-04/pfas-npdwr_fact-sheet_treatment_4.8.24.pdf"

[[fix]]
id = "anion_ion_exchange"
name = "Anion exchange treatment"
scale = "plant"
addresses = ["pfoa", "pfos", "pfhxs", "nitrate", "arsenic"]
cost_low = 1500
cost_high = 3500
cost_unit = "per person capex"
years_low = 3
years_high = 5
tradeoffs = "Removes PFAS, nitrate, and arsenic in a compact footprint, but generates concentrated brine/resin waste requiring regulated disposal."
source = "https://www.epa.gov/system/files/documents/2024-04/pfas-npdwr_fact-sheet_treatment_4.8.24.pdf"

[[fix]]
id = "radium_softening_hmo"
name = "Radium removal (HMO media or cation softening)"
scale = "plant"
addresses = ["radium", "gross_alpha", "manganese"]
cost_low = 1000
cost_high = 3000
cost_unit = "per person capex"
years_low = 2
years_high = 4
tradeoffs = "Removes natural radium and alpha emitters from groundwater wells, but generates radioactive backwash residuals and (for salt softening) adds sodium/chloride."
source = "https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations"

[[fix]]
id = "iron_manganese_biofiltration"
name = "Oxidation and biological/gravity filtration"
scale = "plant"
addresses = ["manganese", "arsenic"]
cost_low = 1500
cost_high = 2500
cost_unit = "per person capex"
years_low = 2
years_high = 4
tradeoffs = "Removes iron, manganese, and co-precipitated arsenic without adding sodium, but does not remove PFAS, nitrate, or radium."
source = "https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations"

[[fix]]
id = "centralized_ro"
name = "Centralized Reverse Osmosis (RO) plant"
scale = "plant"
addresses = ["pfoa", "pfos", "pfhxs", "nitrate", "arsenic", "radium", "gross_alpha", "manganese", "tthm", "haa5"]
cost_low = 2500
cost_high = 5000
cost_unit = "per person capex (est.)"
years_low = 4
years_high = 7
tradeoffs = "Broad-spectrum removal of nearly all dissolved contaminants, but energy-intensive and rejects 15–25% of inflow as concentrated brine that inland utilities must dispose of carefully."
source = "https://www.epa.gov/system/files/documents/2024-04/pfas-npdwr_fact-sheet_treatment_4.8.24.pdf"

[[fix]]
id = "source_protection"
name = "Watershed, recharge & source protection"
scale = "source"
addresses = ["nitrate"]
cost_low = 50
cost_high = 300
cost_unit = "per person over 10 yrs (est.)"
years_low = 5
years_high = 15
tradeoffs = "Cuts upstream pollution before treatment is needed, but takes years to decades to improve deep aquifers and requires multi-agency coordination."
source = "https://www.epa.gov/sourcewaterprotection"

[[fix]]
id = "pou_reverse_osmosis"
name = "Under-sink Reverse Osmosis (NSF/ANSI 58)"
scale = "home"
addresses = ["lead", "copper", "pfoa", "pfos", "pfhxs", "manganese", "arsenic", "radium", "gross_alpha", "nitrate", "tthm", "haa5"]
cost_low = 300
cost_high = 800
cost_unit = "per home upfront (+$100–$200/yr)"
years_low = 0.0
years_high = 0.1
tradeoffs = "Immediate point-of-use drinking/cooking protection, but shifts maintenance cost onto households (leaving out renters) and wastes reject water."
source = "https://www.epa.gov/water-research/point-use-and-point-entry-treatment-drinking-water"

[[fix]]
id = "pou_nsf53_carbon"
name = "Certified carbon filter (NSF/ANSI 53)"
scale = "home"
addresses = ["lead", "pfoa", "pfos", "pfhxs", "tthm", "haa5"]
cost_low = 50
cost_high = 250
cost_unit = "per home upfront (+$60–$150/yr)"
years_low = 0.0
years_high = 0.1
tradeoffs = "Affordable interim tap protection for lead and PFAS when certified to NSF/ANSI 53, but does not remove nitrate, arsenic, or radium and fails if cartridges are not replaced on schedule."
source = "https://www.epa.gov/water-research/point-use-and-point-entry-treatment-drinking-water"

# --------------------------------------------------------- State project anchors
# Add real capital projects here once matching cities exist in `data/cities/`:
#
# [[project]]
# id = "example_pfas_plant"
# city = "{city_id}"
# name = "Example PFAS Treatment Plant"
# fixes = ["gac_filtration"]
# cost_million_low = 50.0
# cost_million_high = 65.0
# target_year = 2028
# status = "design"
# funding = "DWSRF loan + local water rates"
# source = "https://example.gov/water-project"
"#,
        city_id = toml_escape(&spec.flagship_city_id),
    )
}

fn render_governance_toml(spec: &InitSpec) -> String {
    let state_id = toml_escape(&spec.id);
    let state_name = toml_escape(&spec.name);
    let agency_name = spec
        .health_agency
        .as_deref()
        .map(toml_escape)
        .unwrap_or_else(|| format!("{state_name} Drinking Water Primacy Agency"));
    format!(
        r#"# {state_name} water: governance, funding streams, and structural seams.
#
# Pre-populated with global benchmark water authorities (Israel, Singapore,
# Netherlands, Denmark) plus starter state placeholders. Replace the starter
# state bodies, SRF funding streams, and seams with {state_name}'s real
# agencies, annual SRF/grant numbers, and statutory levers.

# ----------------------------------------------------------------- State bodies

[[body]]
id = "state_primacy_agency"
jurisdiction = "{state_id}"
name = "{agency_name}"
role = "regulator"
owns = "Enforces federal Safe Drinking Water Act rules for public water systems and ranks drinking-water infrastructure projects (replace with exact {state_name} agency scope)."
cannot_do = "Cannot enforce federal limits on private domestic wells and does not directly own or operate municipal water plants (replace with exact {state_name} statutory limits)."
source = "https://www.epa.gov/dwreginfo/primacy-enforcement-responsibility-public-water-systems"

[[body]]
id = "local_utilities"
jurisdiction = "{state_id}"
name = "{state_name} Local Public Water Systems"
role = "operator"
owns = "Municipal utilities and water districts drill wells, operate treatment plants, maintain distribution pipes, set water rates, and repay capital debt."
cannot_do = "Small and mid-size utilities lack regional economies of scale and cannot directly regulate upstream pollution or regional groundwater pumping."
source = "https://www.epa.gov/ground-water-and-drinking-water/safe-drinking-water-information-system-sdwis-federal-reporting"

# ------------------------------------------------------------ Global benchmarks

[[body]]
id = "israel_water_authority"
jurisdiction = "israel"
name = "Israel Water Authority"
role = "regulator"
owns = "Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations."
cannot_do = "Relies on coastal Mediterranean desalination access that landlocked states do not share."
source = "https://documents1.worldbank.org/curated/en/657531504204943236/pdf/Water-management-in-Israel-key-innovations-and-lessons-learned-for-water-scarce-countries.pdf"

[[body]]
id = "israel_mekorot"
jurisdiction = "israel"
name = "Mekorot (Israel National Water Company)"
role = "operator"
owns = "National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations."
cannot_do = "Operates bulk supply rather than local household service lines."
source = "https://library.mevaker.gov.il/sites/DigitalLibrary/Documents/2024/2024.01-74A/EN/2024-74A-305-Water-Taagid-Taktzir-EN.pdf"

[[body]]
id = "singapore_pub"
jurisdiction = "singapore"
name = "PUB, Singapore's National Water Agency"
role = "operator"
owns = "Single national statutory board running the entire water loop—catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs."
cannot_do = "Operates in a dense island city-state with sea outfall for brine."
source = "https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf"

[[body]]
id = "nl_drinking_water_companies"
jurisdiction = "netherlands"
name = "10 Dutch Public Regional Drinking Water Companies (Vewin)"
role = "operator"
owns = "Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs."
cannot_do = "Do not directly regulate upstream farm runoff or industrial PFAS discharges."
source = "https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf"

[[body]]
id = "nl_ilt"
jurisdiction = "netherlands"
name = "Human Environment and Transport Inspectorate (ILT, Netherlands)"
role = "regulator"
owns = "National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities."
cannot_do = "Cannot directly remediate indoor private plumbing or transboundary river inflows."
source = "https://www.ilent.nl/documenten/drinkwater/drinkwater/rapporten/drinkwaterkwaliteit-2025"

[[body]]
id = "dk_waterworks_framework"
jurisdiction = "denmark"
name = "Danish Waterworks & National Groundwater Framework (DANVA / GEUS)"
role = "operator"
owns = "Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax."
cannot_do = "Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate."
source = "https://www.danva.dk/vandital"

# -------------------------------------------------------------- Funding streams
# Starter placeholder uses `mechanism = "rates"` (no guessed numbers). Add real
# DWSRF, CWSRF, state grant, and one-time IIJA streams with sourced $M figures.

[[funding_stream]]
id = "local_utility_rates"
name = "{state_name} Local Water Rates & Municipal Bonds (Placeholder)"
administrator = "local_utilities"
scope = "infrastructure"
mechanism = "rates"
cadence = "recurring"
eligible_fixes = ["lead_line_replacement", "corrosion_control", "gac_filtration", "anion_ion_exchange", "radium_softening_hmo", "iron_manganese_biofiltration", "centralized_ro", "source_protection"]
bottleneck = "Local ratepayers ultimately carry capital costs not covered by state grants; replace/expand this section with {state_name}'s real DWSRF, CWSRF, and state grant annual capacities."
source = "https://www.epa.gov/dwsrf"

# ------------------------------------------------------------- Structural seams

[[seam]]
id = "federal_floor_vs_health_bar"
title = "Federal legal floor allows tap levels above EPA's own health goals"
bodies = ["state_primacy_agency", "local_utilities"]
metrics = ["meets_standards", "lead_lines", "pfas"]
standards = ["lead", "pfoa", "arsenic", "manganese"]
fixes = ["lead_line_replacement", "gac_filtration"]
cities = []
what_drops = "A utility can report 100% federal compliance while still delivering lead below the 15 ppb action level, arsenic up to 10 ppb, or unregulated manganese above health guidance."
state_lever = "Adopt state health-based MCLs (where stricter than EPA) and publish annual utility scorecards against health goals, not just federal minimums (tailor to {state_name} statutes)."
benchmark_contrast = "The Netherlands enforces a 5 ppb lead bar and Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across public systems."
source = "https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations"
"#
    )
}

fn render_cities_readme(spec: &InitSpec) -> String {
    format!(
        "Add one `.toml` file per city Consumer Confidence Report (CCR) in this folder.\n\
         Example: `data/cities/{}.toml`\n\n\
         id = \"{}\"\n\
         name = \"{}\"\n\
         utility = \"City Water Utility\"\n\
         pwsid = \"{}0000000\"\n\
         population = 100000\n\
         source_water = \"Surface water / groundwater\"\n\
         year = 2025\n\
         source = \"https://example.gov/ccr-2025.pdf\"\n\n\
         [[reading]]\n\
         standard = \"lead\"\n\
         value = 2.0\n\
         unit = \"ppb\"\n\
         basis = \"90th percentile\"\n",
        spec.flagship_city_id, spec.flagship_city_id, spec.flagship_city, spec.short_name,
    )
}
