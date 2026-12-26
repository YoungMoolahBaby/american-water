# Puerto Rico water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Puerto Rico's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**4 Puerto Rico bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 3 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Puerto Rico's EPA-surveyed infrastructure need ($6.4B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $6.4B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$320M/yr** ($6.4B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $13.25M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $67.78M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Puerto Rico vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Puerto Rico | Puerto Rico Department of Health (Departamento de Salud â€” Safe Drinking Water Program) | regulator | Holds SDWA primacy over 464 active public water systems (404 community water systems: 196 PRASA networks plus 208 rural non-PRASA systems) and administers Puerto Rico's Drinking Water SRF. | Lacks staffing and capital authority to directly rebuild 208 chronically non-compliant rural non-PRASA mountain systems or repair Puerto Rico's electrical grid. |
| Puerto Rico | U.S. EPA Region 2 (Federal Enforcement & PRASA Consent Decree) | regulator | Enforces the federal Clean Water Act and Safe Drinking Water Act consent decrees over PRASA, oversees federal IIJA/FEMA drinking-water investments, and runs direct technical assistance for non-PRASA communities. | Cannot directly set PRASA customer tariffs or operate local rural treatment facilities. |
| Puerto Rico | Puerto Rico Department of Natural and Environmental Resources (DRNA) | planner | Manages surface-water and groundwater withdrawals, reservoir watershed protection, coastal water quality, and Clean Water Act permitting across all 78 municipios. | Does not enforce Safe Drinking Water Act tap compliance (Department of Health does) or run municipal water pipes. |
| Puerto Rico | PRASA / AAA (196 Systems) & Rural Non-PRASA Community Systems (208 Systems) | operator | PRASA (Autoridad de Acueductos y Alcantarillados) is a single territory-wide public water and sewer authority serving ~96% of Puerto Rico across 196 regional CWS (led by Metropolitano 1.08M, Mayaguez 152k, Aguadilla 125k, Ponce 114k), while 208 independent rural mountain committees run non-PRASA systems. | PRASA struggles with severe water-loss leaks, legacy debt/FOMB oversight, and fragile LUMA power supply; non-PRASA committees lack licensed operators, lab capacity, and capital reserves. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Operates with a stable national power grid and full cost-recovery tariffs. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs â€” achieving 100% WHO compliance and 7.2% leaks on a tropical island. | Operates in a high-income sovereign city-state without Puerto Rico's mountainous rural non-PRASA topography. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not operate in hurricane-prone tropical terrain. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Relies on flat-terrain groundwater rather than steep tropical surface reservoirs. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Puerto Rico Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Puerto Rico Department of Health (Departamento de Salud â€” Safe Drinking Water Program) | pipes & plants | revolving loan (repaid) | $13.25M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Enhanced coagulation, clarification & gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed reforestation, reservoir dredging & source protection | Annual federal EPA base capitalization ($3.84 M DWSRF + $9.41 M CWSRF = $13.25 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Puerto Rico Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Puerto Rico Department of Health (Departamento de Salud â€” Safe Drinking Water Program) | pipes & plants | revolving loan (repaid) | $57.34M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Enhanced coagulation, clarification & gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed reforestation, reservoir dredging & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $32.46 M CWSRF = $57.34 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Puerto Rico Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Puerto Rico Department of Health (Departamento de Salud â€” Safe Drinking Water Program) | pipes & plants | grant / settlement | $10.44M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $2.80 M CWSRF = $10.44 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| PRASA Customer Rates, EPA DWSRF/CWSRF & FEMA Recovery Grants | PRASA / AAA (196 Systems) & Rural Non-PRASA Community Systems (208 Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Enhanced coagulation, clarification & gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed reforestation, reservoir dredging & source protection | PRASA ratepayers and slow-disbursing federal FEMA/SRF/IIJA pots face a $6.4B 20-year backlog ($3.67B drinking water + $2.71B clean water) alongside chronic non-revenue water losses and 208 unfinanced rural non-PRASA systems. |

## Structural seams (where problems fall through)

### #1 worst SDWA health-violation rate in U.S. (59.2% of CWS): 201/208 non-PRASA systems & 58 San Juan IESWTR failures

