# Hawaii: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Hawaii paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~631,389 hub residents with **+60 MGD** combined average-day firm headroom ($309.7M–$1,200M anchor capital, **$491–1,901/person**), paired with **2** priority regionalization corridor case studies ($309.7M–$1,200M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Honolulu Board of Water Supply (BWS) — Oahu Integrated Basal-Aquifer Grid & Red Hill Replacement | 8 | 145 / 175 MGD | 205 / 220 MGD | **60 MGD** | $309.7M–$1,200M ($491/person) |

## Standalone vs. regional engineering comparisons

### Oahu Red Hill Aquifer Crisis (Honolulu & Waipahu/Ewa): Lost 20% Urban Well Capacity vs. New Inland Wells, Reuse & Kalaeloa Desal (2025)

- **Corridor:** Southern Oahu Basal Aquifer Corridor (Halawa, Honolulu & Ewa/Kalaeloa) · **Cities:** Honolulu–Windward–Pearl Harbor (BWS), Waipahu–Ewa–Waianae (Oʻahu)
- **Standalone path:** Operate Oahu's urban core with three major shafts (~15–20% of metro capacity) offline indefinitely after the 2021 Navy Red Hill fuel spill ($310M–$1.2B) ($309.7M–$1,200M)
- **Tracked standalone projects in `data/fixes.toml`:** $309.7M–$1,200M
- **Regional path:** Pair federal P-716 aquifer-remediation treatment + replacement upland wells with Honouliuli recycled-water expansion & Kalaeloa brackish desal (cost not publicly released yet)
- **Outcome:** Navy defueled Red Hill tanks in 2024; Honolulu BWS holding Halawa Shaft offline while constructing replacement wells & Kalaeloa desal
- **Why:** Oahu already has single-agency island governance (Honolulu BWS), which allowed instant cross-island pumping redistribution when the 2021 Red Hill jet-fuel leak forced shutdown of the 11.8 MGD Halawa Shaft and neighboring wells. Without replacement upland wells, Honouliuli industrial reuse, and Kalaeloa brackish desalination, southern Oahu faces summer pumping restrictions and saltwater upconing.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize Oahu basal-lens sustainable yield, Kalaeloa brackish desal dispatch, and Red Hill P-716 plume-capture pumping under El Nino drought and saltwater-upconing holdouts.
- [source](https://www.boardofwatersupply.com/)

### Neighbor Islands (Maui Wailuku/Lahaina, Hawaii Island Hilo & Kauai Lihue): Wildfire/Drought Vulnerability & Isolated County Grids (2025)

- **Corridor:** Maui (Central/West), Hawaii Island (Hilo/Kona) & Kauai (Lihue–Kapaa) · **Cities:** Wailuku / Central Maui, Hilo (Hawaiʻi Island), Lihue–Kapaa (Kauaʻi)
- **Standalone path:** Island-isolated county grids facing wildfire pipe depressurization/VOC contamination (2023 Lahaina fire), drought & 88,000 legacy cesspools
- **Regional path:** Harden island county grids with fire-flow storage/backup power, Upcountry/West Maui interconnects & accelerated cesspool-to-sewer conversion (cost not publicly released yet)
- **Outcome:** Maui DWS rebuilding Lahaina water infrastructure post-2023 fire; Hawaii Act 125 mandates cesspool conversion statewide by 2050
- **Why:** Hawaii's county-by-county Departments of Water Supply already prevent municipal fragmentation on each island, yet ocean separation means zero inter-island backup. The 2023 Lahaina wildfire showed how power loss and depressurized mains leave hydrants dry and draw toxic benzene/VOCs into surviving pipes—making buried backup power, fire-flow storage, and watershed recharge the top Neighbor Island priorities.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: stress-test West/Central Maui and Kona/Hilo distribution pressure zones, elevated fire-flow storage, and backup power under extreme wind-driven wildfire and drought holdouts.
- [source](https://www.boardofwatersupply.com/)

## Hub notes and sources

**Honolulu Board of Water Supply (BWS) — Oahu Integrated Basal-Aquifer Grid & Red Hill Replacement** (`honolulu_bws_oahu_hub`)
  - Source water: Koolau Volcanic Basal Aquifers (freshwater lenses) + planned Red Hill P-716 remediation & replacement wells
  - Hawaii's single island-wide municipal authority for Oahu (~1 million residents across Honolulu, Pearl City, Waipahu & Windward/Leeward corridors), managing a $309.7M–$1.2B federal/local Red Hill jet-fuel plume mitigation and new-source replacement program after shutting down the 11.8 MGD Halawa Shaft. [source](https://www.boardofwatersupply.com/)
