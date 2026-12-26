# Louisiana water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Louisiana's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**5 Louisiana bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 6 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Louisiana's EPA-surveyed infrastructure need ($35.9B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $35.9B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$1,795M/yr** ($35.9B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state grants (Act 497 Water Sector Phase II + Emergency Fund) | $75M/yr | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $13.18M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| **Remaining annual capital burden after recurring grants** | **$1,720M/yr** | **Carried by local bills, municipal debt, or one-time aid** | Local ratepayers (only $13.18M/yr fits in sustainable SRF loans) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pot (ARPA Water Sector Program Phase I) | $824.1M–$1,174M total | **Temporary** — expires or restricted by geography | Federal ARPA & local/state match |

## Who owns what: Louisiana vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Louisiana | Louisiana Department of Health — Office of Public Health (LDH/OPH) | regulator | Holds federal Safe Drinking Water Act primacy for 898 active community water systems; publishes annual Act 98 A–F Community Drinking Water Accountability Grades and administers the Drinking Water Revolving Loan Fund (DWRLF). | Cannot directly set local utility rates or take over failing municipal/parish water boards without court-appointed receivership, and does not regulate ~489,909 private domestic well residents. |
| Louisiana | Louisiana Department of Environmental Quality (LDEQ) | regulator | Administers Clean Water Act NPDES discharge permits along the Mississippi River industrial corridor and statewide, manages the Clean Water State Revolving Fund (CWSRF), and monitors ambient rivers and aquifers. | Does not regulate finished drinking water at customer taps (LDH jurisdiction) and has not enacted state drinking-water PFAS MCLs ahead of EPA's 2029 deadline. |
| Louisiana | Louisiana Office of Community Development (Water Sector Program & CWEF) | funder | Administers Louisiana's flagship water/sewer grant clearinghouse: the $750M federal ARPA Water Sector Program Phase I, the Act 497 Water Sector Phase II ($70M/yr) and Emergency Fund ($5M/yr), and Community Water Enrichment Fund (CWEF) small-system grants. | Annual state grant appropriations ($75M/yr) cover less than 5% of Louisiana's $1,790M/yr 20-year EPA pipe and plant capital need ($35.8B total, $7,774/resident). |
| Louisiana | Louisiana Public Service Commission (LPSC) | regulator | Regulates rates and service standards for private investor-owned water utilities (including Baton Rouge Water Company, serving ~597k residents). | Has no rate or water-loss enforcement jurisdiction over municipal utilities (such as New Orleans SWBNO or Shreveport) or parish water districts. |
| Louisiana | 898 Community Utilities (SWBNO, Parish Districts, Towns, & Private Water Companies) | operator | Run treatment plants, distribution mains, and local billing across 64 parishes — ranging from Baton Rouge Water Company's clean deep-aquifer system to New Orleans SWBNO (71.7%–75.1% water loss) and hundreds of small parish water districts. | 204 active community systems (22.7%, serving 580,211 people) logged 3-year federal health violations with 98 EPA Serious Violators; small rural boards lack capital reserves and technical scale. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loop—catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Louisiana Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Louisiana Department of Health — Office of Public Health (LDH/OPH) | pipes & plants | revolving loan (repaid) | $13.18M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($5.24 M DWSRF + $7.93 M CWSRF = $13.18 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Louisiana Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Louisiana Department of Health — Office of Public Health (LDH/OPH) | pipes & plants | revolving loan (repaid) | $61.33M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($33.98 M DWSRF + $27.35 M CWSRF = $61.33 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Louisiana Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Louisiana Department of Health — Office of Public Health (LDH/OPH) | pipes & plants | grant / settlement | $12.79M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($10.43 M DWSRF + $2.36 M CWSRF = $12.79 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Louisiana Water Sector Program Phase II & Emergency Fund (Act 497) | Louisiana Office of Community Development (Water Sector Program & CWEF) | pipes & plants | grant / settlement | $75M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | State legislature appropriated $70M/yr for Phase II grants plus $5M/yr for emergencies across FY 2024–25 and FY 2025–26 — vital for distressed parish systems, but covers only ~4% of Louisiana's $1,790M/yr 20-year pipe and plant need. |
| Louisiana Water Sector Program Phase I (Federal ARPA + Match) | Louisiana Office of Community Development (Water Sector Program & CWEF) | pipes & plants | grant / settlement | $750M–$1,100M total (Federal ARPA obligation window (2021–2026)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Finite federal ARPA relief ($750M base, >$1.1B with local/state match); once obligated, cannot substitute for permanent annual capital funding. |
| Louisiana Local Utility Water Rates & Revenue Bonds | 898 Community Utilities (SWBNO, Parish Districts, Towns, & Private Water Companies) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Leaves ~$1,715M/yr of Louisiana's $1,790M/yr 20-year EPA capital need on local ratepayers and repayable DWRLF/CWSRF debt (annual SRF loan capacities not yet separately cataloged). |

## Structural seams (where problems fall through)

### 204 failing community utilities (22.7%) and 98 EPA Serious Violators across 898 systems

- **Bodies involved:** Louisiana Department of Health — Office of Public Health (LDH/OPH); Louisiana Office of Community Development (Water Sector Program & CWEF); 898 Community Utilities (SWBNO, Parish Districts, Towns, & Private Water Companies)
- **Visible right now in:** Shreveport, Tangipahoa Parish
- **Hazards affected:** Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5), Lead
- **Scorecard measures:** Public water systems meeting every federal health standard; Separate public water systems; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** Nearly 1 in 4 active Louisiana community water systems (204 of 898, serving 580,211 residents) logged 3-year federal health violations and 98 are EPA Serious Violators — including Tangipahoa Parish (75,873 people, 5 recent violations) and Shreveport (repeated TTHM MCL and turbidity violations). Act 98 grades expose failing D/F utilities, but LDH lacks automatic consolidation power.
- **Concrete Louisiana lever:** Tie Act 497 Water Sector Phase II grants and DWRLF principal forgiveness directly to mandatory parish-scale consolidation for repeat D/F-graded and Serious Violator utilities.
- **Global benchmark contrast:** The Netherlands consolidated over 200 local utilities into 10 publicly owned regional water companies achieving 99.83% compliance; Singapore runs 1 national agency at 100%.
- [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=LA&p_systyp=CWS&p_act=Y)

