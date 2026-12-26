# Oregon water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Oregon's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**5 Oregon bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Oregon's EPA-surveyed infrastructure need ($15.7B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $15.7B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$785M/yr** ($15.7B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $13.93M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $79.47M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Oregon vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Oregon | Oregon Health Authority (OHA â€” Drinking Water Services) | regulator | Holds Safe Drinking Water Act primacy over 2,537 active public water systems (948 community systems), enforces lead corrosion-control and surface-water filtration orders (including Portland's Bull Run filtration mandate), and prioritizes SDWRLF projects. | Cannot enforce public drinking-water MCLs on private domestic wells serving 632k rural Oregonians and does not allocate surface/groundwater rights. |
| Oregon | Oregon Department of Environmental Quality (Oregon DEQ) | regulator | Protects rivers, lakes, and groundwater quality, runs Oregon's Clean Water SRF, and investigates industrial PFAS and agricultural nitrate contamination (such as the Lower Umatilla Basin). | Does not hold SDWA tap-water primacy (OHA does) and cannot directly mandate municipal drinking-water treatment upgrades. |
| Oregon | Oregon Water Resources Department (OWRD) | regulator | Administers Oregon's prior-appropriation water-rights code, well-drilling rules, and groundwater curtailment in over-appropriated eastern and central Oregon basins. | Regulates water quantity and legal priority rather than municipal tap-water quality or utility capital financing. |
| Oregon | Business Oregon (Safe Drinking Water Revolving Loan Fund) | funder | Administers financial underwriting, low-interest loans, and principal-forgiveness awards for Oregon's Safe Drinking Water Revolving Loan Fund (SDWRLF) in partnership with OHA. | Provides primarily repayable debt rather than recurring grants sized to Oregon's $15.7B ($3,674/person) 20-year water and wastewater backlog. |
| Oregon | Oregon Public Water Utilities & Districts (948 Community Systems) | operator | Regional municipal hubs (Portland 666k, Tualatin Valley 225k, Salem 200k, Eugene 176k, Bend 78k) plus hundreds of small rural districts operate mountain watersheds, filtration plants, and seismic pipe upgrades. | Small rural systems face high non-compliance rates (60 EPA Serious Violators = 6.3% of CWS), while major Cascade utilities face multi-billion-dollar filtration and seismic-resilience mandates. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Oregon Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Oregon Health Authority (OHA â€” Drinking Water Services) | pipes & plants | revolving loan (repaid) | $13.93M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($5.78 M DWSRF + $8.15 M CWSRF = $13.93 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Oregon Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Oregon Health Authority (OHA â€” Drinking Water Services) | pipes & plants | revolving loan (repaid) | $65.55M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($37.44 M DWSRF + $28.11 M CWSRF = $65.55 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Oregon Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Oregon Health Authority (OHA â€” Drinking Water Services) | pipes & plants | grant / settlement | $13.92M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($11.49 M DWSRF + $2.43 M CWSRF = $13.92 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Oregon Local Water Rates & Business Oregon SDWRLF Loans | Oregon Public Water Utilities & Districts (948 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers and repayable SDWRLF/WIFIA debt shoulder Oregon's $15.7B 20-year backlog ($3,674/resident), including multi-billion-dollar filtration (Bull Run), seismic transmission upgrades, and small-system compliance. |

## Structural seams (where problems fall through)

### Soft mountain water still pushes Portland (5.01 ppb) and Tualatin Valley (5.3 ppb) over the Dutch 5 ppb lead cap

- **Bodies involved:** Oregon Health Authority (OHA â€” Drinking Water Services); Business Oregon (Safe Drinking Water Revolving Loan Fund); Oregon Public Water Utilities & Districts (948 Community Systems)
- **Visible right now in:** Portland, Tualatin Valley (Beaverton / Aloha), Eugene (EWEB)
- **Hazards affected:** Lead
- **Scorecard measures:** Public water systems meeting every federal health standard; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** Oregon has virtually zero buried lead service lines (0 projected lead + 60 GRR), yet naturally soft, low-mineral Bull Run water still leaches indoor pre-1985 lead solder â€” keeping Portland (5.01 ppb) and Tualatin Valley (5.3 ppb) just over the Dutch 5 ppb cap while Portland builds a >$2B Bull Run Cryptosporidium filtration facility under OHA/EPA compliance order.
- **Concrete Oregon lever:** Pair OHA corrosion-control optimization with targeted point-of-use NSF-53 filter distributions for pre-1985 homes and WIFIA/SDWRLF financing for shared regional filtration.
- **Global benchmark contrast:** The Netherlands maintains <5 ppb tap lead across 10 regional utilities with stabilized, non-corrosive water chemistry.
- [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/OR4100657/JSON)

### 60 EPA Serious Violators (6.3% of CWS) and 33 health-violating systems expose rural small-system distress

- **Bodies involved:** Oregon Health Authority (OHA â€” Drinking Water Services); Business Oregon (Safe Drinking Water Revolving Loan Fund); Oregon Public Water Utilities & Districts (948 Community Systems)
- **Visible right now in:** Salem, Bend
- **Hazards affected:** Arsenic, Nitrate (as N), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5)
- **Scorecard measures:** Public water systems meeting every federal health standard; Separate public water systems
- **What drops through the seam:** Outside the large Willamette Valley hubs, 60 of Oregon's 948 active community systems sit on EPA's Serious Violator list and 33 posted recent health-based violations (689,933 residents including Portland's Bull Run filtration order), while smaller eastern/coastal towns struggle with wildfire turbidity, cyanotoxins, and arsenic.
- **Concrete Oregon lever:** Expand Business Oregon SDWRLF principal forgiveness and OHA circuit-rider regional consolidation grants for distressed rural water districts.
- **Global benchmark contrast:** The Netherlands consolidated >200 utilities into 10 regional public companies achieving 99.83% statutory compliance.
- [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=OR&p_systyp=CWS&p_act=Y)

### Bend's 7.9 ppt PFOA and 396 L/person/day statewide home use (4.1x Denmark) press Central & Western Oregon basins

- **Bodies involved:** Oregon Health Authority (OHA â€” Drinking Water Services); Oregon Department of Environmental Quality (Oregon DEQ); Oregon Water Resources Department (OWRD); Oregon Public Water Utilities & Districts (948 Community Systems)
- **Visible right now in:** Bend, Portland, Eugene (EWEB)
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits; Water used at home, per person per day
- **What drops through the seam:** EPA UCMR 5 detected 7.9 ppt PFOA in Bend (nearly 2x EPA's 4 ppt MCL) and 288,233 Oregonians (8.4% tested across 11 utilities) above federal PFAS limits, while statewide public-supply domestic deliveries average 396 L/day (104.6 GPCD) despite summer drought and declining Cascade snowpack.
- **Concrete Oregon lever:** Direct BIL Emerging Contaminants SDWRLF grants to affected systems like Bend and adopt seasonal inclining-block conservation tariffs in arid Central/Eastern Oregon basins.
- **Global benchmark contrast:** Denmark holds home use to 97 L/day and enforces a 2 ppt sum-of-4-PFAS legal limit.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### 631,538 rural Oregonians (14.8%) drink from private wells outside SDWA protection â€” highlighted by Lower Umatilla nitrate

- **Bodies involved:** Oregon Health Authority (OHA â€” Drinking Water Services); Oregon Department of Environmental Quality (Oregon DEQ); Oregon Water Resources Department (OWRD)
- **Visible right now in:** Bend, Salem
- **Hazards affected:** Nitrate (as N), Arsenic, PFOA (PFAS), PFOS (PFAS)
- **Scorecard measures:** People drinking from private wells
- **What drops through the seam:** Over 630k Oregonians rely on private domestic wells exempt from SDWA testing, including thousands of rural Morrow and Umatilla County households exposed to chronic agricultural/industrial groundwater nitrate far above 10 ppm.
- **Concrete Oregon lever:** Enforce Oregon DEQ Groundwater Management Area nitrate limits on irrigated agriculture and food-processing land application while sustaining state-funded free well testing and point-of-use RO installations.
- **Global benchmark contrast:** Singapore and the Netherlands connect >99.9% of households to continuously audited public networks.
- [source](https://doi.org/10.5066/F7TB15V5)

## Notes and sources

**Oregon Health Authority (OHA â€” Drinking Water Services)** (`oha_dws`) — Oregon
  - Owns: Holds Safe Drinking Water Act primacy over 2,537 active public water systems (948 community systems), enforces lead corrosion-control and surface-water filtration orders (including Portland's Bull Run filtration mandate), and prioritizes SDWRLF projects.
  - Limit: Cannot enforce public drinking-water MCLs on private domestic wells serving 632k rural Oregonians and does not allocate surface/groundwater rights. [source](https://www.oregon.gov/oha/ph/healthyenvironments/drinkingwater/)

**Oregon Department of Environmental Quality (Oregon DEQ)** (`oregon_deq`) — Oregon
  - Owns: Protects rivers, lakes, and groundwater quality, runs Oregon's Clean Water SRF, and investigates industrial PFAS and agricultural nitrate contamination (such as the Lower Umatilla Basin).
  - Limit: Does not hold SDWA tap-water primacy (OHA does) and cannot directly mandate municipal drinking-water treatment upgrades. [source](https://www.oregon.gov/deq/wq/)

**Oregon Water Resources Department (OWRD)** (`oregon_owrd`) — Oregon
  - Owns: Administers Oregon's prior-appropriation water-rights code, well-drilling rules, and groundwater curtailment in over-appropriated eastern and central Oregon basins.
  - Limit: Regulates water quantity and legal priority rather than municipal tap-water quality or utility capital financing. [source](https://www.oregon.gov/owrd/)

**Business Oregon (Safe Drinking Water Revolving Loan Fund)** (`business_oregon`) — Oregon
  - Owns: Administers financial underwriting, low-interest loans, and principal-forgiveness awards for Oregon's Safe Drinking Water Revolving Loan Fund (SDWRLF) in partnership with OHA.
  - Limit: Provides primarily repayable debt rather than recurring grants sized to Oregon's $15.7B ($3,674/person) 20-year water and wastewater backlog. [source](https://www.oregon.gov/biz/programs/SDWRLF/)

**Oregon Public Water Utilities & Districts (948 Community Systems)** (`local_utilities`) — Oregon
  - Owns: Regional municipal hubs (Portland 666k, Tualatin Valley 225k, Salem 200k, Eugene 176k, Bend 78k) plus hundreds of small rural districts operate mountain watersheds, filtration plants, and seismic pipe upgrades.
  - Limit: Small rural systems face high non-compliance rates (60 EPA Serious Violators = 6.3% of CWS), while major Cascade utilities face multi-billion-dollar filtration and seismic-resilience mandates. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=OR&p_systyp=CWS&p_act=Y)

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

**Oregon Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`oregon_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $13.93M/yr
  - Bottleneck: Annual federal EPA base capitalization ($5.78 M DWSRF + $8.15 M CWSRF = $13.93 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Oregon Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`oregon_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $65.55M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($37.44 M DWSRF + $28.11 M CWSRF = $65.55 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Oregon Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`oregon_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $13.92M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($11.49 M DWSRF + $2.43 M CWSRF = $13.92 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Oregon Local Water Rates & Business Oregon SDWRLF Loans** (`or_local_rates_and_sdwrlf`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers and repayable SDWRLF/WIFIA debt shoulder Oregon's $15.7B 20-year backlog ($3,674/resident), including multi-billion-dollar filtration (Bull Run), seismic transmission upgrades, and small-system compliance. [source](https://www.oregon.gov/biz/programs/SDWRLF/)
