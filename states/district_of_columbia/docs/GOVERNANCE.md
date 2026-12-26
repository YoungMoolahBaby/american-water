# District of Columbia water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of District of Columbia's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**4 District of Columbia bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 3 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** District of Columbia's EPA-surveyed infrastructure need ($5.6B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $5.6B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$280M/yr** ($5.6B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $7.38M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $45.79M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: District of Columbia vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| District of Columbia | U.S. EPA Region 3 (Direct SDWA Primacy for D.C.) | regulator | Directly administers the federal Safe Drinking Water Act Public Water System Supervision Program in the District of Columbia (D.C. and Wyoming are the two U.S. jurisdictions without state/local SDWA primacy). | Does not operate treatment plants, own distribution pipes, or set local DC Water retail rates. |
| District of Columbia | U.S. Army Corps of Engineers — Washington Aqueduct | operator | Operates the Dalecarlia and McMillan Potomac River treatment plants, controlling disinfection (chloramines) and orthophosphate corrosion chemistry wholesale for DC Water, Arlington County, and Falls Church. | Does not own retail street mains, household lead service lines, or military base internal distribution networks. |
| District of Columbia | D.C. Department of Energy and Environment (DOEE) | regulator | Administers District Clean Water Act water-quality standards, stormwater/Anacostia River restoration, lead-filter/lead-reduction partnerships, and federal DWSRF/CWSRF pass-through grants. | Does not hold SDWA primacy (EPA Region 3 does) or operate Washington Aqueduct treatment plants. |
| District of Columbia | DC Water & Federal Consecutive Systems (4 Community Systems) | operator | DC Water distributes treated Potomac water to 632k residents, executes the Lead Free DC service-line replacement program, and operates the regional Blue Plains Advanced Wastewater Treatment Plant; separate DoD commands operate Joint Base Anacostia-Bolling (20.4k) and Washington Navy Yard (16.8k). | DC Water cannot unilaterally modify Washington Aqueduct wholesale treatment chemistry or enforce compliance inside DoD consecutive military distribution systems. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Operates a national grid rather than a single federal capital district. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loop—catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a sovereign city-state without federal-vs-municipal jurisdictional splits. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream transboundary river inflows. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Relies on deep groundwater rather than large interstate river intakes. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| District of Columbia Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | D.C. Department of Energy and Environment (DOEE) | pipes & plants | revolving loan (repaid) | $7.38M/yr | Full lead service line replacement (Lead Free DC); Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) & DBP precursor removal; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Potomac watershed & source protection | Annual federal EPA base capitalization ($3.84 M DWSRF + $3.54 M CWSRF = $7.38 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| District of Columbia Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | D.C. Department of Energy and Environment (DOEE) | pipes & plants | revolving loan (repaid) | $37.1M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement (Lead Free DC); Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) & DBP precursor removal; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Potomac watershed & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $12.22 M CWSRF = $37.10 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| District of Columbia Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | D.C. Department of Energy and Environment (DOEE) | pipes & plants | grant / settlement | $8.69M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) & DBP precursor removal; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $1.05 M CWSRF = $8.69 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| DC Water Retail Rates, Clean Rivers Impervious Fee & DOEE/EPA SRF | DC Water & Federal Consecutive Systems (4 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement (Lead Free DC); Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) & DBP precursor removal; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Potomac watershed & source protection | DC Water ratepayers carry the nation's #1 per-capita 20-year backlog ($8,073/resident: $3.36B drinking-water mains/lead pipes + $2.22B Clean Rivers CSO tunnels & sewers) while Congress restricts D.C. tax revenue tools. |

## Structural seams (where problems fall through)

### #1 per-capita backlog in U.S. ($8,073/person) & 18,978 remaining lead/GRR service lines (27.4/1k)

