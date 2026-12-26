# Utah: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Utah paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~383,612 hub residents with **+205 MGD** combined average-day firm headroom ($140M anchor capital, **$365/person**), paired with **2** priority regionalization corridor case studies ($140M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Salt Lake City & Metropolitan Water District / Jordan Valley — Little Cottonwood (113 MGD), Jordan Valley (180 MGD) & City Creek Plants | 15 | 175 / 315 MGD | 380 / 410 MGD | **205 MGD** | $140M ($365/person) |

## Standalone vs. regional engineering comparisons

### Wasatch Front Regional Conservancy Grid (Salt Lake City, West Jordan, Granger-Hunter & Provo): Seismic Risk & High Per-Capita Outdoor Use (2025)

- **Corridor:** Salt Lake & Utah Valleys (Wasatch Front) · **Cities:** Salt Lake City, West Jordan, West Valley City (Granger-Hunter ID), Provo
- **Standalone path:** Rely on unreinforced pre-1960 canyon plants across the Wasatch Fault & America's highest lawn-irrigation demand ($140M City Creek seismic rebuild) ($140M)
- **Tracked standalone projects in `data/fixes.toml`:** $140M
- **Regional path:** Pair Jordan Valley Water Conservancy District (180 MGD) & Central Utah Water seismic interconnects with mandatory secondary-water metering & turf buybacks (cost not publicly released yet)
- **Outcome:** Salt Lake City rebuilding City Creek & Parleys plants to modern seismic codes; Utah requiring meters on secondary irrigation lines by 2030
- **Why:** Utah's Wasatch Front already benefits from strong regional wholesale districts (Jordan Valley WCD, Central Utah WCD, Weber Basin WCD), yet faces two massive physical risks: a Wasatch Fault earthquake severing canyon pipelines, and extreme unmetered outdoor lawn irrigation draining inflows to the shrinking Great Salt Lake. Seismic plant hardening plus universal secondary-water metering saves hundreds of millions in avoided new dams.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize Wasatch Front seismic pipe-looping (Jordan Valley + MWDSLS + SLC) with secondary-metering outdoor demand cuts under M7.0 Wasatch Fault and Great Salt Lake inflow-floor holdouts.
- [source](https://jvwcd.gov/)

### Southwest Utah Boom Corridor (St. George / Washington County): Single-River Virgin Basin vs. Regional Reuse & Conservation (2025)

- **Corridor:** Washington County (St. George & Virgin River Basin) · **Cities:** St. George
- **Standalone path:** Propose multi-billion-dollar 140-mile Lake Powell Pipeline despite Colorado River Basin structural deficit
- **Regional path:** Expand Washington County Water Conservancy District regional reuse reservoirs (Chief Toquer), strict turf limits & Virgin River efficiency (cost not publicly released yet)
- **Outcome:** Washington County WCD enacting SNWA-style nonfunctional turf bans and expanding regional reuse/storage while Lake Powell Pipeline remains stalled
- **Why:** St. George is one of the fastest-growing metro areas in America, relying almost entirely on the arid Virgin River. With Colorado River allocations shrinking, Washington County's shift toward SNWA-style indoor recycling, new-development grass bans, and local off-stream reuse reservoirs offers a far faster, cheaper regional path than speculative cross-basin mega-pipelines.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: compare Washington County 20-year regional potable/non-potable reuse + turf-removal yield against long-distance trans-basin pipeline NPV under -25% Colorado/Virgin River drought holdouts.
- [source](https://jvwcd.gov/)

## Hub notes and sources

**Salt Lake City & Metropolitan Water District / Jordan Valley — Little Cottonwood (113 MGD), Jordan Valley (180 MGD) & City Creek Plants** (`slc_wasatch_front_regional_hub`)
  - Source water: Wasatch Mountain canyons (Big/Little Cottonwood, Parleys, City Creek) & Deer Creek / Jordanelle Reservoirs
  - The Wasatch Front's interconnected mountain-canyon & conservancy-district grid (Jordan Valley 180 MGD + Little Cottonwood 113 MGD + Point of the Mountain 70 MGD + City Creek), anchored by Salt Lake City's $140M seismic rebuild of the City Creek 16-MGD filtration plant. [source](https://www.slc.gov/utilities/)
