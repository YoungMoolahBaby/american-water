# Virginia water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Virginia's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**5 Virginia bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Virginia's EPA-surveyed infrastructure need ($55.2B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $55.2B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$2,760M/yr** ($55.2B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $20.19M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $101.3M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Virginia vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Virginia | Virginia Department of Health (VDH â€” Office of Drinking Water) | regulator | Holds Safe Drinking Water Act primacy over 2,809 active public water systems (1,056 community systems), administers Virginia's Drinking Water State Revolving Fund (DWSRF), and refers PFAS MCL exceedances to VDEQ for upstream source tracing. | Cannot enforce SDWA tap-water standards on private domestic wells serving 1.56 million Virginians and does not regulate industrial wastewater discharges. |
| Virginia | Virginia Department of Environmental Quality (VDEQ) | regulator | Enforces Clean Water Act permits and Chesapeake Bay nutrient/CSO reductions, conducts statutory upstream PFAS source assessments after VDH referrals, and permits surface/groundwater withdrawals. | Does not hold SDWA drinking-water primacy (VDH does) and does not directly operate municipal treatment plants. |
| Virginia | Virginia Resources Authority (VRA) | funder | Financially administers bond pooling and loan disbursements for Virginia's Drinking Water and Clean Water State Revolving Funds alongside VDH and VDEQ. | Provides primarily repayable infrastructure debt rather than permanent grants sized to Virginia's $55.2B ($6,216/person) 20-year backlog. |
| Virginia | Virginia State Corporation Commission (SCC) | regulator | Regulates rates, service territories, and capital cost recovery for investor-owned water and wastewater utilities operating across Virginia. | Does not regulate municipal/authority utilities (Fairfax Water, Richmond, Norfolk, Newport News, WVWA) and does not set drinking-water health standards. |
| Virginia | Virginia Public Water Utilities & Authorities (1,056 Community Systems) | operator | Major regional authorities (Fairfax Water 1.12M, Newport News 407k, Norfolk 234k + 438k Virginia Beach wholesale, Richmond 234k, Western Virginia Water Authority 183k) plus hundreds of rural town systems run plants and mains. | Municipal water utilities must finance expensive PFAS filtration and aging-plant resilience upgrades on local water bills while relying on VDEQ to curb upstream industrial and military PFAS discharges. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Virginia Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Virginia Department of Health (VDH â€” Office of Drinking Water) | pipes & plants | revolving loan (repaid) | $20.19M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($5.43 M DWSRF + $14.77 M CWSRF = $20.19 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Virginia Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Virginia Department of Health (VDH â€” Office of Drinking Water) | pipes & plants | revolving loan (repaid) | $86.07M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($35.15 M DWSRF + $50.92 M CWSRF = $86.07 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Virginia Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Virginia Department of Health (VDH â€” Office of Drinking Water) | pipes & plants | grant / settlement | $15.18M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($10.79 M DWSRF + $4.40 M CWSRF = $15.18 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Virginia Local Water Rates & VDH/VRA SRF Loans | Virginia Public Water Utilities & Authorities (1,056 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers and VRA-administered SRF debt carry most of Virginia's $55.2B 20-year backlog ($6,216/resident â€” #7 highest per capita in the U.S.), dominated by $45.8B in clean-water/Chesapeake Bay upgrades plus $9.4B in drinking-water/PFAS plant retrofits. |

## Structural seams (where problems fall through)

### 2.46 million Virginians (35.3% tested) drink from systems above EPA's 4 ppt PFAS limits across 4 major hubs

- **Bodies involved:** Virginia Department of Health (VDH â€” Office of Drinking Water); Virginia Department of Environmental Quality (VDEQ); Virginia Resources Authority (VRA); Virginia Public Water Utilities & Authorities (1,056 Community Systems)
- **Visible right now in:** Fairfax County / Northern VA (Fairfax Water), Newport News (Peninsula), Norfolk (also supplying Virginia Beach), Roanoke (Western VA Water Authority)
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits; Public water systems meeting every federal health standard
- **What drops through the seam:** EPA UCMR 5 recorded PFAS peaks above 4 ppt in four of Virginia's five largest regional providers: Western Virginia Water Authority / Roanoke (8.9 ppt PFOA, 6.3 ppt PFOS, 6.0 ppt GenX), Fairfax Water (7.4 ppt PFOA, 5.7 ppt PFOS across 1.12M Northern Virginians), Newport News (6.1 ppt PFOS), and Norfolk (5.8 ppt PFOS, also wholesaling to Virginia Beach).
- **Concrete Virginia lever:** Enforce Virginia's statutory VDH-to-VDEQ upstream PFAS source-tracing law with binding NPDES industrial pretreatment limits while channeling DWSRF Emerging Contaminants grants to regional GAC/IX upgrades.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across all public water systems.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### $55.2B 20-year backlog ($6,216/resident â€” #7 in U.S.) pairs Chesapeake Bay CSO costs with aging drinking-water plants

- **Bodies involved:** Virginia Department of Health (VDH â€” Office of Drinking Water); Virginia Department of Environmental Quality (VDEQ); Virginia Resources Authority (VRA); Virginia Public Water Utilities & Authorities (1,056 Community Systems)
- **Visible right now in:** Richmond, Norfolk (also supplying Virginia Beach), Roanoke (Western VA Water Authority)
- **Hazards affected:** Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5), PFOA (PFAS), PFOS (PFAS)
- **Scorecard measures:** Drinking water and wastewater work needed over 20 years; Separate public water systems
- **What drops through the seam:** Virginia faces $45.8B in clean-water/Chesapeake Bay needs plus $9.4B in drinking-water needs (including aging municipal plant resilience, backup power, and distribution mains highlighted by historic city outages and past DBP exceedances).
- **Concrete Virginia lever:** Pair recurring Virginia Water Quality Improvement Fund grants for wastewater/CSOs with dedicated VDH/VRA drinking-water resilience and regional interconnection grants.
- **Global benchmark contrast:** Singapore's PUB plans drinking-water plants, storm drainage, and wastewater reuse under one unified capital balance sheet.
- [source](https://www.epa.gov/system/files/other-files/2023-09/7th%20DWINSA%20Total%20Need.xlsx)

### 1.56 million Virginians (17.5%) rely on private domestic wells outside SDWA protection

- **Bodies involved:** Virginia Department of Health (VDH â€” Office of Drinking Water); Virginia Department of Environmental Quality (VDEQ)
- **Visible right now in:** Roanoke (Western VA Water Authority), Richmond
- **Hazards affected:** Nitrate (as N), Arsenic, PFOA (PFAS), PFOS (PFAS)
- **Scorecard measures:** People drinking from private wells
- **What drops through the seam:** More than one in six Virginians drinks from an unregulated private well across the Piedmont, Shenandoah Valley, and Coastal Plain â€” exposed to agricultural nitrate, karst bacteria, and localized industrial/military PFAS plumes with zero mandatory recurring testing.
- **Concrete Virginia lever:** Require certified water-quality testing at rural property transfer and expand VDH private-well testing and point-of-use RO assistance near VDEQ-mapped PFAS and karst nitrate hotspots.
- **Global benchmark contrast:** Singapore and the Netherlands connect >99.9% of households to continuously audited public networks.
- [source](https://doi.org/10.5066/F7TB15V5)

### 303 L/person/day household water use (3.1x Denmark) strains Coastal Plain aquifers and Potomac/James reservoirs

- **Bodies involved:** Virginia Department of Environmental Quality (VDEQ); Virginia Public Water Utilities & Authorities (1,056 Community Systems)
- **Visible right now in:** Fairfax County / Northern VA (Fairfax Water), Newport News (Peninsula), Norfolk (also supplying Virginia Beach)
- **Hazards affected:** Nitrate (as N), PFOA (PFAS), PFOS (PFAS)
- **Scorecard measures:** Water used at home, per person per day
- **What drops through the seam:** Virginia public-supply domestic deliveries average 80 GPCD (303 L/day) while eastern Virginia's Potomac Aquifer faces chronic drawdown and land subsidence (prompting HRSD's SWIFT aquifer recharge program).
- **Concrete Virginia lever:** Pair volumetric conservation rate tiers with expanded SWIFT-style indirect potable aquifer recharge across Hampton Roads and Northern Virginia.
- **Global benchmark contrast:** Denmark holds home water use to 97 L/person/day; Singapore holds home use to 141 L/day with 40% NEWater reuse capacity.
- [source](https://doi.org/10.5066/F7TB15V5)

## Notes and sources

**Virginia Department of Health (VDH â€” Office of Drinking Water)** (`vdh_odw`) — Virginia
  - Owns: Holds Safe Drinking Water Act primacy over 2,809 active public water systems (1,056 community systems), administers Virginia's Drinking Water State Revolving Fund (DWSRF), and refers PFAS MCL exceedances to VDEQ for upstream source tracing.
  - Limit: Cannot enforce SDWA tap-water standards on private domestic wells serving 1.56 million Virginians and does not regulate industrial wastewater discharges. [source](https://www.vdh.virginia.gov/drinking-water/)

**Virginia Department of Environmental Quality (VDEQ)** (`virginia_deq`) — Virginia
  - Owns: Enforces Clean Water Act permits and Chesapeake Bay nutrient/CSO reductions, conducts statutory upstream PFAS source assessments after VDH referrals, and permits surface/groundwater withdrawals.
  - Limit: Does not hold SDWA drinking-water primacy (VDH does) and does not directly operate municipal treatment plants. [source](https://www.deq.virginia.gov/our-programs/water)

**Virginia Resources Authority (VRA)** (`virginia_vra`) — Virginia
  - Owns: Financially administers bond pooling and loan disbursements for Virginia's Drinking Water and Clean Water State Revolving Funds alongside VDH and VDEQ.
  - Limit: Provides primarily repayable infrastructure debt rather than permanent grants sized to Virginia's $55.2B ($6,216/person) 20-year backlog. [source](https://www.virginiaresources.gov/)

**Virginia State Corporation Commission (SCC)** (`virginia_scc`) — Virginia
  - Owns: Regulates rates, service territories, and capital cost recovery for investor-owned water and wastewater utilities operating across Virginia.
  - Limit: Does not regulate municipal/authority utilities (Fairfax Water, Richmond, Norfolk, Newport News, WVWA) and does not set drinking-water health standards. [source](https://www.scc.virginia.gov/)

**Virginia Public Water Utilities & Authorities (1,056 Community Systems)** (`local_utilities`) — Virginia
  - Owns: Major regional authorities (Fairfax Water 1.12M, Newport News 407k, Norfolk 234k + 438k Virginia Beach wholesale, Richmond 234k, Western Virginia Water Authority 183k) plus hundreds of rural town systems run plants and mains.
  - Limit: Municipal water utilities must finance expensive PFAS filtration and aging-plant resilience upgrades on local water bills while relying on VDEQ to curb upstream industrial and military PFAS discharges. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=VA&p_systyp=CWS&p_act=Y)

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

**Virginia Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`virginia_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $20.19M/yr
  - Bottleneck: Annual federal EPA base capitalization ($5.43 M DWSRF + $14.77 M CWSRF = $20.19 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Virginia Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`virginia_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $86.07M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($35.15 M DWSRF + $50.92 M CWSRF = $86.07 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Virginia Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`virginia_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $15.18M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($10.79 M DWSRF + $4.40 M CWSRF = $15.18 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Virginia Local Water Rates & VDH/VRA SRF Loans** (`va_local_rates_and_srf`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers and VRA-administered SRF debt carry most of Virginia's $55.2B 20-year backlog ($6,216/resident â€” #7 highest per capita in the U.S.), dominated by $45.8B in clean-water/Chesapeake Bay upgrades plus $9.4B in drinking-water/PFAS plant retrofits. [source](https://www.vdh.virginia.gov/drinking-water/fcap/)
