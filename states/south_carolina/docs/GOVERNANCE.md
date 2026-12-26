# South Carolina water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of South Carolina's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**4 South Carolina bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** South Carolina's EPA-surveyed infrastructure need ($15.5B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $15.5B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$775M/yr** ($15.5B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $12.19M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $68.35M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: South Carolina vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| South Carolina | South Carolina Department of Environmental Services (SCDES â€” Bureau of Water) | regulator | Created from DHEC's July 2024 split, SCDES holds Safe Drinking Water Act primacy over 1,165 active public water systems (559 community systems), runs statewide PFAS surface-water and tap sampling, and ranks SRF drinking-water projects. | Cannot enforce SDWA limits on private domestic wells serving 1.18 million South Carolinians and relies on RIA for SRF loan administration. |
| South Carolina | South Carolina Rural Infrastructure Authority (RIA â€” Office of Local Government) | funder | Financially administers South Carolina's Drinking Water and Clean Water State Revolving Funds (DWSRF/CWSRF) and state water/sewer infrastructure grants for municipalities and special-purpose districts. | Relies largely on repayable SRF loans and periodic state/ARPA appropriations rather than a permanent grant pool sized to South Carolina's $15.5B 20-year backlog. |
| South Carolina | Public Service Commission of South Carolina (SC PSC) | regulator | Regulates rates, service territories, and capital cost recovery for investor-owned water and wastewater utilities operating in South Carolina. | Does not regulate rates of municipal water systems or public authorities (Columbia, Greenville, Charleston, Grand Strand, BJWSA) and does not set drinking-water health standards. |
| South Carolina | South Carolina Public Water Utilities (559 Community Systems) | operator | Regional authorities and municipal utilities (Greenville 426k, Columbia 354k, Charleston 279k, Grand Strand 253k, Beaufort-Jasper 165k) plus hundreds of rural water districts operate plants and distribution mains. | Downstream river utilities cannot regulate upstream textile, chemical, and AFFF PFAS discharges flowing down the Pee Dee, Congaree, Edisto, and Savannah rivers. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| South Carolina Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | South Carolina Department of Environmental Services (SCDES â€” Bureau of Water) | pipes & plants | revolving loan (repaid) | $12.19M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($4.80 M DWSRF + $7.39 M CWSRF = $12.19 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| South Carolina Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | South Carolina Department of Environmental Services (SCDES â€” Bureau of Water) | pipes & plants | revolving loan (repaid) | $56.6M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($31.11 M DWSRF + $25.49 M CWSRF = $56.60 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| South Carolina Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | South Carolina Department of Environmental Services (SCDES â€” Bureau of Water) | pipes & plants | grant / settlement | $11.75M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($9.55 M DWSRF + $2.20 M CWSRF = $11.75 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| South Carolina Utility Rates & SCDES/RIA SRF Loans | South Carolina Public Water Utilities (559 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers and RIA-administered SRF loans carry most of South Carolina's $15.5B 20-year backlog ($2,783/resident), now compounded by statewide PFAS treatment retrofits across 69 affected utilities. |

## Structural seams (where problems fall through)

### 2.44 million South Carolinians (53.9% tested â€” #5 worst in U.S.) drink from rivers exceeding EPA's 4 ppt PFAS limits

- **Bodies involved:** South Carolina Department of Environmental Services (SCDES â€” Bureau of Water); South Carolina Rural Infrastructure Authority (RIA â€” Office of Local Government); South Carolina Public Water Utilities (559 Community Systems)
- **Visible right now in:** Columbia, Myrtle Beach / Grand Strand (GSWSA), Charleston, Beaufort / Hilton Head (BJWSA)
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits; Public water systems meeting every federal health standard
- **What drops through the seam:** EPA UCMR 5 detected PFAS above 4 ppt at 69 of 165 tested SC utilities â€” hitting every major Midlands and Coastal river system: Grand Strand/Myrtle Beach (11.5 ppt PFOS / 11.4 ppt PFOA), Columbia (8.6 ppt PFOS / 6.9 ppt PFOA / 9.2 ppt GenX), Charleston (6.5 ppt PFOS / 4.7 ppt PFOA), and Beaufort-Jasper (5.6 ppt PFOA / 5.3 ppt PFOS), while Upstate mountain reservoirs (Greenville) test non-detect.
- **Concrete South Carolina lever:** Pair SCDES industrial NPDES PFAS discharge limits across the textile-heavy Upstate/Midlands river basins with RIA Emerging Contaminants grants for municipal GAC and ion-exchange plants.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across all public water systems.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### Warm, organic-rich coastal rivers trigger disinfection-byproduct and corrosion-control violations in major cities

- **Bodies involved:** South Carolina Department of Environmental Services (SCDES â€” Bureau of Water); South Carolina Rural Infrastructure Authority (RIA â€” Office of Local Government); South Carolina Public Water Utilities (559 Community Systems)
- **Visible right now in:** Columbia, Charleston, Beaufort / Hilton Head (BJWSA)
- **Hazards affected:** Lead, Haloacetic Acids (HAA5), Total Trihalomethanes (TTHM)
- **Scorecard measures:** Public water systems meeting every federal health standard; Lead service lines still in the ground
- **What drops through the seam:** Even though South Carolina's 3-year ECHO health-violation flag reads 0, individual SDWIS logs show Columbia at 5.0 ppb lead (7.0 ppb in 2020) plus a Dec 2024 chlorite MCL violation, Charleston flagged as an EPA Serious Violator for two 2025 LCR corrosion-control violations, and Beaufort-Jasper with an Oct 2023 HAA5 MCL violation (69 ppb).
- **Concrete South Carolina lever:** Finance advanced organic-carbon removal (GAC/ozone) alongside PFAS upgrades so coastal plants simultaneously cut disinfection byproducts and stabilize corrosion control.
- **Global benchmark contrast:** The Netherlands delivers chlorine-free drinking water across 10 consolidated regional utilities with 99.83% compliance and a 5 ppb lead cap.
- [source](https://data.epa.gov/efservice/VIOLATION/PWSID/SC1010001/IS_HEALTH_BASED_IND/Y/JSON)

### 1.18 million South Carolinians (21.2%) drink from private wells outside SDWA protection

- **Bodies involved:** South Carolina Department of Environmental Services (SCDES â€” Bureau of Water)
- **Visible right now in:** Columbia, Myrtle Beach / Grand Strand (GSWSA)
- **Hazards affected:** Nitrate (as N), Arsenic, PFOA (PFAS), PFOS (PFAS)
- **Scorecard measures:** People drinking from private wells
- **What drops through the seam:** More than one in five South Carolina residents relies on a private domestic well exempt from SCDES public-system monitoring, exposing rural Midlands and Lowcountry families to unmonitored PFAS, agricultural nitrate, and shallow groundwater bacteria.
- **Concrete South Carolina lever:** Require certified water-quality testing at rural property transfer and subsidize private-well PFAS testing and point-of-use reverse osmosis near industrial/military plumes.
- **Global benchmark contrast:** Singapore and the Netherlands connect >99.9% of households to continuously audited public networks.
- [source](https://doi.org/10.5066/F7TB15V5)

### 378 L/person/day household water use (3.9x Denmark) strains rapidly growing coastal aquifers and Piedmont rivers

- **Bodies involved:** South Carolina Department of Environmental Services (SCDES â€” Bureau of Water); Public Service Commission of South Carolina (SC PSC); South Carolina Public Water Utilities (559 Community Systems)
- **Visible right now in:** Charleston, Myrtle Beach / Grand Strand (GSWSA), Greenville
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS)
- **Scorecard measures:** Water used at home, per person per day; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** Domestic public-supply deliveries average 100 GPCD (378 L/day) while explosive coastal and Upstate population growth pressures Lowcountry aquifers toward saltwater intrusion and stretches a $15.5B 20-year capital backlog.
- **Concrete South Carolina lever:** Adopt inclining-block outdoor irrigation tariffs and regional water-loss auditing across all 559 community systems.
- **Global benchmark contrast:** Denmark holds home water use to 97 L/person/day and water loss to 6.9% through volumetric pricing and a >10% leak penalty tax.
- [source](https://doi.org/10.5066/F7TB15V5)

## Notes and sources

**South Carolina Department of Environmental Services (SCDES â€” Bureau of Water)** (`scdes`) — South Carolina
  - Owns: Created from DHEC's July 2024 split, SCDES holds Safe Drinking Water Act primacy over 1,165 active public water systems (559 community systems), runs statewide PFAS surface-water and tap sampling, and ranks SRF drinking-water projects.
  - Limit: Cannot enforce SDWA limits on private domestic wells serving 1.18 million South Carolinians and relies on RIA for SRF loan administration. [source](https://des.sc.gov/programs/bureau-water/drinking-water)

**South Carolina Rural Infrastructure Authority (RIA â€” Office of Local Government)** (`sc_ria`) — South Carolina
  - Owns: Financially administers South Carolina's Drinking Water and Clean Water State Revolving Funds (DWSRF/CWSRF) and state water/sewer infrastructure grants for municipalities and special-purpose districts.
  - Limit: Relies largely on repayable SRF loans and periodic state/ARPA appropriations rather than a permanent grant pool sized to South Carolina's $15.5B 20-year backlog. [source](https://ria.sc.gov/)

**Public Service Commission of South Carolina (SC PSC)** (`sc_psc`) — South Carolina
  - Owns: Regulates rates, service territories, and capital cost recovery for investor-owned water and wastewater utilities operating in South Carolina.
  - Limit: Does not regulate rates of municipal water systems or public authorities (Columbia, Greenville, Charleston, Grand Strand, BJWSA) and does not set drinking-water health standards. [source](https://psc.sc.gov/)

**South Carolina Public Water Utilities (559 Community Systems)** (`local_utilities`) — South Carolina
  - Owns: Regional authorities and municipal utilities (Greenville 426k, Columbia 354k, Charleston 279k, Grand Strand 253k, Beaufort-Jasper 165k) plus hundreds of rural water districts operate plants and distribution mains.
  - Limit: Downstream river utilities cannot regulate upstream textile, chemical, and AFFF PFAS discharges flowing down the Pee Dee, Congaree, Edisto, and Savannah rivers. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=SC&p_systyp=CWS&p_act=Y)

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

**South Carolina Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`south_carolina_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $12.19M/yr
  - Bottleneck: Annual federal EPA base capitalization ($4.80 M DWSRF + $7.39 M CWSRF = $12.19 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**South Carolina Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`south_carolina_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $56.6M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($31.11 M DWSRF + $25.49 M CWSRF = $56.60 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**South Carolina Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`south_carolina_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $11.75M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($9.55 M DWSRF + $2.20 M CWSRF = $11.75 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**South Carolina Utility Rates & SCDES/RIA SRF Loans** (`sc_local_rates_and_ria`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers and RIA-administered SRF loans carry most of South Carolina's $15.5B 20-year backlog ($2,783/resident), now compounded by statewide PFAS treatment retrofits across 69 affected utilities. [source](https://ria.sc.gov/)
