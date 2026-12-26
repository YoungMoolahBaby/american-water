# New Hampshire water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of New Hampshire's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**4 New Hampshire bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 3 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** New Hampshire's EPA-surveyed infrastructure need ($6.7B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $6.7B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$335M/yr** ($6.7B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $11.05M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $59.55M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: New Hampshire vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| New Hampshire | New Hampshire Department of Environmental Services (NHDES — Water Division) | regulator | Holds Safe Drinking Water Act and Clean Water Act primacy across 706 active community systems; enforces New Hampshire's stricter 5 ppb arsenic MCL (effective 2021) and 4 binding state PFAS MCLs (PFOA 12, PFOS 15, PFHxS 18, PFNA 11 ppt), and administers DWSRF, CWSRF, and PFAS remediation grants. | Cannot enforce public drinking-water MCLs on New Hampshire's 496,874 private bedrock well residents (35.1% of the state). |
| New Hampshire | NH Drinking Water & Groundwater Trust Fund (DWGTF) | funder | Administers permanent trust grants and low-interest loans capitalized from New Hampshire's MtBE litigation settlement to interconnect contaminated communities, expand PFAS treatment, and protect drinking-water sources. | Annual trust earnings alone cannot cover New Hampshire's $6.7B 20-year pipe and plant backlog ($335M/yr, $4,734/resident). |
| New Hampshire | New Hampshire Public Utilities Commission (NHPUC) | regulator | Regulates rates and capital cost recovery for private and special-charter water utilities (including Aquarion Water/NH and Pennichuck Water Works). | Does not regulate rates or budgets of municipal water departments (Manchester, Concord, Portsmouth, Keene, Dover). |
| New Hampshire | 706 Community Utilities (Manchester, Pennichuck, Municipal & Micro-Systems) | operator | Operate surface-water reservoirs and granite/glacial-drift groundwater wells across New Hampshire — achieving 0–1 ppb 90th-pct tap lead and high 3-year compliance (99.2% of CWS) across major cities. | 16 of 51 UCMR 5 tested utilities (313,322 residents, 42.8% of tested population) still exceed EPA's stricter 2029 4 ppt PFOA/PFOS rules, and hundreds of tiny rural water systems lack capital scale. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loop—catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| New Hampshire Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | New Hampshire Department of Environmental Services (NHDES — Water Division) | pipes & plants | revolving loan (repaid) | $11.05M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($3.84 M DWSRF + $7.21 M CWSRF = $11.05 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| New Hampshire Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | New Hampshire Department of Environmental Services (NHDES — Water Division) | pipes & plants | revolving loan (repaid) | $49.76M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $24.87 M CWSRF = $49.76 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| New Hampshire Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | New Hampshire Department of Environmental Services (NHDES — Water Division) | pipes & plants | grant / settlement | $9.79M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $2.15 M CWSRF = $9.79 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| New Hampshire Local Water Rates, DWGTF & NHDES SRF Loans | 706 Community Utilities (Manchester, Pennichuck, Municipal & Micro-Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | New Hampshire faces $6.7B in 20-year EPA pipe and plant need ($335M/yr, $4,734/resident — top 10 highest per capita in the Lower 48); annual DWGTF grant and NHDES SRF capacities are left unfabricated until extracted from NHDES annual reports. |

## Structural seams (where problems fall through)

### 496,874 residents (35.1% — #2 highest share in U.S.) on unregulated granite-bedrock wells

