# California water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of California's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**5 California bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** California's EPA-surveyed infrastructure need ($149B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $149B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$7,450M/yr** ($149B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $93.05M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $544.3M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: California vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| California | California State Water Resources Control Board (Division of Drinking Water & 9 Regional Boards) | regulator | Holds SDWA primacy over 8,259 active public water systems (3,063 community systems), enforces California's Oct 2024 10 ppb Chromium-6 MCL and PFAS Notification/Response Levels, runs the SB 200 SAFER program (~$130M/yr continuous state fund for failing systems), and administers DWSRF/CWSRF financing. | Cannot enforce SDWA limits on 1.44 million residents on private domestic wells and faces decades-long backlogs consolidating hundreds of tiny, chronically failing rural systems. |
| California | California Department of Water Resources (DWR) | operator | Operates the State Water Project conveyance network, oversees Sustainable Groundwater Management Act (SGMA) basin plans across overdrafted Central Valley aquifers, and conducts statewide drought and water-supply planning. | Does not enforce tap-water drinking quality standards (SWRCB DDW does) and does not operate local municipal retail treatment plants. |
| California | California Public Utilities Commission (CPUC) | regulator | Regulates rates, service quality, and PFAS/Chromium-6 capital cost recovery for California's investor-owned water utilities (including San Jose Water serving 1.04M residents, Cal Water, and Golden State Water). | Does not regulate rates of municipal utilities or public water districts (LADWP, San Diego, Fresno, Sacramento) and does not set health MCLs. |
| California | Metropolitan Water District of Southern California (MWD) & Regional Wholesalers | operator | Imports, treats, and delivers Colorado River and State Water Project wholesale water to 26 member agencies serving ~19 million Southern Californians (with SFPUC and Valley Water playing parallel regional wholesale roles in the Bay Area). | Does not control local retail service lines or groundwater contamination in municipal wellfields outside its wholesale deliveries. |
| California | California Local Water Utilities & Districts (3,063 Community Systems) | operator | Mega-city utilities (LADWP 3.88M, East Bay MUD 1.47M, San Diego 1.41M, San Jose Water 1.04M, Fresno 546k, Sacramento 528k) and ~3,000 smaller municipal, mutual, and private water companies operate local wells, treatment plants, and distribution pipes. | Small rural systems lack technical and financial scale to build arsenic, nitrate, 1,2,3-TCP, Chromium-6, or PFAS plants without permanent state grants or regional consolidation. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| California Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | California State Water Resources Control Board (Division of Drinking Water & 9 Regional Boards) | pipes & plants | revolving loan (repaid) | $93.05M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($41.45 M DWSRF + $51.60 M CWSRF = $93.05 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| California Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | California State Water Resources Control Board (Division of Drinking Water & 9 Regional Boards) | pipes & plants | revolving loan (repaid) | $446.5M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($268.50 M DWSRF + $177.97 M CWSRF = $446.47 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| California Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | California State Water Resources Control Board (Division of Drinking Water & 9 Regional Boards) | pipes & plants | grant / settlement | $97.79M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($82.43 M DWSRF + $15.36 M CWSRF = $97.79 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| California Utility Rates, SWRCB DWSRF/CWSRF & SB 200 SAFER Fund | California Local Water Utilities & Districts (3,063 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | California's SB 200 SAFER fund (~$130M/yr continuous state appropriation) and EPA FY2024 BIL/DWSRF allotments ($50.3M base + $248.0M general supplemental + $82.4M emerging contaminants) still cover a fraction of the nation's largest 20-year water backlog ($149.0B = $7.45B/yr), leaving local ratepayers to finance most PFAS, Chromium-6, and pipe upgrades. |

## Structural seams (where problems fall through)

### 11.14 million Californians (28.7% tested across 166 utilities) exceed EPA's 4 ppt PFAS MCLs

- **Bodies involved:** California State Water Resources Control Board (Division of Drinking Water & 9 Regional Boards); California Public Utilities Commission (CPUC); California Local Water Utilities & Districts (3,063 Community Systems)
- **Visible right now in:** Sacramento, Fresno, San Jose (San Jose Water)
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), PFNA (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits; Public water systems meeting every federal health standard
- **What drops through the seam:** While LA (LADWP) and San Diego test non-detect, EPA UCMR 5 logged severe PFAS in urban groundwater wellfields: Sacramento hit 41.4 ppt PFOS / 19.1 ppt PFHxS / 17.3 ppt PFOA, Fresno hit 30.0 ppt PFOS / 30.0 ppt PFHxS / 16.0 ppt PFOA / 8.0 ppt PFNA, and San Jose Water hit 6.2 ppt PFOS.
- **Concrete California lever:** Convert DDW's 4 ppt PFOA/PFOS Notification Levels into binding state MCLs aligned with EPA, accelerate CPUC cost-recovery offset by manufacturer settlements, and direct BIL Emerging Contaminants grants to GAC/IX wellhead builds.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across public groundwater systems backed by national aquifer mapping.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### 505 community water systems (17.3% of CA CWS; 1.17M residents) violate federal health standards

- **Bodies involved:** California State Water Resources Control Board (Division of Drinking Water & 9 Regional Boards); California Department of Water Resources (DWR); California Local Water Utilities & Districts (3,063 Community Systems)
- **Visible right now in:** Fresno, Sacramento
- **Hazards affected:** Arsenic, Nitrate (as N)
- **Scorecard measures:** Public water systems meeting every federal health standard; Separate public water systems
- **What drops through the seam:** EPA ECHO records 505 health-violating CA CWS and 32 Serious Violatorsâ€”concentrated in small, low-income Central Valley systems facing arsenic, agricultural nitrate, 1,2,3-TCP, and California's reinstated 10 ppb Chromium-6 MCL.
- **Concrete California lever:** Use SB 200 SAFER authority and mandatory consolidation orders to fold chronically failing small systems into compliant regional municipal providers and expand CV-SALTS polluter-funded nitrate mitigation.
- **Global benchmark contrast:** Singapore reaches 100% WHO tap compliance and the Netherlands reaches 99.83% across 10 consolidated regional public companies.
- [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=CA&p_systyp=CWS&p_act=Y)

### $149.0B 20-year backlog (#1 in U.S.) split across 3,063 community utilities and 4 state/regional bodies

- **Bodies involved:** California State Water Resources Control Board (Division of Drinking Water & 9 Regional Boards); California Department of Water Resources (DWR); California Public Utilities Commission (CPUC); Metropolitan Water District of Southern California (MWD) & Regional Wholesalers; California Local Water Utilities & Districts (3,063 Community Systems)
- **Visible right now in:** Los Angeles (LADWP), San Diego, San Jose (San Jose Water), Fresno, Sacramento
- **Hazards affected:** Lead, PFOA (PFAS), PFOS (PFAS)
- **Scorecard measures:** Drinking water and wastewater work needed over 20 years; Separate public water systems; State and regional bodies that share responsibility for water
- **What drops through the seam:** California faces $83.5B in drinking-water needs and $65.5B in clean-water needs ($3,786/resident) across 8,259 public systems while water rights/conveyance (DWR), quality (SWRCB), IOU rates (CPUC), and wholesale supply (MWD) remain institutionally split.
- **Concrete California lever:** Expand regional joint-powers treatment hubs and tie state bond/SRF allocations to audited water-loss reductions and consolidation of distressed small systems.
- **Global benchmark contrast:** Israel runs a unified Water Authority and national bulk carrier (Mekorot) across 56 municipal corporations.
- [source](https://www.epa.gov/system/files/other-files/2023-09/7th%20DWINSA%20Total%20Need.xlsx)

### 324 L/person/day arid-state home use (2.3x Singapore) & 1.44M residents on unregulated private wells

- **Bodies involved:** California Department of Water Resources (DWR); California State Water Resources Control Board (Division of Drinking Water & 9 Regional Boards); California Local Water Utilities & Districts (3,063 Community Systems)
- **Visible right now in:** Los Angeles (LADWP), San Diego, Fresno
- **Hazards affected:** Nitrate (as N), Arsenic
- **Scorecard measures:** Water used at home, per person per day; People drinking from private wells
- **What drops through the seam:** Despite urban drought cuts, statewide public-supply domestic deliveries still average 324 L/person/day while 1.44 million rural Californians rely on unregulated domestic wells vulnerable to SGMA aquifer overdraft, dry wells, nitrate, and arsenic.
- **Concrete California lever:** Accelerate potable water reuse (Direct Potable Reuse rules), urban turf-replacement conservation, and SGMA domestic-well mitigation funds with certified point-of-use RO for rural households.
- **Global benchmark contrast:** Israel reuses 87% of treated wastewater and Singapore holds home water use to 141 L/person/day with 100% piped coverage.
- [source](https://doi.org/10.5066/F7TB15V5)

## Notes and sources

**California State Water Resources Control Board (Division of Drinking Water & 9 Regional Boards)** (`ca_swrcb_ddw`) — California
  - Owns: Holds SDWA primacy over 8,259 active public water systems (3,063 community systems), enforces California's Oct 2024 10 ppb Chromium-6 MCL and PFAS Notification/Response Levels, runs the SB 200 SAFER program (~$130M/yr continuous state fund for failing systems), and administers DWSRF/CWSRF financing.
  - Limit: Cannot enforce SDWA limits on 1.44 million residents on private domestic wells and faces decades-long backlogs consolidating hundreds of tiny, chronically failing rural systems. [source](https://www.waterboards.ca.gov/drinking_water/programs/)

**California Department of Water Resources (DWR)** (`ca_dwr`) — California
  - Owns: Operates the State Water Project conveyance network, oversees Sustainable Groundwater Management Act (SGMA) basin plans across overdrafted Central Valley aquifers, and conducts statewide drought and water-supply planning.
  - Limit: Does not enforce tap-water drinking quality standards (SWRCB DDW does) and does not operate local municipal retail treatment plants. [source](https://water.ca.gov/)

**California Public Utilities Commission (CPUC)** (`ca_cpuc`) — California
  - Owns: Regulates rates, service quality, and PFAS/Chromium-6 capital cost recovery for California's investor-owned water utilities (including San Jose Water serving 1.04M residents, Cal Water, and Golden State Water).
  - Limit: Does not regulate rates of municipal utilities or public water districts (LADWP, San Diego, Fresno, Sacramento) and does not set health MCLs. [source](https://www.cpuc.ca.gov/industries-and-topics/water)

**Metropolitan Water District of Southern California (MWD) & Regional Wholesalers** (`ca_mwd`) — California
  - Owns: Imports, treats, and delivers Colorado River and State Water Project wholesale water to 26 member agencies serving ~19 million Southern Californians (with SFPUC and Valley Water playing parallel regional wholesale roles in the Bay Area).
  - Limit: Does not control local retail service lines or groundwater contamination in municipal wellfields outside its wholesale deliveries. [source](https://www.mwdh2o.com/)

**California Local Water Utilities & Districts (3,063 Community Systems)** (`local_utilities`) — California
  - Owns: Mega-city utilities (LADWP 3.88M, East Bay MUD 1.47M, San Diego 1.41M, San Jose Water 1.04M, Fresno 546k, Sacramento 528k) and ~3,000 smaller municipal, mutual, and private water companies operate local wells, treatment plants, and distribution pipes.
  - Limit: Small rural systems lack technical and financial scale to build arsenic, nitrate, 1,2,3-TCP, Chromium-6, or PFAS plants without permanent state grants or regional consolidation. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=CA&p_systyp=CWS&p_act=Y)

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

**California Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`california_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $93.05M/yr
  - Bottleneck: Annual federal EPA base capitalization ($41.45 M DWSRF + $51.60 M CWSRF = $93.05 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**California Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`california_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $446.5M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($268.50 M DWSRF + $177.97 M CWSRF = $446.47 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**California Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`california_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $97.79M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($82.43 M DWSRF + $15.36 M CWSRF = $97.79 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**California Utility Rates, SWRCB DWSRF/CWSRF & SB 200 SAFER Fund** (`ca_local_rates_srf_safer`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: California's SB 200 SAFER fund (~$130M/yr continuous state appropriation) and EPA FY2024 BIL/DWSRF allotments ($50.3M base + $248.0M general supplemental + $82.4M emerging contaminants) still cover a fraction of the nation's largest 20-year water backlog ($149.0B = $7.45B/yr), leaving local ratepayers to finance most PFAS, Chromium-6, and pipe upgrades. [source](https://www.waterboards.ca.gov/safer/)
