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
- **Next engineering question (CortenForge):** Model transmission-main hydraulics, booster pumping energy, and lifecycle NPV of a shared East Metro regional backbone vs. six independent GAC/IX plants with multi-hazard polishing.
- [source](https://3msettlement.state.mn.us/projects/investing-east-metro-drinking-water)

### South St. Paul: Standalone PFAS Plant vs. Wholesale SPRWS Interconnection (2026)

- **Corridor:** Inner South Metro (directly bordering St. Paul & West St. Paul) · **Cities:** South St. Paul, Inver Grove Heights
- **Standalone path:** Build standalone PFAS treatment (~$6.6M est.) on top of $9.99M Well #3 radium plant ($16.59M)
- **Tracked standalone projects in `data/fixes.toml`:** $9.99M
- **Regional path:** Wholesale interconnection to bordering St. Paul Regional Water Services (SPRWS) (cost not publicly released yet)
- **Outcome:** PFAS Feasibility Study accepted Feb 17, 2026; decision pending
- **Why:** South St. Paul (~20,664 people) sits directly across the city line from SPRWS pipes (West St. Paul and St. Paul) and already carries a $9.99M PFA loan for Well #3 radium treatment plus $0.75/1,000 gal surcharges. The Feb 2026 consultant study explicitly weighed standalone GAC/RO treatment against connecting to SPRWS, though detailed interconnect cost figures are not yet posted in a public summary.
- **Next engineering question (CortenForge):** Size a border-crossing SPRWS wholesale meter/booster station and blend-chemistry corrosion check (chloraminated river water into iron/lead mains) against standalone wellhead GAC + radium O&M.
- [source](https://www.southstpaulmn.gov/895/PFAS)

### Northeast Metro / White Bear Lake: SPRWS Surface-Water Switch vs. Isolated Wells (2014)

- **Corridor:** Northeast Metro (Ramsey, Washington & Anoka Counties) · **Cities:** White Bear Lake, Lino Lakes
- **Standalone path:** Continue isolated deep groundwater pumping + per-city plants (e.g. Lino Lakes $32.5M–$34M for manganese alone) ($32.5M–$34M)
- **Tracked standalone projects in `data/fixes.toml`:** $32.5M–$34M
- **Regional path:** Met Council Phase I Northeast Metro transition to SPRWS / Mississippi River surface water ($155M–$230M)
- **Outcome:** Multi-city surface-water conversion stalled; individual cities build single-hazard well plants
- **Why:** Met Council's 2014 legislative feasibility study (Minn. Pub. 15-0029) evaluated shifting Northeast Metro suburbs (White Bear Lake, Vadnais Heights, Mahtomedi, Shoreview, North St. Paul, etc.) onto SPRWS/Mississippi River supply ($155M–$230M Phase I) to stop Prairie du Chien-Jordan aquifer drawdown under White Bear Lake. Without a regional drinking-water authority to pool capital, Lino Lakes alone is spending $32.5M–$34M ($1,747–$1,827/person) for manganese filtration while leaving radium and gross alpha open.
- **Next engineering question (CortenForge):** Couple Prairie du Chien-Jordan aquifer drawdown constraints with trunk-pipeline sizing from SPRWS Vadnais/Sucker Lake chain to find the lowest-cost multi-city conjunctive-use split.
- [source](https://www.lrl.mn.gov/docs/2015/other/150029.pdf)

### Non-3M-Settlement Metro Suburbs: Joint-Powers Treatment vs. Going It Alone (2026)

- **Corridor:** Outer South, East & Northwest Metro (outside 3M settlement priority grants) · **Cities:** Apple Valley, Brooklyn Park, Stillwater, Burnsville
- **Standalone path:** Three cities building separate PFAS/RO plants ($190M–$226M combined) under $5M state EC caps ($190M–$226M)
- **Tracked standalone projects in `data/fixes.toml`:** $190M–$226M
- **Regional path:** Multi-city joint-powers plants (like Burnsville-Savage WTP) or Dutch-style regional utilities (cost not publicly released yet)
- **Outcome:** Cities pursuing standalone bonding requests (Apple Valley $9.1M of $40M ask; Stillwater $33M ask in SF 1010)
- **Why:** Outside the East Metro 3M boundary, Stillwater ($40M, $1,942/person), Apple Valley ($100M–$106M, $1,810–$1,919/person), and Brooklyn Park ($50M–$80M) face $190M–$226M in combined capital with no regional wholesale utility to spread cost — whereas neighboring Burnsville and Savage already prove joint-city plant sharing works ($8.55M shared rehab).
- **Next engineering question (CortenForge):** Optimize joint-powers plant consolidation and concentrate-brine minimization (for landlocked RO/IX systems like Apple Valley) vs. separate municipal plants.
- [source](https://www.applevalleymn.gov/908/PFAS)

## Hub notes and sources

**Saint Paul Regional Water Services — McCarrons Plant** (`sprws_mccarrons`)
  - Source water: Mississippi River & Chain of Lakes
  - Serves ~450,000 people across St. Paul and 13 surrounding communities (retail and wholesale). The new $250M McCarrons plant ($556/person) has 44 MGD of average-day headroom (84 MGD firm design capacity vs. ~40 MGD average demand; 112 MGD structural max) sitting directly beside East and South Metro groundwater suburbs. [source](https://www.stpaul.gov/departments/saint-paul-regional-water-services)

**Minneapolis Water Works — Columbia Heights UF & Fridley** (`mpls_columbia_heights`)
  - Source water: Mississippi River (upstream of East Metro 3M plumes)
  - Serves ~425,300 direct residents plus wholesale suburban partners from the Mississippi River upstream of 3M East Metro plumes (zero regulated PFOA/PFOS/PFHxS detections in 2025). The 78 MGD Columbia Heights ultrafiltration plant cost $56M ($132/person across direct customers). [source](https://www.minneapolismn.gov/resident-services/utility-services/water/water-quality/)
