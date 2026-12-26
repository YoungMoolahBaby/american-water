# Texas water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Texas's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**5 Texas bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Texas's EPA-surveyed infrastructure need ($80.1B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $80.1B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$4,005M/yr** ($80.1B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $63.61M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $382.9M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Texas vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Texas | Texas Commission on Environmental Quality (TCEQ) | regulator | Holds SDWA primacy over 7,190 active public water systems (4,631 community systems â€” #1 in U.S.), allocates surface-water rights, enforces drinking-water MCLs/boil-water notices, and tracks PFAS and arsenic compliance. | Cannot enforce SDWA limits on 1.32 million Texans on private domestic wells and does not control local groundwater pumping under Texas rule-of-capture law. |
| Texas | Texas Water Development Board (TWDB) | funder | Authors the 50-year Texas State Water Plan and administers DWSRF, CWSRF, SWIFT, and the voter-approved Texas Water Fund (backed by Nov 2025 Proposition 4 dedicating up to $1B/yr in sales tax revenue for 20 years starting Sept 2027). | Does not enforce drinking-water safety violations (TCEQ does) and cannot unilaterally consolidate insolvent small rural water utilities. |
| Texas | Public Utility Commission of Texas (PUCT) | regulator | Regulates rates, service territories (CCNs), and acquisitions for investor-owned water and sewer utilities operating across Texas. | Does not regulate rates of municipal water utilities (Houston, SAWS, Dallas, Austin, Fort Worth) and does not set drinking-water health standards. |
| Texas | Texas Groundwater Conservation Districts (~100 Local Districts) | regulator | Locally elected districts manage groundwater pumping rules, spacing, and aquifer depletion plans across regional basins under Texas's statutory rule-of-capture framework. | Fragmented county-level boundaries leave major shared aquifers unevenly regulated and do not enforce drinking-water tap quality. |
| Texas | Texas Municipal Utilities, Water Supply Corps & MUDs (4,631 Community Systems) | operator | Mega-city utilities (Houston 2.97M, SAWS 2.64M, Dallas 1.36M, Austin 1.12M, Fort Worth 956k) plus >4,600 Municipal Utility Districts (MUDs), water supply corporations, and small towns operate reservoirs, wells, and pipes. | Hundreds of tiny rural systems and under-capitalized private utilities lack scale to fix chronic arsenic, radium, DBP, and aging-main failures. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Texas Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Texas Commission on Environmental Quality (TCEQ) | pipes & plants | revolving loan (repaid) | $63.61M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($30.63 M DWSRF + $32.98 M CWSRF = $63.61 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Texas Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Texas Commission on Environmental Quality (TCEQ) | pipes & plants | revolving loan (repaid) | $312.2M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($198.43 M DWSRF + $113.73 M CWSRF = $312.16 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Texas Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Texas Commission on Environmental Quality (TCEQ) | pipes & plants | grant / settlement | $70.73M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($60.91 M DWSRF + $9.82 M CWSRF = $70.73 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Texas Utility Rates, TWDB SRF & Voter-Approved Prop 4 Texas Water Fund | Texas Municipal Utilities, Water Supply Corps & MUDs (4,631 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Voters approved Prop 4 (Nov 2025) dedicating up to $1B/yr in sales tax revenue to TWDB's Texas Water Fund starting Sept 2027 (funding active projects from SFY 2029), yet local ratepayers still confront an $80.1B 20-year backlog ($61.3B drinking water + $18.9B clean water) across 4,631 utilities. |

## Structural seams (where problems fall through)

### 8.42 million Texans (28.2% tested across 103 utilities) exceed EPA's 4 ppt PFAS MCLs

- **Bodies involved:** Texas Commission on Environmental Quality (TCEQ); Texas Water Development Board (TWDB); Texas Municipal Utilities, Water Supply Corps & MUDs (4,631 Community Systems)
- **Visible right now in:** Fort Worth, Dallas, Austin
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits; Public water systems meeting every federal health standard
- **What drops through the seam:** EPA UCMR 5 logged PFAS above federal MCLs in three of Texas's five largest cities: Fort Worth peaked at 25.8 ppt PFHxS / 8.3 ppt PFOA / 7.3 ppt PFOS, Dallas hit 6.3 ppt PFOA / 5.1 ppt PFOS, and Austin hit 4.8 ppt PFOS / 6.2 ppt PFHxS (plus El Paso at 8.5 ppt PFOS).
- **Concrete Texas lever:** Direct TWDB DWSRF Emerging Contaminants and Prop 4 Texas Water Fund dollars into regional GAC/IX builds (such as Fort Worth's South Holly WTP upgrade) and enforce industrial pretreatment PFAS limits.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across public drinking-water systems.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### 4,631 community systems (#1 most fragmented in U.S.) produce 315 health violators & 282 Serious Violators

- **Bodies involved:** Texas Commission on Environmental Quality (TCEQ); Texas Water Development Board (TWDB); Public Utility Commission of Texas (PUCT); Texas Municipal Utilities, Water Supply Corps & MUDs (4,631 Community Systems)
- **Visible right now in:** Houston, Austin, Fort Worth
- **Hazards affected:** Arsenic, Combined Radium (226 + 228), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5)
- **Scorecard measures:** Separate public water systems; Public water systems meeting every federal health standard; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** Texas leads the nation in both separate community water systems (4,631) and EPA Serious Violators (282), with 315 CWS (416k residents) failing health standardsâ€”heavily driven by rural arsenic, radium, and DBP violations plus extreme-weather plant outages (Houston May 2025 turbidity vio, Austin Feb 2022, Fort Worth Mar 2021).
- **Concrete Texas lever:** Tie Prop 4 Texas Water Fund grants to permanent consolidation of chronically failing small MUDs/WSCs and winterization/backup-power resilience standards.
- **Global benchmark contrast:** The Netherlands consolidated >200 utilities into 10 regional public companies achieving 99.83% compliance.
- [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=TX&p_systyp=CWS&p_act=Y)

### 143,988 projected lead/GRR service lines remain buried as Houston sits at 5.0 ppb lead

- **Bodies involved:** Texas Commission on Environmental Quality (TCEQ); Texas Water Development Board (TWDB); Texas Municipal Utilities, Water Supply Corps & MUDs (4,631 Community Systems)
- **Visible right now in:** Houston, Fort Worth, San Antonio (SAWS)
- **Hazards affected:** Lead
- **Scorecard measures:** Lead service lines still in the ground
- **What drops through the seam:** EPA's 2025 survey projects 6,116 lead + 137,872 GRR service lines across Texas, while Houston's 90th-percentile tap lead reached 5.0 ppb in Jun 2024 (at the Netherlands' 5 ppb cap) and Fort Worth peaked at 7.0 ppb in 2021.
- **Concrete Texas lever:** Target TWDB BIL LSLR principal forgiveness to full replacement of legacy GRR/lead lines in older Houston, DFW, and San Antonio neighborhoods ahead of EPA's 2037 deadline.
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb lead cap and eliminated nearly all buried lead service lines nationwide.
- [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx)

### 308 L/day home use (3.2x Denmark), rule-of-capture aquifer depletion & 1.32M private-well residents

- **Bodies involved:** Texas Water Development Board (TWDB); Texas Groundwater Conservation Districts (~100 Local Districts); Texas Commission on Environmental Quality (TCEQ)
- **Visible right now in:** San Antonio (SAWS), Austin, Dallas
- **Hazards affected:** Arsenic, Nitrate (as N)
- **Scorecard measures:** Water used at home, per person per day; People drinking from private wells; Treated water lost between the plant and the customer
- **What drops through the seam:** Rapid population growth collides with severe drought, Ogallala/Edwards/Trinity aquifer depletion, high distribution water losses, and 1.32M rural Texans on unregulated private wells.
- **Concrete Texas lever:** Pair Prop 4 New Water Supply funding with enforceable TWDB water-loss caps (<10%), expanded brackish desalination/potable reuse (building on SAWS and El Paso), and mandatory well testing at rural home sale.
- **Global benchmark contrast:** Israel reuses 87% of treated wastewater and Singapore holds home use to 141 L/day with 7.2% water loss.
- [source](https://doi.org/10.5066/F7TB15V5)

## Notes and sources

**Texas Commission on Environmental Quality (TCEQ)** (`tx_tceq`) — Texas
  - Owns: Holds SDWA primacy over 7,190 active public water systems (4,631 community systems â€” #1 in U.S.), allocates surface-water rights, enforces drinking-water MCLs/boil-water notices, and tracks PFAS and arsenic compliance.
  - Limit: Cannot enforce SDWA limits on 1.32 million Texans on private domestic wells and does not control local groundwater pumping under Texas rule-of-capture law. [source](https://www.tceq.texas.gov/drinkingwater)

**Texas Water Development Board (TWDB)** (`tx_twdb`) — Texas
  - Owns: Authors the 50-year Texas State Water Plan and administers DWSRF, CWSRF, SWIFT, and the voter-approved Texas Water Fund (backed by Nov 2025 Proposition 4 dedicating up to $1B/yr in sales tax revenue for 20 years starting Sept 2027).
  - Limit: Does not enforce drinking-water safety violations (TCEQ does) and cannot unilaterally consolidate insolvent small rural water utilities. [source](https://www.twdb.texas.gov/financial/programs/TWF/)

**Public Utility Commission of Texas (PUCT)** (`tx_puct`) — Texas
  - Owns: Regulates rates, service territories (CCNs), and acquisitions for investor-owned water and sewer utilities operating across Texas.
  - Limit: Does not regulate rates of municipal water utilities (Houston, SAWS, Dallas, Austin, Fort Worth) and does not set drinking-water health standards. [source](https://www.puc.texas.gov/industry/water/)

**Texas Groundwater Conservation Districts (~100 Local Districts)** (`tx_gcds`) — Texas
  - Owns: Locally elected districts manage groundwater pumping rules, spacing, and aquifer depletion plans across regional basins under Texas's statutory rule-of-capture framework.
  - Limit: Fragmented county-level boundaries leave major shared aquifers unevenly regulated and do not enforce drinking-water tap quality. [source](https://www.twdb.texas.gov/groundwater/conservation_districts/)

**Texas Municipal Utilities, Water Supply Corps & MUDs (4,631 Community Systems)** (`local_utilities`) — Texas
  - Owns: Mega-city utilities (Houston 2.97M, SAWS 2.64M, Dallas 1.36M, Austin 1.12M, Fort Worth 956k) plus >4,600 Municipal Utility Districts (MUDs), water supply corporations, and small towns operate reservoirs, wells, and pipes.
  - Limit: Hundreds of tiny rural systems and under-capitalized private utilities lack scale to fix chronic arsenic, radium, DBP, and aging-main failures. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=TX&p_systyp=CWS&p_act=Y)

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

**Texas Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`texas_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $63.61M/yr
  - Bottleneck: Annual federal EPA base capitalization ($30.63 M DWSRF + $32.98 M CWSRF = $63.61 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Texas Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`texas_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $312.2M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($198.43 M DWSRF + $113.73 M CWSRF = $312.16 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Texas Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`texas_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $70.73M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($60.91 M DWSRF + $9.82 M CWSRF = $70.73 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Texas Utility Rates, TWDB SRF & Voter-Approved Prop 4 Texas Water Fund** (`tx_local_rates_twdb_srf_prop4`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Voters approved Prop 4 (Nov 2025) dedicating up to $1B/yr in sales tax revenue to TWDB's Texas Water Fund starting Sept 2027 (funding active projects from SFY 2029), yet local ratepayers still confront an $80.1B 20-year backlog ($61.3B drinking water + $18.9B clean water) across 4,631 utilities. [source](https://www.twdb.texas.gov/financial/programs/TWF/)
