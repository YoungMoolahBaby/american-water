# Nebraska water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Nebraska's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**5 Nebraska bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Nebraska's EPA-surveyed infrastructure need ($6.4B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $6.4B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$320M/yr** ($6.4B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $7.53M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $46.36M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Nebraska vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Nebraska | Nebraska Department of Environment and Energy (NDEE â€” Drinking Water & Water Wells Division) | regulator | Holds SDWA primacy over 1,207 active public water systems (592 community systems), enforces lead, nitrate, uranium, and PFAS rules, and administers Nebraska's DWSRF and CWSRF financing. | Cannot enforce SDWA testing on 171,440 Nebraskans on private domestic wells and relies on local Natural Resources Districts to curb agricultural nitrate fertilizer leaching. |
| Nebraska | Nebraska Department of Natural Resources (NeDNR) | regulator | Administers surface-water appropriations, interstate Platte/Republican River compacts, and integrated groundwater-surface water management plans with local NRDs. | Does not regulate drinking-water treatment compliance (NDEE does) or set local fertilizer application limits. |
| Nebraska | Nebraska's 23 Natural Resources Districts (NRDs) | planner | Watershed-based local-state districts managing groundwater pumping allocations and Groundwater Quality Management Areas targeting agricultural nitrate across the High Plains / Ogallala Aquifer. | Voluntary or piecemeal Phase I-III fertilizer rules vary widely across the 23 districts and have not halted rising rural groundwater nitrate levels. |
| Nebraska | Nebraska Department of Health and Human Services (DHHS â€” Division of Public Health) | planner | Maintains Title 179 public-health drinking-water standards, laboratory certification, and childhood lead/nitrate health guidance. | Transferred day-to-day SDWA utility enforcement and SRF lending to NDEE. |
| Nebraska | Nebraska Municipal Utilities & Public Water Systems (592 Community Systems) | operator | Omaha M.U.D. (660k), Lincoln (296k), Grand Island (51k), North Platte (25k), Hastings (25k), and ~585 small towns operate alluvial wellfields, river intakes, and distribution mains. | Municipalities bear costly ion-exchange/RO treatment for upstream agricultural nitrate and legacy lead service line replacement across 55,754 pipes. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Nebraska Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Nebraska Department of Environment and Energy (NDEE â€” Drinking Water & Water Wells Division) | pipes & plants | revolving loan (repaid) | $7.53M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($3.84 M DWSRF + $3.69 M CWSRF = $7.53 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Nebraska Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Nebraska Department of Environment and Energy (NDEE â€” Drinking Water & Water Wells Division) | pipes & plants | revolving loan (repaid) | $37.62M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $12.73 M CWSRF = $37.62 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Nebraska Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Nebraska Department of Environment and Energy (NDEE â€” Drinking Water & Water Wells Division) | pipes & plants | grant / settlement | $8.74M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $1.10 M CWSRF = $8.74 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Nebraska Utility Rates & NDEE DWSRF/CWSRF Loans | Nebraska Municipal Utilities & Public Water Systems (592 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers and repayable NDEE SRF loans carry most of Nebraska's $6.4B 20-year water and wastewater backlog ($3.24B drinking water + $3.17B clean water), led by 55,754 lead/GRR pipes and nitrate/uranium/PFAS treatment. |

## Structural seams (where problems fall through)

### 55,754 lead/GRR pipes (27.6 per 1,000) push Omaha (12.3 ppb), North Platte (7.59 ppb) & Hastings (7.5 ppb) over Dutch 5 ppb cap

- **Bodies involved:** Nebraska Department of Environment and Energy (NDEE â€” Drinking Water & Water Wells Division); Nebraska Department of Health and Human Services (DHHS â€” Division of Public Health); Nebraska Municipal Utilities & Public Water Systems (592 Community Systems)
- **Visible right now in:** Omaha (M.U.D.), North Platte, Hastings, NE, Lincoln
- **Hazards affected:** Lead
- **Scorecard measures:** Lead service lines still in the ground; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** EPA projects 23,971 lead + 31,783 GRR lines across Nebraska; Omaha M.U.D. (660k) rose to 12.3 ppb in 2025 (already exceeding EPA's Nov 2027 10 ppb LCRI Action Level), while North Platte (7.59 ppb) and Hastings (7.5 ppb) fail the Dutch 5 ppb bar.
- **Concrete Nebraska lever:** Accelerate NDEE BIL Lead Service Line Replacement principal-forgiveness grants to fund full public-plus-private removal in Omaha, North Platte, Hastings, and Lincoln ahead of 2027.
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb lead cap and eliminated nearly all buried lead service lines nationwide.
- [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/NE3105507/JSON)

### PFAS plumes in Grand Island (24.6 ppt PFHxS), North Platte (17.0 ppt PFOS) & Hastings (6.6 ppt PFOS) hit 108k residents

- **Bodies involved:** Nebraska Department of Environment and Energy (NDEE â€” Drinking Water & Water Wells Division); Nebraska Municipal Utilities & Public Water Systems (592 Community Systems)
- **Visible right now in:** Grand Island, North Platte, Hastings, NE
- **Hazards affected:** PFOS (PFAS), PFHxS (PFAS), PFOA (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits
- **What drops through the seam:** EPA UCMR 5 identified 4 of 53 tested Nebraska utilities (108,085 residents, 7.6%) above federal PFAS limits â€” Grand Island (24.6 ppt PFHxS / 7.5 ppt PFOS), North Platte (17.0 ppt PFOS), Hastings (6.6 ppt PFOS), and Plattsmouth (18.5 ppt PFOS).
- **Concrete Nebraska lever:** Direct NDEE BIL Emerging Contaminants grants toward wellhead GAC/ion-exchange filtration in all four affected cities and trace upstream airfield/industrial AFFF sources.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across public groundwater systems.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### Agricultural nitrate leaching & uranium mobilization hit Hastings (2024 Nitrate MCL) & Grand Island (2025 Uranium MCLs)

- **Bodies involved:** Nebraska Department of Environment and Energy (NDEE â€” Drinking Water & Water Wells Division); Nebraska's 23 Natural Resources Districts (NRDs); Nebraska Department of Natural Resources (NeDNR)
- **Visible right now in:** Hastings, NE, Grand Island
- **Hazards affected:** Nitrate (as N), Gross Alpha Particle Activity, Combined Radium (226 + 228)
- **Scorecard measures:** Public water systems meeting every federal health standard; People drinking from private wells
- **What drops through the seam:** Excess nitrogen fertilizer over sandy Platte/Big Blue aquifers oxidizes natural uranium into groundwater â€” producing two 2025 Combined Uranium MCL violations in Grand Island (an EPA Serious Violator), an Apr 2024 Nitrate MCL violation in Hastings, and widespread contamination across 171k unregulated private wells.
- **Concrete Nebraska lever:** Adopt enforceable statewide NRD fertilizer nitrogen budgets and cover-crop rules in nitrate-impaired wellhead protection zones, paired with private-well RO subsidies.
- **Global benchmark contrast:** Denmark enforces binding national nitrogen-quota and wellhead protection rules over ~99% groundwater supplies.
- [source](https://data.epa.gov/efservice/VIOLATION/PWSID/NE3107902/IS_HEALTH_BASED_IND/Y/JSON)

### 592 separate community systems & 283 L/day home use across the Ogallala / Platte corridor

- **Bodies involved:** Nebraska Department of Environment and Energy (NDEE â€” Drinking Water & Water Wells Division); Nebraska Department of Natural Resources (NeDNR); Nebraska Municipal Utilities & Public Water Systems (592 Community Systems)
- **Visible right now in:** Omaha (M.U.D.), Lincoln
- **Hazards affected:** Arsenic, Total Trihalomethanes (TTHM)
- **Scorecard measures:** Separate public water systems; Water used at home, per person per day
- **What drops through the seam:** Nebraska splits drinking-water delivery across 592 community systems (1,207 total PWS) and averages 283 L/day residential use (2.9x Denmark), straining small farm towns facing nitrate, arsenic, and uranium capital costs.
- **Concrete Nebraska lever:** Pair NDEE SRF principal forgiveness with regional rural-water hookups and municipal summer conservation rates.
- **Global benchmark contrast:** The Netherlands consolidated >200 utilities into 10 regional companies, while Denmark holds home use to 97 L/day.
- [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=NE&p_systyp=CWS&p_act=Y)

## Notes and sources

**Nebraska Department of Environment and Energy (NDEE â€” Drinking Water & Water Wells Division)** (`ne_ndee`) — Nebraska
  - Owns: Holds SDWA primacy over 1,207 active public water systems (592 community systems), enforces lead, nitrate, uranium, and PFAS rules, and administers Nebraska's DWSRF and CWSRF financing.
  - Limit: Cannot enforce SDWA testing on 171,440 Nebraskans on private domestic wells and relies on local Natural Resources Districts to curb agricultural nitrate fertilizer leaching. [source](https://dee.nebraska.gov/NDEQProg.nsf/OnWeb/DW)

**Nebraska Department of Natural Resources (NeDNR)** (`ne_dnr`) — Nebraska
  - Owns: Administers surface-water appropriations, interstate Platte/Republican River compacts, and integrated groundwater-surface water management plans with local NRDs.
  - Limit: Does not regulate drinking-water treatment compliance (NDEE does) or set local fertilizer application limits. [source](https://dnr.nebraska.gov/)

**Nebraska's 23 Natural Resources Districts (NRDs)** (`ne_nrds`) — Nebraska
  - Owns: Watershed-based local-state districts managing groundwater pumping allocations and Groundwater Quality Management Areas targeting agricultural nitrate across the High Plains / Ogallala Aquifer.
  - Limit: Voluntary or piecemeal Phase I-III fertilizer rules vary widely across the 23 districts and have not halted rising rural groundwater nitrate levels. [source](https://www.nrdnet.org/)

**Nebraska Department of Health and Human Services (DHHS â€” Division of Public Health)** (`ne_dhhs`) — Nebraska
  - Owns: Maintains Title 179 public-health drinking-water standards, laboratory certification, and childhood lead/nitrate health guidance.
  - Limit: Transferred day-to-day SDWA utility enforcement and SRF lending to NDEE. [source](https://dhhs.ne.gov/)

**Nebraska Municipal Utilities & Public Water Systems (592 Community Systems)** (`local_utilities`) — Nebraska
  - Owns: Omaha M.U.D. (660k), Lincoln (296k), Grand Island (51k), North Platte (25k), Hastings (25k), and ~585 small towns operate alluvial wellfields, river intakes, and distribution mains.
  - Limit: Municipalities bear costly ion-exchange/RO treatment for upstream agricultural nitrate and legacy lead service line replacement across 55,754 pipes. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=NE&p_systyp=CWS&p_act=Y)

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

**Nebraska Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`nebraska_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $7.53M/yr
  - Bottleneck: Annual federal EPA base capitalization ($3.84 M DWSRF + $3.69 M CWSRF = $7.53 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Nebraska Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`nebraska_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $37.62M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $12.73 M CWSRF = $37.62 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Nebraska Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`nebraska_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $8.74M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $1.10 M CWSRF = $8.74 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Nebraska Utility Rates & NDEE DWSRF/CWSRF Loans** (`ne_local_rates_and_ndee_srf`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers and repayable NDEE SRF loans carry most of Nebraska's $6.4B 20-year water and wastewater backlog ($3.24B drinking water + $3.17B clean water), led by 55,754 lead/GRR pipes and nitrate/uranium/PFAS treatment. [source](https://dee.nebraska.gov/NDEQProg.nsf/OnWeb/SRF)
