# Maryland water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Maryland's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**5 Maryland bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Maryland's EPA-surveyed infrastructure need ($25.3B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $25.3B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$1,265M/yr** ($25.3B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $25.43M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $133M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Maryland vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Maryland | Maryland Department of the Environment (MDE â€” Water Supply Program) | regulator | Holds SDWA primacy over 3,116 active public water systems (463 community systems), runs Maryland's statewide PFAS sampling and enforcement program, and oversees lead service line inventories and Chesapeake Bay wastewater permits. | Cannot mandate routine water-quality testing on the 1,423,948 Marylanders (22.7%) using private domestic wells and does not directly operate Baltimore City or county distribution pipes. |
| Maryland | Maryland Water Infrastructure Financing Administration (MWIFA) | funder | Administers the Maryland Drinking Water State Revolving Fund (DWSRF), Clean Water SRF, BIL Lead & Emerging Contaminants funding, and the Bay Restoration Fund for upgrades statewide. | Most SRF capital remains repayable debt; state grants alone cover only a fraction of Maryland's $25.3B 20-year drinking-water and clean-water backlog ($4,038/resident). |
| Maryland | Maryland Department of Health (MDH â€” Environmental Health Bureau) | planner | Issues public-health advisories for PFAS, nitrate, arsenic, and bacterial contamination and supports county health departments overseeing private-well permitting. | Does not hold SDWA enforcement authority over public utilities or statutory power to require private homeowners to test or treat domestic wells. |
| Maryland | Maryland Public Service Commission (PSC) | regulator | Regulates rates and service standards for private investor-owned water utilities operating in Maryland. | Does not regulate major public utilities (Baltimore City DPW, WSSC Water, Anne Arundel, Howard, or Harford Counties), which serve over two-thirds of Marylanders. |
| Maryland | Maryland Regional & Municipal Water Utilities (463 Community Systems) | operator | Two mega-regional utilities â€” WSSC Water (1.9M in Montgomery & Prince George's Counties) and Baltimore City DPW (1.6M regional customers) â€” plus major county DPWs (Anne Arundel 291k, Howard 286k, Harford 105k) and ~458 smaller towns operate reservoirs, plants, and mains. | Aging Baltimore distribution infrastructure and Chesapeake Bay stormwater/sewer mandates strain local ratepayers while small rural systems struggle to fund PFAS treatment. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Maryland Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Maryland Department of the Environment (MDE â€” Water Supply Program) | pipes & plants | revolving loan (repaid) | $25.43M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($7.98 M DWSRF + $17.45 M CWSRF = $25.43 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Maryland Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Maryland Department of the Environment (MDE â€” Water Supply Program) | pipes & plants | revolving loan (repaid) | $111.9M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($51.71 M DWSRF + $60.18 M CWSRF = $111.89 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Maryland Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Maryland Department of the Environment (MDE â€” Water Supply Program) | pipes & plants | grant / settlement | $21.07M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($15.87 M DWSRF + $5.20 M CWSRF = $21.07 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Maryland Utility Rates, MWIFA DWSRF/CWSRF & Bay Restoration Fund | Maryland Regional & Municipal Water Utilities (463 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers carry most of Maryland's steep $25.3B 20-year water and wastewater backlog ($4,038/resident â€” $14.65B drinking water + $10.66B clean water), led by century-old Baltimore distribution mains and Chesapeake Bay upgrades. |

## Structural seams (where problems fall through)

### Baltimore's 2022 E. coli MCL & two consecutive 2026 TTHM MCL violations expose aging metro mains

- **Bodies involved:** Maryland Department of the Environment (MDE â€” Water Supply Program); Maryland Water Infrastructure Financing Administration (MWIFA); Maryland Regional & Municipal Water Utilities (463 Community Systems)
- **Visible right now in:** Baltimore, Howard County (Columbia / Ellicott City)
- **Hazards affected:** Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5)
- **Scorecard measures:** Public water systems meeting every federal health standard; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** Baltimore City (1.6M regional customers, plus wholesale deliveries to Howard County) suffered a Sept 2022 RTCR E. coli MCL violation (West Baltimore boil-water advisory) followed by two consecutive Stage 2 TTHM MCL violations in Q1 and Q2 2026.
- **Concrete Maryland lever:** Pair MDE/Baltimore regional governance reform with MWIFA grant-heavy financing for reservoir precursor removal (GAC/ozone), covered storage, and accelerated water-main renewal.
- **Global benchmark contrast:** The Netherlands achieves 99.83% tap compliance using biologically stable treatment and chlorine-free distribution pipes that eliminate TTHM formation.
- [source](https://data.epa.gov/efservice/VIOLATION/PWSID/MD0300002/IS_HEALTH_BASED_IND/Y/JSON)

### 1.42M Marylanders (22.7% of the state) drink from private wells outside SDWA testing

- **Bodies involved:** Maryland Department of the Environment (MDE â€” Water Supply Program); Maryland Department of Health (MDH â€” Environmental Health Bureau)
- **Visible right now in:** Anne Arundel County (Glen Burnie / Broadneck), Harford County (Bel Air / Abingdon)
- **Hazards affected:** Nitrate (as N), Arsenic, PFOA (PFAS)
- **Scorecard measures:** People drinking from private wells
- **What drops through the seam:** Nearly 1 in 4 Marylanders (1,423,948 residents across exurban Piedmont, Southern Maryland, and the Eastern Shore) draw private domestic well water with no mandatory recurring testing for nitrate, arsenic, or PFAS.
- **Concrete Maryland lever:** Require certified water-quality testing (nitrate, arsenic, bacteria, PFAS) at residential property transfer statewide and expand MDE/county well-remediation grants.
- **Global benchmark contrast:** Denmark maps aquifers nationally and protects nearly 100% of groundwater supplies through enforceable wellhead protection zones.
- [source](https://doi.org/10.5066/F7TB15V5)

### 168,118 residents across 16 Maryland utilities tested above federal PFAS limits

- **Bodies involved:** Maryland Department of the Environment (MDE â€” Water Supply Program); Maryland Water Infrastructure Financing Administration (MWIFA); Maryland Regional & Municipal Water Utilities (463 Community Systems)
- **Visible right now in:** Anne Arundel County (Glen Burnie / Broadneck), Harford County (Bel Air / Abingdon)
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits
- **What drops through the seam:** While Maryland's five largest regional utilities recorded non-detect PFAS in UCMR 5, 16 of 83 tested Maryland utilities (168,118 residents) exceeded 2024 EPA PFAS MCLs, concentrated in smaller municipal and military/industrial groundwater corridors.
- **Concrete Maryland lever:** Direct MWIFA BIL Emerging Contaminants principal-forgiveness grants to the 16 affected systems and pursue polluter-pays cost recovery from military AFFF and industrial dischargers.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across public groundwater supplies.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### $25.3B 20-year backlog ($4,038/person) contrasts WSSC's regional scale with fragmented small utilities

- **Bodies involved:** Maryland Water Infrastructure Financing Administration (MWIFA); Maryland Department of the Environment (MDE â€” Water Supply Program); Maryland Public Service Commission (PSC); Maryland Regional & Municipal Water Utilities (463 Community Systems)
- **Visible right now in:** Baltimore, Suburban DC (WSSC Water), Howard County (Columbia / Ellicott City)
- **Hazards affected:** Lead, Total Trihalomethanes (TTHM)
- **Scorecard measures:** Drinking water and wastewater work needed over 20 years; Separate public water systems; Water used at home, per person per day
- **What drops through the seam:** Maryland carries a $25.3B 20-year infrastructure need ($4,038/resident, including 5,048 projected lead/GRR lines and $10.66B in Chesapeake Bay clean-water upgrades) alongside 264 L/day home use and 463 separate community systems.
- **Concrete Maryland lever:** Extend WSSC-style bi-county regional governance and shared capital financing to Baltimore's regional water/sewer network and distressed Eastern Shore/Western MD towns.
- **Global benchmark contrast:** The Netherlands consolidated >200 utilities into 10 regional public companies, while Denmark holds home use to 97 L/day.
- [source](https://www.epa.gov/system/files/other-files/2023-09/7th%20DWINSA%20Total%20Need.xlsx)

## Notes and sources

**Maryland Department of the Environment (MDE â€” Water Supply Program)** (`md_mde`) — Maryland
  - Owns: Holds SDWA primacy over 3,116 active public water systems (463 community systems), runs Maryland's statewide PFAS sampling and enforcement program, and oversees lead service line inventories and Chesapeake Bay wastewater permits.
  - Limit: Cannot mandate routine water-quality testing on the 1,423,948 Marylanders (22.7%) using private domestic wells and does not directly operate Baltimore City or county distribution pipes. [source](https://mde.maryland.gov/programs/water/water_supply/Pages/index.aspx)

**Maryland Water Infrastructure Financing Administration (MWIFA)** (`md_mwifa`) — Maryland
  - Owns: Administers the Maryland Drinking Water State Revolving Fund (DWSRF), Clean Water SRF, BIL Lead & Emerging Contaminants funding, and the Bay Restoration Fund for upgrades statewide.
  - Limit: Most SRF capital remains repayable debt; state grants alone cover only a fraction of Maryland's $25.3B 20-year drinking-water and clean-water backlog ($4,038/resident). [source](https://mde.maryland.gov/programs/water/WQFA/Pages/index.aspx)

**Maryland Department of Health (MDH â€” Environmental Health Bureau)** (`md_mdh`) — Maryland
  - Owns: Issues public-health advisories for PFAS, nitrate, arsenic, and bacterial contamination and supports county health departments overseeing private-well permitting.
  - Limit: Does not hold SDWA enforcement authority over public utilities or statutory power to require private homeowners to test or treat domestic wells. [source](https://health.maryland.gov/phpa/OEHFP/EH/Pages/Home.aspx)

**Maryland Public Service Commission (PSC)** (`md_psc`) — Maryland
  - Owns: Regulates rates and service standards for private investor-owned water utilities operating in Maryland.
  - Limit: Does not regulate major public utilities (Baltimore City DPW, WSSC Water, Anne Arundel, Howard, or Harford Counties), which serve over two-thirds of Marylanders. [source](https://www.psc.state.md.us/)

**Maryland Regional & Municipal Water Utilities (463 Community Systems)** (`local_utilities`) — Maryland
  - Owns: Two mega-regional utilities â€” WSSC Water (1.9M in Montgomery & Prince George's Counties) and Baltimore City DPW (1.6M regional customers) â€” plus major county DPWs (Anne Arundel 291k, Howard 286k, Harford 105k) and ~458 smaller towns operate reservoirs, plants, and mains.
  - Limit: Aging Baltimore distribution infrastructure and Chesapeake Bay stormwater/sewer mandates strain local ratepayers while small rural systems struggle to fund PFAS treatment. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=MD&p_systyp=CWS&p_act=Y)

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

**Maryland Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`maryland_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $25.43M/yr
  - Bottleneck: Annual federal EPA base capitalization ($7.98 M DWSRF + $17.45 M CWSRF = $25.43 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Maryland Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`maryland_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $111.9M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($51.71 M DWSRF + $60.18 M CWSRF = $111.89 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Maryland Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`maryland_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $21.07M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($15.87 M DWSRF + $5.20 M CWSRF = $21.07 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Maryland Utility Rates, MWIFA DWSRF/CWSRF & Bay Restoration Fund** (`md_local_rates_and_mwifa_srf`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers carry most of Maryland's steep $25.3B 20-year water and wastewater backlog ($4,038/resident â€” $14.65B drinking water + $10.66B clean water), led by century-old Baltimore distribution mains and Chesapeake Bay upgrades. [source](https://mde.maryland.gov/programs/water/WQFA/Pages/index.aspx)
