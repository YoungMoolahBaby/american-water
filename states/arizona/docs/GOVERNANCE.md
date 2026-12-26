# Arizona water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Arizona's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**5 Arizona bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 3 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Arizona's EPA-surveyed infrastructure need ($16.8B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $16.8B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$840M/yr** ($16.8B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $11.59M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $75.17M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Arizona vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Arizona | Arizona Department of Water Resources (ADWR) | regulator | Administers the 1980 Groundwater Management Act across 7 Active Management Areas (Phoenix, Tucson, Pinal, Prescott, Santa Cruz, Douglas, Willcox), enforces 100-year Assured Water Supply rules in AMAs, and negotiates Arizona's Colorado River rights. | Has minimal statutory authority to limit agricultural or industrial groundwater pumping in rural basins outside Active Management Areas, and does not enforce drinking-water tap quality standards. |
| Arizona | Arizona Department of Environmental Quality (ADEQ) | regulator | Enforces federal Safe Drinking Water Act rules across 1,508 public water systems (751 community utilities), permits wastewater and reclaimed-water reuse, and oversees Superfund/PFAS cleanup. | Cannot regulate tribal public water systems (EPA jurisdiction) or private domestic wells, and does not allocate groundwater or Colorado River water. |
| Arizona | Water Infrastructure Finance Authority of Arizona (WIFA) | funder | Administers Arizona's Drinking Water and Clean Water State Revolving Funds (DWSRF/CWSRF) and oversees state water conservation and long-term supply augmentation funding. | Cannot mandate utility consolidation or force rural groundwater conservation; SRF loans still must be repaid by local ratepayers. |
| Arizona | Central Arizona Project (CAWCD) | operator | Operates the 336-mile canal delivering Colorado River water to Maricopa, Pinal, and Pima counties (Phoenix and Tucson metros) and runs underground recharge facilities. | Cannot create new Colorado River runoff; holds junior priority in the Lower Basin and absorbs the steepest federal cuts during Lake Mead shortages. |
| Arizona | Arizona Local Public Water Systems (751 community systems) | operator | Municipal utilities (Phoenix, Tucson, Mesa, Scottsdale) and private water companies treat surface/groundwater, run pipes, set rates, and manage local conservation programs. | Over 95% of Arizona's 1,508 public water systems are small (<10,000 people) and struggle to finance arsenic, PFAS, or recharge upgrades alone. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked Arizona does not directly possess. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loop—catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Arizona Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Arizona Department of Water Resources (ADWR) | pipes & plants | revolving loan (repaid) | $11.59M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($6.72 M DWSRF + $4.87 M CWSRF = $11.59 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Arizona Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Arizona Department of Water Resources (ADWR) | pipes & plants | revolving loan (repaid) | $60.35M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($43.54 M DWSRF + $16.81 M CWSRF = $60.35 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Arizona Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Arizona Department of Water Resources (ADWR) | pipes & plants | grant / settlement | $14.82M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($13.36 M DWSRF + $1.45 M CWSRF = $14.82 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Arizona Local Water Rates, Municipal Bonds & WIFA SRF Financing | Arizona Local Public Water Systems (751 community systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Arizona's $12.05B+ 20-year drinking-water need falls heavily on municipal rates and repayable WIFA SRF loans, far outpacing federal FY 2026 EPA base capitalization ($11.59M/yr) and temporary IIJA allotments ($60.35M General Supplemental + $14.82M EC). |

## Structural seams (where problems fall through)

### Unregulated groundwater pumping outside Arizona's 7 Active Management Areas

