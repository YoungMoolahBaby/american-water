# Notes for AI agents (Claude, Gemini) working on american-water

Both Claude Code and Gemini CLI may work on this repo, one after the other.
Read `git log` and `data/scorecard.toml` before changing anything; the other
agent may have moved things since your last session.

## What this is

Jon wants Minnesota's water—starting with the St. Paul metro area—brought to
global best-in-class (starting with Israel and Singapore, expanded with
cold-climate peers like the Netherlands and Denmark, and extensible to more).
He wants to fix everything, not one problem, so the scorecard and website come
first and decide where to dig.

All Rust. The root `american-water` crate stays lightweight (`serde` + `toml` only)
for fast scorecard/site builds (`default-members = ["."]`). Physical and
cost-optimization models using `cortenforge` live as isolated Cargo workspace
members under `models/` (starting with `models/interconnect`), exporting
verified snapshots to `data/` so `docs/` and `site/` stay zero-drift.

## Layout

- `data/profile.toml` + `src/profile.rs` + `src/workspace.rs` + `src/template.rs`:
  state profile schema (`JurisdictionKind`: `State`, `Territory`, `TribalOverlay`),
  dynamic 4-layer `PyramidTier` (`L1Baseline`..`L4Blueprint`),
  shared multi-state workspace loader/cross-validator, and starter generator
  (`american-water init`). All 53 U.S. jurisdictions (50 states + D.C. & Puerto
  Rico + non-double-counted **Tribal Nations Federal Overlay** at
  `states/tribal_nations/`, 748 active Tribal CWS, $4.07B separate EPA 7th
  DWINSA need) have graduated to **100% L4 Engineering Blueprint** (**53/53**:
  all 50 states, D.C., Puerto Rico & Indian Country / Tribal Nations; 277
  flagship utilities / 103.8M residents + all 3,221 U.S. counties/municipios,
  10 Tribal primacy regions & 49,213 active CWS with SDWIS violation causes via
  `data/counties.toml` / `states/*/data/counties.toml`)
  and build into one unified pyramid site (`site/index.html` with interactive
  52-tile U.S. SVG map, National L4 Blueprint Rollup, National Comparison &
  Funding Allocator, Search All 3,221 Counties + 10 Tribal Regions via
  `site/counties_index.json`, National L3.5 Regionalization Backbone, Tribal
  Nations spotlight, & 277-utility tap explorer, plus `site/<id>/index.html` &
  lazy-loaded `site/<id>/counties.json` for all 53/53 jurisdictions sharing
  root `style.css`/`app.js`/`explorer.wasm`).
