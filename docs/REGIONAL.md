# Twin Cities & East Metro: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Twin Cities core river utilities (St. Paul Regional Water Services and Minneapolis Water Works) deliver large-scale plant economics while surrounding groundwater suburbs spend billions building isolated single-hazard plants. This page compiles real Minnesota regionalization vs. standalone engineering studies and sets up the physical modeling questions for CortenForge.

**Scale reality check:** Core river hubs average **$350/person** ($306M across ~875,300 residents) vs. **$1,978–2,330/person** across 11 tracked standalone suburban treatment projects ($778.4M–$916.9M across ~393,545 residents). In the East Metro 3M plume alone, tracked standalone bids now total **$545.9M–$646.9M** (**$2,801–3,319/person** across ~194,882 residents) — roughly double the 2021 conceptual estimate.

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Saint Paul Regional Water Services — McCarrons Plant | 14 | 40 / 70 MGD | 84 / 112 MGD | **44 MGD** | $250M ($556/person) |
| Minneapolis Water Works — Columbia Heights UF & Fridley | 8 | 56 / 85 MGD | 78 / 160 MGD | **22 MGD** | $56M ($132/person) |

## Standalone vs. regional engineering comparisons

### East Metro 3M PFAS Plume: Standalone City Plants vs. SPRWS Regional Option (2021)

