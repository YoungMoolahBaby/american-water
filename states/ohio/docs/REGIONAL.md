# Ohio: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Ohio paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 2 core regional hub(s) covering ~2,618,423 hub residents with **+361 MGD** combined average-day firm headroom ($2,200M–$2,700M anchor capital, **$840–1,031/person**), paired with **2** priority regionalization corridor case studies ($2,200M–$2,700M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Cleveland Water — 4-Plant Lake Erie System (Morgan, Nottingham, Crown & Baldwin) | 70 | 205 / 315 MGD | 476 / 476 MGD | **271 MGD** | $600M–$700M ($458/person) |
| Columbus Department of Public Utilities — Hap Cremean, Dublin Rd, Parsons & Home Rd WTPs | 22 | 150 / 215 MGD | 240 / 320 MGD | **90 MGD** | $1,600M–$2,000M ($1,222/person) |

## Standalone vs. regional engineering comparisons

### Northern Ohio Lake Erie Hubs (Cleveland, Toledo, Akron): HAB & Legacy Lead Lines vs. Regional Wholesale Leverage (2025)

- **Corridor:** Lake Erie Basin (Cuyahoga, Lucas & Summit Counties) · **Cities:** Cleveland, Akron, Toledo
- **Standalone path:** Finance core-city lead line removal ($600M–$700M in Cleveland) & HAB/algal-toxin barriers independently across legacy cities ($600M–$700M)
- **Tracked standalone projects in `data/fixes.toml`:** $600M–$700M
- **Regional path:** Use Cleveland's 476 MGD regional Lake Erie customer base + Ohio EPA H2Ohio/IIJA forgiveness to co-fund LSLR & shared HAB monitoring (cost not publicly released yet)
- **Outcome:** Cleveland Water already serves 70+ suburban communities via wholesale/retail agreements while accelerating LSLR under EPA LCRI
- **Why:** Cleveland Water's decades-old suburban service agreements show how a Great Lakes core city can stabilize treatment revenue across an entire metro region, yet legacy lead service lines remain concentrated inside older urban neighborhoods. Pairing regional wholesale rate stability with targeted Ohio EPA DWSRF principal forgiveness prevents LSLR from spiking low-income household bills.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize Lake Erie algal-toxin ozone/GAC polishing and accelerated Cuyahoga/Lucas County LSLR crew phasing under Western Basin harmful-algal-bloom (HAB) microcystin and 2037 LCRI holdouts.
- [source](https://www.clevelandwater.com/)

### Central Ohio Growth (Columbus Home Road 4th Plant) & Greater Cincinnati (240 MGD Miller GAC Hub) (2026)

- **Corridor:** Central Ohio (Franklin/Delaware) & Southwest Ohio (Hamilton County) · **Cities:** Columbus, Cincinnati
- **Standalone path:** Fragmented suburban wellfield expansion & standalone small-town PFAS/nitrate compliance across central/SW Ohio ($1.6B–$2.0B Columbus anchor) ($1,600M–$2,000M)
- **Tracked standalone projects in `data/fixes.toml`:** $1,600M–$2,000M
- **Regional path:** Anchor central Ohio growth on Columbus's 48–80 MGD Home Road plant & extend Greater Cincinnati's 240 MGD Miller GAC/UV Ohio River hub (cost not publicly released yet)
- **Outcome:** Columbus advancing Home Road 4th WTP for 20+ regional contract suburbs; GCWW operating one of the nation's largest GAC plants on the Ohio River
- **Why:** Columbus faces rapid population and industrial demand growth that would rapidly deplete small suburban aquifers without a centralized fourth surface-water plant, while Greater Cincinnati's 240 MGD Richard Miller plant (plus 40 MGD Bolton) proves large-scale GAC/UV treatment handles complex Ohio River industrial/PFAS loads far cheaper per gallon than small standalone river intakes.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: stress-test Columbus's 4-plant reservoir yield + Home Road 48->80 MGD staging against severe Midwest drought and agricultural nitrate runoff while modeling GCWW wholesale PFAS extensions.
- [source](https://www.cincinnati-oh.gov/water/)

## Hub notes and sources

**Cleveland Water — 4-Plant Lake Erie System (Morgan, Nottingham, Crown & Baldwin)** (`cleveland_lake_erie_hub`)
  - Source water: Lake Erie (deep offshore surface-water intakes)
  - Northeast Ohio's massive 476 MGD Lake Erie regional hub serving ~1.4 million people across 70+ Cuyahoga and collar-county communities with >250 MGD average headroom, paired with a $600M–$700M citywide lead service line replacement program. [source](https://www.clevelandwater.com/)

**Columbus Department of Public Utilities — Hap Cremean, Dublin Rd, Parsons & Home Rd WTPs** (`columbus_central_ohio_hub`)
  - Source water: Hoover, Griggs & O'Shaughnessy Reservoirs (Scioto/Big Walnut) plus South Wellfield
  - Central Ohio's high-growth regional hub (~150 MGD average across three existing plants), adding the $1.6B–$2.0B Home Road Fourth Water Plant (48 MGD initial, 80 MGD ultimate) to supply surging suburban and semiconductor/industrial corridors. [source](https://www.columbus.gov/Services/Public-Utilities)
