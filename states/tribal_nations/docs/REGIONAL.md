# Tribal Nations (Indian Country): regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Tribal Nations (Indian Country) paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 2 core regional hub(s) covering ~19,123 hub residents with **+10.9 MGD** combined average-day firm headroom ($1,375M–$1,925M anchor capital, **$71,903–100,664/person**), paired with **2** priority regionalization corridor case studies ($1,375M–$1,925M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Navajo-Gallup Water Supply Project (USBR / NTUA) — San Juan & Cutter Laterals | 43 | 24 / 33.7 MGD | 33.7 / 33.7 MGD | **9.7 MGD** | $1,350M–$1,900M ($88,623/person) |
| Hopi Arsenic Mitigation Project (HAMP) — Regional Clean-Aquifer Wellfield & Transmission System | 6 | 0.8 / 1.4 MGD | 2 / 2.5 MGD | **1.2 MGD** | $25M ($6,427/person) |

## Standalone vs. regional engineering comparisons

### Southwest Indian Country (Navajo-Gallup & Hopi HAMP): Unpiped Homes & Arsenic/Uranium Wells vs. Regional Federal Pipelines (2025)

- **Corridor:** Four Corners / Colorado Plateau (Navajo Nation & Hopi Reservation) · **Cities:** Navajo Nation — Shiprock / Farmington Rural (NTUA), Navajo Nation — Window Rock / Fort Defiance (NTUA), Hopi Tribe — Polacca (AZ)
- **Standalone path:** Tens of thousands of Navajo/Hopi households hauling water in truck tanks or drawing high-arsenic/uranium legacy wells ($1.375B–$1.925B federal anchors) ($1,375M–$1,925M)
- **Tracked standalone projects in `data/fixes.toml`:** $1,375M–$1,925M
- **Regional path:** Complete Navajo-Gallup (33.7 MGD / 43 chapters) + Hopi HAMP regional pipelines paired with permanent IHS/NTUA O&M & last-mile home hookups (cost not publicly released yet)
- **Outcome:** Cutter Lateral operating; San Juan Lateral & full Navajo-Gallup completion extended toward 2029 with IIJA Indian Water Rights Settlement funds
- **Why:** Roughly 30% of Navajo Nation households historically lacked piped indoor water—paying 10x–20x urban rates in time and fuel to haul water—while Hopi mesa villages endured decades of natural arsenic violations. Federal regional pipelines like Navajo-Gallup and HAMP solve raw supply permanently, but must be paired with funded last-mile home plumbing hookups and recurring O&M budgets so remote distribution lines stay reliable.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize Navajo-Gallup San Juan Lateral booster pumping + chapter-level storage tanks and Hopi HAMP arsenic-blending schedules under Colorado River Basin drought and remote-desert O&M staffing holdouts.
- [source](https://www.epa.gov/tribaldrinkingwater)

### Northern Plains & Northwest Tribal Systems (Standing Rock, Fort Washakie, Warm Springs & Mni Wiconi): Recurring O&M Gaps vs. Regional Pipelines (2025)

- **Corridor:** Missouri River Plains (Standing Rock/Mni Wiconi), Wind River (WY) & Columbia Plateau (Warm Springs, OR) · **Cities:** Standing Rock Sioux Tribe — Standing Rock RWS (ND/SD), Wind River Reservation — Fort Washakie (WY), Warm Springs Reservation — Warm Springs WTP (OR), Pala Band of Mission Indians — Pala North (CA), Mashantucket Pequot Tribal Nation (CT)
- **Standalone path:** 748 scattered Tribal CWS facing $4.07B EPA DWINSA need, severe operator turnover & chronic boil-water orders (e.g., Warm Springs aging pipes)
- **Regional path:** Pair Bureau of Reclamation Tribal regional pipelines (Mni Wiconi 13.4–20 MGD, Standing Rock MR&I) with tribal circuit-rider operator cooperatives & funded O&M reserves (cost not publicly released yet)
- **Outcome:** Mni Wiconi (Pine Ridge/Rosebud/Lower Brule) & Standing Rock MR&I proved regional Missouri River pipelines work, yet O&M funding lags capital grants
- **Why:** Unlike states, Indian Country's 748 active Tribal CWS span sovereign nations across 35+ states—meaning 'regionalization' takes two forms: multi-reservation federal pipelines in the Plains/Southwest (Mni Wiconi, Navajo-Gallup, Garrison/MR&I) and inter-tribal circuit-rider operator/engineering cooperatives (ITCA, ANTHC, USET) that keep small, remote plants compliant after federal construction grants end.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: evaluate total 30-year lifecycle cost (capex + recurring O&M + remote operator dispatch) of regional Tribal pipeline trunks vs. standardized modular membrane skids across rural reservations.
- [source](https://www.epa.gov/tribaldrinkingwater)

## Hub notes and sources

**Navajo-Gallup Water Supply Project (USBR / NTUA) — San Juan & Cutter Laterals** (`navajo_gallup_regional_pipeline_hub`)
  - Source water: San Juan River (37,764 AF/yr = ~33.7 MGD surface diversion via 300+ miles of regional pipeline)
  - America's largest Tribal regional drinking-water project ($1.35B–$1.9B Bureau of Reclamation build): over 300 miles of pipeline delivering ~33.7 MGD of treated San Juan River water to 43 Navajo Nation chapters, the Jicarilla Apache Nation, and Gallup, NM (~250,000 future residents) to end decades of water hauling. [source](https://www.epa.gov/tribaldrinkingwater)

**Hopi Arsenic Mitigation Project (HAMP) — Regional Clean-Aquifer Wellfield & Transmission System** (`hopi_hamp_regional_arsenic_hub`)
  - Source water: Low-arsenic regional Turquoise/N-Aquifer wellfield replacing contaminated mesa village wells
  - Multi-agency EPA/IHS/BIA regional project ($25M+ core build) piping naturally low-arsenic groundwater across Hopi First and Second Mesa villages to permanently end decades of >10 ppb arsenic SDWIS health violations. [source](https://www.epa.gov/tribaldrinkingwater)
