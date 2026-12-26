# West Virginia water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of West Virginia's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**5 West Virginia bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 6 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** West Virginia's EPA-surveyed infrastructure need ($15.7B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $15.7B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$785M/yr** ($15.7B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring SRF baseline loan repayments (CWSRF + DWTRF) | $63.09M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $74.67M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: West Virginia vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| West Virginia | WV Bureau for Public Health — Office of Environmental Health Services (OEHS) | regulator | Holds federal Safe Drinking Water Act primacy for 413 active community systems and non-community systems; reviews water-plant design, sanitary surveys, source-water protection plans, and Drinking Water Treatment Revolving Fund (DWTRF) project rankings. | Cannot enforce drinking-water MCLs on West Virginia's ~391,591 private domestic well residents and cannot directly order utility consolidations or set customer rates. |
| West Virginia | West Virginia Department of Environmental Protection (WVDEP) | regulator | Administers the Clean Water Act (NPDES industrial and coal-mine permits), the Clean Water State Revolving Fund (CWSRF), the Aboveground Storage Tank Act (enacted after the 2014 Elk River MCHM spill), and West Virginia's PFAS Action Plan. | Does not regulate finished tap water at the meter (handled by BPH/OEHS) and has not enacted state drinking-water PFAS MCLs ahead of EPA's 2029 federal deadline. |
| West Virginia | Public Service Commission of West Virginia (WVPSC) | regulator | Regulates rates, service reliability, and the 15% unaccounted-for water loss rule (150CSR7) for Public Service Districts, investor-owned utilities (WVAWC), and smaller municipal boards; exercises statutory authority under Senate Bill 739 to order takeover of distressed/failing utilities by capable proximate utilities. | Does not issue grant money to buy down capital costs; rate-funded repairs alone can make bills unaffordable in shrinking Appalachian coalfield communities. |
| West Virginia | WV Infrastructure & Jobs Development Council (IJDC) & Water Development Authority (WDA) | funder | Acts as the state's project clearinghouse and bond fiduciary, coordinating WV Infrastructure Fund grants, severance-tax bond debt service, and the 20% state match required to draw federal EPA CWSRF and DWTRF capitalization grants. | Cannot cover West Virginia's $15.7B 20-year pipe and plant backlog ($785M/yr, $8,889/resident — highest per capita in the Lower 48) from baseline state appropriations alone. |
| West Virginia | 413 Community Utilities (Public Service Districts, Municipal Boards, & WVAWC) | operator | Operate treatment plants, mountain booster stations, storage tanks, and distribution pipes. Investor-owned WV American Water serves Charleston (~209k) and Huntington (~99k) with >$130M/yr statewide capital investment, while hundreds of small rural PSDs and town boards run aging systems across rugged terrain. | Small rural PSDs with declining populations lack the rate base, operator bench, and borrowing capacity to fix 30–50% water loss or comply with new PFAS and DBP rules without consolidation and heavy grant subsidy. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loop—catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| West Virginia Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | WV Bureau for Public Health — Office of Environmental Health Services (OEHS) | pipes & plants | revolving loan (repaid) | $15.09M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($3.84 M DWSRF + $11.25 M CWSRF = $15.09 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| West Virginia Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | WV Bureau for Public Health — Office of Environmental Health Services (OEHS) | pipes & plants | revolving loan (repaid) | $63.68M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $38.79 M CWSRF = $63.68 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| West Virginia Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | WV Bureau for Public Health — Office of Environmental Health Services (OEHS) | pipes & plants | grant / settlement | $10.99M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $3.35 M CWSRF = $10.99 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| WV Clean Water State Revolving Fund (CWSRF — Baseline Repayments) | West Virginia Department of Environmental Protection (WVDEP) | pipes & plants | revolving loan (repaid) | $40M/yr | Watershed, recharge & source protection | Repayable loans (~$40M/yr baseline internal repayment capacity before annual federal EPA grants and state IJDC match); small distressed PSDs often cannot afford even low-interest debt without principal forgiveness. |
| WV Drinking Water Treatment Revolving Fund (DWTRF — Baseline Repayments) | WV Bureau for Public Health — Office of Environmental Health Services (OEHS) | pipes & plants | revolving loan (repaid) | $8M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant | Baseline internal loan repayments (~$8M/yr before annual EPA capitalization grants and IJDC match) are dwarfed by West Virginia's $785M/yr 20-year pipe and plant need; recurring state grant totals (IJDC / EEGF) vary by legislative session and are not yet fixed as a permanent baseline. |
| West Virginia Local Utility Water Rates & Revenue Bonds | 413 Community Utilities (Public Service Districts, Municipal Boards, & WVAWC) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers carry nearly all capital costs not covered by grants — creating acute rate-shock in rural counties with shrinking populations and $8,889/resident in 20-year infrastructure backlog. |

## Structural seams (where problems fall through)

### 103 failing utilities and 152 EPA Serious Violators across shrinking rural PSDs

- **Bodies involved:** WV Bureau for Public Health — Office of Environmental Health Services (OEHS); Public Service Commission of West Virginia (WVPSC); WV Infrastructure & Jobs Development Council (IJDC) & Water Development Authority (WDA); 413 Community Utilities (Public Service Districts, Municipal Boards, & WVAWC)
- **Visible right now in:** Charleston (Kanawha Valley)
- **Hazards affected:** Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5), Lead
- **Scorecard measures:** Public water systems meeting every federal health standard; Separate public water systems; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** Nearly 1 in 4 active WV community systems (103 of 413, serving 205,917 people) recorded 3-year federal health violations and 152 are EPA Serious Violators — the worst systemic failure rate in the Lower 48. Shrinking coalfield PSDs cannot afford operators, debt service, or compliance upgrades on their own.
- **Concrete West Virginia lever:** Accelerate WVPSC Senate Bill 739 distressed-utility regional consolidation (following WVAWC's Sept 2025 absorption of Armstrong PSD & Montgomery Heights) paired with permanent IJDC principal-forgiveness grants so receiving systems do not push rate shock onto low-income households.
- **Global benchmark contrast:** The Netherlands consolidated over 200 local utilities into 10 regional public water companies achieving 99.83% statutory compliance without rural insolvency.
- [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=WV&p_systyp=CWS&p_act=Y)

### Legacy Ohio River industrial PFOA (C8) & PFAS exceed federal limits with no state MCL

- **Bodies involved:** West Virginia Department of Environmental Protection (WVDEP); WV Bureau for Public Health — Office of Environmental Health Services (OEHS); 413 Community Utilities (Public Service Districts, Municipal Boards, & WVAWC)
- **Visible right now in:** Parkersburg, Huntington
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits; Public water systems meeting every federal health standard
- **What drops through the seam:** EPA UCMR 5 July 2026 testing shows 21 of 103 tested WV utilities (155,628 residents, 13.0% of tested population) exceeded 2024 federal PFAS MCLs — led by Parkersburg Utility Board at 29.1 ppt average / 46.5 ppt peak PFOA (11.6x the 4 ppt legal limit) and Huntington hitting a 4.3 ppt peak in 2025. West Virginia still has no state drinking-water PFAS MCL ahead of EPA's 2029 deadline.
- **Concrete West Virginia lever:** Pair WVDEP industrial NPDES pretreatment limits along the Ohio River corridor with dedicated DWTRF/IJDC emerging-contaminant grants for GAC and anion-exchange upgrades well before April 2029.
- **Global benchmark contrast:** Denmark already enforces a binding 2 ppt legal limit for the sum of 4 PFAS nationwide; Michigan enacted 7 state PFAS MCLs in 2020 and cut its UCMR 5 exceedance population share to 3.5%.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### High surface-water disinfection byproduct peaks and mountain distribution water loss

- **Bodies involved:** Public Service Commission of West Virginia (WVPSC); WV Bureau for Public Health — Office of Environmental Health Services (OEHS); 413 Community Utilities (Public Service Districts, Municipal Boards, & WVAWC)
- **Visible right now in:** Charleston (Kanawha Valley), Huntington
- **Hazards affected:** Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5), Lead, Sodium
- **Scorecard measures:** Treated water lost between the plant and the customer; Drinking water and wastewater work needed over 20 years; Public water systems meeting every federal health standard
- **What drops through the seam:** Long Appalachian distribution mains and heavy river-water chlorination drive summer TTHM spikes over 100 ppb even in WV's flagship systems (Charleston 101.2 ppb peak; Huntington 73.0 ppb LRAA / 103.1 ppb peak — 91% of the 80 ppb federal limit), while many smaller PSDs lose 30–50% of treated water despite WVPSC's 15% water-loss rule (150CSR7).
- **Concrete West Virginia lever:** Enforce mandatory DMA acoustic leak detection and precursor-removal GAC polishing tied to WVPSC 150CSR7 15% water-loss compliance plans, and require published annual statewide water-loss totals.
- **Global benchmark contrast:** Denmark enforces a financial penalty tax above 10% water loss (holding national leaks to 6.9%), and the Netherlands runs chlorine-free distribution pipes at 6.5% loss.
- [source](https://www.amwater.com/ccr/huntington.pdf)

### 391,591 West Virginians (22.2%) drink from unregulated private domestic wells

- **Bodies involved:** WV Bureau for Public Health — Office of Environmental Health Services (OEHS); West Virginia Department of Environmental Protection (WVDEP)
- **Hazards affected:** Arsenic, Nitrate (as N), Manganese, Lead
- **Scorecard measures:** People drinking from private wells
- **What drops through the seam:** More than 1 in 5 West Virginians rely on private domestic wells outside the federal Safe Drinking Water Act — exposed to legacy coal-mine drainage, oil and gas brine, bacteria, and heavy metals with no required state testing or treatment subsidy.
- **Concrete West Virginia lever:** Fund free WV BPH private-well testing clinics in coalfield and rural counties alongside point-of-sale well disclosure and low-income NSF-58/53 filter vouchers.
- **Global benchmark contrast:** Denmark and the Netherlands bring nearly 100% of rural residents onto inspected regional systems or strictly monitored groundwater protection zones.
- [source](https://doi.org/10.5066/F7TB15V5)

## Notes and sources

**WV Bureau for Public Health — Office of Environmental Health Services (OEHS)** (`wv_bph_oehs`) — West Virginia
  - Owns: Holds federal Safe Drinking Water Act primacy for 413 active community systems and non-community systems; reviews water-plant design, sanitary surveys, source-water protection plans, and Drinking Water Treatment Revolving Fund (DWTRF) project rankings.
  - Limit: Cannot enforce drinking-water MCLs on West Virginia's ~391,591 private domestic well residents and cannot directly order utility consolidations or set customer rates. [source](https://oehs.wvdhhr.org/eed/)

**West Virginia Department of Environmental Protection (WVDEP)** (`wv_dep`) — West Virginia
  - Owns: Administers the Clean Water Act (NPDES industrial and coal-mine permits), the Clean Water State Revolving Fund (CWSRF), the Aboveground Storage Tank Act (enacted after the 2014 Elk River MCHM spill), and West Virginia's PFAS Action Plan.
  - Limit: Does not regulate finished tap water at the meter (handled by BPH/OEHS) and has not enacted state drinking-water PFAS MCLs ahead of EPA's 2029 federal deadline. [source](https://dep.wv.gov/WWE/Pages/default.aspx)

**Public Service Commission of West Virginia (WVPSC)** (`wv_psc`) — West Virginia
  - Owns: Regulates rates, service reliability, and the 15% unaccounted-for water loss rule (150CSR7) for Public Service Districts, investor-owned utilities (WVAWC), and smaller municipal boards; exercises statutory authority under Senate Bill 739 to order takeover of distressed/failing utilities by capable proximate utilities.
  - Limit: Does not issue grant money to buy down capital costs; rate-funded repairs alone can make bills unaffordable in shrinking Appalachian coalfield communities. [source](https://www.psc.state.wv.us/)

**WV Infrastructure & Jobs Development Council (IJDC) & Water Development Authority (WDA)** (`wv_ijdc_wda`) — West Virginia
  - Owns: Acts as the state's project clearinghouse and bond fiduciary, coordinating WV Infrastructure Fund grants, severance-tax bond debt service, and the 20% state match required to draw federal EPA CWSRF and DWTRF capitalization grants.
  - Limit: Cannot cover West Virginia's $15.7B 20-year pipe and plant backlog ($785M/yr, $8,889/resident — highest per capita in the Lower 48) from baseline state appropriations alone. [source](https://www.wvinfrastructure.com/)

**413 Community Utilities (Public Service Districts, Municipal Boards, & WVAWC)** (`local_utilities`) — West Virginia
  - Owns: Operate treatment plants, mountain booster stations, storage tanks, and distribution pipes. Investor-owned WV American Water serves Charleston (~209k) and Huntington (~99k) with >$130M/yr statewide capital investment, while hundreds of small rural PSDs and town boards run aging systems across rugged terrain.
  - Limit: Small rural PSDs with declining populations lack the rate base, operator bench, and borrowing capacity to fix 30–50% water loss or comply with new PFAS and DBP rules without consolidation and heavy grant subsidy. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=WV&p_systyp=CWS&p_act=Y)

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

**West Virginia Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`west_virginia_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $15.09M/yr
  - Bottleneck: Annual federal EPA base capitalization ($3.84 M DWSRF + $11.25 M CWSRF = $15.09 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**West Virginia Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`west_virginia_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $63.68M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $38.79 M CWSRF = $63.68 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**West Virginia Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`west_virginia_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $10.99M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $3.35 M CWSRF = $10.99 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**WV Clean Water State Revolving Fund (CWSRF — Baseline Repayments)** (`wv_cwsrf_revolving`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $40M/yr
  - Bottleneck: Repayable loans (~$40M/yr baseline internal repayment capacity before annual federal EPA grants and state IJDC match); small distressed PSDs often cannot afford even low-interest debt without principal forgiveness. [source](https://www.wvinfrastructure.com/)

**WV Drinking Water Treatment Revolving Fund (DWTRF — Baseline Repayments)** (`wv_dwtrf_revolving`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $8M/yr
  - Bottleneck: Baseline internal loan repayments (~$8M/yr before annual EPA capitalization grants and IJDC match) are dwarfed by West Virginia's $785M/yr 20-year pipe and plant need; recurring state grant totals (IJDC / EEGF) vary by legislative session and are not yet fixed as a permanent baseline. [source](https://www.wvinfrastructure.com/)

**West Virginia Local Utility Water Rates & Revenue Bonds** (`local_utility_rates`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers carry nearly all capital costs not covered by grants — creating acute rate-shock in rural counties with shrinking populations and $8,889/resident in 20-year infrastructure backlog. [source](https://www.psc.state.wv.us/)
