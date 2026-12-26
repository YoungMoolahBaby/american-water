# Colorado: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Colorado paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~1,287,000 hub residents with **+370 MGD** combined average-day firm headroom ($685M–$700M anchor capital, **$532–544/person**), paired with **2** priority regionalization corridor case studies ($685M–$700M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Denver Water — Foothills (280 MGD), Marston (200 MGD) & Northwater (75–150 MGD) System | 60 | 185 / 395 MGD | 555 / 630 MGD | **370 MGD** | $685M–$700M ($532/person) |

## Standalone vs. regional engineering comparisons

### Denver–Aurora–South Metro WISE Partnership: Mining Nonrenewable Denver Basin Aquifers vs. Shared Renewable Reuse (2025)

- **Corridor:** Denver Metro, Aurora & Douglas County (South Metro) · **Cities:** Denver, Aurora
- **Standalone path:** Suburban South Metro districts pumping nonrenewable Denver Basin fossil groundwater while core cities shoulder standalone LSLR ($685M–$700M) ($685M–$700M)
- **Tracked standalone projects in `data/fixes.toml`:** $685M–$700M
- **Regional path:** Expand WISE (Denver Water + Aurora Prairie Waters purified reuse + 11 South Metro authorities) to replace fossil aquifer pumping with renewable surface/reuse water (cost not publicly released yet)
- **Outcome:** WISE operating as Colorado's flagship multi-agency regional supply partnership; Denver accelerating 100% lead line removal + pitcher distribution
- **Why:** South Metro Douglas County suburbs grew rapidly atop nonrenewable Denver Basin aquifers while Aurora built excess advanced-purification capacity in its Prairie Waters Project and Denver Water held seasonal surplus surface rights. WISE turned competing utilities into a regional sharing grid—extending aquifer life, offsetting Prairie Waters capital costs, and proving cooperative Front Range water sharing works without new trans-mountain dams.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize WISE seasonal delivery dispatch (Denver surplus + Aurora Prairie Waters reuse) against Douglas County aquifer depletion and Colorado River Compact drought-cutback holdouts.
- [source](https://www.southmetrowater.org/)

### North Front Range & Pikes Peak Corridor (Thornton, Westminster, Colorado Springs): Separate Trans-Basin Pipelines vs. Regional Storage (2025)

- **Corridor:** Northern Front Range (Adams/Weld) & El Paso County (Colorado Springs) · **Cities:** Thornton, Westminster, Colorado Springs
- **Standalone path:** Each booming Front Range city buying separate 'buy-and-dry' farm water rights & permitting solo long-distance pipelines
- **Regional path:** Co-fund shared Front Range reservoirs (Chimney Hollow/Gross), regional reuse purification & Security/Widefield PFAS remediation interconnects (cost not publicly released yet)
- **Outcome:** Thornton pipeline stalled for years in county permitting; Southern Delivery System operating in Colorado Springs alongside PFAS upgrades
- **Why:** Colorado's prior-appropriation water law pushes fast-growing Front Range suburbs to buy distant agricultural rights and fight multi-decade permitting wars over standalone pipelines, while AFFF PFAS plumes near Fountain/Security/Widefield hit smaller suburban districts hard. Regional shared storage, direct potable reuse (permitted under Colorado's 2023 DPR rule), and hub interconnects avoid duplicating parallel pipes across the plains.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: compare standalone agricultural-transfer pipelines against regional Colorado DPR (direct potable reuse) and shared Front Range storage under +30% wildfire-watershed turbidity and PFAS compliance holdouts.
- [source](https://www.denverwater.org/)

## Hub notes and sources

**Denver Water — Foothills (280 MGD), Marston (200 MGD) & Northwater (75–150 MGD) System** (`denver_water_front_range`)
  - Source water: South Platte & trans-mountain Colorado River reservoirs (Dillon, Gross, Strontia Springs)
  - Colorado's dominant regional hub serving ~1.5 million people across Denver and 60+ suburban distributor districts, pairing the new 75 MGD (expandable to 150 MGD) Northwater Treatment Plant with a landmark $685M–$700M Lead Reduction Program replacing ~64,000 lead service lines at no direct customer charge. [source](https://www.denverwater.org/)
