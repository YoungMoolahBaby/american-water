# Mississippi: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Mississippi paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~189,673 hub residents with **+28 MGD** combined average-day firm headroom ($600M–$900M anchor capital, **$3,163–4,745/person**), paired with **2** priority regionalization corridor case studies ($600M–$900M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| JXN Water — O.B. Curtis (50 MGD) & J.H. Fewell (20 MGD) Treatment Plants | 2 | 42 / 56 MGD | 70 / 70 MGD | **28 MGD** | $600M–$900M ($3,163/person) |

## Standalone vs. regional engineering comparisons

### Greater Jackson Metro (JXN Water): Municipal Collapse & Deferred Maintenance vs. Independent Regional Authority (2025)

- **Corridor:** Hinds, Madison & Rankin Counties (Central Mississippi) · **Cities:** Jackson (JXN Water)
- **Standalone path:** Return rebuilt O.B. Curtis & Fewell plants to under-resourced municipal management without ring-fenced rates or regional governance ($600M–$900M) ($600M–$900M)
- **Tracked standalone projects in `data/fixes.toml`:** $600M–$900M
- **Regional path:** Transition federal JXN Water turnaround into a permanent, rate-ring-fenced regional public authority with AMI metering, leak control & metro interconnects (cost not publicly released yet)
- **Outcome:** JXN Water stabilized pressure, restored chemical dosing, installed AMI meters & ended chronic boil-water notices while long-term governance is debated
- **Why:** Jackson's 2022 water crisis was not caused by water scarcity—Ross Barnett Reservoir holds abundant water—but by decades of deferred maintenance, ~50% unbilled/leaked water, broken billing collections, and corroded chemical feed systems. The $600M–$900M federal rebuild only holds permanently if paired with ring-fenced utility governance, winterization, and emergency interconnects with surrounding Rankin/Madison systems.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: optimize JXN Water's O.B. Curtis + Fewell winterized pump redundancy, DMA leak-detection zones (50% -> <15% loss), and Hinds/Rankin emergency interconnects under Pearl River flood-turbidity and hard-freeze holdouts.
- [source](https://jxnwater.com/)

### Mississippi Delta, North MS & Gulf Coast (Gulfport, Hattiesburg, Southaven, Oxford): Fragmented Rural Associations vs. Regional Hubs (2025)

- **Corridor:** Mississippi Delta, DeSoto/North MS & Gulf Coast · **Cities:** Gulfport, Hattiesburg, Southaven, Oxford
- **Standalone path:** Over 1,000 tiny Mississippi rural water associations & Delta towns operating aging single-well systems without backup power or certified operators
- **Regional path:** Consolidate adjacent Delta/rural water associations into county-scale regional utilities with shared SCADA, backup generators & Gulf/Memphis Aquifer protection (cost not publicly released yet)
- **Outcome:** MSDH ARPA/DWSRF grants funding rural well/storage rehabs, yet extreme fragmentation (>1,000 CWS) keeps per-customer O&M brittle
- **Why:** Mississippi has one of the highest densities of tiny rural water associations per capita in America—many serving <300 homes with zero backup generation during Gulf hurricanes or winter ice storms, while DeSoto County (Southaven) faces booming Memphis Sand Aquifer drawdown. Regionalizing rural operations into county-scale authorities enables shared backup power, leak repair crews, and professional billing.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: model regional county-hub consolidation and N+1 hurricane/freeze generator sharing across rural Mississippi water associations vs. isolated wellhead rehabilitation.
- [source](https://jxnwater.com/)

## Hub notes and sources

**JXN Water — O.B. Curtis (50 MGD) & J.H. Fewell (20 MGD) Treatment Plants** (`jxn_water_pearl_river_hub`)
  - Source water: Ross Barnett Reservoir / Pearl River (surface water) plus Maddox Rd groundwater wells
  - Mississippi's largest surface-water hub (50 MGD O.B. Curtis + 20 MGD J.H. Fewell serving ~190k residents), undergoing a historic $600M–$900M federally funded engineering rebuild under third-party management (JXN Water) after the 2022 system collapse. [source](https://jxnwater.com/)