- **Bodies involved:** U.S. Army Corps of Engineers — Washington Aqueduct; D.C. Department of Energy and Environment (DOEE); DC Water & Federal Consecutive Systems (4 Community Systems)
- **Visible right now in:** Washington, D.C. (DC Water)
- **Hazards affected:** Lead
- **Scorecard measures:** Drinking water and wastewater work needed over 20 years; Lead service lines still in the ground
- **What drops through the seam:** EPA projects 18,978 remaining lead/GRR service lines in D.C. (27.4 per 1,000 residents) and $5.6B in 20-year water and sewer needs ($3.36B DWINSA + $2.22B CWNS = $8,073/resident, highest in the U.S.). While orthophosphate keeps DC Water tap lead at 2.0 ppb, every remaining lead pipe carries particulate release risk during construction.
- **Concrete District of Columbia lever:** Pair federal BIL Lead Service Line Replacement grants with block-by-block full public+private Lead Free DC replacement mandates and tenant-accessible replacement consent rules.
- **Global benchmark contrast:** The Netherlands maintains near-zero buried lead lines and enforces a 5 ppb statutory lead cap without chemical chloramine-corrosion balancing.
- [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx)

### Federal military consecutive systems drive D.C.'s SDWIS health violations & 85 ppb TTHM exceedances

