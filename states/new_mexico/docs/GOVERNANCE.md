# New Mexico water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of New Mexico's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**5 New Mexico bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** New Mexico's EPA-surveyed infrastructure need ($15.6B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $15.6B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$780M/yr** ($15.6B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $7.38M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $45.79M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: New Mexico vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| New Mexico | New Mexico Environment Department (NMED â€” Drinking Water Bureau) | regulator | Holds Safe Drinking Water Act primacy over 1,121 active public water systems (648 community systems), enforces federal arsenic/radionuclide/microbial/PFAS rules, and leads state military-plume PFAS investigations. | Cannot enforce SDWA limits on private domestic wells serving 292k residents and lacks authority to force consolidation of insolvent rural mutual-domestic water associations. |
| New Mexico | New Mexico Office of the State Engineer (OSE) | regulator | Administers surface-water and groundwater rights, interstate river compacts (Rio Grande, Pecos, Colorado), well-drilling permits, and arid-basin depletion rules across New Mexico. | Regulates water quantity and rights rather than drinking-water treatment quality or municipal capital financing. |
| New Mexico | New Mexico Finance Authority (NMFA â€” DWSRF & Water Trust Board) | funder | Administers New Mexico's Drinking Water State Revolving Fund (with NMED) and Water Project Fund grants/loans for municipal, regional, and mutual-domestic water infrastructure. | Small rural systems often lack engineering staff and rate-base capacity to apply for and repay loans against a $15.6B ($7,339/person) 20-year backlog. |
| New Mexico | New Mexico Public Regulation Commission (NMPRC) | regulator | Regulates rates, service territories, and capital cost recovery for investor-owned water utilities (such as EPCOR in Clovis) and rural cooperatives under PRC jurisdiction. | Does not regulate municipal utilities (Albuquerque, Las Cruces, Santa Fe, Rio Rancho) and does not set drinking-water health standards. |
| New Mexico | New Mexico Public Water Systems (648 Community Systems & Mutual Domestics) | operator | Regional municipal authorities (Albuquerque ABCWUA 560k, Rio Rancho 107k, Las Cruces 98k, Santa Fe 91k) plus hundreds of small rural Mutual Domestic Water Consumers Associations (MDWCAs) pump aquifers and run treatment plants. | Tiny rural MDWCAs lack certified operators and scale â€” driving 134 health-based violators (20.7% of all CWS, #1 worst in the U.S.) and 57 EPA Serious Violators. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| New Mexico Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | New Mexico Environment Department (NMED â€” Drinking Water Bureau) | pipes & plants | revolving loan (repaid) | $7.38M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($3.84 M DWSRF + $3.54 M CWSRF = $7.38 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| New Mexico Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | New Mexico Environment Department (NMED â€” Drinking Water Bureau) | pipes & plants | revolving loan (repaid) | $37.1M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $12.22 M CWSRF = $37.10 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| New Mexico Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | New Mexico Environment Department (NMED â€” Drinking Water Bureau) | pipes & plants | grant / settlement | $8.69M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $1.05 M CWSRF = $8.69 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| New Mexico Local Rates, NMFA DWSRF & Water Trust Board Financing | New Mexico Public Water Systems (648 Community Systems & Mutual Domestics) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | New Mexico carries a $15.6B 20-year EPA backlog ($7,339 per resident â€” one of the highest per-capita burdens in the U.S.), and tiny rural mutual-domestic utilities cannot borrow or raise rates enough to replace failing wells and treatment plants. |

## Structural seams (where problems fall through)

### 20.7% of New Mexico community water systems violated health standards â€” the worst rate in the U.S.

- **Bodies involved:** New Mexico Environment Department (NMED â€” Drinking Water Bureau); New Mexico Finance Authority (NMFA â€” DWSRF & Water Trust Board); New Mexico Public Water Systems (648 Community Systems & Mutual Domestics)
- **Visible right now in:** Roswell, Rio Rancho
- **Hazards affected:** Arsenic, Nitrate (as N), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5)
- **Scorecard measures:** Public water systems meeting every federal health standard; Separate public water systems
- **What drops through the seam:** EPA ECHO records 134 of 648 active New Mexico CWS (291,338 residents) with recent health-based SDWA violations and 57 EPA Serious Violators â€” including Groundwater Rule significant-deficiency violations in Roswell (Serious Violator) and Rio Rancho alongside dozens of rural mutual-domestic systems.
- **Concrete New Mexico lever:** Fund circuit-rider engineering teams through NMED/NMFA and tie Water Trust Board grants to regional mutual-domestic consolidation so small systems share certified operators and arsenic/disinfection treatment.
- **Global benchmark contrast:** Singapore maintains 100% WHO tap compliance under one statutory board; the Netherlands consolidated >200 utilities into 10 regional public companies at 99.83% compliance.
- [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=NM&p_systyp=CWS&p_act=Y)

