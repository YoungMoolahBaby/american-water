# New York water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of New York's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**5 New York bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** New York's EPA-surveyed infrastructure need ($89.1B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $89.1B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$4,455M/yr** ($89.1B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $97.58M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $450.3M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: New York vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| New York | New York State Department of Health (NYSDOH) | regulator | Holds Safe Drinking Water Act primacy over 7,784 active public water systems (2,253 community systems), enforces New York's landmark Aug 2020 state MCLs (10 ppt PFOA, 10 ppt PFOS, 1 ppb 1,4-dioxane), and oversees county health department sanitary inspections. | Cannot enforce public drinking-water MCLs on private domestic wells serving 2.50 million upstate/rural New Yorkers and does not operate municipal plants or set water rates. |
| New York | New York State Department of Environmental Conservation (NYSDEC) | regulator | Permits water withdrawals, protects watersheds and sole-source aquifers, and runs Superfund / environmental remediation for industrial PFAS and solvent plumes contaminating wellfields. | Does not hold SDWA tap-water primacy (NYSDOH does) and cannot directly finance municipal treatment upgrades. |
| New York | New York State Environmental Facilities Corporation (EFC) | funder | Administers New York's Drinking Water and Clean Water State Revolving Funds (DWSRF/CWSRF) alongside state Water Infrastructure Improvement (WIIA) grants for municipal PFAS treatment, lead-line replacement, and sewer upgrades. | Even multi-billion-dollar state grant packages cover only a fraction of New York's $89.1B 20-year EPA backlog (#2 largest in the U.S.). |
| New York | New York State Public Service Commission (NYPSC) | regulator | Regulates rates, service quality, and capital recovery for investor-owned water utilities (such as Veolia Water New York and Liberty Utilities NY). | Does not regulate rates or capital budgets of municipal systems (NYC DEP, Suffolk County Water Authority, Buffalo, Monroe County) and does not set health MCLs. |
| New York | New York Public Water Utilities (2,253 Community Systems) | operator | Massive regional systems (NYC DEP 8.27M, Suffolk County Water Authority 1.10M, MCWA 525k, Buffalo 276k) plus over 2,200 village, town, and private systems operate reservoirs, wellfields, treatment plants, and distribution pipes. | Aging city utilities face tens of billions in tunnel, lead-line, and sewer upgrades while small upstate systems struggle with operator capacity and financing. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| New York Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | New York State Department of Health (NYSDOH) | pipes & plants | revolving loan (repaid) | $97.58M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($17.95 M DWSRF + $79.63 M CWSRF = $97.58 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| New York Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | New York State Department of Health (NYSDOH) | pipes & plants | revolving loan (repaid) | $390.9M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($116.25 M DWSRF + $274.66 M CWSRF = $390.91 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| New York Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | New York State Department of Health (NYSDOH) | pipes & plants | grant / settlement | $59.4M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($35.69 M DWSRF + $23.71 M CWSRF = $59.40 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| New York Local Water Rates & EFC SRF/WIIA Financing | New York Public Water Utilities (2,253 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers and municipal debt shoulder most of New York's $89.1B 20-year backlog ($4,454/resident â€” #2 largest total backlog in the U.S.), spanning NYC water tunnels, 383,390 lead/GRR lines, and Long Island/Hudson Valley PFAS plants. |

## Structural seams (where problems fall through)

### NYC sits at 10.0 ppb tap lead (2x Dutch cap) alongside 383,390 buried New York lead/GRR lines

- **Bodies involved:** New York State Department of Health (NYSDOH); New York State Environmental Facilities Corporation (EFC); New York Public Water Utilities (2,253 Community Systems)
- **Visible right now in:** New York City, Monroe County (Rochester Suburbs), Buffalo
- **Hazards affected:** Lead
- **Scorecard measures:** Lead service lines still in the ground; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** NYC's Catskill/Delaware mountain water arrives pristine at the city gate, yet private lead service lines push NYC's 90th-percentile tap lead to 10.0 ppb (Dec 2024; 11.0 ppb in 2022â€“2023) â€” right on EPA's Nov 2027 10 ppb LCRI action level â€” while Monroe County sits at 5.0 ppb and 383,390 lead/GRR lines remain buried statewide.
- **Concrete New York lever:** Fund full curb-to-tap private-side lead-line replacement through NYC DEP and EFC WIIA/BIL grants so property-owner cost barriers stop stalling replacement ahead of 2037.
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb lead cap and eliminated nearly all lead service lines across 10 consolidated regional utilities.
- [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/NY7003493/JSON)

### Long Island & Rockland aquifers still breach NYSDOH's 10 ppt and EPA's 4 ppt PFAS limits across 2.46M New Yorkers

- **Bodies involved:** New York State Department of Health (NYSDOH); New York State Department of Environmental Conservation (NYSDEC); New York State Environmental Facilities Corporation (EFC); New York State Public Service Commission (NYPSC); New York Public Water Utilities (2,253 Community Systems)
- **Visible right now in:** Suffolk County (Long Island), Rockland County (Veolia NY)
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), PFNA (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits; Public water systems meeting every federal health standard
- **What drops through the seam:** While NYC's upstate reservoirs test non-detect for PFAS, EPA UCMR 5 found 52 NY utilities (2.46M residents, 14.4% tested) over EPA's 4 ppt limits â€” including Suffolk County (17.4 ppt PFOS / 10.8 ppt PFHxS / 6.5 ppt PFOA) and Veolia Water NY (14.0 ppt PFOA peak plus four active 2025â€“Apr 2026 NYSDOH 10 ppt PFOA MCL violations).
- **Concrete New York lever:** Finalize NYSDOH's proposed 4 ppt PFOA/PFOS update, enforce NYSDEC Superfund polluter-pays cost recovery against Long Island and Hudson Valley PFAS sources, and prioritize EFC emerging-contaminant grants for affected wellfields.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across ~99% groundwater utilities backed by national aquifer mapping.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### $89.1B 20-year backlog (#2 in the U.S. at $4,454/person) spans 2,253 separate community systems

- **Bodies involved:** New York State Department of Health (NYSDOH); New York State Environmental Facilities Corporation (EFC); New York Public Water Utilities (2,253 Community Systems)
- **Visible right now in:** New York City, Buffalo, Monroe County (Rochester Suburbs)
- **Hazards affected:** Lead, PFOA (PFAS), PFOS (PFAS), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5)
- **Scorecard measures:** Drinking water and wastewater work needed over 20 years; Separate public water systems; Public water systems meeting every federal health standard
- **What drops through the seam:** New York has $35.1B in drinking-water need plus $53.9B in clean-water need across 2,253 active CWS (7,784 total active PWS), with 53 CWS logging recent health-based SDWA violations (including Monroe County's Jan 2025 LCR treatment violation).
- **Concrete New York lever:** Sustain dedicated multi-year WIIA capital grants at EFC and incentivize intermunicipal consolidation among tiny upstate town and village water districts.
- **Global benchmark contrast:** The Netherlands consolidated >200 utilities into 10 regional public companies achieving 99.83% statutory compliance.
- [source](https://www.epa.gov/system/files/other-files/2023-09/7th%20DWINSA%20Total%20Need.xlsx)

### 2.50 million upstate and rural New Yorkers (12.5%) drink from private wells outside SDWA protection

- **Bodies involved:** New York State Department of Health (NYSDOH); New York State Department of Environmental Conservation (NYSDEC)
- **Visible right now in:** Suffolk County (Long Island), Rockland County (Veolia NY)
- **Hazards affected:** Arsenic, Nitrate (as N), PFOA (PFAS), PFOS (PFAS)
- **Scorecard measures:** People drinking from private wells
- **What drops through the seam:** One in eight New Yorkers relies on a private domestic well exempt from NYSDOH public-system MCL testing â€” exposing rural Hudson Valley, Finger Lakes, and Eastern Long Island households to unmonitored PFAS, nitrate, and arsenic.
- **Concrete New York lever:** Require certified water-quality testing at rural home sale statewide (expanding existing local county ordinances) and subsidize point-of-use treatment or public-main extensions near mapped NYSDEC plumes.
- **Global benchmark contrast:** Singapore and the Netherlands connect >99.9% of households to audited public networks.
- [source](https://doi.org/10.5066/F7TB15V5)

## Notes and sources

**New York State Department of Health (NYSDOH)** (`nysdoh`) — New York
  - Owns: Holds Safe Drinking Water Act primacy over 7,784 active public water systems (2,253 community systems), enforces New York's landmark Aug 2020 state MCLs (10 ppt PFOA, 10 ppt PFOS, 1 ppb 1,4-dioxane), and oversees county health department sanitary inspections.
  - Limit: Cannot enforce public drinking-water MCLs on private domestic wells serving 2.50 million upstate/rural New Yorkers and does not operate municipal plants or set water rates. [source](https://www.health.ny.gov/environmental/water/drinking/)

**New York State Department of Environmental Conservation (NYSDEC)** (`nysdec`) — New York
  - Owns: Permits water withdrawals, protects watersheds and sole-source aquifers, and runs Superfund / environmental remediation for industrial PFAS and solvent plumes contaminating wellfields.
  - Limit: Does not hold SDWA tap-water primacy (NYSDOH does) and cannot directly finance municipal treatment upgrades. [source](https://dec.ny.gov/environmental-protection/water)

**New York State Environmental Facilities Corporation (EFC)** (`nys_efc`) — New York
  - Owns: Administers New York's Drinking Water and Clean Water State Revolving Funds (DWSRF/CWSRF) alongside state Water Infrastructure Improvement (WIIA) grants for municipal PFAS treatment, lead-line replacement, and sewer upgrades.
  - Limit: Even multi-billion-dollar state grant packages cover only a fraction of New York's $89.1B 20-year EPA backlog (#2 largest in the U.S.). [source](https://efc.ny.gov/)

**New York State Public Service Commission (NYPSC)** (`nypsc`) — New York
  - Owns: Regulates rates, service quality, and capital recovery for investor-owned water utilities (such as Veolia Water New York and Liberty Utilities NY).
  - Limit: Does not regulate rates or capital budgets of municipal systems (NYC DEP, Suffolk County Water Authority, Buffalo, Monroe County) and does not set health MCLs. [source](https://dps.ny.gov/water)

**New York Public Water Utilities (2,253 Community Systems)** (`local_utilities`) — New York
  - Owns: Massive regional systems (NYC DEP 8.27M, Suffolk County Water Authority 1.10M, MCWA 525k, Buffalo 276k) plus over 2,200 village, town, and private systems operate reservoirs, wellfields, treatment plants, and distribution pipes.
  - Limit: Aging city utilities face tens of billions in tunnel, lead-line, and sewer upgrades while small upstate systems struggle with operator capacity and financing. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=NY&p_systyp=CWS&p_act=Y)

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

**New York Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`new_york_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $97.58M/yr
  - Bottleneck: Annual federal EPA base capitalization ($17.95 M DWSRF + $79.63 M CWSRF = $97.58 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**New York Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`new_york_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $390.9M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($116.25 M DWSRF + $274.66 M CWSRF = $390.91 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**New York Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`new_york_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $59.4M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($35.69 M DWSRF + $23.71 M CWSRF = $59.40 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**New York Local Water Rates & EFC SRF/WIIA Financing** (`ny_local_rates_and_efc`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers and municipal debt shoulder most of New York's $89.1B 20-year backlog ($4,454/resident â€” #2 largest total backlog in the U.S.), spanning NYC water tunnels, 383,390 lead/GRR lines, and Long Island/Hudson Valley PFAS plants. [source](https://efc.ny.gov/)
