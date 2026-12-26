# Utah water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Utah's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**5 Utah bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Utah's EPA-surveyed infrastructure need ($15B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $15B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$750M/yr** ($15B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $7.64M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $46.77M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Utah vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Utah | Utah DEQ â€” Division of Drinking Water & Drinking Water Board (DDW) | regulator | Holds SDWA primacy over 1,184 active public water systems (555 community systems), oversees PFAS and lead compliance, and administers Utah's Drinking Water SRF loans and disadvantaged-community grants. | Cannot regulate water-right diversions (State Engineer does) or enforce testing on 61,378 Utahns on private domestic wells. |
| Utah | Utah DNR â€” Division of Water Rights (Office of the State Engineer) | regulator | Administers surface-water and groundwater appropriation rights across the Great Salt Lake and Colorado River basins and licenses well drillers. | Does not enforce Safe Drinking Water Act health standards (DEQ/DDW does) or set retail municipal water rates. |
| Utah | Utah DNR â€” Division of Water Resources (DWRe) | planner | Leads long-range Utah water planning, Great Salt Lake watershed conservation programs, turf buybacks, and secondary-water metering grants. | Does not hold direct statutory power to override local property-tax subsidies that keep retail water rates artificially low. |
| Utah | Utah Public Service Commission (PSC) | regulator | Regulates rates and service territories for private investor-owned water utilities in Utah. | Does not regulate municipal utilities or regional Water Conservancy Districts (Salt Lake City, Jordan Valley WCD, Provo, St. George), which serve nearly all Utahns. |
| Utah | Utah Municipal Utilities & Water Conservancy Districts (555 Community Systems) | operator | Major Wasatch Front and southern Utah utilities (Salt Lake City 384k, Granger-Hunter 121k, West Jordan 117k, Provo 116k, St. George 105k) and regional conservancy districts (JVWCD, CUWCD, WCWCD) run reservoirs, wells, and pipelines. | Heavy reliance on property-tax levies by water conservancy districts suppresses volumetric water-rate price signals, sustaining 640 L/day residential consumption. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Utah Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Utah DEQ â€” Division of Drinking Water & Drinking Water Board (DDW) | pipes & plants | revolving loan (repaid) | $7.64M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($3.84 M DWSRF + $3.80 M CWSRF = $7.64 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Utah Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Utah DEQ â€” Division of Drinking Water & Drinking Water Board (DDW) | pipes & plants | revolving loan (repaid) | $38M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $13.11 M CWSRF = $38.00 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Utah Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Utah DEQ â€” Division of Drinking Water & Drinking Water Board (DDW) | pipes & plants | grant / settlement | $8.77M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $1.13 M CWSRF = $8.77 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Utah Utility Rates, Water Conservancy Property Taxes & DEQ/DDW SRF | Utah Municipal Utilities & Water Conservancy Districts (555 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers and water-conservancy property taxes carry Utah's $15.0B 20-year water and wastewater backlog ($4,239/resident: $5.24B drinking water + $9.73B clean water) while masking volumetric conservation incentives. |

## Structural seams (where problems fall through)

### #2 highest home water use in the U.S. (640 L/day) & property-tax subsidies starve the Great Salt Lake

- **Bodies involved:** Utah DNR â€” Division of Water Resources (DWRe); Utah DNR â€” Division of Water Rights (Office of the State Engineer); Utah Municipal Utilities & Water Conservancy Districts (555 Community Systems)
- **Visible right now in:** Salt Lake City, Provo, St. George, West Jordan
- **Hazards affected:** Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5)
- **Scorecard measures:** Water used at home, per person per day; Treated wastewater that is used again; Supply that does not depend on the weather
- **What drops through the seam:** Utah's 640 L/person/day residential use (4.5x Singapore's 141 L/day) is fueled by historically unmetered secondary lawn irrigation and conservancy-district property-tax subsidies, accelerating Great Salt Lake shrinkage (toxic dust risk) and Virgin River / Colorado River shortages.
- **Concrete Utah lever:** Complete statewide secondary-water metering (HB 242), phase out property-tax subsidies in favor of steep tiered volumetric pricing, and scale potable/agricultural wastewater reuse and turf bans like SNWA.
- **Global benchmark contrast:** Israel reuses 87% of treated wastewater under full-cost volumetric tariffs, and Singapore holds urban household demand to 141 L/day.
- [source](https://water.utah.gov/)

### Salt Lake City (18.2 ppt PFHxS / 7.1 ppt PFOS) drives 94% of Utah's 409k-resident PFAS exceedance

- **Bodies involved:** Utah DEQ â€” Division of Drinking Water & Drinking Water Board (DDW); Utah Municipal Utilities & Water Conservancy Districts (555 Community Systems)
- **Visible right now in:** Salt Lake City
- **Hazards affected:** PFHxS (PFAS), PFOS (PFAS), PFOA (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits
- **What drops through the seam:** EPA UCMR 5 identified 4 of 129 tested Utah systems (409,152 residents, 11.7%) over 2024 EPA PFAS MCLs â€” overwhelmingly Salt Lake City (384k: 18.2 ppt PFHxS & 7.1 ppt PFOS), plus South Davis WD (12.0 ppt PFHxS), Park City (6.7 ppt PFOS / 4.8 ppt PFOA), and Hildale (26.0 ppt PFOS / 22.0 ppt PFHxS).
- **Concrete Utah lever:** Deploy DEQ/DDW BIL Emerging Contaminants grants for wellhead GAC/ion-exchange treatment in Salt Lake City, Park City, and Hildale before EPA's 2029 deadline.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across public groundwater systems.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### $15.0B ($4,239/person) 20-year backlog across 555 utilities & 12 health-violating rural systems

- **Bodies involved:** Utah DEQ â€” Division of Drinking Water & Drinking Water Board (DDW); Utah Public Service Commission (PSC); Utah Municipal Utilities & Water Conservancy Districts (555 Community Systems)
- **Visible right now in:** West Valley City (Granger-Hunter ID), West Jordan, St. George
- **Hazards affected:** Arsenic, Nitrate (as N)
- **Scorecard measures:** Drinking water and wastewater work needed over 20 years; Public water systems meeting every federal health standard; Separate public water systems
- **What drops through the seam:** Rapid growth across the Wasatch Front and St. George pushes Utah's 20-year capital need to $15.0B ($9.73B clean water + $5.24B drinking water), while 12 of 520 active CWS (41,396 residents) and 5 Serious Violators struggle with rural arsenic, nitrate, and treatment compliance.
- **Concrete Utah lever:** Condition DWRe/DDW state infrastructure funding on regional system consolidation, full-cost rate planning, and binding per-capita conservation benchmarks.
- **Global benchmark contrast:** The Netherlands consolidated >200 utilities into 10 regional public companies achieving 99.83% compliance.
- [source](https://www.epa.gov/system/files/other-files/2023-09/7th%20DWINSA%20Total%20Need.xlsx)

### 1,022 projected lead/GRR pipes & 61k rural Utahns on unregulated private wells

- **Bodies involved:** Utah DEQ â€” Division of Drinking Water & Drinking Water Board (DDW); Utah DNR â€” Division of Water Rights (Office of the State Engineer)
- **Visible right now in:** Provo, Salt Lake City
- **Hazards affected:** Lead, Arsenic, Nitrate (as N)
- **Scorecard measures:** Lead service lines still in the ground; People drinking from private wells
- **What drops through the seam:** Utah has one of the lowest buried lead-line totals in the nation (308 lead + 714 GRR), yet Provo sits at 4.3 ppb tap lead and 61,378 rural residents on private domestic wells face naturally occurring Great Basin arsenic without SDWA monitoring.
- **Concrete Utah lever:** Eliminate all 1,022 lead/GRR lines early using DDW BIL grants and pair State Engineer well-drilling permits with mandatory initial arsenic/nitrate testing.
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb lead cap with near-zero lead lines, while Denmark maps aquifers nationally.
- [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx)

## Notes and sources

**Utah DEQ â€” Division of Drinking Water & Drinking Water Board (DDW)** (`ut_ddw`) — Utah
  - Owns: Holds SDWA primacy over 1,184 active public water systems (555 community systems), oversees PFAS and lead compliance, and administers Utah's Drinking Water SRF loans and disadvantaged-community grants.
  - Limit: Cannot regulate water-right diversions (State Engineer does) or enforce testing on 61,378 Utahns on private domestic wells. [source](https://deq.utah.gov/division-drinking-water)

**Utah DNR â€” Division of Water Rights (Office of the State Engineer)** (`ut_dwri`) — Utah
  - Owns: Administers surface-water and groundwater appropriation rights across the Great Salt Lake and Colorado River basins and licenses well drillers.
  - Limit: Does not enforce Safe Drinking Water Act health standards (DEQ/DDW does) or set retail municipal water rates. [source](https://waterrights.utah.gov/)

**Utah DNR â€” Division of Water Resources (DWRe)** (`ut_dwre`) — Utah
  - Owns: Leads long-range Utah water planning, Great Salt Lake watershed conservation programs, turf buybacks, and secondary-water metering grants.
  - Limit: Does not hold direct statutory power to override local property-tax subsidies that keep retail water rates artificially low. [source](https://water.utah.gov/)

**Utah Public Service Commission (PSC)** (`ut_psc`) — Utah
  - Owns: Regulates rates and service territories for private investor-owned water utilities in Utah.
  - Limit: Does not regulate municipal utilities or regional Water Conservancy Districts (Salt Lake City, Jordan Valley WCD, Provo, St. George), which serve nearly all Utahns. [source](https://psc.utah.gov/)

**Utah Municipal Utilities & Water Conservancy Districts (555 Community Systems)** (`local_utilities`) — Utah
  - Owns: Major Wasatch Front and southern Utah utilities (Salt Lake City 384k, Granger-Hunter 121k, West Jordan 117k, Provo 116k, St. George 105k) and regional conservancy districts (JVWCD, CUWCD, WCWCD) run reservoirs, wells, and pipelines.
  - Limit: Heavy reliance on property-tax levies by water conservancy districts suppresses volumetric water-rate price signals, sustaining 640 L/day residential consumption. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=UT&p_systyp=CWS&p_act=Y)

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

**Utah Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`utah_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $7.64M/yr
  - Bottleneck: Annual federal EPA base capitalization ($3.84 M DWSRF + $3.80 M CWSRF = $7.64 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Utah Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`utah_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $38M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $13.11 M CWSRF = $38.00 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Utah Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`utah_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $8.77M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $1.13 M CWSRF = $8.77 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Utah Utility Rates, Water Conservancy Property Taxes & DEQ/DDW SRF** (`ut_local_rates_property_tax_and_ddw_srf`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers and water-conservancy property taxes carry Utah's $15.0B 20-year water and wastewater backlog ($4,239/resident: $5.24B drinking water + $9.73B clean water) while masking volumetric conservation incentives. [source](https://deq.utah.gov/drinking-water/financial-assistance)
