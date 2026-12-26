# Arkansas water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Arkansas's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**5 Arkansas bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Arkansas's EPA-surveyed infrastructure need ($13.1B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $13.1B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$655M/yr** ($13.1B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $9.32M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $56.63M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Arkansas vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Arkansas | Arkansas Department of Health (ADH â€” Engineering Section) | regulator | Holds SDWA primacy over 859 active public water systems (661 community systems), conducts sanitary surveys and source-water vulnerability assessments, licenses operators, and ranks DWSRF public-health priorities. | Cannot enforce SDWA limits on 144,444 Arkansans on private domestic wells and does not directly administer SRF loan disbursements. |
| Arkansas | Arkansas Dept. of Agriculture â€” Natural Resources Division (NRD) | funder | Administers the Arkansas Water Plan, Drinking Water SRF and Clean Water SRF loans/grants, and state water development funds for rural and Delta irrigation/supply projects. | Does not hold SDWA enforcement primacy (ADH does) and faces $13.1B ($4,206/person) in statewide capital needs. |
| Arkansas | Arkansas Division of Environmental Quality (DEQ â€” Dept. of Energy & Environment) | regulator | Enforces Clean Water Act wastewater/stormwater discharge permits and ambient river/lake water-quality standards across Arkansas. | Does not regulate public drinking-water treatment plants (ADH does) or municipal water tariffs. |
| Arkansas | Arkansas Public Service Commission (APSC) | regulator | Regulates rates and service terms for investor-owned water utilities (such as Liberty Utilities in Pine Bluff) operating in Arkansas. | Does not regulate municipal utilities or regional authorities (Central Arkansas Water, Beaver Water District, Fayetteville, Springdale, Fort Smith, Jonesboro). |
| Arkansas | Arkansas Regional Water Authorities & Municipal Systems (661 Community Systems) | operator | Regional lake utilities (Central Arkansas Water 368k, Beaver Water District supplying Fayetteville 116k & Springdale 101k, Fort Smith 86k), Jonesboro CWL (82k), and ~650 smaller rural associations operate plants and pipes. | Hundreds of tiny Delta and rural public water authorities struggle with TTHM/HAA5 disinfection byproducts, leaks, and operator retention without consolidation. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Arkansas Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Arkansas Department of Health (ADH â€” Engineering Section) | pipes & plants | revolving loan (repaid) | $9.32M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($4.60 M DWSRF + $4.72 M CWSRF = $9.32 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Arkansas Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Arkansas Department of Health (ADH â€” Engineering Section) | pipes & plants | revolving loan (repaid) | $46.08M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($29.80 M DWSRF + $16.28 M CWSRF = $46.08 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Arkansas Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Arkansas Department of Health (ADH â€” Engineering Section) | pipes & plants | grant / settlement | $10.55M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($9.15 M DWSRF + $1.40 M CWSRF = $10.55 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Arkansas Utility Rates & ADH/NRD DWSRF/CWSRF Loans | Arkansas Regional Water Authorities & Municipal Systems (661 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers and repayable ADH/NRD SRF loans carry most of Arkansas's $13.1B 20-year water and wastewater backlog ($4,206/resident â€” $7.68B drinking water + $5.45B clean water) across 661 community systems. |

## Structural seams (where problems fall through)

### 54 of 658 Arkansas CWS (8.2%; 74.9k residents; 8 Serious Violators) violate federal health standards

- **Bodies involved:** Arkansas Department of Health (ADH â€” Engineering Section); Arkansas Dept. of Agriculture â€” Natural Resources Division (NRD); Arkansas Regional Water Authorities & Municipal Systems (661 Community Systems)
- **Visible right now in:** Little Rock (Central Arkansas Water), Fort Smith, Jonesboro
- **Hazards affected:** Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5)
- **Scorecard measures:** Public water systems meeting every federal health standard; Separate public water systems
- **What drops through the seam:** While regional hubs like Central Arkansas Water and Northwest Arkansas's Beaver Water District deliver clean lake water, 54 smaller Arkansas systemsâ€”mostly rural towns and water associationsâ€”recorded EPA 3-yr health violations (heavily Stage 2 DBP/TTHM/HAA5 and treatment failures).
- **Concrete Arkansas lever:** Tie ADH/NRD DWSRF principal forgiveness to permanent consolidation of chronically failing rural water systems into regional authorities like CAW and Beaver Water District.
- **Global benchmark contrast:** The Netherlands consolidated >200 utilities into 10 regional public companies achieving 99.83% compliance.
- [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=AR&p_systyp=CWS&p_act=Y)

### $13.1B ($4,206/person) capital backlog collides with Mississippi Delta alluvial aquifer depletion

- **Bodies involved:** Arkansas Dept. of Agriculture â€” Natural Resources Division (NRD); Arkansas Division of Environmental Quality (DEQ â€” Dept. of Energy & Environment); Arkansas Regional Water Authorities & Municipal Systems (661 Community Systems)
- **Visible right now in:** Jonesboro, Little Rock (Central Arkansas Water)
- **Hazards affected:** Nitrate (as N), Arsenic
- **Scorecard measures:** Drinking water and wastewater work needed over 20 years; Water used at home, per person per day
- **What drops through the seam:** Arkansas carries $7.68B in drinking-water and $5.45B in clean-water 20-year needs ($4,206/resident) alongside severe groundwater overdraft in the Mississippi River Valley Alluvial and Sparta aquifers and 337 L/day domestic water use (3.5x Denmark).
- **Concrete Arkansas lever:** Expand NRD conjunctive-use surface-water projects in eastern Arkansas, enforce AWWA water-loss audits (<10% target), and incentivize tiered conservation tariffs.
- **Global benchmark contrast:** Denmark holds household water use to 97 L/person/day and water loss to 6.9% via universal volumetric pricing.
- [source](https://www.epa.gov/system/files/other-files/2023-09/7th%20DWINSA%20Total%20Need.xlsx)

### 19,233 projected lead/GRR service lines remain buried across legacy Arkansas towns

- **Bodies involved:** Arkansas Department of Health (ADH â€” Engineering Section); Arkansas Dept. of Agriculture â€” Natural Resources Division (NRD); Arkansas Regional Water Authorities & Municipal Systems (661 Community Systems)
- **Visible right now in:** Little Rock (Central Arkansas Water), Fort Smith, Fayetteville, AR
- **Hazards affected:** Lead
- **Scorecard measures:** Lead service lines still in the ground
- **What drops through the seam:** Although top Arkansas cities report 1.0 ppb tap lead, EPA's 2025 survey still projects 19,221 galvanized-requiring-replacement (GRR) + 12 lead service lines statewide requiring full removal by 2037.
- **Concrete Arkansas lever:** Direct ADH/NRD BIL LSLR principal-forgiveness funds to complete inventory verification and full GRR removal in older Delta and river towns.
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb lead cap and eliminated nearly all buried lead service lines nationwide.
- [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx)

### 144,444 Arkansans (4.6%) drink from unregulated private wells across Ozark karst & Delta basins

- **Bodies involved:** Arkansas Department of Health (ADH â€” Engineering Section); Arkansas Division of Environmental Quality (DEQ â€” Dept. of Energy & Environment)
- **Visible right now in:** Fayetteville, AR, Springdale, Jonesboro
- **Hazards affected:** Nitrate (as N), Arsenic, PFOA (PFAS), PFOS (PFAS)
- **Scorecard measures:** People drinking from private wells; People served by water systems that tested above the federal PFAS limits
- **What drops through the seam:** Rural private wells across Ozark karst watersheds (sensitive to poultry/livestock nutrient runoff) and Delta alluvial aquifers fall outside federal SDWA testing, while 1 small public system exceeded EPA PFAS limits in UCMR 5.
- **Concrete Arkansas lever:** Offer ADH/NRD free private-well nitrate/bacteria/PFAS testing vouchers and strengthen watershed nutrient protection around Beaver Lake and Lake Maumelle.
- **Global benchmark contrast:** Singapore and the Netherlands connect >99.9% of households to continuously audited public water networks.
- [source](https://doi.org/10.5066/F7TB15V5)

## Notes and sources

**Arkansas Department of Health (ADH â€” Engineering Section)** (`ar_adh_eng`) — Arkansas
  - Owns: Holds SDWA primacy over 859 active public water systems (661 community systems), conducts sanitary surveys and source-water vulnerability assessments, licenses operators, and ranks DWSRF public-health priorities.
  - Limit: Cannot enforce SDWA limits on 144,444 Arkansans on private domestic wells and does not directly administer SRF loan disbursements. [source](https://www.healthy.arkansas.gov/programs-services/topics/engineering)

**Arkansas Dept. of Agriculture â€” Natural Resources Division (NRD)** (`ar_nrd`) — Arkansas
  - Owns: Administers the Arkansas Water Plan, Drinking Water SRF and Clean Water SRF loans/grants, and state water development funds for rural and Delta irrigation/supply projects.
  - Limit: Does not hold SDWA enforcement primacy (ADH does) and faces $13.1B ($4,206/person) in statewide capital needs. [source](https://www.agriculture.arkansas.gov/natural-resources/)

**Arkansas Division of Environmental Quality (DEQ â€” Dept. of Energy & Environment)** (`ar_deq`) — Arkansas
  - Owns: Enforces Clean Water Act wastewater/stormwater discharge permits and ambient river/lake water-quality standards across Arkansas.
  - Limit: Does not regulate public drinking-water treatment plants (ADH does) or municipal water tariffs. [source](https://www.adeq.state.ar.us/water/)

**Arkansas Public Service Commission (APSC)** (`ar_psc`) — Arkansas
  - Owns: Regulates rates and service terms for investor-owned water utilities (such as Liberty Utilities in Pine Bluff) operating in Arkansas.
  - Limit: Does not regulate municipal utilities or regional authorities (Central Arkansas Water, Beaver Water District, Fayetteville, Springdale, Fort Smith, Jonesboro). [source](https://www.apscservices.info/)

**Arkansas Regional Water Authorities & Municipal Systems (661 Community Systems)** (`local_utilities`) — Arkansas
  - Owns: Regional lake utilities (Central Arkansas Water 368k, Beaver Water District supplying Fayetteville 116k & Springdale 101k, Fort Smith 86k), Jonesboro CWL (82k), and ~650 smaller rural associations operate plants and pipes.
  - Limit: Hundreds of tiny Delta and rural public water authorities struggle with TTHM/HAA5 disinfection byproducts, leaks, and operator retention without consolidation. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=AR&p_systyp=CWS&p_act=Y)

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

**Arkansas Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`arkansas_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $9.32M/yr
  - Bottleneck: Annual federal EPA base capitalization ($4.60 M DWSRF + $4.72 M CWSRF = $9.32 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Arkansas Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`arkansas_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $46.08M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($29.80 M DWSRF + $16.28 M CWSRF = $46.08 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Arkansas Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`arkansas_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $10.55M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($9.15 M DWSRF + $1.40 M CWSRF = $10.55 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Arkansas Utility Rates & ADH/NRD DWSRF/CWSRF Loans** (`ar_local_rates_and_nrd_srf`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers and repayable ADH/NRD SRF loans carry most of Arkansas's $13.1B 20-year water and wastewater backlog ($4,206/resident â€” $7.68B drinking water + $5.45B clean water) across 661 community systems. [source](https://www.agriculture.arkansas.gov/natural-resources/)
