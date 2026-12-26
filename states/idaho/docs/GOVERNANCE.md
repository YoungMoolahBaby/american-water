# Idaho water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Idaho's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**4 Idaho bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Idaho's EPA-surveyed infrastructure need ($5.7B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $5.7B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$285M/yr** ($5.7B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $7.38M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $45.79M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Idaho vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Idaho | Idaho Department of Environmental Quality (Idaho DEQ) | regulator | Holds federal Safe Drinking Water Act primacy over 1,981 active public water systems (771 community systems), administers Idaho's Drinking Water State Revolving Fund (DWSRF), and leads state PFAS monitoring. | Cannot enforce SDWA drinking-water limits on private domestic wells serving 396k Idahoans and does not allocate surface-water or groundwater pumping rights. |
| Idaho | Idaho Department of Water Resources (IDWR) | regulator | Administers prior-appropriation water rights, well-drilling permits, aquifer recharge programs, and conjunctive surface/groundwater curtailment across the Eastern Snake River Plain and Treasure Valley. | Regulates water quantity and legal priority rather than municipal drinking-water treatment standards or utility financing. |
| Idaho | Idaho Public Utilities Commission (IPUC) | regulator | Regulates rates, service rules, and capital cost recovery for investor-owned water utilities in Idaho, including Boise's primary supplier Veolia Water Idaho. | Does not regulate rates of municipal utilities (Meridian, Nampa, Caldwell, Idaho Falls) and does not set drinking-water health standards. |
| Idaho | Idaho Public Water Utilities (771 Community Systems) | operator | Investor-owned Veolia Water Idaho (265k), fast-growing Treasure Valley cities (Meridian 152k, Nampa 100k, Caldwell 79k), Eastern Idaho cities (Idaho Falls 69k), and hundreds of rural water districts pump volcanic aquifers and run treatment plants. | Tiny rural systems lack certified operator and treatment capacity (42 EPA Serious Violators and 30 health-violating CWS statewide), while urban utilities struggle to curb outdoor irrigation demand. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Idaho Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Idaho Department of Environmental Quality (Idaho DEQ) | pipes & plants | revolving loan (repaid) | $7.38M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($3.84 M DWSRF + $3.54 M CWSRF = $7.38 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Idaho Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Idaho Department of Environmental Quality (Idaho DEQ) | pipes & plants | revolving loan (repaid) | $37.1M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $12.22 M CWSRF = $37.10 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Idaho Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Idaho Department of Environmental Quality (Idaho DEQ) | pipes & plants | grant / settlement | $8.69M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $1.05 M CWSRF = $8.69 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Idaho Utility Rates & DEQ DWSRF Loans | Idaho Public Water Utilities (771 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers and DEQ DWSRF debt finance Idaho's $5.7B 20-year backlog ($2,808/resident), while rapid Treasure Valley growth and small rural systems stretch engineering and treatment budgets. |

## Structural seams (where problems fall through)

### Idaho averages 704 L/person/day home water use (#1 highest in the U.S.) in an arid high-desert climate

- **Bodies involved:** Idaho Department of Water Resources (IDWR); Idaho Public Utilities Commission (IPUC); Idaho Public Water Utilities (771 Community Systems)
- **Visible right now in:** Boise (Veolia Water Idaho), Meridian, Nampa, Caldwell, Idaho Falls
- **Hazards affected:** Nitrate (as N), Arsenic
- **Scorecard measures:** Water used at home, per person per day; Treated wastewater that is used again
- **What drops through the seam:** Public-supply domestic water deliveries average 186 GPCD (704 L/day â€” 5x Singapore and 4.6x Israel) driven by flat-rate or low-tiered lawn irrigation across fast-growing Treasure Valley and Eastern Snake River Plain subdivisions.
- **Concrete Idaho lever:** Require universal residential metering (especially in legacy unmetered eastern Idaho towns), inclining-block outdoor water rates approved by IPUC and city councils, and municipal purple-pipe reclaimed irrigation.
- **Global benchmark contrast:** Israel holds arid home use to 152 L/person/day while reusing ~87% of treated wastewater; Singapore reaches 141 L/day.
- [source](https://doi.org/10.5066/F7TB15V5)

### 42 EPA Serious Violators (5.4% of CWS) and 30 health-violating rural systems lag far behind metro cities

- **Bodies involved:** Idaho Department of Environmental Quality (Idaho DEQ); Idaho Public Water Utilities (771 Community Systems)
- **Visible right now in:** Nampa, Caldwell, Idaho Falls
- **Hazards affected:** Arsenic, Nitrate (as N), Lead
- **Scorecard measures:** Public water systems meeting every federal health standard; Separate public water systems
- **What drops through the seam:** While Boise, Meridian, Nampa, Caldwell, and Idaho Falls maintain zero recent health violations, 30 of Idaho's 771 active CWS (3.9%) recorded health-based SDWA violations and 42 are EPA Serious Violators â€” mostly small rural groundwater districts facing naturally occurring volcanic arsenic and septic/farm nitrate.
- **Concrete Idaho lever:** Expand Idaho DEQ DWSRF principal forgiveness and regional operator-sharing agreements so small rural water districts can install and maintain arsenic and nitrate treatment.
- **Global benchmark contrast:** The Netherlands consolidated >200 utilities into 10 regional public companies achieving 99.83% statutory compliance.
- [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=ID&p_systyp=CWS&p_act=Y)

### Meridian (4.9 ppt PFOS) drives 173,570 Idahoans (13.0% tested) over EPA's 4 ppt federal PFAS limit

- **Bodies involved:** Idaho Department of Environmental Quality (Idaho DEQ); Idaho Public Water Utilities (771 Community Systems)
- **Visible right now in:** Meridian, Boise (Veolia Water Idaho)
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits; Public water systems meeting every federal health standard
- **What drops through the seam:** EPA UCMR 5 recorded 4.9 ppt PFOS and 3.8 ppt PFHxS in Meridian's Treasure Valley wells (Mar 2025), placing 152k suburban residents above EPA's 4 ppt PFOS MCL ahead of 2029 enforcement alongside localized military AFFF plumes near Gowen Field and Mountain Home AFB.
- **Concrete Idaho lever:** Direct BIL Emerging Contaminants DWSRF funds to GAC/ion-exchange wellhead retrofits in Meridian and enforce source-zone cleanup of military and industrial AFFF sites.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across ~99% groundwater utilities backed by national aquifer mapping.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### 396,215 Idahoans (19.5%) drink from private domestic wells over shallow nitrate and volcanic arsenic aquifers

- **Bodies involved:** Idaho Department of Environmental Quality (Idaho DEQ); Idaho Department of Water Resources (IDWR)
- **Visible right now in:** Nampa, Caldwell
- **Hazards affected:** Nitrate (as N), Arsenic, PFOA (PFAS), PFOS (PFAS)
- **Scorecard measures:** People drinking from private wells
- **What drops through the seam:** Nearly one in five Idaho residents drinks from a private well outside SDWA testing â€” particularly vulnerable in Canyon County and the Magic Valley where intensive dairy/row-crop nitrate and natural volcanic arsenic contaminate shallow groundwater.
- **Concrete Idaho lever:** Mandate certified nitrate and arsenic testing at rural home sale and fund point-of-use reverse osmosis grants in DEQ-designated Nitrate Priority Areas.
- **Global benchmark contrast:** Singapore and the Netherlands connect >99.9% of households to continuously audited public networks.
- [source](https://doi.org/10.5066/F7TB15V5)

## Notes and sources

**Idaho Department of Environmental Quality (Idaho DEQ)** (`idaho_deq`) — Idaho
  - Owns: Holds federal Safe Drinking Water Act primacy over 1,981 active public water systems (771 community systems), administers Idaho's Drinking Water State Revolving Fund (DWSRF), and leads state PFAS monitoring.
  - Limit: Cannot enforce SDWA drinking-water limits on private domestic wells serving 396k Idahoans and does not allocate surface-water or groundwater pumping rights. [source](https://www.deq.idaho.gov/water-quality/drinking-water/)

**Idaho Department of Water Resources (IDWR)** (`idaho_idwr`) — Idaho
  - Owns: Administers prior-appropriation water rights, well-drilling permits, aquifer recharge programs, and conjunctive surface/groundwater curtailment across the Eastern Snake River Plain and Treasure Valley.
  - Limit: Regulates water quantity and legal priority rather than municipal drinking-water treatment standards or utility financing. [source](https://idwr.idaho.gov/)

**Idaho Public Utilities Commission (IPUC)** (`idaho_ipuc`) — Idaho
  - Owns: Regulates rates, service rules, and capital cost recovery for investor-owned water utilities in Idaho, including Boise's primary supplier Veolia Water Idaho.
  - Limit: Does not regulate rates of municipal utilities (Meridian, Nampa, Caldwell, Idaho Falls) and does not set drinking-water health standards. [source](https://puc.idaho.gov/)

**Idaho Public Water Utilities (771 Community Systems)** (`local_utilities`) — Idaho
  - Owns: Investor-owned Veolia Water Idaho (265k), fast-growing Treasure Valley cities (Meridian 152k, Nampa 100k, Caldwell 79k), Eastern Idaho cities (Idaho Falls 69k), and hundreds of rural water districts pump volcanic aquifers and run treatment plants.
  - Limit: Tiny rural systems lack certified operator and treatment capacity (42 EPA Serious Violators and 30 health-violating CWS statewide), while urban utilities struggle to curb outdoor irrigation demand. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=ID&p_systyp=CWS&p_act=Y)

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

**Idaho Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`idaho_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $7.38M/yr
  - Bottleneck: Annual federal EPA base capitalization ($3.84 M DWSRF + $3.54 M CWSRF = $7.38 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Idaho Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`idaho_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $37.1M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $12.22 M CWSRF = $37.10 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Idaho Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`idaho_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $8.69M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $1.05 M CWSRF = $8.69 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Idaho Utility Rates & DEQ DWSRF Loans** (`id_local_rates_and_dwsrf`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers and DEQ DWSRF debt finance Idaho's $5.7B 20-year backlog ($2,808/resident), while rapid Treasure Valley growth and small rural systems stretch engineering and treatment budgets. [source](https://www.deq.idaho.gov/water-quality/grants-and-loans/)
