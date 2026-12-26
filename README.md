# american-water

**American Water** is a zero-drift Rust drinking-water scorecard and national
engineering pyramid spanning **all 53 U.S. jurisdictions**—**all 50 U.S. states,
D.C., and Puerto Rico** (52 core jurisdictions) plus a non-double-counted
**Tribal Nations (Indian Country) Federal Overlay**—covering **277 flagship
utilities (103.8 million residents)**, **all 3,221 U.S. counties/municipios +
10 Tribal primacy regions and 49,213 active community water systems (99.996%
of U.S. CWS from EPA SDWIS 2026Q3 + UCMR 5 July 2026, with per-utility
health-violation contaminant causes)**, **107 CortenForge Goodhart-gated L4
models** (**992/992 checks**), and **live Rust→WebAssembly interactive sliders
on every jurisdiction, county, and Tribal region**, measured against global
best-in-class peers (Israel, Singapore, the Netherlands, and Denmark).

The interactive static website is generated directly from validated TOML packs
into [site/index.html](site/index.html) (American Water — Interactive 52-Tile
U.S. Map, National L4 Blueprint Rollup, National Comparison & Federal Funding
Allocator, Search All 3,221 Counties + 10 Tribal Regions
(`site/counties_index.json`), National L3.5 Regionalization Backbone, Tribal
Nations spotlight, 6-Pillar Priority Triage, and 277-Utility Tap Explorer) and
symmetrically at `site/<id>/index.html` (+ lazy-loaded `site/<id>/counties.json`
for all 53/53 jurisdictions) for all 53 jurisdictions (including Minnesota's
flagship apex at
[site/minnesota/index.html](site/minnesota/index.html) and Indian Country at
[site/tribal_nations/index.html](site/tribal_nations/index.html)) via
`cargo run -- site` and deployed live at
https://youngmoolahbaby.github.io/american-water/. The generated Markdown
reports are in [docs/SCORECARD.md](docs/SCORECARD.md),
[docs/STANDARDS.md](docs/STANDARDS.md), [docs/FIXES.md](docs/FIXES.md),
[docs/REGIONAL.md](docs/REGIONAL.md), [docs/GOVERNANCE.md](docs/GOVERNANCE.md),
[docs/BLUEPRINT.md](docs/BLUEPRINT.md), and `states/<id>/docs/*.md`.

## How it works

- `data/profile.toml` + `src/profile.rs` + `src/workspace.rs`: jurisdiction
  metadata (`State`, `Territory`, `TribalOverlay`), uniform 6-pillar federal
  triage schema, and shared multi-state loader/cross-validator. **All 53/53
  jurisdictions** are at **L4 · Engineering Blueprint & Live WASM**, built from
  primary EPA SDWIS lead/violations, EPA UCMR 5 July 2026 PFAS, EPA 7th DWINSA
  + Sept 2025 lead-line projections, 2022 CWNS, EPA ATTAINS, FY26 EPA SRF
  allotments, USGS water use, Census Vintage 2025 population, state-specific
  MCLs, real project cost anchors (`>= 2` per jurisdiction; 134 nationwide),
  agencies, and structural seams (`>= 3` per jurisdiction).
- `src/site/{mod.rs, triage.rs, directory.rs, views.rs, charts.rs}` +
  `src/site/assets/{style.css, app.js}`: modular pure-Rust static site generator
  rendering the national hub (`site/index.html`) and all 53 jurisdiction pages
  (`site/<id>/index.html`) sharing root `style.css`/`app.js`/`explorer.wasm`.
- `data/scorecard.toml` holds the global `[[benchmark]]` registry and every
  statewide measure: a value, a low/high range, the year, a confidence and a
  primary source link (unmeasured values are left blank rather than guessed).
- `data/standards.toml` and `data/cities/*.toml` compare legal limits against
  health-based goals and global best-in-class bars across 277 utilities.
- `data/fixes.toml` catalogs treatment/pipe/home fixes and real project cost
  anchors auto-matched to each city's open gaps.
- `data/regional.toml` models regional hubs, standalone vs. regionalization
  corridors, and CortenForge engineering hooks across 72 regional hubs.
- **8-crate Cargo workspace** using `cortenforge 0.10.0` (`sim` feature) for
  Goodhart-gated hydraulic, treatment-kinetics, aquifer-recovery, hybrid
  RO/GAC, and 20-year lifecycle NPV co-design, while keeping the root
  `american-water` crate lightweight (`serde` + `toml` only):
  - 5 flagship Minnesota model crates: `models/st_paul_upgrade`,
    `models/interconnect`, `models/east_metro`, `models/northeast_metro`, and
    `models/joint_powers`.
  - `models/corridor_engine`: consolidated zero-leakage L4 engine covering all
    52 non-Minnesota jurisdictions (**102 corridors**: 30 bespoke Priority
    #1–#15 engines, 4 dedicated coupled engines for Puerto Rico PRASA, Oahu
    Red Hill basal-lens upconing, Hawaii Neighbor Islands wildfire/cesspool,
    and Southwest Tribal water-hauling/GFO/IX, plus 68 domain-dispatched
    archetype corridors).
  - `models/explorer_wasm`: compiles all **107 L4 models & 992 Goodhart Gate
    checks** plus 10-check county-level parametric screening
    (`eval_county_screening_v3`) into one standalone zero-host-import
    WebAssembly binary (`site/explorer.wasm`, ~676 KB) powering the interactive
    **Live Sandbox** tab on all 53 jurisdiction pages and **All Counties**
    screening across all 3,221 counties & 10 Tribal regions (`<1 ms` per slider
    change, zero Rust↔JS drift).
