# Tribal Nations (Indian Country): regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Tribal Nations (Indian Country) paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 2 core regional hub(s) covering ~19,123 hub residents with **+10.9 MGD** combined average-day firm headroom ($1,375M–$1,925M anchor capital, **$71,903–100,664/person**), paired with **2** priority regionalization corridor case studies ($1,375M–$1,925M tracked corridor project capital).

## Core regional supply & treatment hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Navajo-Gallup Water Supply Project (USBR / NTUA) — San Juan & Cutter Laterals | 43 | 24 / 33.7 MGD | 33.7 / 33.7 MGD | **9.7 MGD** | $1,350M–$1,900M ($88,623/person) |
| Hopi Arsenic Mitigation Project (HAMP) — Regional Clean-Aquifer Wellfield & Transmission System | 6 | 0.8 / 1.4 MGD | 2 / 2.5 MGD | **1.2 MGD** | $25M ($6,427/person) |

## Standalone vs. regional engineering comparisons

### Southwest Indian Country (Navajo-Gallup & Hopi HAMP): Unpiped Homes & Arsenic/Uranium Wells vs. Regional Federal Pipelines (2025)

- **Corridor:** Four Corners / Colorado Plateau (Navajo Nation & Hopi Reservation) · **Cities:** Navajo Nation — Shiprock / Farmington Rural (NTUA), Navajo Nation — Window Rock / Fort Defiance (NTUA), Hopi Tribe — Polacca (AZ)
- **Standalone path:** Tens of thousands of Navajo/Hopi households hauling water in truck tanks or drawing high-arsenic/uranium legacy wells ($1.375B–$1.925B federal anchors)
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

## CortenForge Goodhart-gated physical model: Northern Plains, NW & Eastern Tribal Hubs (Warm Springs, Standing Rock, Wind River & Mashantucket)

Generated by `cortenforge 0.10.0 (models/corridor_engine/tribal_plains_nw_om_hubs)` (`data/models/tribal_plains_nw_om_hubs.toml`). Warm Springs 14.0 ppb Lead, Standing Rock 6.27 ppb, 52k Tribal PFAS & O&M Cliff locks in $445.0M capex ($744M 20-yr NPV) — while low-capex proxies drop to 93% drought-outage coverage and spike to 7.8 ppb tap lead during excavation. CortenForge certifies 4 MGD regional backup transfer via a 24-in AWWA trunk, 5.9-yr pooled block LSLR (14.0 -> 2.00 ppb), and 100% OCCT/leak remediation for $337.0M capex ($3547/person) — passing 9/9 checks at $14.69/mo and saving $108.0M capex & $312.0M 20-yr NPV.

> **Anchors vs. assumptions:** Anchored to Warm Springs OR (4k; 14.0 ppb lead / 1 vio), Standing Rock ND/SD (7k; 6.27 ppb lead / 1 vio), Wind River Fort Washakie WY (3k; 9.3 ppt PFOA / 4.0 ppb lead), Mashantucket Pequot CT (22k; 7.4 ppt PFOA), 748 Tribal CWS (123 vio / 86 SVs), and 92% IHS/EPA/USBR trust share.

| Scenario | Capex (2026$) | $/Person | 20-yr NPV | Stressed NPV | Key Physics | Goodhart Gate |
|---|---:|---:|---:|---:|---|---|
| Warm Springs 14.0 ppb Lead, Standing Rock 6.27 ppb, 52k Tribal PFAS & O&M Cliff | **$445.0M** | $4,684 | $744.0M | $907.7M | Warm Springs 14 ppb Lead · Standing Rock 6.27 ppb · 86 Tribal Serious Violators · $744M NPV | FAIL (3/9) |
| Naive Slow-LSLR Proxy (Caught by Sub-Zero Outage & Excavation Lead Holdouts) | **$262.7M** | $2,765 | $382.2M | $464.6M | 93% outage cov · 7.8 ppb lead shock · 17.5-yr LSLR (fails) | FAIL (4/9) |
| Goodhart-Gated Tribal Regional Hub, Zero-Lead & Permanent O&M Program (4 MGD Backup + 24-in Trunk + 5.9-yr LSLR) | **$337.0M** | $3,547 | $432.0M | $523.1M | 2.00 ppb lead · 5.9-yr LSLR · 100% OCCT · $14.69/mo | **PASS (9/9)** |

