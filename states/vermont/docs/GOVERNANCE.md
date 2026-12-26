# Vermont water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Vermont's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**4 Vermont bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Vermont's EPA-surveyed infrastructure need ($3.9B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $3.9B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$195M/yr** ($3.9B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $7.38M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $45.79M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Vermont vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Vermont | Vermont Agency of Natural Resources â€” DEC Drinking Water & Groundwater Protection Division | regulator | Holds SDWA primacy over 1,253 active public water systems (377 community systems), enforces Vermont's pioneering 20 ppt sum-of-5-PFAS MCL, and administers DWSRF and CWSRF financing alongside the Vermont Bond Bank. | Cannot mandate recurring testing on the 243,796 Vermonters (37.8%) relying on private domestic bedrock wells. |
| Vermont | Vermont Department of Health (VDH) | planner | Sets state drinking-water health advisories (PFAS, arsenic, manganese, uranium, radon) and runs private-well testing guidance and lab kits for rural homeowners. | Does not enforce Safe Drinking Water Act rules or finance municipal water mains. |
| Vermont | Vermont Public Utility Commission (VPUC) | regulator | Regulates rates, service territories, and financing for private investor-owned water utilities operating in Vermont. | Does not regulate municipal water departments or fire districts (Burlington, South Burlington, Rutland, Barre, Bennington), which serve most public-water customers. |
| Vermont | Vermont Municipal Water Departments, Fire Districts & Small Systems (377 Community Systems) | operator | Regional Lake Champlain systems (Burlington 42k, Champlain Water District / South Burlington 19.5k), town systems (Rutland 18.5k, Barre 14k, Bennington 13.3k), and ~370 tiny village and fire-district systems run intakes and pipes. | Tiny rural ratepayer bases struggle to absorb flood-resilience upgrades, Lake Champlain phosphorus sewer rules, and $6,050/resident capital needs without heavy state grants. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Vermont Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Vermont Agency of Natural Resources â€” DEC Drinking Water & Groundwater Protection Division | pipes & plants | revolving loan (repaid) | $7.38M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($3.84 M DWSRF + $3.54 M CWSRF = $7.38 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Vermont Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Vermont Agency of Natural Resources â€” DEC Drinking Water & Groundwater Protection Division | pipes & plants | revolving loan (repaid) | $37.1M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $12.22 M CWSRF = $37.10 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Vermont Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Vermont Agency of Natural Resources â€” DEC Drinking Water & Groundwater Protection Division | pipes & plants | grant / settlement | $8.69M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $1.05 M CWSRF = $8.69 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Vermont Utility Rates, ANR/DEC DWSRF/CWSRF & Vermont Bond Bank | Vermont Municipal Water Departments, Fire Districts & Small Systems (377 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers carry a heavy $6,050/resident 20-year water and wastewater backlog ($3.9B total: $1.78B drinking water + $2.10B clean water across just 645k residents), compounded by Lake Champlain phosphorus rules and flood recovery. |

## Structural seams (where problems fall through)

### 37.8% of Vermonters (243,796 residents) rely on unregulated bedrock private wells

- **Bodies involved:** Vermont Agency of Natural Resources â€” DEC Drinking Water & Groundwater Protection Division; Vermont Department of Health (VDH)
- **Visible right now in:** Bennington, Rutland, Barre
- **Hazards affected:** Arsenic, Nitrate (as N), Sum of 5 PFAS (VT State MCL)
- **Scorecard measures:** People drinking from private wells
- **What drops through the seam:** Nearly 4 in 10 Vermonters drink from private domestic bedrock wells exempt from SDWA testing, exposing rural households to naturally occurring arsenic, uranium, radon, manganese, and industrial plumes (as in Bennington's ChemFab/Saint-Gobain PFOA crisis).
- **Concrete Vermont lever:** Require certified bedrock-well testing (arsenic, uranium, nitrate, bacteria, PFAS) at residential property transfer and expand VDH/DEC point-of-use treatment subsidies.
- **Global benchmark contrast:** Denmark maps national groundwater aquifers and protects recharge zones over ~99% groundwater supplies.
- [source](https://doi.org/10.5066/F7TB15V5)

### $6,050/resident backlog ($3.9B) across 377 tiny rural systems & recurring flood damage

- **Bodies involved:** Vermont Agency of Natural Resources â€” DEC Drinking Water & Groundwater Protection Division; Vermont Public Utility Commission (VPUC); Vermont Municipal Water Departments, Fire Districts & Small Systems (377 Community Systems)
- **Visible right now in:** Barre, Rutland, Burlington
- **Hazards affected:** Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5)
- **Scorecard measures:** Drinking water and wastewater work needed over 20 years; Separate public water systems; Public water systems meeting every federal health standard
- **What drops through the seam:** Vermont spreads $3.9B in 20-year drinking-water and clean-water needs across 645k residents and 1,253 small systems (377 CWS, 9 health violators, 4 Serious Violators), while catastrophic river valley floods (July 2023 & 2024) repeatedly damage treatment plants and mains in towns like Barre.
- **Concrete Vermont lever:** Expand Champlain Water District-style regional wholesale authorities and tie DEC/Bond Bank principal-forgiveness grants to flood-resilient relocation and small-system consolidation.
- **Global benchmark contrast:** The Netherlands consolidated >200 utilities into 10 regional public companies achieving 99.83% compliance.
- [source](https://www.epa.gov/system/files/other-files/2023-09/7th%20DWINSA%20Total%20Need.xlsx)

### Vermont's 20 ppt sum-of-5-PFAS MCL cleaned major public taps, now transitioning to EPA's 4 ppt limits

- **Bodies involved:** Vermont Agency of Natural Resources â€” DEC Drinking Water & Groundwater Protection Division; Vermont Department of Health (VDH); Vermont Municipal Water Departments, Fire Districts & Small Systems (377 Community Systems)
- **Visible right now in:** Bennington, Burlington, South Burlington (Champlain Water District)
- **Hazards affected:** Sum of 5 PFAS (VT State MCL), PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits
- **What drops through the seam:** Early state enforcement of Vermont's 20 ppt sum-of-5-PFAS rule plus Saint-Gobain water-main extensions in Bennington kept major UCMR 5 municipal taps at non-detect, but smaller rural systems and private wells near landfills/AFFF sites still require lower-level 4 ppt remediation.
- **Concrete Vermont lever:** Align DEC rules with EPA's 4 ppt PFOA/PFOS limits while using BIL Emerging Contaminants grants and polluter-pays enforcement for rural wellhead filtration.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across public groundwater systems.
- [source](https://dec.vermont.gov/water/drinking-water/water-quality-monitoring/pfas)

### Bennington's drop from 13.2 ppb (2023) to 1.2 ppb (2026) shows corrosion/pipe discipline across 1,587 GRR lines

- **Bodies involved:** Vermont Agency of Natural Resources â€” DEC Drinking Water & Groundwater Protection Division; Vermont Municipal Water Departments, Fire Districts & Small Systems (377 Community Systems)
- **Visible right now in:** Bennington, Burlington
- **Hazards affected:** Lead
- **Scorecard measures:** Lead service lines still in the ground; Water used at home, per person per day
- **What drops through the seam:** Vermont has few projected lead lines (24 lead + 1,563 GRR), yet older mill towns like Bennington recorded 13.2 ppb tap lead in 2023 (and 10.2 ppb in 2020) before dropping to 1.2 ppb in 2026.
- **Concrete Vermont lever:** Complete DEC BIL LSLR removal of all 1,587 projected lead/GRR pipes ahead of 2037 and keep mandatory school/childcare fixture remediation funded.
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb lead cap and eliminated nearly all buried lead service lines.
- [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/VT0005016/JSON)

## Notes and sources

**Vermont Agency of Natural Resources â€” DEC Drinking Water & Groundwater Protection Division** (`vt_dec`) — Vermont
  - Owns: Holds SDWA primacy over 1,253 active public water systems (377 community systems), enforces Vermont's pioneering 20 ppt sum-of-5-PFAS MCL, and administers DWSRF and CWSRF financing alongside the Vermont Bond Bank.
  - Limit: Cannot mandate recurring testing on the 243,796 Vermonters (37.8%) relying on private domestic bedrock wells. [source](https://dec.vermont.gov/water)

**Vermont Department of Health (VDH)** (`vt_vdh`) — Vermont
  - Owns: Sets state drinking-water health advisories (PFAS, arsenic, manganese, uranium, radon) and runs private-well testing guidance and lab kits for rural homeowners.
  - Limit: Does not enforce Safe Drinking Water Act rules or finance municipal water mains. [source](https://www.healthvermont.gov/environment/drinking-water)

**Vermont Public Utility Commission (VPUC)** (`vt_puc`) — Vermont
  - Owns: Regulates rates, service territories, and financing for private investor-owned water utilities operating in Vermont.
  - Limit: Does not regulate municipal water departments or fire districts (Burlington, South Burlington, Rutland, Barre, Bennington), which serve most public-water customers. [source](https://puc.vermont.gov/)

**Vermont Municipal Water Departments, Fire Districts & Small Systems (377 Community Systems)** (`local_utilities`) — Vermont
  - Owns: Regional Lake Champlain systems (Burlington 42k, Champlain Water District / South Burlington 19.5k), town systems (Rutland 18.5k, Barre 14k, Bennington 13.3k), and ~370 tiny village and fire-district systems run intakes and pipes.
  - Limit: Tiny rural ratepayer bases struggle to absorb flood-resilience upgrades, Lake Champlain phosphorus sewer rules, and $6,050/resident capital needs without heavy state grants. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=VT&p_systyp=CWS&p_act=Y)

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

**Vermont Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`vermont_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $7.38M/yr
  - Bottleneck: Annual federal EPA base capitalization ($3.84 M DWSRF + $3.54 M CWSRF = $7.38 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Vermont Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`vermont_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $37.1M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($24.89 M DWSRF + $12.22 M CWSRF = $37.10 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Vermont Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`vermont_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $8.69M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($7.64 M DWSRF + $1.05 M CWSRF = $8.69 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Vermont Utility Rates, ANR/DEC DWSRF/CWSRF & Vermont Bond Bank** (`vt_local_rates_and_dec_srf`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers carry a heavy $6,050/resident 20-year water and wastewater backlog ($3.9B total: $1.78B drinking water + $2.10B clean water across just 645k residents), compounded by Lake Champlain phosphorus rules and flood recovery. [source](https://dec.vermont.gov/water-investment/water-financing/srf)
