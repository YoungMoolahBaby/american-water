# South Dakota water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of South Dakota's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**3 South Dakota bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** South Dakota's EPA-surveyed infrastructure need ($3.3B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $3.3B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$165M/yr** ($3.3B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $7.38M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $45.79M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: South Dakota vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| South Dakota | South Dakota Department of Agriculture and Natural Resources (DANR â€” Drinking Water Program) | regulator | Consolidated environmental and water-rights agency holding SDWA primacy over 718 active public water systems (512 community systems), issuing water-right permits, and managing technical review for DWSRF and CWSRF. | Cannot enforce SDWA limits on 128,711 South Dakotans using private domestic wells or on sovereign tribal water systems regulated directly by EPA Region 8. |
| South Dakota | South Dakota Board of Water and Natural Resources (BWNR) | funder | Approves State Water Facilities Plan placement and awards DWSRF/CWSRF loans, BIL principal forgiveness, and state Consolidated Water Facilities Construction Program grants. | Relies on legislative appropriations and repayable SRF loans to address $3.3B in 20-year drinking-water and clean-water needs ($3,529/resident). |
| South Dakota | South Dakota Municipal Utilities & Regional Rural Water Systems (512 Community Systems) | operator | Regional anchors (Sioux Falls 216k, Rapid City 72k, Aberdeen 28k, Brookings 23k, Rapid Valley 11k) plus multistate regional rural-water systems (Lewis & Clark Regional Water System, WEB Water) operate plants and long-distance pipelines. | Small rural towns face recurring surface-water turbidity and TTHM treatment challenges (14 health-violating CWS, 4 EPA Serious Violators) alongside legacy lead plumbing. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| South Dakota Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | South Dakota Department of Agriculture and Natural Resources (DANR â€” Drinking Water Program) | pipes & plants | revolving loan (repaid) | $7.38M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($3.84 M DWSRF + $3.54 M CWSRF = $7.38 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| South Dakota Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | South Dakota Department of Agriculture and Natural Resources (DANR â€” Drinking Water Program) | pipes & plants | revolving loan (repaid) | $37.1M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $12.22 M CWSRF = $37.10 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| South Dakota Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | South Dakota Department of Agriculture and Natural Resources (DANR â€” Drinking Water Program) | pipes & plants | grant / settlement | $8.69M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $1.05 M CWSRF = $8.69 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| South Dakota Utility Rates, DANR/BWNR DWSRF/CWSRF & State Water Plan Grants | South Dakota Municipal Utilities & Regional Rural Water Systems (512 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers and repayable BWNR SRF loans carry most of South Dakota's $3.3B 20-year water and wastewater backlog ($3,529/resident: $2.17B drinking water + $1.12B clean water), alongside major regional pipeline expansions. |

## Structural seams (where problems fall through)

### Aberdeen's 7 IESWTR turbidity violations (2022-2026) & 14 health-violating small CWS across 512 utilities

- **Bodies involved:** South Dakota Department of Agriculture and Natural Resources (DANR â€” Drinking Water Program); South Dakota Board of Water and Natural Resources (BWNR); South Dakota Municipal Utilities & Regional Rural Water Systems (512 Community Systems)
- **Visible right now in:** Aberdeen, SD, Brookings, Sioux Falls
- **Hazards affected:** Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5)
- **Scorecard measures:** Public water systems meeting every federal health standard; Separate public water systems; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** EPA ECHO records 14 of 511 active South Dakota CWS (22,675 residents) with 3-year health violations and 4 Serious Violators, while Aberdeen alone logged seven IESWTR filtration/turbidity Treatment Technique violations from April 2022 through Feb 2026.
- **Concrete South Dakota lever:** Pair BWNR grant-heavy State Water Plan awards with regional Missouri River pipeline interconnections (Lewis & Clark, WEB Water, Dakota Mainstem) for drought- and turbidity-stressed towns.
- **Global benchmark contrast:** The Netherlands consolidated >200 utilities into 10 regional public companies achieving 99.83% compliance.
- [source](https://data.epa.gov/efservice/VIOLATION/PWSID/SD4600020/IS_HEALTH_BASED_IND/Y/JSON)

### Brookings (8.0 ppb) & Rapid City (6.0 ppb) tap lead fail Dutch 5 ppb cap amid 5,031 lead/GRR pipes

- **Bodies involved:** South Dakota Department of Agriculture and Natural Resources (DANR â€” Drinking Water Program); South Dakota Board of Water and Natural Resources (BWNR); South Dakota Municipal Utilities & Regional Rural Water Systems (512 Community Systems)
- **Visible right now in:** Brookings, Rapid City, Sioux Falls
- **Hazards affected:** Lead
- **Scorecard measures:** Lead service lines still in the ground
- **What drops through the seam:** EPA projects 3,435 lead + 1,596 GRR lines across South Dakota; Brookings improved from 14.0 ppb (2021) to 8.0 ppb (2023) and Rapid City rose to 6.0 ppb (2024) â€” both still above the Netherlands' 5 ppb cap.
- **Concrete South Dakota lever:** Use DANR/BWNR BIL Lead Service Line Replacement principal forgiveness to eliminate all 5,031 projected lead/GRR pipes in Brookings, Rapid City, and older Plains towns before 2037.
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb lead cap and eliminated nearly all buried lead service lines nationwide.
- [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx)

### Rapid Valley (5.7 ppt PFOS / 5.8 ppt PFHxS) & Rapid City (5.6 ppt PFHxS) reflect Black Hills military AFFF plumes

- **Bodies involved:** South Dakota Department of Agriculture and Natural Resources (DANR â€” Drinking Water Program); South Dakota Municipal Utilities & Regional Rural Water Systems (512 Community Systems)
- **Visible right now in:** Rapid Valley (Ellsworth Corridor), Rapid City
- **Hazards affected:** PFOS (PFAS), PFHxS (PFAS), PFOA (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits
- **What drops through the seam:** While eastern South Dakota (Sioux Falls, Aberdeen) posted non-detect PFAS in UCMR 5, Rapid Valley Sanitary District (11,408 residents near Ellsworth AFB) exceeded EPA's 4 ppt PFOS MCL (5.7 ppt PFOS + 5.8 ppt PFHxS), and Rapid City detected 5.6 ppt PFHxS (>Denmark's 2 ppt legal cap).
- **Concrete South Dakota lever:** Enforce DoD/Ellsworth AFB polluter-pays remediation and direct DANR BIL Emerging Contaminants funds to Rapid Valley and surrounding Black Hills wellfields.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across public drinking-water supplies.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### 128,711 South Dakotans (13.8%) on unregulated private wells & rural/tribal safe-water gaps

- **Bodies involved:** South Dakota Department of Agriculture and Natural Resources (DANR â€” Drinking Water Program); South Dakota Board of Water and Natural Resources (BWNR)
- **Visible right now in:** Sioux Falls, Rapid City
- **Hazards affected:** Nitrate (as N), Arsenic
- **Scorecard measures:** People drinking from private wells; Water used at home, per person per day
- **What drops through the seam:** 13.8% of South Dakotans draw from private domestic wells outside SDWA testing (vulnerable to glacial-aquifer arsenic, high sulfate, and agricultural nitrate), alongside capital gaps on sovereign tribal rural systems.
- **Concrete South Dakota lever:** Keep funding rural regional water-system hookups (WEB, Lewis & Clark, Mid-Dakota, Mni Wiconi) and expand DANR subsidized private-well arsenic/nitrate testing.
- **Global benchmark contrast:** Denmark maps national aquifers and holds household water use to 97 L/day (vs. South Dakota's 220 L/day).
- [source](https://doi.org/10.5066/F7TB15V5)

## Notes and sources

**South Dakota Department of Agriculture and Natural Resources (DANR â€” Drinking Water Program)** (`sd_danr`) — South Dakota
  - Owns: Consolidated environmental and water-rights agency holding SDWA primacy over 718 active public water systems (512 community systems), issuing water-right permits, and managing technical review for DWSRF and CWSRF.
  - Limit: Cannot enforce SDWA limits on 128,711 South Dakotans using private domestic wells or on sovereign tribal water systems regulated directly by EPA Region 8. [source](https://danr.sd.gov/OfficeOfWater/DrinkingWater/default.aspx)

**South Dakota Board of Water and Natural Resources (BWNR)** (`sd_bwnr`) — South Dakota
  - Owns: Approves State Water Facilities Plan placement and awards DWSRF/CWSRF loans, BIL principal forgiveness, and state Consolidated Water Facilities Construction Program grants.
  - Limit: Relies on legislative appropriations and repayable SRF loans to address $3.3B in 20-year drinking-water and clean-water needs ($3,529/resident). [source](https://danr.sd.gov/Funding/default.aspx)

**South Dakota Municipal Utilities & Regional Rural Water Systems (512 Community Systems)** (`local_utilities`) — South Dakota
  - Owns: Regional anchors (Sioux Falls 216k, Rapid City 72k, Aberdeen 28k, Brookings 23k, Rapid Valley 11k) plus multistate regional rural-water systems (Lewis & Clark Regional Water System, WEB Water) operate plants and long-distance pipelines.
  - Limit: Small rural towns face recurring surface-water turbidity and TTHM treatment challenges (14 health-violating CWS, 4 EPA Serious Violators) alongside legacy lead plumbing. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=SD&p_systyp=CWS&p_act=Y)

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

**South Dakota Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`south_dakota_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $7.38M/yr
  - Bottleneck: Annual federal EPA base capitalization ($3.84 M DWSRF + $3.54 M CWSRF = $7.38 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**South Dakota Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`south_dakota_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $37.1M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $12.22 M CWSRF = $37.10 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**South Dakota Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`south_dakota_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $8.69M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $1.05 M CWSRF = $8.69 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**South Dakota Utility Rates, DANR/BWNR DWSRF/CWSRF & State Water Plan Grants** (`sd_local_rates_and_danr_bwnr_srf`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers and repayable BWNR SRF loans carry most of South Dakota's $3.3B 20-year water and wastewater backlog ($3,529/resident: $2.17B drinking water + $1.12B clean water), alongside major regional pipeline expansions. [source](https://danr.sd.gov/Funding/default.aspx)