| Type | Goodhart Gate Check | Actual | Requirement | Result |
|---|---|---:|---|---|
| CODE | Post-LSLR Metro Tap Lead (from 14.0 ppb Peak) | 2.00 ppb | <= 2.30 ppb | **PASS** |
| CODE | Pooled Full Lead Line Replacement Horizon (EPA 2037 LCRI) | 5.93 yr | <= 10.00 yr | **PASS** |
| CODE | Fort Washakie/Mashantucket PFAS Polishing, 86-SV Cure & Permanent Tribal O&M | 100.00 % | >= 92.00 % | **PASS** |
| CODE | AWWA Regional Redundancy Trunk Peak Velocity | 5.66 ft/s | <= 6.00 ft/s | **PASS** |
| CODE | Net Monthly Household Bill Delta (96% IHS/EPA/USBR/BIA Federal Trust + BIL Tribal LSLR/EC) | 14.69 $/mo | <= 15.50 $/mo | **PASS** |
| HOLDOUT | Unseen -28% Plains/NW Drought & Sub-Zero Main-Break Backup Coverage | 103.46 % | >= 100.00 % | **PASS** |
| HOLDOUT | Unseen +45% Street-Excavation Lead Disturbance Ceiling | 2.90 ppb | <= 4.50 ppb | **PASS** |
| HOLDOUT | Unseen +30% Peak Summer / Tunnel-Bypass Transfer Velocity | 7.36 ft/s | <= 7.50 ft/s | **PASS** |
| HOLDOUT | Unseen +20% Capex / +25% O&M vs. Siloed Urban Patches | 523.15 $M | <= 743.99 $M | **PASS** |

## CortenForge Goodhart-gated physical model: Southwest Indian Country (Navajo-Gallup, Hopi HAMP & Pala): Water-Hauling Economics, 18 ppb Arsenic & 12.5 ppm Nitrate

Generated by `cortenforge 0.10.0 (models/corridor_engine/tribal_sw_navajo_hopi_pipelines)` (`data/models/tribal_sw_navajo_hopi_pipelines.toml`). Perpetual water-hauling across 32% unpiped Navajo/Hopi homes ($130/kgal) plus fragmented well patches locks in $680.0M capex ($1332M 20-yr societal NPV) — while low-hookup proxies leave 32% hauling water and 8.5 ppb Hopi arsenic. CortenForge certifies 100.0% piped hookups (32% -> 1.9% unpiped), 9.6-min Hopi GFO arsenic adsorption (18.0 -> 1.80 ppb), Pala IX nitrate (12.5 -> 2.20 ppm) & Window Rock TTHM (24.8 ppb), and a 42-in spine for $565.3M capex — passing 9/9 checks at $16.46/mo blended burden and saving $114.7M capex & $500.2M NPV.

> **Anchors vs. assumptions:** Coupled hauling-vs.-piped unit economics ($130/kgal hauling vs. $4.50/kgal piped) + separate GFO adsorptive arsenic & IX nitrate kinetics anchored to Navajo NTUA (Window Rock 84.4 ppb TTHM / Shiprock), Hopi Polacca (18.0 ppb arsenic / 3 vios), Pala North (12.5 ppm nitrate / 6.1 ppt PFOA / 2 vios), and 95% USBR/IHS/EPA federal trust funding.

