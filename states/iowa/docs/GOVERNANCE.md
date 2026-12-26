# Iowa water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Iowa's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**4 Iowa bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Iowa's EPA-surveyed infrastructure need ($22.4B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $22.4B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$1,120M/yr** ($22.4B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $15.54M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $85.49M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Iowa vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Iowa | Iowa Department of Natural Resources (Iowa DNR) | regulator | Holds Safe Drinking Water Act primacy over 1,826 active public water systems (1,083 community systems), runs Iowa's PFAS Action Plan, and ranks State Revolving Fund drinking-water and wastewater projects. | Cannot enforce federal SDWA rules on private domestic wells serving 494k rural Iowans and lacks regulatory authority over nonpoint agricultural tile-drainage nitrate runoff. |
| Iowa | Iowa Finance Authority (IFA â€” State Revolving Fund) | funder | Co-administers Iowa's Drinking Water and Clean Water State Revolving Funds with Iowa DNR, issuing revenue bonds and low-interest loans plus BIL principal forgiveness for pipe and treatment upgrades. | Provides primarily repayable debt rather than recurring grants sized to Iowa's $22.4B ($6,917/person) 20-year water and wastewater backlog. |
| Iowa | Iowa Utilities Commission (IUC) | regulator | Regulates rates, service rules, and capital recovery for investor-owned water utilities in Iowa (such as Iowa-American Water serving Davenport and the Quad Cities). | Does not regulate rates or capital budgets of municipal utilities (Des Moines, Cedar Rapids, Sioux City, Waterloo) and does not set drinking-water health standards. |
| Iowa | Iowa Public Water Utilities (1,083 Community Systems) | operator | Municipal boards (Des Moines Water Works / Central Iowa Water Works, Cedar Rapids, Sioux City, Waterloo), rural water associations, and Iowa-American Water run treatment plants, nitrate removal systems, and distribution pipes. | Downstream municipal utilities cannot regulate upstream agricultural drainage districts, forcing city ratepayers to pay for nitrate removal, PFAS retrofits, and 95,724 lead-line replacements. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Iowa Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Iowa Department of Natural Resources (Iowa DNR) | pipes & plants | revolving loan (repaid) | $15.54M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($5.78 M DWSRF + $9.76 M CWSRF = $15.54 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Iowa Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Iowa Department of Natural Resources (Iowa DNR) | pipes & plants | revolving loan (repaid) | $71.1M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($37.42 M DWSRF + $33.68 M CWSRF = $71.10 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Iowa Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Iowa Department of Natural Resources (Iowa DNR) | pipes & plants | grant / settlement | $14.39M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($11.49 M DWSRF + $2.91 M CWSRF = $14.39 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Iowa Local Water Rates & IFA/DNR SRF Loans | Iowa Public Water Utilities (1,083 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Iowa carries a $22.4B 20-year EPA backlog ($6,917 per resident â€” top 6 highest per-capita burden in the U.S.) paid overwhelmingly by local ratepayers via IFA SRF debt and utility bonds. |

## Structural seams (where problems fall through)

### $22.4B 20-year backlog ($6,917/resident â€” #6 highest per capita in U.S.) strains 1,083 small systems

- **Bodies involved:** Iowa Department of Natural Resources (Iowa DNR); Iowa Finance Authority (IFA â€” State Revolving Fund); Iowa Public Water Utilities (1,083 Community Systems)
- **Visible right now in:** Des Moines, Cedar Rapids, Sioux City
- **Hazards affected:** Lead, Nitrate (as N), PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** Drinking water and wastewater work needed over 20 years; Separate public water systems
- **What drops through the seam:** EPA DWINSA ($10.1B) plus CWNS ($12.3B) equals $6,917 per Iowan across 1,083 community water systems, leaving small rural towns unable to afford nitrate, PFAS, and lead-pipe upgrades without steep water-rate spikes.
- **Concrete Iowa lever:** Pair IFA SRF principal forgiveness with regional joint-production authorities (like Central Iowa Water Works) so small systems pool treatment plants and engineering scale.
- **Global benchmark contrast:** The Netherlands consolidated >200 utilities into 10 regional public companies achieving 99.83% statutory compliance.
- [source](https://www.epa.gov/system/files/other-files/2023-09/7th%20DWINSA%20Total%20Need.xlsx)

### Sioux City (35 ppt PFHxS), Waterloo (13 ppt PFHxS), and Davenport (4.1 ppt PFOA) breach EPA PFAS limits

- **Bodies involved:** Iowa Department of Natural Resources (Iowa DNR); Iowa Finance Authority (IFA â€” State Revolving Fund); Iowa Utilities Commission (IUC); Iowa Public Water Utilities (1,083 Community Systems)
- **Visible right now in:** Sioux City, Waterloo, Davenport / Quad Cities (Iowa-American)
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits; Public water systems meeting every federal health standard
- **What drops through the seam:** EPA UCMR 5 detected PFAS above federal 4 ppt / 10 ppt MCLs across 405,784 Iowans (16.4% of tested population), led by Sioux City (35.0 ppt PFHxS, 6.0 ppt PFOA, 4.3 ppt PFOS), Waterloo (13.0 ppt PFHxS), and Davenport (4.1 ppt PFOA).
- **Concrete Iowa lever:** Direct BIL Emerging Contaminants SRF grants and manufacturer settlement recoveries to GAC/ion-exchange wellhead treatment in Sioux City, Waterloo, and affected river towns.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across ~99% groundwater utilities backed by national aquifer mapping.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### 95,724 projected lead/GRR service lines (29.6 per 1,000 residents) hide behind low 90th-pct lead tests

- **Bodies involved:** Iowa Department of Natural Resources (Iowa DNR); Iowa Finance Authority (IFA â€” State Revolving Fund); Iowa Utilities Commission (IUC); Iowa Public Water Utilities (1,083 Community Systems)
- **Visible right now in:** Des Moines, Davenport / Quad Cities (Iowa-American), Cedar Rapids, Sioux City, Waterloo
- **Hazards affected:** Lead
- **Scorecard measures:** Lead service lines still in the ground; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** Iowa ranks in the worst 10 states nationally for lead service line density (74,143 lead + 21,581 GRR lines). Orthophosphate keeps 90th-percentile tap lead low across major cities (0.0â€“2.0 ppb; Cedar Rapids dropped from 5.62 ppb in 2023 to 1.62 ppb in 2025), masking massive curb-to-tap removal costs ahead of 2037.
- **Concrete Iowa lever:** Expand IFA BIL lead-service-line principal forgiveness and require full curb-to-tap replacement whenever mains or private lines are disturbed.
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb lead cap and eliminated nearly all lead service lines across 10 consolidated regional utilities.
- [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx)

### Agricultural tile-drainage nitrate shifts massive treatment costs onto cities and 494k private-well residents

- **Bodies involved:** Iowa Department of Natural Resources (Iowa DNR); Iowa Public Water Utilities (1,083 Community Systems)
- **Visible right now in:** Des Moines, Cedar Rapids
- **Hazards affected:** Nitrate (as N), Arsenic
- **Scorecard measures:** People drinking from private wells
- **What drops through the seam:** Intensive row-crop tile drainage drives recurring >10 ppm raw-river nitrate spikes in the Raccoon and Des Moines Rivers â€” forcing Des Moines Water Works to run expensive ion-exchange denitrification and triggering regional lawn bans â€” while 494k rural private-well Iowans (15.3%) have zero mandatory SDWA nitrate testing.
- **Concrete Iowa lever:** Pair measurable watershed nutrient-reduction targets and wetland/bioreactor funding upstream of drinking-water intakes with expanded county Grants-to-Counties private-well testing and RO cost-share.
- **Global benchmark contrast:** Denmark maps every drinking-water recharge zone nationally and protects groundwater capture zones to keep nitrate out of raw water before treatment.
- [source](https://doi.org/10.5066/F7TB15V5)

## Notes and sources

**Iowa Department of Natural Resources (Iowa DNR)** (`iowa_dnr`) — Iowa
  - Owns: Holds Safe Drinking Water Act primacy over 1,826 active public water systems (1,083 community systems), runs Iowa's PFAS Action Plan, and ranks State Revolving Fund drinking-water and wastewater projects.
  - Limit: Cannot enforce federal SDWA rules on private domestic wells serving 494k rural Iowans and lacks regulatory authority over nonpoint agricultural tile-drainage nitrate runoff. [source](https://www.iowadnr.gov/Environmental-Protection/Water-Quality/Drinking-Water-Compliance)

**Iowa Finance Authority (IFA â€” State Revolving Fund)** (`iowa_ifa`) — Iowa
  - Owns: Co-administers Iowa's Drinking Water and Clean Water State Revolving Funds with Iowa DNR, issuing revenue bonds and low-interest loans plus BIL principal forgiveness for pipe and treatment upgrades.
  - Limit: Provides primarily repayable debt rather than recurring grants sized to Iowa's $22.4B ($6,917/person) 20-year water and wastewater backlog. [source](https://www.iowasrf.com/)

**Iowa Utilities Commission (IUC)** (`iowa_iuc`) — Iowa
  - Owns: Regulates rates, service rules, and capital recovery for investor-owned water utilities in Iowa (such as Iowa-American Water serving Davenport and the Quad Cities).
  - Limit: Does not regulate rates or capital budgets of municipal utilities (Des Moines, Cedar Rapids, Sioux City, Waterloo) and does not set drinking-water health standards. [source](https://iuc.iowa.gov/)

**Iowa Public Water Utilities (1,083 Community Systems)** (`local_utilities`) — Iowa
  - Owns: Municipal boards (Des Moines Water Works / Central Iowa Water Works, Cedar Rapids, Sioux City, Waterloo), rural water associations, and Iowa-American Water run treatment plants, nitrate removal systems, and distribution pipes.
  - Limit: Downstream municipal utilities cannot regulate upstream agricultural drainage districts, forcing city ratepayers to pay for nitrate removal, PFAS retrofits, and 95,724 lead-line replacements. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=IA&p_systyp=CWS&p_act=Y)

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

**Iowa Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`iowa_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $15.54M/yr
  - Bottleneck: Annual federal EPA base capitalization ($5.78 M DWSRF + $9.76 M CWSRF = $15.54 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Iowa Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`iowa_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $71.1M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($37.42 M DWSRF + $33.68 M CWSRF = $71.10 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Iowa Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`iowa_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $14.39M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($11.49 M DWSRF + $2.91 M CWSRF = $14.39 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Iowa Local Water Rates & IFA/DNR SRF Loans** (`ia_local_rates_and_srf`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Iowa carries a $22.4B 20-year EPA backlog ($6,917 per resident â€” top 6 highest per-capita burden in the U.S.) paid overwhelmingly by local ratepayers via IFA SRF debt and utility bonds. [source](https://www.iowasrf.com/)
