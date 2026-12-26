# Indiana water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Indiana's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**4 Indiana bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Indiana's EPA-surveyed infrastructure need ($21.9B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $21.9B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$1,095M/yr** ($21.9B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $23.98M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $121M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Indiana vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Indiana | Indiana Department of Environmental Management (IDEM — Office of Water Quality) | regulator | Holds Safe Drinking Water Act and Clean Water Act primacy across 767 active community water systems and ~3,000 non-community systems; oversees Lead Service Line Inventories, sanitary surveys, and NPDES permits. | Cannot enforce drinking-water MCLs on ~1.68 million private domestic well residents and has not adopted state PFAS MCLs ahead of EPA's 2029 deadline. |
| Indiana | Indiana Finance Authority (IFA — State Revolving Fund Loan Programs) | funder | Administers Indiana's DWSRF and CWSRF financing, BIL Lead Service Line Replacement 0% loans and principal forgiveness (conditioned on full public+private replacement), and the Lead Inventory Technical Assistance Program (LITAP) for small systems. | Relies primarily on repayable SRF debt and finite federal IIJA funds against Indiana's $21.9B 20-year pipe and plant backlog ($1,095M/yr). |
| Indiana | Indiana Utility Regulatory Commission (IURC) | regulator | Approves water rates, infrastructure surcharges, and customer-side lead service line replacement plans for regulated investor-owned and trust utilities (including Indiana American Water and Citizens Energy Group). | Does not regulate rates or capital budgets of opt-out municipal water boards. |
| Indiana | 767 Community Utilities (Citizens Water, Fort Wayne, INAW, & Local Boards) | operator | Operate surface-water and groundwater systems serving 5.3M residents — anchored by Citizens Water (Indianapolis, 880k), Fort Wayne (270k), Indiana American Water (NW/Gary 211k + Southern IN), Evansville (182k), and South Bend (115k). | Carry 262,135 buried lead/GRR service lines (#1 density in the Lower 48) plus 19 UCMR 5 PFAS-exceeding systems and 32 small utilities failing 3-year federal health rules. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loop—catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Indiana Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Indiana Department of Environmental Management (IDEM — Office of Water Quality) | pipes & plants | revolving loan (repaid) | $23.98M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($6.59 M DWSRF + $17.39 M CWSRF = $23.98 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Indiana Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Indiana Department of Environmental Management (IDEM — Office of Water Quality) | pipes & plants | revolving loan (repaid) | $102.7M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($42.70 M DWSRF + $59.97 M CWSRF = $102.67 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Indiana Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Indiana Department of Environmental Management (IDEM — Office of Water Quality) | pipes & plants | grant / settlement | $18.28M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($13.11 M DWSRF + $5.18 M CWSRF = $18.28 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Indiana Local Water Rates & IFA SRF Revolving Loans | 767 Community Utilities (Citizens Water, Fort Wayne, INAW, & Local Boards) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Indiana faces $21.9B in 20-year EPA pipe and plant need ($1,095M/yr, $3,141/resident) plus $2.6B–$3.9B for 262,135 buried lead/GRR lines; annual IFA SRF loan and state grant totals are left unfabricated until extracted from IFA annual financial reports. |

## Structural seams (where problems fall through)

### 262,135 buried lead/GRR lines (37.6 per 1k residents — #1 highest density in America)

- **Bodies involved:** Indiana Department of Environmental Management (IDEM — Office of Water Quality); Indiana Finance Authority (IFA — State Revolving Fund Loan Programs); Indiana Utility Regulatory Commission (IURC); 767 Community Utilities (Citizens Water, Fort Wayne, INAW, & Local Boards)
- **Visible right now in:** Indianapolis (Citizens Water), Northwest Indiana / Gary (INAW), Fort Wayne, South Bend
- **Hazards affected:** Lead
- **Scorecard measures:** Lead service lines still in the ground; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** EPA's Sept 2025 updated projections put Indiana #1 in the contiguous U.S. for per-capita lead service line density (37.6 per 1,000 residents). Corrosion control keeps recent 90th-pct tap lead at 2.6–4.7 ppb in major metros (down from 5.2–6.0 ppb in Indianapolis and NW Indiana), yet over a quarter-million lead pipes remain underground.
- **Concrete Indiana lever:** Scale IFA full-replacement 0% loans and IURC customer-side cost-recovery orders into mandatory neighborhood-by-neighborhood excavation blocks to clear all 262,135 lines by 2037.
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb legal limit with nearly zero remaining lead service lines.
- [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx)

### 19 Indiana utilities (457,978 residents) exceed EPA's 2029 PFAS limits, led by South Bend

- **Bodies involved:** Indiana Department of Environmental Management (IDEM — Office of Water Quality); Indiana Finance Authority (IFA — State Revolving Fund Loan Programs); 767 Community Utilities (Citizens Water, Fort Wayne, INAW, & Local Boards)
- **Visible right now in:** South Bend
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** EPA UCMR 5 July 2026 lab data show 19 of 230 tested Indiana utilities exceeding 2024 federal PFAS MCLs — led by South Bend Water Works hitting 25.6 ppt PFHxS (2.6x EPA's 10 ppt MCL) and 10.0 ppt PFOA (2.5x EPA's 4 ppt MCL) while Indiana has no state PFAS MCL.
- **Concrete Indiana lever:** Direct IFA BIL Emerging Contaminants grants into GAC/anion-exchange retrofits for South Bend and the other 18 PFAS-exceeding Indiana utilities well before April 2029.
- **Global benchmark contrast:** Denmark enforces a binding 2 ppt sum-of-4-PFAS legal limit nationwide.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### 1.68 million Hoosiers (24.1%) drink from unregulated private domestic wells

- **Bodies involved:** Indiana Department of Environmental Management (IDEM — Office of Water Quality)
- **Hazards affected:** Nitrate (as N), Arsenic, Manganese
- **Scorecard measures:** People drinking from private wells
- **What drops through the seam:** Nearly 1 in 4 Indiana residents rely on private domestic wells exempt from the federal Safe Drinking Water Act — across intensive agricultural corn/soybean watersheds with elevated nitrate and natural glacial-drift arsenic.
- **Concrete Indiana lever:** Fund county health-department nitrate/arsenic testing vouchers and watershed cover-crop source protection across rural Indiana.
- **Global benchmark contrast:** Denmark maps and protects 100% of groundwater aquifers and supplies nearly all rural residents via monitored waterworks.
- [source](https://doi.org/10.5066/F7TB15V5)

### 32 small Indiana CWS (21 EPA Serious Violators) fail 3-year federal health rules

- **Bodies involved:** Indiana Department of Environmental Management (IDEM — Office of Water Quality); Indiana Finance Authority (IFA — State Revolving Fund Loan Programs); 767 Community Utilities (Citizens Water, Fort Wayne, INAW, & Local Boards)
- **Visible right now in:** Evansville
- **Hazards affected:** Lead, Total Trihalomethanes (TTHM), Arsenic
- **Scorecard measures:** Public water systems meeting every federal health standard; Separate public water systems
- **What drops through the seam:** While Indiana's five largest metro utilities meet federal compliance, 32 small town and rural community systems (21 EPA Serious Violators) logged 3-year federal health violations across 767 fragmented utilities.
- **Concrete Indiana lever:** Expand IFA's LITAP technical-assistance model into regional circuit-rider operations and voluntary consolidation grants for small Serious Violator towns.
- **Global benchmark contrast:** The Netherlands consolidated >200 utilities into 10 regional public water companies achieving 99.83% compliance.
- [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=IN&p_systyp=CWS&p_act=Y)

## Notes and sources

**Indiana Department of Environmental Management (IDEM — Office of Water Quality)** (`in_idem`) — Indiana
  - Owns: Holds Safe Drinking Water Act and Clean Water Act primacy across 767 active community water systems and ~3,000 non-community systems; oversees Lead Service Line Inventories, sanitary surveys, and NPDES permits.
  - Limit: Cannot enforce drinking-water MCLs on ~1.68 million private domestic well residents and has not adopted state PFAS MCLs ahead of EPA's 2029 deadline. [source](https://www.in.gov/idem/cleanwater/)

**Indiana Finance Authority (IFA — State Revolving Fund Loan Programs)** (`in_ifa_srf`) — Indiana
  - Owns: Administers Indiana's DWSRF and CWSRF financing, BIL Lead Service Line Replacement 0% loans and principal forgiveness (conditioned on full public+private replacement), and the Lead Inventory Technical Assistance Program (LITAP) for small systems.
  - Limit: Relies primarily on repayable SRF debt and finite federal IIJA funds against Indiana's $21.9B 20-year pipe and plant backlog ($1,095M/yr). [source](https://www.in.gov/ifa/srf/)

**Indiana Utility Regulatory Commission (IURC)** (`in_iurc`) — Indiana
  - Owns: Approves water rates, infrastructure surcharges, and customer-side lead service line replacement plans for regulated investor-owned and trust utilities (including Indiana American Water and Citizens Energy Group).
  - Limit: Does not regulate rates or capital budgets of opt-out municipal water boards. [source](https://www.in.gov/iurc/)

**767 Community Utilities (Citizens Water, Fort Wayne, INAW, & Local Boards)** (`local_utilities`) — Indiana
  - Owns: Operate surface-water and groundwater systems serving 5.3M residents — anchored by Citizens Water (Indianapolis, 880k), Fort Wayne (270k), Indiana American Water (NW/Gary 211k + Southern IN), Evansville (182k), and South Bend (115k).
  - Limit: Carry 262,135 buried lead/GRR service lines (#1 density in the Lower 48) plus 19 UCMR 5 PFAS-exceeding systems and 32 small utilities failing 3-year federal health rules. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=IN&p_systyp=CWS&p_act=Y)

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

**Indiana Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`indiana_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $23.98M/yr
  - Bottleneck: Annual federal EPA base capitalization ($6.59 M DWSRF + $17.39 M CWSRF = $23.98 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Indiana Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`indiana_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $102.7M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($42.70 M DWSRF + $59.97 M CWSRF = $102.67 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Indiana Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`indiana_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $18.28M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($13.11 M DWSRF + $5.18 M CWSRF = $18.28 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Indiana Local Water Rates & IFA SRF Revolving Loans** (`local_utility_rates`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Indiana faces $21.9B in 20-year EPA pipe and plant need ($1,095M/yr, $3,141/resident) plus $2.6B–$3.9B for 262,135 buried lead/GRR lines; annual IFA SRF loan and state grant totals are left unfabricated until extracted from IFA annual financial reports. [source](https://www.in.gov/ifa/srf/)
