# Wyoming: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Wyoming paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~64,165 hub residents with **+21 MGD** combined average-day firm headroom ($20M–$100M anchor capital, **$312–1,558/person**), paired with **2** priority regionalization corridor case studies ($20M–$100M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Cheyenne BOPU — R.L. Sherard Water Treatment Plant | 3 | 14 / 29 MGD | 35 / 47.7 MGD | **21 MGD** | $20M–$100M ($312/person) |

## Standalone vs. regional engineering comparisons

### Southeast Wyoming I-80 Corridor (Cheyenne & Laramie): Isolated Fringe Wells vs. Trans-Basin Surface Backbone & LSLR (2025)

- **Corridor:** Laramie & Albany Counties (I-80 Front Range) · **Cities:** Cheyenne, Laramie
- **Standalone path:** Patch fringe subdivisions on declining High Plains groundwater while pacing legacy city LSLR ($20M–$100M) ($20M–$100M)
- **Tracked standalone projects in `data/fixes.toml`:** $20M–$100M
- **Regional path:** Pair Sherard WTP firm capacity headroom with coordinated Laramie County satellite extensions & accelerated LSLR (cost not publicly released yet)
- **Outcome:** Cheyenne BOPU advancing LSLR inventory/replacement and Sherard capacity master planning
- **Why:** Semi-arid eastern Wyoming depends heavily on finite snowpack and Ogallala/High Plains groundwater, while older downtown cores in Cheyenne and Laramie still carry century-old galvanized and lead service lines. Concentrating peri-urban growth onto Cheyenne's trans-basin surface backbone prevents fragmented private-well nitrate/arsenic exposure and spreads distribution-modernization debt across a growing customer base.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize Sherard WTP drought-year reservoir storage buffers and suburban transmission tie-ins against High Plains aquifer depletion and 2037 federal LSLR replacement schedules.
- [source](https://www.cheyennebopu.org/)

### Central Wyoming Regional Water System (Casper 35-MGD Wholesale) vs. Isolated Small-Town Systems (Riverton, Gillette) (2025)

- **Corridor:** Natrona, Fremont & Campbell Counties · **Cities:** Casper, Riverton, Gillette
- **Standalone path:** Small mountain/basin municipalities running standalone surface/groundwater plants with thin operator benches
- **Regional path:** Replicate Casper's Central Wyoming Regional Water System (35 MGD wholesale JPA serving 5+ communities) & Madison regional pipeline model (cost not publicly released yet)
- **Outcome:** CWRWS operating as Wyoming's benchmark joint-powers wholesale hub; distant basin towns remain standalone
- **Why:** Casper's Central Wyoming Regional Water System (35 MGD North Platte River / alluvial treatment serving Casper, Mills, Bar Nunn, Evansville, and Wardwell) and Gillette's Madison Pipeline prove Wyoming's Joint Powers Board model works across long semi-arid distances when Wyoming Water Development Commission (WWDC) grants fund regional transmission trunks. Extending regional wholesale governance to neighboring rural districts and Wind River Basin communities facing PFAS or DBP spikes cuts duplicate plant O&M.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: benchmark WWDC-grant-assisted regional transmission trunks (per-mile semi-arid burial vs. pumping energy) against standalone small-town PFAS/arsenic treatment skids across Natrona and Fremont Counties.
- [source](https://www.casperwy.gov/)

## Hub notes and sources

**Cheyenne BOPU — R.L. Sherard Water Treatment Plant** (`cheyenne_sherard_wtp`)
  - Source water: Stage I/II trans-basin surface reservoirs (Medicine Bow & Sierra Madre snowmelt) plus wellfields
  - Southeast Wyoming's flagship 35 MGD firm (47.7 MGD master-plan re-rated) surface-water filtration hub fed by trans-basin mountain reservoirs, anchoring regional growth while tackling legacy core-city lead service lines ($20M–$100M inventory & replacement program). [source](https://www.cheyennebopu.org/)
