# Delaware: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Delaware paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 2 core regional hub(s) covering ~208,471 hub residents with **+33 MGD** combined average-day firm headroom ($45M–$54M anchor capital, **$216–259/person**), paired with **2** priority regionalization corridor case studies ($45M–$54M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Veolia Water Delaware — Stanton Water Treatment Plant (30 MGD GAC PFAS Hub) | 6 | 15 / 24 MGD | 30 / 30 MGD | **15 MGD** | $35M ($348/person) |
| City of Wilmington — Brandywine / Porter Water Treatment Plants | 4 | 18 / 26 MGD | 36 / 40 MGD | **18 MGD** | $10M–$19M ($93/person) |

## Standalone vs. regional engineering comparisons

### Northern New Castle County Surface-Water Grid (Wilmington, Veolia Stanton, Artesian & Newark): Drought & PFAS Pooling (2025)

- **Corridor:** Christina/Brandywine Basin (New Castle County) · **Cities:** Veolia Water Delaware (New Castle County), Wilmington, Artesian Water (New Castle County), Newark, DE
- **Standalone path:** Separate creek intakes & shallow AFFF-impacted wellfields (New Castle Airport corridor) managing PFAS & drought independently ($45M–$54M anchors) ($45M–$54M)
- **Tracked standalone projects in `data/fixes.toml`:** $45M–$54M
- **Regional path:** Operate Delaware's Water Supply Coordinating Council (WSCC) northern interconnect grid pooling Stanton 30 MGD GAC, Hoopes Reservoir & Artesian ASR (cost not publicly released yet)
- **Outcome:** WSCC interconnects & Stanton 30 MGD GAC plant already active, providing one of the most tightly linked county grids on the East Coast
- **Why:** After severe 1999–2002 droughts nearly ran northern Delaware creeks dry, Delaware's WSCC linked Wilmington, Veolia, Artesian, and Newark with cross-utility interconnects and shared storage. That same grid now allows PFAS-treated Stanton water (30 MGD GAC) and Hoopes Reservoir reserves to displace contaminated shallow wells around New Castle Airport.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize WSCC northern New Castle County transfer flows (Stanton GAC + Hoopes Reservoir + Artesian ASR) under 1960s-style Christina Basin drought and 4.0 ppt PFAS holdouts.
- [source](https://www.mywater.veolia.us/delaware)

### Central & Southern Delaware (Dover & Coastal Plain): Agricultural Nitrate & Shallow AFFF Wells vs. Regional Hubs (2025)

- **Corridor:** Kent & Sussex Counties (Delmarva Coastal Plain) · **Cities:** Dover
- **Standalone path:** Dozens of small Delmarva towns & rural mobile-home communities on high-nitrate, PFAS-impacted shallow Columbia Aquifer wells
- **Regional path:** Extend regional deep-confined aquifer hubs (Dover, Artesian South) & pooled ion-exchange/GAC compliance across rural Kent/Sussex clusters (cost not publicly released yet)
- **Outcome:** DNREC/DPH directing IIJA Emerging Contaminants grants to small rural Delmarva systems while poultry/row-crop nitrate persists
- **Why:** South of the C&D Canal, Delaware shifts completely to coastal-plain groundwater where poultry/agriculture drives chronic nitrate above 5–10 mg/L in shallow surficial aquifers and Dover AFB legacy AFFF adds PFAS risk. Small rural systems lack the rate base to drill deep confined wells or operate ion-exchange plants alone.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: compare regional deep-aquifer hub extensions from Dover/Artesian South against standalone small-community nitrate/PFAS ion-exchange skids under 5.0 mg/L health-bar nitrate holdouts.
- [source](https://www.wilmingtonde.gov/residents/water-sewer-stormwater)

## Hub notes and sources

**Veolia Water Delaware — Stanton Water Treatment Plant (30 MGD GAC PFAS Hub)** (`veolia_stanton_ncc_hub`)
  - Source water: White Clay Creek & Red Clay Creek (Christina River Basin surface water)
  - Northern New Castle County's flagship 30 MGD surface-water plant (~15 MGD average flow), newly upgraded with a $35M full-scale Granular Activated Carbon (GAC) PFAS removal plant meeting EPA's 4 ppt limits and anchoring countywide drought interconnects. [source](https://www.mywater.veolia.us/delaware)

**City of Wilmington — Brandywine / Porter Water Treatment Plants** (`wilmington_brandywine_hub`)
  - Source water: Brandywine Creek & Hoopes Reservoir (surface water)
  - Historic northern Delaware surface-water backbone drawing from Brandywine Creek and Hoopes Reservoir (serving ~108k city and suburban residents), pairing $10M–$19M in lead pipe and emerging-contaminant upgrades with existing northern county interconnects. [source](https://www.wilmingtonde.gov/residents/water-sewer-stormwater)