- **Bodies involved:** New Hampshire Department of Environmental Services (NHDES — Water Division); NH Drinking Water & Groundwater Trust Fund (DWGTF)
- **Hazards affected:** Arsenic, PFOA (PFAS), Combined Radium (226 + 228), Manganese
- **Scorecard measures:** People drinking from private wells
- **What drops through the seam:** Over one-third of New Hampshire relies on private domestic wells outside public drinking-water enforcement — sitting in crystalline granite bedrock with high natural arsenic, uranium, and radon plus industrial PFAS plumes (southern NH & Seacoast) where NHDES's stricter 5 ppb arsenic MCL does not apply.
- **Concrete New Hampshire lever:** Expand NHDES PFAS/arsenic private-well treatment rebates and require certified arsenic + PFAS testing on all residential well property transfers.
- **Global benchmark contrast:** Denmark maps 100% of groundwater aquifers and connects nearly all rural households to monitored waterworks.
- [source](https://doi.org/10.5066/F7TB15V5)

### 42.8% of tested NH residents (313k across 16 utilities) exceed EPA's 2029 4 ppt PFAS bar

- **Bodies involved:** New Hampshire Department of Environmental Services (NHDES — Water Division); NH Drinking Water & Groundwater Trust Fund (DWGTF); New Hampshire Public Utilities Commission (NHPUC); 706 Community Utilities (Manchester, Pennichuck, Municipal & Micro-Systems)
- **Visible right now in:** Manchester, Portsmouth, Seacoast / Hampton (Aquarion NH)
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), PFNA (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** NHDES set pioneering 11–18 ppt state PFAS MCLs in 2019–2020, yet EPA UCMR 5 July 2026 testing shows 16 of 51 tested NH utilities — including Manchester (4.5 ppt PFOA), Portsmouth (5.4 PFOA / 4.3 PFOS), and Aquarion Seacoast (4.7 PFOA / 4.5 PFOS) — still sitting above EPA's 4.0 ppt 2029 federal legal limit.
- **Concrete New Hampshire lever:** Deploy DWGTF regional interconnection grants and NHDES BIL Emerging Contaminants principal forgiveness to upgrade Manchester, Seacoast, and southern NH wellfields well before 2029.
- **Global benchmark contrast:** Denmark already enforces a binding 2 ppt sum-of-4-PFAS legal limit nationwide.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### $4,734/resident 20-year capital need ($6.7B) spread across 706 small systems

- **Bodies involved:** New Hampshire Department of Environmental Services (NHDES — Water Division); NH Drinking Water & Groundwater Trust Fund (DWGTF); 706 Community Utilities (Manchester, Pennichuck, Municipal & Micro-Systems)
- **Visible right now in:** Nashua (Pennichuck), Concord
- **Hazards affected:** Lead, PFOA (PFAS), Arsenic
- **Scorecard measures:** Drinking water and wastewater work needed over 20 years; Separate public water systems; Lead service lines still in the ground
- **What drops through the seam:** New Hampshire's 706 community utilities average under 1,300 piped residents each — amplifying per-resident compliance costs ($4,734/person 20-year EPA backlog plus 9,296 remaining lead/GRR lines) even though major cities maintain strong 0–1 ppb tap lead and 99.2% statewide compliance.
- **Concrete New Hampshire lever:** Prioritize DWGTF regional pipeline interconnections linking small rural wellfields into regional hubs (Manchester, Pennichuck, Concord, Portsmouth) to capture economies of scale.
- **Global benchmark contrast:** The Netherlands consolidated >200 utilities into 10 regional public water companies.
- [source](https://www.epa.gov/system/files/other-files/2023-09/7th%20DWINSA%20Total%20Need.xlsx)

## Notes and sources

**New Hampshire Department of Environmental Services (NHDES — Water Division)** (`nh_des`) — New Hampshire
  - Owns: Holds Safe Drinking Water Act and Clean Water Act primacy across 706 active community systems; enforces New Hampshire's stricter 5 ppb arsenic MCL (effective 2021) and 4 binding state PFAS MCLs (PFOA 12, PFOS 15, PFHxS 18, PFNA 11 ppt), and administers DWSRF, CWSRF, and PFAS remediation grants.
  - Limit: Cannot enforce public drinking-water MCLs on New Hampshire's 496,874 private bedrock well residents (35.1% of the state). [source](https://www.des.nh.gov/water/drinking-water)

**NH Drinking Water & Groundwater Trust Fund (DWGTF)** (`nh_dwgtf`) — New Hampshire
  - Owns: Administers permanent trust grants and low-interest loans capitalized from New Hampshire's MtBE litigation settlement to interconnect contaminated communities, expand PFAS treatment, and protect drinking-water sources.
  - Limit: Annual trust earnings alone cannot cover New Hampshire's $6.7B 20-year pipe and plant backlog ($335M/yr, $4,734/resident). [source](https://www4.des.state.nh.us/nh-dwg-trust/)

**New Hampshire Public Utilities Commission (NHPUC)** (`nh_puc`) — New Hampshire
  - Owns: Regulates rates and capital cost recovery for private and special-charter water utilities (including Aquarion Water/NH and Pennichuck Water Works).
  - Limit: Does not regulate rates or budgets of municipal water departments (Manchester, Concord, Portsmouth, Keene, Dover). [source](https://www.puc.nh.gov/)

**706 Community Utilities (Manchester, Pennichuck, Municipal & Micro-Systems)** (`local_utilities`) — New Hampshire
  - Owns: Operate surface-water reservoirs and granite/glacial-drift groundwater wells across New Hampshire — achieving 0–1 ppb 90th-pct tap lead and high 3-year compliance (99.2% of CWS) across major cities.
  - Limit: 16 of 51 UCMR 5 tested utilities (313,322 residents, 42.8% of tested population) still exceed EPA's stricter 2029 4 ppt PFOA/PFOS rules, and hundreds of tiny rural water systems lack capital scale. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=NH&p_systyp=CWS&p_act=Y)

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

**New Hampshire Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`new_hampshire_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $11.05M/yr
  - Bottleneck: Annual federal EPA base capitalization ($3.84 M DWSRF + $7.21 M CWSRF = $11.05 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**New Hampshire Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`new_hampshire_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $49.76M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $24.87 M CWSRF = $49.76 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**New Hampshire Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`new_hampshire_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $9.79M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $2.15 M CWSRF = $9.79 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**New Hampshire Local Water Rates, DWGTF & NHDES SRF Loans** (`local_utility_rates`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: New Hampshire faces $6.7B in 20-year EPA pipe and plant need ($335M/yr, $4,734/resident — top 10 highest per capita in the Lower 48); annual DWGTF grant and NHDES SRF capacities are left unfabricated until extracted from NHDES annual reports. [source](https://www.des.nh.gov/water/drinking-water)
