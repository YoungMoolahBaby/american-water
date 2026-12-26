# North Carolina water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of North Carolina's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**5 North Carolina bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** North Carolina's EPA-surveyed infrastructure need ($41.1B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $41.1B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$2,055M/yr** ($41.1B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $23.61M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $138.4M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: North Carolina vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| North Carolina | NC DEQ Division of Water Resources â€” Public Water Supply Section | regulator | Holds SDWA primacy over 5,104 active public water systems (1,960 community systems), enforces the 2019 Chemours Fayetteville Works Consent Order (underground barrier wall + private-well filtration), and administers NPDES industrial discharge permits. | Cannot enforce federal SDWA tap limits on private domestic wells serving 2.41 million North Carolinians and faces legislative hurdles setting binding state PFAS MCLs faster than EPA. |
| North Carolina | NC State Water Infrastructure Authority (SWIA) & Division of Water Infrastructure | funder | Ranks and awards Drinking Water SRF, Clean Water SRF, Viable Utility Reserve consolidation grants, and EPA BIL Emerging Contaminants grants across North Carolina utilities. | Annual SRF and grant pots remain modest against North Carolina's $41.1B ($3,670/person) 20-year water and wastewater backlog. |
| North Carolina | NC Department of Health and Human Services (NC DHHS â€” Division of Public Health) | regulator | Issues private-well health advisories, coordinates county health department well permitting, and tracks PFAS/GenX and arsenic health guidance. | Does not hold public water system primacy and lacks authority to mandate universal testing or treatment of existing private domestic wells. |
| North Carolina | North Carolina Utilities Commission (NCUC) | regulator | Regulates rates, service quality, and capital recovery for investor-owned water and sewer utilities operating in North Carolina. | Does not regulate municipal utilities or regional authorities (Charlotte, Raleigh, Durham, Greensboro, Fayetteville PWC, CFPUA) and does not enforce environmental discharge permits. |
| North Carolina | North Carolina Municipal Utilities & Regional Authorities (1,960 Community Systems) | operator | Major municipal systems (Charlotte Water 1.21M, Raleigh 650k, Durham 333k, Greensboro 320k, Fayetteville PWC 226k) and ~1,950 local towns/authorities treat Piedmont and Coastal Plain rivers and groundwater. | Downstream Cape Fear and Neuse/Haw utilities cannot directly halt upstream industrial PFAS, GenX, or 1,4-dioxane discharges without NC DEQ permit enforcement. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| North Carolina Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | NC DEQ Division of Water Resources â€” Public Water Supply Section | pipes & plants | revolving loan (repaid) | $23.61M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($10.59 M DWSRF + $13.02 M CWSRF = $23.61 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| North Carolina Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | NC DEQ Division of Water Resources â€” Public Water Supply Section | pipes & plants | revolving loan (repaid) | $113.5M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($68.58 M DWSRF + $44.91 M CWSRF = $113.49 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| North Carolina Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | NC DEQ Division of Water Resources â€” Public Water Supply Section | pipes & plants | grant / settlement | $24.93M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($21.05 M DWSRF + $3.88 M CWSRF = $24.93 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| North Carolina Utility Rates, SWIA DWSRF/CWSRF & Viable Utility Reserve | North Carolina Municipal Utilities & Regional Authorities (1,960 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers carry most of North Carolina's $41.1B 20-year water and wastewater backlog ($3,670/resident â€” $20.0B drinking water + $21.1B clean water) as utilities like Greensboro, Fayetteville, Raleigh, and Durham fund multi-hundred-million-dollar PFAS GAC/RO plants. |

## Structural seams (where problems fall through)

### 4.15 million North Carolinians (46.4% tested across 117 utilities) exceed EPA's 4 ppt PFAS MCLs

- **Bodies involved:** NC DEQ Division of Water Resources â€” Public Water Supply Section; NC State Water Infrastructure Authority (SWIA) & Division of Water Infrastructure; North Carolina Municipal Utilities & Regional Authorities (1,960 Community Systems)
- **Visible right now in:** Greensboro, Fayetteville (PWC — Cape Fear River), Durham, Raleigh
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits; Public water systems meeting every federal health standard
- **What drops through the seam:** Industrial fluorochemical and textile discharges across the Cape Fear, Haw, and Neuse basins hit major Piedmont and coastal cities: Greensboro peaked at 35.6 ppt PFOS / 16.8 ppt PFHxS, Fayetteville PWC at 21.8 ppt PFOS / 19.1 ppt PFHxS / 11.0 ppt PFOA, Durham at 5.8/4.1 ppt, and Raleigh at 5.6 ppt PFOS (while downstream Wilmington CFPUA reached non-detect only after building its $43M Sweeney GAC plant and Brunswick County faced 5.8 ppt GenX).
- **Concrete North Carolina lever:** Enforce industrial pretreatment PFAS/1,4-dioxane limits in NC DEQ NPDES permits, expand Chemours polluter-pays cost recovery, and direct SWIA BIL Emerging Contaminants grants to regional GAC/RO builds.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across public drinking-water systems.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### 2.41 million North Carolinians (21.5% of state) drink from private wells outside SDWA protection

- **Bodies involved:** NC Department of Health and Human Services (NC DHHS â€” Division of Public Health); NC DEQ Division of Water Resources â€” Public Water Supply Section
- **Visible right now in:** Fayetteville (PWC — Cape Fear River), Greensboro
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), Arsenic, Nitrate (as N)
- **Scorecard measures:** People drinking from private wells; People served by water systems that tested above the federal PFAS limits
- **What drops through the seam:** North Carolina has one of the largest private-well populations in the U.S. (2.41M residents), exposing southeastern counties to Chemours air-deposited PFAS/GenX plumes and Piedmont/Coastal Plain wells to natural arsenic and agricultural nitrate without mandatory routine testing.
- **Concrete North Carolina lever:** Mandate certified PFAS, arsenic, and nitrate testing at rural home sale and expand Chemours/state-funded POU-RO and public-water main extensions across contaminated rural corridors.
- **Global benchmark contrast:** Singapore and the Netherlands connect >99.9% of households to continuously audited public water networks.
- [source](https://doi.org/10.5066/F7TB15V5)

### 1,960 separate community utilities split a $41.1B ($3,670/person) backlog with 49 health-violating CWS

- **Bodies involved:** NC DEQ Division of Water Resources â€” Public Water Supply Section; NC State Water Infrastructure Authority (SWIA) & Division of Water Infrastructure; North Carolina Utilities Commission (NCUC); North Carolina Municipal Utilities & Regional Authorities (1,960 Community Systems)
- **Visible right now in:** Charlotte (Charlotte Water), Raleigh, Durham, Greensboro, Fayetteville (PWC — Cape Fear River)
- **Hazards affected:** Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5), PFOA (PFAS), PFOS (PFAS)
- **Scorecard measures:** Separate public water systems; Drinking water and wastewater work needed over 20 years; Public water systems meeting every federal health standard
- **What drops through the seam:** Nearly 2,000 community systems (5,104 total PWS) leave 49 mostly small rural utilities (127k residents) failing EPA health standards while fast-growing Piedmont metros and hurricane-prone coastal/mountain towns confront $41.1B in 20-year water and sewer needs.
- **Concrete North Carolina lever:** Expand SWIA's Viable Utility Reserve (VUR) merger grants to consolidate financially distressed small systems into regional county and municipal hubs.
- **Global benchmark contrast:** The Netherlands consolidated >200 utilities into 10 regional public companies achieving 99.83% compliance.
- [source](https://data.epa.gov/efservice/WATER_SYSTEM/STATE_CODE/NC/PWS_ACTIVITY_CODE/A/COUNT/JSON)

### 265 L/person/day home water use (2.7x Denmark) & 15,260 projected lead/GRR lines amid rapid metro growth

- **Bodies involved:** NC DEQ Division of Water Resources â€” Public Water Supply Section; North Carolina Municipal Utilities & Regional Authorities (1,960 Community Systems)
- **Visible right now in:** Charlotte (Charlotte Water), Raleigh, Durham
- **Hazards affected:** Lead
- **Scorecard measures:** Water used at home, per person per day; Lead service lines still in the ground
- **What drops through the seam:** Rapid population growth across the Charlotte and Research Triangle corridors stresses interbasin reservoir allocations (Catawba, Neuse, Haw) at 265 L/day domestic deliveries while 15,260 remaining lead/GRR service lines await replacement before EPA's 2037 deadline.
- **Concrete North Carolina lever:** Pair NC DEQ interbasin-transfer permits with mandatory AWWA water-loss audits, tiered conservation pricing, and BIL LSLR funding for full GRR removal.
- **Global benchmark contrast:** Denmark holds household water use to 97 L/person/day and water loss to 6.9% through universal volumetric pricing.
- [source](https://doi.org/10.5066/F7TB15V5)

## Notes and sources

**NC DEQ Division of Water Resources â€” Public Water Supply Section** (`nc_deq_pws`) — North Carolina
  - Owns: Holds SDWA primacy over 5,104 active public water systems (1,960 community systems), enforces the 2019 Chemours Fayetteville Works Consent Order (underground barrier wall + private-well filtration), and administers NPDES industrial discharge permits.
  - Limit: Cannot enforce federal SDWA tap limits on private domestic wells serving 2.41 million North Carolinians and faces legislative hurdles setting binding state PFAS MCLs faster than EPA. [source](https://www.deq.nc.gov/about/divisions/water-resources/drinking-water)

**NC State Water Infrastructure Authority (SWIA) & Division of Water Infrastructure** (`nc_swia_dwi`) — North Carolina
  - Owns: Ranks and awards Drinking Water SRF, Clean Water SRF, Viable Utility Reserve consolidation grants, and EPA BIL Emerging Contaminants grants across North Carolina utilities.
  - Limit: Annual SRF and grant pots remain modest against North Carolina's $41.1B ($3,670/person) 20-year water and wastewater backlog. [source](https://www.deq.nc.gov/about/divisions/water-infrastructure)

**NC Department of Health and Human Services (NC DHHS â€” Division of Public Health)** (`nc_dhhs`) — North Carolina
  - Owns: Issues private-well health advisories, coordinates county health department well permitting, and tracks PFAS/GenX and arsenic health guidance.
  - Limit: Does not hold public water system primacy and lacks authority to mandate universal testing or treatment of existing private domestic wells. [source](https://epi.dph.ncdhhs.gov/oee/programs/wellwater.html)

**North Carolina Utilities Commission (NCUC)** (`nc_uc`) — North Carolina
  - Owns: Regulates rates, service quality, and capital recovery for investor-owned water and sewer utilities operating in North Carolina.
  - Limit: Does not regulate municipal utilities or regional authorities (Charlotte, Raleigh, Durham, Greensboro, Fayetteville PWC, CFPUA) and does not enforce environmental discharge permits. [source](https://www.ncuc.gov/)

**North Carolina Municipal Utilities & Regional Authorities (1,960 Community Systems)** (`local_utilities`) — North Carolina
  - Owns: Major municipal systems (Charlotte Water 1.21M, Raleigh 650k, Durham 333k, Greensboro 320k, Fayetteville PWC 226k) and ~1,950 local towns/authorities treat Piedmont and Coastal Plain rivers and groundwater.
  - Limit: Downstream Cape Fear and Neuse/Haw utilities cannot directly halt upstream industrial PFAS, GenX, or 1,4-dioxane discharges without NC DEQ permit enforcement. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=NC&p_systyp=CWS&p_act=Y)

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

**North Carolina Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`north_carolina_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $23.61M/yr
  - Bottleneck: Annual federal EPA base capitalization ($10.59 M DWSRF + $13.02 M CWSRF = $23.61 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**North Carolina Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`north_carolina_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $113.5M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($68.58 M DWSRF + $44.91 M CWSRF = $113.49 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**North Carolina Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`north_carolina_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $24.93M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($21.05 M DWSRF + $3.88 M CWSRF = $24.93 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**North Carolina Utility Rates, SWIA DWSRF/CWSRF & Viable Utility Reserve** (`nc_local_rates_and_swia_srf`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers carry most of North Carolina's $41.1B 20-year water and wastewater backlog ($3,670/resident â€” $20.0B drinking water + $21.1B clean water) as utilities like Greensboro, Fayetteville, Raleigh, and Durham fund multi-hundred-million-dollar PFAS GAC/RO plants. [source](https://www.deq.nc.gov/about/divisions/water-infrastructure)
