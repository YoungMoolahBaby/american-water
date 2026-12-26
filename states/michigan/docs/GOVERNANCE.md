# Michigan water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Michigan's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**6 Michigan bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 5 funding streams tracked, 3 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Michigan's EPA-surveyed infrastructure need ($31.3B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $31.3B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$1,565M/yr** ($31.3B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $39.79M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $334M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Michigan vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Michigan | Michigan Department of Environment, Great Lakes, and Energy (EGLE) | regulator | Enforces Michigan's Safe Drinking Water Act (Act 399), Michigan's stricter 12 ppb Lead and Copper Rule, 7 state PFAS MCLs, wastewater permits, and DWSRF/CWSRF infrastructure financing. | Cannot directly regulate ongoing testing of ~1.12 million private residential wells (~2.6M residents) and cannot prevent local rate shocks in shrinking industrial cities without state grant appropriations. |
| Michigan | Michigan Department of Health and Human Services (MDHHS) | planner | Issues public-health advisories for lead, PFAS, and private-well contaminants, distributes home water filters in impacted communities, and partners with 45 local health departments. | Does not regulate public water utilities or finance municipal treatment plants and lead-pipe replacements. |
| Michigan | Michigan PFAS Action Response Team (MPART) | planner | Coordinates seven state agencies (including EGLE and MDHHS) to investigate industrial and military PFAS plumes, test drinking water supplies, and publish statewide PFAS site tracking. | Is an interagency coordinating body without independent utility operating authority or permanent capital funding for municipal GAC/IX plants. |
| Michigan | Great Lakes Water Authority (GLWA) | operator | Regional wholesale water and wastewater authority serving nearly 40% of Michigan's population across Southeast Michigan (including Detroit, Flint, and over 100 suburban member communities). | Operates wholesale treatment and transmission mains rather than local city-owned distribution pipes or private lead service lines inside member municipalities. |
| Michigan | Michigan Local Community Water Systems (~1,385 systems) | operator | Cities, townships, and authorities operate local distribution mains, manage lead service line inventories and replacement programs, and set local retail water rates. | Shrinking older cities face massive legacy lead-pipe and main-replacement bills spread across smaller, lower-income ratepayer bases. |
| Michigan | Private Well Owners (~2.6 million Michiganders) | owner | Roughly 1.12 million households (~30% of Michigan) own, test, and pay to treat their own residential groundwater wells. | Exempt from the Safe Drinking Water Act; no statewide point-of-sale or periodic testing mandate exists for arsenic, nitrate, or PFAS. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked Great Lakes states do not need. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loop—catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state without legacy Rust Belt lead-pipe liabilities. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes meeting a 5 ppb lead bar. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, a 2 ppt sum-of-4-PFAS legal limit, and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Michigan Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Michigan Department of Environment, Great Lakes, and Energy (EGLE) | pipes & plants | revolving loan (repaid) | $39.79M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($8.77 M DWSRF + $31.02 M CWSRF = $39.79 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Michigan Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Michigan Department of Environment, Great Lakes, and Energy (EGLE) | pipes & plants | revolving loan (repaid) | $163.8M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($56.79 M DWSRF + $106.99 M CWSRF = $163.78 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Michigan Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Michigan Department of Environment, Great Lakes, and Energy (EGLE) | pipes & plants | grant / settlement | $26.67M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($17.43 M DWSRF + $9.24 M CWSRF = $26.67 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Federal IIJA Lead Service Line Replacement Allotment (Michigan) | Michigan Department of Environment, Great Lakes, and Energy (EGLE) | pipes & plants | grant / settlement | $143.5M total (Recent single-year federal IIJA LSLR allotment cycle (excludes other FY2022–2026 cycles)) | Full lead service line replacement | Replacing ~294,000 lead and galvanized service lines at ~$10,000–$15,000/line requires roughly $3B–$4.4B — far exceeding temporary federal IIJA allotments. |
| Michigan Local Water Rates, Municipal Bonds & EGLE SRF Loans | Michigan Local Community Water Systems (~1,385 systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Against $31.3B in 20-year EPA-surveyed infrastructure need (~$1.57B/yr), local water bills and repayable EGLE SRF loans carry most capital costs beyond federal FY 2026 EPA base capitalization ($39.79M/yr) and expiring IIJA allotments—driving severe affordability stress in older cities. |

## Structural seams (where problems fall through)

### Strict 12 ppb state lead mandate vs. ~$3B–$4.4B replacement burden on shrinking cities

- **Bodies involved:** Michigan Department of Environment, Great Lakes, and Energy (EGLE); Great Lakes Water Authority (GLWA); Michigan Local Community Water Systems (~1,385 systems)
- **Visible right now in:** Detroit, Flint
- **Hazards affected:** Lead
- **Scorecard measures:** Lead service lines still in the ground; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** GLWA delivers lead-free Great Lakes water to city borders, but ~294,000 buried lead/galvanized service lines sit inside local municipal grids and private yards, leaving lower-income cities facing billion-dollar replacement mandates.
- **Concrete Michigan lever:** Pair Michigan's strict 12 ppb Lead & Copper Rule with permanent state grant funding (not just loans) prioritized by lead-line density and household income, plus shared regional contracting across GLWA member cities.
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb lead bar across 10 consolidated regional public utilities that pool capital risk across urban and suburban ratepayers.
- [source](https://www.michigan.gov/egle/about/organization/drinking-water-and-environmental-health/community-water-supply/lead-and-copper-rule)

### Industrial & military PFAS plumes vs. small-utility capital capacity

- **Bodies involved:** Michigan Department of Environment, Great Lakes, and Energy (EGLE); Michigan PFAS Action Response Team (MPART); Michigan Local Community Water Systems (~1,385 systems)
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFNA (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above enforceable PFAS limits; Separate public water systems
- **What drops through the seam:** Michigan enacted 7 enforceable state PFAS MCLs in 2020 (ahead of EPA), yet tightening to EPA's 4 ppt PFOA/PFOS limit requires expensive GAC or ion-exchange upgrades across impacted groundwater communities.
- **Concrete Michigan lever:** Channel polluter-pays natural-resource settlements and state principal-forgiveness grants directly into shared regional PFAS treatment hubs.
- **Global benchmark contrast:** Denmark already enforces a 2 ppt sum-of-4-PFAS legal limit backed by national groundwater protection zones.
- [source](https://www.michigan.gov/pfasresponse/drinking-water/mcl)

### 2.6 million Michiganders (~30% of state) on private wells outside the Safe Drinking Water Act

- **Bodies involved:** Michigan Department of Environment, Great Lakes, and Energy (EGLE); Michigan Department of Health and Human Services (MDHHS); Private Well Owners (~2.6 million Michiganders)
- **Hazards affected:** Arsenic, Nitrate (as N), PFOA (PFAS)
- **Scorecard measures:** People drinking from private wells
- **What drops through the seam:** Nearly 1.12 million Michigan households draw groundwater with no mandatory periodic testing for naturally occurring arsenic (especially in the Thumb/southeast), agricultural nitrate, or industrial PFAS plumes.
- **Concrete Michigan lever:** Adopt statewide point-of-sale well water testing for arsenic, nitrate, lead, and PFAS paired with state-funded testing vouchers and POU reverse-osmosis grants for low-income rural households.
- **Global benchmark contrast:** Israel and Singapore put ~100% of households on regulated, continuously monitored public grids; Denmark pairs rural wells with national GEUS aquifer mapping.
- [source](https://www.michigan.gov/egle/about/organization/drinking-water-and-environmental-health/water-well-construction)

## Notes and sources

**Michigan Department of Environment, Great Lakes, and Energy (EGLE)** (`egle`) — Michigan
  - Owns: Enforces Michigan's Safe Drinking Water Act (Act 399), Michigan's stricter 12 ppb Lead and Copper Rule, 7 state PFAS MCLs, wastewater permits, and DWSRF/CWSRF infrastructure financing.
  - Limit: Cannot directly regulate ongoing testing of ~1.12 million private residential wells (~2.6M residents) and cannot prevent local rate shocks in shrinking industrial cities without state grant appropriations. [source](https://www.michigan.gov/egle/about/organization/drinking-water-and-environmental-health/community-water-supply)

**Michigan Department of Health and Human Services (MDHHS)** (`mdhhs`) — Michigan
  - Owns: Issues public-health advisories for lead, PFAS, and private-well contaminants, distributes home water filters in impacted communities, and partners with 45 local health departments.
  - Limit: Does not regulate public water utilities or finance municipal treatment plants and lead-pipe replacements. [source](https://www.michigan.gov/mdhhs)

**Michigan PFAS Action Response Team (MPART)** (`mpart`) — Michigan
  - Owns: Coordinates seven state agencies (including EGLE and MDHHS) to investigate industrial and military PFAS plumes, test drinking water supplies, and publish statewide PFAS site tracking.
  - Limit: Is an interagency coordinating body without independent utility operating authority or permanent capital funding for municipal GAC/IX plants. [source](https://www.michigan.gov/pfasresponse)

**Great Lakes Water Authority (GLWA)** (`glwa`) — Michigan
  - Owns: Regional wholesale water and wastewater authority serving nearly 40% of Michigan's population across Southeast Michigan (including Detroit, Flint, and over 100 suburban member communities).
  - Limit: Operates wholesale treatment and transmission mains rather than local city-owned distribution pipes or private lead service lines inside member municipalities. [source](https://www.glwater.org/)

**Michigan Local Community Water Systems (~1,385 systems)** (`local_utilities`) — Michigan
  - Owns: Cities, townships, and authorities operate local distribution mains, manage lead service line inventories and replacement programs, and set local retail water rates.
  - Limit: Shrinking older cities face massive legacy lead-pipe and main-replacement bills spread across smaller, lower-income ratepayer bases. [source](https://www.michigan.gov/egle/about/organization/drinking-water-and-environmental-health/community-water-supply)

**Private Well Owners (~2.6 million Michiganders)** (`private_well_owners`) — Michigan
  - Owns: Roughly 1.12 million households (~30% of Michigan) own, test, and pay to treat their own residential groundwater wells.
  - Limit: Exempt from the Safe Drinking Water Act; no statewide point-of-sale or periodic testing mandate exists for arsenic, nitrate, or PFAS. [source](https://www.michigan.gov/egle/about/organization/drinking-water-and-environmental-health/water-well-construction)

**Israel Water Authority** (`israel_water_authority`) — Israel
  - Owns: Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations.
  - Limit: Relies on coastal Mediterranean desalination access that landlocked Great Lakes states do not need. [source](https://documents1.worldbank.org/curated/en/657531504204943236/pdf/Water-management-in-Israel-key-innovations-and-lessons-learned-for-water-scarce-countries.pdf)

**PUB, Singapore's National Water Agency** (`singapore_pub`) — Singapore
  - Owns: Single national statutory board running the entire water loop—catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs.
  - Limit: Operates in a dense island city-state without legacy Rust Belt lead-pipe liabilities. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)

**10 Dutch Public Regional Drinking Water Companies (Vewin)** (`nl_drinking_water_companies`) — Netherlands
  - Owns: Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes meeting a 5 ppb lead bar.
  - Limit: Do not directly regulate upstream farm runoff or industrial PFAS discharges. [source](https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf)

**Danish Waterworks & National Groundwater Framework (DANVA / GEUS)** (`dk_waterworks_framework`) — Denmark
  - Owns: Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, a 2 ppt sum-of-4-PFAS legal limit, and a >10% water-loss penalty tax.
  - Limit: Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. [source](https://www.danva.dk/vandital)

**Michigan Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`michigan_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $39.79M/yr
  - Bottleneck: Annual federal EPA base capitalization ($8.77 M DWSRF + $31.02 M CWSRF = $39.79 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Michigan Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`michigan_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $163.8M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($56.79 M DWSRF + $106.99 M CWSRF = $163.78 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Michigan Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`michigan_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $26.67M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($17.43 M DWSRF + $9.24 M CWSRF = $26.67 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Federal IIJA Lead Service Line Replacement Allotment (Michigan)** (`iija_lslr_michigan`)
  - pipes & plants · grant / settlement · one-time / finite pot · $143.5M total (Recent single-year federal IIJA LSLR allotment cycle (excludes other FY2022–2026 cycles))
  - Bottleneck: Replacing ~294,000 lead and galvanized service lines at ~$10,000–$15,000/line requires roughly $3B–$4.4B — far exceeding temporary federal IIJA allotments. [source](https://www.epa.gov/ground-water-and-drinking-water/seventh-drinking-water-infrastructure-needs-survey-and-assessment)

**Michigan Local Water Rates, Municipal Bonds & EGLE SRF Loans** (`local_utility_rates`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Against $31.3B in 20-year EPA-surveyed infrastructure need (~$1.57B/yr), local water bills and repayable EGLE SRF loans carry most capital costs beyond federal FY 2026 EPA base capitalization ($39.79M/yr) and expiring IIJA allotments—driving severe affordability stress in older cities. [source](https://www.michigan.gov/egle/about/organization/finance/state-revolving-fund)
