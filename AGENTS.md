# Notes for AI agents (Claude, Gemini) working on minnesota-water

Both Claude Code and Gemini CLI may work on this repo, one after the other.
Read `git log` and `data/scorecard.toml` before changing anything; the other
agent may have moved things since your last session.

## What this is

Jon wants Minnesota's water brought to the level of
Israel and Singapore. His words: "a scorecard of everything in minnesota so we
can work towards getting to the same level as israel/singapore". He wants to
fix everything, not one problem, so the scorecard comes first and decides
where to dig.

All Rust. CortenForge is for later, when a gap needs a physical model
(groundwater, pipes). The scorecard needs no physics, so it is not a
dependency yet. Do not add it until something uses it.

## Layout

- `data/scorecard.toml`: every number. The comment at the top explains the
  format. One `[[metric]]` per measure; each reading has value, low, high,
  year, conf, source. A reading with no value means "looked, found no number"
  and its note says what was found.
- `data/standards.toml` and `data/cities/*.toml`: legal bar vs. health bar for
  14 Minnesota drinking-water hazards, plus 7 East/North Metro city tap checks.
- `data/fixes.toml`: treatment/pipe/home fixes and real Minnesota project cost
  anchors, auto-matched against each city's open gaps.
- `data/governance.toml`: Minnesota water bodies vs. Israel/Singapore, funding
  streams (separating grants, repayable loans, watershed funds, and one-time
  pots), and structural seams anchored to real cities and policy levers.
- `src/lib.rs`, `src/standards.rs`, `src/fixes.rs`, and `src/governance.rs`:
  parse, validate, evaluate, and render the Markdown pages. `src/main.rs`: the
  CLI (`check`, `report`, `verify`, `audit`).
- `docs/SCORECARD.md`, `docs/STANDARDS.md`, `docs/FIXES.md`, and
  `docs/GOVERNANCE.md`: written by the program. Never edit by hand.
- `tests/scorecard.rs`: 29 tests (scorecard, standards, 7-city bingo card,
  fixes/project coverage, governance/funding math, report-sync, and CLI tests).
- `.cargo/config.toml` is gitignored and sends build output to
  `D:/cargo-target/minnesota-water` (C: is nearly full). Keep it that way.

## Commands

```
cargo run -- check     # list problems in the data
cargo run -- report    # check, then rewrite docs/SCORECARD.md
cargo run -- verify    # check, and fail if docs/SCORECARD.md is out of date
cargo run -- audit     # list remaining weak spots in the data
cargo test
cargo clippy --all-targets
```

After any change to the TOML, run `report` and commit the new
`docs/SCORECARD.md` with it.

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

## Where things stand (2026-12-23)

18 measures: 1 at level, 10 behind, 3 not measured, 4 with no target yet.

- Leaks are not the gap. Minnesota's large utilities lose 6.6% in total;
  Singapore 7.2%, Israel's ordinary utilities about 6%. The weak spot is the
  tail: 4 in 10 large utilities miss the state's 10% goal.
- Safe drinking water is the gap: about 100,000 lead lines, 265,000 people on
  systems that tested over the PFAS limits, 1 in 10 on public water above the
  manganese guidance for infants, 1.2 million on private wells nobody must
  test.
- Seven state and regional bodies share the job; Israel and Singapore have one
  each.
- $16.9 billion of work needed over 20 years (two EPA surveys).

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
4. Four measures (`private_well_people`, `wells_arsenic`, `water_systems`,
   `funding_need`) plus `weather_proof_supply` have no target yet.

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
  GitHub repo YoungMoolahBaby/minnesota-water.
- Say plainly when a number or an idea does not hold up. He wants that.
- Israel and Singapore are short of water and Minnesota is not. Their numbers
  are fair targets for leaks, home use and who is in charge. They may be the
  wrong target for reuse and desalination; the notes in the TOML say so. Do
  not paper over this.

## Status

Four-layer foundation complete and verified (29 tests passing):
1. Statewide scorecard (`docs/SCORECARD.md`)
2. Legal-bar vs. health-bar standards & 7-city East/North Metro tap checks (`docs/STANDARDS.md`)
3. Fixes, tradeoffs, and 9 real Minnesota project cost anchors (`docs/FIXES.md`)
4. Governance, honest funding math, and 7 structural seams (`docs/GOVERNANCE.md`)
