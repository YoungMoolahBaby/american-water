# Rhode Island water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Rhode Island's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**5 Rhode Island bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 3 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Rhode Island's EPA-surveyed infrastructure need ($4.3B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $4.3B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$215M/yr** ($4.3B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $8.69M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $50.68M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Rhode Island vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Rhode Island | Rhode Island Department of Health (RIDOH — Center for Drinking Water Quality) | regulator | Holds Safe Drinking Water Act primacy for 88 active community systems; enforces Rhode Island's 20 ppt PFAS6 MCL, oversees the Lead Poisoning Prevention Act / 2033 lead service line inventory and replacement program, and prioritizes DWSRF projects. | Cannot enforce public drinking-water MCLs on ~112,853 private domestic well residents and does not directly fund capital construction. |
| Rhode Island | Rhode Island Department of Environmental Management (RIDEM) | regulator | Enforces Clean Water Act permits, ambient groundwater/surface-water PFAS standards, industrial site remediation, and Clean Water State Revolving Fund (CWSRF) prioritization. | Does not regulate finished tap water at customer meters (RIDOH jurisdiction). |
| Rhode Island | Rhode Island Infrastructure Bank (RIIB) | funder | Central state financing hub administering DWSRF, CWSRF, and federal BIL/IIJA grants and 0% loans for accelerated lead service line replacement and PFAS filtration. | Federal BIL funds are finite; permanent recurring annual state grants remain small relative to Rhode Island's $4.3B 20-year pipe and plant need ($215M/yr, $3,858/resident). |
| Rhode Island | RI Public Utilities Commission (PUC) & Water Resources Board (WRB) | regulator | PUC reviews water rates for major municipal suppliers (including Providence Water and Kent County Water Authority), while WRB coordinates statewide water allocation and inter-utility supply planning. | Does not directly operate treatment plants or consolidate small failing rural systems. |
| Rhode Island | 88 Community Utilities (Providence Water, Kent County, Pawtucket, & Local Boards) | operator | Providence Water supplies ~333k residents (~30% of RI directly plus wholesale customers) from the protected Scituate Reservoir, alongside regional authorities (Kent County, Bristol County) and municipal divisions (Pawtucket, Woonsocket, Newport). | Carry 38,954 projected lead/GRR lines (35.0 per 1,000 residents — #2 worst density in the Lower 48) plus 11 PFAS-exceeding utilities needing treatment upgrades ahead of 2029. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loop—catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Rhode Island Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Rhode Island Department of Health (RIDOH — Center for Drinking Water Quality) | pipes & plants | revolving loan (repaid) | $8.69M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($3.84 M DWSRF + $4.84 M CWSRF = $8.69 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Rhode Island Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Rhode Island Department of Health (RIDOH — Center for Drinking Water Quality) | pipes & plants | revolving loan (repaid) | $41.6M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $16.71 M CWSRF = $41.60 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Rhode Island Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Rhode Island Department of Health (RIDOH — Center for Drinking Water Quality) | pipes & plants | grant / settlement | $9.08M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $1.44 M CWSRF = $9.08 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Rhode Island Local Water Rates & RIIB Revolving Loans | 88 Community Utilities (Providence Water, Kent County, Pawtucket, & Local Boards) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Rhode Island faces $4.3B in 20-year EPA pipe and plant need ($215M/yr, $3,858/resident) plus 38,954 buried lead lines; exact annual RIIB DWSRF/CWSRF and state grant totals are left unfabricated until extracted from RIIB annual financial reports. |

## Structural seams (where problems fall through)

### 38,954 buried lead/GRR lines (35.0 per 1k residents — #2 worst density in the U.S.)

- **Bodies involved:** Rhode Island Department of Health (RIDOH — Center for Drinking Water Quality); Rhode Island Infrastructure Bank (RIIB); RI Public Utilities Commission (PUC) & Water Resources Board (WRB); 88 Community Utilities (Providence Water, Kent County, Pawtucket, & Local Boards)
- **Visible right now in:** Providence (Providence Water), Kent County (Warwick / Coventry), Newport
- **Hazards affected:** Lead
- **Scorecard measures:** Lead service lines still in the ground; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** Rhode Island's dense 19th-century housing stock leaves 35.0 lead/GRR lines per 1,000 residents (#2 nationwide behind Indiana). Providence Water cut 2025 90th-pct lead to 2.0 ppb (down from 10–22 ppb historically) via corrosion control and free replacements, but Kent County (7.6 ppb) still exceeds the Dutch 5 ppb bar and tens of thousands of private-side lead pipes remain.
- **Concrete Rhode Island lever:** Pair RIIB 0% BIL LSLR principal forgiveness with mandatory full public+private block-by-block excavation ordinances across Providence, Kent County, Woonsocket, and Newport to hit Rhode Island's 2033 target.
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb legal limit with nearly zero remaining lead service lines.
- [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx)

### 11 of 29 tested RI utilities (26.0% of residents) exceed EPA's 2029 4 ppt PFAS limits

- **Bodies involved:** Rhode Island Department of Health (RIDOH — Center for Drinking Water Quality); Rhode Island Department of Environmental Management (RIDEM); Rhode Island Infrastructure Bank (RIIB); 88 Community Utilities (Providence Water, Kent County, Pawtucket, & Local Boards)
- **Visible right now in:** Kent County (Warwick / Coventry), Woonsocket
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** Rhode Island's 20 ppt PFAS6 sum MCL leaves utilities between 4 and 20 ppt legally compliant today but non-compliant under EPA's 2029 4 ppt PFOA/PFOS rules — hitting 267,093 residents across 11 systems including Kent County (6.3 ppt PFOA, peak 7.5), Woonsocket (5.8 ppt), Westerly, Quonset, and URI.
- **Concrete Rhode Island lever:** Tighten RIDOH's PFAS6 state rule to align with EPA's 4 ppt bar and channel RIIB emerging-contaminant grants into regional GAC plants or interconnections to PFAS-free Scituate Reservoir supply.
- **Global benchmark contrast:** Denmark enforces a binding 2 ppt sum-of-4-PFAS legal limit nationwide; Providence's protected Scituate Reservoir already delivers non-detect PFAS.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### Small non-municipal CWS violations and 112,853 unregulated private-well residents (10.1%)

- **Bodies involved:** Rhode Island Department of Health (RIDOH — Center for Drinking Water Quality); Rhode Island Department of Environmental Management (RIDEM); 88 Community Utilities (Providence Water, Kent County, Pawtucket, & Local Boards)
- **Visible right now in:** Pawtucket
- **Hazards affected:** Arsenic, Manganese, PFOA (PFAS)
- **Scorecard measures:** Public water systems meeting every federal health standard; People drinking from private wells
- **What drops through the seam:** All 8 major Rhode Island utilities met federal health rules over 3 years, while 5 tiny non-municipal systems (4 EPA Serious Violators) drive the state's 5.7% CWS violation rate — and 112,853 rural western RI residents rely on unregulated private wells vulnerable to bedrock arsenic, radon, and PFAS.
- **Concrete Rhode Island lever:** Require RIDOH/WRB consolidation of chronically failing micro-systems and fund free PFAS/arsenic private-well testing across rural western Rhode Island.
- **Global benchmark contrast:** The Netherlands consolidated >200 utilities into 10 regional companies with nearly 100% piped coverage.
- [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=RI&p_systyp=CWS&p_act=Y)

## Notes and sources

**Rhode Island Department of Health (RIDOH — Center for Drinking Water Quality)** (`ri_doh`) — Rhode Island
  - Owns: Holds Safe Drinking Water Act primacy for 88 active community systems; enforces Rhode Island's 20 ppt PFAS6 MCL, oversees the Lead Poisoning Prevention Act / 2033 lead service line inventory and replacement program, and prioritizes DWSRF projects.
  - Limit: Cannot enforce public drinking-water MCLs on ~112,853 private domestic well residents and does not directly fund capital construction. [source](https://health.ri.gov/water/)

**Rhode Island Department of Environmental Management (RIDEM)** (`ri_dem`) — Rhode Island
  - Owns: Enforces Clean Water Act permits, ambient groundwater/surface-water PFAS standards, industrial site remediation, and Clean Water State Revolving Fund (CWSRF) prioritization.
  - Limit: Does not regulate finished tap water at customer meters (RIDOH jurisdiction). [source](https://dem.ri.gov/)

**Rhode Island Infrastructure Bank (RIIB)** (`ri_ib`) — Rhode Island
  - Owns: Central state financing hub administering DWSRF, CWSRF, and federal BIL/IIJA grants and 0% loans for accelerated lead service line replacement and PFAS filtration.
  - Limit: Federal BIL funds are finite; permanent recurring annual state grants remain small relative to Rhode Island's $4.3B 20-year pipe and plant need ($215M/yr, $3,858/resident). [source](https://www.riib.org/)

**RI Public Utilities Commission (PUC) & Water Resources Board (WRB)** (`ri_puc_wrb`) — Rhode Island
  - Owns: PUC reviews water rates for major municipal suppliers (including Providence Water and Kent County Water Authority), while WRB coordinates statewide water allocation and inter-utility supply planning.
  - Limit: Does not directly operate treatment plants or consolidate small failing rural systems. [source](https://ripuc.ri.gov/)

**88 Community Utilities (Providence Water, Kent County, Pawtucket, & Local Boards)** (`local_utilities`) — Rhode Island
  - Owns: Providence Water supplies ~333k residents (~30% of RI directly plus wholesale customers) from the protected Scituate Reservoir, alongside regional authorities (Kent County, Bristol County) and municipal divisions (Pawtucket, Woonsocket, Newport).
  - Limit: Carry 38,954 projected lead/GRR lines (35.0 per 1,000 residents — #2 worst density in the Lower 48) plus 11 PFAS-exceeding utilities needing treatment upgrades ahead of 2029. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=RI&p_systyp=CWS&p_act=Y)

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

**Rhode Island Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`rhode_island_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $8.69M/yr
  - Bottleneck: Annual federal EPA base capitalization ($3.84 M DWSRF + $4.84 M CWSRF = $8.69 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Rhode Island Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`rhode_island_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $41.6M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $16.71 M CWSRF = $41.60 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Rhode Island Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`rhode_island_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $9.08M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $1.44 M CWSRF = $9.08 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Rhode Island Local Water Rates & RIIB Revolving Loans** (`local_utility_rates`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Rhode Island faces $4.3B in 20-year EPA pipe and plant need ($215M/yr, $3,858/resident) plus 38,954 buried lead lines; exact annual RIIB DWSRF/CWSRF and state grant totals are left unfabricated until extracted from RIIB annual financial reports. [source](https://www.riib.org/)