- `data/counties.toml` + `states/<id>/data/counties.toml` + `data/zips.tsv` +
  `src/counties.rs`: all-county, Tribal-region, ZIP-code & all-active-CWS
  granularity layer covering **3,221 U.S. counties, parishes, boroughs,
  independent cities, and PR municipios plus 10 Tribal primacy regions**,
  **49,213 active community water systems** (99.996% mapped, with SDWIS
  violation causes, **2,357** still-open/unresolved health-violation CWS &
  **2,186** measured MCL exceedance peaks, **12,304** formal EPA LSL notices,
  **4,009** Formal EPA/State Enforcement Orders & **1,296** Tier-1 Acute 24-hr
  notices, full UCMR 5 (**1,687** regulated PFAS > MCL, **3,166** unregulated
  short-chain PFAS & **3,409** Lithium >= 10 ppb EPA HRL), **11,104** permanent
  wholesale buyers / **4,594** regional hubs, **4,958** untreated-GW sources,
  and **8,813** latest-survey inspector Significant Deficiencies), **34,877
  5-digit ZIP codes** (Census 2020 ZCTAs + EPA SDWIS + Tribal overlays),
  **42.45M unregulated private-well residents** (USGS 2015
  `DOI: 10.5066/F7TB15V5`), and **3,221/3,221 county Median Household Income &
  poverty rates** (2024 Census SAIPE + 2024 ACS 5-Year; **1,136 DWSRF
  Disadvantaged Community counties + 10 Tribal regions** driving real `0.35%
  MHI` affordability caps inside `site/explorer.wasm`), plus one-click
  RFC-4180 CSV exports & Print-to-PDF board briefings, emitted to
  `site/counties_index.json`, `site/zips_index.json`, and lazy-loaded
  per-jurisdiction `site/<id>/counties.json` files (53/53).
- `data/governance.toml` maps agencies vs. global benchmarks, separates grants
  from repayable loans and watershed funds, and ties structural seams to real
  cities and policy levers.
- `data/blueprint.toml` ties city tap data, CortenForge models, and direct Live
  WASM Sandbox links into sequenced 10-year action blueprints for every
  jurisdiction.

## Commands

- `cargo run -- check` validates all 53 jurisdiction packs (missing sources,
  out-of-range values, unit mismatches, uncovered hazards, target drift, and
  cross-state consistency).
- `cargo run -- report` checks all 53 jurisdictions, then writes `docs/*.md`
  and `states/<id>/docs/*.md`.
- `cargo run -- site` checks all 53 jurisdictions, then writes the unified
  static website (`site/index.html` and `site/<id>/index.html` for all 53
  jurisdictions).
- `cargo run -- verify` checks all 53 jurisdictions and fails if any generated
  `docs/` or `site/` files are out of date.
- `cargo run -- audit` lists remaining weak spots across every jurisdiction
  (unmeasured rows, missing targets, low confidence, soft citations).
- `cargo run -- init <dir> --id <id> --name "<Name>" [--climate arid|water_rich|mixed]`
  bootstraps a new jurisdiction pack pre-populated with federal standards,
  global benchmarks, fixes, and governance peers.
- `cargo test --workspace` runs all **167 workspace tests** (41 root including
  pure-Rust 55-JSON RFC-8259 + JS/WASM ABI runtime contract gate & 277-city
  SDWIS/UCMR 5 cross-check + 93 corridor_engine + 8 interconnect + 5 east_metro
  + 5 northeast_metro + 5 joint_powers + 5 st_paul_upgrade + 5 explorer_wasm).

To change any figure, edit the TOML file and run `report` and `site`. Never
edit `docs/*.md` or `site/*` by hand.

## What Minnesota's flagship scorecard shows

18 measures: 0 at level, 11 behind, 3 not measured, 4 with no target yet.

- **Leaks look close on average, weak in the tail.** Minnesota's large utilities
  lose 6.6% overall—just behind the Netherlands' cold-climate 6.5% (and
  Denmark's 6.9%, enforced by a >10% leak tax)—but 4 in 10 large utilities miss
  Minnesota's own 10% goal and a third could not report believable numbers.
- **Safe drinking water is the gap.** About 100,000 lead lines, 265,000 people
  on systems that tested over the PFAS limits, 1 in 10 people on public water
  above the manganese guidance for infants, and 1.2 million people on private
  wells that nobody is required to test. Even St. Paul—passing every U.S.
  federal limit—fails the Netherlands' 5 ppb statutory lead bar and Denmark's
  2 ppt sum-of-4-PFAS legal limit.
- **Seven bodies and 965 community systems share the job.** Israel and
  Singapore have one national body each; the Netherlands consolidated >200
  local utilities down to 10 publicly owned regional companies.
- **Money.** Utilities report $16.9 billion of work needed over 20 years
  ($845M/yr) against $50M–$100M/yr in recurring state infrastructure grants.

## Honest limits

- Israel and Singapore are short of water. Minnesota is not. Their numbers are
  the right target for leaks, home use and who is in charge. They are not
  obviously the right target for reuse or desalination; the notes say so.
- Where federal or state agencies do not publish a statewide figure (for
  example, most states' weighted water-loss or wastewater-reuse percentages,
  or missing EPA SDWIS LCR lead submissions for several PRASA systems), values
  are left blank with an explicit note rather than guessed.
