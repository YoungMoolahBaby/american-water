# California water scorecard

Written by `cargo run -- report` from `data/scorecard.toml`. Do not edit by hand.

**12 measures: 0 at level, 8 behind, 1 not measured, 3 with no target yet.**

"Not measured" means no statewide number could be found. "n/a" means the measure does not apply there or has not been looked up.

## Safe to drink

| Measure | California | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| Public water systems meeting every federal health standard | 82.7% (2026) | 99.5% (2024) | 100% (2025) | 99.8% (2025) | 99.5% (2025) | 100% | **behind** by 17.3% |
| Lead service lines still in the ground | 12,243 lines (2025) | n/a | n/a | n/a | n/a | 0 lines | **behind** by 12,243 lines |
| People served by water systems that tested above the federal PFAS limits | 11,135,550 people (2026) | n/a | n/a | n/a | n/a | 0 people | **behind** by 11,135,550 people |
| People drinking from private wells | 1,435,510 people (2015) | n/a | n/a | n/a | n/a | none yet | no target yet |

## Rivers, lakes and groundwater

| Measure | California | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| Assessed water bodies that fail at least one standard | 63.9% (2026) | n/a | n/a | n/a | n/a | 0% | **behind** by 63.9% |
| Supply that does not depend on the weather | no number | 43.6% (2024) | 65% (2017) | n/a | n/a | none yet | **not measured** |

## Using it well

| Measure | California | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| Treated water lost between the plant and the customer | 8.5% (2024) | 6% (2021) | 7.2% (2025) | 6.5% (2024) | 6.9% (2025) | 7.2% | **behind** by 1.3% |
| Treated wastewater that is used again | 24% (2023) | 87% (2021) | 40% (2017) | n/a | n/a | 87% | **behind** by 63% |
| Water used at home, per person per day | 324 L (2015) | 152 L (2020) | 141 L (2025) | 123 L (2025) | 97 L (2025) | 141 L | **behind** by 183 L |

## Running the system

| Measure | California | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| State and regional bodies that share responsibility for water | 4 agencies (2026) | 1 agency (2007) | 1 agency (2025) | n/a | n/a | 1 agency | **behind** by 3 agencies |
| Separate public water systems | 8,259 systems (2026) | 56 systems (2021) | 1 system (2025) | 10 systems (2024) | 2,300 systems (2025) | none yet | no target yet |
| Drinking water and wastewater work needed over 20 years | $149 bn (2022) | n/a | n/a | n/a | n/a | none yet | no target yet |

## Notes and sources