- **Bodies involved:** Arizona Department of Water Resources (ADWR); Arizona Local Public Water Systems (751 community systems)
- **Hazards affected:** Arsenic
- **Scorecard measures:** Supply that does not depend on the weather; People drinking from private wells
- **What drops through the seam:** Outside the seven Active Management Areas (AMAs), rural basins have almost no statutory limit on deep agricultural or commercial groundwater pumping, causing domestic wells to run dry and concentrating natural arsenic as water tables fall.
- **Concrete Arizona lever:** Enact statewide rural groundwater management authority (basin-level pumping caps, metering, and safe-yield plans) beyond the 1980 AMA borders.
- **Global benchmark contrast:** Israel's single Water Authority meters and allocates every groundwater well nationwide under one statutory cap.
- [source](https://www.azwater.gov/)

### Colorado River structural shortage vs. Phoenix/Tucson water demand

- **Bodies involved:** Arizona Department of Water Resources (ADWR); Central Arizona Project (CAWCD); Water Infrastructure Finance Authority of Arizona (WIFA); Arizona Local Public Water Systems (751 community systems)
- **Visible right now in:** Phoenix, Tucson
- **Scorecard measures:** Water used at home, per person per day; Treated wastewater that is used again; Supply that does not depend on the weather
- **What drops through the seam:** The Colorado River supplies ~36%–40% of Arizona's water, yet CAP holds junior Lower Basin priority during Lake Mead shortages while residential water use still averages ~553 L/day statewide (up to 719 L/day in high-turf suburbs).
- **Concrete Arizona lever:** Tie WIFA grants and new subdivision Assured Water Supply approvals to Tucson-level GPCD efficiency (<80 GPCD), non-functional turf removal, and direct potable reuse (Advanced Water Purification).
- **Global benchmark contrast:** Israel recycles ~87% of treated wastewater and Singapore holds home use to 141 L/day while scaling NEWater potable reuse to 40%+ of demand.
- [source](https://www.azwater.gov/conservation/public-resources)

### Federal 10 ppb arsenic legal floor vs. 0 ppb cancer health goal

- **Bodies involved:** Arizona Department of Environmental Quality (ADEQ); Arizona Local Public Water Systems (751 community systems)
- **Visible right now in:** Phoenix, Tucson
- **Hazards affected:** Arsenic, Total Trihalomethanes (TTHM), PFOA (PFAS)
- **Scorecard measures:** Public water systems meeting every federal health standard; Separate public water systems
- **What drops through the seam:** Phoenix (7.0 ppb RAA, peaks 8.5 ppb) and Tucson (2.1 ppb) legally pass EPA's 10 ppb arsenic MCL while delivering levels well above EPA's 0 ppb health goal; small rural systems struggle even to stay under 10 ppb.
- **Concrete Arizona lever:** Pair WIFA principal-forgiveness grants with regional arsenic/PFAS treatment hubs and transparent CCR reporting against health goals.
- **Global benchmark contrast:** Dutch utilities target <1 ppb arsenic across consolidated regional companies funded by full-cost tariffs.
- [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

## Notes and sources

**Arizona Department of Water Resources (ADWR)** (`adwr`) — Arizona
  - Owns: Administers the 1980 Groundwater Management Act across 7 Active Management Areas (Phoenix, Tucson, Pinal, Prescott, Santa Cruz, Douglas, Willcox), enforces 100-year Assured Water Supply rules in AMAs, and negotiates Arizona's Colorado River rights.
  - Limit: Has minimal statutory authority to limit agricultural or industrial groundwater pumping in rural basins outside Active Management Areas, and does not enforce drinking-water tap quality standards. [source](https://www.azwater.gov/)

**Arizona Department of Environmental Quality (ADEQ)** (`adeq`) — Arizona
  - Owns: Enforces federal Safe Drinking Water Act rules across 1,508 public water systems (751 community utilities), permits wastewater and reclaimed-water reuse, and oversees Superfund/PFAS cleanup.
  - Limit: Cannot regulate tribal public water systems (EPA jurisdiction) or private domestic wells, and does not allocate groundwater or Colorado River water. [source](https://www.azdeq.gov/drinking-water-compliance)

**Water Infrastructure Finance Authority of Arizona (WIFA)** (`wifa`) — Arizona
  - Owns: Administers Arizona's Drinking Water and Clean Water State Revolving Funds (DWSRF/CWSRF) and oversees state water conservation and long-term supply augmentation funding.
  - Limit: Cannot mandate utility consolidation or force rural groundwater conservation; SRF loans still must be repaid by local ratepayers. [source](https://www.azwifa.gov/)

**Central Arizona Project (CAWCD)** (`cap_cawcd`) — Arizona
  - Owns: Operates the 336-mile canal delivering Colorado River water to Maricopa, Pinal, and Pima counties (Phoenix and Tucson metros) and runs underground recharge facilities.
  - Limit: Cannot create new Colorado River runoff; holds junior priority in the Lower Basin and absorbs the steepest federal cuts during Lake Mead shortages. [source](https://www.cap-az.com/)

**Arizona Local Public Water Systems (751 community systems)** (`local_utilities`) — Arizona
  - Owns: Municipal utilities (Phoenix, Tucson, Mesa, Scottsdale) and private water companies treat surface/groundwater, run pipes, set rates, and manage local conservation programs.
  - Limit: Over 95% of Arizona's 1,508 public water systems are small (<10,000 people) and struggle to finance arsenic, PFAS, or recharge upgrades alone. [source](https://www.azdeq.gov/drinking-water-compliance)

**Israel Water Authority** (`israel_water_authority`) — Israel
  - Owns: Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations.
  - Limit: Relies on coastal Mediterranean desalination access that landlocked Arizona does not directly possess. [source](https://documents1.worldbank.org/curated/en/657531504204943236/pdf/Water-management-in-Israel-key-innovations-and-lessons-learned-for-water-scarce-countries.pdf)

**Mekorot (Israel National Water Company)** (`israel_mekorot`) — Israel
  - Owns: National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations.
  - Limit: Operates bulk supply rather than local household service lines. [source](https://library.mevaker.gov.il/sites/DigitalLibrary/Documents/2024/2024.01-74A/EN/2024-74A-305-Water-Taagid-Taktzir-EN.pdf)

**PUB, Singapore's National Water Agency** (`singapore_pub`) — Singapore
  - Owns: Single national statutory board running the entire water loop—catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs.
  - Limit: Operates in a dense island city-state with sea outfall for brine. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)

**10 Dutch Public Regional Drinking Water Companies (Vewin)** (`nl_drinking_water_companies`) — Netherlands
  - Owns: Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs.
  - Limit: Do not directly regulate upstream farm runoff or industrial PFAS discharges. [source](https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf)

**Danish Waterworks & National Groundwater Framework (DANVA / GEUS)** (`dk_waterworks_framework`) — Denmark
  - Owns: Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax.
  - Limit: Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. [source](https://www.danva.dk/vandital)

**Arizona Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`arizona_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $11.59M/yr
  - Bottleneck: Annual federal EPA base capitalization ($6.72 M DWSRF + $4.87 M CWSRF = $11.59 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Arizona Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`arizona_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $60.35M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($43.54 M DWSRF + $16.81 M CWSRF = $60.35 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Arizona Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`arizona_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $14.82M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($13.36 M DWSRF + $1.45 M CWSRF = $14.82 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Arizona Local Water Rates, Municipal Bonds & WIFA SRF Financing** (`local_utility_rates`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Arizona's $12.05B+ 20-year drinking-water need falls heavily on municipal rates and repayable WIFA SRF loans, far outpacing federal FY 2026 EPA base capitalization ($11.59M/yr) and temporary IIJA allotments ($60.35M General Supplemental + $14.82M EC). [source](https://www.azwifa.gov/)
