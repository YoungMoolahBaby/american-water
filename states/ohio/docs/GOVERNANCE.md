# Ohio water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Ohio's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**4 Ohio bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Ohio's EPA-surveyed infrastructure need ($36.6B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $36.6B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$1,830M/yr** ($36.6B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $49.29M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $225.6M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Ohio vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Ohio | Ohio Environmental Protection Agency (Ohio EPA) | regulator | Holds Safe Drinking Water Act primacy over 4,143 active public water systems (1,122 community systems), enforces lead-inventory and PFAS rules, ranks Water Supply Revolving Loan Account (WSRLA) projects, and delivers H2Ohio lead grants. | Cannot enforce SDWA limits on private domestic wells serving 1.86 million Ohioans and does not directly operate municipal treatment plants or set local municipal water rates. |
| Ohio | Ohio Water Development Authority (OWDA) | funder | Issues revenue bonds and financially administers below-market infrastructure loans for Ohio EPA's Water Supply Revolving Loan Account (WSRLA) and Water Pollution Control Loan Fund (WPCLF). | Provides repayable capital financing rather than a permanent statewide grant pool sized to Ohio's $36.6B 20-year drinking-water and wastewater backlog. |
| Ohio | Public Utilities Commission of Ohio (PUCO) | regulator | Regulates rates, service territories, and infrastructure-replacement riders for investor-owned water and wastewater utilities operating in Ohio. | Does not regulate rates or capital budgets of municipal water systems (Columbus, Cleveland, Cincinnati, Toledo, Akron) or county water districts, which answer to local councils. |
| Ohio | Ohio Local Public Water Systems (1,122 Community Systems) | operator | Regional municipal giants (Columbus 1.31M, Cleveland 1.31M, Cincinnati 800k, Toledo 360k, Akron 280k) alongside hundreds of small village systems operate plants, manage distribution mains, and fund local lead-line and PFAS upgrades. | Small systems lack treatment engineering scale (56 EPA Serious Violators statewide), and even major river/reservoir utilities cannot regulate upstream agricultural phosphorus or industrial PFAS discharges. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Ohio Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Ohio Environmental Protection Agency (Ohio EPA) | pipes & plants | revolving loan (repaid) | $49.29M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($8.68 M DWSRF + $40.62 M CWSRF = $49.29 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Ohio Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Ohio Environmental Protection Agency (Ohio EPA) | pipes & plants | revolving loan (repaid) | $196.3M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($56.20 M DWSRF + $140.08 M CWSRF = $196.29 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Ohio Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Ohio Environmental Protection Agency (Ohio EPA) | pipes & plants | grant / settlement | $29.34M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($17.25 M DWSRF + $12.09 M CWSRF = $29.34 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Ohio Local Water Rates, OWDA Bonds & WSRLA Loans | Ohio Local Public Water Systems (1,122 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers and repayable WSRLA/OWDA loans shoulder most of Ohio's $36.6B 20-year backlog ($3,078/resident); federal BIL lead allocations ($184M in 2024; $201.7M in 2026) and H2Ohio grants cover targeted priorities but expire or remain small relative to full statewide replacement. |

## Structural seams (where problems fall through)

### 3.83 million Ohioans (38.7% of tested population) drink from systems with PFAS peaks above EPA's 4 ppt MCL

- **Bodies involved:** Ohio Environmental Protection Agency (Ohio EPA); Ohio Water Development Authority (OWDA); Ohio Local Public Water Systems (1,122 Community Systems)
- **Visible right now in:** Columbus, Cincinnati, Akron
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits; Public water systems meeting every federal health standard
- **What drops through the seam:** EPA UCMR 5 recorded entry-point PFAS peaks above 4 ppt at 59 of 347 tested Ohio utilities â€” including three of the state's five largest metros: Akron (7.3 ppt PFOA), Cincinnati (6.1 ppt PFOS), and Columbus (5.3 ppt PFOA). Only Lake Erie systems (Cleveland, Toledo) tested non-detect.
- **Concrete Ohio lever:** Accelerate WSRLA emerging-contaminant financing for regional GAC/ion-exchange media upgrades and impose industrial NPDES PFAS pretreatment limits on Scioto, Cuyahoga, and Ohio River dischargers.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across all public water systems.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### 406,565 buried lead/GRR service lines (34.2 per 1,000 residents â€” #3 in the U.S.) hide behind low 90th-pct lead tests

- **Bodies involved:** Ohio Environmental Protection Agency (Ohio EPA); Ohio Water Development Authority (OWDA); Public Utilities Commission of Ohio (PUCO); Ohio Local Public Water Systems (1,122 Community Systems)
- **Visible right now in:** Columbus, Cleveland, Cincinnati, Toledo, Akron
- **Hazards affected:** Lead
- **Scorecard measures:** Lead service lines still in the ground; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** Ohio carries the third-highest lead service line density in the United States (337,371 lead + 69,194 GRR lines). Effective orthophosphate keeps 90th-percentile tap lead at 0.0â€“2.67 ppb across all five big cities, masking massive curb-to-tap replacement liability ahead of EPA's 2037 LCRI deadline.
- **Concrete Ohio lever:** Pair federal BIL WSRLA principal forgiveness with dedicated H2Ohio private-side replacement grants and mandatory full curb-to-tap replacement whenever mains are opened.
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb lead cap and eliminated nearly all lead service lines across 10 consolidated regional utilities.
- [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx)

### 56 EPA Serious Violators (5.0% of Ohio CWS) and surface-water disinfection/algal risks strain a $36.6B backlog

- **Bodies involved:** Ohio Environmental Protection Agency (Ohio EPA); Ohio Water Development Authority (OWDA); Ohio Local Public Water Systems (1,122 Community Systems)
- **Visible right now in:** Akron, Toledo
- **Hazards affected:** Haloacetic Acids (HAA5), Total Trihalomethanes (TTHM), PFOA (PFAS), PFOS (PFAS)
- **Scorecard measures:** Public water systems meeting every federal health standard; Separate public water systems; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** Ohio has 56 EPA Serious Violators across 1,122 community systems, while organic-rich inland reservoirs and shallow Lake Erie intakes drive disinfection-byproduct exceedances (Akron's Jul 2025 HAA5 MCL violation) and recurring cyanotoxin treatment pressure in Toledo.
- **Concrete Ohio lever:** Expand H2Ohio watershed nutrient reductions upstream of Lake Erie and inland reservoirs while using OWDA/WSRLA regionalization incentives to consolidate chronically failing small systems into regional hubs.
- **Global benchmark contrast:** The Netherlands consolidated >200 utilities into 10 regional public companies achieving 99.83% statutory compliance without chlorine disinfection residuals.
- [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=OH&p_systyp=CWS&p_act=Y)

### 1.86 million Ohioans (15.6%) rely on private domestic wells outside federal SDWA protection

- **Bodies involved:** Ohio Environmental Protection Agency (Ohio EPA)
- **Visible right now in:** Columbus, Akron
- **Hazards affected:** Arsenic, Nitrate (as N), PFOA (PFAS), PFOS (PFAS)
- **Scorecard measures:** People drinking from private wells
- **What drops through the seam:** Nearly 1.9 million rural and exurban Ohio residents drink from private wells regulated at initial construction by county health districts under ODH rules, with zero ongoing testing mandate for naturally occurring arsenic, agricultural nitrate, or industrial PFAS.
- **Concrete Ohio lever:** Require certified water-quality testing at rural home sale and offer targeted state cost-share for point-of-use reverse osmosis or regional water-district hookups in contaminated townships.
- **Global benchmark contrast:** Singapore and the Netherlands connect >99.9% of residents to continuously audited public water networks.
- [source](https://doi.org/10.5066/F7TB15V5)

## Notes and sources

**Ohio Environmental Protection Agency (Ohio EPA)** (`ohio_epa`) — Ohio
  - Owns: Holds Safe Drinking Water Act primacy over 4,143 active public water systems (1,122 community systems), enforces lead-inventory and PFAS rules, ranks Water Supply Revolving Loan Account (WSRLA) projects, and delivers H2Ohio lead grants.
  - Limit: Cannot enforce SDWA limits on private domestic wells serving 1.86 million Ohioans and does not directly operate municipal treatment plants or set local municipal water rates. [source](https://epa.ohio.gov/divisions-and-offices/drinking-and-ground-waters)

**Ohio Water Development Authority (OWDA)** (`owda`) — Ohio
  - Owns: Issues revenue bonds and financially administers below-market infrastructure loans for Ohio EPA's Water Supply Revolving Loan Account (WSRLA) and Water Pollution Control Loan Fund (WPCLF).
  - Limit: Provides repayable capital financing rather than a permanent statewide grant pool sized to Ohio's $36.6B 20-year drinking-water and wastewater backlog. [source](https://www.owda.org/)

**Public Utilities Commission of Ohio (PUCO)** (`puco`) — Ohio
  - Owns: Regulates rates, service territories, and infrastructure-replacement riders for investor-owned water and wastewater utilities operating in Ohio.
  - Limit: Does not regulate rates or capital budgets of municipal water systems (Columbus, Cleveland, Cincinnati, Toledo, Akron) or county water districts, which answer to local councils. [source](https://puco.ohio.gov/utilities/water)

**Ohio Local Public Water Systems (1,122 Community Systems)** (`local_utilities`) — Ohio
  - Owns: Regional municipal giants (Columbus 1.31M, Cleveland 1.31M, Cincinnati 800k, Toledo 360k, Akron 280k) alongside hundreds of small village systems operate plants, manage distribution mains, and fund local lead-line and PFAS upgrades.
  - Limit: Small systems lack treatment engineering scale (56 EPA Serious Violators statewide), and even major river/reservoir utilities cannot regulate upstream agricultural phosphorus or industrial PFAS discharges. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=OH&p_systyp=CWS&p_act=Y)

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

**Ohio Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`ohio_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $49.29M/yr
  - Bottleneck: Annual federal EPA base capitalization ($8.68 M DWSRF + $40.62 M CWSRF = $49.29 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Ohio Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`ohio_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $196.3M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($56.20 M DWSRF + $140.08 M CWSRF = $196.29 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Ohio Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`ohio_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $29.34M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($17.25 M DWSRF + $12.09 M CWSRF = $29.34 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Ohio Local Water Rates, OWDA Bonds & WSRLA Loans** (`oh_local_rates_and_wsrla`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers and repayable WSRLA/OWDA loans shoulder most of Ohio's $36.6B 20-year backlog ($3,078/resident); federal BIL lead allocations ($184M in 2024; $201.7M in 2026) and H2Ohio grants cover targeted priorities but expire or remain small relative to full statewide replacement. [source](https://epa.ohio.gov/divisions-and-offices/environmental-financial-assistance/financial-assistance/wsrla)