| Scenario | Capex (2026$) | $/Person | 20-yr NPV | Stressed NPV | Key Physics | Goodhart Gate |
|---|---:|---:|---:|---:|---|---|
| Perpetual $130/kgal Water-Hauling (32% Unpiped) & Isolated Well Patches | **$680.0M** | $4,690 | $1332.3M | $1631.4M | 32% unpiped · 18 ppb As · 12.5 ppm NO3 · $1332M NPV | FAIL (2/9) |
| Naive Low-Hookup Proxy (Caught by Unpiped Hauling, Arsenic & O&M Trust Holdouts) | **$164.3M** | $1,133 | $754.7M | $935.1M | 32% unpiped · 8.5 ppb As · 12.5 ppm NO3 (fails) | FAIL (1/9) |
| Goodhart-Gated Southwest Tribal Pipeline (100% Piped + 9.6-min GFO As + IX NO3 + 42-in) | **$565.3M** | $3,899 | $832.2M | $1011.9M | 1.9% unpiped · 1.80 ppb As · 2.20 ppm NO3 · $16.46/mo | **PASS (9/9)** |

| Type | Goodhart Gate Check | Actual | Requirement | Result |
|---|---|---:|---|---|
| CODE | Remaining Unpiped Water-Hauling Homes (from 32.0% Baseline) | 1.92 % | <= 3.00 % | **PASS** |
| CODE | Finished Hopi Polacca Arsenic via Ferric-Oxide GFO (from 18.0 ppb) | 1.80 ppb | <= 2.20 ppb | **PASS** |
| CODE | Finished Pala North Nitrate via Anion-Exchange IX (from 12.5 ppm) | 2.20 ppm | <= 2.50 ppm | **PASS** |
| CODE | AWWA Regional Tribal Pipeline Peak Velocity | 4.42 ft/s | <= 6.00 ft/s | **PASS** |
| CODE | Blended Monthly Household Water Burden (Piped + Remaining Haul, 95% Federal Trust) | 16.46 $/mo | <= 18.00 $/mo | **PASS** |
| HOLDOUT | Unseen +45% Drought Deep-Well Arsenic Surge at Hopi (26.1 ppb Raw) | 2.61 ppb | <= 3.50 ppb | **PASS** |
| HOLDOUT | Unseen +40% Ag Nitrate / Storm TTHM Surge (17.5 ppm Nitrate / 118 ppb TTHM) | 3.08 ppm | <= 4.00 ppm | **PASS** |
| HOLDOUT | Unseen Permanent Federal Tribal O&M & Operator-Pay Trust Audit | 98.07 % | >= 92.00 % | **PASS** |
| HOLDOUT | Unseen +20% Capex / +25% O&M vs. Perpetual Water-Hauling Baseline | 1004.60 $M | <= 1332.34 $M | **PASS** |

## Hub notes and sources

**Navajo-Gallup Water Supply Project (USBR / NTUA) — San Juan & Cutter Laterals** (`navajo_gallup_regional_pipeline_hub`)
  - Source water: San Juan River (37,764 AF/yr = ~33.7 MGD surface diversion via 300+ miles of regional pipeline)
  - America's largest Tribal regional drinking-water project ($1.35B–$1.9B Bureau of Reclamation build): over 300 miles of pipeline delivering ~33.7 MGD of treated San Juan River water to 43 Navajo Nation chapters, the Jicarilla Apache Nation, and Gallup, NM (~250,000 future residents) to end decades of water hauling. [source](https://www.epa.gov/tribaldrinkingwater)

**Hopi Arsenic Mitigation Project (HAMP) — Regional Clean-Aquifer Wellfield & Transmission System** (`hopi_hamp_regional_arsenic_hub`)
  - Source water: Low-arsenic regional Turquoise/N-Aquifer wellfield replacing contaminated mesa village wells
  - Multi-agency EPA/IHS/BIA regional project ($25M+ core build) piping naturally low-arsenic groundwater across Hopi First and Second Mesa villages to permanently end decades of >10 ppb arsenic SDWIS health violations. [source](https://www.epa.gov/tribaldrinkingwater)
