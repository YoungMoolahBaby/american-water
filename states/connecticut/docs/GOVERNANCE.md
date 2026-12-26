# Connecticut water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Connecticut's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**5 Connecticut bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Connecticut's EPA-surveyed infrastructure need ($14.7B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $14.7B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$735M/yr** ($14.7B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $12.68M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $65.64M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Connecticut vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Connecticut | Connecticut Department of Public Health — Drinking Water Section (DPH) | regulator | Holds Safe Drinking Water Act primacy for 476 active community water systems and ~1,890 non-community systems; publishes health-based Drinking Water Action Levels (10 PFAS, manganese 300 ppb) and manages Drinking Water State Revolving Fund (DWSRF) project priority lists (~$1.1B across ~190 projects). | Action Levels are health advisories rather than enforceable state MCLs, and DPH cannot mandate routine testing of Connecticut's ~861,472 private bedrock well residents outside new-well/real-estate rules. |
| Connecticut | CT Department of Energy and Environmental Protection (DEEP) | regulator | Administers the Clean Water Act, Clean Water Fund (CWSRF), watershed/reservoir protection, and Release-Based Cleanup Regulations requiring reporting when human-made PFAS contaminates groundwater or private wells. | Does not regulate finished tap water at customer meters (DPH jurisdiction) or set private utility rates. |
| Connecticut | Connecticut Public Utilities Regulatory Authority (PURA) | regulator | Regulates rates, service reliability, and water-company acquisitions/consolidations for investor-owned water utilities (including Aquarion Water Company and Connecticut Water Company). | Does not regulate rates or capital budgets of regional public authorities (Hartford MDC, New Haven RWA) or municipal water departments. |
| Connecticut | Office of the State Treasurer (OTT) & CT Water Planning Council | funder | Issues Clean Water Fund and Drinking Water Fund revenue bonds under MOUs with DEEP and DPH, and coordinates Connecticut's State Water Plan across agencies. | Relies on legislative bond authorizations; combined DWSRF/CWSRF annual capacity does not cover Connecticut's $14.7B 20-year pipe and plant need ($735M/yr) without steep local rate increases. |
| Connecticut | 476 Community Utilities (Regional Authorities, Investor-Owned Utilities, & Micro-Systems) | operator | Four major utilities (New Haven RWA, Hartford MDC, Aquarion, and CT Water) serve well over a million residents with 0 ppb 90th-pct lead, while hundreds of tiny condo, rural, school, and town groundwater systems serve small pockets. | 35 of 63 UCMR 5 tested utilities (1.70M residents) face major PFAS treatment upgrades before 2029, while 125 tiny community systems (26.3% of all CT CWS) tripped 3-year federal health/treatment-technique violations. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loop—catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Connecticut Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Connecticut Department of Public Health — Drinking Water Section (DPH) | pipes & plants | revolving loan (repaid) | $12.68M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($3.84 M DWSRF + $8.84 M CWSRF = $12.68 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Connecticut Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Connecticut Department of Public Health — Drinking Water Section (DPH) | pipes & plants | revolving loan (repaid) | $55.37M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $30.48 M CWSRF = $55.37 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Connecticut Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Connecticut Department of Public Health — Drinking Water Section (DPH) | pipes & plants | grant / settlement | $10.27M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $2.63 M CWSRF = $10.27 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Connecticut Local Utility Water Rates & Revenue Bonds | 476 Community Utilities (Regional Authorities, Investor-Owned Utilities, & Micro-Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers and DWSRF/Clean Water Fund repayable bonds carry Connecticut's $14.7B 20-year EPA capital need ($735M/yr, $3,985/resident); DPH's SFY 2026 DWSRF comprehensive list tracks ~190 projects totaling ~$1.1B (exact recurring state grant and annual SRF loan capacities are left unfabricated until extracted from OTT annual financial statements). |

## Structural seams (where problems fall through)

### 65.7% of tested CT residents (1.70M people, #3 in U.S.) exceed EPA's 2029 PFAS limits

- **Bodies involved:** Connecticut Department of Public Health — Drinking Water Section (DPH); CT Department of Energy and Environmental Protection (DEEP); Connecticut Public Utilities Regulatory Authority (PURA); 476 Community Utilities (Regional Authorities, Investor-Owned Utilities, & Micro-Systems)
- **Visible right now in:** New Haven (Regional Water Authority), Bridgeport / E. Fairfield (Aquarion), Stamford (Aquarion), Northern CT (CT Water Co.)
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** EPA UCMR 5 July 2026 primary lab data show 35 of 63 tested Connecticut utilities (1,703,168 residents — 65.7% of tested population) exceeding EPA's 2029 4.0 ppt PFOA/PFOS MCLs, including Aquarion Bridgeport (7.7 ppt PFOA / 6.3 PFOS), New Haven RWA (5.7 PFOA / 5.7 PFOS, peak 10.7 ppt), CT Water Northern Reg (5.3 PFOA / 4.8 PFOS), and Stamford (4.2 PFOA). CT DPH's 10–16 ppt Action Levels are non-binding.
- **Concrete Connecticut lever:** Accelerate DWSRF emerging-contaminant principal forgiveness and PURA-audited regional GAC/ion-exchange buildouts ahead of April 2029 while enforcing CT DEEP PFAS source-cleanup orders.
- **Global benchmark contrast:** Denmark enforces a binding 2 ppt sum-of-4-PFAS legal limit nationwide, while Hartford MDC's protected watershed reservoirs already deliver non-detect PFAS.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### 125 tiny community utilities (26.3% — #1 rate in U.S.) tripped 3-year federal health/TT rules

- **Bodies involved:** Connecticut Department of Public Health — Drinking Water Section (DPH); Connecticut Public Utilities Regulatory Authority (PURA); 476 Community Utilities (Regional Authorities, Investor-Owned Utilities, & Micro-Systems)
- **Visible right now in:** Hartford (MDC)
- **Hazards affected:** Lead, Arsenic, Manganese
- **Scorecard measures:** Public water systems meeting every federal health standard; Separate public water systems
- **What drops through the seam:** Connecticut's 4 largest utilities serve 1.28M people with zero 3-year health violations and 0 ppb 90th-pct lead, yet 125 of 476 active CWS (26.3% — highest percentage in the Lower 48, serving 25,171 people, with 20 EPA Serious Violators) tripped health/treatment-technique violations (heavily driven by small condo, campus, and rural systems failing EPA's Oct 2024 LCRR service-line inventory & TT rules).
- **Concrete Connecticut lever:** Use CT DPH and PURA takeover/interconnection statutes to consolidate chronically non-compliant micro-systems onto adjacent regional authorities (RWA, MDC, Aquarion, CT Water).
- **Global benchmark contrast:** The Netherlands consolidated >200 local utilities into 10 regional public water companies, eliminating micro-system administrative and technical failures.
- [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=CT&p_systyp=CWS&p_act=Y)

### 861,472 Connecticut residents (23.4%) drink from unregulated private bedrock wells

- **Bodies involved:** Connecticut Department of Public Health — Drinking Water Section (DPH); CT Department of Energy and Environmental Protection (DEEP)
- **Hazards affected:** Arsenic, Manganese, Combined Radium (226 + 228), PFOA (PFAS)
- **Scorecard measures:** People drinking from private wells
- **What drops through the seam:** Nearly 1 in 4 Connecticut residents rely on private domestic wells drilled into crystalline bedrock outside the Safe Drinking Water Act — exposed to natural uranium, arsenic, radon, manganese, and local PFAS plumes with testing left largely to homeowners.
- **Concrete Connecticut lever:** Expand mandatory private-well arsenic, uranium, manganese, and PFAS testing at real-estate transfer paired with DPH/DEEP remediation grants for low-income households.
- **Global benchmark contrast:** Denmark maps 100% of groundwater zones and connects nearly all rural households to monitored waterworks.
- [source](https://doi.org/10.5066/F7TB15V5)

### $14.7B 20-year capital need ($3,985/person) vs. $1.1B DWSRF project queue

- **Bodies involved:** Connecticut Department of Public Health — Drinking Water Section (DPH); Office of the State Treasurer (OTT) & CT Water Planning Council; 476 Community Utilities (Regional Authorities, Investor-Owned Utilities, & Micro-Systems)
- **Visible right now in:** Hartford (MDC), New Haven (Regional Water Authority)
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), Lead
- **Scorecard measures:** Drinking water and wastewater work needed over 20 years; Lead service lines still in the ground
- **What drops through the seam:** Connecticut faces $735M/yr in 20-year pipe and plant need ($3,985/resident) plus 11,307 remaining lead/GRR lines and statewide PFAS retrofits — while DPH's DWSRF comprehensive priority list already holds ~190 projects totaling ~$1.1B competing for limited state bond authorizations.
- **Concrete Connecticut lever:** Pair expanded Clean Water Fund / DWSRF bond authorizations with multi-year principal forgiveness targeted at small towns and PFAS-affected regional authorities.
- **Global benchmark contrast:** Singapore and the Netherlands align multi-decade capital plans under unified regional balance sheets rather than fragmented project queues.
- [source](https://portal.ct.gov/ott)

## Notes and sources

**Connecticut Department of Public Health — Drinking Water Section (DPH)** (`ct_dph`) — Connecticut
  - Owns: Holds Safe Drinking Water Act primacy for 476 active community water systems and ~1,890 non-community systems; publishes health-based Drinking Water Action Levels (10 PFAS, manganese 300 ppb) and manages Drinking Water State Revolving Fund (DWSRF) project priority lists (~$1.1B across ~190 projects).
  - Limit: Action Levels are health advisories rather than enforceable state MCLs, and DPH cannot mandate routine testing of Connecticut's ~861,472 private bedrock well residents outside new-well/real-estate rules. [source](https://portal.ct.gov/dph)

**CT Department of Energy and Environmental Protection (DEEP)** (`ct_deep`) — Connecticut
  - Owns: Administers the Clean Water Act, Clean Water Fund (CWSRF), watershed/reservoir protection, and Release-Based Cleanup Regulations requiring reporting when human-made PFAS contaminates groundwater or private wells.
  - Limit: Does not regulate finished tap water at customer meters (DPH jurisdiction) or set private utility rates. [source](https://portal.ct.gov/deep)

**Connecticut Public Utilities Regulatory Authority (PURA)** (`ct_pura`) — Connecticut
  - Owns: Regulates rates, service reliability, and water-company acquisitions/consolidations for investor-owned water utilities (including Aquarion Water Company and Connecticut Water Company).
  - Limit: Does not regulate rates or capital budgets of regional public authorities (Hartford MDC, New Haven RWA) or municipal water departments. [source](https://portal.ct.gov/pura)

**Office of the State Treasurer (OTT) & CT Water Planning Council** (`ct_ott_wpc`) — Connecticut
  - Owns: Issues Clean Water Fund and Drinking Water Fund revenue bonds under MOUs with DEEP and DPH, and coordinates Connecticut's State Water Plan across agencies.
  - Limit: Relies on legislative bond authorizations; combined DWSRF/CWSRF annual capacity does not cover Connecticut's $14.7B 20-year pipe and plant need ($735M/yr) without steep local rate increases. [source](https://portal.ct.gov/ott)

**476 Community Utilities (Regional Authorities, Investor-Owned Utilities, & Micro-Systems)** (`local_utilities`) — Connecticut
  - Owns: Four major utilities (New Haven RWA, Hartford MDC, Aquarion, and CT Water) serve well over a million residents with 0 ppb 90th-pct lead, while hundreds of tiny condo, rural, school, and town groundwater systems serve small pockets.
  - Limit: 35 of 63 UCMR 5 tested utilities (1.70M residents) face major PFAS treatment upgrades before 2029, while 125 tiny community systems (26.3% of all CT CWS) tripped 3-year federal health/treatment-technique violations. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=CT&p_systyp=CWS&p_act=Y)

**Israel Water Authority** (`israel_water_authority`) — Israel
  - Owns: Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations.
  - Limit: Relies on coastal Mediterranean desalination access that landlocked states do not share. [source](https://documents1.worldbank.org/curated/en/657531504204943236/pdf/Water-management-in-Israel-key-innovations-and-lessons-learned-for-water-scarce-countries.pdf)

**Mekorot (Israel National Water Company)** (`israel_mekorot`) — Israel
  - Owns: National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations.
  - Limit: Operates bulk supply rather than local household service lines. [source](https://library.mevaker.gov.il/sites/DigitalLibrary/Documents/2024/2024.01-74A/EN/2024-74A-305-Water-Taagid-Taktzir-EN.pdf)

**PUB, Singapore's National Water Agency** (`singapore_pub`) — Singapore
  - Owns: Single national statutory board running the entire water loop—catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs.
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

**Connecticut Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`connecticut_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $12.68M/yr
  - Bottleneck: Annual federal EPA base capitalization ($3.84 M DWSRF + $8.84 M CWSRF = $12.68 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Connecticut Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`connecticut_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $55.37M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $30.48 M CWSRF = $55.37 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Connecticut Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`connecticut_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $10.27M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $2.63 M CWSRF = $10.27 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Connecticut Local Utility Water Rates & Revenue Bonds** (`local_utility_rates`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers and DWSRF/Clean Water Fund repayable bonds carry Connecticut's $14.7B 20-year EPA capital need ($735M/yr, $3,985/resident); DPH's SFY 2026 DWSRF comprehensive list tracks ~190 projects totaling ~$1.1B (exact recurring state grant and annual SRF loan capacities are left unfabricated until extracted from OTT annual financial statements). [source](https://portal.ct.gov/ott)