- **Bodies involved:** Puerto Rico Department of Health (Departamento de Salud â€” Safe Drinking Water Program); U.S. EPA Region 2 (Federal Enforcement & PRASA Consent Decree); PRASA / AAA (196 Systems) & Rural Non-PRASA Community Systems (208 Systems)
- **Visible right now in:** San Juan Metro (PRASA Metropolitano), Ponce (PRASA Ponce Urbano), Aguadilla (PRASA), Mayaguez (PRASA)
- **Hazards affected:** Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5)
- **Scorecard measures:** Public water systems meeting every federal health standard; Separate public water systems; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** 239 of 404 active Puerto Rico CWS (59.2%) have 3-year health violations and 125 (30.9%) are EPA Serious Violators: 96.6% of rural non-PRASA community systems (201/208) fail federal health rules, while PRASA's flagship Metropolitano plant (1.08M) logged 58 IESWTR turbidity violations since 2020 (through Apr 2026) and Ponce logged 17.
- **Concrete Puerto Rico lever:** Dedicate 100%-forgivable federal IIJA/FEMA grants to interconnect or solar-microgrid-harden the 208 non-PRASA systems under regional circuit-rider operators, and tie PRASA capital disbursement to binding turbidity and generator-backup milestones.
- **Global benchmark contrast:** Singapore's PUB â€” a single tropical island public utility like PRASA â€” achieves 100% WHO tap compliance and 7.2% distribution losses.
- [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=PR&p_systyp=CWS&p_act=Y)

### 60.6% of tested Puerto Ricans (1.83M across 28 systems) exceed 2024 EPA PFAS MCLs

- **Bodies involved:** Puerto Rico Department of Health (Departamento de Salud â€” Safe Drinking Water Program); U.S. EPA Region 2 (Federal Enforcement & PRASA Consent Decree); PRASA / AAA (196 Systems) & Rural Non-PRASA Community Systems (208 Systems)
- **Visible right now in:** San Juan Metro (PRASA Metropolitano), Ponce (PRASA Ponce Urbano), Aguadilla (PRASA), Caguas Norte (PRASA)
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits
- **What drops through the seam:** EPA UCMR 5 found 28 of 99 tested Puerto Rico systems (1,832,897 residents, 60.6%) over 2024 EPA PFAS limits â€” including San Juan Metro (10.9 ppt PFOA, 7.8 ppt PFOS), Ponce Urbano (25.6 ppt PFOS, 16.7 ppt PFHxS, 5.1 ppt PFOA), Aguadilla (5.3 ppt PFOS), Caguas Norte (7.4 ppt PFOS), and Aibonito La Plata (46.7 ppt PFOS).
- **Concrete Puerto Rico lever:** Use BIL Emerging Contaminants grants and PFAS manufacturer settlement recoveries to add modular GAC/ion-exchange polishing at PRASA's 28 exceeding plants ahead of EPA's 2029 deadline.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal cap â€” 23x stricter than Ponce's 47.4 ppt combined PFOS+PFHxS+PFOA peak.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### 6â€“7 ppb tap lead in San Juan & Caguas + chronic pipe leaks & 369 L/day demand drain reservoir drought margins

- **Bodies involved:** Puerto Rico Department of Natural and Environmental Resources (DRNA); Puerto Rico Department of Health (Departamento de Salud â€” Safe Drinking Water Program); PRASA / AAA (196 Systems) & Rural Non-PRASA Community Systems (208 Systems)
- **Visible right now in:** Caguas Norte (PRASA), San Juan Metro (PRASA Metropolitano)
- **Hazards affected:** Lead
- **Scorecard measures:** Water used at home, per person per day; Treated water lost between the plant and the customer; Lead service lines still in the ground
- **What drops through the seam:** Even with only 218 projected buried lead/GRR lines statewide, Caguas Norte hit 7.0 ppb 90th-percentile tap lead (Jun 2026) and San Juan Metro logged 6.0 ppb (2016) â€” both above the Netherlands' 5 ppb cap â€” while aging leaky mains and 369 L/day demand leave island reservoirs exposed to El Nino drought rationing.
- **Concrete Puerto Rico lever:** Deploy active DMA pressure-management and leak-detection zones across PRASA's urban grid (cutting real losses from >50% toward <15%) while updating LCR sampling transparency and corrosion control across all major PRASA plants.
- **Global benchmark contrast:** The Netherlands caps tap lead at 5 ppb and holds non-revenue water to 6.5%; Singapore holds tropical island losses to 7.2% and home use to 141 L/day.
- [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/PR0005086/JSON)

## Notes and sources

**Puerto Rico Department of Health (Departamento de Salud â€” Safe Drinking Water Program)** (`pr_doh`) — Puerto Rico
  - Owns: Holds SDWA primacy over 464 active public water systems (404 community water systems: 196 PRASA networks plus 208 rural non-PRASA systems) and administers Puerto Rico's Drinking Water SRF.
  - Limit: Lacks staffing and capital authority to directly rebuild 208 chronically non-compliant rural non-PRASA mountain systems or repair Puerto Rico's electrical grid. [source](https://www.salud.gov.pr)

