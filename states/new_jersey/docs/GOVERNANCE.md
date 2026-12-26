# New Jersey water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of New Jersey's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**5 New Jersey bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 6 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** New Jersey's EPA-surveyed infrastructure need ($31.6B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $31.6B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$1,580M/yr** ($31.6B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring NJ Water Bank low-interest loans (FY21–FY24: $770M–$1,078M/yr) | $805.8M–$1,114M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite federal BIL LSLR pot ($500M total; 49% principal forgiveness) | $413.2M–$668.2M total | **Temporary** — expires or restricted by geography | Federal BIL / IIJA |

## Who owns what: New Jersey vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| New Jersey | New Jersey Department of Environmental Protection (NJDEP) | regulator | Holds Safe Drinking Water Act primacy for 555 community systems; enforces stricter state MCLs (Arsenic 5 ppb, PFNA 13 ppt, PFOA 14 ppt, PFOS 13 ppt), the 2021 Lead Service Line Replacement Law (2031 deadline), Unilateral Administrative Orders (Trenton Water Works), and co-manages the NJ Water Bank. | Cannot directly set water utility rates or take permanent ownership of chronically failing municipal water systems without legislative/local action, and does not enforce SDWA MCLs on ~967,853 private domestic well residents (outside real-estate transfer tests). |
| New Jersey | New Jersey Infrastructure Bank (NJ I-Bank / NJ Water Bank) | funder | Financing partner to NJDEP in the New Jersey Water Bank — issued a record $1.078 billion in FY 2024 ($838M CWSRF + $240M DWSRF) in low-interest loans and disadvantaged-community principal forgiveness. | Most Water Bank financing is repayable low-interest debt (not permanent state grants); local ratepayers still repay principal over 20–30 years. |
| New Jersey | New Jersey Board of Public Utilities (NJBPU) | regulator | Regulates water rates, capital recovery surcharges (DSIC), and service quality for investor-owned utilities (including Veolia Water NJ and NJ American Water, which serve over 40% of NJ residents). | Has no rate or governance oversight over municipal water departments (such as Newark or Trenton Water Works) or municipal utilities authorities (Passaic Valley, Jersey City MUA). |
| New Jersey | NJ Department of Community Affairs (DCA — Local Government Services) | regulator | Reviews municipal water utility budgets, municipal bond ordinances, and local compliance under New Jersey's Water Quality Accountability Act (WQAA). | Does not operate treatment plants or directly fund multi-hundred-million-dollar PFAS or lead-line retrofits. |
| New Jersey | 555 Community Utilities (Investor-Owned Utilities, MUAs, & Municipal Boards) | operator | Operate surface-water plants and dense urban/suburban distribution networks — ranging from NJ American Water (investing >$780M/yr statewide) and Newark (which replaced ~23,000 lead lines) to troubled municipal systems like Trenton Water Works. | 156 of 265 UCMR 5 tested utilities (serving 6.81M people) now face a massive capital cliff to drop PFOA/PFOS below 4 ppt by 2029 while simultaneously removing 205,771 lead/GRR lines by 2031. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loop—catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| New Jersey Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | New Jersey Department of Environmental Protection (NJDEP) | pipes & plants | revolving loan (repaid) | $36.3M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($6.82 M DWSRF + $29.48 M CWSRF = $36.30 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| New Jersey Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | New Jersey Department of Environmental Protection (NJDEP) | pipes & plants | revolving loan (repaid) | $145.9M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($44.18 M DWSRF + $101.68 M CWSRF = $145.87 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| New Jersey Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | New Jersey Department of Environmental Protection (NJDEP) | pipes & plants | grant / settlement | $22.34M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($13.56 M DWSRF + $8.78 M CWSRF = $22.34 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| New Jersey Water Bank SRF Financing (CWSRF + DWSRF Loans) | New Jersey Infrastructure Bank (NJ I-Bank / NJ Water Bank) | pipes & plants | revolving loan (repaid) | $769.5M–$1,078M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | NJ Water Bank reached a record $1.078B in FY 2024 ($838M CWSRF + $240M DWSRF, up from $769.5M in FY 2021) — one of the strongest state SRF engines in the U.S., yet still repayable debt against $1,580M/yr in 20-year EPA need (excluding recurring state grant baselines not yet separately cataloged). |
| Federal BIL Lead Service Line Replacement Allotment (49% Principal Forgiveness) | New Jersey Department of Environmental Protection (NJDEP) | pipes & plants | grant / settlement | $245M–$500M total (Federal BIL/IIJA SFY 2022–2027) | Full lead service line replacement | Roughly $500M total BIL LSLR allotment through SFY 2027 (with 49% / ~$245M reserved as grant-like principal forgiveness for disadvantaged communities) — finite federal aid that covers only a fraction of NJ's 205,771 remaining lead/GRR lines ($2B–$3B+). |
| New Jersey Local Utility Water Rates & Investor-Owned Capex | 555 Community Utilities (Investor-Owned Utilities, MUAs, & Municipal Boards) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Ratepayers ultimately repay both NJ Water Bank loans and investor-owned capital investments (e.g., NJAW's $780M/yr capex) as simultaneous 2029 PFAS and 2031 LSLR deadlines converge. |

## Structural seams (where problems fall through)

### Nation's #1 PFAS exposure: 6.81M residents (78.5%) over EPA's 2029 4 ppt limits

- **Bodies involved:** New Jersey Department of Environmental Protection (NJDEP); New Jersey Infrastructure Bank (NJ I-Bank / NJ Water Bank); 555 Community Utilities (Investor-Owned Utilities, MUAs, & Municipal Boards)
- **Visible right now in:** Hackensack / Bergen (Veolia NJ), Raritan / Central NJ (NJAW), Passaic Valley (Paterson / Clifton), Newark
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), PFNA (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** New Jersey enacted pioneering 13–14 ppt state PFAS MCLs in 2020, but EPA UCMR 5 July 2026 lab data show 156 of 265 tested NJ utilities (6,809,251 residents — 78.5% of tested population, #1 in the Lower 48) still exceed EPA's 2029 4.0 ppt PFOA/PFOS limits, including Veolia Hackensack (9.3 ppt PFOA), Passaic Valley (9.9 ppt), NJAW Raritan (7.0 ppt), and Newark (4.8 ppt).
- **Concrete New Jersey lever:** Expand NJ Water Bank DWSRF principal forgiveness and NJDEP Natural Resource Damages PFAS settlements specifically for regional GAC/anion-exchange retrofits ahead of April 2029 so bills do not spike.
- **Global benchmark contrast:** Denmark already enforces a binding 2 ppt sum-of-4-PFAS legal limit nationwide; NJ's largest utilities currently run 5–17 ppt combined PFOA+PFOS.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### 205,771 projected lead/GRR lines under NJ's 2031 deadline (6 years ahead of EPA)

- **Bodies involved:** New Jersey Department of Environmental Protection (NJDEP); New Jersey Infrastructure Bank (NJ I-Bank / NJ Water Bank); New Jersey Board of Public Utilities (NJBPU); 555 Community Utilities (Investor-Owned Utilities, MUAs, & Municipal Boards)
- **Visible right now in:** Newark, Hackensack / Bergen (Veolia NJ), Trenton (Trenton Water Works)
- **Hazards affected:** Lead
- **Scorecard measures:** Lead service lines still in the ground; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** Newark proved block-by-block removal works (~23,000 lead lines replaced, cutting 90th-pct lead to 4.0 ppb), yet 205,771 projected lead/GRR lines remain statewide (21.6 per 1,000 residents) and major systems like Veolia Hackensack (5.8 ppb; was 11.0 ppb) and Trenton Water Works (6.0 ppb) still exceed the Dutch 5 ppb legal bar.
- **Concrete New Jersey lever:** Replicate Newark's mandatory full public+private block-by-block ordinance statewide with NJ Water Bank principal forgiveness so disadvantaged cities meet New Jersey's 2031 statutory deadline.
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb legal lead limit with nearly zero remaining lead service lines.
- [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx)

### Municipal governance failure at Trenton Water Works (TTHM violation, UAO & falsified lab data)

- **Bodies involved:** New Jersey Department of Environmental Protection (NJDEP); NJ Department of Community Affairs (DCA — Local Government Services); 555 Community Utilities (Investor-Owned Utilities, MUAs, & Municipal Boards)
- **Visible right now in:** Trenton (Trenton Water Works)
- **Hazards affected:** Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5), Lead
- **Scorecard measures:** Public water systems meeting every federal health standard; Separate public water systems
- **What drops through the seam:** Trenton Water Works (217,000 residents across 5 municipalities) logged 8 rule violations in 3 years — including an 81 ppb TTHM MCL violation in Q4 2024, open-air reservoir Legionella risks, and a late-2024 scandal where NJDEP voided >2,100 falsified water samples and issued a $235,000 fine while enforcing a 2022 Unilateral Administrative Order.
- **Concrete New Jersey lever:** Convert Trenton Water Works into an independent regional public water authority with multi-municipality board representation and NJDEP/DCA operational receivership triggers under the Water Quality Accountability Act.
- **Global benchmark contrast:** The Netherlands consolidated >200 municipal water departments into 10 professionally governed regional public companies audited to 99.83% compliance by ILT.
- [source](https://data.epa.gov/efservice/VIOLATION/PWSID/NJ1111001/IS_HEALTH_BASED_IND/Y/JSON)

### Winter road-salt sodium spikes (99 ppm in Raritan) and 967,853 private-well residents

- **Bodies involved:** New Jersey Department of Environmental Protection (NJDEP); 555 Community Utilities (Investor-Owned Utilities, MUAs, & Municipal Boards)
- **Visible right now in:** Raritan / Central NJ (NJAW)
- **Hazards affected:** Sodium, Arsenic, Nitrate (as N), Manganese
- **Scorecard measures:** People drinking from private wells
- **What drops through the seam:** NJAW Raritan's 2025 CCR recorded sodium up to 99 ppm — nearly double NJDEP's 50 ppm secondary limit and 5x EPA's 20 ppm low-sodium advisory — driven by urban road-salt runoff, while 967,853 residents (10.1% of NJ) drink from private wells (where NJ's Private Well Testing Act only triggers at home sale/lease, leaving owner-occupied wells untested for decades against NJ's 5 ppb arsenic geology).
- **Concrete New Jersey lever:** Require watershed salt-reduction plans across NJDOT/county highways feeding Raritan and Passaic intakes, and expand periodic NJDEP Private Well Testing Act outreach & arsenic/PFAS filter rebates.
- **Global benchmark contrast:** Denmark maps and protects 100% of drinking-water catchments and delivers low-sodium groundwater without road-salt contamination.
- [source](https://www.amwater.com/ccr/raritan.pdf)

## Notes and sources

**New Jersey Department of Environmental Protection (NJDEP)** (`nj_dep`) — New Jersey
  - Owns: Holds Safe Drinking Water Act primacy for 555 community systems; enforces stricter state MCLs (Arsenic 5 ppb, PFNA 13 ppt, PFOA 14 ppt, PFOS 13 ppt), the 2021 Lead Service Line Replacement Law (2031 deadline), Unilateral Administrative Orders (Trenton Water Works), and co-manages the NJ Water Bank.
  - Limit: Cannot directly set water utility rates or take permanent ownership of chronically failing municipal water systems without legislative/local action, and does not enforce SDWA MCLs on ~967,853 private domestic well residents (outside real-estate transfer tests). [source](https://www.nj.gov/dep/watersupply/)

**New Jersey Infrastructure Bank (NJ I-Bank / NJ Water Bank)** (`nj_ibank`) — New Jersey
  - Owns: Financing partner to NJDEP in the New Jersey Water Bank — issued a record $1.078 billion in FY 2024 ($838M CWSRF + $240M DWSRF) in low-interest loans and disadvantaged-community principal forgiveness.
  - Limit: Most Water Bank financing is repayable low-interest debt (not permanent state grants); local ratepayers still repay principal over 20–30 years. [source](https://www.njib.gov/)

**New Jersey Board of Public Utilities (NJBPU)** (`nj_bpu`) — New Jersey
  - Owns: Regulates water rates, capital recovery surcharges (DSIC), and service quality for investor-owned utilities (including Veolia Water NJ and NJ American Water, which serve over 40% of NJ residents).
  - Limit: Has no rate or governance oversight over municipal water departments (such as Newark or Trenton Water Works) or municipal utilities authorities (Passaic Valley, Jersey City MUA). [source](https://www.nj.gov/bpu/)

**NJ Department of Community Affairs (DCA — Local Government Services)** (`nj_dca`) — New Jersey
  - Owns: Reviews municipal water utility budgets, municipal bond ordinances, and local compliance under New Jersey's Water Quality Accountability Act (WQAA).
  - Limit: Does not operate treatment plants or directly fund multi-hundred-million-dollar PFAS or lead-line retrofits. [source](https://www.nj.gov/dca/dlgs/)

**555 Community Utilities (Investor-Owned Utilities, MUAs, & Municipal Boards)** (`local_utilities`) — New Jersey
  - Owns: Operate surface-water plants and dense urban/suburban distribution networks — ranging from NJ American Water (investing >$780M/yr statewide) and Newark (which replaced ~23,000 lead lines) to troubled municipal systems like Trenton Water Works.
  - Limit: 156 of 265 UCMR 5 tested utilities (serving 6.81M people) now face a massive capital cliff to drop PFOA/PFOS below 4 ppt by 2029 while simultaneously removing 205,771 lead/GRR lines by 2031. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=NJ&p_systyp=CWS&p_act=Y)

**Israel Water Authority** (`israel_water_authority`) — Israel
  - Owns: Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations.
  - Limit: Relies on coastal Mediterranean desalination access that landlocked states do not share. [source](https://documents1.worldbank.org/curated/en/657531504204943236/pdf/Water-management-in-Israel-key-innovations-and-lessons-learned-for-water-scarce-countries.pdf)

**Mekorot (Israel National Water Company)** (`israel_mekorot`) — Israel
  - Owns: National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations.
  - Limit: Operates bulk supply rather than local household service lines. [source](https://library.mevaker.gov.il/sites/DigitalLibrary/Documents/2024/2024.01-74A/EN/2024-74A-305-Water-Taagid-Taktzir-EN.pdf)

**PUB, Singapore's National Water Agency** (`singapore_pub`) — Singapore
  - Owns: Single national statutory board running the entire water loop—catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs.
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

**New Jersey Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`new_jersey_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $36.3M/yr
  - Bottleneck: Annual federal EPA base capitalization ($6.82 M DWSRF + $29.48 M CWSRF = $36.30 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**New Jersey Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`new_jersey_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $145.9M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($44.18 M DWSRF + $101.68 M CWSRF = $145.87 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**New Jersey Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`new_jersey_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $22.34M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($13.56 M DWSRF + $8.78 M CWSRF = $22.34 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**New Jersey Water Bank SRF Financing (CWSRF + DWSRF Loans)** (`nj_water_bank_loans`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $769.5M–$1,078M/yr
  - Bottleneck: NJ Water Bank reached a record $1.078B in FY 2024 ($838M CWSRF + $240M DWSRF, up from $769.5M in FY 2021) — one of the strongest state SRF engines in the U.S., yet still repayable debt against $1,580M/yr in 20-year EPA need (excluding recurring state grant baselines not yet separately cataloged). [source](https://www.njib.gov/)

**Federal BIL Lead Service Line Replacement Allotment (49% Principal Forgiveness)** (`nj_bil_lslr_pot`)
  - pipes & plants · grant / settlement · one-time / finite pot · $245M–$500M total (Federal BIL/IIJA SFY 2022–2027)
  - Bottleneck: Roughly $500M total BIL LSLR allotment through SFY 2027 (with 49% / ~$245M reserved as grant-like principal forgiveness for disadvantaged communities) — finite federal aid that covers only a fraction of NJ's 205,771 remaining lead/GRR lines ($2B–$3B+). [source](https://www.nj.gov/dep/watersupply/dws-lead.html)

**New Jersey Local Utility Water Rates & Investor-Owned Capex** (`local_utility_rates`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Ratepayers ultimately repay both NJ Water Bank loans and investor-owned capital investments (e.g., NJAW's $780M/yr capex) as simultaneous 2029 PFAS and 2031 LSLR deadlines converge. [source](https://www.nj.gov/bpu/)
