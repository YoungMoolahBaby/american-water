# minnesota-water

A scorecard of Minnesota's water, measured against Israel and Singapore, the two
places that run water best. The goal is to find where Minnesota is actually
behind, then work on closing each gap.

The scorecard is in [docs/SCORECARD.md](docs/SCORECARD.md). The legal-bar vs.
health-bar comparison (and 7-city East/North Metro tap checks) is in
[docs/STANDARDS.md](docs/STANDARDS.md). Fixes, real Minnesota project costs, and
per-city gap plans are in [docs/FIXES.md](docs/FIXES.md). Governance, honest
capital funding math, and structural seams are in
[docs/GOVERNANCE.md](docs/GOVERNANCE.md).

## How it works

- `data/scorecard.toml` holds every statewide measure: a value, a low/high
  range, the year, a confidence and a source link.
- `data/standards.toml` compares what Minnesota cities must meet legally against
  health-based goals, and `data/cities/*.toml` checks individual city water
  reports against both bars.
- `data/fixes.toml` catalogs treatment/pipe/home fixes and real Minnesota
  project costs, auto-matched to each city's open gaps.
- `data/governance.toml` maps Minnesota's agencies vs. Israel/Singapore,
  separates grants from loans and watershed money from pipes/plants, and ties
  each structural seam to real cities and concrete Minnesota policy levers.
- `cargo run -- check` reads the data files and lists any problems (a number
  without a source, a value outside its range, mismatched units, uncovered
  hazards, or a target that does not match the country it claims to come from).
- `cargo run -- report` checks, then writes `docs/SCORECARD.md`,
  `docs/STANDARDS.md`, `docs/FIXES.md`, and `docs/GOVERNANCE.md`.
- `cargo run -- verify` checks the data and fails if generated docs are out of
  date.
- `cargo run -- audit` lists remaining weak spots in the data (unmeasured rows,
  missing targets, low confidence, Wikipedia sources, missing benchmarks).
- `cargo test` runs the tests.

To change the scorecard, edit the TOML file and run `report`. Never edit
`docs/SCORECARD.md` by hand.

## What it shows so far

18 measures: 1 at level, 10 behind, 3 not measured, 4 with no target yet.

- **Leaks are not the gap.** Minnesota's large utilities lose 6.6% of their
  water in total, against 7.2% in Singapore and about 6% in Israel's ordinary
  utilities. The weak spot is the tail: 4 in 10 large utilities miss the
  state's own 10% goal, and a third could not report believable numbers.
- **Safe drinking water is the gap.** About 100,000 lead lines, 265,000 people
  on systems that tested over the PFAS limits, 1 in 10 people on public water
  above the manganese guidance for infants, and 1.2 million people on private
  wells that nobody is required to test.
- **Seven bodies share the job.** Israel and Singapore each have one.
- **Money.** Utilities report $16.9 billion of work needed over 20 years. Lead
  line replacement is already capped by funding.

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

1. Pick the first gap to work on. Physical models (groundwater, pipes) go in
   CortenForge when a gap needs one; the scorecard itself does not.
