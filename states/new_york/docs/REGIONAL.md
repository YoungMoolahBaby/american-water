# New York: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in New York paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~1,100,000 hub residents with **+295 MGD** combined average-day firm headroom ($177M–$290M anchor capital, **$161–264/person**), paired with **2** priority regionalization corridor case studies ($177M–$290M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Suffolk County Water Authority (SCWA) — Integrated Long Island Sole-Source Aquifer Grid | 10 | 185 / 385 MGD | 480 / 520 MGD | **295 MGD** | $177M–$290M ($161/person) |

## Standalone vs. regional engineering comparisons

### Long Island Sole-Source Aquifer (Suffolk SCWA vs. Fragmented Nassau & Lower Hudson Districts): Micro-Districts vs. Countywide Scale (2025)

- **Corridor:** Long Island (Suffolk & Nassau Counties) & Lower Hudson (Rockland/Westchester) · **Cities:** Suffolk County (Long Island), Rockland County (Veolia NY)
- **Standalone path:** 40+ tiny Nassau village/special water districts building separate AOP (1,4-dioxane) & GAC (PFAS) plants ($177M–$290M SCWA scale anchor) ($177M–$290M)
- **Tracked standalone projects in `data/fixes.toml`:** $177M–$290M
- **Regional path:** Replicate SCWA's countywide public-authority model with pooled GAC media contracts, shared AOP engineering & bidirectional wellfield blending (cost not publicly released yet)
- **Outcome:** SCWA met NY's strict 10 ppt PFOA/PFOS and 1 ppb 1,4-dioxane MCLs ahead of schedule while fragmented Nassau districts sought multi-year deferrals
- **Why:** Suffolk and Nassau sit atop the exact same contaminated sole-source aquifer plumes (industrial solvents, 1,4-dioxane, PFAS, and septic nitrate), yet Suffolk operates one unified public authority (SCWA) while Nassau is fractured into 40+ tiny districts. SCWA's unified grid can shut down a hot well instantly and reroute pressure from neighboring stations; single-well village districts cannot.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: quantify capital and O&M savings from pooling Nassau/Lower Hudson wellhead GAC + UV-peroxide AOP treatment and inter-district transmission loops under EPA 4.0 ppt PFAS and NY 1.0 ppb 1,4-dioxane holdouts.
- [source](https://www.scwa.com/)

### NYC Catskill/Delaware Watershed Hub (2,020 MGD UV + 290 MGD Croton) & Upstate Great Lakes Regionalization (Buffalo, Monroe County) (2025)

- **Corridor:** Hudson–NYC Aqueduct Corridor & Western NY Great Lakes Corridor (Buffalo, Rochester) · **Cities:** New York City, Buffalo, Monroe County (Rochester Suburbs)
- **Standalone path:** Aging urban lead-pipe networks (Buffalo/Rochester) & isolated upstate villages running obsolete plants beside abundant Great Lakes water
- **Regional path:** Pair NYC's 1.1-BGD watershed-protection/filtration redundancy with Monroe County Water Authority (MCWA)-style Great Lakes regional wholesale (cost not publicly released yet)
- **Outcome:** NYC operating 290 MGD Croton filtration + Delaware Aqueduct bypass repair; MCWA serving 525k+ across Greater Rochester via Lake Ontario
- **Why:** New York showcases two gold-standard regional models: NYC DEP protects upstate watersheds to deliver 1.1 BGD with the world's largest UV plant (2,020 MGD) plus 290 MGD Croton backup, while Monroe County Water Authority consolidated Greater Rochester onto Lake Ontario. Extending MCWA-style wholesale connections to struggling western/central NY towns—while focusing state WIIA/IIJA grants on Buffalo and Syracuse lead lines—targets capital where risk actually lives.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: stress-test NYC Delaware Aqueduct tunnel-shutdown redundancy (Croton 290 MGD + Catskill transfer) under multi-month drought and model Upstate Great Lakes wholesale consolidation vs. rural PFAS/DBP plants.
- [source](https://www.nyc.gov/site/dep/index.page)

## Hub notes and sources

**Suffolk County Water Authority (SCWA) — Integrated Long Island Sole-Source Aquifer Grid** (`scwa_suffolk_groundwater_hub`)
  - Source water: Long Island Sole-Source Aquifer (Upper Glacial, Magothy & Lloyd aquifers)
  - One of America's largest public groundwater authorities (~1.1M–1.2M residents across Suffolk County), whose countywide scale allowed rapid deployment of $177M–$290M in GAC (PFAS) and Advanced Oxidation Process (1,4-dioxane) wellhead systems years ahead of federal deadlines. [source](https://www.scwa.com/)
