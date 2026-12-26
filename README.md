# american-water

**American Water** is a zero-drift Rust drinking-water scorecard and national
pyramid—anchored by Minnesota's flagship **L4 Blueprint & Live WASM Sandbox**,
extending across **all 50 U.S. states, D.C., and Puerto Rico** (52 core
jurisdictions) plus a dedicated **Tribal Nations (Indian Country) Federal
Overlay** (**277 utilities / 103.8 million residents**) measured against global
best-in-class peers (Israel, Singapore, the Netherlands, and Denmark). The goal
is to find where U.S. water systems are actually behind on primary federal and
state data, then engineer honest plans to close each gap.

The interactive static website is generated directly from validated TOML packs
into [site/index.html](site/index.html) (American Water — Interactive U.S. Tile
Map for all 50 states, D.C., and Puerto Rico, Indian Country / Tribal Nations
Federal Overlay spotlight, 6-Pillar Priority Triage, and National 277-Utility
Tap Explorer) and [site/minnesota/index.html](site/minnesota/index.html)
(Minnesota L4 Blueprint & Live WASM Sandbox, alongside all 51 other core
jurisdictions at `site/<id>/index.html` and Tribal Nations at
`site/tribal_nations/index.html`) via `cargo run -- site` and deployed live at
https://youngmoolahbaby.github.io/american-water/. The generated Markdown
reports are in [docs/SCORECARD.md](docs/SCORECARD.md),
[docs/STANDARDS.md](docs/STANDARDS.md), [docs/FIXES.md](docs/FIXES.md),
[docs/REGIONAL.md](docs/REGIONAL.md), [docs/GOVERNANCE.md](docs/GOVERNANCE.md),
[docs/BLUEPRINT.md](docs/BLUEPRINT.md), and `states/<id>/docs/*.md`.

## How it works

- `data/profile.toml` + `src/profile.rs` + `src/workspace.rs`: jurisdiction
  metadata, uniform 6-pillar federal triage schema, and shared multi-state
  loader/validator. Minnesota sits at the **L4 · Blueprint & WASM** apex while
  all 51 other tracked U.S. jurisdictions (49 states + D.C. & Puerto Rico) live
  under `states/<id>/` at **L3 · Metro Taps** (each with primary EPA SDWIS
  lead/violations, EPA UCMR 5 July 2026 PFAS, EPA 7th DWINSA + Sept 2025
  lead-line projections, 2022 CWNS, USGS water use, Census Vintage 2025
  population, agencies, and structural seams).
- `src/site/{mod.rs, triage.rs, directory.rs, views.rs, charts.rs}` +
  `src/site/assets/{style.css, app.js}`: modular pure-Rust static site generator
  rendering the 52-tile U.S. Map, Tribal Nations spotlight, & 277-Utility Tap
  Explorer (`site/index.html`), Minnesota's flagship L4 Blueprint
  (`site/minnesota/index.html`), and every other jurisdiction page
  (`site/<id>/index.html`) with live national priority rank context and shared
  root assets.
- `data/scorecard.toml` holds the global `[[benchmark]]` registry and every
  statewide measure: a value, a low/high range, the year, a confidence and a
  source link.
- `data/standards.toml` compares what Minnesota cities must meet legally against
  health-based goals plus global best-in-class tap standards, and
  `data/cities/*.toml` checks individual city water reports against both bars.
- `data/fixes.toml` catalogs treatment/pipe/home fixes and real Minnesota
  project costs, auto-matched to each city's open gaps.
- `data/regional.toml` compares core Twin Cities river hubs (St. Paul McCarrons
  and Minneapolis Columbia Heights) against tracked standalone suburban plants
  and real Minnesota regionalization studies.
- `models/interconnect`, `models/east_metro`, `models/northeast_metro`,
  `models/joint_powers`, and `models/st_paul_upgrade` are isolated Cargo
  workspace members using `cortenforge 0.10.0` (`sim` feature) for
  Goodhart-gated hydraulic, aquifer-recovery, hybrid RO/GAC brine-minimization,
  St. Paul global-best-in-class modernization, and 20-year lifecycle NPV
  co-design, exporting verified snapshots to `data/*_model.toml` so the root
  `american-water` crate stays lightweight (`serde` + `toml` only).
