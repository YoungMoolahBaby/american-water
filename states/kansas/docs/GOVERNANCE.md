# Kansas water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Kansas's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**5 Kansas bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Kansas's EPA-surveyed infrastructure need ($11.3B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $11.3B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$565M/yr** ($11.3B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $10.8M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $60.68M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Kansas vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Kansas | Kansas Department of Health and Environment (KDHE â€” Bureau of Water) | regulator | Holds SDWA primacy over 1,032 active public water systems (853 community systems), administers the Kansas Public Water Supply Loan Fund (DWSRF) and Clean Water SRF, and oversees lead service line inventories and PFAS monitoring. | Cannot enforce SDWA limits on 149,282 Kansans on private domestic wells and does not allocate agricultural irrigation pumping from the Ogallala Aquifer. |
| Kansas | Kansas Water Office (KWO) | funder | Coordinates the Kansas State Water Plan, reservoir sedimentation management, and state water-plan fund investments across river basins and drought-stressed regions. | Does not enforce drinking-water health standards (KDHE does) and relies on legislative State Water Plan appropriations. |
| Kansas | Kansas Dept. of Agriculture â€” Division of Water Resources (KDA-DWR) | regulator | Administers water-right appropriations, interstate river compacts, and oversight of five regional Groundwater Management Districts (GMDs) over the depleting Ogallala / High Plains Aquifer. | Does not regulate public drinking-water treatment compliance or utility rate structures. |
| Kansas | Kansas Corporation Commission (KCC) | regulator | Regulates rates and service standards for investor-owned water utilities operating in Kansas. | Does not regulate municipal water systems or rural water districts (WaterOne, Wichita, KCK BPU, Topeka), which serve almost all Kansans. |
| Kansas | Kansas Municipal Utilities & Rural Water Districts (853 Community Systems) | operator | Major metro utilities (WaterOne 490k, Wichita 396k, KCK BPU 153k, Topeka 126k) and ~845 smaller towns and rural water districts operate river intakes, reservoirs, wells, and distribution mains. | Hundreds of tiny rural systems face nitrate, arsenic, radium, and lead-inventory compliance hurdles (41 EPA Serious Violators) without regional consolidation. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Kansas Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Kansas Department of Health and Environment (KDHE â€” Bureau of Water) | pipes & plants | revolving loan (repaid) | $10.8M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($4.28 M DWSRF + $6.51 M CWSRF = $10.80 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Kansas Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Kansas Department of Health and Environment (KDHE â€” Bureau of Water) | pipes & plants | revolving loan (repaid) | $50.22M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($27.76 M DWSRF + $22.46 M CWSRF = $50.22 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Kansas Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Kansas Department of Health and Environment (KDHE â€” Bureau of Water) | pipes & plants | grant / settlement | $10.46M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($8.52 M DWSRF + $1.94 M CWSRF = $10.46 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Kansas Utility Rates, KDHE KPWSLF/DWSRF & State Water Plan Fund | Kansas Municipal Utilities & Rural Water Districts (853 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers and repayable KDHE SRF loans carry most of Kansas's $11.3B 20-year water and wastewater backlog ($3,795/resident â€” $7.04B drinking water + $4.24B clean water), including replacing 97,421 lead/GRR pipes. |

## Structural seams (where problems fall through)

### 97,421 lead/GRR pipes (32.7 per 1,000) push KC-metro utilities (KCK 7.5 ppb; WaterOne 6.48 ppb) over Dutch 5 ppb cap

- **Bodies involved:** Kansas Department of Health and Environment (KDHE â€” Bureau of Water); Kansas Municipal Utilities & Rural Water Districts (853 Community Systems)
- **Visible right now in:** Kansas City, KS (BPU), Johnson County (WaterOne), Wichita
- **Hazards affected:** Lead
- **Scorecard measures:** Lead service lines still in the ground; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** EPA's 2025 survey projects 21,490 lead + 75,931 GRR service lines across Kansas while KDHE inventories still hold large unknown-material gaps; KCK BPU (7.5 ppb) and Johnson County WaterOne (6.48 ppb) both exceed the Netherlands' 5 ppb cap.
- **Concrete Kansas lever:** Accelerate KDHE BIL LSLR principal-forgiveness grants to close unknown service-line inventories and fund full public-plus-private lead/GRR removal ahead of 2037.
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb lead cap and eliminated nearly all buried lead service lines nationwide.
- [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx)

### 41 EPA Serious Violators & 14 health-violating CWS reflect rural scale gaps across 853 utilities

- **Bodies involved:** Kansas Department of Health and Environment (KDHE â€” Bureau of Water); Kansas Water Office (KWO); Kansas Municipal Utilities & Rural Water Districts (853 Community Systems)
- **Visible right now in:** Wichita, Topeka
- **Hazards affected:** Nitrate (as N), Arsenic, Combined Radium (226 + 228)
- **Scorecard measures:** Public water systems meeting every federal health standard; Separate public water systems; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** Kansas operates 1,032 active public water systems (853 community systems) for 2.98M residents, leaving 41 EPA Serious Violators and small agricultural towns struggling with nitrate, arsenic, and $3,795/person capital needs.
- **Concrete Kansas lever:** Tie KDHE SRF principal forgiveness and State Water Plan grants to regional interconnections and shared certified-operator districts for distressed small rural towns.
- **Global benchmark contrast:** The Netherlands consolidated >200 utilities into 10 regional public companies achieving 99.83% compliance.
- [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=KS&p_systyp=CWS&p_act=Y)

### Fort Riley (21.1 ppt PFOA / 20.1 ppt PFHxS / 8.8 ppt PFOS) highlights military AFFF groundwater plumes

- **Bodies involved:** Kansas Department of Health and Environment (KDHE â€” Bureau of Water); Kansas Municipal Utilities & Rural Water Districts (853 Community Systems)
- **Visible right now in:** Fort Riley (FRUSI WTP)
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits
- **What drops through the seam:** EPA UCMR 5 identified 6 of 103 tested Kansas utilities (104,473 residents) above federal PFAS limits, led by Fort Riley's FRUSI WTP breaching all three EPA MCLs alongside detections in Lawrence (4.2 ppt PFHxS) and Salina (30.1 ppt PFBS).
- **Concrete Kansas lever:** Enforce DoD/polluter-pays PFAS cleanup at military/airfield AFFF plumes and direct KDHE BIL Emerging Contaminants funds to affected community wells.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across public groundwater systems.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### Western Kansas Ogallala Aquifer overdraft, reservoir siltation & 149k unregulated private wells

- **Bodies involved:** Kansas Dept. of Agriculture â€” Division of Water Resources (KDA-DWR); Kansas Water Office (KWO); Kansas Department of Health and Environment (KDHE â€” Bureau of Water)
- **Visible right now in:** Wichita, Topeka
- **Hazards affected:** Nitrate (as N), Arsenic
- **Scorecard measures:** People drinking from private wells; Water used at home, per person per day
- **What drops through the seam:** Unsustainable irrigation drawdown in western Kansas's Ogallala Aquifer, heavy sediment loss in eastern federal drinking-water reservoirs, and agricultural nitrate in 149,282 unregulated private wells threaten long-term supply.
- **Concrete Kansas lever:** Expand enforceable Local Enhanced Management Area (LEMA) pumping reductions across all Ogallala GMDs, fund reservoir dredging/watershed buffers, and offer KDHE private-well nitrate testing.
- **Global benchmark contrast:** Israel pairs national aquifer metering with 87% wastewater reuse, while Denmark maps aquifers nationwide and holds home use to 97 L/day.
- [source](https://kwo.ks.gov/)

## Notes and sources

**Kansas Department of Health and Environment (KDHE â€” Bureau of Water)** (`ks_kdhe`) — Kansas
  - Owns: Holds SDWA primacy over 1,032 active public water systems (853 community systems), administers the Kansas Public Water Supply Loan Fund (DWSRF) and Clean Water SRF, and oversees lead service line inventories and PFAS monitoring.
  - Limit: Cannot enforce SDWA limits on 149,282 Kansans on private domestic wells and does not allocate agricultural irrigation pumping from the Ogallala Aquifer. [source](https://www.kdhe.ks.gov/411/Public-Water-Supply)

**Kansas Water Office (KWO)** (`ks_kwo`) — Kansas
  - Owns: Coordinates the Kansas State Water Plan, reservoir sedimentation management, and state water-plan fund investments across river basins and drought-stressed regions.
  - Limit: Does not enforce drinking-water health standards (KDHE does) and relies on legislative State Water Plan appropriations. [source](https://kwo.ks.gov/)

**Kansas Dept. of Agriculture â€” Division of Water Resources (KDA-DWR)** (`ks_dwr`) — Kansas
  - Owns: Administers water-right appropriations, interstate river compacts, and oversight of five regional Groundwater Management Districts (GMDs) over the depleting Ogallala / High Plains Aquifer.
  - Limit: Does not regulate public drinking-water treatment compliance or utility rate structures. [source](https://www.agriculture.ks.gov/divisions-programs/dwr)

**Kansas Corporation Commission (KCC)** (`ks_kcc`) — Kansas
  - Owns: Regulates rates and service standards for investor-owned water utilities operating in Kansas.
  - Limit: Does not regulate municipal water systems or rural water districts (WaterOne, Wichita, KCK BPU, Topeka), which serve almost all Kansans. [source](https://kcc.ks.gov/)

**Kansas Municipal Utilities & Rural Water Districts (853 Community Systems)** (`local_utilities`) — Kansas
  - Owns: Major metro utilities (WaterOne 490k, Wichita 396k, KCK BPU 153k, Topeka 126k) and ~845 smaller towns and rural water districts operate river intakes, reservoirs, wells, and distribution mains.
  - Limit: Hundreds of tiny rural systems face nitrate, arsenic, radium, and lead-inventory compliance hurdles (41 EPA Serious Violators) without regional consolidation. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=KS&p_systyp=CWS&p_act=Y)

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

**Kansas Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`kansas_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $10.8M/yr
  - Bottleneck: Annual federal EPA base capitalization ($4.28 M DWSRF + $6.51 M CWSRF = $10.80 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Kansas Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`kansas_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $50.22M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($27.76 M DWSRF + $22.46 M CWSRF = $50.22 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Kansas Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`kansas_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $10.46M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($8.52 M DWSRF + $1.94 M CWSRF = $10.46 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Kansas Utility Rates, KDHE KPWSLF/DWSRF & State Water Plan Fund** (`ks_local_rates_and_kpwslf_srf`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers and repayable KDHE SRF loans carry most of Kansas's $11.3B 20-year water and wastewater backlog ($3,795/resident â€” $7.04B drinking water + $4.24B clean water), including replacing 97,421 lead/GRR pipes. [source](https://www.kdhe.ks.gov/411/Public-Water-Supply)
