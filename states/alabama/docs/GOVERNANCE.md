# Alabama water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Alabama's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**5 Alabama bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Alabama's EPA-surveyed infrastructure need ($16.2B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $16.2B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$810M/yr** ($16.2B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $14.85M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $87.66M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Alabama vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Alabama | Alabama Department of Environmental Management (ADEM) | regulator | Holds SDWA primacy over 624 active public water systems (545 community systems), enforces Clean Water Act industrial discharge permits along the Tennessee and Coosa rivers, and administers DWSRF and CWSRF infrastructure loans and BIL emerging-contaminant grants. | Cannot enforce SDWA tap limits on private domestic wells serving 539,394 Alabamians and currently enforces no state PFAS MCL stricter than EPA's 2029 rule. |
| Alabama | ADECA Office of Water Resources (OWR) | regulator | Tracks statewide surface-water and groundwater withdrawals, coordinates interstate river-basin compacts (ACF/ACT), and manages Alabama drought response and water-use reporting. | Does not enforce drinking-water health standards (ADEM does) and does not finance municipal water plants. |
| Alabama | Alabama Department of Public Health (ADPH) | regulator | Regulates onsite wastewater/septic systems and issues health guidance for rural households on unregulated private domestic wells. | Does not hold SDWA public-water primacy and lacks mandatory point-of-sale testing authority for private wells. |
| Alabama | Alabama Public Service Commission (PSC) | regulator | Regulates rates and service terms for investor-owned private water utilities operating in Alabama. | Does not regulate municipal water boards or regional authorities (Central Alabama Water, Huntsville, Mobile, Montgomery, Florence). |
| Alabama | Alabama Water Boards & Municipal Utilities (545 Community Systems) | operator | Major boards and utilities (Central Alabama Water 653k â€” restructured from Birmingham Water Works by Act No. 2025-297; Huntsville 310k; Mobile MAWSS 279k; Montgomery 276k; Florence 78k) and ~540 local authorities operate river intakes, treatment plants, and distribution pipes. | Downstream Tennessee and Coosa river utilities cannot directly stop upstream industrial fluorochemical and textile PFAS discharges without ADEM/EPA permit enforcement. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Alabama Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Alabama Department of Environmental Management (ADEM) | pipes & plants | revolving loan (repaid) | $14.85M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($6.78 M DWSRF + $8.07 M CWSRF = $14.85 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Alabama Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Alabama Department of Environmental Management (ADEM) | pipes & plants | revolving loan (repaid) | $71.77M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($43.95 M DWSRF + $27.82 M CWSRF = $71.77 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Alabama Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Alabama Department of Environmental Management (ADEM) | pipes & plants | grant / settlement | $15.89M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($13.49 M DWSRF + $2.40 M CWSRF = $15.89 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Alabama Utility Rates & ADEM DWSRF/CWSRF Loans | Alabama Water Boards & Municipal Utilities (545 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers and repayable ADEM DWSRF/CWSRF loans carry most of Alabama's $16.2B 20-year water and wastewater backlog ($3,120/resident), with EPA BIL Emerging Contaminants grants covering only a slice of Tennessee/Coosa River PFAS treatment builds. |

## Structural seams (where problems fall through)

### 1.97 million Alabamians (32.3% tested across 81 utilities) exceed EPA's 4 ppt PFAS MCLs

- **Bodies involved:** Alabama Department of Environmental Management (ADEM); Alabama Water Boards & Municipal Utilities (545 Community Systems)
- **Visible right now in:** Florence (Tennessee River), Huntsville, Birmingham (Central Alabama Water)
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits; Public water systems meeting every federal health standard
- **What drops through the seam:** Industrial fluoropolymer and textile discharges along the Tennessee and Coosa rivers push 81 Alabama utilities over EPA's 4 ppt limits: Florence peaked at 17.0 ppt PFOS / 9.7 ppt PFOA, Huntsville hit 9.0 ppt PFOS / 4.7 ppt PFOA, and Birmingham logged 7.9 ppt PFBS.
- **Concrete Alabama lever:** Enforce zero-PFAS industrial pretreatment limits in ADEM NPDES permits, accelerate manufacturer settlement recovery, and direct BIL Emerging Contaminants funds to regional GAC/IX upgrades.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across public drinking-water utilities.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### 67,963 projected lead/GRR service lines (13.1 per 1,000) & $16.2B backlog across 545 utilities

- **Bodies involved:** Alabama Department of Environmental Management (ADEM); Alabama Water Boards & Municipal Utilities (545 Community Systems)
- **Visible right now in:** Birmingham (Central Alabama Water), Mobile (MAWSS), Montgomery
- **Hazards affected:** Lead, Total Trihalomethanes (TTHM)
- **Scorecard measures:** Lead service lines still in the ground; Drinking water and wastewater work needed over 20 years; Separate public water systems
- **What drops through the seam:** EPA projects 5,138 lead + 62,825 GRR service lines across Alabama alongside $12.18B in drinking-water and $4.03B in clean-water capital needs; Mobile briefly spiked to 6.5 ppb lead in 2024 and logged a Jul 2023 TTHM MCL violation.
- **Concrete Alabama lever:** Direct ADEM BIL LSLR principal forgiveness to full utility-plus-private-side replacements in legacy urban cores and Black Belt communities.
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb lead cap and consolidated >200 utilities into 10 regional companies.
- [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx)

### Utility governance battles & high distribution leaks strain metro water investment

- **Bodies involved:** Alabama Department of Environmental Management (ADEM); ADECA Office of Water Resources (OWR); Alabama Water Boards & Municipal Utilities (545 Community Systems)
- **Visible right now in:** Birmingham (Central Alabama Water), Mobile (MAWSS), Montgomery
- **Hazards affected:** Lead, Total Trihalomethanes (TTHM)
- **Scorecard measures:** Treated water lost between the plant and the customer; Separate public water systems; Water used at home, per person per day
- **What drops through the seam:** Alabama's Act No. 2025-297 restructured Birmingham Water Works into Central Alabama Water amid court battles and audits highlighting high unbilled water losses, while statewide home use sits at 281 L/person/day (2.9x Denmark).
- **Concrete Alabama lever:** Require public annual AWWA water-loss audits with enforceable >10% loss reduction targets tied to ADEM SRF loan eligibility.
- **Global benchmark contrast:** Denmark holds water loss to 6.9% with a statutory >10% loss penalty tax and Singapore holds distribution loss to 7.2%.
- [source](https://adeca.alabama.gov/owr/)

### 539,394 Alabamians (10.4%) drink from unregulated private wells outside SDWA protection

- **Bodies involved:** Alabama Department of Public Health (ADPH); Alabama Department of Environmental Management (ADEM)
- **Visible right now in:** Huntsville, Montgomery
- **Hazards affected:** Nitrate (as N), Arsenic, PFOA (PFAS), PFOS (PFAS)
- **Scorecard measures:** People drinking from private wells; Public water systems meeting every federal health standard
- **What drops through the seam:** More than half a million rural Alabamians rely on private domestic wells with zero mandatory testing alongside failing rural onsite septic systems and 6 EPA Serious Violator small public utilities.
- **Concrete Alabama lever:** Expand state-funded rural water main extensions, ADPH private-well testing vouchers, and regional consolidation grants for distressed rural systems.
- **Global benchmark contrast:** Singapore and the Netherlands connect >99.9% of residents to continuously audited public water networks.
- [source](https://doi.org/10.5066/F7TB15V5)

## Notes and sources

**Alabama Department of Environmental Management (ADEM)** (`al_adem`) — Alabama
  - Owns: Holds SDWA primacy over 624 active public water systems (545 community systems), enforces Clean Water Act industrial discharge permits along the Tennessee and Coosa rivers, and administers DWSRF and CWSRF infrastructure loans and BIL emerging-contaminant grants.
  - Limit: Cannot enforce SDWA tap limits on private domestic wells serving 539,394 Alabamians and currently enforces no state PFAS MCL stricter than EPA's 2029 rule. [source](https://adem.alabama.gov/programs/water/drinkingwater.cnt)

**ADECA Office of Water Resources (OWR)** (`al_owr`) — Alabama
  - Owns: Tracks statewide surface-water and groundwater withdrawals, coordinates interstate river-basin compacts (ACF/ACT), and manages Alabama drought response and water-use reporting.
  - Limit: Does not enforce drinking-water health standards (ADEM does) and does not finance municipal water plants. [source](https://adeca.alabama.gov/owr/)

**Alabama Department of Public Health (ADPH)** (`al_adph`) — Alabama
  - Owns: Regulates onsite wastewater/septic systems and issues health guidance for rural households on unregulated private domestic wells.
  - Limit: Does not hold SDWA public-water primacy and lacks mandatory point-of-sale testing authority for private wells. [source](https://www.alabamapublichealth.gov/)

**Alabama Public Service Commission (PSC)** (`al_psc`) — Alabama
  - Owns: Regulates rates and service terms for investor-owned private water utilities operating in Alabama.
  - Limit: Does not regulate municipal water boards or regional authorities (Central Alabama Water, Huntsville, Mobile, Montgomery, Florence). [source](https://psc.alabama.gov/)

**Alabama Water Boards & Municipal Utilities (545 Community Systems)** (`local_utilities`) — Alabama
  - Owns: Major boards and utilities (Central Alabama Water 653k â€” restructured from Birmingham Water Works by Act No. 2025-297; Huntsville 310k; Mobile MAWSS 279k; Montgomery 276k; Florence 78k) and ~540 local authorities operate river intakes, treatment plants, and distribution pipes.
  - Limit: Downstream Tennessee and Coosa river utilities cannot directly stop upstream industrial fluorochemical and textile PFAS discharges without ADEM/EPA permit enforcement. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=AL&p_systyp=CWS&p_act=Y)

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

**Alabama Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`alabama_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $14.85M/yr
  - Bottleneck: Annual federal EPA base capitalization ($6.78 M DWSRF + $8.07 M CWSRF = $14.85 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Alabama Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`alabama_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $71.77M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($43.95 M DWSRF + $27.82 M CWSRF = $71.77 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Alabama Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`alabama_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $15.89M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($13.49 M DWSRF + $2.40 M CWSRF = $15.89 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Alabama Utility Rates & ADEM DWSRF/CWSRF Loans** (`al_local_rates_and_srf`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers and repayable ADEM DWSRF/CWSRF loans carry most of Alabama's $16.2B 20-year water and wastewater backlog ($3,120/resident), with EPA BIL Emerging Contaminants grants covering only a slice of Tennessee/Coosa River PFAS treatment builds. [source](https://adem.alabama.gov/programs/water/srf.cnt)
