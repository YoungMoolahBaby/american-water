# Louisiana: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Louisiana paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 2 core regional hub(s) covering ~527,281 hub residents with **+125 MGD** combined average-day firm headroom ($884.5M–$1,037M anchor capital, **$1,677–1,966/person**), paired with **2** priority regionalization corridor case studies ($884.5M–$1,037M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| SWBNO — Carrollton Water Treatment Plant (East Bank Mississippi River) | 1 | 144 / 180 MGD | 232 / 300 MGD | **88 MGD** | $848M–$1,000M ($2,532/person) |
| City of Shreveport — T.L. Amiss Water Purification Plant | 3 | 40 / 68 MGD | 77 / 77 MGD | **37 MGD** | $36.5M ($190/person) |

## Standalone vs. regional engineering comparisons

### Greater New Orleans East Bank (SWBNO & East Jefferson): Isolated Parish Systems vs. Interconnected Resilience (2025)

- **Corridor:** Orleans & Jefferson Parishes (Lower Mississippi River) · **Cities:** New Orleans (SWBNO), East Jefferson Parish (Metairie / Kenner)
- **Standalone path:** Maintain siloed parish plants & power grids (SWBNO $848M–$1B LSLR + 72%+ NRW loss) ($848M–$1,000M)
- **Tracked standalone projects in `data/fixes.toml`:** $848M–$1,000M
- **Regional path:** High-capacity Orleans–Jefferson emergency interconnect, DMA leak recovery & shared saltwater-wedge backup (cost not publicly released yet)
- **Outcome:** Siloed parish governance persists despite adjacent East Bank Mississippi River intakes
- **Why:** East Jefferson Parish (275k residents) maintains zero health violations and 2.65 ppb tap lead right across the parish line from SWBNO (335k residents, 71.7%–75.1% NRW loss, 2025 turbidity violation, and 4.1–4.2 ppt PFOA/PFOS). Both parishes faced the same 2023 Mississippi River saltwater wedge—yet remain institutionally separated on treatment, power reliability, and lead-line financing.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize SWBNO DMA leak-reduction pacing, dedicated Carrollton power reliability, and a bidirectional Orleans–Jefferson interconnect under low-river saltwater-wedge and Category-4 power-loss holdouts.
- [source](https://www.swbno.org)

### Louisiana Act 497 Consolidation: Fragmented Parish Districts vs. Regional Surface Hubs (2025)

- **Corridor:** Northwest & Florida Parishes (Caddo & Tangipahoa) · **Cities:** Shreveport, Tangipahoa Parish
- **Standalone path:** Keep 949 independent Louisiana community systems funding separate compliance retrofits ($36.5M)
- **Tracked standalone projects in `data/fixes.toml`:** $36.5M
- **Regional path:** Act 497 Water Sector Program consolidation into regional parish authorities with shared compliance engineering (cost not publicly released yet)
- **Outcome:** Act 497 grants prioritize consolidation, but 949 CWS remain fragmented with acute DBP & GWR violations
- **Why:** Louisiana's 949 community water systems span hundreds of tiny rural waterworks alongside strained parish districts like Tangipahoa (5 health violations in 2024–2026) and Shreveport (21 health violations since 2020, peaking at 157 ppb TTHM in Oct 2025). Consolidation incentives in the Water Sector Program only work when paired with hydraulic water-age controls so long rural pipes do not worsen disinfection byproducts.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: simulate rural consolidation main sizing, booster chloramination, and tank-turnover mixing so connecting smaller parish systems to Shreveport or Baton Rouge hubs reduces TTHMs below 80 ppb instead of raising distribution water age.
- [source](https://watersector.la.gov/)

## Hub notes and sources

**SWBNO — Carrollton Water Treatment Plant (East Bank Mississippi River)** (`swbno_carrollton`)
  - Source water: Mississippi River (surface water)
  - Historically rated up to 300 MGD, Carrollton produces ~144 MGD average daily flow for East Bank New Orleans—yet 71.7%–75.1% is lost as non-revenue water before reaching customers. Fixing distribution leaks and DMA pressure zones would unlock >80 MGD of 'phantom capacity' while cutting pumping energy, chemical costs, and turbidity/boil-water risk. [source](https://www.swbno.org)

**City of Shreveport — T.L. Amiss Water Purification Plant** (`shreveport_amiss`)
  - Source water: Cross Lake (surface water, supplemented by Twelve Mile Bayou)
  - Northwest Louisiana's primary surface-water plant (~40 MGD average, 60–77 MGD summer peak). Despite a $36.5M ozone disinfection upgrade, EPA SDWIS recorded 140–157 ppb TTHM MCL violations across four consecutive quarters into Jan 2026 alongside turbidity failures—highlighting the need for coupled organic-carbon removal, distribution water-age control, and regional Caddo/Bossier resilience. [source](https://www.shreveportla.gov/)
