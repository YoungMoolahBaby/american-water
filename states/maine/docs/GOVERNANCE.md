# Maine water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Maine's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**5 Maine bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Maine's EPA-surveyed infrastructure need ($6B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $6B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$300M/yr** ($6B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $9.43M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $53.45M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Maine vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Maine | Maine CDC Drinking Water Program (DHSS) | regulator | Holds SDWA primacy over 1,757 active public water systems (360 community systems), enforces Maine's interim 20 ppt Maine-6 PFAS bridge and Chapter 231 EPA PFAS rules, and ranks DWSRF drinking-water projects. | Cannot enforce SDWA testing or treatment limits on the 660,497 Mainers (46.7% of the state) who drink from private domestic wells. |
| Maine | Maine Department of Environmental Protection (Maine DEP) | regulator | Investigates >1,000 historical municipal sludge/biosolids land-application sites for PFAS under P.L. 2021 c. 478, provides bottled water and home filtration for impacted rural wells, and runs Clean Water SRF wastewater financing. | Does not hold public drinking-water primacy (Maine CDC DWP does) and cannot retroactively erase decades of rural biosolids PFAS without multi-decade filtration and land buyouts. |
| Maine | Maine Public Utilities Commission (MPUC) | regulator | Regulates rates, financing, and service rules for both investor-owned water utilities (Maine Water Co.) and quasi-municipal consumer-owned water districts across Maine. | Does not set drinking-water health standards and cannot subsidize low-income rural ratepayers without state appropriations. |
| Maine | Maine Municipal Bond Bank (SRF Financing) | funder | Issues and manages Drinking Water SRF and Clean Water SRF low-interest loans and BIL principal-forgiveness packages alongside Maine CDC and Maine DEP. | Provides primarily repayable debt against Maine's $6.0B ($4,241/person) 20-year water and wastewater capital backlog. |
| Maine | Maine Water Districts & Utilities (360 Community Systems) | operator | Quasi-municipal water districts (Portland Water District 135k, Bangor 27k, Kennebec WD 22k, Sanford 14k), Maine Water Co. (Biddeford/Saco 43k), and ~350 small town systems manage protected lakes, wells, and aging New England pipes. | Small rural water districts lack capital scale to absorb $4,241/person water-and-sewer needs or build PFAS filtration plants without deep SRF principal forgiveness. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Maine Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Maine CDC Drinking Water Program (DHSS) | pipes & plants | revolving loan (repaid) | $9.43M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($3.84 M DWSRF + $5.58 M CWSRF = $9.43 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Maine Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Maine CDC Drinking Water Program (DHSS) | pipes & plants | revolving loan (repaid) | $44.15M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $19.26 M CWSRF = $44.15 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Maine Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Maine CDC Drinking Water Program (DHSS) | pipes & plants | grant / settlement | $9.3M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $1.66 M CWSRF = $9.30 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Maine Utility Rates, CDC/MMBB DWSRF & DEP CWSRF Loans | Maine Water Districts & Utilities (360 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Maine ratepayers and repayable MMBB SRF loans carry most of the state's $6.0B 20-year water and wastewater backlog ($4,241/resident â€” $1.96B drinking water + $4.00B clean water), while rural private-well PFAS/arsenic remediation relies on dedicated DEP appropriations. |

## Structural seams (where problems fall through)

### 660,497 Mainers (46.7% â€” #1 in U.S.) rely on unregulated private wells amid bedrock arsenic & sludge PFAS

- **Bodies involved:** Maine CDC Drinking Water Program (DHSS); Maine Department of Environmental Protection (Maine DEP)
- **Visible right now in:** Waterville (Kennebec Water District), Sanford
- **Hazards affected:** Arsenic, PFOA (PFAS), PFOS (PFAS)
- **Scorecard measures:** People drinking from private wells; People served by water systems that tested above the federal PFAS limits
- **What drops through the seam:** Nearly half of Maine's population sits outside SDWA rules while fractured-granite aquifers deliver widespread natural arsenic and >1,000 historical municipal biosolids/sludge land-application sites leach PFAS into rural domestic wells.
- **Concrete Maine lever:** Mandate certified arsenic, radon, uranium, and PFAS testing at every rural home sale and expand permanent state POU-RO and GAC maintenance grants for private-well households.
- **Global benchmark contrast:** Singapore and the Netherlands connect >99.9% of households to continuously audited public water networks.
- [source](https://www.maine.gov/dep/spills/topics/pfas/)

### Public groundwater & lake districts (Sanford 7.1/6.8 ppt; Kennebec 6.4 ppt) face the 20 ppt to 4 ppt PFAS cliff

- **Bodies involved:** Maine CDC Drinking Water Program (DHSS); Maine Department of Environmental Protection (Maine DEP); Maine Public Utilities Commission (MPUC); Maine Water Districts & Utilities (360 Community Systems)
- **Visible right now in:** Sanford, Waterville (Kennebec Water District)
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits; Public water systems meeting every federal health standard
- **What drops through the seam:** EPA UCMR 5 identified 5 of 41 tested Maine utilities (55,766 residents, 10.5% tested) above EPA's 4 ppt limitsâ€”including Sanford (7.1 ppt PFOS / 6.8 ppt PFOA) and Kennebec WD (6.4 ppt PFOA)â€”which pass Maine's interim 20 ppt Maine-6 bridge but breach federal 4 ppt rules.
- **Concrete Maine lever:** Pair Chapter 231 enforcement with BIL Emerging Contaminants principal forgiveness so small water districts can build GAC/IX plants without severe MPUC rate shocks.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across public drinking-water systems.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### Bangor hit 7.45 ppb tap lead (above Dutch 5 ppb cap) as soft New England water corrodes aging plumbing

- **Bodies involved:** Maine CDC Drinking Water Program (DHSS); Maine Water Districts & Utilities (360 Community Systems)
- **Visible right now in:** Bangor, Sanford, Portland, ME
- **Hazards affected:** Lead
- **Scorecard measures:** Lead service lines still in the ground
- **What drops through the seam:** Although Maine projects only 2,017 buried lead/GRR service lines, soft low-alkalinity lake/groundwater sources pushed Bangor to 7.45 ppb lead in 2025 (up from 3.66 ppb in 2022) and Sanford to 4.0 ppb (2026).
- **Concrete Maine lever:** Optimize corrosion-control treatment across soft-water districts and target BIL LSLR funds to full removal of remaining lead/GRR lines and school/daycare lead fixtures.
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb lead cap across public water utilities.
- [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/ME0090110/JSON)

### $6.0B ($4,241/person) water & wastewater backlog weighs on 360 small community water systems

- **Bodies involved:** Maine CDC Drinking Water Program (DHSS); Maine Department of Environmental Protection (Maine DEP); Maine Municipal Bond Bank (SRF Financing); Maine Public Utilities Commission (MPUC); Maine Water Districts & Utilities (360 Community Systems)
- **Visible right now in:** Portland, ME, Biddeford & Saco (Maine Water Co.), Bangor
- **Hazards affected:** Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5)
- **Scorecard measures:** Drinking water and wastewater work needed over 20 years; Separate public water systems; Water used at home, per person per day
- **What drops through the seam:** Maine's $4.00B clean-water CSO/wastewater need plus $1.96B drinking-water need ($4,241/resident) falls on a sparse rural rate base across 360 community systems (with 7 EPA Serious Violators), even though household water use is already low at 201 L/day.
- **Concrete Maine lever:** Use MPUC and MMBB regionalization incentives to share engineering, lab, and treatment capacity across neighboring water and sewer districts.
- **Global benchmark contrast:** The Netherlands consolidated >200 utilities into 10 regional public companies achieving 99.83% compliance.
- [source](https://www.epa.gov/system/files/other-files/2023-09/7th%20DWINSA%20Total%20Need.xlsx)

## Notes and sources

**Maine CDC Drinking Water Program (DHSS)** (`me_cdc_dwp`) — Maine
  - Owns: Holds SDWA primacy over 1,757 active public water systems (360 community systems), enforces Maine's interim 20 ppt Maine-6 PFAS bridge and Chapter 231 EPA PFAS rules, and ranks DWSRF drinking-water projects.
  - Limit: Cannot enforce SDWA testing or treatment limits on the 660,497 Mainers (46.7% of the state) who drink from private domestic wells. [source](https://www.maine.gov/dhhs/mecdc/environmental-health/dwp/)

**Maine Department of Environmental Protection (Maine DEP)** (`me_dep`) — Maine
  - Owns: Investigates >1,000 historical municipal sludge/biosolids land-application sites for PFAS under P.L. 2021 c. 478, provides bottled water and home filtration for impacted rural wells, and runs Clean Water SRF wastewater financing.
  - Limit: Does not hold public drinking-water primacy (Maine CDC DWP does) and cannot retroactively erase decades of rural biosolids PFAS without multi-decade filtration and land buyouts. [source](https://www.maine.gov/dep/spills/topics/pfas/)

**Maine Public Utilities Commission (MPUC)** (`me_puc`) — Maine
  - Owns: Regulates rates, financing, and service rules for both investor-owned water utilities (Maine Water Co.) and quasi-municipal consumer-owned water districts across Maine.
  - Limit: Does not set drinking-water health standards and cannot subsidize low-income rural ratepayers without state appropriations. [source](https://www.maine.gov/mpuc/regulated-utilities/water)

**Maine Municipal Bond Bank (SRF Financing)** (`me_mmbb`) — Maine
  - Owns: Issues and manages Drinking Water SRF and Clean Water SRF low-interest loans and BIL principal-forgiveness packages alongside Maine CDC and Maine DEP.
  - Limit: Provides primarily repayable debt against Maine's $6.0B ($4,241/person) 20-year water and wastewater capital backlog. [source](https://www.mmbb.com/)

**Maine Water Districts & Utilities (360 Community Systems)** (`local_utilities`) — Maine
  - Owns: Quasi-municipal water districts (Portland Water District 135k, Bangor 27k, Kennebec WD 22k, Sanford 14k), Maine Water Co. (Biddeford/Saco 43k), and ~350 small town systems manage protected lakes, wells, and aging New England pipes.
  - Limit: Small rural water districts lack capital scale to absorb $4,241/person water-and-sewer needs or build PFAS filtration plants without deep SRF principal forgiveness. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=ME&p_systyp=CWS&p_act=Y)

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

**Maine Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`maine_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $9.43M/yr
  - Bottleneck: Annual federal EPA base capitalization ($3.84 M DWSRF + $5.58 M CWSRF = $9.43 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Maine Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`maine_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $44.15M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $19.26 M CWSRF = $44.15 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Maine Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`maine_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $9.3M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $1.66 M CWSRF = $9.30 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Maine Utility Rates, CDC/MMBB DWSRF & DEP CWSRF Loans** (`me_local_rates_and_srf`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Maine ratepayers and repayable MMBB SRF loans carry most of the state's $6.0B 20-year water and wastewater backlog ($4,241/resident â€” $1.96B drinking water + $4.00B clean water), while rural private-well PFAS/arsenic remediation relies on dedicated DEP appropriations. [source](https://www.maine.gov/dhhs/mecdc/environmental-health/dwp/pws/dwsrf.shtml)
