# Kansas: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Kansas paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~395,699 hub residents with **+62 MGD** combined average-day firm headroom ($500M–$573M anchor capital, **$1,264–1,448/person**), paired with **2** priority regionalization corridor case studies ($500M–$573M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| City of Wichita — Northwest Water Facility (120 MGD Replacement Plant) & Equus Beds ASR | 9 | 58 / 102 MGD | 120 / 120 MGD | **62 MGD** | $500M–$573M ($1,264/person) |

## Standalone vs. regional engineering comparisons

### South-Central Kansas (Wichita 120-MGD Northwest Plant): Aging Single-Plant Fragility vs. Regional ASR-Backed Wholesale (2025)

- **Corridor:** Sedgwick & Harvey Counties (Wichita Metro) · **Cities:** Wichita
- **Standalone path:** Suburban Sedgwick County towns pumping salt-plume-threatened local wells while Wichita ran a century-old legacy plant ($500M–$573M replacement) ($500M–$573M)
- **Tracked standalone projects in `data/fixes.toml`:** $500M–$573M
- **Regional path:** Anchor 9-community regional wholesale supply on Wichita's new 120 MGD Northwest Water Facility + Equus Beds ASR hydraulic salinity barrier (cost not publicly released yet)
- **Outcome:** Wichita Northwest Water Facility nearing completion via EPA WIFIA + KDHE SRF financing, securing 50-year metro supply
- **Why:** Wichita's Equus Beds ASR project recharges treated Little Arkansas River high flows underground to create both a multi-year drought bank and a hydraulic barrier holding back natural/oilfield chloride plumes. Pairing that ASR bank with the new 120 MGD plant gives surrounding Sedgwick County suburbs clean, drought-resilient wholesale water at metro scale.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize Cheney Reservoir surface draw, Equus Beds ASR recharge/recovery, and chloride-plume barrier pressures under multi-year Plains drought holdouts.
- [source](https://www.wichita.gov/520/Northwest-Water-Facility)

### Northeast Kansas Corridor (WaterOne 200 MGD, KC KS, Topeka & Fort Riley): Regional Wholesale vs. High Plains Nitrate/Ogallala Stress (2025)

- **Corridor:** Kansas River Valley & Johnson/Wyandotte Metro (WaterOne, KCK, Topeka) · **Cities:** Johnson County (WaterOne), Kansas City, KS (BPU), Topeka, Fort Riley (FRUSI WTP)
- **Standalone path:** Small central/western Kansas farm towns facing agricultural nitrate (>10 mg/L), PFAS near bases & Ogallala Aquifer depletion
- **Regional path:** Replicate WaterOne's 200 MGD multi-city Johnson County wholesale model & expand Kansas Public Wholesale Water Supply Districts (PWWSDs) (cost not publicly released yet)
- **Outcome:** WaterOne (200 MGD Hansen plant w/ ozone) serves 17+ Johnson County cities reliably; Kansas PWWSDs consolidate rural districts
- **Why:** Johnson County's WaterOne (200 MGD production drawing Kansas and Missouri rivers with advanced ozone treatment) proves Kansas's public water district model delivers top-tier quality and scale across 17 municipalities. Extending Kansas's Public Wholesale Water Supply District model to nitrate-impacted rural river valleys cuts duplicate small-town RO/ion-exchange capital.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: compare PWWSD regional transmission pipelines from Kansas/Missouri River alluvial hubs against standalone rural nitrate/arsenic treatment plants under 5.0 mg/L health-bar nitrate holdouts.
- [source](https://www.waterone.org/)

## Hub notes and sources

**City of Wichita — Northwest Water Facility (120 MGD Replacement Plant) & Equus Beds ASR** (`wichita_northwest_equus_hub`)
  - Source water: Cheney Reservoir (surface water) & Equus Beds Aquifer Storage and Recovery (ASR)
  - South-Central Kansas's regional wholesale backbone (~396k retail + 8 suburban contract cities), replacing an 80-year-old plant with the $500M–$573M 120-MGD Northwest Water Facility backed by Equus Beds ASR drought banking. [source](https://www.wichita.gov/520/Northwest-Water-Facility)
