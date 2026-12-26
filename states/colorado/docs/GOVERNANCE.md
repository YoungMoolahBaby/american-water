# Colorado water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Colorado's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**5 Colorado bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Colorado's EPA-surveyed infrastructure need ($31.2B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $31.2B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$1,560M/yr** ($31.2B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $12.5M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $78.6M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Colorado vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Colorado | Colorado Department of Public Health and Environment (CDPHE â€” Water Quality Control Division) | regulator | Holds Safe Drinking Water Act primacy over 2,276 active public water systems (1,060 community systems), enforces drinking-water MCLs and PFAS monitoring rules, and oversees Denver Water's EPA lead variance. | Cannot enforce SDWA limits on private domestic wells serving 286k rural/mountain residents and does not allocate prior-appropriation river water rights. |
| Colorado | Colorado Division of Water Resources (Office of the State Engineer) | regulator | Administers Colorado's prior-appropriation water-rights doctrine, interstate river compacts (Colorado, South Platte, Arkansas, Rio Grande), reservoir operations, and well-permitting across 7 water divisions. | Regulates legal water rights and physical diversion priority rather than drinking-water treatment quality or municipal pipe financing. |
| Colorado | Colorado Water Conservation Board (CWCB) | regulator | Leads the Colorado Water Plan, funds conservation, turf-replacement, and water-supply storage projects, and coordinates Colorado River drought contingency planning. | Does not hold SDWA enforcement authority and does not directly administer federal DWSRF treatment loans. |
| Colorado | Colorado Water Resources and Power Development Authority (CWRPDA) | funder | Issues revenue bonds and partners with CDPHE and DOLA to finance Colorado's Drinking Water Revolving Fund (DWRF) and Water Pollution Control Revolving Fund (WPCRF), including BIL lead and PFAS allocations. | Provides primarily repayable loans and limited principal forgiveness against Colorado's $31.2B ($5,189/person) 20-year water and wastewater backlog. |
| Colorado | Colorado Public Water Utilities & Special Districts (1,060 Community Systems) | operator | Major Front Range utilities (Denver Water 1.29M, Aurora 533k, Colorado Springs 464k, Thornton 226k, Westminster 202k) plus hundreds of mountain and plains special districts build trans-basin pipelines, reuse plants, and treatment works. | Small rural plains and mountain districts struggle with compliance (58 CWS health violators and 21 EPA Serious Violators) and face steep unit costs for PFAS, arsenic, and radionuclide upgrades. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Colorado Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Colorado Department of Public Health and Environment (CDPHE â€” Water Quality Control Division) | pipes & plants | revolving loan (repaid) | $12.5M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($6.73 M DWSRF + $5.77 M CWSRF = $12.50 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Colorado Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Colorado Department of Public Health and Environment (CDPHE â€” Water Quality Control Division) | pipes & plants | revolving loan (repaid) | $63.5M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($43.60 M DWSRF + $19.90 M CWSRF = $63.50 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Colorado Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Colorado Department of Public Health and Environment (CDPHE â€” Water Quality Control Division) | pipes & plants | grant / settlement | $15.1M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($13.38 M DWSRF + $1.72 M CWSRF = $15.10 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Colorado Local Water Rates & CWRPDA DWRF Loans | Colorado Public Water Utilities & Special Districts (1,060 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers and repayable CWRPDA revolving loans shoulder most of Colorado's $31.2B 20-year backlog ($5,189/resident), leaving small plains and mountain utilities squeezed between arid-supply scarcity and new PFAS/lead compliance. |

## Structural seams (where problems fall through)

### Arid Colorado averages 466 L/person/day home water use (3.3x Singapore) amid Colorado River scarcity

- **Bodies involved:** Colorado Division of Water Resources (Office of the State Engineer); Colorado Water Conservation Board (CWCB); Colorado Public Water Utilities & Special Districts (1,060 Community Systems)
- **Visible right now in:** Denver, Aurora, Colorado Springs, Westminster
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS)
- **Scorecard measures:** Water used at home, per person per day; Treated wastewater that is used again
- **What drops through the seam:** Colorado public-supply domestic deliveries average 466 L/person/day (123.1 GPCD â€” top-10 highest in the U.S.) even as Front Range cities depend heavily on over-allocated Colorado River trans-basin diversions and declining snowpack.
- **Concrete Colorado lever:** Scale CWCB turf-removal mandates, universal tiered outdoor-irrigation pricing, and direct/indirect potable reuse (expanding Aurora's Prairie Waters model with advanced GAC/RO PFAS polishing).
- **Global benchmark contrast:** Singapore holds home water use to 141 L/day with 40% NEWater capacity; Israel holds home use to 152 L/day with 87% wastewater reuse.
- [source](https://doi.org/10.5066/F7TB15V5)

### 528,933 Coloradans (8.4% tested) exceed EPA 4 ppt PFAS MCLs in downstream rivers & AFFF plumes

- **Bodies involved:** Colorado Department of Public Health and Environment (CDPHE â€” Water Quality Control Division); Colorado Water Resources and Power Development Authority (CWRPDA); Colorado Public Water Utilities & Special Districts (1,060 Community Systems)
- **Visible right now in:** Thornton, Aurora
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits; Public water systems meeting every federal health standard
- **What drops through the seam:** While high-altitude snowmelt supplies (Denver, Colorado Springs, Westminster) test non-detect for PFAS, downstream Front Range systems like Thornton (7.1 ppt PFOA / 5.0 ppt PFOS / 5.9 ppt PFHxS) and military AFFF corridors south of Colorado Springs face federal MCL exceedances.
- **Concrete Colorado lever:** Enforce CDPHE industrial PFAS pretreatment limits upstream of South Platte and Fountain Creek intakes and direct BIL Emerging Contaminants funds to affected Front Range and Security/Widefield treatment plants.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across public water systems.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### $31.2B 20-year backlog ($5,189/resident) leaves 58 mostly small community systems violating health standards

- **Bodies involved:** Colorado Department of Public Health and Environment (CDPHE â€” Water Quality Control Division); Colorado Water Resources and Power Development Authority (CWRPDA); Colorado Public Water Utilities & Special Districts (1,060 Community Systems)
- **Visible right now in:** Colorado Springs, Denver
- **Hazards affected:** Arsenic, Combined Radium (226 + 228), Nitrate (as N), Lead
- **Scorecard measures:** Drinking water and wastewater work needed over 20 years; Public water systems meeting every federal health standard; Separate public water systems
- **What drops through the seam:** Colorado's five largest Front Range utilities maintain zero recent health violations, yet 58 of 1,060 active CWS (5.5%, 28,688 residents) recorded recent health-based SDWA violations (21 EPA Serious Violators) across scattered plains and mountain districts facing natural radium, arsenic, and a $5,189/person backlog.
- **Concrete Colorado lever:** Use CWRPDA principal-forgiveness grants and regional special-district interconnections to bring small plains/mountain systems under shared certified operators and treatment hubs.
- **Global benchmark contrast:** The Netherlands consolidated >200 utilities into 10 regional public companies achieving 99.83% statutory compliance.
- [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=CO&p_systyp=CWS&p_act=Y)

### Colorado Springs hits 5.7 ppb tap lead (above Dutch 5 ppb cap) while Denver's variance program drives lead down

- **Bodies involved:** Colorado Department of Public Health and Environment (CDPHE â€” Water Quality Control Division); Colorado Water Resources and Power Development Authority (CWRPDA); Colorado Public Water Utilities & Special Districts (1,060 Community Systems)
- **Visible right now in:** Denver, Aurora, Colorado Springs
- **Hazards affected:** Lead
- **Scorecard measures:** Lead service lines still in the ground
- **What drops through the seam:** Denver Water's EPA-approved Lead Reduction Program (free customer-side replacement plus pitcher filters) holds Denver at 3.6 ppb (Jun 2026), whereas Colorado Springs sits at 5.7 ppb (Dec 2025; 6.8 ppb in 2021) and Aurora rose to 4.7 ppb (Jun 2026) with 24,017 projected lead/GRR lines statewide.
- **Concrete Colorado lever:** Replicate Denver Water's no-cost private-side replacement model across Colorado Springs, Pueblo, and older Front Range neighborhoods using CWRPDA BIL LSLR funds.
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb tap-lead cap and eliminated nearly all lead service lines.
- [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/CO0121150/JSON)

## Notes and sources

**Colorado Department of Public Health and Environment (CDPHE â€” Water Quality Control Division)** (`cdphe_wqcd`) — Colorado
  - Owns: Holds Safe Drinking Water Act primacy over 2,276 active public water systems (1,060 community systems), enforces drinking-water MCLs and PFAS monitoring rules, and oversees Denver Water's EPA lead variance.
  - Limit: Cannot enforce SDWA limits on private domestic wells serving 286k rural/mountain residents and does not allocate prior-appropriation river water rights. [source](https://cdphe.colorado.gov/water-quality)

**Colorado Division of Water Resources (Office of the State Engineer)** (`co_dwr`) — Colorado
  - Owns: Administers Colorado's prior-appropriation water-rights doctrine, interstate river compacts (Colorado, South Platte, Arkansas, Rio Grande), reservoir operations, and well-permitting across 7 water divisions.
  - Limit: Regulates legal water rights and physical diversion priority rather than drinking-water treatment quality or municipal pipe financing. [source](https://dwr.colorado.gov/)

**Colorado Water Conservation Board (CWCB)** (`co_cwcb`) — Colorado
  - Owns: Leads the Colorado Water Plan, funds conservation, turf-replacement, and water-supply storage projects, and coordinates Colorado River drought contingency planning.
  - Limit: Does not hold SDWA enforcement authority and does not directly administer federal DWSRF treatment loans. [source](https://cwcb.colorado.gov/)

**Colorado Water Resources and Power Development Authority (CWRPDA)** (`cwrpda`) — Colorado
  - Owns: Issues revenue bonds and partners with CDPHE and DOLA to finance Colorado's Drinking Water Revolving Fund (DWRF) and Water Pollution Control Revolving Fund (WPCRF), including BIL lead and PFAS allocations.
  - Limit: Provides primarily repayable loans and limited principal forgiveness against Colorado's $31.2B ($5,189/person) 20-year water and wastewater backlog. [source](https://www.cwrpda.com/)

**Colorado Public Water Utilities & Special Districts (1,060 Community Systems)** (`local_utilities`) — Colorado
  - Owns: Major Front Range utilities (Denver Water 1.29M, Aurora 533k, Colorado Springs 464k, Thornton 226k, Westminster 202k) plus hundreds of mountain and plains special districts build trans-basin pipelines, reuse plants, and treatment works.
  - Limit: Small rural plains and mountain districts struggle with compliance (58 CWS health violators and 21 EPA Serious Violators) and face steep unit costs for PFAS, arsenic, and radionuclide upgrades. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=CO&p_systyp=CWS&p_act=Y)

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

**Colorado Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`colorado_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $12.5M/yr
  - Bottleneck: Annual federal EPA base capitalization ($6.73 M DWSRF + $5.77 M CWSRF = $12.50 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Colorado Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`colorado_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $63.5M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($43.60 M DWSRF + $19.90 M CWSRF = $63.50 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Colorado Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`colorado_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $15.1M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($13.38 M DWSRF + $1.72 M CWSRF = $15.10 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Colorado Local Water Rates & CWRPDA DWRF Loans** (`co_local_rates_and_cwrpda`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers and repayable CWRPDA revolving loans shoulder most of Colorado's $31.2B 20-year backlog ($5,189/resident), leaving small plains and mountain utilities squeezed between arid-supply scarcity and new PFAS/lead compliance. [source](https://www.cwrpda.com/)
