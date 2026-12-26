# Alaska water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Alaska's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**4 Alaska bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 3 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Alaska's EPA-surveyed infrastructure need ($2.1B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $2.1B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$105M/yr** ($2.1B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $8.16M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $48.71M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Alaska vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Alaska | Alaska Department of Environmental Conservation (DEC) â€” Drinking Water & Village Safe Water | regulator | Holds SDWA primacy over 1,288 active public water systems (408 community systems in ECHO), manages Alaska's DWSRF/CWSRF financing, investigates airport/military PFAS plumes, and co-administers rural Village Safe Water grants. | Cannot regulate water-right appropriations (DNR does), set municipal/private utility rates (RCA does), or enforce testing on 188,794 Alaskans on private wells and off-grid supply. |
| Alaska | Alaska Department of Natural Resources (DNR) â€” Water Resources Section | regulator | Administers surface-water and groundwater appropriation rights, well logs, and dam safety across Alaska's river basins and aquifers. | Does not enforce Safe Drinking Water Act health limits (DEC does) or finance municipal treatment upgrades. |
| Alaska | Regulatory Commission of Alaska (RCA) | regulator | Regulates rates, service territories, and cost recovery for certificated water and wastewater utilities including Golden Heart Utilities (Fairbanks) and College Utilities Corp. | Does not enforce drinking-water health standards (DEC does) or directly fund rural capital construction. |
| Alaska | Alaska Municipal, Private & Village Utilities (408 Community Systems) | operator | Urban utilities (Anchorage AWWU 221k, Fairbanks Golden Heart 78k, Juneau 39k, College Utilities 27k) and hundreds of remote Arctic/bush utilities (such as Utqiagvik BUECI 4.9k) operate heated utilidors, glacial surface intakes, and permafrost wells. | Remote village utilities lack local rate bases to cover Arctic capital and O&M costs, relying on fragmented federal IHS/ANTHC/EPA and state Village Safe Water grants. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access and dense temperate corridors. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a compact tropical island city-state without permafrost or off-road villages. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy contamination. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Alaska Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Alaska Department of Environmental Conservation (DEC) â€” Drinking Water & Village Safe Water | pipes & plants | revolving loan (repaid) | $8.16M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($3.84 M DWSRF + $4.32 M CWSRF = $8.16 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Alaska Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Alaska Department of Environmental Conservation (DEC) â€” Drinking Water & Village Safe Water | pipes & plants | revolving loan (repaid) | $39.78M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $14.89 M CWSRF = $39.78 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Alaska Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Alaska Department of Environmental Conservation (DEC) â€” Drinking Water & Village Safe Water | pipes & plants | grant / settlement | $8.93M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $1.29 M CWSRF = $8.93 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Alaska Utility Rates, DEC SRF & Village Safe Water | Alaska Municipal, Private & Village Utilities (408 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers and fragmented DEC/IHS/EPA village grants carry Alaska's $2.1B state 20-year backlog ($1.36B drinking water + $775M clean water) plus an additional $868M in separately tracked Alaska Native Village drinking-water needs. |

## Structural seams (where problems fall through)

### 58.3% of tested Alaskans (332k) exceed 2024 EPA PFAS MCLs from airport & military AFFF plumes

- **Bodies involved:** Alaska Department of Environmental Conservation (DEC) â€” Drinking Water & Village Safe Water; Regulatory Commission of Alaska (RCA); Alaska Municipal, Private & Village Utilities (408 Community Systems)
- **Visible right now in:** Anchorage (AWWU), Fairbanks (Golden Heart), College / West Fairbanks, Utqiagvik / Barrow (BUECI)
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits
- **What drops through the seam:** EPA UCMR 5 found 4 of 30 tested Alaska utilities (331,575 residents, 58.3% of tested population) above 2024 EPA PFAS MCLs: Anchorage (11.2 ppt PFHxS, 9.1 ppt PFOA), Fairbanks Golden Heart (5.4 ppt PFOA), College Utilities (10.5 ppt PFHxS, 6.4 ppt PFOA), and Utqiagvik/Barrow (46.3 ppt PFOS, 18.5 ppt PFHxS).
- **Concrete Alaska lever:** Pair federal DoD/FAA AFFF cost recovery and BIL Emerging Contaminants grants with DEC/RCA-approved GAC or ion-exchange treatment before EPA's 2029 deadline.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal cap â€” 23x lower than Utqiagvik's 46.3 ppt PFOS peak.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### 51 health-violating CWS, 76 EPA Serious Violators (18.6%) & $868M separate Alaska Native Village gap

- **Bodies involved:** Alaska Department of Environmental Conservation (DEC) â€” Drinking Water & Village Safe Water; Alaska Municipal, Private & Village Utilities (408 Community Systems)
- **Visible right now in:** Utqiagvik / Barrow (BUECI), Juneau
- **Hazards affected:** Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5), Arsenic
- **Scorecard measures:** Public water systems meeting every federal health standard; Separate public water systems; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** 12.5% of active Alaska CWS (51 of 408) logged 3-year health violations and 76 (18.6%) are designated EPA Serious Violators â€” concentrated in tiny off-road rural and Arctic village systems (including Utqiagvik's Oct 2024 SWTR violation) facing permafrost thaw and operator shortages, alongside an $868M separate Alaska Native Village DWINSA backlog.
- **Concrete Alaska lever:** Consolidate remote operator support via regional circuit-rider/tribal health consortia (ANTHC/DEC) and align Village Safe Water grants with multi-year O&M funding rather than one-off capital builds.
- **Global benchmark contrast:** The Netherlands consolidated >200 utilities into 10 regional public companies achieving 99.83% statutory compliance.
- [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=AK&p_systyp=CWS&p_act=Y)

### 25.6% on unregulated private/rural supply (189k) & 424 L/day home use under unmetered flat tariffs

- **Bodies involved:** Alaska Department of Environmental Conservation (DEC) â€” Drinking Water & Village Safe Water; Alaska Department of Natural Resources (DNR) â€” Water Resources Section; Regulatory Commission of Alaska (RCA); Alaska Municipal, Private & Village Utilities (408 Community Systems)
- **Visible right now in:** Fairbanks (Golden Heart), Anchorage (AWWU), Juneau
- **Hazards affected:** Arsenic, Nitrate (as N), PFOA (PFAS)
- **Scorecard measures:** People drinking from private wells; Water used at home, per person per day; Treated water lost between the plant and the customer
- **What drops through the seam:** 188,794 Alaskans (25.6%) rely on private wells or self-supplied rural water exempt from the SDWA â€” exposing Interior/Mat-Su households to natural arsenic and AFFF PFAS plumes â€” while unmetered flat residential tariffs and winter freeze-bleed lines push public-supply home use to 424 L/day (4.4x Denmark).
- **Concrete Alaska lever:** Require point-of-sale arsenic/PFAS well testing via DNR/DEC, expand Fairbanks/North Pole piped-water extensions, and transition urban residential accounts to universal smart metering with leak alerts.
- **Global benchmark contrast:** Denmark holds residential use to 97 L/day and leaks to 6.9% through universal metering, volumetric tariffs, and national aquifer mapping.
- [source](https://doi.org/10.5066/F7TB15V5)

## Notes and sources

**Alaska Department of Environmental Conservation (DEC) â€” Drinking Water & Village Safe Water** (`ak_dec`) — Alaska
  - Owns: Holds SDWA primacy over 1,288 active public water systems (408 community systems in ECHO), manages Alaska's DWSRF/CWSRF financing, investigates airport/military PFAS plumes, and co-administers rural Village Safe Water grants.
  - Limit: Cannot regulate water-right appropriations (DNR does), set municipal/private utility rates (RCA does), or enforce testing on 188,794 Alaskans on private wells and off-grid supply. [source](https://dec.alaska.gov/eh/dw/)

**Alaska Department of Natural Resources (DNR) â€” Water Resources Section** (`ak_dnr`) — Alaska
  - Owns: Administers surface-water and groundwater appropriation rights, well logs, and dam safety across Alaska's river basins and aquifers.
  - Limit: Does not enforce Safe Drinking Water Act health limits (DEC does) or finance municipal treatment upgrades. [source](https://dnr.alaska.gov/mlw/water/)

**Regulatory Commission of Alaska (RCA)** (`ak_rca`) — Alaska
  - Owns: Regulates rates, service territories, and cost recovery for certificated water and wastewater utilities including Golden Heart Utilities (Fairbanks) and College Utilities Corp.
  - Limit: Does not enforce drinking-water health standards (DEC does) or directly fund rural capital construction. [source](https://rca.alaska.gov/)

**Alaska Municipal, Private & Village Utilities (408 Community Systems)** (`local_utilities`) — Alaska
  - Owns: Urban utilities (Anchorage AWWU 221k, Fairbanks Golden Heart 78k, Juneau 39k, College Utilities 27k) and hundreds of remote Arctic/bush utilities (such as Utqiagvik BUECI 4.9k) operate heated utilidors, glacial surface intakes, and permafrost wells.
  - Limit: Remote village utilities lack local rate bases to cover Arctic capital and O&M costs, relying on fragmented federal IHS/ANTHC/EPA and state Village Safe Water grants. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=AK&p_systyp=CWS&p_act=Y)

**Israel Water Authority** (`israel_water_authority`) — Israel
  - Owns: Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations.
  - Limit: Relies on coastal Mediterranean desalination access and dense temperate corridors. [source](https://documents1.worldbank.org/curated/en/657531504204943236/pdf/Water-management-in-Israel-key-innovations-and-lessons-learned-for-water-scarce-countries.pdf)

**Mekorot (Israel National Water Company)** (`israel_mekorot`) — Israel
  - Owns: National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations.
  - Limit: Operates bulk supply rather than local household service lines. [source](https://library.mevaker.gov.il/sites/DigitalLibrary/Documents/2024/2024.01-74A/EN/2024-74A-305-Water-Taagid-Taktzir-EN.pdf)

**PUB, Singapore's National Water Agency** (`singapore_pub`) — Singapore
  - Owns: Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs.
  - Limit: Operates in a compact tropical island city-state without permafrost or off-road villages. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)

**10 Dutch Public Regional Drinking Water Companies (Vewin)** (`nl_drinking_water_companies`) — Netherlands
  - Owns: Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs.
  - Limit: Do not directly regulate upstream industrial PFAS discharges. [source](https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf)

**Human Environment and Transport Inspectorate (ILT, Netherlands)** (`nl_ilt`) — Netherlands
  - Owns: National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities.
  - Limit: Cannot directly remediate indoor private plumbing or transboundary river inflows. [source](https://www.ilent.nl/documenten/drinkwater/drinkwater/rapporten/drinkwaterkwaliteit-2025)

**Danish Waterworks & National Groundwater Framework (DANVA / GEUS)** (`dk_waterworks_framework`) — Denmark
  - Owns: Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax.
  - Limit: Reliance on minimally treated groundwater makes wellfields sensitive to legacy contamination. [source](https://www.danva.dk/vandital)

**Alaska Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`alaska_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $8.16M/yr
  - Bottleneck: Annual federal EPA base capitalization ($3.84 M DWSRF + $4.32 M CWSRF = $8.16 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Alaska Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`alaska_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $39.78M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $14.89 M CWSRF = $39.78 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Alaska Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`alaska_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $8.93M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $1.29 M CWSRF = $8.93 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Alaska Utility Rates, DEC SRF & Village Safe Water** (`ak_local_rates_dec_srf_and_vsw`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers and fragmented DEC/IHS/EPA village grants carry Alaska's $2.1B state 20-year backlog ($1.36B drinking water + $775M clean water) plus an additional $868M in separately tracked Alaska Native Village drinking-water needs. [source](https://dec.alaska.gov/water/technical-assistance-and-financing/)
