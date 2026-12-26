# Florida water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Florida's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**5 Florida bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Florida's EPA-surveyed infrastructure need ($73.3B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $73.3B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$3,665M/yr** ($73.3B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $38.22M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $208.6M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Florida vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Florida | Florida Department of Environmental Protection (FDEP) | regulator | Holds federal Safe Drinking Water Act primacy over 4,843 active public water systems (1,598 community systems), administers Chapter 62-550 drinking-water rules and Florida's DWSRF/CWSRF loan programs, and tracks PFAS contamination plumes. | Cannot enforce federal SDWA rules on private residential wells serving 2.46 million Floridians and splits groundwater permitting with five independent regional Water Management Districts. |
| Florida | Five Florida Regional Water Management Districts (SFWMD, SWFWMD, SJRWMD, SRWMD, NWFWMD) | regulator | Issue consumptive-use aquifer withdrawal permits, regulate well construction, protect springs/wetlands, and manage regional water-supply planning and flood control across Florida's five hydrologic basins. | Do not hold SDWA tap-water enforcement primacy and do not operate municipal drinking-water treatment plants. |
| Florida | Florida Department of Health (FDOH & County Health Departments) | regulator | Assists FDEP on drinking-water health risk evaluations, issues health advisories, operates delegated drinking-water programs in select counties, and oversees private domestic well construction and safety guidance. | Cannot mandate recurring routine PFAS, nitrate, or arsenic testing for existing private wells and does not finance municipal PFAS treatment plants. |
| Florida | Florida Public Service Commission (FPSC) | regulator | Regulates rates, service territories, and capital cost recovery for investor-owned water and wastewater utilities operating across jurisdictional Florida counties. | Does not regulate rates or budgets of municipal and county water giants (Miami-Dade, JEA, Tampa, Palm Beach County, OUC) and does not set water-quality standards. |
| Florida | Florida Public Water Utilities (1,598 Community Systems) | operator | Large county/municipal systems (Miami-Dade 2.38M, JEA 827k, Tampa 734k, Palm Beach County 671k, Orlando OUC 536k) plus over 1,500 smaller systems operate wellfields, reverse-osmosis/lime-softening plants, and distribution mains. | Small systems struggle with sustained compliance (164 EPA Serious Violators statewide), and even major utilities tapping unconfined coastal aquifers cannot prevent upstream AFFF, landfill, or septic PFAS plumes. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Florida Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Florida Department of Environmental Protection (FDEP) | pipes & plants | revolving loan (repaid) | $38.22M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($13.86 M DWSRF + $24.35 M CWSRF = $38.22 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Florida Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Florida Department of Environmental Protection (FDEP) | pipes & plants | revolving loan (repaid) | $173.8M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($89.82 M DWSRF + $84.00 M CWSRF = $173.81 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Florida Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Florida Department of Environmental Protection (FDEP) | pipes & plants | grant / settlement | $34.82M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($27.57 M DWSRF + $7.25 M CWSRF = $34.82 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Florida Utility Rates & FDEP DWSRF Loans | Florida Public Water Utilities (1,598 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers and repayable FDEP DWSRF/CWSRF loans carry most of Florida's $73.3B 20-year backlog ($3,125/resident â€” #3 largest in the U.S.), while federal BIL Emerging Contaminants funds only partially offset PFAS plant retrofits across 160 affected utilities. |

## Structural seams (where problems fall through)

### 11.10 million Floridians (52.1% tested â€” #1 in the U.S.) drink from systems above EPA's 4 ppt PFAS MCLs

- **Bodies involved:** Florida Department of Environmental Protection (FDEP); Five Florida Regional Water Management Districts (SFWMD, SWFWMD, SJRWMD, SRWMD, NWFWMD); Florida Public Water Utilities (1,598 Community Systems)
- **Visible right now in:** Miami-Dade (MDWASA), Palm Beach County, Tampa
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), PFNA (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits; Public water systems meeting every federal health standard
- **What drops through the seam:** EPA UCMR 5 found 160 of 408 tested Florida systems above federal 4 ppt / 10 ppt PFAS limits, driven by shallow unconfined coastal aquifers and urban rivers: Miami-Dade hit 33.0 ppt PFOS / 14.0 ppt PFOA / 9.4 ppt PFHxS, Palm Beach County hit 20.0 ppt PFOS / 9.0 ppt PFOA, and Tampa hit 6.9 ppt PFOS / 4.6 ppt PFOA (while deep Floridan Aquifer systems in Jacksonville and Orlando tested non-detect).
- **Concrete Florida lever:** Accelerate FDEP DWSRF Emerging Contaminants financing for GAC, ion-exchange, and membrane upgrades at Biscayne/surficial wellfields, and pair WMD wellfield protection zones with enforceable industrial/AFFF PFAS cleanup orders.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across ~99% groundwater utilities backed by national aquifer mapping.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### 164 EPA Serious Violators (10.3% of Florida's 1,598 community systems) sit in chronic SDWA non-compliance

- **Bodies involved:** Florida Department of Environmental Protection (FDEP); Florida Department of Health (FDOH & County Health Departments); Florida Public Service Commission (FPSC); Florida Public Water Utilities (1,598 Community Systems)
- **Visible right now in:** Palm Beach County
- **Hazards affected:** Lead, Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5)
- **Scorecard measures:** Public water systems meeting every federal health standard; Separate public water systems
- **What drops through the seam:** Even though Florida's five largest metro systems stay largely violation-free, 164 mostly small and private community systems across Florida are flagged as EPA Serious Violators (10.3% of active CWS â€” top 3 worst rate in the U.S.), exposing gaps in small-system monitoring, reporting, and enforcement.
- **Concrete Florida lever:** Use FDEP receivership and FPSC regional acquisition/interconnection authority to fold chronically failing small systems into financially capable county or regional utilities.
- **Global benchmark contrast:** The Netherlands consolidated >200 utilities into 10 regional public companies achieving 99.83% statutory compliance.
- [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=FL&p_systyp=CWS&p_act=Y)

### $73.3B 20-year backlog (#3 in the U.S.) collides with 319 L/day home water use and coastal saltwater intrusion

- **Bodies involved:** Florida Department of Environmental Protection (FDEP); Five Florida Regional Water Management Districts (SFWMD, SWFWMD, SJRWMD, SRWMD, NWFWMD); Florida Public Water Utilities (1,598 Community Systems)
- **Visible right now in:** Miami-Dade (MDWASA), Tampa, Orlando (OUC), Jacksonville (JEA Major Grid)
- **Hazards affected:** Nitrate (as N), PFOA (PFAS), PFOS (PFAS)
- **Scorecard measures:** Drinking water and wastewater work needed over 20 years; Water used at home, per person per day
- **What drops through the seam:** Florida carries $26.8B in drinking-water need plus $46.6B in clean-water/septic-to-sewer need while household water deliveries average 319 L/person/day (3.3x Denmark's 97 L/day), driving groundwater drawdown, spring nitrate loading, and coastal saltwater intrusion.
- **Concrete Florida lever:** Pair WMD inclining-block conservation tariffs and mandatory reclaimed-water irrigation standards with sustained state grant matches for septic-to-sewer and membrane/reuse capacity.
- **Global benchmark contrast:** Singapore recycles up to 40% via NEWater at 141 L/person/day, while Denmark holds home use to 97 L/person/day through universal metering and volumetric pricing.
- [source](https://www.epa.gov/system/files/other-files/2023-09/7th%20DWINSA%20Total%20Need.xlsx)

### 2.46 million Floridians (10.5%) drink from private wells over permeable karst and surficial aquifers

- **Bodies involved:** Florida Department of Health (FDOH & County Health Departments); Florida Department of Environmental Protection (FDEP); Five Florida Regional Water Management Districts (SFWMD, SWFWMD, SJRWMD, SRWMD, NWFWMD)
- **Visible right now in:** Jacksonville (JEA Major Grid), Orlando (OUC)
- **Hazards affected:** Nitrate (as N), Arsenic, PFOA (PFAS), PFOS (PFAS)
- **Scorecard measures:** People drinking from private wells
- **What drops through the seam:** Florida's porous limestone geology transmits surface septic nitrate, agricultural runoff, and AFFF PFAS rapidly into shallow private wells serving 2.46M residents who have no mandatory ongoing SDWA water-quality monitoring.
- **Concrete Florida lever:** Expand FDOH private-well PFAS and nitrate testing subsidies in high-vulnerability karst basins and mandate certified testing at property sale.
- **Global benchmark contrast:** Singapore and the Netherlands connect >99.9% of households to continuously audited public networks.
- [source](https://doi.org/10.5066/F7TB15V5)

## Notes and sources

**Florida Department of Environmental Protection (FDEP)** (`fl_dep`) — Florida
  - Owns: Holds federal Safe Drinking Water Act primacy over 4,843 active public water systems (1,598 community systems), administers Chapter 62-550 drinking-water rules and Florida's DWSRF/CWSRF loan programs, and tracks PFAS contamination plumes.
  - Limit: Cannot enforce federal SDWA rules on private residential wells serving 2.46 million Floridians and splits groundwater permitting with five independent regional Water Management Districts. [source](https://floridadep.gov/water/source-drinking-water)

**Five Florida Regional Water Management Districts (SFWMD, SWFWMD, SJRWMD, SRWMD, NWFWMD)** (`fl_wmds`) — Florida
  - Owns: Issue consumptive-use aquifer withdrawal permits, regulate well construction, protect springs/wetlands, and manage regional water-supply planning and flood control across Florida's five hydrologic basins.
  - Limit: Do not hold SDWA tap-water enforcement primacy and do not operate municipal drinking-water treatment plants. [source](https://floridadep.gov/owper/water-policy/content/water-management-districts)

**Florida Department of Health (FDOH & County Health Departments)** (`fl_doh`) — Florida
  - Owns: Assists FDEP on drinking-water health risk evaluations, issues health advisories, operates delegated drinking-water programs in select counties, and oversees private domestic well construction and safety guidance.
  - Limit: Cannot mandate recurring routine PFAS, nitrate, or arsenic testing for existing private wells and does not finance municipal PFAS treatment plants. [source](https://www.floridahealth.gov/environmental-health/drinking-water/)

**Florida Public Service Commission (FPSC)** (`fl_psc`) — Florida
  - Owns: Regulates rates, service territories, and capital cost recovery for investor-owned water and wastewater utilities operating across jurisdictional Florida counties.
  - Limit: Does not regulate rates or budgets of municipal and county water giants (Miami-Dade, JEA, Tampa, Palm Beach County, OUC) and does not set water-quality standards. [source](https://www.floridapsc.com/)

**Florida Public Water Utilities (1,598 Community Systems)** (`local_utilities`) — Florida
  - Owns: Large county/municipal systems (Miami-Dade 2.38M, JEA 827k, Tampa 734k, Palm Beach County 671k, Orlando OUC 536k) plus over 1,500 smaller systems operate wellfields, reverse-osmosis/lime-softening plants, and distribution mains.
  - Limit: Small systems struggle with sustained compliance (164 EPA Serious Violators statewide), and even major utilities tapping unconfined coastal aquifers cannot prevent upstream AFFF, landfill, or septic PFAS plumes. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=FL&p_systyp=CWS&p_act=Y)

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

**Florida Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`florida_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $38.22M/yr
  - Bottleneck: Annual federal EPA base capitalization ($13.86 M DWSRF + $24.35 M CWSRF = $38.22 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Florida Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`florida_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $173.8M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($89.82 M DWSRF + $84.00 M CWSRF = $173.81 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Florida Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`florida_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $34.82M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($27.57 M DWSRF + $7.25 M CWSRF = $34.82 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Florida Utility Rates & FDEP DWSRF Loans** (`fl_local_rates_and_dwsrf`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers and repayable FDEP DWSRF/CWSRF loans carry most of Florida's $73.3B 20-year backlog ($3,125/resident â€” #3 largest in the U.S.), while federal BIL Emerging Contaminants funds only partially offset PFAS plant retrofits across 160 affected utilities. [source](https://floridadep.gov/wra/srf)
