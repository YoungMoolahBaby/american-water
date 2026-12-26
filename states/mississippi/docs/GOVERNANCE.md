# Mississippi water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Mississippi's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**5 Mississippi bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Mississippi's EPA-surveyed infrastructure need ($10.1B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $10.1B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$505M/yr** ($10.1B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $11.31M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $65.09M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Mississippi vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Mississippi | Mississippi State Department of Health (MSDH â€” Bureau of Public Water Supply) | regulator | Holds SDWA primacy over 1,171 active public water systems (988 community systems), administers the Drinking Water State Revolving Fund (DWSRF), and oversees operator certification and boil-water notices. | Cannot enforce SDWA limits on private domestic wells serving 434,766 Mississippians and cannot unilaterally stabilize insolvent municipal utilities without federal court intervention (as in Jackson). |
| Mississippi | Mississippi Department of Environmental Quality (MDEQ) | regulator | Issues groundwater and surface-water withdrawal permits, enforces Clean Water Act wastewater/stormwater rules, and administers the Clean Water SRF (WPCRLF). | Does not hold public tap-water primacy (MSDH does) and does not set municipal or investor-owned utility rates. |
| Mississippi | Mississippi Department of Finance and Administration (DFA â€” MCWI Grants) | funder | Administers Mississippi Municipality and County Water Infrastructure (MCWI) ARPA matching grants and state capital disbursals across local water and sewer authorities. | State-local grant disbursals have faced administrative bottlenecks and legal disputes over equitable access for distressed cities like Jackson. |
| Mississippi | Mississippi Public Service Commission (MPSC) | regulator | Regulates rates and service certificates for investor-owned and certificated rural water associations outside municipal boundaries. | Does not regulate rates of municipal utilities (Jackson, Gulfport, Southaven, Hattiesburg, Oxford) or override federal court receivership orders. |
| Mississippi | Mississippi Municipal Systems, Rural Associations & JXN Water (988 Community Systems) | operator | Jackson (190k under DOJ/EPA court-appointed manager JXN Water), Gulfport (75k), Southaven (56k), Hattiesburg (43k), Oxford (29k), and ~980 small town/rural systems run wells, plants, and distribution pipes. | Under-capitalized cities and rural water associations struggle to finance $10.1B in overdue pipe, plant, and lead-line repairs without sustained federal/state grant transfers. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Mississippi Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Mississippi State Department of Health (MSDH â€” Bureau of Public Water Supply) | pipes & plants | revolving loan (repaid) | $11.31M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($4.81 M DWSRF + $6.50 M CWSRF = $11.31 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Mississippi Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Mississippi State Department of Health (MSDH â€” Bureau of Public Water Supply) | pipes & plants | revolving loan (repaid) | $53.59M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($31.17 M DWSRF + $22.42 M CWSRF = $53.59 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Mississippi Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Mississippi State Department of Health (MSDH â€” Bureau of Public Water Supply) | pipes & plants | grant / settlement | $11.5M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($9.57 M DWSRF + $1.94 M CWSRF = $11.50 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Mississippi Utility Rates, MSDH/MDEQ SRF & Emergency Jackson Federal Aid | Mississippi Municipal Systems, Rural Associations & JXN Water (988 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Emergency federal relief (~$600M initial Congressional package for Jackson) stabilized JXN Water operations temporarily, yet local ratepayers and repayable SRF loans face a $10.1B ($3,419/resident) statewide backlog ($8.12B drinking water + $1.93B clean water) across 988 community systems. |

## Structural seams (where problems fall through)

### Jackson federal receivership (JXN Water) & 23 health-violating CWS expose chronic under-investment

- **Bodies involved:** Mississippi State Department of Health (MSDH â€” Bureau of Public Water Supply); Mississippi Department of Finance and Administration (DFA â€” MCWI Grants); Mississippi Municipal Systems, Rural Associations & JXN Water (988 Community Systems)
- **Visible right now in:** Jackson (JXN Water), Hattiesburg
- **Hazards affected:** Lead, Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5)
- **Scorecard measures:** Public water systems meeting every federal health standard; Drinking water and wastewater work needed over 20 years; Separate public water systems
- **What drops through the seam:** EPA ECHO records 23 health-violating MS CWS (236k residents, 7 Serious Violators), led by Jackson (both main and Maddox Rd systems in Serious Violator status under DOJ/EPA receivership as federal relief runs down) alongside 988 fragmented small utilities.
- **Concrete Mississippi lever:** Establish a permanent regional utility authority and dedicated state capital matching fund for Jackson and distressed Delta/rural water systems rather than one-off emergency rescues.
- **Global benchmark contrast:** The Netherlands consolidated >200 utilities into 10 financially self-sustaining regional public companies achieving 99.83% compliance.
- [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=MS&p_systyp=CWS&p_act=Y)

### Hattiesburg hit 10.4 ppb tap lead (above 2027 EPA 10 ppb rule) & 26,692 lead/GRR pipes remain

- **Bodies involved:** Mississippi State Department of Health (MSDH â€” Bureau of Public Water Supply); Mississippi Municipal Systems, Rural Associations & JXN Water (988 Community Systems)
- **Visible right now in:** Hattiesburg, Jackson (JXN Water), Gulfport
- **Hazards affected:** Lead
- **Scorecard measures:** Lead service lines still in the ground
- **What drops through the seam:** Hattiesburg jumped from 2.8 ppb (2020) to 10.4 ppb 90th-percentile tap lead (2023)â€”breaching the Netherlands' 5 ppb cap and EPA's upcoming 10 ppb LCRI thresholdâ€”while 26,692 projected lead/GRR service lines remain buried statewide.
- **Concrete Mississippi lever:** Target MSDH BIL LSLR principal-forgiveness grants to full public-and-private replacements in Hattiesburg, Jackson, and older river towns paired with verified orthophosphate corrosion control.
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb lead cap and eliminated nearly all buried lead service lines nationwide.
- [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/MS0180008/JSON)

### Oxford's 72.2 ppt PFOS peak (18x EPA MCL) exposes localized groundwater PFAS plumes

- **Bodies involved:** Mississippi State Department of Health (MSDH â€” Bureau of Public Water Supply); Mississippi Department of Environmental Quality (MDEQ); Mississippi Municipal Systems, Rural Associations & JXN Water (988 Community Systems)
- **Visible right now in:** Oxford
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits
- **What drops through the seam:** Although 4.3% of tested Mississippians exceed EPA's 4 ppt limits statewide (7 of 239 tested utilities), Oxford logged an extreme 72.2 ppt PFOS, 13.6 ppt PFHxS, and 4.4 ppt PFOA entry-point peak in Sept 2025.
- **Concrete Mississippi lever:** Use MDEQ source-tracking to pinpoint industrial/AFFF plumes feeding Oxford's Meridian-Upper Wilcox wells and deploy MSDH BIL Emerging Contaminants grants for immediate GAC/IX wellhead filtration.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across ~99% groundwater supplies backed by national aquifer mapping.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### 372 L/person/day home water use (3.8x Denmark) & 434,766 residents (14.7%) on unregulated private wells

- **Bodies involved:** Mississippi Department of Environmental Quality (MDEQ); Mississippi State Department of Health (MSDH â€” Bureau of Public Water Supply); Mississippi Public Service Commission (MPSC)
- **Visible right now in:** Jackson (JXN Water), Gulfport, Southaven
- **Hazards affected:** Nitrate (as N), Arsenic
- **Scorecard measures:** Water used at home, per person per day; People drinking from private wells; Treated water lost between the plant and the customer
- **What drops through the seam:** High distribution leaks and unmetered connections drive 372 L/day domestic deliveries (3.8x Denmark) while 435k rural Mississippians drink from private wells outside SDWA protection.
- **Concrete Mississippi lever:** Mandate universal metering and annual AWWA water-loss audits for SRF-funded utilities, and offer MSDH free private-well testing vouchers for rural homeowners.
- **Global benchmark contrast:** Denmark holds household water use to 97 L/person/day and water loss to 6.9%, while Singapore connects 100% of households to audited meters.
- [source](https://doi.org/10.5066/F7TB15V5)

## Notes and sources

**Mississippi State Department of Health (MSDH â€” Bureau of Public Water Supply)** (`ms_msdh`) — Mississippi
  - Owns: Holds SDWA primacy over 1,171 active public water systems (988 community systems), administers the Drinking Water State Revolving Fund (DWSRF), and oversees operator certification and boil-water notices.
  - Limit: Cannot enforce SDWA limits on private domestic wells serving 434,766 Mississippians and cannot unilaterally stabilize insolvent municipal utilities without federal court intervention (as in Jackson). [source](https://msdh.ms.gov/page/23,0,148.html)

**Mississippi Department of Environmental Quality (MDEQ)** (`ms_mdeq`) — Mississippi
  - Owns: Issues groundwater and surface-water withdrawal permits, enforces Clean Water Act wastewater/stormwater rules, and administers the Clean Water SRF (WPCRLF).
  - Limit: Does not hold public tap-water primacy (MSDH does) and does not set municipal or investor-owned utility rates. [source](https://www.mdeq.ms.gov/water/)

**Mississippi Department of Finance and Administration (DFA â€” MCWI Grants)** (`ms_dfa`) — Mississippi
  - Owns: Administers Mississippi Municipality and County Water Infrastructure (MCWI) ARPA matching grants and state capital disbursals across local water and sewer authorities.
  - Limit: State-local grant disbursals have faced administrative bottlenecks and legal disputes over equitable access for distressed cities like Jackson. [source](https://www.dfa.ms.gov/)

**Mississippi Public Service Commission (MPSC)** (`ms_psc`) — Mississippi
  - Owns: Regulates rates and service certificates for investor-owned and certificated rural water associations outside municipal boundaries.
  - Limit: Does not regulate rates of municipal utilities (Jackson, Gulfport, Southaven, Hattiesburg, Oxford) or override federal court receivership orders. [source](https://www.psc.ms.gov/)

**Mississippi Municipal Systems, Rural Associations & JXN Water (988 Community Systems)** (`local_utilities`) — Mississippi
  - Owns: Jackson (190k under DOJ/EPA court-appointed manager JXN Water), Gulfport (75k), Southaven (56k), Hattiesburg (43k), Oxford (29k), and ~980 small town/rural systems run wells, plants, and distribution pipes.
  - Limit: Under-capitalized cities and rural water associations struggle to finance $10.1B in overdue pipe, plant, and lead-line repairs without sustained federal/state grant transfers. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=MS&p_systyp=CWS&p_act=Y)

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

**Mississippi Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`mississippi_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $11.31M/yr
  - Bottleneck: Annual federal EPA base capitalization ($4.81 M DWSRF + $6.50 M CWSRF = $11.31 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Mississippi Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`mississippi_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $53.59M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($31.17 M DWSRF + $22.42 M CWSRF = $53.59 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Mississippi Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`mississippi_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $11.5M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($9.57 M DWSRF + $1.94 M CWSRF = $11.50 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Mississippi Utility Rates, MSDH/MDEQ SRF & Emergency Jackson Federal Aid** (`ms_local_rates_srf_and_jxn_federal`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Emergency federal relief (~$600M initial Congressional package for Jackson) stabilized JXN Water operations temporarily, yet local ratepayers and repayable SRF loans face a $10.1B ($3,419/resident) statewide backlog ($8.12B drinking water + $1.93B clean water) across 988 community systems. [source](https://msdh.ms.gov/page/23,0,148.html)