- `models/corridor_engine`: consolidated zero-leakage CortenForge (`0.10.0`)
  L4 engine housing **all 52 non-Minnesota jurisdictions (102 corridors)** inside
  an **8-crate Cargo workspace** (root + 5 flagship Minnesota crates +
  `models/corridor_engine` + `models/explorer_wasm`):
  - `src/bespoke/` (30 verbatim bespoke Priority #1–#15 physics engines: WV..CO)
  - `src/coupled.rs` (4 dedicated coupled first-principles engines: Puerto Rico
    65% NRW → flow/TTHM/72-hr LUMA hurricane grid, Oahu Ghyben-Herzberg
    basal-lens saltwater upconing + `$0.30/kWh` desal, Neighbor Islands
    Lahaina-scale wildfire fire-flow PSI + Act 125 cesspools, and Tribal SW
    `$130/kgal` water-hauling economics + Hopi GFO arsenic + Pala IX nitrate)
  - `src/archetypes.rs` (68 corridors across 4 domain-dispatched archetypes with
    real contaminant-specific kinetics — UV-AOP strictly for 1,4-Dioxane/PFHxS,
    Anion-Exchange IX for Nitrate, Ferric-Oxide GFO for Arsenic, Block
    LSLR+OCCT for Lead, Greensand/Oxidation Biofilter for Manganese, Enhanced
    Coagulation for DBP/TTHM/HAA5, and Brackish RO Salt Rejection for TDS —
    guarded by automated zero-`"Eq"` and zero-misapplied-UV-AOP regression tests).
- `data/scorecard.toml`: `[[benchmark]]` global peer registry plus one
  `[[metric]]` per measure, with `[metric.benchmarks.<id>]` tables. Each
  reading has value, low, high, year, conf, source. A reading with no value
  means "looked, found no number" and its note says what was found.
- `data/standards.toml` and `data/cities/*.toml`: legal bar vs. health bar for
  14 Minnesota drinking-water hazards, `[[global_benchmark]]` St. Paul Metro
  vs. global best-in-class rows, plus 16 Twin Cities metro utility tap checks
  (~1.46 million residents).
- `data/fixes.toml`: treatment/pipe/home fixes and real Minnesota project cost
  anchors, auto-matched against each city's open gaps.
- `data/regional.toml`: core regional surface-water hubs (SPRWS McCarrons,
  Minneapolis Water Works) and 4 real Twin Cities / East Metro standalone vs.
  regionalization engineering case studies with CortenForge modeling hooks.
- `data/governance.toml`: Minnesota water bodies vs. global benchmarks, funding
  streams (separating grants, repayable loans, watershed funds, and one-time
  pots), and structural seams anchored to real cities and policy levers.
- `src/lib.rs`, `src/standards.rs`, `src/fixes.rs`, `src/regional.rs`,
  `src/governance.rs`, `src/workspace.rs`, and `src/site/{mod.rs, triage.rs,
  directory.rs, views.rs, charts.rs, assets/{style.css, app.js}}`: parse,
  validate, cross-check, evaluate, and render Markdown pages and the unified
  53-jurisdiction static website. `src/main.rs`: thin CLI entrypoint (`check`,
  `report`, `site`, `verify`, `audit`, `init`).
- `docs/SCORECARD.md`, `docs/STANDARDS.md`, `docs/FIXES.md`, `docs/REGIONAL.md`,
  `docs/GOVERNANCE.md`, `docs/BLUEPRINT.md`, `states/*/docs/*.md`, and
  `site/{index.html,states.html,style.css,app.js,<state>/index.html}`: written
  by the program. Never edit by hand.
- `tests/scorecard.rs`: 41 root tests (**167 workspace tests** total across all
  CortenForge models + `models/corridor_engine` + WASM ABI/corridor checks +
  pure-Rust 55-JSON RFC-8259 & `app.js` runtime contract gate + 277-city
  SDWIS/UCMR 5 cross-check + 53-jurisdiction directory, U.S. tile map, National
  L4 Rollup, 3,221-county / 10-Tribal-region / 34,877-ZIP / 49,213-CWS index &
  per-jurisdiction JSON, 52/52 ATTAINS + 53/53 FY26 SRF + 53/53 project-anchor
  + 100% UCMR 5 PFAS/Lithium + structured SDWIS health-violation validation,
  and workspace cross-validation).
- `.cargo/config.toml` is gitignored and sends build output to
  `D:/cargo-target/american-water` (C: is nearly full). Keep it that way.

## Commands

```
cargo run -- check     # list problems in the data
cargo run -- report    # check, then rewrite docs/*.md
cargo run -- site      # check, then rewrite site/{index.html,style.css,app.js}
cargo run -- verify    # check, and fail if docs/ or site/ are out of date
cargo run -- audit     # list remaining weak spots in the data
cargo test
cargo clippy --all-targets
```

After any change to the TOML, run `report` and `site` and commit the updated
`docs/` and `site/` files with it.

## Rules for the numbers

- Every value needs a source link Jon can open, a year, a range and a
  confidence. `check` enforces this.
- Prefer the agency's own document over a news report. Mark news and advocacy
  figures `conf = "low"` and say who the figure comes from in the note.
- Never fill a gap with a guess. Leave the value out and write what you found.
  If a range end is a guess, say so in the note.
- When Israel and Singapore measure something differently, say so in that
  reading's note ("A different measure: ...").
- A target taken from Israel or Singapore must equal that country's value;
  `check` enforces this.
- Notes are for Jon: plain words, short sentences, no jargon.

## Where things stand (2026-12-24)

18 measures: 0 at level, 11 behind, 3 not measured, 4 with no target yet.
Global benchmarks tracked: Israel, Singapore, Netherlands, Denmark.

- Leaks are close on average (6.6% vs. Netherlands' cold-climate 6.5% and
  Denmark's 6.9%), but the tail is weak: 4 in 10 large utilities miss the
  state's 10% goal and a third did not report believable numbers.
- Home water use is 208 L/day vs. Denmark's 97 L/day and Netherlands' 123 L/day.
- Safe drinking water is the gap: about 100,000 lead lines, 265,000 people on
  systems that tested over the PFAS limits, 1 in 10 on public water above the
  manganese guidance for infants, 1.2 million on private wells nobody must
  test. Even St. Paul (passing EPA rules) fails the Dutch 5 ppb lead bar and
  Denmark's 2 ppt sum-of-4-PFAS legal limit.
- Seven state and regional bodies and 965 community systems share the job;
  Israel and Singapore have one agency each; the Netherlands consolidated >200
  local utilities down to 10 regional public companies.
- $16.9 billion of work needed over 20 years ($845M/yr) vs. $50M–$100M/yr in
  recurring state grants.

## Still weak, in order of use

1. `wastewater_reuse`, `wells_nitrate`, `weather_proof_supply`: no statewide
   Minnesota number at all.
2. `impaired_waters` (56%): sourced from MPCA/MDA's September 2025 five-year
   assessment ("about 56%"), paired with exact August 2026 counts from
   `wq-iw1-85.xlsx` (3,998 unique impaired waters, 6,518 impairments), but
   neither file prints the unimpaired assessed denominator.
3. `home_use`: Minnesota's 55 gallons is 2018 data (2020 report shows only an
   unlabeled chart; 2025 EQB Appendix C adds only the 83% share under 75 gal).
   Israel's 152 L is 2020 CBS household data via the Jerusalem Institute.
4. Six rows have no target yet: `private_well_people`, `wells_arsenic`,
   `weather_proof_supply`, `wastewater_reuse`, `water_systems`, `funding_need`.

## Getting at sources

- `health.state.mn.us`, `www2cdn.web.health.state.mn.us`, and `health.mn.gov`
  answer 403 to automated fetches. `pca.state.mn.us` shows a bot check.
  `gisdata.mn.gov` is a JavaScript app with no plain download links. Web search
  still returns snippets from them. For the full tables, ask Jon to download
  the file in a browser (though MDH's PFAS dashboard is backed by the public
  ArcGIS REST layer `PFAS_Unified_Feature_Layer` on `services1.arcgis.com`,
  which fetches cleanly).
- These fetched fine: `lrl.mn.gov` (legislative reports),
  `files.dnr.state.mn.us`, `epa.gov`, `pub.gov.sg`, `cbs.gov.il`,
  `library.mevaker.gov.il`, `eqb.state.mn.us`, `mprnews.org`.
- PDFs: `pdftotext -layout file.pdf out.txt` works in Git Bash. It scrambles
  the columns of wide tables. Check any row you read against its row total;
  the EPA clean-water figure for Minnesota was recovered that way.
- There is no Python on the Git Bash path on this PC.

## Working with Jon

- Short answers first: two or three plain sentences and one question. Give
  depth when he asks for it.
- Commit only when he says so. Push only when he says so. The remote is the
  GitHub repo YoungMoolahBaby/american-water.
- Say plainly when a number or an idea does not hold up. He wants that.
- Israel and Singapore are short of water and Minnesota is not. Their numbers
  are fair targets for leaks, home use and who is in charge. They may be the
  wrong target for reuse and desalination; the notes in the TOML say so. Do
  not paper over this.

## Status

All 50 U.S. states, D.C., Puerto Rico, and the Indian Country / Tribal Nations Federal Overlay (**53/53 = 100% L4 Engineering Blueprints nationwide**, 277 utilities / 103.8M residents, 72 regional hubs) plus the shared `models/corridor_engine` CortenForge crate (102 non-MN corridors across bespoke, coupled, and 4 domain-dispatched archetypes), National L4 Rollup on `site/index.html`, structured SDWIS health-violation schema, pure-Rust JS/JSON/WASM ABI runtime contract gate, and workspace cross-validator are complete and verified (**167/167 workspace tests passing**, **107 CortenForge models**, **992/992 Goodhart Gate checks**, zero clippy warnings):
1. Statewide scorecard vs. Israel, Singapore, Netherlands, Denmark (`docs/SCORECARD.md`)
2. Legal-bar vs. health-bar standards, St. Paul vs. global best-in-class, St. Paul (SPRWS) Goodhart-gated global-best-in-class upgrade model (`models/st_paul_upgrade` -> `data/st_paul_upgrade_model.toml`, View 2 of `site/index.html`), & 16-city Twin Cities tap checks (~1.46M people) (`docs/STANDARDS.md`)
3. Fixes, tradeoffs, and 20 real Minnesota project cost anchors (`docs/FIXES.md`)
4. All 4 Twin Cities regionalization vs. standalone corridors modeled in CortenForge with independent Goodhart gates and inline SVG visuals: South St. Paul <-> SPRWS (`models/interconnect`), East Metro 3M 5-city backbone (`models/east_metro`), Northeast Metro / White Bear Lake aquifer recovery (`models/northeast_metro`), and Non-Settlement hybrid RO/GAC brine minimization & joint powers (`models/joint_powers`) (`docs/REGIONAL.md`, View 3 of `site/index.html`)
5. Governance, honest funding math, and 7 structural seams (`docs/GOVERNANCE.md`)
6. Actionable 10-year **Twin Cities Regional Water Blueprint** (`data/blueprint.toml` -> `docs/BLUEPRINT.md`, View 5 of `site/index.html`) proving simultaneous McCarrons Triad fit (`31.7/44 MGD` avg, `37.6/42 MGD` peak across 725,763 residents; 950,398 total metro reach), `$222M–$323M` net avoided capital (`$298M–$399M` gross minus `$75.8M` shared peak expansion), and exact board/legislative levers
7. Interactive 7-view static website (`site/index.html` + `site/counties_index.json` + `site/zips_index.json` + 53/53 lazy-loaded `site/<id>/counties.json` files covering 3,221 counties, 10 Tribal regions, 34,877 ZIPs & 49,213 active CWS with violation causes, open violations, MCL peaks, LSL notices, formal enforcement orders, Tier-1 acute notices, UCMR 5 PFAS/Lithium, interconnects, survey deficiencies, private wells & Census MHI/DAC, plus one-click CSV exports & Print-to-PDF board briefings) + zero-JS-toolchain Rust->WASM live sandbox (`models/explorer_wasm` -> `site/explorer.wasm`, ~676 KB, zero host imports) running **all 107 L4 models, all 992 Goodhart Gate checks, & 10-check `eval_county_screening_v3` across all 53/53 U.S. jurisdictions** live in `<1 ms` and deployed via GitHub Pages (with full `cargo test --workspace` + `clippy` CI gate)
