# Wisconsin water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Wisconsin's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**4 Wisconsin bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Wisconsin's EPA-surveyed infrastructure need ($23.8B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $23.8B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$1,190M/yr** ($23.8B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $26.08M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $128.8M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Wisconsin vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Wisconsin | Wisconsin Department of Natural Resources (WI DNR) | regulator | Holds federal Safe Drinking Water Act primacy over 10,619 active public water systems (1,051 community systems), enforces ch. NR 809 drinking-water MCLs and ch. NR 812 well-drilling codes, and ranks Safe Drinking Water Loan Program projects. | Cannot enforce public drinking-water MCLs on private domestic wells serving 1.60 million residents and cannot unilaterally raise utility rates to fund lead or PFAS treatment. |
| Wisconsin | Public Service Commission of Wisconsin (PSC) | regulator | Uniquely regulates water rates, service rules, and major capital construction authorizations for both municipal and investor-owned water utilities across Wisconsin. | Does not set drinking-water health standards or run municipal water plants, and its rate-case reviews add a separate approval layer for capital upgrades. |
| Wisconsin | Wisconsin Department of Administration (DOA â€” Environmental Improvement Fund) | funder | Co-administers bond financing and loan disbursements for the Safe Drinking Water Loan Program (SDWLP) and Clean Water Fund Program alongside WI DNR. | Provides repayable loans and limited principal forgiveness rather than a unified statewide grant pool sized to Wisconsin's $23.8B 20-year backlog. |
| Wisconsin | Wisconsin Local Public Water Systems (1,051 Community Systems) | operator | Municipal utilities from Milwaukee Water Works (626k) and Madison Water Utility (272k) down to rural village groundwater systems operate plants, maintain mains, and fund local lead-line and PFAS upgrades. | Small and mid-size utilities lack regional economies of scale, cannot regulate upstream farm nitrate or industrial PFAS plumes, and face PSC rate scrutiny on large capital builds. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Wisconsin Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Wisconsin Department of Natural Resources (WI DNR) | pipes & plants | revolving loan (repaid) | $26.08M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($6.58 M DWSRF + $19.50 M CWSRF = $26.08 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Wisconsin Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Wisconsin Department of Natural Resources (WI DNR) | pipes & plants | revolving loan (repaid) | $109.9M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($42.62 M DWSRF + $67.27 M CWSRF = $109.89 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Wisconsin Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Wisconsin Department of Natural Resources (WI DNR) | pipes & plants | grant / settlement | $18.89M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($13.08 M DWSRF + $5.81 M CWSRF = $18.89 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Wisconsin PSC-Regulated Local Rates & SDWLP Financing | Wisconsin Local Public Water Systems (1,051 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers and Safe Drinking Water Loan Program (SDWLP) debt carry most of Wisconsin's $23.8B 20-year backlog ($3,985/resident); municipal utilities must obtain PSC approval for rate hikes and major capital authorizations. |

## Structural seams (where problems fall through)

### 193,389 projected lead/GRR lines (32.4 per 1,000 residents) concentrate in legacy cities like Milwaukee

- **Bodies involved:** Wisconsin Department of Natural Resources (WI DNR); Public Service Commission of Wisconsin (PSC); Wisconsin Department of Administration (DOA â€” Environmental Improvement Fund); Wisconsin Local Public Water Systems (1,051 Community Systems)
- **Visible right now in:** Milwaukee, Madison, Green Bay
- **Hazards affected:** Lead
- **Scorecard measures:** Lead service lines still in the ground; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** Wisconsin carries 193,389 projected lead and GRR service lines (32.4 per 1,000 people â€” top 5 worst density in the U.S.). Milwaukee passes EPA's 15 ppb rule at 5.3 ppb while failing the Dutch 5 ppb bar with ~65,000 lead pipes still in the ground; Madison proved full removal works (1.8 ppb).
- **Concrete Wisconsin lever:** Pair DNR/DOA principal-forgiveness SDWLP allocations with streamlined PSC private-side LSLR tariff authority so cities can replace curb-to-tap lines at full speed ahead of the 2037 LCRI deadline.
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb tap-lead cap and eliminated nearly all lead service lines across 10 consolidated regional utilities.
- [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx)

### Groundwater cities jump from Wisconsin's 2022 70 ppt PFAS ceiling to EPA's 4 ppt / 10 ppt rules

- **Bodies involved:** Wisconsin Department of Natural Resources (WI DNR); Public Service Commission of Wisconsin (PSC); Wisconsin Local Public Water Systems (1,051 Community Systems)
- **Visible right now in:** Eau Claire, La Crosse, Madison
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits; Public water systems meeting every federal health standard
- **What drops through the seam:** While Lake Michigan cities (Milwaukee, Green Bay) show non-detect PFAS in UCMR 5, groundwater systems like Eau Claire (11.0 ppt PFHxS), La Crosse (5.5 ppt PFOS / 5.1 ppt PFOA), and Madison (7.3 ppt PFHxS, 46.5 ppt PFBA) all passed WI's 2022 70 ppt ceiling yet face federal MCL exceedances or Denmark-gap exposures.
- **Concrete Wisconsin lever:** Complete ch. NR 809 alignment with federal 4 ppt / 10 ppt PFAS MCLs, expand SDW-EC emerging-contaminant grants for municipal GAC/IX wellhead plants, and accelerate source-water protection around AFFF and industrial plumes.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across ~99% groundwater utilities backed by national aquifer mapping.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### 1.60 million Wisconsin residents (26.8%) drink from private wells outside SDWA protection

- **Bodies involved:** Wisconsin Department of Natural Resources (WI DNR)
- **Visible right now in:** Madison, Eau Claire, La Crosse
- **Hazards affected:** Nitrate (as N), Arsenic, PFOA (PFAS), PFOS (PFAS)
- **Scorecard measures:** People drinking from private wells
- **What drops through the seam:** More than one in four Wisconsinites relies on a private domestic well exempt from ch. NR 809 testing and MCL enforcement, exposing rural households to agricultural nitrate, naturally occurring bedrock arsenic, and localized PFAS plumes.
- **Concrete Wisconsin lever:** Require certified nitrate, arsenic, and PFAS testing at property transfer and expand state well-compensation grants to fund point-of-use reverse osmosis or replacement wells for contaminated rural homes.
- **Global benchmark contrast:** Singapore and the Netherlands connect >99.9% of households to audited, regulated public networks.
- [source](https://doi.org/10.5066/F7TB15V5)

### 1,051 community systems face a $23.8B ($3,985/person) 20-year capital backlog under dual DNR/PSC oversight

- **Bodies involved:** Wisconsin Department of Natural Resources (WI DNR); Public Service Commission of Wisconsin (PSC); Wisconsin Department of Administration (DOA â€” Environmental Improvement Fund); Wisconsin Local Public Water Systems (1,051 Community Systems)
- **Visible right now in:** Milwaukee, Eau Claire, La Crosse
- **Hazards affected:** Lead, Combined Radium (226 + 228), PFOA (PFAS), PFOS (PFAS)
- **Scorecard measures:** Separate public water systems; State and regional bodies that share responsibility for water; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** Wisconsin has 10,619 active public water systems (1,051 community systems) and a $3,985-per-resident 20-year EPA backlog, yet 29 CWS (15 EPA Serious Violators) still posted recent health-based violations while small utilities struggle to finance treatment plants.
- **Concrete Wisconsin lever:** Use SDWLP prioritization and PSC regional-rate incentives to encourage shared Great Lakes / regional treatment hubs and consolidate chronically failing small community systems.
- **Global benchmark contrast:** The Netherlands consolidated more than 200 local utilities into 10 publicly owned regional companies achieving 99.83% statutory compliance.
- [source](https://www.epa.gov/system/files/other-files/2023-09/7th%20DWINSA%20Total%20Need.xlsx)

## Notes and sources

**Wisconsin Department of Natural Resources (WI DNR)** (`wi_dnr`) — Wisconsin
  - Owns: Holds federal Safe Drinking Water Act primacy over 10,619 active public water systems (1,051 community systems), enforces ch. NR 809 drinking-water MCLs and ch. NR 812 well-drilling codes, and ranks Safe Drinking Water Loan Program projects.
  - Limit: Cannot enforce public drinking-water MCLs on private domestic wells serving 1.60 million residents and cannot unilaterally raise utility rates to fund lead or PFAS treatment. [source](https://dnr.wisconsin.gov/topic/DrinkingWater)

**Public Service Commission of Wisconsin (PSC)** (`wi_psc`) — Wisconsin
  - Owns: Uniquely regulates water rates, service rules, and major capital construction authorizations for both municipal and investor-owned water utilities across Wisconsin.
  - Limit: Does not set drinking-water health standards or run municipal water plants, and its rate-case reviews add a separate approval layer for capital upgrades. [source](https://psc.wi.gov/Pages/ForUtilities/Water.aspx)

**Wisconsin Department of Administration (DOA â€” Environmental Improvement Fund)** (`wi_doa`) — Wisconsin
  - Owns: Co-administers bond financing and loan disbursements for the Safe Drinking Water Loan Program (SDWLP) and Clean Water Fund Program alongside WI DNR.
  - Limit: Provides repayable loans and limited principal forgiveness rather than a unified statewide grant pool sized to Wisconsin's $23.8B 20-year backlog. [source](https://dnr.wisconsin.gov/aid/EIF.html)

**Wisconsin Local Public Water Systems (1,051 Community Systems)** (`local_utilities`) — Wisconsin
  - Owns: Municipal utilities from Milwaukee Water Works (626k) and Madison Water Utility (272k) down to rural village groundwater systems operate plants, maintain mains, and fund local lead-line and PFAS upgrades.
  - Limit: Small and mid-size utilities lack regional economies of scale, cannot regulate upstream farm nitrate or industrial PFAS plumes, and face PSC rate scrutiny on large capital builds. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=WI&p_systyp=CWS&p_act=Y)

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

**Wisconsin Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`wisconsin_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $26.08M/yr
  - Bottleneck: Annual federal EPA base capitalization ($6.58 M DWSRF + $19.50 M CWSRF = $26.08 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Wisconsin Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`wisconsin_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $109.9M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($42.62 M DWSRF + $67.27 M CWSRF = $109.89 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Wisconsin Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`wisconsin_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $18.89M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($13.08 M DWSRF + $5.81 M CWSRF = $18.89 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Wisconsin PSC-Regulated Local Rates & SDWLP Financing** (`wi_local_rates_and_sdwlp`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers and Safe Drinking Water Loan Program (SDWLP) debt carry most of Wisconsin's $23.8B 20-year backlog ($3,985/resident); municipal utilities must obtain PSC approval for rate hikes and major capital authorizations. [source](https://dnr.wisconsin.gov/aid/SDWLP.html)
