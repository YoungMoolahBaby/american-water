# Illinois water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Illinois's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**6 Illinois bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Illinois's EPA-surveyed infrastructure need ($33.6B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $33.6B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$1,680M/yr** ($33.6B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $44.29M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $221M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Illinois vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Illinois | Illinois Environmental Protection Agency (Illinois EPA â€” Bureau of Water) | regulator | Holds SDWA primacy over 4,733 active public water systems (1,784 community systems), enforces the 2021 Lead Service Line Replacement and Notification Act (P.A. 102-0613 banning partial replacements), and administers DWSRF and CWSRF financing. | Cannot enforce SDWA limits on 1.15 million Illinoisans on private domestic wells and cannot independently finance Chicago's ~400,000-pipe replacement cost without billions in federal/state capital. |
| Illinois | Illinois Pollution Control Board (IPCB) | regulator | Adopts binding Illinois drinking-water regulations and Part 620 groundwater quality standards (including expanded groundwater PFAS limits). | Quasi-legislative/judicial rulemaking board; does not operate water plants, inspect utilities, or distribute infrastructure grants. |
| Illinois | Illinois Department of Public Health (IDPH) | regulator | Administers the Illinois Plumbing Code governing private-side lead service line replacements and oversees permitting and guidance for private domestic wells. | Does not hold SDWA public-water primacy and lacks mandatory periodic testing rules for existing private wells. |
| Illinois | Illinois Department of Natural Resources (IDNR â€” Office of Water Resources) | regulator | Allocates Illinois's U.S. Supreme Court-capped Lake Michigan diversion shareâ€”critical as overdrafted sandstone-aquifer suburbs like Joliet switch to Lake Michigan water. | Does not regulate drinking-water treatment compliance or local utility tariffs. |
| Illinois | Illinois Commerce Commission (ICC) | regulator | Regulates rates, acquisitions, and capital cost recovery for investor-owned water utilities (led by Illinois American Water serving Peoria, Champaign, and East St. Louis). | Does not regulate municipal utilities (Chicago, Aurora, Joliet, Rockford) and does not set drinking-water health MCLs. |
| Illinois | Illinois Municipal Utilities & Investor-Owned Companies (1,784 Community Systems) | operator | Chicago (2.72M plus Lake Michigan wholesale suburbs), Aurora (183k), Joliet (160k), Rockford (147k), Illinois American Water (Peoria 138k, Champaign 150k, East St. Louis 131k), and ~1,775 local utilities run Lake Michigan intakes, river plants, and wells. | Legacy cities like Chicago (~400k lead lines) and Aurora (25.7 ppb lead) face multi-billion-dollar full-replacement bills that overwhelm municipal rate bases without dedicated state/federal grants. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Illinois Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Illinois Environmental Protection Agency (Illinois EPA â€” Bureau of Water) | pipes & plants | revolving loan (repaid) | $44.29M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($11.66 M DWSRF + $32.63 M CWSRF = $44.29 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Illinois Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Illinois Environmental Protection Agency (Illinois EPA â€” Bureau of Water) | pipes & plants | revolving loan (repaid) | $188.1M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($75.53 M DWSRF + $112.54 M CWSRF = $188.07 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Illinois Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Illinois Environmental Protection Agency (Illinois EPA â€” Bureau of Water) | pipes & plants | grant / settlement | $32.9M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($23.19 M DWSRF + $9.71 M CWSRF = $32.90 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Illinois Utility Rates, IEPA DWSRF/CWSRF & WIFIA Loans | Illinois Municipal Utilities & Investor-Owned Companies (1,784 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Even with federal WIFIA loans (such as Chicago's $336M loan) and BIL lead allotments, local ratepayers face a $33.6B 20-year water and sewer backlog ($22.2B drinking water + $11.4B clean water) dominated by replacing 631,642 lead/GRR pipes. |

## Structural seams (where problems fall through)

### 631,642 buried lead/GRR pipes (#1 in U.S.) â€” all 5 major IL metros fail the Dutch 5 ppb lead cap

- **Bodies involved:** Illinois Environmental Protection Agency (Illinois EPA â€” Bureau of Water); Illinois Department of Public Health (IDPH); Illinois Commerce Commission (ICC); Illinois Municipal Utilities & Investor-Owned Companies (1,784 Community Systems)
- **Visible right now in:** Chicago, Aurora, IL, Joliet, Rockford, Peoria (Illinois American Water)
- **Hazards affected:** Lead
- **Scorecard measures:** Lead service lines still in the ground; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** In June 2026 EPA SDWIS filings, every single top Illinois metro exceeded the Netherlands' 5 ppb legal cap: Aurora breached EPA's 15 ppb Action Level at 25.7 ppb, Peoria hit 11.0 ppb, Rockford hit 10.0 ppb, Joliet hit 6.53 ppb, and Chicago hit 6.4 ppb across ~400,000 buried lead pipes.
- **Concrete Illinois lever:** Pair Illinois's P.A. 102-0613 ban on partial replacements with a dedicated state lead-pipe grant fund (modeled on Newark's zero-cost full-replacement blitz) so Chicago and downstate cities do not take 20-50 years to remove lead.
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb lead cap and eliminated nearly all buried lead service lines nationwide.
- [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/IL0894070/JSON)

### Overdrafted deep sandstone aquifers force multi-billion-dollar Lake Michigan regional pipelines (Joliet)

- **Bodies involved:** Illinois Department of Natural Resources (IDNR â€” Office of Water Resources); Illinois Environmental Protection Agency (Illinois EPA â€” Bureau of Water); Illinois Municipal Utilities & Investor-Owned Companies (1,784 Community Systems)
- **Visible right now in:** Joliet, Chicago, Aurora, IL
- **Hazards affected:** Combined Radium (226 + 228), Lead
- **Scorecard measures:** Drinking water and wastewater work needed over 20 years; Separate public water systems; Water used at home, per person per day
- **What drops through the seam:** Decades of heavy pumping have severely depleted northeastern Illinois's deep Cambrian-Ordovician sandstone aquifer (forcing Joliet and Grand Prairie Water Commission suburbs to build a regional Lake Michigan pipeline) while statewide home water use averages 303 L/day.
- **Concrete Illinois lever:** Coordinate IDNR Lake Michigan diversion permits with mandatory AWWA water-loss caps (<10%) across Chicago and suburban wholesale customers to free up regional capacity.
- **Global benchmark contrast:** Israel's Mekorot runs a unified bulk transmission grid while Singapore holds distribution water loss to 7.2%.
- [source](https://dnr.illinois.gov/waterresources.html)

### 73 health-violating CWS (38 Serious Violators) & localized river/groundwater PFAS (517k residents)

- **Bodies involved:** Illinois Environmental Protection Agency (Illinois EPA â€” Bureau of Water); Illinois Pollution Control Board (IPCB); Illinois Commerce Commission (ICC); Illinois Municipal Utilities & Investor-Owned Companies (1,784 Community Systems)
- **Visible right now in:** Peoria (Illinois American Water), Rockford
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Combined Radium (226 + 228), Arsenic
- **Scorecard measures:** Public water systems meeting every federal health standard; People served by water systems that tested above the federal PFAS limits; Separate public water systems
- **What drops through the seam:** EPA ECHO records 73 health-violating IL CWS (149k residents, 38 Serious Violators) across 1,784 community systems, while UCMR 5 logged 6.5 ppt PFOS in Peoria (IL American Water) and 6.6 ppt PFHxS in Rockford.
- **Concrete Illinois lever:** Enforce IPCB Part 620 groundwater PFAS limits, tie IEPA SRF principal forgiveness to distressed small-system consolidation, and require ICC rate cases to offset PFAS capex with manufacturer settlements.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit and the Netherlands consolidated >200 utilities into 10 regional companies.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### 1.15 million Illinoisans (9.1%) drink from unregulated private wells amid Corn Belt nitrate & natural arsenic

- **Bodies involved:** Illinois Department of Public Health (IDPH); Illinois Environmental Protection Agency (Illinois EPA â€” Bureau of Water)
- **Visible right now in:** Rockford, Peoria (Illinois American Water)
- **Hazards affected:** Nitrate (as N), Arsenic, Manganese
- **Scorecard measures:** People drinking from private wells
- **What drops through the seam:** Over 1.15 million rural and exurban Illinois residents rely on private domestic wells exempt from SDWA testing across glacial aquifers vulnerable to agricultural nitrate, natural arsenic (Mahomet Aquifer), and industrial PFAS.
- **Concrete Illinois lever:** Mandate certified nitrate, arsenic, and PFAS testing at rural home sale and expand IDPH private-well testing and POU-RO subsidies in high-risk groundwater counties.
- **Global benchmark contrast:** Singapore and the Netherlands connect >99.9% of households to continuously audited public water networks.
- [source](https://doi.org/10.5066/F7TB15V5)

## Notes and sources

**Illinois Environmental Protection Agency (Illinois EPA â€” Bureau of Water)** (`il_epa`) — Illinois
  - Owns: Holds SDWA primacy over 4,733 active public water systems (1,784 community systems), enforces the 2021 Lead Service Line Replacement and Notification Act (P.A. 102-0613 banning partial replacements), and administers DWSRF and CWSRF financing.
  - Limit: Cannot enforce SDWA limits on 1.15 million Illinoisans on private domestic wells and cannot independently finance Chicago's ~400,000-pipe replacement cost without billions in federal/state capital. [source](https://epa.illinois.gov/topics/drinking-water.html)

**Illinois Pollution Control Board (IPCB)** (`il_pcb`) — Illinois
  - Owns: Adopts binding Illinois drinking-water regulations and Part 620 groundwater quality standards (including expanded groundwater PFAS limits).
  - Limit: Quasi-legislative/judicial rulemaking board; does not operate water plants, inspect utilities, or distribute infrastructure grants. [source](https://pcb.illinois.gov/)

**Illinois Department of Public Health (IDPH)** (`il_dph`) — Illinois
  - Owns: Administers the Illinois Plumbing Code governing private-side lead service line replacements and oversees permitting and guidance for private domestic wells.
  - Limit: Does not hold SDWA public-water primacy and lacks mandatory periodic testing rules for existing private wells. [source](https://dph.illinois.gov/topics-services/environmental-health-protection/private-water.html)

**Illinois Department of Natural Resources (IDNR â€” Office of Water Resources)** (`il_dnr`) — Illinois
  - Owns: Allocates Illinois's U.S. Supreme Court-capped Lake Michigan diversion shareâ€”critical as overdrafted sandstone-aquifer suburbs like Joliet switch to Lake Michigan water.
  - Limit: Does not regulate drinking-water treatment compliance or local utility tariffs. [source](https://dnr.illinois.gov/waterresources.html)

**Illinois Commerce Commission (ICC)** (`il_cc`) — Illinois
  - Owns: Regulates rates, acquisitions, and capital cost recovery for investor-owned water utilities (led by Illinois American Water serving Peoria, Champaign, and East St. Louis).
  - Limit: Does not regulate municipal utilities (Chicago, Aurora, Joliet, Rockford) and does not set drinking-water health MCLs. [source](https://www.icc.illinois.gov/)

**Illinois Municipal Utilities & Investor-Owned Companies (1,784 Community Systems)** (`local_utilities`) — Illinois
  - Owns: Chicago (2.72M plus Lake Michigan wholesale suburbs), Aurora (183k), Joliet (160k), Rockford (147k), Illinois American Water (Peoria 138k, Champaign 150k, East St. Louis 131k), and ~1,775 local utilities run Lake Michigan intakes, river plants, and wells.
  - Limit: Legacy cities like Chicago (~400k lead lines) and Aurora (25.7 ppb lead) face multi-billion-dollar full-replacement bills that overwhelm municipal rate bases without dedicated state/federal grants. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=IL&p_systyp=CWS&p_act=Y)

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

**Illinois Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`illinois_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $44.29M/yr
  - Bottleneck: Annual federal EPA base capitalization ($11.66 M DWSRF + $32.63 M CWSRF = $44.29 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Illinois Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`illinois_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $188.1M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($75.53 M DWSRF + $112.54 M CWSRF = $188.07 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Illinois Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`illinois_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $32.9M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($23.19 M DWSRF + $9.71 M CWSRF = $32.90 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Illinois Utility Rates, IEPA DWSRF/CWSRF & WIFIA Loans** (`il_local_rates_srf_and_wifia`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Even with federal WIFIA loans (such as Chicago's $336M loan) and BIL lead allotments, local ratepayers face a $33.6B 20-year water and sewer backlog ($22.2B drinking water + $11.4B clean water) dominated by replacing 631,642 lead/GRR pipes. [source](https://epa.illinois.gov/topics/grants-loans/state-revolving-fund.html)
