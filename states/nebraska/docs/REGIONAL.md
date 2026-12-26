# Nebraska: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Nebraska paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~296,000 hub residents with **+82 MGD** combined average-day firm headroom ($1,300M–$1,400M anchor capital, **$4,392–4,730/person**), paired with **2** priority regionalization corridor case studies ($1,300M–$1,400M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Lincoln Water System — Ashland Platte River Wellfields & Water 2.0 Missouri River Second Source | 3 | 38 / 82 MGD | 120 / 180 MGD | **82 MGD** | $1,300M–$1,400M ($4,392/person) |

## Standalone vs. regional engineering comparisons

### Eastern Nebraska I-80 Corridor (Lincoln Water 2.0 & Omaha MUD 3-Plant Triangle): Single-Basin Flood/Drought Risk vs. Dual-River Redundancy (2025)

- **Corridor:** Lancaster, Douglas & Sarpy Counties (Lincoln–Omaha I-80 Corridor) · **Cities:** Lincoln, Omaha (M.U.D.)
- **Standalone path:** Leave Lincoln dependent on one Platte River wellfield corridor vulnerable to extreme floods/droughts ($1.3B–$1.4B Water 2.0 build) ($1,300M–$1,400M)
- **Tracked standalone projects in `data/fixes.toml`:** $1,300M–$1,400M
- **Regional path:** Pair Lincoln's Water 2.0 Missouri River supply with Omaha MUD's 3-plant triangle (Florence Missouri + Platte West 100 MGD + Platte South 60 MGD) & regional interconnects (cost not publicly released yet)
- **Outcome:** Omaha MUD operates a resilient 3-plant Missouri+Platte grid (~660k residents); Lincoln advancing Water 2.0 Missouri River intake & pipeline
- **Why:** Omaha's Metropolitan Utilities District proved the value of a 'triangle of reliability' (Florence on the Missouri River plus Platte West 100 MGD and Platte South 60 MGD) during the catastrophic March 2019 Platte/Missouri River floods. Lincoln's single Ashland Platte wellfield had no backup river—driving its multi-decade Water 2.0 Missouri River pipeline and creating an opportunity for regional I-80 corridor interconnection.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize Lincoln Water 2.0 Missouri River intake sizing and Omaha MUD Platte/Missouri triangle interconnects under 2019-style ice-jam flooding and multi-year Platte River drought holdouts.
- [source](https://www.mudomaha.com/)

### Central & Western Nebraska Irrigated Valleys (Hastings, Grand Island & North Platte): High Agricultural Nitrate (>10 mg/L) vs. Regional ASR & Treatment (2025)

- **Corridor:** Platte & Republican River Valleys (Hastings, Grand Island, North Platte) · **Cities:** Hastings, NE, Grand Island, North Platte
- **Standalone path:** Municipal & rural High Plains wells hitting 10–15+ mg/L agricultural nitrate (e.g., Hastings 11.0 mg/L) plus natural uranium
- **Regional path:** Scale Hastings-style Aquifer Storage & Recovery (ASR) dilution/ion-exchange hubs & Natural Resources District (NRD) fertilizer-cap source protection (cost not publicly released yet)
- **Outcome:** Hastings building ASR + nitrate blending systems; Nebraska NRDs enforcing Phase II/III groundwater nitrogen management zones
- **Why:** Nebraska has some of the highest agricultural nitrate concentrations in U.S. groundwater—pushing cities like Hastings over the 10 mg/L federal MCL and contaminating tens of thousands of rural private wells. Combining NRD upstream nitrogen controls with regional ion-exchange/RO hubs and rural water district tie-ins is essential to protect infants and pregnant women across central Nebraska.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: compare Hastings/Central Platte ASR + centralized ion-exchange nitrate removal with brine disposal against rural-district tie-ins under 5.0 mg/L health-bar nitrate and uranium holdouts.
- [source](https://www.lincoln.ne.gov/)

## Hub notes and sources

**Lincoln Water System — Ashland Platte River Wellfields & Water 2.0 Missouri River Second Source** (`lincoln_ashland_water2_hub`)
  - Source water: Platte River alluvial wellfields (Ashland, 25 mi NE) adding Water 2.0 Missouri River second source
  - Nebraska's capital-city backbone (~296k residents) historically dependent on a single Platte River wellfield corridor 25 miles away (exposed during the 2019 bomb-cyclone flood), now launching the $1.3B–$1.4B Water 2.0 Missouri River second water source for 50-year dual-river security. [source](https://www.lincoln.ne.gov/)