### 71.7%–75.1% water loss and ~85,000 lead service lines in New Orleans (SWBNO)

- **Bodies involved:** Louisiana Department of Health — Office of Public Health (LDH/OPH); Louisiana Office of Community Development (Water Sector Program & CWEF); 898 Community Utilities (SWBNO, Parish Districts, Towns, & Private Water Companies)
- **Visible right now in:** New Orleans (SWBNO)
- **Hazards affected:** Lead
- **Scorecard measures:** Treated water lost between the plant and the customer; Lead service lines still in the ground; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** New Orleans SWBNO lost 71.7% of treated water in 2024 and 75.1% in Q1 2025 (10.7B of 14.2B gallons produced) through leaking pipes and unbilled losses — more than 10x the Netherlands' 6.5% rate — while ~85,000 lead service lines (~$1B estimated replacement cost) keep 90th-percentile tap lead at 6 ppb (over the Dutch 5 ppb legal limit).
- **Concrete Louisiana lever:** Pair full smart-meter & DMA leak auditing at SWBNO with dedicated multi-year LSLR grant packages (using Louisiana's constitutional amendment allowing free private-side lead replacements) rather than pushing $1B onto bills.
- **Global benchmark contrast:** Denmark enforces a financial penalty tax above 10% water loss (holding national leaks to 6.9%), and the Netherlands maintains 6.5% loss with nearly zero lead pipes.
- [source](https://www.swbno.org)

### Mississippi River PFAS exceedances (New Orleans) and surface-water TTHM MCL violations (Shreveport)

- **Bodies involved:** Louisiana Department of Health — Office of Public Health (LDH/OPH); Louisiana Department of Environmental Quality (LDEQ); 898 Community Utilities (SWBNO, Parish Districts, Towns, & Private Water Companies)
- **Visible right now in:** New Orleans (SWBNO), Shreveport
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits; Public water systems meeting every federal health standard
- **What drops through the seam:** EPA UCMR 5 July 2026 lab data show New Orleans Carrollton WW exceeding EPA's 2029 4.0 ppt limits for both PFOA (4.1 ppt) and PFOS (4.2 ppt) plus 5.4 ppt GenX — accounting for over three-quarters of Louisiana's 440,926 residents on PFAS-exceeding systems — while Cross Lake surface water drove Shreveport's TTHMs to 95 ppb (above the 80 ppb legal MCL).
- **Concrete Louisiana lever:** Fund GAC precursor and PFAS polishing at major Louisiana surface-water plants before April 2029 while tightening LDEQ NPDES industrial PFAS permits along the lower Mississippi corridor.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit nationwide, and the Netherlands delivers chlorine-free water with near-zero TTHMs.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### Southern Hills Aquifer saltwater encroachment and 489,909 unregulated private-well residents

- **Bodies involved:** Louisiana Department of Health — Office of Public Health (LDH/OPH); Louisiana Department of Environmental Quality (LDEQ); Louisiana Public Service Commission (LPSC); 898 Community Utilities (SWBNO, Parish Districts, Towns, & Private Water Companies)
- **Visible right now in:** Baton Rouge
- **Hazards affected:** Arsenic, Nitrate (as N), Manganese
- **Scorecard measures:** People drinking from private wells; Water used at home, per person per day
- **What drops through the seam:** Baton Rouge's deep Southern Hills Aquifer provides clean, PFAS-free water to ~597k residents today, but heavy industrial and municipal pumping (450 L/day statewide home use) is pulling saltwater across the Baton Rouge Fault — while 489,909 rural Louisianans (10.6%) rely on unregulated private domestic wells outside the Safe Drinking Water Act.
- **Concrete Louisiana lever:** Shift industrial cooling/process users off drinking-water aquifers onto treated Mississippi River surface water, adopt volumetric conservation pricing, and expand free LDH private-well testing.
- **Global benchmark contrast:** Denmark maps and protects 100% of groundwater aquifers with volumetric tariffs holding home water use to 97 L/day (less than a quarter of Louisiana's 450 L/day).
- [source](https://doi.org/10.5066/F7TB15V5)

## Notes and sources

**Louisiana Department of Health — Office of Public Health (LDH/OPH)** (`la_ldh_oph`) — Louisiana
  - Owns: Holds federal Safe Drinking Water Act primacy for 898 active community water systems; publishes annual Act 98 A–F Community Drinking Water Accountability Grades and administers the Drinking Water Revolving Loan Fund (DWRLF).
  - Limit: Cannot directly set local utility rates or take over failing municipal/parish water boards without court-appointed receivership, and does not regulate ~489,909 private domestic well residents. [source](https://ldh.la.gov/page/4815)

**Louisiana Department of Environmental Quality (LDEQ)** (`la_deq`) — Louisiana
  - Owns: Administers Clean Water Act NPDES discharge permits along the Mississippi River industrial corridor and statewide, manages the Clean Water State Revolving Fund (CWSRF), and monitors ambient rivers and aquifers.
  - Limit: Does not regulate finished drinking water at customer taps (LDH jurisdiction) and has not enacted state drinking-water PFAS MCLs ahead of EPA's 2029 deadline. [source](https://www.deq.louisiana.gov/)

**Louisiana Office of Community Development (Water Sector Program & CWEF)** (`la_ocd_wsp`) — Louisiana
  - Owns: Administers Louisiana's flagship water/sewer grant clearinghouse: the $750M federal ARPA Water Sector Program Phase I, the Act 497 Water Sector Phase II ($70M/yr) and Emergency Fund ($5M/yr), and Community Water Enrichment Fund (CWEF) small-system grants.
  - Limit: Annual state grant appropriations ($75M/yr) cover less than 5% of Louisiana's $1,790M/yr 20-year EPA pipe and plant capital need ($35.8B total, $7,774/resident). [source](https://www.doa.la.gov/doa/ocd/water-sector-program/)

**Louisiana Public Service Commission (LPSC)** (`la_psc`) — Louisiana
  - Owns: Regulates rates and service standards for private investor-owned water utilities (including Baton Rouge Water Company, serving ~597k residents).
  - Limit: Has no rate or water-loss enforcement jurisdiction over municipal utilities (such as New Orleans SWBNO or Shreveport) or parish water districts. [source](https://www.lpsc.louisiana.gov/)

**898 Community Utilities (SWBNO, Parish Districts, Towns, & Private Water Companies)** (`local_utilities`) — Louisiana
  - Owns: Run treatment plants, distribution mains, and local billing across 64 parishes — ranging from Baton Rouge Water Company's clean deep-aquifer system to New Orleans SWBNO (71.7%–75.1% water loss) and hundreds of small parish water districts.
  - Limit: 204 active community systems (22.7%, serving 580,211 people) logged 3-year federal health violations with 98 EPA Serious Violators; small rural boards lack capital reserves and technical scale. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=LA&p_systyp=CWS&p_act=Y)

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

**Louisiana Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`louisiana_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $13.18M/yr
  - Bottleneck: Annual federal EPA base capitalization ($5.24 M DWSRF + $7.93 M CWSRF = $13.18 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Louisiana Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`louisiana_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $61.33M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($33.98 M DWSRF + $27.35 M CWSRF = $61.33 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Louisiana Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`louisiana_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $12.79M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($10.43 M DWSRF + $2.36 M CWSRF = $12.79 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Louisiana Water Sector Program Phase II & Emergency Fund (Act 497)** (`la_wsp_phase2_grants`)
  - pipes & plants · grant / settlement · recurring / yr · $75M/yr
  - Bottleneck: State legislature appropriated $70M/yr for Phase II grants plus $5M/yr for emergencies across FY 2024–25 and FY 2025–26 — vital for distressed parish systems, but covers only ~4% of Louisiana's $1,790M/yr 20-year pipe and plant need. [source](https://www.doa.la.gov/doa/ocd/water-sector-program/)

**Louisiana Water Sector Program Phase I (Federal ARPA + Match)** (`la_wsp_phase1_arpa`)
  - pipes & plants · grant / settlement · one-time / finite pot · $750M–$1,100M total (Federal ARPA obligation window (2021–2026))
  - Bottleneck: Finite federal ARPA relief ($750M base, >$1.1B with local/state match); once obligated, cannot substitute for permanent annual capital funding. [source](https://www.doa.la.gov/doa/ocd/water-sector-program/)

**Louisiana Local Utility Water Rates & Revenue Bonds** (`local_utility_rates`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Leaves ~$1,715M/yr of Louisiana's $1,790M/yr 20-year EPA capital need on local ratepayers and repayable DWRLF/CWSRF debt (annual SRF loan capacities not yet separately cataloged). [source](https://ldh.la.gov/page/4815)
