# Missouri water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of Missouri's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**4 Missouri bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 4 funding streams tracked, 4 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Missouri's EPA-surveyed infrastructure need ($20.2B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $20.2B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$1,010M/yr** ($20.2B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $26.26M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | $127.9M total | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: Missouri vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Missouri | Missouri Department of Natural Resources (MoDNR â€” Public Drinking Water Branch) | regulator | Holds SDWA primacy over 3,035 active public water systems (1,693 community systems), enforces Lead Service Line Inventories, tracks public PFAS sampling, and administers DWSRF and CWSRF infrastructure financing. | Cannot enforce SDWA limits on private domestic wells serving 821,343 Missourians and does not set municipal or investor-owned utility rates. |
| Missouri | Missouri Public Service Commission (MoPSC) | regulator | Regulates rates, service territories, and lead/infrastructure surcharges for investor-owned utilitiesâ€”led by Missouri American Water serving 1.11M St. Louis/St. Charles County residents plus St. Joseph and Joplin. | Does not regulate municipal utilities or public water supply districts (Kansas City, St. Louis City, Springfield, Columbia). |
| Missouri | Missouri Department of Health and Senior Services (DHSS) | regulator | Provides private domestic well water-testing guidance, childhood blood-lead surveillance, and public-health advisories for rural households outside SDWA coverage. | Does not hold SDWA enforcement primacy and lacks mandatory point-of-sale testing authority for private wells. |
| Missouri | Missouri Utilities & Public Water Supply Districts (1,693 Community Systems) | operator | Large municipal systems (Kansas City 553k, St. Louis City 305k, Springfield 211k, Columbia 126k), Missouri American Water (1.11M St. Louis/St. Charles), and over 1,680 smaller towns and rural PWSDs run river plants, wells, and mains. | Older urban municipal systems face legal restrictions on spending ratepayer funds on private-side lead service lines, while hundreds of small PWSDs lack capital scale. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loopâ€”catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Missouri Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF) | Missouri Department of Natural Resources (MoDNR â€” Public Drinking Water Branch) | pipes & plants | revolving loan (repaid) | $26.26M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Annual federal EPA base capitalization ($6.26 M DWSRF + $20.00 M CWSRF = $26.26 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. |
| Missouri Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF) | Missouri Department of Natural Resources (MoDNR â€” Public Drinking Water Branch) | pipes & plants | revolving loan (repaid) | $109.5M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy)) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Temporary FY 2026 IIJA/BIL General Supplemental allotment ($40.52 M DWSRF + $68.98 M CWSRF = $109.50 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. |
| Missouri Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant) | Missouri Department of Natural Resources (MoDNR â€” Public Drinking Water Branch) | pipes & plants | grant / settlement | $18.39M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant | Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($12.44 M DWSRF + $5.95 M CWSRF = $18.39 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. |
| Missouri Utility Rates, MoPSC Tariffs & MoDNR DWSRF/CWSRF Loans | Missouri Utilities & Public Water Supply Districts (1,693 Community Systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers and repayable MoDNR SRF loans carry most of Missouri's $20.2B 20-year water and wastewater backlog ($3,221/resident), with federal BIL lead-line principal forgiveness covering only a slice of 117,273 buried lead/GRR pipes. |

## Structural seams (where problems fall through)

### 117,273 projected lead/GRR lines (18.7 per 1,000) & private-side funding barriers in older cities

- **Bodies involved:** Missouri Department of Natural Resources (MoDNR â€” Public Drinking Water Branch); Missouri Public Service Commission (MoPSC); Missouri Utilities & Public Water Supply Districts (1,693 Community Systems)
- **Visible right now in:** Kansas City (KC Water), St. Louis City, St. Louis & St. Charles Counties (Missouri American Water), Springfield, MO
- **Hazards affected:** Lead
- **Scorecard measures:** Lead service lines still in the ground; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** EPA's 2025 survey projects 53,871 lead + 63,402 GRR pipes across Missouri; Springfield already sits at 5.1 ppb lead (above the Netherlands' 5 ppb cap), while St. Louis City ordinances restrict spending standard water rates on private-side lead pipes.
- **Concrete Missouri lever:** Authorize municipal water utilities to fund full public-plus-private lead service line replacements directly through rates and MoDNR BIL LSLR principal forgiveness ahead of EPA's 2037 deadline.
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb lead cap and eliminated nearly all buried lead service lines nationwide.
- [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx)

### 1,693 separate community water systems generate 24 EPA Serious Violators & $20.2B backlog

- **Bodies involved:** Missouri Department of Natural Resources (MoDNR â€” Public Drinking Water Branch); Missouri Public Service Commission (MoPSC); Missouri Utilities & Public Water Supply Districts (1,693 Community Systems)
- **Visible right now in:** Kansas City (KC Water), St. Louis City, Columbia, MO
- **Hazards affected:** Arsenic, Combined Radium (226 + 228), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5)
- **Scorecard measures:** Separate public water systems; Public water systems meeting every federal health standard; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** Missouri operates 3,035 active public water systems (1,693 community systems); 20 CWS failed federal health standards in EPA's 3-yr window and 24 are EPA Serious Violators alongside $11.09B drinking-water and $9.10B clean-water capital needs.
- **Concrete Missouri lever:** Tie MoDNR SRF principal forgiveness to regional consolidation and shared certified-operator districts for distressed small rural towns and PWSDs.
- **Global benchmark contrast:** The Netherlands consolidated >200 utilities into 10 regional public companies achieving 99.83% statutory compliance.
- [source](https://data.epa.gov/efservice/WATER_SYSTEM/STATE_CODE/MO/PWS_ACTIVITY_CODE/A/COUNT/JSON)

### Localized PFAS exceedances (305k residents across 9 utilities) in karst & industrial watersheds

- **Bodies involved:** Missouri Department of Natural Resources (MoDNR â€” Public Drinking Water Branch); Missouri Utilities & Public Water Supply Districts (1,693 Community Systems)
- **Visible right now in:** Springfield, MO
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits
- **What drops through the seam:** While Missouri and Mississippi river plants test non-detect in Kansas City and St. Louis, Springfield (City Utilities) hit 4.3 ppt PFOS in UCMR 5â€”part of 9 Missouri utilities serving 305k residents over EPA's 4 ppt limits.
- **Concrete Missouri lever:** Expand MoDNR public PFAS source-tracking in vulnerable Ozarks karst watersheds and prioritize BIL Emerging Contaminants grants for early GAC/IX upgrades.
- **Global benchmark contrast:** Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across public drinking-water systems.
- [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

### 821,343 Missourians (13.1%) rely on unregulated private wells alongside 347 L/day home water use

- **Bodies involved:** Missouri Department of Health and Senior Services (DHSS); Missouri Department of Natural Resources (MoDNR â€” Public Drinking Water Branch)
- **Visible right now in:** Springfield, MO, Columbia, MO
- **Hazards affected:** Nitrate (as N), Arsenic, Lead
- **Scorecard measures:** People drinking from private wells; Water used at home, per person per day
- **What drops through the seam:** Over 820,000 rural Missourians drink from private wells exempt from SDWA rules across karst aquifers and legacy mining belts (lead/zinc/nitrate), while statewide domestic water use averages 347 L/day (3.6x Denmark).
- **Concrete Missouri lever:** Require certified nitrate, bacteria, and lead/metals testing at rural property sale, fund DHSS POU-RO vouchers in contaminated rural zones, and require AWWA water-loss audits.
- **Global benchmark contrast:** Denmark holds home water use to 97 L/person/day and water loss to 6.9%, while the Netherlands connects >99.9% of homes to audited public pipes.
- [source](https://doi.org/10.5066/F7TB15V5)

## Notes and sources

**Missouri Department of Natural Resources (MoDNR â€” Public Drinking Water Branch)** (`mo_dnr`) — Missouri
  - Owns: Holds SDWA primacy over 3,035 active public water systems (1,693 community systems), enforces Lead Service Line Inventories, tracks public PFAS sampling, and administers DWSRF and CWSRF infrastructure financing.
  - Limit: Cannot enforce SDWA limits on private domestic wells serving 821,343 Missourians and does not set municipal or investor-owned utility rates. [source](https://dnr.mo.gov/water/business-industry-other-entities/technical-assistance-guidance/public-drinking-water)

**Missouri Public Service Commission (MoPSC)** (`mo_psc`) — Missouri
  - Owns: Regulates rates, service territories, and lead/infrastructure surcharges for investor-owned utilitiesâ€”led by Missouri American Water serving 1.11M St. Louis/St. Charles County residents plus St. Joseph and Joplin.
  - Limit: Does not regulate municipal utilities or public water supply districts (Kansas City, St. Louis City, Springfield, Columbia). [source](https://psc.mo.gov/Water/)

**Missouri Department of Health and Senior Services (DHSS)** (`mo_dhss`) — Missouri
  - Owns: Provides private domestic well water-testing guidance, childhood blood-lead surveillance, and public-health advisories for rural households outside SDWA coverage.
  - Limit: Does not hold SDWA enforcement primacy and lacks mandatory point-of-sale testing authority for private wells. [source](https://health.mo.gov/living/environment/water/)

**Missouri Utilities & Public Water Supply Districts (1,693 Community Systems)** (`local_utilities`) — Missouri
  - Owns: Large municipal systems (Kansas City 553k, St. Louis City 305k, Springfield 211k, Columbia 126k), Missouri American Water (1.11M St. Louis/St. Charles), and over 1,680 smaller towns and rural PWSDs run river plants, wells, and mains.
  - Limit: Older urban municipal systems face legal restrictions on spending ratepayer funds on private-side lead service lines, while hundreds of small PWSDs lack capital scale. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=MO&p_systyp=CWS&p_act=Y)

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

**Missouri Federal EPA SRF Base Capitalization (FY 2026: DWSRF + CWSRF)** (`missouri_epa_srf_base_fy26`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $26.26M/yr
  - Bottleneck: Annual federal EPA base capitalization ($6.26 M DWSRF + $20.00 M CWSRF = $26.26 M/yr in FY 2026, before 20% state match and internal loan repayments); primarily funds repayable SRF loans (with 14%–35% DWSRF & 10%–30% CWSRF principal forgiveness) and is dwarfed by the 20-year capital backlog. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Missouri Federal IIJA SRF General Supplemental (FY 2026: DWSRF + CWSRF)** (`missouri_iija_gen_supp_fy26`)
  - pipes & plants · revolving loan (repaid) · one-time / finite pot · $109.5M total (FY 2026 final IIJA/BIL allotment cycle (49% required disadvantaged-community subsidy))
  - Bottleneck: Temporary FY 2026 IIJA/BIL General Supplemental allotment ($40.52 M DWSRF + $68.98 M CWSRF = $109.50 M; 49% mandatory disadvantaged-community grant/forgiveness, 51% SRF loan) — expires after FY 2026 and cannot be counted as permanent recurring funding. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Missouri Federal IIJA Emerging Contaminants / PFAS (FY 2026: 100% Grant)** (`missouri_iija_ec_fy26`)
  - pipes & plants · grant / settlement · one-time / finite pot · $18.39M total (FY 2026 final IIJA/BIL Emerging Contaminants allotment cycle (100% grant/principal forgiveness))
  - Bottleneck: Temporary FY 2026 IIJA/BIL Emerging Contaminants allotment ($12.44 M DWSRF + $5.95 M CWSRF = $18.39 M, 100% grant/principal forgiveness) for PFAS and emerging contaminants — expires after FY 2026 and covers only a fraction of statewide PFAS capex. [source](https://www.epa.gov/system/files/documents/2026-04/fy-2026-allotments-tables-2026_0.pdf)

**Missouri Utility Rates, MoPSC Tariffs & MoDNR DWSRF/CWSRF Loans** (`mo_local_rates_and_srf`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers and repayable MoDNR SRF loans carry most of Missouri's $20.2B 20-year water and wastewater backlog ($3,221/resident), with federal BIL lead-line principal forgiveness covering only a slice of 117,273 buried lead/GRR pipes. [source](https://dnr.mo.gov/water/business-industry-other-entities/financial-opportunities/financial-assistance-center)
