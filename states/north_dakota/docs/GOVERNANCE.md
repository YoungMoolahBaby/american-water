# North Dakota water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of North Dakota's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**4 North Dakota bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** North Dakota's EPA-surveyed infrastructure need ($5.8B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $5.8B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$290M/yr** ($5.8B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $7.38M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $45.79M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: North Dakota vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| North Dakota | North Dakota Department of Environmental Quality (NDDEQ â€” Division of Municipal Facilities) | regulator | Holds SDWA primacy over 407 active public water systems (317 community systems), enforces lead/copper and drinking-water compliance, and manages technical priority lists for DWSRF and CWSRF. | Cannot mandate testing on 46,353 North Dakotans on private domestic wells and does not build or allocate regional water supply pipelines (DWR/SWC does). |
| North Dakota | North Dakota Department of Water Resources & State Water Commission (DWR / SWC) | planner | Allocates surface-water and groundwater rights and leads state cost-share funding and construction for mega-regional pipelines (Southwest Pipeline Project, NAWS to Minot, Red River Valley Water Supply Project to Fargo/Grand Forks). | Does not hold SDWA enforcement primacy (NDDEQ does) or replace private household lead service lines. |
| North Dakota | North Dakota Public Finance Authority (PFA â€” Industrial Commission) | funder | Issues revenue bonds and administers below-market loans and BIL principal forgiveness for North Dakota's DWSRF and CWSRF programs in partnership with NDDEQ. | Does not set environmental standards or directly operate municipal water utilities. |
| North Dakota | North Dakota Municipal Utilities & Regional Rural Water Districts (317 Community Systems) | operator | Five urban systems (Fargo 121k, Bismarck 72k, Grand Forks 57k, Minot 49k, West Fargo 35k) serve 42% of residents alongside ~310 rural water districts and small Plains towns. | Sparse populations and extreme cold-climate freeze-thaw cycles inflate pipe replacement costs, leaving Minot (13.5 ppb) and Grand Forks (8.91 ppb) with stubborn lead levels. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| North Dakota Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | North Dakota Department of Environmental Quality (NDDEQ â€” Division of Municipal Facilities) | pipes & plants | revolving loan (repaid) | $7.38M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($3.84 M DWSRF + $3.54 M CWSRF = $7.38 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| North Dakota Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | North Dakota Department of Environmental Quality (NDDEQ â€” Division of Municipal Facilities) | pipes & plants | revolving loan (repaid) | $37.1M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $12.22 M CWSRF = $37.10 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| North Dakota Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | North Dakota Department of Environmental Quality (NDDEQ â€” Division of Municipal Facilities) | pipes & plants | grant / settlement | $8.69M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $1.05 M CWSRF = $8.69 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| North Dakota Utility Rates, NDDEQ/PFA SRF Loans & SWC Resources Trust Fund | North Dakota Municipal Utilities & Regional Rural Water Districts (317 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | North Dakota faces the highest per-capita 20-year water/sewer need in the contiguous U.S. ($7,256/resident â€” $5.8B total: $3.17B drinking water + $2.62B clean water) across 799k people, requiring oil-tax Resources Trust grants alongside PFA SRF loans. |

## Structural seams (where problems fall through)

### Minot (13.5 ppb, >2027 EPA 10 ppb bar) & Grand Forks (8.91 ppb) lead spikes across 10,050 lead/GRR pipes

- **Bodies involved:** North Dakota Department of Environmental Quality (NDDEQ â€” Division of Municipal Facilities); North Dakota Public Finance Authority (PFA â€” Industrial Commission); North Dakota Municipal Utilities & Regional Rural Water Districts (317 Community Systems)
- **Visible right now in:** Minot, Grand Forks, Bismarck, Fargo
- **Hazards affected:** Lead
- **Scorecard measures:** Lead service lines still in the ground
- **What drops through the seam:** EPA projects 9,272 lead + 778 GRR service lines across North Dakota; Minot rose to 13.5 ppb in 2024 (up from 10.8 ppb in 2021 â€” already over EPA's Nov 2027 10 ppb Action Level) and Grand Forks climbed to 8.91 ppb (failing Netherlands' 5 ppb cap).
- **Concrete North Dakota lever:** Dedicate NDDEQ/PFA BIL Lead Service Line Replacement principal forgiveness and Resources Trust cost-share grants to full public-plus-private removal in Minot and Grand Forks before 2027.
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb lead cap and eliminated nearly all buried lead service lines nationwide.
- [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/ND5100660/JSON)

### #1 highest per-capita water backlog in America ($7,256/person, $5.8B) driven by regional drought pipelines

- **Bodies involved:** North Dakota Department of Water Resources & State Water Commission (DWR / SWC); North Dakota Public Finance Authority (PFA â€” Industrial Commission); North Dakota Municipal Utilities & Regional Rural Water Districts (317 Community Systems)
- **Visible right now in:** Fargo, Grand Forks, Minot, West Fargo
- **Hazards affected:** Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5)
- **Scorecard measures:** Drinking water and wastewater work needed over 20 years; Separate public water systems
- **What drops through the seam:** North Dakota's $5.8B 20-year capital need equals $7,256 per resident â€” the steepest in the lower 48 â€” driven by multi-hundred-mile Missouri River drought-insurance pipelines (Red River Valley Water Supply & NAWS) and freeze-thaw pipe renewal.
- **Concrete North Dakota lever:** Pair state Resources Trust Fund oil-extraction grants with binding regional wholesale governance and full-cost depreciation reserves so long pipelines stay solvent long-term.
- **Global benchmark contrast:** Israel's Mekorot operates a national bulk carrier backed by uniform national tariffs and metering under a single Water Authority.
- [source](https://www.dwr.nd.gov/)

### 303 L/day household water use (3.1x Denmark) increases Red River & Missouri River drought exposure

- **Bodies involved:** North Dakota Department of Water Resources & State Water Commission (DWR / SWC); North Dakota Municipal Utilities & Regional Rural Water Districts (317 Community Systems)
- **Visible right now in:** Fargo, Bismarck, West Fargo
- **Hazards affected:** Total Trihalomethanes (TTHM)
- **Scorecard measures:** Water used at home, per person per day; Treated water lost between the plant and the customer
- **What drops through the seam:** North Dakota residential water use averages 303 L/person/day (80 GPCD), inflating peak summer treatment sizing for eastern cities vulnerable to multi-year Red River drought.
- **Concrete North Dakota lever:** Tie DWR regional pipeline cost-share grants to mandatory utility water-loss audits (<10%) and summer conservation tiers.
- **Global benchmark contrast:** Denmark holds residential use to 97 L/day and leaks to 6.9% via volumetric tariffs and a >10% water-loss penalty tax.
- [source](https://doi.org/10.5066/F7TB15V5)

### 46k rural private wells outside SDWA testing & preserving North Dakota's 0-exceedance PFAS record

- **Bodies involved:** North Dakota Department of Environmental Quality (NDDEQ â€” Division of Municipal Facilities); North Dakota Department of Water Resources & State Water Commission (DWR / SWC)
- **Visible right now in:** Bismarck, Minot
- **Hazards affected:** Nitrate (as N), Arsenic, PFOA (PFAS), PFOS (PFAS)
- **Scorecard measures:** People drinking from private wells; People served by water systems that tested above the federal PFAS limits; Public water systems meeting every federal health standard
- **What drops through the seam:** All 38 UCMR 5-tested North Dakota utilities posted zero regulated PFAS exceedances, yet 46,353 rural residents rely on unregulated domestic wells exposed to glacial-aquifer arsenic, high sulfate/TDS, and farm nitrate.
- **Concrete North Dakota lever:** Keep expanding rural regional water hookups to replace high-arsenic/nitrate private wells and maintain NDDEQ monitoring near military bases and airfields to preserve zero-PFAS taps.
- **Global benchmark contrast:** Denmark protects ~99% groundwater supplies through national aquifer mapping and recharge-zone controls.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

## Notes and sources

**North Dakota Department of Environmental Quality (NDDEQ â€” Division of Municipal Facilities)** (`nd_deq`) — North Dakota
  - Owns: Holds SDWA primacy over 407 active public water systems (317 community systems), enforces lead/copper and drinking-water compliance, and manages technical priority lists for DWSRF and CWSRF.
  - Limit: Cannot mandate testing on 46,353 North Dakotans on private domestic wells and does not build or allocate regional water supply pipelines (DWR/SWC does). [source](https://deq.nd.gov/MF/)

**North Dakota Department of Water Resources & State Water Commission (DWR / SWC)** (`nd_dwr`) — North Dakota
  - Owns: Allocates surface-water and groundwater rights and leads state cost-share funding and construction for mega-regional pipelines (Southwest Pipeline Project, NAWS to Minot, Red River Valley Water Supply Project to Fargo/Grand Forks).
  - Limit: Does not hold SDWA enforcement primacy (NDDEQ does) or replace private household lead service lines. [source](https://www.dwr.nd.gov/)

**North Dakota Public Finance Authority (PFA â€” Industrial Commission)** (`nd_pfa`) — North Dakota
  - Owns: Issues revenue bonds and administers below-market loans and BIL principal forgiveness for North Dakota's DWSRF and CWSRF programs in partnership with NDDEQ.
  - Limit: Does not set environmental standards or directly operate municipal water utilities. [source](https://www.nd.gov/pfa/)

**North Dakota Municipal Utilities & Regional Rural Water Districts (317 Community Systems)** (`local_utilities`) — North Dakota
  - Owns: Five urban systems (Fargo 121k, Bismarck 72k, Grand Forks 57k, Minot 49k, West Fargo 35k) serve 42% of residents alongside ~310 rural water districts and small Plains towns.
  - Limit: Sparse populations and extreme cold-climate freeze-thaw cycles inflate pipe replacement costs, leaving Minot (13.5 ppb) and Grand Forks (8.91 ppb) with stubborn lead levels. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=ND&p_systyp=CWS&p_act=Y)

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

**North Dakota Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`north_dakota_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $7.38M/yr
  - Bottleneck: Annual federal EPA base capitalization ($3.84 M DWSRF + $3.54 M CWSRF = $7.38 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**North Dakota Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`north_dakota_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $37.1M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $12.22 M CWSRF = $37.10 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**North Dakota Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`north_dakota_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $8.69M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $1.05 M CWSRF = $8.69 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**North Dakota Utility Rates, NDDEQ/PFA SRF Loans & SWC Resources Trust Fund** (`nd_local_rates_pfa_srf_and_resources_trust`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: North Dakota faces the highest per-capita 20-year water/sewer need in the contiguous U.S. ($7,256/resident â€” $5.8B total: $3.17B drinking water + $2.62B clean water) across 799k people, requiring oil-tax Resources Trust grants alongside PFA SRF loans. [source](https://www.nd.gov/pfa/)
