# Texas: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Texas paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~2,643,729 hub residents with **+165 MGD** combined average-day firm headroom ($900M anchor capital, **$340/person**), paired with **2** priority regionalization corridor case studies ($900M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| San Antonio Water System (SAWS) — Vista Ridge, Brackish Desal, ASR & Edwards Aquifer Grid | 8 | 215 / 325 MGD | 380 / 420 MGD | **165 MGD** | $900M ($340/person) |

## Standalone vs. regional engineering comparisons

### Texas Triangle Mega-Corridors (San Antonio Vista Ridge, Houston 400-MGD NEWPP & DFW): Aquifer Subsidence vs. Regional Surface & Desal (2025)

- **Corridor:** I-35 Corridor (San Antonio, Austin) & Gulf Coast (Houston / Harris-Galveston) · **Cities:** San Antonio (SAWS), Houston, Austin
- **Standalone path:** Hundreds of suburban Municipal Utility Districts (MUDs) over-pumping Gulf Coast & Trinity/Edwards aquifers, driving land subsidence ($900M Vista Ridge anchor) ($900M)
- **Tracked standalone projects in `data/fixes.toml`:** $900M
- **Regional path:** Pair Houston's 400 MGD Northeast Water Purification Plant (+320 MGD regional subsidence expansion) & SAWS Vista Ridge/ASR/desal across suburban authorities (cost not publicly released yet)
- **Outcome:** Houston & four Harris/Fort Bend regional water authorities completed the 320-MGD NEWPP expansion (400 MGD total); SAWS Vista Ridge operating
- **Why:** Greater Houston's historic groundwater pumping sank coastal neighborhoods up to 10 feet, worsening hurricane flooding until Harris-Galveston Subsidence District caps forced four suburban water authorities to co-fund Houston's 320 MGD NEWPP Lake Houston expansion (400 MGD total). Similarly, San Antonio pooled Vista Ridge, ASR, brackish desal, and recycled water to keep booming I-35 growth drought-proof.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize Houston NEWPP 400 MGD surface-water dispatch against Gulf Coast subsidence limits and model SAWS Vista Ridge/ASR/brackish-desal blending under 2011-style multi-year Texas drought holdouts.
- [source](https://www.houstonpublicworks.org/)

### North Texas (Dallas, Fort Worth) & Small Rural Texas Systems: Extreme Fragmentation (>4,600 CWS) vs. Regional Wholesale Authorities (2025)

- **Corridor:** Dallas–Fort Worth Metroplex & Rural West/South Texas · **Cities:** Dallas, Fort Worth
- **Standalone path:** Over 4,600 community water systems statewide—including hundreds of tiny rural water supply corporations failing arsenic, nitrate, uranium & TTHM rules
- **Regional path:** Scale DFW regional wholesale districts (Dallas Water Utilities, Tarrant Regional Water District, NTMWD) & Texas Water Fund rural consolidation grants (cost not publicly released yet)
- **Outcome:** Voters approved the $1B+ Texas Water Fund (2023) to finance rural main-loss repair, new supply & small-system consolidation
- **Why:** Texas has more community water systems than any other U.S. state (>4,600), pairing sophisticated metro wholesale grids (DWU, Fort Worth, TRWD, NTMWD) with hundreds of undercapitalized rural utilities losing 30%–50% of water through cracked clay-soil mains and struggling with natural arsenic/radionuclides. Targeting Texas Water Fund grants to regional tie-ins and leak elimination delivers far higher health return than patching isolated micro-wells.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: compare rural Texas consolidation pipelines into metro/regional wholesale districts against standalone small-system RO+evaporation-pond skids under 105F peak evaporation and winter freeze-event holdouts.
- [source](https://www.saws.org/)

## Hub notes and sources

**San Antonio Water System (SAWS) — Vista Ridge, Brackish Desal, ASR & Edwards Aquifer Grid** (`saws_san_antonio_diversified_hub`)
  - Source water: Edwards Aquifer, Carrizo-Wilcox (Vista Ridge 142-mi pipeline), H2Oaks Brackish Desal & ASR
  - Texas's premier arid-growth supply-diversification hub serving ~2.6M residents, cutting reliance on the drought-restricted Edwards Aquifer via the $900M 142-mile Vista Ridge regional pipeline (~45 MGD), H2Oaks brackish desalination, and large-scale aquifer storage and recovery (ASR). [source](https://www.saws.org/)