- `data/governance.toml` maps Minnesota's agencies vs. global benchmarks,
  separates grants from loans and watershed money from pipes/plants, and ties
  each structural seam to real cities and concrete Minnesota policy levers.
- `cargo run -- check` reads the data files and lists any problems (a number
  without a source, a value outside its range, mismatched units, uncovered
  hazards, or a target that does not match the country it claims to come from).
- `data/blueprint.toml` ties the 16-city tap data, all five CortenForge models,
  and direct Live WASM Sandbox scenarios into a validated 6-pillar, 10-year
  Twin Cities action plan (`docs/BLUEPRINT.md` and the **Blueprint** tab).
- `cargo run -- init <dir> --id <id> --name "<Name>" [--climate arid|water_rich|mixed]`
  bootstraps a brand-new state pack pre-populated with U.S. federal EPA
  standards, global benchmarks, treatment technologies, and global governance peers.
- `cargo run -- report` checks all states (root + `states/*/`), then writes
  `docs/*.md` and `states/<id>/docs/*.md`.
- `cargo run -- site` checks all 52 jurisdictions, then writes the unified
  pyramid static website (the sortable 50-State + D.C. & PR Map & Directory at
  `site/index.html`, plus all 52 jurisdictions symmetrically at
  `site/<id>/index.html` including Minnesota's L4 apex at
  `site/minnesota/index.html`, sharing root `style.css`/`app.js`/`explorer.wasm`,
  with a compact dropdown switcher and live L1–L4 pyramid depth indicator on
  every page).
- `cargo run -- verify` checks all states and fails if any generated docs or
  `site/` files are out of date.
- `cargo run -- audit` lists remaining weak spots across every state pack
  (unmeasured rows, missing targets, low confidence, Wikipedia sources, missing
  benchmarks).
- `models/explorer_wasm` compiles all five model crates' exact physics and
  Goodhart Gate auditors into a ~112 KB zero-JS-toolchain WebAssembly binary
  (`site/explorer.wasm`) powering the interactive **Live Sandbox** tab in
  `site/minnesota/index.html` (`<1 ms` per slider change, zero Rust↔JS drift).
- `cargo test --workspace` runs all 70 tests (39 root + 8 interconnect + 5 east_metro + 5 northeast_metro + 5 joint_powers + 5 st_paul_upgrade + 3 explorer_wasm).

To change any figure, edit the TOML file and run `report` and `site`. Never
edit `docs/*.md` or `site/*` by hand.

## What it shows so far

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
- MPCA's impaired-waters workbook does not include unimpaired assessed waters
  to give the exact denominator behind "about 56%", and Minnesota's residential
  water-use average (55 gallons) is still 2018 data.
- Wastewater reuse, private-well nitrate and weather-proof supply still have
  no statewide Minnesota number.

## Next

All 50 U.S. states, Washington, D.C., and Puerto Rico (52 core jurisdictions)
plus the **Tribal Nations (Indian Country) Federal Overlay** (748 active Tribal
CWS / $4.07B separate EPA 7th DWINSA need, tracked without double-counting) have
graduated to L3 Metro Taps or L4 Blueprint (Minnesota), totaling **277
utilities / 103.8M residents**, **52/52** EPA ATTAINS impaired-waters readings,
**53/53** FY 2026 EPA DWSRF/CWSRF/IIJA funding stacks, **94 verified real-world
capital projects ($65B–$78B)** across all **53/53** jurisdictions, **277/277**
UCMR 5 PFAS tap checks, and **63/63** structured EPA SDWIS post-2020 health
violation dossiers. Next up: building L3.5 regional hub/corridor maps
(`regional.toml`) and Goodhart-gated L4 engineering blueprints for the highest-
priority triage states (starting with #1 West Virginia, #2 Louisiana, and #3 New
Jersey).
