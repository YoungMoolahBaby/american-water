# Nevada water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Nevada's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**5 Nevada bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Nevada's EPA-surveyed infrastructure need ($6.9B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $6.9B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$345M/yr** ($6.9B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $7.53M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $47M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Nevada vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Nevada | Nevada Division of Environmental Protection (NDEP â€” Bureau of Safe Drinking Water & OFA) | regulator | Holds SDWA primacy over 669 active public water systems (228 community systems), enforces drinking-water health standards, and administers Nevada's DWSRF and CWSRF through the Office of Financial Assistance. | Cannot enforce SDWA testing on 192,557 Nevadans on private domestic wells and does not allocate surface-water or groundwater rights (State Engineer does). |
| Nevada | Nevada Division of Water Resources (Office of the State Engineer) | regulator | Allocates surface-water and groundwater appropriation permits across Nevada's arid basins, adjudicates water rights, and monitors over-pumped rural aquifers. | Does not regulate drinking-water treatment compliance (NDEP does) or operate regional treatment plants. |
| Nevada | Southern Nevada Water Authority (SNWA) | operator | Regional wholesale cooperative formed by seven southern Nevada agencies (including LVVWD, North Las Vegas, and Henderson) managing Lake Mead Colorado River intakes, regional treatment, near-100% indoor return-flow recycling, and aggressive turf bans. | Jurisdiction covers Clark County / southern Nevada only; does not supply northern Nevada (Reno/TMWA, Elko) or distressed rural desert utilities. |
| Nevada | Public Utilities Commission of Nevada (PUCN) | regulator | Regulates rates, service territories, and capital recovery for private investor-owned water utilities in Nevada (including Great Basin Water Co.). | Does not regulate public agencies such as LVVWD, SNWA, TMWA, North Las Vegas, Henderson, or Elko. |
| Nevada | Nevada Regional Authorities, Municipal Utilities & Rural Systems (228 Community Systems) | operator | Five utilities (LVVWD 1.54M, TMWA Reno 442k, North Las Vegas 377k, Henderson 337k, Elko 23k) serve 83% of Nevadans, alongside ~220 small desert towns, mobile-home parks, and GIDs. | Small isolated desert utilities lack the ratepayer base to fund arsenic, nitrate, and PFAS treatment, producing 26 health-violating CWS and 19 EPA Serious Violators. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Nevada Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Nevada Division of Environmental Protection (NDEP â€” Bureau of Safe Drinking Water & OFA) | pipes & plants | revolving loan (repaid) | $7.53M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($3.98 M DWSRF + $3.54 M CWSRF = $7.53 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Nevada Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Nevada Division of Environmental Protection (NDEP â€” Bureau of Safe Drinking Water & OFA) | pipes & plants | revolving loan (repaid) | $38.02M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($25.80 M DWSRF + $12.22 M CWSRF = $38.02 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Nevada Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Nevada Division of Environmental Protection (NDEP â€” Bureau of Safe Drinking Water & OFA) | pipes & plants | grant / settlement | $8.98M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.92 M DWSRF + $1.05 M CWSRF = $8.98 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Nevada Utility Rates, SNWA Regional Financing & NDEP DWSRF/CWSRF | Nevada Regional Authorities, Municipal Utilities & Rural Systems (228 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers carry most of Nevada's $6.9B 20-year water and wastewater backlog ($6.42B drinking water + $531M clean water), leaving rural arsenic/nitrate towns and northern Nevada PFAS upgrades dependent on NDEP BIL principal forgiveness. |

## Structural seams (where problems fall through)

### Northern Nevada PFAS plumes in Reno/Sparks (TMWA 20.0/15.0/5.5 ppt) & Elko (46.0/29.0/5.9 ppt) affect 488k residents

- **Bodies involved:** Nevada Division of Environmental Protection (NDEP â€” Bureau of Safe Drinking Water & OFA); Nevada Regional Authorities, Municipal Utilities & Rural Systems (228 Community Systems)
- **Visible right now in:** Reno / Sparks (TMWA), Elko
- **Hazards affected:** PFOS (PFAS), PFHxS (PFAS), PFOA (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits
- **What drops through the seam:** EPA UCMR 5 found 3 of 59 tested Nevada utilities (488,064 residents, 16.0%) above 2024 EPA PFAS MCLs â€” almost entirely TMWA Reno/Sparks (442k: 20.0 ppt PFOS, 15.0 ppt PFHxS, 5.5 ppt PFOA), Elko (23k: 46.0 ppt PFOS, 29.0 ppt PFHxS, 5.9 ppt PFOA), and Fernley (23k: 5.6 ppt PFOS).
- **Concrete Nevada lever:** Direct NDEP BIL Emerging Contaminants principal-forgiveness grants to Elko, Fernley, and TMWA wellhead treatment and pursue polluter-pays recovery from airfield/industrial AFFF sources.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across public groundwater supplies.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### 12.3% of Nevada CWS (26 utilities) & 19 Serious Violators fail health standards outside metro grids

- **Bodies involved:** Nevada Division of Environmental Protection (NDEP â€” Bureau of Safe Drinking Water & OFA); Public Utilities Commission of Nevada (PUCN); Nevada Regional Authorities, Municipal Utilities & Rural Systems (228 Community Systems)
- **Visible right now in:** Elko, Reno / Sparks (TMWA)
- **Hazards affected:** Arsenic, Nitrate (as N)
- **Scorecard measures:** Public water systems meeting every federal health standard; Separate public water systems; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** While SNWA's regional grid delivers zero-violation water to 2.25M Clark County residents, 26 of 211 active Nevada CWS (12.3%, 16,029 residents) recorded 3-year health violations â€” largely small rural desert groundwater systems battling naturally occurring arsenic and nitrate.
- **Concrete Nevada lever:** Extend regional circuit-rider operations, shared brine/RO treatment, and NDEP grant-funded consolidation to distressed rural General Improvement Districts and small desert towns.
- **Global benchmark contrast:** The Netherlands consolidated >200 utilities into 10 regional public companies achieving 99.83% compliance.
- [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=NV&p_systyp=CWS&p_act=Y)

### Colorado River / Lake Mead shortage & 463 L/day residential demand test arid-state resilience

- **Bodies involved:** Southern Nevada Water Authority (SNWA); Nevada Division of Water Resources (Office of the State Engineer); Nevada Regional Authorities, Municipal Utilities & Rural Systems (228 Community Systems)
- **Visible right now in:** Las Vegas (LVVWD), North Las Vegas, Henderson
- **Hazards affected:** Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5)
- **Scorecard measures:** Water used at home, per person per day; Treated wastewater that is used again; Supply that does not depend on the weather
- **What drops through the seam:** Southern Nevada depends on Lake Mead for ~90% of supply; despite SNWA's deep low-lake pumping station, turf bans, and near-100% indoor return-flow recycling, USGS statewide residential use (463 L/day) remains 3.3x Singapore's 141 L/day benchmark.
- **Concrete Nevada lever:** Expand SNWA-style non-functional turf removal, evaporative-cooling limits, and tiered conservation pricing statewide (including northern Nevada and rural basins) while scaling direct/indirect potable reuse.
- **Global benchmark contrast:** Israel reuses 87% of treated wastewater and Singapore holds urban household demand to 141 L/day.
- [source](https://www.snwa.com/)

### Over-appropriated desert groundwater basins & 193k residents on unregulated private domestic wells

- **Bodies involved:** Nevada Division of Water Resources (Office of the State Engineer); Nevada Division of Environmental Protection (NDEP â€” Bureau of Safe Drinking Water & OFA)
- **Visible right now in:** Reno / Sparks (TMWA), Elko
- **Hazards affected:** Arsenic, Nitrate (as N)
- **Scorecard measures:** People drinking from private wells
- **What drops through the seam:** 192,557 Nevadans rely on private domestic wells outside SDWA testing in desert basins where naturally occurring arsenic is widespread and groundwater rights exceed perennial recharge.
- **Concrete Nevada lever:** Pair NDWR critical-management-area pumping limits with NDEP/county arsenic testing vouchers and point-of-use RO rebates for rural private-well households.
- **Global benchmark contrast:** Israel meters all aquifer withdrawals under a single national Water Authority, while Denmark maps aquifers nationwide.
- [source](https://water.nv.gov/)

## Notes and sources

**Nevada Division of Environmental Protection (NDEP â€” Bureau of Safe Drinking Water & OFA)** (`nv_ndep`) — Nevada
  - Owns: Holds SDWA primacy over 669 active public water systems (228 community systems), enforces drinking-water health standards, and administers Nevada's DWSRF and CWSRF through the Office of Financial Assistance.
  - Limit: Cannot enforce SDWA testing on 192,557 Nevadans on private domestic wells and does not allocate surface-water or groundwater rights (State Engineer does). [source](https://ndep.nv.gov/water/drinking-water)

**Nevada Division of Water Resources (Office of the State Engineer)** (`nv_ndwr`) — Nevada
  - Owns: Allocates surface-water and groundwater appropriation permits across Nevada's arid basins, adjudicates water rights, and monitors over-pumped rural aquifers.
  - Limit: Does not regulate drinking-water treatment compliance (NDEP does) or operate regional treatment plants. [source](https://water.nv.gov/)

**Southern Nevada Water Authority (SNWA)** (`nv_snwa`) — Nevada
  - Owns: Regional wholesale cooperative formed by seven southern Nevada agencies (including LVVWD, North Las Vegas, and Henderson) managing Lake Mead Colorado River intakes, regional treatment, near-100% indoor return-flow recycling, and aggressive turf bans.
  - Limit: Jurisdiction covers Clark County / southern Nevada only; does not supply northern Nevada (Reno/TMWA, Elko) or distressed rural desert utilities. [source](https://www.snwa.com/)

**Public Utilities Commission of Nevada (PUCN)** (`nv_pucn`) — Nevada
  - Owns: Regulates rates, service territories, and capital recovery for private investor-owned water utilities in Nevada (including Great Basin Water Co.).
  - Limit: Does not regulate public agencies such as LVVWD, SNWA, TMWA, North Las Vegas, Henderson, or Elko. [source](https://puc.nv.gov/)

**Nevada Regional Authorities, Municipal Utilities & Rural Systems (228 Community Systems)** (`local_utilities`) — Nevada
  - Owns: Five utilities (LVVWD 1.54M, TMWA Reno 442k, North Las Vegas 377k, Henderson 337k, Elko 23k) serve 83% of Nevadans, alongside ~220 small desert towns, mobile-home parks, and GIDs.
  - Limit: Small isolated desert utilities lack the ratepayer base to fund arsenic, nitrate, and PFAS treatment, producing 26 health-violating CWS and 19 EPA Serious Violators. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=NV&p_systyp=CWS&p_act=Y)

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

**Nevada Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`nevada_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $7.53M/yr
  - Bottleneck: Annual federal EPA base capitalization ($3.98 M DWSRF + $3.54 M CWSRF = $7.53 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Nevada Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`nevada_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $38.02M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($25.80 M DWSRF + $12.22 M CWSRF = $38.02 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Nevada Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`nevada_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $8.98M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.92 M DWSRF + $1.05 M CWSRF = $8.98 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Nevada Utility Rates, SNWA Regional Financing & NDEP DWSRF/CWSRF** (`nv_local_rates_and_ndep_srf`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers carry most of Nevada's $6.9B 20-year water and wastewater backlog ($6.42B drinking water + $531M clean water), leaving rural arsenic/nitrate towns and northern Nevada PFAS upgrades dependent on NDEP BIL principal forgiveness. [source](https://ndep.nv.gov/water/financing-infrastructure/state-revolving-fund-loans)
