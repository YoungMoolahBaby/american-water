# Massachusetts water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Massachusetts's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**5 Massachusetts bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Massachusetts's EPA-surveyed infrastructure need ($36.9B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $36.9B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$1,845M/yr** ($36.9B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $32.74M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $161.6M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Massachusetts vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Massachusetts | Massachusetts Department of Environmental Protection (MassDEP) | regulator | Holds Safe Drinking Water Act primacy over 1,849 active public water systems (529 community systems), enforces Massachusetts' 2020 binding 20 ppt PFAS6 MCL, and prioritizes DWSRF treatment and lead-replacement projects. | Cannot enforce public drinking-water MCLs on private domestic wells serving 616k rural residents and relies on local boards of health for private-well standards. |
| Massachusetts | Massachusetts Clean Water Trust (DWSRF / CWSRF) | funder | Partners with MassDEP to issue 0%-interest PFAS remediation loans, 2% DWSRF/CWSRF loans, and principal-forgiveness grants for disadvantaged Massachusetts communities. | Provides largely repayable SRF financing rather than recurring grants sized to Massachusetts' $36.9B ($5,158/person) 20-year water and wastewater backlog. |
| Massachusetts | Massachusetts Water Resources Authority (MWRA) | operator | Regional wholesale water and sewer authority delivering protected Quabbin and Wachusett Reservoir water (non-detect PFAS) to 53 Greater Boston member communities serving ~2.58 million residents. | Wholesales water to municipal distribution grids (like Boston Water & Sewer Commission) and cannot directly replace private household lead service lines without local/homeowner participation. |
| Massachusetts | Massachusetts Department of Public Utilities (MA DPU) | regulator | Regulates rates, service territories, and capital cost recovery for investor-owned water utilities operating in Massachusetts. | Does not regulate rates of municipal utilities (Boston, Worcester, Springfield, Lowell, Cambridge) or MWRA and does not set drinking-water health standards. |
| Massachusetts | Massachusetts Municipal & Local Public Water Systems (529 Community Systems) | operator | Municipal water departments (Boston BWSC 676k, Worcester 207k, Springfield 169k, Lowell 120k, Cambridge 118k) and suburban town districts run local distribution pipes, lead-line replacement, and non-MWRA treatment plants. | Non-MWRA towns tapping local glacial aquifers and the Merrimack/Charles/Concord rivers face steep standalone PFAS and disinfection-byproduct treatment costs. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Massachusetts Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Massachusetts Department of Environmental Protection (MassDEP) | pipes & plants | revolving loan (repaid) | $32.74M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($8.25 M DWSRF + $24.50 M CWSRF = $32.74 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Massachusetts Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Massachusetts Department of Environmental Protection (MassDEP) | pipes & plants | revolving loan (repaid) | $137.9M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($53.44 M DWSRF + $84.48 M CWSRF = $137.92 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Massachusetts Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Massachusetts Department of Environmental Protection (MassDEP) | pipes & plants | grant / settlement | $23.7M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($16.40 M DWSRF + $7.29 M CWSRF = $23.70 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Massachusetts Utility Rates, MWRA Assessments & Clean Water Trust Loans | Massachusetts Municipal & Local Public Water Systems (529 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers and repayable Clean Water Trust SRF loans carry most of Massachusetts' $36.9B 20-year backlog ($5,158/resident), spanning Boston/older-city lead lines, Springfield's DBP plant upgrades, and 106 PFAS-impacted non-MWRA utilities. |

## Structural seams (where problems fall through)

### 106 Massachusetts utilities (2.21M people, 31.0% tested) face the cliff from MassDEP's 20 ppt PFAS6 to EPA's 4 ppt

- **Bodies involved:** Massachusetts Department of Environmental Protection (MassDEP); Massachusetts Clean Water Trust (DWSRF / CWSRF); Massachusetts Water Resources Authority (MWRA); Massachusetts Municipal & Local Public Water Systems (529 Community Systems)
- **Visible right now in:** Cambridge, Lowell, Boston (BWSC / MWRA)
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits; Public water systems meeting every federal health standard
- **What drops through the seam:** While MWRA's Quabbin/Wachusett reservoirs keep Boston non-detect, 106 mostly local-well and river communities â€” including Cambridge (4.8 ppt PFOA) and Lowell (4.6 ppt PFOA) â€” passed MassDEP's 2020 20 ppt PFAS6 MCL yet exceed EPA's 2024 4 ppt federal limits.
- **Concrete Massachusetts lever:** Expand Clean Water Trust 0%-interest PFAS loans and extend MWRA regional wholesale interconnections to PFAS-impacted MetroWest and South Shore towns where bulk hookups beat standalone plants.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across all public water systems.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### Boston spiked to 22.5 ppb lead (Dec 2025) and Cambridge sits at 8.0 ppb despite clean regional source water

- **Bodies involved:** Massachusetts Department of Environmental Protection (MassDEP); Massachusetts Clean Water Trust (DWSRF / CWSRF); Massachusetts Water Resources Authority (MWRA); Massachusetts Municipal & Local Public Water Systems (529 Community Systems)
- **Visible right now in:** Boston (BWSC / MWRA), Cambridge, Worcester
- **Hazards affected:** Lead
- **Scorecard measures:** Lead service lines still in the ground; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** Boston's 90th-percentile tap lead breached EPA's 15 ppb federal action level at 22.5 ppb in Dec 2025 before dropping to 5.8 ppb in Jun 2026 (still failing the Dutch 5 ppb cap), while Cambridge sits at 8.0 ppb and 51,506 lead/GRR lines remain buried statewide.
- **Concrete Massachusetts lever:** Pair MWRA's zero-interest lead-loan program and Clean Water Trust BIL LSLR funds with mandatory no-cost private-side replacement ordinances across Greater Boston and Gateway Cities.
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb lead cap and eliminated nearly all lead service lines across 10 consolidated regional utilities.
- [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/MA3035000/JSON)

### $36.9B 20-year backlog ($5,158/resident) leaves Gateway Cities like Springfield in chronic HAA5 non-compliance

- **Bodies involved:** Massachusetts Department of Environmental Protection (MassDEP); Massachusetts Clean Water Trust (DWSRF / CWSRF); Massachusetts Municipal & Local Public Water Systems (529 Community Systems)
- **Visible right now in:** Springfield, Lowell
- **Hazards affected:** Haloacetic Acids (HAA5), Total Trihalomethanes (TTHM)
- **Scorecard measures:** Drinking water and wastewater work needed over 20 years; Public water systems meeting every federal health standard; Separate public water systems
- **What drops through the seam:** Springfield (169k residents) is flagged as an EPA Serious Violator after posting three consecutive Haloacetic Acids (HAA5) MCL violations in Oct 2025, Jan 2026, and Apr 2026 while building a new West Parish filtration plant under a $5,158/person statewide capital backlog.
- **Concrete Massachusetts lever:** Target Clean Water Trust principal-forgiveness grants to environmental-justice Gateway Cities for advanced filtration and CSO elimination.
- **Global benchmark contrast:** The Netherlands delivers chlorine-free water across 10 regional utilities, eliminating chlorinated disinfection byproducts (HAA5/TTHM) at the tap.
- [source](https://data.epa.gov/efservice/VIOLATION/PWSID/MA1281000/IS_HEALTH_BASED_IND/Y/JSON)

### 615,948 rural and suburban Massachusetts residents (8.6%) drink from private wells under patchwork local boards

- **Bodies involved:** Massachusetts Department of Environmental Protection (MassDEP)
- **Visible right now in:** Worcester, Springfield
- **Hazards affected:** Arsenic, PFOA (PFAS), PFOS (PFAS), Nitrate (as N)
- **Scorecard measures:** People drinking from private wells
- **What drops through the seam:** Private domestic wells in Central/Western Massachusetts and Cape Cod fall under 351 separate municipal boards of health with no uniform statewide testing mandate for bedrock arsenic, radon, or PFAS.
- **Concrete Massachusetts lever:** Adopt a uniform statewide private-well testing requirement at property transfer and sustain MassDEP's free private-well PFAS sampling and point-of-use treatment grant program.
- **Global benchmark contrast:** Singapore and the Netherlands connect >99.9% of households to continuously audited public networks.
- [source](https://doi.org/10.5066/F7TB15V5)

## Notes and sources

**Massachusetts Department of Environmental Protection (MassDEP)** (`massdep`) — Massachusetts
  - Owns: Holds Safe Drinking Water Act primacy over 1,849 active public water systems (529 community systems), enforces Massachusetts' 2020 binding 20 ppt PFAS6 MCL, and prioritizes DWSRF treatment and lead-replacement projects.
  - Limit: Cannot enforce public drinking-water MCLs on private domestic wells serving 616k rural residents and relies on local boards of health for private-well standards. [source](https://www.mass.gov/orgs/massachusetts-department-of-environmental-protection)

**Massachusetts Clean Water Trust (DWSRF / CWSRF)** (`mass_cwt`) — Massachusetts
  - Owns: Partners with MassDEP to issue 0%-interest PFAS remediation loans, 2% DWSRF/CWSRF loans, and principal-forgiveness grants for disadvantaged Massachusetts communities.
  - Limit: Provides largely repayable SRF financing rather than recurring grants sized to Massachusetts' $36.9B ($5,158/person) 20-year water and wastewater backlog. [source](https://www.mass.gov/orgs/the-massachusetts-clean-water-trust)

**Massachusetts Water Resources Authority (MWRA)** (`mwra`) — Massachusetts
  - Owns: Regional wholesale water and sewer authority delivering protected Quabbin and Wachusett Reservoir water (non-detect PFAS) to 53 Greater Boston member communities serving ~2.58 million residents.
  - Limit: Wholesales water to municipal distribution grids (like Boston Water & Sewer Commission) and cannot directly replace private household lead service lines without local/homeowner participation. [source](https://www.mwra.com/)

**Massachusetts Department of Public Utilities (MA DPU)** (`ma_dpu`) — Massachusetts
  - Owns: Regulates rates, service territories, and capital cost recovery for investor-owned water utilities operating in Massachusetts.
  - Limit: Does not regulate rates of municipal utilities (Boston, Worcester, Springfield, Lowell, Cambridge) or MWRA and does not set drinking-water health standards. [source](https://www.mass.gov/orgs/department-of-public-utilities)

**Massachusetts Municipal & Local Public Water Systems (529 Community Systems)** (`local_utilities`) — Massachusetts
  - Owns: Municipal water departments (Boston BWSC 676k, Worcester 207k, Springfield 169k, Lowell 120k, Cambridge 118k) and suburban town districts run local distribution pipes, lead-line replacement, and non-MWRA treatment plants.
  - Limit: Non-MWRA towns tapping local glacial aquifers and the Merrimack/Charles/Concord rivers face steep standalone PFAS and disinfection-byproduct treatment costs. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=MA&p_systyp=CWS&p_act=Y)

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

**Massachusetts Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`massachusetts_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $32.74M/yr
  - Bottleneck: Annual federal EPA base capitalization ($8.25 M DWSRF + $24.50 M CWSRF = $32.74 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Massachusetts Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`massachusetts_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $137.9M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($53.44 M DWSRF + $84.48 M CWSRF = $137.92 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Massachusetts Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`massachusetts_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $23.7M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($16.40 M DWSRF + $7.29 M CWSRF = $23.70 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Massachusetts Utility Rates, MWRA Assessments & Clean Water Trust Loans** (`ma_local_rates_and_cwt`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers and repayable Clean Water Trust SRF loans carry most of Massachusetts' $36.9B 20-year backlog ($5,158/resident), spanning Boston/older-city lead lines, Springfield's DBP plant upgrades, and 106 PFAS-impacted non-MWRA utilities. [source](https://www.mass.gov/orgs/the-massachusetts-clean-water-trust)
