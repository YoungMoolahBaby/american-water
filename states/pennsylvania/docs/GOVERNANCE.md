# Pennsylvania water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Pennsylvania's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**4 Pennsylvania bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Pennsylvania's EPA-surveyed infrastructure need ($37.1B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $37.1B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$1,855M/yr** ($37.1B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $41.26M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $214.4M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Pennsylvania vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Pennsylvania | Pennsylvania Department of Environmental Protection (PA DEP) | regulator | Holds Safe Drinking Water Act primacy over 7,318 active public water systems (1,849 community systems) and enforces Pennsylvania's Jan 2023 state PFAS MCLs (14 ppt PFOA, 18 ppt PFOS) ahead of EPA's 2029 federal limits. | Has no statutory authority to regulate private domestic well construction or water quality for 3.47 million rural Pennsylvanians and does not set utility water rates. |
| Pennsylvania | Pennsylvania Infrastructure Investment Authority (PENNVEST) | funder | Administers Pennsylvania's Drinking Water and Clean Water State Revolving Funds, awarding low-interest loans and targeted principal-forgiveness grants for PFAS filtration, lead-line replacement, and pipe upgrades. | Cannot cover Pennsylvania's $37.1B 20-year water and wastewater backlog through grants alone; most projects still rely on repayable debt financed through local water bills. |
| Pennsylvania | Pennsylvania Public Utility Commission (PAPUC) | regulator | Regulates rates, service territories, acquisitions, and Distribution System Improvement Charges for investor-owned utilities (including Aqua Pennsylvania and Pennsylvania American Water) plus the Pittsburgh Water & Sewer Authority. | Does not regulate rates for most municipal water authorities (such as Philadelphia Water Department) and does not set drinking-water health MCLs. |
| Pennsylvania | Pennsylvania Public Water Utilities (1,849 Community Systems) | operator | Major municipal systems (Philadelphia 1.60M, PWSA 520k, Erie 220k), large investor-owned systems (Aqua PA Main 823k, PA American Pittsburgh 686k), and over 1,800 smaller authorities operate treatment plants and mains. | Hundreds of tiny rural authorities lack treatment scale (69 health-based violators and 53 EPA Serious Violators) and cannot regulate upstream industrial PFAS discharges or legacy military AFFF plumes. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Pennsylvania Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Pennsylvania Department of Environmental Protection (PA DEP) | pipes & plants | revolving loan (repaid) | $41.26M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($12.68 M DWSRF + $28.58 M CWSRF = $41.26 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Pennsylvania Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Pennsylvania Department of Environmental Protection (PA DEP) | pipes & plants | revolving loan (repaid) | $180.7M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($82.11 M DWSRF + $98.57 M CWSRF = $180.68 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Pennsylvania Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Pennsylvania Department of Environmental Protection (PA DEP) | pipes & plants | grant / settlement | $33.71M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($25.20 M DWSRF + $8.51 M CWSRF = $33.71 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Pennsylvania Utility Rates & PENNVEST SRF Loans | Pennsylvania Public Water Utilities (1,849 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers and repayable PENNVEST loans shoulder most of Pennsylvania's $37.1B 20-year backlog ($2,838/resident), while investor-owned PFAS and lead investments flow through PAPUC rate cases. |

## Structural seams (where problems fall through)

### 4.79 million Pennsylvanians (45.2% tested) face the cliff from PA's 14/18 ppt state PFAS rule to EPA's 4 ppt limits

- **Bodies involved:** Pennsylvania Department of Environmental Protection (PA DEP); Pennsylvania Infrastructure Investment Authority (PENNVEST); Pennsylvania Public Utility Commission (PAPUC); Pennsylvania Public Water Utilities (1,849 Community Systems)
- **Visible right now in:** Philadelphia, SE PA Suburbs (Aqua PA Main)
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), PFNA (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits; Public water systems meeting every federal health standard
- **What drops through the seam:** EPA UCMR 5 found 119 of 390 tested PA systems (4.79M residents) above EPA's 4 ppt / 10 ppt PFAS limits, including Philadelphia (8.1 ppt PFOA / 6.0 ppt PFOS) and Aqua PA Main (12.6 ppt PFOA / 12.0 ppt PFNA / 9.2 ppt PFOS) â€” both legally compliant under PA DEP's 2023 14 ppt PFOA / 18 ppt PFOS rule.
- **Concrete Pennsylvania lever:** Align PA DEP's Safe Drinking Water PFAS rule with federal 4 ppt / 10 ppt MCLs, prioritize PENNVEST principal forgiveness for municipal GAC/IX upgrades, and curb industrial PFAS discharges in the Delaware and Schuylkill basins.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across public water systems.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### 3.47 million Pennsylvanians (26.6% â€” #1 in the U.S.) drink from private wells with no statewide well code

- **Bodies involved:** Pennsylvania Department of Environmental Protection (PA DEP)
- **Visible right now in:** SE PA Suburbs (Aqua PA Main), Greater Pittsburgh (PA American)
- **Hazards affected:** Arsenic, Nitrate (as N), PFOA (PFAS), PFOS (PFAS)
- **Scorecard measures:** People drinking from private wells
- **What drops through the seam:** Pennsylvania has more private-well residents than any other U.S. state and remains one of the only states lacking statewide private-well construction or testing rules, leaving 3.47M residents unprotected from coal/shale impacts, agricultural nitrate, arsenic, and AFFF PFAS plumes.
- **Concrete Pennsylvania lever:** Enact statewide private-well construction standards, require certified contaminant testing at rural property transfer, and fund point-of-use reverse osmosis for contaminated low-income households.
- **Global benchmark contrast:** Singapore and the Netherlands connect >99.9% of households to regulated, continuously audited public water networks.
- [source](https://doi.org/10.5066/F7TB15V5)

### 264,961 buried lead/GRR service lines (20.3 per 1,000 residents) persist despite low major-city 90th-pct lead

- **Bodies involved:** Pennsylvania Department of Environmental Protection (PA DEP); Pennsylvania Infrastructure Investment Authority (PENNVEST); Pennsylvania Public Utility Commission (PAPUC); Pennsylvania Public Water Utilities (1,849 Community Systems)
- **Visible right now in:** Philadelphia, Pittsburgh (PWSA), Greater Pittsburgh (PA American), Erie
- **Hazards affected:** Lead
- **Scorecard measures:** Lead service lines still in the ground; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** Pittsburgh's post-2016 orthophosphate and lead-line overhaul cut PWSA tap lead to 2.0 ppb (matching Philadelphia), yet 167,306 projected lead and 97,655 GRR lines remain buried across Pennsylvania's aging cities and boroughs.
- **Concrete Pennsylvania lever:** Pair PENNVEST lead-replacement grants with mandatory full curb-to-tap replacement ordinances and PAPUC rate-recovery rules that prevent partial lead-pipe replacements.
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb lead cap and eliminated nearly all lead service lines across 10 consolidated regional utilities.
- [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx)

### 1,849 community utilities produce 69 health violators and 53 EPA Serious Violators across a $37.1B backlog

- **Bodies involved:** Pennsylvania Department of Environmental Protection (PA DEP); Pennsylvania Infrastructure Investment Authority (PENNVEST); Pennsylvania Public Utility Commission (PAPUC); Pennsylvania Public Water Utilities (1,849 Community Systems)
- **Visible right now in:** Pittsburgh (PWSA), Erie
- **Hazards affected:** Lead, PFOA (PFAS), PFOS (PFAS), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5)
- **Scorecard measures:** Separate public water systems; Public water systems meeting every federal health standard; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** Extreme municipal fragmentation across Pennsylvania's boroughs and townships leaves 1,849 community systems (7,318 total active PWS) struggling with compliance â€” 69 recorded health-based violations (72,119 residents) and 53 are EPA Serious Violators.
- **Concrete Pennsylvania lever:** Condition PENNVEST grants on regional joint-authority consolidation or bulk interconnection so distressed small utilities gain modern treatment and operator coverage without excessive privatization markups.
- **Global benchmark contrast:** The Netherlands consolidated more than 200 local waterworks into 10 publicly owned regional companies reaching 99.83% statutory compliance.
- [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=PA&p_systyp=CWS&p_act=Y)

## Notes and sources

**Pennsylvania Department of Environmental Protection (PA DEP)** (`pa_dep`) — Pennsylvania
  - Owns: Holds Safe Drinking Water Act primacy over 7,318 active public water systems (1,849 community systems) and enforces Pennsylvania's Jan 2023 state PFAS MCLs (14 ppt PFOA, 18 ppt PFOS) ahead of EPA's 2029 federal limits.
  - Limit: Has no statutory authority to regulate private domestic well construction or water quality for 3.47 million rural Pennsylvanians and does not set utility water rates. [source](https://www.pa.gov/agencies/dep/programs-and-services/water/bureau-of-safe-drinking-water.html)

**Pennsylvania Infrastructure Investment Authority (PENNVEST)** (`pennvest`) — Pennsylvania
  - Owns: Administers Pennsylvania's Drinking Water and Clean Water State Revolving Funds, awarding low-interest loans and targeted principal-forgiveness grants for PFAS filtration, lead-line replacement, and pipe upgrades.
  - Limit: Cannot cover Pennsylvania's $37.1B 20-year water and wastewater backlog through grants alone; most projects still rely on repayable debt financed through local water bills. [source](https://www.pennvest.pa.gov/)

**Pennsylvania Public Utility Commission (PAPUC)** (`papuc`) — Pennsylvania
  - Owns: Regulates rates, service territories, acquisitions, and Distribution System Improvement Charges for investor-owned utilities (including Aqua Pennsylvania and Pennsylvania American Water) plus the Pittsburgh Water & Sewer Authority.
  - Limit: Does not regulate rates for most municipal water authorities (such as Philadelphia Water Department) and does not set drinking-water health MCLs. [source](https://www.puc.pa.gov/water-wastewater/)

**Pennsylvania Public Water Utilities (1,849 Community Systems)** (`local_utilities`) — Pennsylvania
  - Owns: Major municipal systems (Philadelphia 1.60M, PWSA 520k, Erie 220k), large investor-owned systems (Aqua PA Main 823k, PA American Pittsburgh 686k), and over 1,800 smaller authorities operate treatment plants and mains.
  - Limit: Hundreds of tiny rural authorities lack treatment scale (69 health-based violators and 53 EPA Serious Violators) and cannot regulate upstream industrial PFAS discharges or legacy military AFFF plumes. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=PA&p_systyp=CWS&p_act=Y)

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

**Pennsylvania Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`pennsylvania_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $41.26M/yr
  - Bottleneck: Annual federal EPA base capitalization ($12.68 M DWSRF + $28.58 M CWSRF = $41.26 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Pennsylvania Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`pennsylvania_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $180.7M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($82.11 M DWSRF + $98.57 M CWSRF = $180.68 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Pennsylvania Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`pennsylvania_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $33.71M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($25.20 M DWSRF + $8.51 M CWSRF = $33.71 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Pennsylvania Utility Rates & PENNVEST SRF Loans** (`pa_local_rates_and_pennvest`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers and repayable PENNVEST loans shoulder most of Pennsylvania's $37.1B 20-year backlog ($2,838/resident), while investor-owned PFAS and lead investments flow through PAPUC rate cases. [source](https://www.pennvest.pa.gov/)