### $15.6B 20-year backlog ($7,339/resident) overwhelms a small state tax and ratepayer base

- **Bodies involved:** New Mexico Finance Authority (NMFA â€” DWSRF & Water Trust Board); New Mexico Environment Department (NMED â€” Drinking Water Bureau); New Mexico Public Water Systems (648 Community Systems & Mutual Domestics)
- **Visible right now in:** Albuquerque, Roswell, Las Cruces
- **Hazards affected:** Arsenic, PFOA (PFAS), PFOS (PFAS)
- **Scorecard measures:** Drinking water and wastewater work needed over 20 years; Separate public water systems
- **What drops through the seam:** EPA DWINSA ($3.31B) plus CWNS ($12.28B) totals $15.6B across 2.13 million residents ($7,339/person â€” #4 highest per-capita backlog in the U.S.), leaving rural drinking-water and wastewater upgrades chronically underfunded.
- **Concrete New Mexico lever:** Dedicate recurring state severance-tax / permanent-fund water grants through NMFA for high-poverty rural systems alongside 100% principal-forgiveness DWSRF awards.
- **Global benchmark contrast:** Israel finances bulk water treatment and transmission through one unified national utility (Mekorot) under full-cost national tariff pooling.
- [source](https://www.epa.gov/system/files/other-files/2023-09/7th%20DWINSA%20Total%20Need.xlsx)

### Military AFFF PFAS plumes (Alamogordo 7.4 ppt PFOA) and extreme geogenic minerals stress arid aquifers

- **Bodies involved:** New Mexico Environment Department (NMED â€” Drinking Water Bureau); New Mexico Office of the State Engineer (OSE); New Mexico Public Water Systems (648 Community Systems & Mutual Domestics)
- **Visible right now in:** Alamogordo, Rio Rancho, Las Cruces
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), Arsenic
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits; People drinking from private wells
- **What drops through the seam:** AFFF plumes around Holloman and Cannon AFBs push systems like Alamogordo (7.4 ppt PFOA) above EPA's 4 ppt MCL and threaten 292k private-well residents, while volcanic/basin aquifers show extreme natural arsenic and lithium (up to 467 ug/L in Rio Rancho, 171 ug/L in Las Cruces).
- **Concrete New Mexico lever:** Enforce federal DOD/polluter remediation for AFFF plumes, expand NMED private-well testing and point-of-use RO distributions, and pair OSE aquifer monitoring with treatment grants.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit backed by national aquifer mapping.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### Arid Rio Grande & Ogallala basins average 306 L/person/day home use â€” double Israel's 152 L/day

- **Bodies involved:** New Mexico Office of the State Engineer (OSE); New Mexico Public Water Systems (648 Community Systems & Mutual Domestics)
- **Visible right now in:** Albuquerque, Las Cruces, Rio Rancho
- **Hazards affected:** Nitrate (as N), Arsenic
- **Scorecard measures:** Water used at home, per person per day; Treated wastewater that is used again
- **What drops through the seam:** Despite arid-basin drought and declining Rio Grande snowpack, New Mexico domestic public-supply deliveries still average 306 L/person/day (80.9 GPCD) and split water-rights permitting (OSE) from quality and reuse planning (NMED).
- **Concrete New Mexico lever:** Expand municipal non-potable and aquifer-recharge reuse (building on Albuquerque's San Juan-Chama conjunctive-use model), turf-removal rebates, and universal tiered conservation pricing.
- **Global benchmark contrast:** Israel holds home water use to 152 L/person/day and reuses ~87% of treated wastewater for irrigation and recharge.
- [source](https://doi.org/10.5066/F7TB15V5)

## Notes and sources

**New Mexico Environment Department (NMED â€” Drinking Water Bureau)** (`nmed_dwb`) — New Mexico
  - Owns: Holds Safe Drinking Water Act primacy over 1,121 active public water systems (648 community systems), enforces federal arsenic/radionuclide/microbial/PFAS rules, and leads state military-plume PFAS investigations.
  - Limit: Cannot enforce SDWA limits on private domestic wells serving 292k residents and lacks authority to force consolidation of insolvent rural mutual-domestic water associations. [source](https://www.env.nm.gov/drinking_water/)

**New Mexico Office of the State Engineer (OSE)** (`nm_ose`) — New Mexico
  - Owns: Administers surface-water and groundwater rights, interstate river compacts (Rio Grande, Pecos, Colorado), well-drilling permits, and arid-basin depletion rules across New Mexico.
  - Limit: Regulates water quantity and rights rather than drinking-water treatment quality or municipal capital financing. [source](https://www.ose.state.nm.us/)

**New Mexico Finance Authority (NMFA â€” DWSRF & Water Trust Board)** (`nmfa`) — New Mexico
  - Owns: Administers New Mexico's Drinking Water State Revolving Fund (with NMED) and Water Project Fund grants/loans for municipal, regional, and mutual-domestic water infrastructure.
  - Limit: Small rural systems often lack engineering staff and rate-base capacity to apply for and repay loans against a $15.6B ($7,339/person) 20-year backlog. [source](https://www.nmfinance.com/)

**New Mexico Public Regulation Commission (NMPRC)** (`nmprc`) — New Mexico
  - Owns: Regulates rates, service territories, and capital cost recovery for investor-owned water utilities (such as EPCOR in Clovis) and rural cooperatives under PRC jurisdiction.
  - Limit: Does not regulate municipal utilities (Albuquerque, Las Cruces, Santa Fe, Rio Rancho) and does not set drinking-water health standards. [source](https://www.nm-prc.org/)

**New Mexico Public Water Systems (648 Community Systems & Mutual Domestics)** (`local_utilities`) — New Mexico
  - Owns: Regional municipal authorities (Albuquerque ABCWUA 560k, Rio Rancho 107k, Las Cruces 98k, Santa Fe 91k) plus hundreds of small rural Mutual Domestic Water Consumers Associations (MDWCAs) pump aquifers and run treatment plants.
  - Limit: Tiny rural MDWCAs lack certified operators and scale â€” driving 134 health-based violators (20.7% of all CWS, #1 worst in the U.S.) and 57 EPA Serious Violators. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=NM&p_systyp=CWS&p_act=Y)

**Israel Water Authority** (`israel_water_authority`) — Israel
  - Owns: Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations.
  - Limit: Relies on coastal Mediterranean desalination access that landlocked states do not share. [source](https://documents1.worldbank.org/curated/en/657531504204943236/pdf/Water-management-in-Israel-key-innovations-and-lessons-learned-for-water-scarce-countries.pdf)

**Mekorot (Israel National Water Company)** (`israel_mekorot`) — Israel
  - Owns: National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations.
  - Limit: Operates bulk supply rather than local household service lines. [source](https://library.mevaker.gov.il/sites/DigitalLibrary/Documents/2024/2024.01-74A/EN/2024-74A-305-Water-Taagid-Taktzir-EN.pdf)

**PUB, Singapore's National Water Agency** (`singapore_pub`) — Singapore
  - Owns: Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs.
  - Limit: Operates in a dense island city-state with sea outfall for brine. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)

**10 Dutch Public Regional Drinking Water Companies (Vewin)** (`nl_drinking_water_companies`) — Netherlands
  - Owns: Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs.
  - Limit: Do not directly regulate upstream farm runoff or industrial PFAS discharges. [source](https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf)

**Human Environment and Transport Inspectorate (ILT, Netherlands)** (`nl_ilt`) — Netherlands
  - Owns: National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities.
  - Limit: Cannot directly remediate indoor private plumbing or transboundary river inflows. [source](https://www.ilent.nl/documenten/drinkwater/drinkwater/rapporten/drinkwaterkwaliteit-2025)

**Danish Waterworks & National Groundwater Framework (DANVA / GEUS)** (`dk_waterworks_framework`) — Denmark
  - Owns: Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax.
  - Limit: Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. [source](https://www.danva.dk/vandital)

**New Mexico Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`new_mexico_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $7.38M/yr
  - Bottleneck: Annual federal EPA base capitalization ($3.84 M DWSRF + $3.54 M CWSRF = $7.38 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**New Mexico Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`new_mexico_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $37.1M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $12.22 M CWSRF = $37.10 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**New Mexico Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`new_mexico_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $8.69M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $1.05 M CWSRF = $8.69 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**New Mexico Local Rates, NMFA DWSRF & Water Trust Board Financing** (`nm_local_rates_and_nmfa`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: New Mexico carries a $15.6B 20-year EPA backlog ($7,339 per resident â€” one of the highest per-capita burdens in the U.S.), and tiny rural mutual-domestic utilities cannot borrow or raise rates enough to replace failing wells and treatment plants. [source](https://www.nmfinance.com/)
