# Wisconsin: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Wisconsin paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~626,000 hub residents with **+285 MGD** combined average-day firm headroom ($630M–$650M anchor capital, **$1,006–1,038/person**), paired with **2** priority regionalization corridor case studies ($630M–$650M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Milwaukee Water Works — Linnwood (275 MGD) & Howard Ave (105 MGD) Lake Michigan Plants | 17 | 95 / 155 MGD | 380 / 380 MGD | **285 MGD** | $630M–$650M ($1,006/person) |

## Standalone vs. regional engineering comparisons

### Southeastern Wisconsin Lake Michigan Backbone: Deep-Aquifer Radium & Core-City LSLR vs. Great Lakes Wholesale Expansion (2025)

- **Corridor:** Milwaukee & Waukesha Counties (Lake Michigan Basin & Straddling County) · **Cities:** Milwaukee
- **Standalone path:** Inland radium-laden deep sandstone wells + Milwaukee's $630M–$650M core-city LSLR burden borne by shrinking legacy rate base ($630M–$650M)
- **Tracked standalone projects in `data/fixes.toml`:** $630M–$650M
- **Regional path:** Export Milwaukee's 225+ MGD spare Lake Michigan capacity (modeled on Waukesha's 8.2 MGD return-flow pipeline) to stabilize wholesale revenue & retire radium wells (cost not publicly released yet)
- **Outcome:** Waukesha Lake Michigan pipeline operating since 2023; Milwaukee accelerating LSLR toward 2037 with WI DNR IIJA forgiveness
- **Why:** Milwaukee Water Works sits on massive underutilized Lake Michigan filtration capacity (~95 MGD avg vs. 380 MGD design) while inner-ring and straddling-county suburbs wrestled for decades with naturally high radium and declining deep sandstone aquifers. Waukesha's 2023 switch to Milwaukee wholesale water (with 100% treated wastewater return flow under the Great Lakes Compact) solved radium compliance permanently and added steady wholesale revenue while Milwaukee works down ~65,000 lead service lines.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: evaluate additional southeastern Wisconsin straddling-community wholesale connections to Milwaukee's 380 MGD hub (including return-flow pipe capex and Great Lakes Compact rules) alongside accelerated Milwaukee LSLR financing.
- [source](https://city.milwaukee.gov/water)

### Inland Wisconsin Groundwater Cities (Madison, Eau Claire, La Crosse) vs. Green Bay Lake Michigan Wholesale (2025)

- **Corridor:** Fox Valley (Green Bay), Dane County (Madison) & Western WI (Eau Claire, La Crosse) · **Cities:** Green Bay, Madison, Eau Claire, La Crosse
- **Standalone path:** Well-by-well PFAS/radium/nitrate retrofits across municipal groundwater wells in Madison, Eau Claire & La Crosse
- **Regional path:** Expand Green Bay's 42 MGD Lake Michigan regional pipelines in Fox Valley & build shared metropolitan PFAS/radium treatment hubs inland (cost not publicly released yet)
- **Outcome:** Green Bay & Central Brown County operate Lake Michigan pipelines; Eau Claire & La Crosse advancing PFAS treatment/interconnect plans
- **Why:** Wisconsin splits cleanly along the Great Lakes sub-continental divide: Green Bay (42 MGD Lake Michigan plant) and Central Brown County replaced arsenic/radium-prone groundwater with regional lake pipelines, whereas inland cities like Madison, Eau Claire, and La Crosse (French Island AFFF plume) must rely on groundwater. For inland corridors, regionalization means shared PFAS GAC/IX treatment hubs and municipal extensions to contaminated town-of-Campbell/rural private wells.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: compare standalone wellhead PFAS GAC/IX plants in Eau Claire and La Crosse/French Island against consolidated metropolitan wellfield piping and centralized reactivation under Wisconsin's 70 ppt vs. EPA's 4.0 ppt PFAS MCL transition.
- [source](https://www.gbwater.org/)

## Hub notes and sources

**Milwaukee Water Works — Linnwood (275 MGD) & Howard Ave (105 MGD) Lake Michigan Plants** (`milwaukee_lake_michigan_hub`)
  - Source water: Lake Michigan (deep-intake Great Lakes surface water)
  - One of the Midwest's largest surplus-capacity freshwater hubs: 380 MGD combined Lake Michigan ozone/filtration capacity operating at ~25% average utilization, serving 17 southeastern Wisconsin communities (including Waukesha's 8.2 MGD Great Lakes Compact pipeline) while executing a $630M–$650M program to replace ~65,000 lead service lines. [source](https://city.milwaukee.gov/water)
