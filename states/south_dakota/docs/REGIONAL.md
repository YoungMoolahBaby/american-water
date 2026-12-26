# South Dakota: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in South Dakota paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~216,462 hub residents with **+13 MGD** combined average-day firm headroom ($152M anchor capital, **$702/person**), paired with **2** priority regionalization corridor case studies ($152M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Lewis & Clark Regional Water System — Vermillion Missouri River WTP (36->45->60 MGD) & Sioux Falls Backbone | 20 | 32 / 44 MGD | 45 / 60 MGD | **13 MGD** | $152M ($702/person) |

## Standalone vs. regional engineering comparisons

### Lewis & Clark Regional Water System (Sioux Falls, Brookings & 20 Tri-State Members): Drought-Prone Shallow Wells vs. Missouri River Wholesale (2025)

- **Corridor:** Big Sioux Basin & Tri-State Corridor (Southeast SD, NW Iowa & SW Minnesota) · **Cities:** Sioux Falls, Brookings
- **Standalone path:** Twenty Plains cities & rural systems fighting over shallow Big Sioux alluvial aquifers prone to drought & agricultural nitrate ($152M L&C expansion) ($152M)
- **Tracked standalone projects in `data/fixes.toml`:** $152M
- **Regional path:** Complete Lewis & Clark Phase 3 expansion (45->60 MGD) linking Sioux Falls, Madison, Tea, Sheldon, Worthington & 15+ rural systems to Missouri River supply (cost not publicly released yet)
- **Outcome:** All 20 Lewis & Clark member communities connected as of 2024–2025; Phase 3 IIJA expansion scaling firm delivery to 45–60 MGD
- **Why:** Rather than watching 20 booming small cities and rural districts across three states run dry on shallow glacial aquifers during Plains droughts, Sioux Falls anchored the Lewis & Clark joint powers board to pull high-volume Missouri River alluvial water 337 miles across SD, IA, and MN. Federal Bureau of Reclamation + IIJA funding made regional wholesale dramatically cheaper than 20 separate drought plants.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize Lewis & Clark 45->60 MGD Phase 3 booster pumping + Sioux Falls Big Sioux conjunctive wellfield blending under 2012-style Northern Plains drought and peak summer irrigation holdouts.
- [source](https://www.lcrws.org/)

### Black Hills & Northern SD (Rapid City, Rapid Valley & Aberdeen): Madison Aquifer Drawdown vs. Regional Missouri Pipelines (2025)

- **Corridor:** Black Hills (Rapid City/Rapid Valley) & James River Valley (Aberdeen / WEB Water) · **Cities:** Rapid City, Rapid Valley (Ellsworth Corridor), Aberdeen, SD
- **Standalone path:** Rapid Black Hills suburban growth straining Madison/Minnelusa springs + small West River systems lacking drought backup
- **Regional path:** Scale WEB Water Development Association (serving >30k rural NE SD residents) & evaluate Western Dakota Regional Water System Missouri pipeline (cost not publicly released yet)
- **Outcome:** WEB Water expanding Missouri River pipeline capacity for northern SD; Western Dakota Regional Water System conducting federal feasibility studies
- **Why:** South Dakota relies heavily on regional rural water systems (WEB, Mid-Dakota, Kingbrook, Mni Wiconi) to pipe Missouri River water across arid counties where local groundwater is saline or scarce. In the booming Black Hills (Rapid City & Rapid Valley), securing long-term regional drought redundancy before Madison Aquifer springs decline is the next multi-decade test.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: compare Black Hills regional conservation + Pactola Reservoir/Madison conjunctive management against a Western Dakota Missouri River regional pipeline under multi-year drought holdouts.
- [source](https://www.lcrws.org/)

## Hub notes and sources

**Lewis & Clark Regional Water System — Vermillion Missouri River WTP (36->45->60 MGD) & Sioux Falls Backbone** (`lewis_clark_sioux_falls_hub`)
  - Source water: Missouri River alluvial horizontal collector wells (near Vermillion, SD)
  - One of America's finest tri-state regionalization success stories: a 337-mile buried Missouri River pipeline network serving 20 member cities and rural water systems across South Dakota (incl. Sioux Falls), Iowa, and Minnesota, expanding from 36 MGD to 45 MGD (60 MGD build-out) via $152M in IIJA/federal Phase 2–3 upgrades. [source](https://www.lcrws.org/)