- **Corridor:** East Metro (Washington & Dakota Counties) · **Cities:** Woodbury, Cottage Grove, Hastings, Lake Elmo, Oakdale
- **Standalone path:** 3M Plan Option 1: Individual city groundwater plants (chosen) ($302.5M)
- **Tracked standalone projects in `data/fixes.toml`:** $545.9M–$646.9M
- **Regional path:** 3M Plan Option 3: Pipe Mississippi River water via SPRWS to Oakdale/Lake Elmo + regional links ($299.1M)
- **Outcome:** Rejected regional Option 3; cities built standalone PFAS plants
- **Why:** East Metro suburbs strongly preferred groundwater independence and feared losing rate control to St. Paul (SPRWS). Yet real 2025–2028 standalone bids in just these tracked cities have already surged to $546M–$647M (more than double the 2021 conceptual estimate) while still leaving Cottage Grove's 14.9 pCi/L gross alpha / 4.0 pCi/L radium and Woodbury's 8.8 pCi/L gross alpha untreated.
- **Next engineering question (CortenForge):** Modeled in models/east_metro (12/12 Goodhart checks): a 4-city Washington County AWWA backbone + paid McCarrons expansion & local peak-shaving costs $269.2M capex vs. $477M–$578M standalone (break-even <= $2.81–$3.73/kgal), while crossing the Mississippi to Hastings is marginally costlier than local plants.
- [source](https://3msettlement.state.mn.us/projects/investing-east-metro-drinking-water)

### South St. Paul: Standalone PFAS Plant vs. Wholesale SPRWS Interconnection (2026)

- **Corridor:** Inner South Metro (directly bordering St. Paul & West St. Paul) · **Cities:** South St. Paul, Inver Grove Heights
- **Standalone path:** Build standalone PFAS treatment (~$6.6M est.) on top of $9.99M Well #3 radium plant ($16.59M)
- **Tracked standalone projects in `data/fixes.toml`:** $9.99M
- **Regional path:** Wholesale interconnection to bordering St. Paul Regional Water Services (SPRWS) (cost not publicly released yet)
- **Outcome:** PFAS Feasibility Study accepted Feb 17, 2026; decision pending
- **Why:** South St. Paul (~20,664 people) sits directly across the city line from SPRWS pipes (West St. Paul and St. Paul) and already carries a $9.99M PFA loan for Well #3 radium treatment plus $0.75/1,000 gal surcharges. The Feb 2026 consultant study explicitly weighed standalone GAC/RO treatment against connecting to SPRWS, though detailed interconnect cost figures are not yet posted in a public summary.
- **Next engineering question (CortenForge):** Modeled in models/interconnect (13/13 Goodhart checks): commercial 18–20 in AWWA main + N+1 booster + locked lead corrosion control costs $9.3M–$9.5M capex, beating standalone incremental PFAS ($21.5M 20-yr NPV) only under marginal-headroom pricing <= $0.84–$1.28/kgal ($1.65–$3.42/kgal all-in).
- [source](https://www.southstpaulmn.gov/895/PFAS)

### Northeast Metro / White Bear Lake: SPRWS Surface-Water Switch vs. Isolated Wells (2014)

- **Corridor:** Northeast Metro (Ramsey, Washington & Anoka Counties) · **Cities:** White Bear Lake, Lino Lakes
- **Standalone path:** Continue isolated deep groundwater pumping + per-city plants (e.g. Lino Lakes $32.5M–$34M for manganese alone) ($32.5M–$34M)
- **Tracked standalone projects in `data/fixes.toml`:** $32.5M–$34M
- **Regional path:** Met Council Phase I Northeast Metro transition to SPRWS / Mississippi River surface water ($155M–$230M)
- **Outcome:** Multi-city surface-water conversion stalled; individual cities build single-hazard well plants
- **Why:** Met Council's 2014 legislative feasibility study (Minn. Pub. 15-0029) evaluated shifting Northeast Metro suburbs (White Bear Lake, Vadnais Heights, Mahtomedi, Shoreview, North St. Paul, etc.) onto SPRWS/Mississippi River supply ($155M–$230M Phase I) to stop Prairie du Chien-Jordan aquifer drawdown under White Bear Lake. Without a regional drinking-water authority to pool capital, Lino Lakes alone is spending $32.5M–$34M ($1,747–$1,827/person) for manganese filtration while leaving radium and gross alpha open.
- **Next engineering question (CortenForge):** Modeled in models/northeast_metro (13/13 Goodhart checks): conjunctive base-load SPRWS (74% annual / 34% peak) recovers +15.5 ft of Prairie du Chien-Jordan head (holding White Bear Lake at 922.2 ft through an unseen 2012-style drought) for $94.7M capex (saving $79.6M vs. full-peak conversion with $0 McCarrons expansion) at just $0.22/kgal via a Texas-style GWMA basin fee; extending to Lino Lakes adds $35.4M vs. its $32.5M–$34M manganese plant.
- [source](https://www.lrl.mn.gov/docs/2015/other/150029.pdf)

### Non-3M-Settlement Metro Suburbs: Joint-Powers Treatment vs. Going It Alone (2026)

- **Corridor:** Outer South, East & Northwest Metro (outside 3M settlement priority grants) · **Cities:** Apple Valley, Brooklyn Park, Stillwater, Burnsville
- **Standalone path:** Three cities building separate PFAS/RO plants ($190M–$226M combined) under $5M state EC caps ($190M–$226M)
- **Tracked standalone projects in `data/fixes.toml`:** $190M–$226M
- **Regional path:** Multi-city joint-powers plants (like Burnsville-Savage WTP) or Dutch-style regional utilities (cost not publicly released yet)
- **Outcome:** Cities pursuing standalone bonding requests (Apple Valley $9.1M of $40M ask; Stillwater $33M ask in SF 1010)
- **Why:** Outside the East Metro 3M boundary, Stillwater ($40M, $1,942/person), Apple Valley ($100M–$106M, $1,810–$1,919/person), and Brooklyn Park ($50M–$80M) face $190M–$226M in combined capital with no regional wholesale utility to spread cost — whereas neighboring Burnsville and Savage already prove joint-city plant sharing works ($8.55M shared rehab).
- **Next engineering question (CortenForge):** Modeled in models/joint_powers (9/9 Goodhart checks): hybrid split-stream RO/GAC (62% RO @ 82% recovery) cuts Apple Valley's radioactive brine by 38% and capex from $103.3M to $97.7M while passing unseen +20% silica/radium and 4C winter pressure holdouts; pooling Apple Valley + Burnsville into a 40 MGD joint-powers plant drops capex to $1,378/person (-26% vs. standalone AV); consolidating Stillwater to 1 GAC plant trims capex from $40M to $35.0M (a modest, bluff-trenching-sensitive $5M margin) — yet MN's $5M EC cap covers only 4%–14%.
- [source](https://www.applevalleymn.gov/908/PFAS)

## CortenForge Goodhart-gated physical model: South St. Paul <-> SPRWS

Generated by `cortenforge 0.10.0 (sim::codesign)` (`models/interconnect` -> `data/interconnect_model.toml`). An ungated NPV optimizer cheats to an undersized 8.1-inch pipe ($19.68M) that collapses under fire flow and violates EPA PFAS/alpha limits; even a day-1 code-compliant optimizer fails unseen Year-20 aging and summer pressure-sag holdouts (11/13 checks). Goodhart-gated AWWA C151 commercial hardware (18-inch or 20-inch main, 105-178 ft N+1 booster, $9.30M-$9.54M capex) passes 13/13 checks — but at SPRWS's retail rate ($6.72/kgal) a 100% switch costs $94.69M vs. $21.54M standalone incremental PFAS. Interconnecting only beats standalone if SPRWS prices off idle McCarrons headroom (<= $0.84-$1.28/kgal incremental; <= $1.65-$3.42/kgal all-in).

> **Anchors vs. assumptions:** Verified municipal anchors: SSP pop 20,664, 2025 CCR (5.7 ppt PFOA, 14.2 ppt sum-4-PFAS, 21.0 pCi/L gross alpha), $9.99M built Well #3 PFA loan, ~$6.6M Feb 2026 PFAS feasibility estimate, SPRWS published retail ($6.62-$6.83/kgal), and SPRWS-supplied wholesale-suburb Tier 1 retail rates (Arden Hills $3.70/kgal, Roseville $4.34/kgal). Modeled engineering assumptions: 2.4 MGD avg / 5.0 MGD peak / 2,500 gpm fire flow, 2.0 mi border tie-in, +35 ft static lift, 3.5% real discount rate over 20 years.

### Goodhart Gate comparison (at $2.50/1,000 gal bulk wholesale benchmark)

| Scenario | Pipe D | Booster H | SPRWS Share | Capex | 20-yr NPV | Stressed NPV (+20% capex / +40% elec) | Goodhart Gate |
|---|---|---|---|---|---|---|---|
| Naive NPV Proxy (ungated) | 8.1 in | 25.8 ft | 25% | $5.43M | $19.68M | $20.78M | FAIL (4/13) |
| Day-1 Code Only (no holdout margin) | 17.5 in | 99.2 ft | 35% | $8.54M | $25.34M | $27.07M | FAIL (11/13) |
| Goodhart-Gated AWWA (EPA 2029 Blend) | 18 in (AWWA) | 177.7 ft | 38% | $9.54M | $27.24M | $29.17M | **PASS (13/13)** |
| Goodhart-Gated AWWA (Denmark 2 ppt PFAS) | 20 in (AWWA) | 105.3 ft | 86% | $9.30M | $38.82M | $40.75M | **PASS (13/13)** |
| Goodhart-Gated AWWA (100% SPRWS Switch) | 20 in (AWWA) | 106.2 ft | 100% | $9.31M | $42.15M | $44.10M | **PASS (13/13)** |

### SPRWS wholesale tariff break-even summary

Reference Minnesota rates: SPRWS direct retail **$6.62–$6.83/1,000 gal**; SPRWS-supplied wholesale suburbs **$3.70/1,000 gal** (Arden Hills Tier 1) and **$4.34/1,000 gal** (Roseville Tier 1). South St. Paul standalone 20-yr NPV baselines: **$21.54M** incremental ($6.6M PFAS, Well #3 sunk) and **$31.53M** all-in ($16.59M Well #3 + PFAS).

| Operating policy (AWWA C151, Goodhart-certified) | Break-even vs. incremental ($21.54M) | Break-even vs. all-in ($31.53M) | NPV @ $2.50/kgal | NPV @ $6.72/kgal (SPRWS retail) |
|---|---|---|---|---|
| 100% SPRWS Full Switch (Zero PFAS/Radium) | **$0.84/kgal** | **$1.65/kgal** | $42.15M | $94.69M |
| Denmark 2 ppt Sum-4-PFAS Blend | **$0.89/kgal** | **$1.82/kgal** | $38.82M | $84.25M |
| EPA 2029 Legal Blend | **$1.28/kgal** | **$3.42/kgal** | $27.24M | $46.75M |

## CortenForge Goodhart-gated multi-city model: East Metro 3M Backbone

Generated by `cortenforge 0.10.0 (sim::codesign)` (`models/east_metro` -> `data/east_metro_model.toml`). Across Washington County's 4 East Metro 3M cities (Oakdale, Lake Elmo, Woodbury, Cottage Grove; 171,660 people), a Goodhart-gated commercial AWWA backbone with paid McCarrons expansion + local peak-shaving costs $269.2M capex vs. $477.0M-$578.0M in real 2025-2028 standalone bids ($208M-$309M capex saved) while also eliminating Woodbury's 8.8 pCi/L and Cottage Grove's 14.9 pCi/L gross alpha / 4.0 pCi/L radium. Extending 7.5 miles across the Mississippi River to Hastings brings total backbone capex to $367.9M vs. $545.9M-$646.9M standalone. Just like South St. Paul, regional 20-yr NPV beats standalone cleanly under marginal/regional-utility pricing (break-even <= $2.81-$3.73/kgal for WashCo 4-city), while SPRWS retail tariffs ($6.72/kgal) wipe out the entire $200M+ capital advantage.

> **Anchors vs. assumptions:** Verified municipal anchors: exact 2025/2024 populations (194,882 across 5 cities), verified standalone bids in data/fixes.toml ($545.9M-$646.9M), Woodbury's 32 MGD permanent plant peak design, and SPRWS McCarrons capacity (40/70 MGD demand vs. 84/112 MGD firm/max). Modeled assumptions: branching tree lengths (2.5-7.5 mi/segment), 8 ft MN frost burial, N+1 boosters, $40/person corrosion control (+25% conveyance contingency), turnkey $4.8M/MGD McCarrons firm expansion above +14 MGD free peak headroom, turnkey $3.2M/MGD local peak-shaving (finished-water storage, ASR, or polished peak wells), $22M Mississippi River crossing to Hastings, and 3.5% real discount rate over 20 years.

An ungated naive optimizer on Washington County's 4 cities claims $232.2M capex and **FAILS (7/12)** Goodhart checks (collapsing downstream peak/surge pressure to negative psi). Every coalition below uses commercial AWWA C151/C200 trunks and passes **12/12** code + unseen holdout checks while respecting McCarrons's +42 MGD structural peak ceiling.

| Coalition | Residents | Peak Export / Total | Verified Standalone Bids | Backbone Capex | Break-Even Wholesale | NPV @ $2.50/kgal | NPV @ $6.72 Retail | AWWA Trunks |
|---|---|---|---|---|---|---|---|---|
| Inner Plume (Oakdale + Lake Elmo) | 45,327 | 12.3 / 12.3 MGD | $34.35M | **$31.6M** | **$1.21/kgal** | $105.4M | $223.6M | sprws->oakdale: 30", oakdale->lake_elmo: 20" |
| Core 3M Plume (+ Woodbury) | 127,970 | 16.6 / 44.3 MGD | $334.4M–$434.4M | **$165.1M** | **$2.95–$4.16/kgal** | $400.3M | $748.4M | sprws->oakdale: 36", oakdale->lake_elmo: 16", oakdale->woodbury: 30" |
| Washington Co. 4-City (+ Cottage Grove) | 171,660 | 21.8 / 56.8 MGD | $477M–$578M | **$269.2M** | **$2.81–$3.73/kgal** | $580.0M | $1041.9M | sprws->oakdale: 36", oakdale->lake_elmo: 18", oakdale->woodbury: 42", woodbury->cottage_grove: 30" |
| Full 5-City East Metro (+ Hastings across river) | 194,882 | 24.5 / 62.8 MGD | $545.9M–$646.9M | **$367.9M** | **$2.36–$3.18/kgal** | $717.6M | $1238.7M | sprws->oakdale: 36", oakdale->lake_elmo: 18", oakdale->woodbury: 48", woodbury->cottage_grove: 36", cottage_grove->hastings: 24" |

## CortenForge Goodhart-gated aquifer model: Northeast Metro / White Bear Lake

Generated by `cortenforge 0.10.0 (sim::codesign)` (`models/northeast_metro` -> `data/northeast_metro_model.toml`). An ungated NPV optimizer slashes SPRWS share to 25% ($70.3M) and FAILS (4/13) Goodhart checks — letting White Bear Lake crash to 920.7 ft in a 2012-style drought (below DNR's 922.0 ft protective floor). Switching Met Council's Phase I core cities 100% to peak SPRWS supply costs $174.4M capex (2026$) because summer lawn irrigation triggers paid McCarrons expansion. CortenForge's Goodhart-gated conjunctive design shifts 74% of annual base-load to SPRWS while shaving summer peaks with existing wells — delivering +15.5 ft of Prairie du Chien-Jordan aquifer recovery (drought lake floor 922.2 ft), cutting capital by $79.6M down to $94.7M with $0 McCarrons expansion, and needing only a $0.22/1,000 gal basin-wide GWMA fee (Texas-style across 31 BG/yr) to retire capital debt vs. $3.99/1,000 gal total supply+capital cost on converted suburbs alone. Extending north to Lino Lakes adds $35.4M incremental capex vs. Lino Lakes's real $32.5M-$34.0M standalone manganese plant.

> **Anchors vs. assumptions:** Verified primary anchors: Met Council / SEH Dec 2014 legislative report (Minn. Pub. 15-0029: 11.0 MGD avg / 32.0 MGD max day across Vadnais Heights, Shoreview, WBL/WBT, and Mahtomedi; >20 ft aquifer head recovery upon full conversion; 31 BG/yr remaining North & East Metro GWMA pumping; Alt 1B $155.4M, Alt 2B $226.6M, Alt 2D $163.9M in 2014$), DNR 922.0 ft protective elevation & 923.5 ft court trigger, WBL 2025 CCR (24,339 pop), and Lino Lakes 2025 CCR + $32.5M-$34.0M 8.6 MGD manganese plant. Modeled 2026$ assumptions: branching trunks (2.5-5.5 mi/seg), 8 ft MN frost burial, N+1 booster, $40/person corrosion control (+25% conveyance contingency), turnkey $4.8M/MGD McCarrons expansion above +14 MGD free peak headroom, turnkey $2.0M/MGD existing peak-well conditioning, 2.0 ft/weighted-MGD head recovery & 0.15 ft/ft WBL lake sensitivity, and 3.5% real discount rate over 20 years.

| Scenario | Annual / Peak SPRWS | Aquifer Recovery | WBL Drought Floor (vs 922.0 ft) | Capex (2026$) | 20-yr NPV | GWMA Basin Fee | Goodhart Gate |
|---|---|---|---|---|---|---|---|
| Naive NPV Proxy (ungated) | 25% / 44% | +5.2 ft | 920.7 ft | **$70.3M** | $153.2M | $0.16/kgal | FAIL (4/13) |
| Phase I Full-Peak 100% SPRWS (Alt 1B analog) | 100% / 100% | +20.8 ft | 923.0 ft | **$174.4M** | $324.1M | $0.40/kgal | **PASS (13/13)** |
| Phase I Goodhart-Gated Conjunctive (Optimal) | 74% / 34% | +15.5 ft | 922.2 ft | **$94.7M** | $227.9M | $0.22/kgal | **PASS (13/13)** |
| Phase I + Lino Lakes Conjunctive (+8.6 MGD city) | 68% / 32% | +15.5 ft | 922.2 ft | **$130.1M** | $282.9M | $0.30/kgal | **PASS (13/13)** |

## CortenForge Goodhart-gated process model: Non-Settlement Joint-Powers & Brine Minimization

Generated by `cortenforge 0.10.0 (sim::codesign)` (`models/joint_powers` -> `data/joint_powers_model.toml`). An ungated optimizer on Apple Valley either drops RO entirely (leaving 4.6 pCi/L radium and 12.0 pCi/L gross alpha untreated, FAIL 7/9) or cranks 100% RO recovery to 92% (violating silica scaling at 330 mg/L and MCES sewer brine radium caps under unseen +20% spikes, FAIL 6/9). CortenForge's Goodhart-gated hybrid split-stream RO/GAC (62% RO at 82% recovery) cuts Apple Valley's planned $103.3M full-RO capex by $5.7M down to $97.7M and slashes radioactive brine volume by 38% while meeting Denmark's 2 ppt PFAS bar. Pooling Apple Valley + Burnsville into a 40 MGD joint-powers hybrid plant drops capital to $1378/person across 120,492 residents (vs. $1871/person standalone AV). Consolidating Stillwater's 3 planned PFAS plants into 1 central GAC plant (0% RO, zero brine) trims capex from $40.0M to $35.0M — a modest $5M margin sensitive to urban river-bluff trenching — while Minnesota's $5M state EC grant cap still covers only 4%-14% of these non-settlement builds.

> **Anchors vs. assumptions:** Verified municipal anchors: 2025/2024 CCR tap chemistry and populations for Apple Valley (55,248; 7.03 ppt PFAS, 4.6 pCi/L radium, 12 pCi/L alpha; $100M-$106M 20-24 MGD membrane plan), Burnsville (65,244; 41.1 ppm sodium, 6.7 pCi/L alpha, $8.55M Burnsville-Savage joint-powers rehab — no published standalone PFAS/RO bid yet, so AV+BV is evaluated on $/person scale), Stillwater (20,600; 24.27 ppt PFAS, 0 radium; $40M 3-plant estimate), Brooklyn Park (83,543; 23.47 ppt PFAS, 13 pCi/L alpha; $50M-$80M plan), and MN's $5M/city PFA Emerging Contaminants grant cap. Modeled process assumptions: Q^0.72 plant scale exponent calibrated to Apple Valley ($103M @ 22 MGD 100% RO), 98.5% RO / 95% GAC PFAS removal, 1.564x 4C cold-water RO viscosity penalty, $6.50/kgal high-strength MCES brine disposal (note: real MCES/MPCA brine permitting also hinges on WWTP biosolids radium accumulation and potential future wastewater PFAS pretreatment rules), locked 8 ft MN frost burial & $3.5M remineralization floor, and 3.5% real discount rate over 20 years.

| Scenario | RO Split / Recovery | Avg Brine (MGD) | Capex | $/Person | 20-yr NPV | $5M EC Cap Share | Goodhart Gate |
|---|---|---|---|---|---|---|---|
| Naive Proxy — Apple Valley (drops RO) | 0% / — | 0.00 MGD | **$47.1M** | $853 | $68.7M | 11% | FAIL (7/9) |
| Naive 100% RO — Apple Valley (cranks recovery) | 100% / 92% | 0.63 MGD | **$105.1M** | $1,903 | $168.4M | 5% | FAIL (6/9) |
| Apple Valley 100% RO (Planned Baseline, Gated) | 100% / 82% | 1.62 MGD | **$103.3M** | $1,871 | $197.9M | 5% | **PASS (9/9)** |
| Apple Valley Hybrid RO/GAC (Brine-Minimized) | 62% / 82% | 1.00 MGD | **$97.7M** | $1,768 | $164.5M | 5% | **PASS (9/9)** |
| Apple Valley + Burnsville Joint-Powers (40 MGD) | 50% / 82% | 1.65 MGD | **$166.1M** | $1,378 | $288.0M | 6% | **PASS (9/9)** |
| Stillwater 1 Consolidated GAC Plant (vs. 3 Plants) | 0% / — | 0.00 MGD | **$35.0M** | $1,698 | $42.5M | 14% | **PASS (9/9)** |
| Brooklyn Park Hybrid RO/GAC (PFAS + 13 pCi/L Alpha) | 65% / 82% | 1.45 MGD | **$117.6M** | $1,407 | $215.6M | 4% | **PASS (9/9)** |

## Hub notes and sources

**Saint Paul Regional Water Services — McCarrons Plant** (`sprws_mccarrons`)
  - Source water: Mississippi River & Chain of Lakes
  - Serves ~450,000 people across St. Paul and 13 surrounding communities (retail and wholesale). The new $250M McCarrons plant ($556/person) has 44 MGD of average-day headroom (84 MGD firm design capacity vs. ~40 MGD average demand; 112 MGD structural max) sitting directly beside East and South Metro groundwater suburbs. [source](https://www.stpaul.gov/departments/saint-paul-regional-water-services)

**Minneapolis Water Works — Columbia Heights UF & Fridley** (`mpls_columbia_heights`)
  - Source water: Mississippi River (upstream of East Metro 3M plumes)
  - Serves ~425,300 direct residents plus wholesale suburban partners from the Mississippi River upstream of 3M East Metro plumes (zero regulated PFOA/PFOS/PFHxS detections in 2025). The 78 MGD Columbia Heights ultrafiltration plant cost $56M ($132/person across direct customers). [source](https://www.minneapolismn.gov/resident-services/utility-services/water/water-quality/)