- **Bodies involved:** U.S. EPA Region 3 (Direct SDWA Primacy for D.C.); U.S. Army Corps of Engineers — Washington Aqueduct; DC Water & Federal Consecutive Systems (4 Community Systems)
- **Visible right now in:** Joint Base Anacostia–Bolling, Washington Navy Yard (NSF)
- **Hazards affected:** Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5)
- **Scorecard measures:** Public water systems meeting every federal health standard; Separate public water systems
- **What drops through the seam:** Even though DC Water (632k) has 0 health violations since 2020, two DoD consecutive systems buying treated Potomac water logged 6 SDWIS health violations since 2021: Joint Base Anacostia-Bolling (20.4k, 3 SWTR violations & EPA Serious Violator) and Washington Navy Yard (16.8k, 2023 RTCR + Apr & Jul 2025 Stage 2 DBPR TTHM MCL exceedances up to 85 ppb).
- **Concrete District of Columbia lever:** Require EPA Region 3 and DoD base commands to fix distribution water-age stagnation, flushing/re-chlorination controls, and Potomac DBP precursor removal at Washington Aqueduct.
- **Global benchmark contrast:** Singapore's PUB operates treatment and distribution under one roof with 100% WHO compliance for ten straight years.
- [source](https://data.epa.gov/efservice/VIOLATION/PWSID/DC0000003/IS_HEALTH_BASED_IND/Y/JSON)

### 32.8% unbilled/non-revenue water loss & split USACE wholesale treatment vs. DC Water retail pipes

- **Bodies involved:** U.S. Army Corps of Engineers — Washington Aqueduct; D.C. Department of Energy and Environment (DOEE); DC Water & Federal Consecutive Systems (4 Community Systems)
- **Visible right now in:** Washington, D.C. (DC Water)
- **Hazards affected:** Lead, Total Trihalomethanes (TTHM)
- **Scorecard measures:** Treated water lost between the plant and the customer; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** DC Water's FY 2025 ACFR Exhibit 18 shows 36,758 MG treated water pumped vs. 24,691 MG billed (32.83% unbilled/non-revenue water, up from 27.6% in FY 2016) across 1,300 miles of aging distribution mains, while the U.S. Army Corps of Engineers' Washington Aqueduct owns and runs Potomac raw-water treatment separately from DC Water's retail distribution grid.
- **Concrete District of Columbia lever:** Pair DC Water's AWWA M36 digital-twin leak detection and AMI meter-to-cash remediation with unified Washington Aqueduct / DC Water capital governance and Secure the Source backup storage.
- **Global benchmark contrast:** The Netherlands (6.5% NRW) and Singapore PUB (7.2% distribution loss) integrate treatment and distribution under unified asset accountability.
- [source](https://www.dcwater.com/about-dc-water/finance)

## Notes and sources

**U.S. EPA Region 3 (Direct SDWA Primacy for D.C.)** (`dc_epa_r3`) — District of Columbia
  - Owns: Directly administers the federal Safe Drinking Water Act Public Water System Supervision Program in the District of Columbia (D.C. and Wyoming are the two U.S. jurisdictions without state/local SDWA primacy).
  - Limit: Does not operate treatment plants, own distribution pipes, or set local DC Water retail rates. [source](https://www.epa.gov/aboutepa/epa-region-3-mid-atlantic)

**U.S. Army Corps of Engineers — Washington Aqueduct** (`dc_washington_aqueduct`) — District of Columbia
  - Owns: Operates the Dalecarlia and McMillan Potomac River treatment plants, controlling disinfection (chloramines) and orthophosphate corrosion chemistry wholesale for DC Water, Arlington County, and Falls Church.
  - Limit: Does not own retail street mains, household lead service lines, or military base internal distribution networks. [source](https://www.nab.usace.army.mil/Missions/Washington-Aqueduct/)

**D.C. Department of Energy and Environment (DOEE)** (`dc_doee`) — District of Columbia
  - Owns: Administers District Clean Water Act water-quality standards, stormwater/Anacostia River restoration, lead-filter/lead-reduction partnerships, and federal DWSRF/CWSRF pass-through grants.
  - Limit: Does not hold SDWA primacy (EPA Region 3 does) or operate Washington Aqueduct treatment plants. [source](https://doee.dc.gov/)

**DC Water & Federal Consecutive Systems (4 Community Systems)** (`local_utilities`) — District of Columbia
  - Owns: DC Water distributes treated Potomac water to 632k residents, executes the Lead Free DC service-line replacement program, and operates the regional Blue Plains Advanced Wastewater Treatment Plant; separate DoD commands operate Joint Base Anacostia-Bolling (20.4k) and Washington Navy Yard (16.8k).
  - Limit: DC Water cannot unilaterally modify Washington Aqueduct wholesale treatment chemistry or enforce compliance inside DoD consecutive military distribution systems. [source](https://www.dcwater.com/)

**Israel Water Authority** (`israel_water_authority`) — Israel
  - Owns: Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations.
  - Limit: Operates a national grid rather than a single federal capital district. [source](https://documents1.worldbank.org/curated/en/657531504204943236/pdf/Water-management-in-Israel-key-innovations-and-lessons-learned-for-water-scarce-countries.pdf)

**Mekorot (Israel National Water Company)** (`israel_mekorot`) — Israel
  - Owns: National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations.
  - Limit: Operates bulk supply rather than local household service lines. [source](https://library.mevaker.gov.il/sites/DigitalLibrary/Documents/2024/2024.01-74A/EN/2024-74A-305-Water-Taagid-Taktzir-EN.pdf)

**PUB, Singapore's National Water Agency** (`singapore_pub`) — Singapore
  - Owns: Single national statutory board running the entire water loop—catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs.
  - Limit: Operates in a sovereign city-state without federal-vs-municipal jurisdictional splits. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)

**10 Dutch Public Regional Drinking Water Companies (Vewin)** (`nl_drinking_water_companies`) — Netherlands
  - Owns: Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs.
  - Limit: Do not directly regulate upstream transboundary river inflows. [source](https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf)

**Human Environment and Transport Inspectorate (ILT, Netherlands)** (`nl_ilt`) — Netherlands
  - Owns: National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities.
  - Limit: Cannot directly remediate indoor private plumbing. [source](https://www.ilent.nl/documenten/drinkwater/drinkwater/rapporten/drinkwaterkwaliteit-2025)

**Danish Waterworks & National Groundwater Framework (DANVA / GEUS)** (`dk_waterworks_framework`) — Denmark
  - Owns: Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax.
  - Limit: Relies on deep groundwater rather than large interstate river intakes. [source](https://www.danva.dk/vandital)

**District of Columbia Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`district_of_columbia_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $7.38M/yr
  - Bottleneck: Annual federal EPA base capitalization ($3.84 M DWSRF + $3.54 M CWSRF = $7.38 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**District of Columbia Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`district_of_columbia_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $37.1M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $12.22 M CWSRF = $37.10 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**District of Columbia Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`district_of_columbia_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $8.69M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $1.05 M CWSRF = $8.69 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**DC Water Retail Rates, Clean Rivers Impervious Fee & DOEE/EPA SRF** (`dc_water_rates_and_doee_srf`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: DC Water ratepayers carry the nation's #1 per-capita 20-year backlog ($8,073/resident: $3.36B drinking-water mains/lead pipes + $2.22B Clean Rivers CSO tunnels & sewers) while Congress restricts D.C. tax revenue tools. [source](https://www.dcwater.com/)
