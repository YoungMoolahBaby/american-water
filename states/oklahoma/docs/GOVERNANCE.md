# Oklahoma water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Oklahoma's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**5 Oklahoma bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Oklahoma's EPA-surveyed infrastructure need ($13.1B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $13.1B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$655M/yr** ($13.1B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $11.41M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $69.12M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Oklahoma vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Oklahoma | Oklahoma Department of Environmental Quality (ODEQ â€” Water Quality Division) | regulator | Holds SDWA primacy over 1,290 active public water systems (885 community systems), issues treatment permits and enforcement orders, certifies water operators, and co-administers DWSRF project priority lists with OWRB. | Cannot enforce SDWA testing on 356,860 Oklahomans using private domestic wells and does not allocate surface or groundwater rights (OWRB does). |
| Oklahoma | Oklahoma Water Resources Board (OWRB) | funder | Issues surface-water and groundwater appropriation permits, updates the Oklahoma Comprehensive Water Plan, licenses well drillers, and manages bond financing for Oklahoma's DWSRF (with ODEQ) and CWSRF. | Does not enforce Safe Drinking Water Act health compliance (ODEQ does) and relies mostly on repayable loan funds to address a $13.1B backlog. |
| Oklahoma | Oklahoma Corporation Commission (OCC) | regulator | Regulates investor-owned water utilities and protects freshwater aquifers from oil and gas drilling and saltwater/brine disposal injection wells. | Does not regulate municipal utilities or rural water districts (OKC, Tulsa, Broken Arrow, Norman, Stillwater), which serve almost all Oklahomans. |
| Oklahoma | Oklahoma State Department of Health (OSDH) | planner | Publishes public-health advisories on childhood lead exposure, nitrate, arsenic, and rural private-well safety. | Does not hold SDWA enforcement authority or water-infrastructure financing authority. |
| Oklahoma | Oklahoma Municipal Authorities & Rural Water Districts (885 Community Systems) | operator | Major metro systems (Oklahoma City 644k, Tulsa 413k, Broken Arrow 116k, Norman 105k, Stillwater 53k) and ~880 small towns and Rural Water Districts (RWDs) operate reservoirs, wells, and distribution lines. | Hundreds of tiny towns and RWDs struggle with disinfection byproducts (TTHM/HAA5), nitrate, arsenic, and aging pipes, producing 101 health-violating CWS and 46 EPA Serious Violators. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Oklahoma Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Oklahoma Department of Environmental Quality (ODEQ â€” Water Quality Division) | pipes & plants | revolving loan (repaid) | $11.41M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($5.58 M DWSRF + $5.83 M CWSRF = $11.41 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Oklahoma Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Oklahoma Department of Environmental Quality (ODEQ â€” Water Quality Division) | pipes & plants | revolving loan (repaid) | $56.28M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($36.17 M DWSRF + $20.10 M CWSRF = $56.28 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Oklahoma Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Oklahoma Department of Environmental Quality (ODEQ â€” Water Quality Division) | pipes & plants | grant / settlement | $12.84M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($11.10 M DWSRF + $1.74 M CWSRF = $12.84 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Oklahoma Utility Rates & OWRB/ODEQ DWSRF/CWSRF Loans | Oklahoma Municipal Authorities & Rural Water Districts (885 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers and repayable OWRB/ODEQ SRF loans carry most of Oklahoma's $13.1B 20-year water and wastewater backlog ($9.71B drinking water + $3.44B clean water), while 101 small CWS breach federal health standards. |

## Structural seams (where problems fall through)

### 101 health-violating utilities (11.2% of CWS) & 46 EPA Serious Violators expose rural fragmentation

- **Bodies involved:** Oklahoma Department of Environmental Quality (ODEQ â€” Water Quality Division); Oklahoma Water Resources Board (OWRB); Oklahoma Municipal Authorities & Rural Water Districts (885 Community Systems)
- **Visible right now in:** Stillwater, Norman, Oklahoma City
- **Hazards affected:** Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5), Nitrate (as N), Arsenic
- **Scorecard measures:** Public water systems meeting every federal health standard; Separate public water systems; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** Oklahoma operates 885 community systems (1,290 total PWS), producing 101 health-violating CWS (11.2%, 102,629 residents) and 46 EPA Serious Violators â€” mostly small towns and Rural Water Districts hit by TTHM/HAA5, TOC, nitrate, and arsenic.
- **Concrete Oklahoma lever:** Tie OWRB/ODEQ principal-forgiveness grants to regional wholesale interconnections (linking distressed RWDs to OKC, Tulsa, and regional plants) and shared certified-operator pools.
- **Global benchmark contrast:** The Netherlands consolidated >200 utilities into 10 regional public companies achieving 99.83% compliance.
- [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=OK&p_systyp=CWS&p_act=Y)

### Broken Arrow (51.3 ppt PFOS / 15.2 ppt PFHxS) & Verdigris River utilities drive 367k-resident PFAS gap

- **Bodies involved:** Oklahoma Department of Environmental Quality (ODEQ â€” Water Quality Division); Oklahoma Water Resources Board (OWRB); Oklahoma Municipal Authorities & Rural Water Districts (885 Community Systems)
- **Visible right now in:** Broken Arrow, Stillwater, Tulsa
- **Hazards affected:** PFOS (PFAS), PFHxS (PFAS), PFOA (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits
- **What drops through the seam:** EPA UCMR 5 identified 13 of 166 tested Oklahoma systems (367,204 residents, 12.1%) above 2024 EPA PFAS MCLs â€” led by Verdigris River utilities Broken Arrow (51.3 ppt PFOS / 15.2 ppt PFHxS) and Wagoner Co. RWDs #4/#5 (29.5-34.0 ppt PFOS), plus Stillwater (8.6 ppt PFOS) and Edmond (6.4 ppt PFOS).
- **Concrete Oklahoma lever:** Trace and enforce upstream Verdigris River/airfield PFAS discharge controls while targeting ODEQ/OWRB BIL Emerging Contaminants grants toward regional GAC/ion-exchange upgrades.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across public drinking-water systems.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### Water quality (ODEQ), allocation/financing (OWRB), and oilfield brine protection (OCC) split across three agencies

- **Bodies involved:** Oklahoma Department of Environmental Quality (ODEQ â€” Water Quality Division); Oklahoma Water Resources Board (OWRB); Oklahoma Corporation Commission (OCC)
- **Visible right now in:** Oklahoma City, Norman, Tulsa
- **Hazards affected:** Arsenic, Nitrate (as N)
- **Scorecard measures:** State and regional bodies that share responsibility for water; Water used at home, per person per day
- **What drops through the seam:** ODEQ regulates tap safety, OWRB permits groundwater/surface withdrawals and runs SRF bonds, and OCC polices oilfield saltwater injection â€” leaving drought allocation, Arbuckle-Simpson/Ogallala overdraft, and aquifer quality fragmented.
- **Concrete Oklahoma lever:** Integrate ODEQ source-water quality data directly into OWRB drought/allocation permits and OCC injection-well reviews under a unified Comprehensive Water Plan.
- **Global benchmark contrast:** Singapore's PUB and Israel's Water Authority integrate allocation, aquifer protection, treatment, and financing under one statutory body.
- [source](https://oklahoma.gov/owrb.html)

### 357k residents on unregulated private wells & 16,457 projected lead/GRR pipes

- **Bodies involved:** Oklahoma Department of Environmental Quality (ODEQ â€” Water Quality Division); Oklahoma State Department of Health (OSDH); Oklahoma Municipal Authorities & Rural Water Districts (885 Community Systems)
- **Visible right now in:** Norman, Stillwater, Tulsa
- **Hazards affected:** Lead, Nitrate (as N), Arsenic
- **Scorecard measures:** People drinking from private wells; Lead service lines still in the ground
- **What drops through the seam:** 356,860 rural Oklahomans draw from private domestic wells outside SDWA monitoring (vulnerable to naturally occurring arsenic, hexavalent chromium in Garber-Wellington aquifers, and nitrate), alongside 16,457 projected lead/GRR service lines.
- **Concrete Oklahoma lever:** Deploy ODEQ/OWRB BIL LSLR grants to close service-line inventories and replace lead/GRR pipes before 2037, and expand OSDH rural well testing.
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb lead cap with near-zero lead pipes, while Denmark maps aquifers nationwide.
- [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx)

## Notes and sources

**Oklahoma Department of Environmental Quality (ODEQ â€” Water Quality Division)** (`ok_odeq`) — Oklahoma
  - Owns: Holds SDWA primacy over 1,290 active public water systems (885 community systems), issues treatment permits and enforcement orders, certifies water operators, and co-administers DWSRF project priority lists with OWRB.
  - Limit: Cannot enforce SDWA testing on 356,860 Oklahomans using private domestic wells and does not allocate surface or groundwater rights (OWRB does). [source](https://www.deq.ok.gov/water-quality-division/)

**Oklahoma Water Resources Board (OWRB)** (`ok_owrb`) — Oklahoma
  - Owns: Issues surface-water and groundwater appropriation permits, updates the Oklahoma Comprehensive Water Plan, licenses well drillers, and manages bond financing for Oklahoma's DWSRF (with ODEQ) and CWSRF.
  - Limit: Does not enforce Safe Drinking Water Act health compliance (ODEQ does) and relies mostly on repayable loan funds to address a $13.1B backlog. [source](https://oklahoma.gov/owrb.html)

**Oklahoma Corporation Commission (OCC)** (`ok_occ`) — Oklahoma
  - Owns: Regulates investor-owned water utilities and protects freshwater aquifers from oil and gas drilling and saltwater/brine disposal injection wells.
  - Limit: Does not regulate municipal utilities or rural water districts (OKC, Tulsa, Broken Arrow, Norman, Stillwater), which serve almost all Oklahomans. [source](https://oklahoma.gov/occ.html)

**Oklahoma State Department of Health (OSDH)** (`ok_osdh`) — Oklahoma
  - Owns: Publishes public-health advisories on childhood lead exposure, nitrate, arsenic, and rural private-well safety.
  - Limit: Does not hold SDWA enforcement authority or water-infrastructure financing authority. [source](https://oklahoma.gov/health.html)

**Oklahoma Municipal Authorities & Rural Water Districts (885 Community Systems)** (`local_utilities`) — Oklahoma
  - Owns: Major metro systems (Oklahoma City 644k, Tulsa 413k, Broken Arrow 116k, Norman 105k, Stillwater 53k) and ~880 small towns and Rural Water Districts (RWDs) operate reservoirs, wells, and distribution lines.
  - Limit: Hundreds of tiny towns and RWDs struggle with disinfection byproducts (TTHM/HAA5), nitrate, arsenic, and aging pipes, producing 101 health-violating CWS and 46 EPA Serious Violators. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=OK&p_systyp=CWS&p_act=Y)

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

**Oklahoma Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`oklahoma_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $11.41M/yr
  - Bottleneck: Annual federal EPA base capitalization ($5.58 M DWSRF + $5.83 M CWSRF = $11.41 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Oklahoma Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`oklahoma_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $56.28M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($36.17 M DWSRF + $20.10 M CWSRF = $56.28 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Oklahoma Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`oklahoma_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $12.84M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($11.10 M DWSRF + $1.74 M CWSRF = $12.84 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Oklahoma Utility Rates & OWRB/ODEQ DWSRF/CWSRF Loans** (`ok_local_rates_and_owrb_odeq_srf`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers and repayable OWRB/ODEQ SRF loans carry most of Oklahoma's $13.1B 20-year water and wastewater backlog ($9.71B drinking water + $3.44B clean water), while 101 small CWS breach federal health standards. [source](https://oklahoma.gov/owrb/financing/dwsrf.html)
