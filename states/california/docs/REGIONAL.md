# California: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in California paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 2 core regional hub(s) covering ~5,284,503 hub residents with **+1,045 MGD** combined average-day firm headroom ($21,400M–$26,400M anchor capital, **$4,050–4,996/person**), paired with **2** priority regionalization corridor case studies ($21,400M–$26,400M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| LADWP & Metropolitan Water District of Southern California — 5-Plant Imported & Pure Water LA Hub | 26 | 1,450 / 1,950 MGD | 2,360 / 2,360 MGD | **910 MGD** | $20,000M–$25,000M ($5,161/person) |
| City of San Diego — Pure Water San Diego Potable Reuse & Regional Filtration Grid | 5 | 155 / 215 MGD | 290 / 320 MGD | **135 MGD** | $1,400M ($994/person) |

## Standalone vs. regional engineering comparisons

### Southern California Mega-Basin (LA, MWD & San Diego): Volatile Colorado/Delta Imports vs. Regional Potable Reuse (2025)

- **Corridor:** South Coast Hydrologic Region (Los Angeles, Orange & San Diego Counties) · **Cities:** Los Angeles (LADWP), San Diego
- **Standalone path:** Remain dependent on drought-shrinking Colorado River & Bay-Delta imports with separate local desal/wellhead fixes ($21.4B–$26.4B LA + SD anchors) ($21,400M–$26,400M)
- **Tracked standalone projects in `data/fixes.toml`:** $21,400M–$26,400M
- **Regional path:** Pair Pure Water San Diego (83 MGD), Pure Water Southern California (MWD 150 MGD) & Pure Water LA with MWD's regional pipe grid & basin recharge (cost not publicly released yet)
- **Outcome:** Pure Water San Diego Phase 1 under construction; MWD & LADWP advancing multi-billion-dollar regional potable reuse backbone
- **Why:** Colorado River aridification and Bay-Delta environmental pumping limits exposed Southern California's reliance on imported water—even inside MWD's 2,360 MGD wholesale grid. Building Singapore NEWater-scale indirect and direct potable reuse (now permitted under California's 2024 DPR regulations) turns coastal wastewater discharges into a permanent, drought-proof freshwater hub.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize Pure Water Southern California / LA / San Diego RO+UV-AOP capacity, groundwater basin recharge storage, and MWD imported-water dispatch under -30% Colorado River Compact cuts and PFAS/1,2,3-TCP holdouts.
- [source](https://www.ladwp.com/)

### Central Valley & Northern CA (Fresno, Sacramento, San Jose): Failing Rural Arsenic/Nitrate Systems vs. Urban Consolidation (2025)

- **Corridor:** San Joaquin Valley (Fresno), Sacramento Valley & Silicon Valley (San Jose) · **Cities:** Fresno, Sacramento, San Jose (San Jose Water)
- **Standalone path:** Nearly 400 failing/at-risk small California systems (mostly Central Valley rural communities) exceeding arsenic, nitrate, uranium & 1,2,3-TCP limits
- **Regional path:** Use CA SAFER fund ($130M/yr) & mandatory consolidation authority to tie fringe Central Valley communities onto Fresno/regional surface-water hubs (cost not publicly released yet)
- **Outcome:** California SWRCB SAFER program consolidating dozens of failing small systems, though hundreds remain non-compliant across San Joaquin Valley
- **Why:** California pairs world-class urban reuse leaders (San Diego, Orange County, Santa Clara Valley) with America's most acute rural drinking-water equity gap in the Central Valley—where agricultural nitrate, legacy 1,2,3-TCP fumigant, and natural arsenic contaminate shallow wells serving low-income farmworker towns. Fresno's shift from pure groundwater to surface filtration + recharge proves urban hubs can absorb adjacent failing fringe systems when SAFER pays the pipe tie-in.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: prioritize SAFER physical pipeline consolidations into Fresno/Central Valley municipal hubs vs. regionalized point-of-entry/small-hub RO+GAC plants under SGMA groundwater-pumping limits and 1,2,3-TCP/arsenic holdouts.
- [source](https://www.mwdh2o.com/)

## Hub notes and sources

**LADWP & Metropolitan Water District of Southern California — 5-Plant Imported & Pure Water LA Hub** (`ladwp_mwd_socal_hub`)
  - Source water: LA Aqueduct, State Water Project & Colorado River (MWD 2,360 MGD across 5 plants) plus Pure Water LA reuse
  - North America's largest regional water wholesale network: MWD's five regional plants (Jensen 750, Weymouth 520, Diemer 520, Skinner 350, Mills 220 = 2,360 MGD) serving ~19 million Southern Californians, now pivoting toward climate-proof local potable reuse led by LADWP's $20B–$25B Pure Water Los Angeles program. [source](https://www.mwdh2o.com/)

**City of San Diego — Pure Water San Diego Potable Reuse & Regional Filtration Grid** (`san_diego_pure_water_hub`)
  - Source water: Imported MWD/Colorado River surface water transitioning to Pure Water potable reuse (30 MGD Phase 1 -> 83 MGD)
  - Southern California's benchmark drought-proof pivot: San Diego's $1.4B Phase 1 Pure Water program (30 MGD purified water via RO/UV-AOP into Miramar Reservoir, scaling to 83 MGD / nearly half the city's supply) directly displaces volatile imported Colorado River water. [source](https://www.sandiego.gov/public-utilities/sustainability/pure-water-sd)
