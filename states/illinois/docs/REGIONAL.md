# Illinois: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Illinois paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~2,721,308 hub residents with **+1,370 MGD** combined average-day firm headroom ($12,000M–$14,000M anchor capital, **$4,410–5,145/person**), paired with **2** priority regionalization corridor case studies ($12,000M–$14,000M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Chicago Dept. of Water Management — Jardine (1,400 MGD) & Sawyer (720 MGD) Lake Michigan Plants | 126 | 750 / 1,050 MGD | 2,120 / 2,120 MGD | **1,370 MGD** | $12,000M–$14,000M ($4,410/person) |

## Standalone vs. regional engineering comparisons

### Chicagoland Lake Michigan Backbone & Joliet/Grand Prairie Pipeline: Collapsing Sandstone Aquifers & 400,000 Lead Lines (2025)

- **Corridor:** Cook, Will, DuPage & Kane Counties (Chicago, Joliet & Aurora) · **Cities:** Chicago, Joliet, Aurora, IL
- **Standalone path:** Will/Kane County cities exhausting radium-laden deep sandstone aquifers by 2030 while Chicago carries a $12B–$14B lead service line bill alone ($12,000M–$14,000M)
- **Tracked standalone projects in `data/fixes.toml`:** $12,000M–$14,000M
- **Regional path:** Export Chicago's >1,000 MGD spare Lake Michigan capacity via Grand Prairie Water Commission (31-mi Joliet pipeline) & pair wholesale revenue with federal LSLR aid (cost not publicly released yet)
- **Outcome:** Joliet & 5 Will County suburbs formed Grand Prairie Water Commission to pipe Chicago Lake Michigan water by 2030; Chicago facing decades-long LSLR mandate
- **Why:** Chicago mandated lead service lines in building codes until 1986, leaving ~400,000 buried lead lines—the largest inventory in the U.S.—right below a 2,120 MGD Lake Michigan filtration hub with >1,000 MGD of spare capacity. Meanwhile, Joliet and southwest suburbs faced deep-aquifer depletion and natural radium by 2030; connecting them via the Grand Prairie Water Commission turns Chicago's surplus capacity into steady regional wholesale revenue while permanently solving suburban aquifer depletion.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize Grand Prairie / Southwest Suburban Lake Michigan wholesale expansion (within Illinois' 3,200 cfs Supreme Court diversion cap) with block-level Chicago LSLR phasing and water-loss cuts.
- [source](https://www.chicago.gov/city/en/depts/water.html)

### Downstate & Northern Illinois (Rockford, Peoria & Rural Towns): Industrial/Ag Groundwater Plumes vs. Regional Hubs (2025)

- **Corridor:** Rock River Valley (Rockford) & Illinois River Valley (Peoria) · **Cities:** Rockford, Peoria (Illinois American Water)
- **Standalone path:** Small downstate Illinois towns facing agricultural nitrate, legacy industrial VOCs/PFAS (Rockford) & lead lines on shrinking tax bases
- **Regional path:** Consolidate adjacent rural systems onto Rockford/Peoria regional hubs with shared GAC/ion-exchange media & Illinois EPA DWSRF forgiveness (cost not publicly released yet)
- **Outcome:** Illinois EPA targeting principal forgiveness to disadvantaged downstate cities for lead and PFAS compliance
- **Why:** Outside Chicagoland's Lake Michigan footprint, northern and central Illinois rely heavily on alluvial and bedrock aquifers affected by legacy industrial solvents/PFAS (Rockford Superfund corridor) and Corn Belt nitrate runoff. Shared regional GAC/ion-exchange hubs and targeted IEPA forgiveness avoid saddling tiny towns with unsustainable per-connection debt.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: compare centralized Rockford/Peoria regional PFAS+nitrate treatment hubs against standalone small-town wellhead skids under 4.0 ppt PFAS and 5.0 mg/L health-bar nitrate holdouts.
- [source](https://www.chicago.gov/city/en/depts/water.html)

## Hub notes and sources

**Chicago Dept. of Water Management — Jardine (1,400 MGD) & Sawyer (720 MGD) Lake Michigan Plants** (`chicago_lake_michigan_mega_hub`)
  - Source water: Lake Michigan (offshore cribs — Great Lakes surface water)
  - The world's largest conventional drinking-water complex: 2,120 MGD combined capacity across Jardine (1,400 MGD) and Sawyer (720 MGD) serving ~5.3 million people across Chicago and 125+ suburbs at ~35% average utilization—paired with the nation's largest legacy lead service line backlog (~400,000 lines, $12B–$14B). [source](https://www.chicago.gov/city/en/depts/water.html)
