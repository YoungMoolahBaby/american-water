# Michigan: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Michigan paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~639,000 hub residents with **+1,260 MGD** combined average-day firm headroom ($450M–$800M anchor capital, **$704–1,252/person**), paired with **2** priority regionalization corridor case studies ($537M–$900M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Great Lakes Water Authority (GLWA) — 5-Plant Regional System (Springwells, Lake Huron, Northeast, Waterworks Park & Southwest) | 127 | 460 / 750 MGD | 1,720 / 1,720 MGD | **1,260 MGD** | $450M–$800M ($704/person) |

## Standalone vs. regional engineering comparisons

### Southeast Michigan GLWA Grid (Detroit & Flint): Lesson of the Flint Switch & Full Lead Line Elimination (2025)

- **Corridor:** Wayne, Oakland, Macomb & Genesee Counties (Detroit–Flint GLWA Corridor) · **Cities:** Detroit, Flint
- **Standalone path:** Exit stable regional Great Lakes water for untreated local river sources (Flint 2014 disaster) or delay core-city LSLR ($537M–$900M Detroit + Flint) ($537M–$900M)
- **Tracked standalone projects in `data/fixes.toml`:** $537M–$900M
- **Regional path:** Anchor Flint & 126+ SE Michigan communities on GLWA's 1,720 MGD Great Lakes wholesale hub + Michigan's nation-leading 100% LSLR mandate (cost not publicly released yet)
- **Outcome:** Flint returned to GLWA and replaced >10,000 lead/galvanized lines via FAST Start; Detroit accelerating 80,000-line replacement under MI 2041 rule
- **Why:** Flint's catastrophic 2014 decision to leave Detroit's Lake Huron wholesale supply for corrosive Flint River water without orthophosphate corrosion control became the defining warning against shortsighted 'de-regionalization.' Today, GLWA's shared regional governance (Detroit + Wayne/Oakland/Macomb + State) stabilizes Southeast Michigan's 1,720 MGD Great Lakes backbone while Michigan enforces the strictest state lead-line replacement rule in the U.S.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: optimize GLWA's 5-plant right-sizing/transmission loop redundancy (Springwells/Lake Huron) and Detroit/Flint LSLR crew phasing under Michigan's 12 ppb action level and 2041 full-replacement mandate.
- [source](https://www.glwater.org/)

### West & Mid-Michigan (Grand Rapids, Kalamazoo & Lansing): Leather/AFFF Groundwater PFAS vs. Lake Michigan Wholesale (2025)

- **Corridor:** Kent, Kalamazoo & Ingham Counties (Grand Rapids, Kalamazoo & Lansing) · **Cities:** Grand Rapids, Kalamazoo, Lansing (BWL)
- **Standalone path:** Inland groundwater cities & Kent County townships hit by Wolverine World Wide tannery & airport AFFF PFAS plumes
- **Regional path:** Extend Grand Rapids' Lake Michigan wholesale transmission pipelines to PFAS-impacted Kent/Ottawa townships & centralize Kalamazoo/Lansing PFAS GAC (cost not publicly released yet)
- **Outcome:** Grand Rapids Lake Michigan pipelines expanded into Rockford/Plainfield PFAS zones; Michigan enforcing 7-compound state PFAS MCLs
- **Why:** Western Michigan saw severe private- and municipal-well PFAS contamination around Rockford/Belmont (Wolverine tannery waste) and Parchment/Kalamazoo. Connecting Parchment directly to Kalamazoo's municipal grid and extending Grand Rapids' Lake Michigan pipeline into affected Kent County townships demonstrated how fast regional pipe tie-ins can end PFAS exposure compared to years of standalone wellhead retrofits.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: compare Lake Michigan regional pipeline extensions (Grand Rapids/Wyoming hubs) against inland wellhead GAC/IX plants in Kalamazoo and Lansing under Michigan's 7-compound PFAS MCLs and EPA 4.0 ppt limits.
- [source](https://www.michigan.gov/egle)

## Hub notes and sources

**Great Lakes Water Authority (GLWA) — 5-Plant Regional System (Springwells, Lake Huron, Northeast, Waterworks Park & Southwest)** (`glwa_detroit_great_lakes_hub`)
  - Source water: Detroit River & Lake Huron (Great Lakes surface water)
  - One of the nation's largest regional water authorities: 1,720 MGD combined capacity across five Great Lakes plants serving ~3.8 million residents (~38% of Michigan) across 127 communities at <30% average utilization, paired with DWSD's $450M–$800M Detroit lead service line replacement program. [source](https://www.glwater.org/)