**U.S. EPA Region 2 (Federal Enforcement & PRASA Consent Decree)** (`pr_epa_r2`) — Puerto Rico
  - Owns: Enforces the federal Clean Water Act and Safe Drinking Water Act consent decrees over PRASA, oversees federal IIJA/FEMA drinking-water investments, and runs direct technical assistance for non-PRASA communities.
  - Limit: Cannot directly set PRASA customer tariffs or operate local rural treatment facilities. [source](https://www.epa.gov/aboutepa/epa-region-2)

**Puerto Rico Department of Natural and Environmental Resources (DRNA)** (`pr_drna`) — Puerto Rico
  - Owns: Manages surface-water and groundwater withdrawals, reservoir watershed protection, coastal water quality, and Clean Water Act permitting across all 78 municipios.
  - Limit: Does not enforce Safe Drinking Water Act tap compliance (Department of Health does) or run municipal water pipes. [source](https://drna.pr.gov)

**PRASA / AAA (196 Systems) & Rural Non-PRASA Community Systems (208 Systems)** (`local_utilities`) — Puerto Rico
  - Owns: PRASA (Autoridad de Acueductos y Alcantarillados) is a single territory-wide public water and sewer authority serving ~96% of Puerto Rico across 196 regional CWS (led by Metropolitano 1.08M, Mayaguez 152k, Aguadilla 125k, Ponce 114k), while 208 independent rural mountain committees run non-PRASA systems.
  - Limit: PRASA struggles with severe water-loss leaks, legacy debt/FOMB oversight, and fragile LUMA power supply; non-PRASA committees lack licensed operators, lab capacity, and capital reserves. [source](https://www.acueductospr.com)

**Israel Water Authority** (`israel_water_authority`) — Israel
  - Owns: Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations.
  - Limit: Operates with a stable national power grid and full cost-recovery tariffs. [source](https://documents1.worldbank.org/curated/en/657531504204943236/pdf/Water-management-in-Israel-key-innovations-and-lessons-learned-for-water-scarce-countries.pdf)

**Mekorot (Israel National Water Company)** (`israel_mekorot`) — Israel
  - Owns: National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations.
  - Limit: Operates bulk supply rather than local household service lines. [source](https://library.mevaker.gov.il/sites/DigitalLibrary/Documents/2024/2024.01-74A/EN/2024-74A-305-Water-Taagid-Taktzir-EN.pdf)

**PUB, Singapore's National Water Agency** (`singapore_pub`) — Singapore
  - Owns: Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs â€” achieving 100% WHO compliance and 7.2% leaks on a tropical island.
  - Limit: Operates in a high-income sovereign city-state without Puerto Rico's mountainous rural non-PRASA topography. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)

**10 Dutch Public Regional Drinking Water Companies (Vewin)** (`nl_drinking_water_companies`) — Netherlands
  - Owns: Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs.
  - Limit: Do not operate in hurricane-prone tropical terrain. [source](https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf)

**Human Environment and Transport Inspectorate (ILT, Netherlands)** (`nl_ilt`) — Netherlands
  - Owns: National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities.
  - Limit: Cannot directly remediate indoor private plumbing. [source](https://www.ilent.nl/documenten/drinkwater/drinkwater/rapporten/drinkwaterkwaliteit-2025)

**Danish Waterworks & National Groundwater Framework (DANVA / GEUS)** (`dk_waterworks_framework`) — Denmark
  - Owns: Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax.
  - Limit: Relies on flat-terrain groundwater rather than steep tropical surface reservoirs. [source](https://www.danva.dk/vandital)

**Puerto Rico Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`puerto_rico_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $13.25M/yr
  - Bottleneck: Annual federal EPA base capitalization ($3.84 M DWSRF + $9.41 M CWSRF = $13.25 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Puerto Rico Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`puerto_rico_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $57.34M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $32.46 M CWSRF = $57.34 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Puerto Rico Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`puerto_rico_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $10.44M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $2.80 M CWSRF = $10.44 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**PRASA Customer Rates, EPA DWSRF/CWSRF & FEMA Recovery Grants** (`pr_prasa_rates_fema_and_srf`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: PRASA ratepayers and slow-disbursing federal FEMA/SRF/IIJA pots face a $6.4B 20-year backlog ($3.67B drinking water + $2.71B clean water) alongside chronic non-revenue water losses and 208 unfinanced rural non-PRASA systems. [source](https://www.epa.gov/aboutepa/epa-region-2)
