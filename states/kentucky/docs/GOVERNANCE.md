# Kentucky water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Kentucky's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**4 Kentucky bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Kentucky's EPA-surveyed infrastructure need ($15.3B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $15.3B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$765M/yr** ($15.3B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $13.86M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $74.01M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Kentucky vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Kentucky | Kentucky Energy & Environment Cabinet â€” Division of Water (EEC/DOW) | regulator | Holds SDWA primacy over 446 active public water systems (375 community systems), enforces drinking-water compliance and PFAS monitoring, and ranks technical priority lists for DWSRF/CWSRF. | Cannot enforce SDWA testing on 440,663 Kentuckians using private domestic wells and does not regulate utility water rates (KPSC does for jurisdictional systems). |
| Kentucky | Kentucky Infrastructure Authority (KIA) | funder | Administers Kentucky's DWSRF and CWSRF revolving loans, Cleaner Water Program grants, and regional Area Development District (ADD) project pipelines. | Does not enforce drinking-water health standards (DOW does) and cannot close Kentucky's $15.3B 20-year backlog with loans alone. |
| Kentucky | Kentucky Public Service Commission (KPSC) | regulator | Regulates rates, financing, and non-revenue water-loss rules (15% threshold) for investor-owned utilities (including Kentucky American Water serving 669k) and rural public water districts and associations. | Does not regulate municipal utilities such as Louisville Water Company or city-owned systems. |
| Kentucky | Kentucky Municipal Utilities, Water Districts & Private Companies (375 Community Systems) | operator | Major hubs (Louisville Water 807k, Kentucky American Water 669k, Northern KY Water District 260k, Hardin Co. WD #2 76k, Georgetown 45k) and ~370 rural districts operate river plants and pipes. | Small Appalachian and rural water districts struggle with severe pipe leaks (often >25% water loss), flood damage, and PFAS filtration capital costs. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Kentucky Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Kentucky Energy & Environment Cabinet â€” Division of Water (EEC/DOW) | pipes & plants | revolving loan (repaid) | $13.86M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($4.68 M DWSRF + $9.18 M CWSRF = $13.86 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Kentucky Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Kentucky Energy & Environment Cabinet â€” Division of Water (EEC/DOW) | pipes & plants | revolving loan (repaid) | $61.97M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($30.30 M DWSRF + $31.67 M CWSRF = $61.97 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Kentucky Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Kentucky Energy & Environment Cabinet â€” Division of Water (EEC/DOW) | pipes & plants | grant / settlement | $12.04M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($9.30 M DWSRF + $2.73 M CWSRF = $12.04 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Kentucky Utility Rates, KIA DWSRF/CWSRF & Cleaner Water Program | Kentucky Municipal Utilities, Water Districts & Private Companies (375 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers carry most of Kentucky's $15.3B 20-year water and wastewater backlog ($7.84B drinking water + $7.48B clean water), including Ohio River PFAS treatment for 1.34M residents and chronic Eastern Kentucky pipe leaks. |

## Structural seams (where problems fall through)

### 1.34M Kentuckians (27.7%) across 32 utilities tested above federal PFAS limits

- **Bodies involved:** Kentucky Energy & Environment Cabinet â€” Division of Water (EEC/DOW); Kentucky Infrastructure Authority (KIA); Kentucky Municipal Utilities, Water Districts & Private Companies (375 Community Systems)
- **Visible right now in:** Louisville (Louisville Water Co.), Georgetown, KY, Elizabethtown (Hardin County WD #2), Northern Kentucky (Covington / Newport — NKWD)
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits
- **What drops through the seam:** EPA UCMR 5 found 32 of 231 tested Kentucky systems (1,335,703 residents, 27.7%) over 2024 EPA PFAS MCLs â€” led by Louisville (807k: 7.5 ppt PFOA), Georgetown (12.0 ppt PFOS / 9.3 ppt PFOA), Hardin Co. WD #2 (6.2/5.3 ppt), Paducah (8.1/5.8 ppt), Harrison Co. (47.9 ppt PFOS), and Big Sandy (25.0 ppt GenX) â€” whereas Northern KY's GAC plant achieved non-detect on the same Ohio River.
- **Concrete Kentucky lever:** Expand Northern Kentucky-style GAC/ion-exchange upgrades across the 32 affected utilities using KIA BIL Emerging Contaminants grants and enforce interstate ORSANCO/Ohio River industrial PFAS discharge limits.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across public systems.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### 36,093 lead/GRR service lines & Elizabethtown (Hardin Co. WD #2) rising to 6.0 ppb lead

- **Bodies involved:** Kentucky Energy & Environment Cabinet â€” Division of Water (EEC/DOW); Kentucky Infrastructure Authority (KIA); Kentucky Municipal Utilities, Water Districts & Private Companies (375 Community Systems)
- **Visible right now in:** Elizabethtown (Hardin County WD #2), Georgetown, KY, Louisville (Louisville Water Co.)
- **Hazards affected:** Lead
- **Scorecard measures:** Lead service lines still in the ground; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** EPA projects 6,756 lead + 29,337 GRR service lines across Kentucky; Hardin Co. WD #2 jumped from 2.0 ppb (2021) to 6.0 ppb (2024, failing the Dutch 5 ppb cap) and Georgetown reached 5.0 ppb.
- **Concrete Kentucky lever:** Direct KIA BIL Lead Service Line Replacement principal forgiveness to complete inventories and replace all 36,093 lead/GRR pipes ahead of EPA's 2037 deadline.
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb lead cap and eliminated nearly all buried lead service lines nationwide.
- [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx)

### Severe rural water loss across KPSC-regulated districts & $15.3B 20-year backlog

- **Bodies involved:** Kentucky Public Service Commission (KPSC); Kentucky Infrastructure Authority (KIA); Kentucky Energy & Environment Cabinet â€” Division of Water (EEC/DOW); Kentucky Municipal Utilities, Water Districts & Private Companies (375 Community Systems)
- **Visible right now in:** Lexington (Kentucky American Water), Northern Kentucky (Covington / Newport — NKWD), Louisville (Louisville Water Co.)
- **Hazards affected:** Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5)
- **Scorecard measures:** Separate public water systems; Drinking water and wastewater work needed over 20 years; Water used at home, per person per day
- **What drops through the seam:** Despite high federal SDWA compliance (99.5% CWS), dozens of Eastern Kentucky and rural water districts lose >20-40% of treated water through leaking hillside mains while facing flood recovery and $15.3B in 20-year needs.
- **Concrete Kentucky lever:** Pair KPSC's 15% water-loss surcharge/enforcement audits with KIA grant-funded main replacements and regional mergers into strong hubs like Louisville Water and NKWD.
- **Global benchmark contrast:** Denmark uses a >10% water-loss penalty tax to keep leaks at 6.9%, and the Netherlands holds unbilled water to 6.5%.
- [source](https://psc.ky.gov/)

### 441k Kentuckians on unregulated private wells in karst limestone groundwater

- **Bodies involved:** Kentucky Energy & Environment Cabinet â€” Division of Water (EEC/DOW)
- **Visible right now in:** Elizabethtown (Hardin County WD #2), Georgetown, KY
- **Hazards affected:** Nitrate (as N), Arsenic
- **Scorecard measures:** People drinking from private wells
- **What drops through the seam:** 440,663 rural Kentuckians draw from private domestic wells outside SDWA testing across fractured karst aquifers where farm runoff, septic systems, and surface spills rapidly reach groundwater.
- **Concrete Kentucky lever:** Fund county-level karst wellhead protection, septic remediation, and subsidized nitrate/bacteria/PFAS testing for private-well households.
- **Global benchmark contrast:** Denmark maps aquifers nationally and enforces binding recharge-zone protections over groundwater supplies.
- [source](https://doi.org/10.5066/F7TB15V5)

## Notes and sources

**Kentucky Energy & Environment Cabinet â€” Division of Water (EEC/DOW)** (`ky_dow`) — Kentucky
  - Owns: Holds SDWA primacy over 446 active public water systems (375 community systems), enforces drinking-water compliance and PFAS monitoring, and ranks technical priority lists for DWSRF/CWSRF.
  - Limit: Cannot enforce SDWA testing on 440,663 Kentuckians using private domestic wells and does not regulate utility water rates (KPSC does for jurisdictional systems). [source](https://eec.ky.gov/Environmental-Protection/Water/Drinking/Pages/default.aspx)

**Kentucky Infrastructure Authority (KIA)** (`ky_kia`) — Kentucky
  - Owns: Administers Kentucky's DWSRF and CWSRF revolving loans, Cleaner Water Program grants, and regional Area Development District (ADD) project pipelines.
  - Limit: Does not enforce drinking-water health standards (DOW does) and cannot close Kentucky's $15.3B 20-year backlog with loans alone. [source](https://kia.ky.gov/)

**Kentucky Public Service Commission (KPSC)** (`ky_psc`) — Kentucky
  - Owns: Regulates rates, financing, and non-revenue water-loss rules (15% threshold) for investor-owned utilities (including Kentucky American Water serving 669k) and rural public water districts and associations.
  - Limit: Does not regulate municipal utilities such as Louisville Water Company or city-owned systems. [source](https://psc.ky.gov/)

**Kentucky Municipal Utilities, Water Districts & Private Companies (375 Community Systems)** (`local_utilities`) — Kentucky
  - Owns: Major hubs (Louisville Water 807k, Kentucky American Water 669k, Northern KY Water District 260k, Hardin Co. WD #2 76k, Georgetown 45k) and ~370 rural districts operate river plants and pipes.
  - Limit: Small Appalachian and rural water districts struggle with severe pipe leaks (often >25% water loss), flood damage, and PFAS filtration capital costs. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=KY&p_systyp=CWS&p_act=Y)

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

**Kentucky Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`kentucky_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $13.86M/yr
  - Bottleneck: Annual federal EPA base capitalization ($4.68 M DWSRF + $9.18 M CWSRF = $13.86 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Kentucky Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`kentucky_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $61.97M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($30.30 M DWSRF + $31.67 M CWSRF = $61.97 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Kentucky Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`kentucky_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $12.04M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($9.30 M DWSRF + $2.73 M CWSRF = $12.04 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Kentucky Utility Rates, KIA DWSRF/CWSRF & Cleaner Water Program** (`ky_local_rates_and_kia_srf`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers carry most of Kentucky's $15.3B 20-year water and wastewater backlog ($7.84B drinking water + $7.48B clean water), including Ohio River PFAS treatment for 1.34M residents and chronic Eastern Kentucky pipe leaks. [source](https://kia.ky.gov/)
