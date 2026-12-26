# Nevada: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Nevada paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~1,539,277 hub residents with **+485 MGD** combined average-day firm headroom ($2,000M–$2,700M anchor capital, **$1,299–1,754/person**), paired with **2** priority regionalization corridor case studies ($2,000M–$2,700M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Southern Nevada Water Authority (SNWA) — Alfred Merritt Smith (600 MGD) & River Mountains (300 MGD) Plants | 7 | 415 / 610 MGD | 900 / 900 MGD | **485 MGD** | $2,000M–$2,700M ($1,299/person) |

## Standalone vs. regional engineering comparisons

### Las Vegas Valley SNWA Regional Grid (Las Vegas, Henderson & North Las Vegas): Global Benchmark in Reuse & Conservation (2025)

- **Corridor:** Clark County / Las Vegas Valley (Lake Mead Basin) · **Cities:** Las Vegas (LVVWD), Henderson, North Las Vegas
- **Standalone path:** Depend on a single southern transmission lateral vulnerable to outage across a 2.3M-person desert metro ($2.0B–$2.7B Horizon Lateral) ($2,000M–$2,700M)
- **Tracked standalone projects in `data/fixes.toml`:** $2,000M–$2,700M
- **Regional path:** Pair SNWA's unified 7-agency governance, ~99% indoor return-flow recycling & nonfunctional turf ban with the redundant Horizon Lateral loop (cost not publicly released yet)
- **Outcome:** SNWA cut per-capita water use by >55% since 2002 while adding 800k+ residents; Horizon Lateral advancing to harden valley transmission
- **Why:** Before SNWA unified Clark County's 7 competing water/wastewater agencies in 1991, Las Vegas risked running out of Colorado River water within a decade. Unified governance enabled deep Lake Mead Intake No. 3 (operating even below dead-pool elevations), mandatory turf removal, and near-100% indoor wastewater recycling—giving the entire arid West a proven regional playbook.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: stress-test SNWA's Horizon Lateral transmission redundancy and Colorado River Tier 3 shortage allocations against Lake Mead elevation drops toward 1,000 ft and peak 115F summer demand holdouts.
- [source](https://www.snwa.com/)

### Northern Nevada (Reno/Sparks TMWA) & Rural Great Basin Towns (Elko): Sierra Snowpack Reuse & Natural Arsenic (2025)

- **Corridor:** Truckee Meadows (Reno/Sparks) & Great Basin Rural Corridor (Elko) · **Cities:** Reno / Sparks (TMWA), Elko
- **Standalone path:** Small rural Great Basin systems & private wells facing severe natural volcanic arsenic (>10 ppb) and limited operator capacity
- **Regional path:** Scale Truckee Meadows Water Authority (TMWA) OneWater Nevada advanced purified recharge & regional shared arsenic-media contracts for rural towns (cost not publicly released yet)
- **Outcome:** TMWA merged Washoe County/South Truckee systems into one regional authority and is pioneering OneWater Nevada A+ indirect potable reuse
- **Why:** Like SNWA in the south, Truckee Meadows Water Authority consolidated Greater Reno–Sparks into one regional public utility capable of financing conjunctive Truckee River filtration, aquifer storage, and OneWater purified recharge. Outside the two metros, rural Nevada towns like Elko and tiny Great Basin systems face ubiquitous volcanic arsenic that requires pooled state SRF grants and shared media-regeneration contracts.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: evaluate TMWA OneWater Nevada advanced-purification recharge vs. Truckee River drought yield and benchmark shared adsorptive-media arsenic O&M across rural Nevada towns.
- [source](https://www.snwa.com/)

## Hub notes and sources

**Southern Nevada Water Authority (SNWA) — Alfred Merritt Smith (600 MGD) & River Mountains (300 MGD) Plants** (`snwa_lake_mead_regional_hub`)
  - Source water: Lake Mead / Colorado River (Low Lake Level Pumping Station + Intake No. 3) & return-flow reuse credits
  - The world's benchmark arid-city regional water authority: pooling Las Vegas, Henderson, North Las Vegas, and Boulder City onto 900 MGD of Lake Mead treatment backed by the deep Intake No. 3/Low Lake Level Pumping Station and the $2.0B–$2.7B Horizon Lateral reliability loop—recycling ~99% of indoor water back to Lake Mead. [source](https://www.snwa.com/)
