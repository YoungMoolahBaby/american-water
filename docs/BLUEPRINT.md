# Twin Cities Regional Water Blueprint (2026–2036)

Written by `cargo run -- report` from `data/blueprint.toml` and all five verified CortenForge model snapshots. Do not edit by hand.

Sequenced 10-year capital, tariff, and statutory roadmap to bring St. Paul and the Twin Cities metro to global best-in-class without wasting hundreds of millions on isolated plants.

> **Honest scope note:** Every physical figure below is anchored to our five Goodhart-gated CortenForge models and verified 2025/2026 municipal disclosures. Where state grants (such as post-FY2026 LSLR funding or lifting the $5M PFA EC cap) or intergovernmental wholesale governance have not yet been enacted, the blueprint states the exact statutory or board vote required rather than assuming the money exists.

## Coupled McCarrons Regional Capacity & Fiscal Balance Sheet

Combining our three SPRWS-connected corridors (**South St. Paul + Northeast Metro Phase I Conjunctive + Washington County 4-City East Metro**) serves **275,763 suburban residents** on top of St. Paul's 450,000 (**725,763 residents total**) while staying **inside McCarrons's existing physical capacity**:

| Corridor / Load | Avg Export (MGD) | Peak Export (MGD) | Status vs. McCarrons Ceiling |
|---|---:|---:|---|
| South St. Paul (100% SPRWS, 20" AWWA) | 2.4 MGD | 5.0 MGD | Fits inside free firm peak (+14 MGD) |
| Northeast Metro Phase I Conjunctive (4 nodes) | 8.2 MGD | 10.8 MGD | Alone fits inside +14 MGD free firm peak; paired with SSP (15.8 MGD) adds +1.8 MGD expansion |
| Washington Co. 4-City East Metro (with peak-shaving) | 21.1 MGD | 21.8 MGD | Triggers paid McCarrons expansion within 112 MGD structural cap |
| **Core Triad Total (Simultaneous)** | **31.7 / 44 MGD** | **37.6 / 42 MGD** | **FITS (12.3 MGD avg & 4.4 MGD peak spare)** |
| *If adding Hastings + Lino Lakes* | *—* | *42.6 / 42 MGD* | *Exceeds 112 MGD ceiling by 0.6 MGD — keep both local* |

- **Net verified capital avoided across the Twin Cities:** **$222M–$323M** ($298M–$399M gross corridor savings — $208M–$309M WashCo East Metro + $79.6M NE Metro conjunctive + $10.7M non-settlement hybrid/consolidation — minus **$75.8M** in shared McCarrons peak expansion so the first +14 MGD free firm headroom is never double-counted).
- **Fiscal payback to St. Paul ratepayers:** Monetizing McCarrons's idle average headroom cuts St. Paul's own global-best-in-class household bill from **$13.67/mo** standalone down to **$10.50/mo** at 15 MGD export — or **$7.28/mo** ($13.8M/yr blended net revenue with SSP at $1.25/kgal marginal and NE/WashCo at $2.00/kgal bulk) at full 31.7 MGD Triad adoption.
- **Total unique residents upgraded across Blueprint pillars:** **950,398** (450,000 St. Paul + 275,763 Core Triad + non-settlement joint-powers cities).

## Sequenced 10-Year Action Plan

### 01. Reform SPRWS Wholesale Pricing & Suburban Governance Seat (Years 1–2 · Immediate Policy Unlock)

*Zero-capex governance unlock that turns idle McCarrons headroom into regional savings*

- **Capital:** $0 capex (board & JPA reform) · **Savings / Impact:** Unlocks $208M–$309M East Metro & $12M+ SSP regional savings
- **What the Goodhart-gated model proves:** Across both South St. Paul (models/interconnect) and East Metro 4-City (models/east_metro), SPRWS's published retail rate ($6.72/kgal) completely wipes out $200M+ in physical capital savings. Interconnecting wins decisively only under marginal-headroom wholesale pricing (<= $0.84–$1.28/kgal incremental for SSP; <= $2.81–$3.73/kgal for WashCo 4-City) paired with an intergovernmental wholesale board seat that removes suburban fears of unilateral St. Paul rate hikes.
- **Concrete next action:** SPRWS Board of Water Commissioners adopts a transparent two-part wholesale tariff: (1) marginal commodity charge ($1.25–$2.50/kgal covering chemical/power O&M plus a modest headroom contribution to St. Paul) + (2) dedicated bond repayment for suburban trunk mains & McCarrons peak expansion, governed by a joint-powers wholesale rate committee.
- **Minnesota statutory / board lever:** SPRWS Board resolution + Minnesota Statutes § 471.59 Joint Powers Agreement (no new state tax required).
- **Cities anchored:** St. Paul, South St. Paul, Oakdale, Lake Elmo, Woodbury, Cottage Grove, White Bear Lake
- **Structural seams closed:** 965 utilities building single-hazard plants one city at a time
- **Interactive WASM Sandbox:** `#sandbox/interconnect` · [primary source](https://www.stpaul.gov/departments/saint-paul-regional-water-services)

### 02. Upgrade St. Paul (SPRWS) to Cold-Climate Global Best-in-Class (Years 1–9 · Core Hub Modernization)

*Lead-free taps, 0.45 ppt PFAS / 16.9 ppb TTHM under US SWTR law, and 5.35% Dutch-class water loss*

- **Capital:** $236.0M non-lead ($524/p) + $276.8M LSLR · **Savings / Impact:** Wholesale sharing cuts St. Paul bill from $13.67 to $10.50/mo (or ~$7.28/mo full triad)
- **What the Goodhart-gated model proves:** CortenForge (models/st_paul_upgrade, 12/12 checks) proves St. Paul cannot legally copy Dutch zero-chlorine distribution under US EPA SWTR—and cannot dig its way to 6.5% leaks without DMA acoustic sensors (24 mi/yr dig-only still stalls at 8.0%). Pairing 15.0-min McCarrons post-filter GAC polishing ($67.0M, $149/person), 100% DMA/acoustic leak coverage + 14.0 mi/yr cast-iron renewal ($169.0M incremental), and 2,200 lead lines/yr + 95% interim NSF-53 filters meets Denmark's 2 ppt PFAS, MDH's 0.24 ppt PFOA, and Dutch 5 ppb lead / 25 ppb TTHM / 6.5% leak bars through unseen drought, Polar Vortex, and unknown-lead shocks.
- **Concrete next action:** Approve Phase 2 McCarrons post-filter GAC contactor engineering ($67M), roll out citywide DMA acoustic leak telemetry across 1,200 miles of mains, distribute free NSF-53 pitchers/filters to remaining LSL homes immediately, and dedicate wholesale headroom net revenues ($6.8M–$13.8M/yr) to offset SPRWS ratepayer bills.
- **Minnesota statutory / board lever:** SPRWS 10-year CIP + multi-year Minnesota Legislature LSLR grant renewal (~$150M/yr statewide through 2033; without 50% LSLR grants, St. Paul's monthly bill rises ~$4.10/mo).
- **Cities anchored:** St. Paul
- **Structural seams closed:** 2033 lead-free goal colliding with capped state grants; Hundreds of tiny utilities exposed on leaks and cybersecurity
- **Interactive WASM Sandbox:** `#sandbox/st_paul` · [primary source](https://www.stpaul.gov/waterquality)

### 03. Interconnect South St. Paul to SPRWS as the First Border Proof Point (Years 1–3 · First Suburb Proof Point)

*Eliminate 5.7 ppt PFOA & 21 pCi/L gross alpha across the street from SPRWS pipes*

- **Capital:** $9.3M commercial 20" AWWA interconnect · **Savings / Impact:** Beats $21.5M–$31.5M standalone NPV at <= $0.84–$1.65/kgal; eliminates all PFAS & alpha
- **What the Goodhart-gated model proves:** Goodhart-gated hydraulics (models/interconnect, 13/13 checks) certify a 20-inch AWWA C151 main + 106 ft N+1 booster + locked $450k lead corrosion-control allowance (protecting SSP's 473 remaining lead lines) for $9.31M capex—consuming just 2.4 MGD avg / 5.0 MGD peak of McCarrons's idle headroom while zeroing out both PFAS and radioactivity.
- **Concrete next action:** Convert South St. Paul's accepted Feb 17, 2026 PFAS Feasibility Study into a binding SPRWS wholesale agreement under Pillar 1's marginal-headroom tariff, using PFA DWSRF/EC funds for the $9.3M tie-in instead of another isolated municipal well plant.
- **Minnesota statutory / board lever:** South St. Paul City Council + SPRWS Board wholesale contract + PFA regional-interconnect priority points.
- **Cities anchored:** South St. Paul, Inver Grove Heights
- **Structural seams closed:** 965 utilities building single-hazard plants one city at a time; PFAS funding depends on zip code, not contamination
- **Interactive WASM Sandbox:** `#sandbox/interconnect` · [primary source](https://www.southstpaulmn.gov/895/PFAS)

### 04. Build Conjunctive Northeast Metro Loop Funded by a $0.22/kgal GWMA Fee (Years 2–6 · Aquifer Recovery Loop)

*Recover +15.5 ft of White Bear Lake aquifer head with $0 McCarrons expansion*

- **Capital:** $94.7M conjunctive loop (vs. $174.4M full-peak) · **Savings / Impact:** Saves $79.6M capex & $86.4M McCarrons expansion; $0.22/kgal basin fee vs. $3.99 solo
- **What the Goodhart-gated model proves:** CortenForge (models/northeast_metro, 13/13 checks) proves full-peak conversion overbuilds pipes for summer lawn irrigation ($174.4M). Shifting 74% of annual base-load (8.2 MGD avg) to SPRWS while shaving summer peaks with existing wells (10.8 MGD peak — 100% inside McCarrons's +14 MGD free firm headroom!) recovers +15.5 ft of Prairie du Chien-Jordan head and holds White Bear Lake at 922.2 ft through an unseen 2012-style drought. Leaving Lino Lakes on its nearly-complete $32.5M–$34M manganese plant avoids adding $35.4M in north-end trunks.
- **Concrete next action:** Authorize a Texas-style North & East Metro Groundwater Management Area (GWMA) basin fee ($0.22/1,000 gal across all 31 BG/yr of basin groundwater pumpers) to retire debt on the $94.7M Vadnais/Shoreview/WBL/Mahtomedi conjunctive trunk loop, solving the collective-action standoff that stalled Met Council Pub. 15-0029 for a decade.
- **Minnesota statutory / board lever:** Minnesota Legislature statutory GWMA capital-recovery fee authority (under DNR / Met Council) modeled on Texas subsidence districts (HGSD / FBSD).
- **Cities anchored:** White Bear Lake, Lino Lakes
- **Structural seams closed:** 965 utilities building single-hazard plants one city at a time; Upstream polluters regulated by one agency; downstream cities pay to treat
- **Interactive WASM Sandbox:** `#sandbox/northeast_metro` · [primary source](https://www.lrl.mn.gov/docs/2015/other/150029.pdf)

### 05. Pool Washington County 3M Corridor onto SPRWS (Leave Hastings Local) (Years 3–8 · Washington County Backbone)

*Save $208M–$309M vs. standalone bids while clearing Woodbury & Cottage Grove radioactivity*

- **Capital:** $269.2M WashCo 4-city backbone + peak-shaving · **Savings / Impact:** Saves $208M–$309M capex vs. $477M–$578M standalone bids (break-even <= $2.81–$3.73/kgal)
- **What the Goodhart-gated model proves:** CortenForge (models/east_metro, 12/12 checks) proves a 4-city Washington County AWWA backbone (36"/18"/42"/30" trunks + paid McCarrons expansion + local peak-shaving) costs $269.2M vs. $477M–$578M in real 2025–2028 standalone bids—while simultaneously eliminating Woodbury's 8.8 pCi/L and Cottage Grove's 14.9 pCi/L gross alpha / 4.0 pCi/L radium that standalone GAC plants ignore. Crucially, the coupled McCarrons capacity check proves WashCo 4-City + SSP + NE Metro fits inside McCarrons's 112 MGD structural ceiling (37.6 / 42.0 MGD peak), whereas crossing the Mississippi to Hastings ($98.7M extra) is both marginally costlier than local plants and pushes total metro peak over McCarrons's ceiling.
- **Concrete next action:** Redirect remaining uncommitted East Metro 3M settlement & Washington County regional funds toward shared SPRWS interconnection trunks and conjunctive peak-shaving storage across Oakdale, Lake Elmo, Woodbury, and Cottage Grove, while keeping Hastings on its local GAC + ion-exchange plants.
- **Minnesota statutory / board lever:** 3M Settlement Co-Trustees (MPCA/DNR) + Washington County & SPRWS Joint Powers Water Authority.
- **Cities anchored:** Oakdale, Lake Elmo, Woodbury, Cottage Grove, Hastings
- **Structural seams closed:** 965 utilities building single-hazard plants one city at a time; PFAS funding depends on zip code, not contamination
- **Interactive WASM Sandbox:** `#sandbox/east_metro` · [primary source](https://3msettlement.state.mn.us/projects/investing-east-metro-drinking-water)

### 06. Lift the $5M EC Cap for Joint-Powers Hybrid Plants & Close Statewide Cracks (Years 2–7 · Non-Settlement & Statewide Equity)

*End the PFAS zip-code lottery, slash radioactive RO brine 38%, and protect unregulated/private taps*

- **Capital:** $166.1M AV+BV JP + $117.6M BP + $35.0M Stillwater · **Savings / Impact:** -26% capex/person ($1,378 vs. $1,871) & -38% radioactive brine via hybrid RO/GAC
- **What the Goodhart-gated model proves:** CortenForge (models/joint_powers, 9/9 checks) proves Minnesota's $5M/city Emerging Contaminants grant cap covers just 4%–14% of non-settlement builds. Hybrid split-stream RO/GAC (62% RO @ 82% recovery) cuts Apple Valley's radioactive brine by 38% and capex from $103.3M to $97.7M while passing unseen +20% silica/radium & 4C winter pressure holdouts; pooling Apple Valley + Burnsville into a 40 MGD joint-powers plant drops capital to $1,378/person (-26% vs. standalone AV); Brooklyn Park needs 65% RO ($117.6M) to clear both 23.5 ppt PFAS and 13 pCi/L alpha; Stillwater's 1-plant GAC saves a modest, bluff-sensitive $5M ($35.0M vs. $40M).
- **Concrete next action:** Amend MS § 446A.082 to lift the $5M EC grant cap to $25M+ specifically for multi-city joint-powers or brine-minimized hybrid plants; enact an enforceable 50 ppb EU/Danish Minnesota manganese MCL paired with PFA grant eligibility; mandate certified private-well testing (nitrate, arsenic, manganese, PFAS) at property sale; and fund shared regional OT cybersecurity & AWWA water-loss circuit riders.
- **Minnesota statutory / board lever:** Minnesota Legislature amendments to MS § 446A.082 (PFA EC cap), MS Chapter 144 (MDH state MCL authority & point-of-sale well testing), and Clean Water Fund wellhead targeting.
- **Cities anchored:** Apple Valley, Burnsville, Brooklyn Park, Stillwater, Coon Rapids, Lino Lakes
- **Structural seams closed:** PFAS funding depends on zip code, not contamination; MDH health guidance with zero legal enforcement power; 1.2 million Minnesotans on private wells with no required re-testing; Upstream polluters regulated by one agency; downstream cities pay to treat
- **Interactive WASM Sandbox:** `#sandbox/joint_powers` · [primary source](https://www.applevalleymn.gov/908/PFAS)