**Public water systems meeting every federal health standard** (`meets_standards`)
  - Covers public systems only, not private wells. Federal standards do not cover every contaminant.
  - Target: Every public system meets every federal health standard.
  - California: 82.7, confidence high. EPA ECHO/SDWIS active Community Water Systems (3-year health-based SDWA compliance window): 505 of 2,920 active CWS (1,172,304 residents served) recorded at least one health-based MCL, MRDL, or Treatment Technique violation, with 32 EPA Serious Violators. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=CA&p_systyp=CWS&p_act=Y)
  - Israel: 99.5, confidence high. A different measure: share of 109,166 routine microbiological tests in the supply network that met the standard. [source](https://www.cbs.gov.il/he/publications/doclib/2025/23.shnatonwaterandsewage/st23_03.pdf)
  - Singapore: 100, confidence high. A different measure: share of water tests meeting World Health Organization guidelines (100% for ten straight years). [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 99.8 (range 99.8 to 99.9), confidence high. A different measure: share of statutory drinking-water measurements meeting Dutch Drinking Water Decree limits (99.83% in 2025). [source](https://www.ilent.nl/documenten/drinkwater/drinkwater/rapporten/drinkwaterkwaliteit-2025)
  - Denmark: 99.5, confidence medium. A different measure: share of accredited microbiological samples meeting Danish quality requirements. [source](https://www.danva.dk/vandital)

**Lead service lines still in the ground** (`lead_lines`)
  - EPA's Lead and Copper Rule Improvements set a national 2037 deadline for replacing lead service lines.
  - Target: Federal goal: zero lead service lines remaining.
  - California: 12,243, confidence high. EPA September 2025 Updated 7th DWINSA Service Line Projections: 13 projected lead + 12,230 galvanized requiring replacement (GRR) out of 10,106,106 total projected service lines. [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx)

**People served by water systems that tested above the federal PFAS limits** (`pfas`)
  - Tracks residents served by public water systems exceeding EPA's 2024 PFAS MCLs (or stricter state PFAS MCLs where applicable).
  - Target: Nobody drinks water above enforceable PFAS limits.
  - California: 11,135,550, confidence high. EPA UCMR 5 July 2026 occurrence archive joined to EPA ECHO active CWS populations: 166 of 705 tested utilities (11,135,550 residents, 28.7% of tested population) recorded at least one entry-point sample above 2024 federal PFAS MCLs (PFOA/PFOS > 4 ppt or PFHxS/PFNA/HFPO-DA > 10 ppt). Single-sample peaks can exceed running-annual-average compliance totals. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

**People drinking from private wells** (`private_well_people`)
  - Private domestic wells are exempt from the federal Safe Drinking Water Act.
  - California: 1,435,510, confidence high. USGS 2015 County-Level Water Use dataset (usco2015v2.0.csv, sum of county domestic self-supplied population DO-SSPop). Private wells are exempt from the federal Safe Drinking Water Act. [source](https://doi.org/10.5066/F7TB15V5)

**Assessed water bodies that fail at least one standard** (`impaired_waters`)
  - Clean Water Act Section 305(b) / 303(d) integrated water quality assessment.
  - Target: Clean Water Act goal: every assessed water body meets its standards.
  - California: 63.9, confidence high. EPA ATTAINS (2026 Clean Water Act Section 305(b)/303(d) Integrated Report, Assessment Attribute Summary Table): 1,404 impaired out of 2,198 assessed water assessment units (3,809 total mapped units). [source](https://gispub.epa.gov/arcgis/rest/services/OW/ATTAINS_Assessment/MapServer/4)

**Supply that does not depend on the weather** (`weather_proof_supply`)
  - Desalination and reclaimed water as a share of supply. Directly relevant in arid states; in water-rich states track sustainable non-overdrafted supply instead.
  - California: No uniform federal dataset tracks this statewide figure across U.S. jurisdictions; left blank rather than guessed.
  - Israel: 43.6 (range 43.6 to 46), confidence high. Desalinated seawater (21.1%) plus reclaimed effluents (22.5%) out of total national production in 2024. [source](https://www.cbs.gov.il/he/publications/doclib/2025/23.shnatonwaterandsewage/st23_06.pdf)
  - Singapore: 65, confidence medium. Capacity share: NEWater (up to 40%) plus desalination (up to 25%), targeting 85% by 2060. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Brochure/PDF/corporatebrochure2017.pdf)

**Treated water lost between the plant and the customer** (`water_loss`)
  - Real physical leaks plus meter error and unbilled consumption.
  - Target: Singapore's audited 7.2% drinking-water distribution loss (Netherlands reaches 6.5%).
  - California: 8.5 (range 8.5 to 9.2), confidence medium. California SB 555 urban retail water-supplier annual water-loss audits (DWR / SWRCB): ~8.5% volume-weighted Non-Revenue Water (9.1%–9.2% median utility NRW; ~418,000–428,000 AF/yr). Exceeds Singapore's 7.2% and Netherlands' 6.5% benchmarks. [source](https://www.waterboards.ca.gov/water_issues/programs/conservation_portal/water_loss_control.html)
  - Israel: 6 (range 6 to 18), confidence medium. State Comptroller: 6% average in ordinary corporations, 18% in weaker ones. [source](https://library.mevaker.gov.il/sites/DigitalLibrary/Documents/2024/2024.01-74A/EN/2024-74A-305-Water-Taagid-Taktzir-EN.pdf)
  - Singapore: 7.2 (range 7.1 to 7.2), confidence high. Distribution loss in the drinking water network (7.2% in 2025). [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 6.5 (range 6.5 to 6.7), confidence high. Unbilled/non-revenue water across 121,565 km of pipes (Vewin 2025). [source](https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf)
  - Denmark: 6.9 (range 6.8 to 7.5), confidence medium. 6.85% average distribution water loss enforced by Denmark's >10% water-loss penalty tax. [source](https://www.danva.dk/vandital)

**Treated wastewater that is used again** (`wastewater_reuse`)
  - In arid states facing river or groundwater overdraft, Israel's 87% wastewater reuse (for agriculture and aquifer recharge) and Singapore's NEWater program are direct operational benchmarks.
  - Target: Arid-climate benchmark: Israel reuses ~87% of treated wastewater for irrigation and recharge.
  - California: 24 (range 21 to 26), confidence high. California SWRCB Volumetric Annual Report of Wastewater and Recycled Water: ~717k–749k acre-feet/yr of beneficial recycled water out of ~3.07M–3.35M AF/yr municipal wastewater (~21%–26% reused, with ~48%–50% still discharged to ocean/bays/estuaries). [source](https://www.waterboards.ca.gov/water_issues/programs/recycled_water/)
  - Israel: 87 (range 82 to 90), confidence medium. Mostly reused for agriculture and recharge. [source](https://www.oecd.org/en/publications/ipac-policies-in-practice_22632907-en/israel-s-sustainable-water-management-plans_d81db5f5-en.html)
  - Singapore: 40 (range 23 to 40), confidence medium. A different measure: NEWater capacity as a share of total demand (up to 40%). [source](https://www.pub.gov.sg/-/media/PUB/Publications/Brochure/PDF/corporatebrochure2017.pdf)

**Water used at home, per person per day** (`home_use`)
  - Convert U.S. gallons per capita per day (GPCD) by multiplying by 3.785.
  - Target: Singapore's 141 L/person/day household benchmark (global arid/urban best practice; Denmark reaches 97 L/day).
  - California: 324, confidence medium. USGS 2015 County-Level Water Use dataset (usco2015v2.0.csv): public-supply domestic deliveries average 85.6 gallons/person/day (324 L/day). Marked medium confidence because 2015 is the latest uniform national USGS state series. [source](https://doi.org/10.5066/F7TB15V5)
  - Israel: 152, confidence medium. 55.7 m³ per person in 2020 (152 L/day) from Israel CBS household data. [source](https://jerusaleminstitute.org.il/en/blog/water_consumption/)
  - Singapore: 141 (range 141 to 142), confidence high. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 123 (range 117 to 123), confidence high. Vewin/CBS household survey (target: 100 L/day by 2035). [source](https://www.vewin.nl/nieuws/watergebruik-thuis-2025-totaal-drinkwatergebruik-daalt-buitengebruik-stijgt/)
  - Denmark: 97 (range 97 to 108), confidence medium. DANVA 2025 data: 97 L/person/day driven by universal metering and volumetric tariffs. [source](https://www.danva.dk/vandital)

**State and regional bodies that share responsibility for water** (`state_agencies`)
  - Count distinct state agencies and regional authorities splitting water quality, allocation, and financing.
  - Target: Singapore's PUB runs the full water loop under one statutory agency.
  - California: 4, confidence high. Four major state and regional bodies split California water: the State Water Resources Control Board (Division of Drinking Water primacy, 9 Regional Water Boards, SAFER, and SRF), the Department of Water Resources (DWR — State Water Project and SGMA groundwater), the California Public Utilities Commission (CPUC — investor-owned utility rates), and regional bulk wholesalers led by the Metropolitan Water District of Southern California (MWD, serving 19M residents). [source](https://www.waterboards.ca.gov/drinking_water/programs/)
  - Israel: 1, confidence medium. Single Israel Water Authority since 2007. [source](https://documents1.worldbank.org/curated/en/657531504204943236/pdf/Water-management-in-Israel-key-innovations-and-lessons-learned-for-water-scarce-countries.pdf)
  - Singapore: 1, confidence high. PUB runs catchments, treatment, taps, sewers, recycling, and desalination. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)

**Separate public water systems** (`water_systems`)
  - Check EPA SDWIS for total active public water systems and community water systems.
  - California: 8,259 (range 3,063 to 8,259), confidence high. EPA Envirofacts SDWIS live inventory: 8259 active public water systems, including 3063 community water systems (low end) serving year-round residents. [source](https://data.epa.gov/efservice/WATER_SYSTEM/STATE_CODE/CA/PWS_ACTIVITY_CODE/A/COUNT/JSON)
  - Israel: 56, confidence medium. Municipal water corporations under one national regulator. [source](https://library.mevaker.gov.il/sites/DigitalLibrary/Documents/2024/2024.01-74A/EN/2024-74A-305-Water-Taagid-Taktzir-EN.pdf)
  - Singapore: 1, confidence high. Single national piped network serving 100% of residents. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 10, confidence high. Consolidated from >200 utilities down to 10 publicly owned regional companies. [source](https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf)
  - Denmark: 2,300 (range 2,300 to 2,600), confidence medium. Decentralized waterworks paired with a >10% water-loss penalty tax and national aquifer mapping. [source](https://www.danva.dk/vandital)

**Drinking water and wastewater work needed over 20 years** (`funding_need`)
  - Sum of EPA 7th Drinking Water Infrastructure Needs Survey (DWINSA) and 2022 Clean Watersheds Needs Survey (CWNS) 20-year state totals.
  - California: 149, confidence high. Sum of EPA 7th DWINSA drinking-water need ($83,515 M, Jan 2021 dollars) and EPA 2022 CWNS Report to Congress Table 2 clean-water need ($65,533 M, Jan 2022 dollars; https://www.epa.gov/system/files/documents/2024-05/2022-cwns-report-to-congress.pdf). [source](https://www.epa.gov/system/files/other-files/2023-09/7th%20DWINSA%20Total%20Need.xlsx)
