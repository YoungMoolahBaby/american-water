# Alaska water scorecard

Written by `cargo run -- report` from `data/scorecard.toml`. Do not edit by hand.

**12 measures: 0 at level, 6 behind, 3 not measured, 3 with no target yet.**

"Not measured" means no statewide number could be found. "n/a" means the measure does not apply there or has not been looked up.

## Safe to drink

| Measure | Alaska | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| Public water systems meeting every federal health standard | 87.5% (2026) | 99.5% (2024) | 100% (2025) | 99.8% (2025) | 99.5% (2025) | 100% | **behind** by 12.5% |
| Lead service lines still in the ground | 4 lines (2025) | n/a | n/a | n/a | n/a | 0 lines | **behind** by 4 lines |
| People served by water systems that tested above the federal PFAS limits | 331,575 people (2026) | n/a | n/a | n/a | n/a | 0 people | **behind** by 331,575 people |
| People drinking from private wells | 188,794 people (2015) | n/a | n/a | n/a | n/a | none yet | no target yet |

## Rivers, lakes and groundwater

| Measure | Alaska | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| Assessed water bodies that fail at least one standard | 37.4% (2026) | n/a | n/a | n/a | n/a | 0% | **behind** by 37.4% |
| Supply that does not depend on the weather | no number | 43.6% (2024) | 65% (2017) | n/a | n/a | none yet | **not measured** |

## Using it well

| Measure | Alaska | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| Treated water lost between the plant and the customer | no number | 6% (2021) | 7.2% (2025) | 6.5% (2024) | 6.9% (2025) | 6.5% | **not measured** |
| Treated wastewater that is used again | no number | 87% (2021) | 40% (2017) | n/a | n/a | none yet | **not measured** |
| Water used at home, per person per day | 424 L (2015) | 152 L (2020) | 141 L (2025) | 123 L (2025) | 97 L (2025) | 97 L | **behind** by 327 L |

## Running the system

| Measure | Alaska | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| State and regional bodies that share responsibility for water | 3 agencies (2026) | 1 agency (2007) | 1 agency (2025) | n/a | n/a | 1 agency | **behind** by 2 agencies |
| Separate public water systems | 1,288 systems (2026) | 56 systems (2021) | 1 system (2025) | 10 systems (2024) | 2,300 systems (2025) | none yet | no target yet |
| Drinking water and wastewater work needed over 20 years | $2.1 bn (2022) | n/a | n/a | n/a | n/a | none yet | no target yet |

## Notes and sources

**Public water systems meeting every federal health standard** (`meets_standards`)
  - Covers public systems only, not private wells. Federal standards do not cover every contaminant.
  - Target: Every public system meets every federal health standard.
  - Alaska: 87.5, confidence high. EPA ECHO/SDWIS active Community Water Systems (3-year health-based SDWA compliance window): 51 of 408 active CWS (14,376 residents served) recorded at least one health-based MCL, MRDL, or Treatment Technique violation, with 76 EPA Serious Violators (18.6% of active CWS, concentrated in remote rural and village systems). [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=AK&p_systyp=CWS&p_act=Y)
  - Israel: 99.5, confidence high. A different measure: share of 109,166 routine microbiological tests in the supply network that met the standard. [source](https://www.cbs.gov.il/he/publications/doclib/2025/23.shnatonwaterandsewage/st23_03.pdf)
  - Singapore: 100, confidence high. A different measure: share of water tests meeting World Health Organization guidelines (100% for ten straight years). [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 99.8 (range 99.8 to 99.9), confidence high. A different measure: share of statutory drinking-water measurements meeting Dutch Drinking Water Decree limits (99.83% in 2025). [source](https://www.ilent.nl/documenten/drinkwater/drinkwater/rapporten/drinkwaterkwaliteit-2025)
  - Denmark: 99.5, confidence medium. A different measure: share of accredited microbiological samples meeting Danish quality requirements. [source](https://www.danva.dk/vandital)

**Lead service lines still in the ground** (`lead_lines`)
  - EPA's Lead and Copper Rule Improvements set a national 2037 deadline for replacing lead service lines.
  - Target: Federal goal: zero lead service lines remaining.
  - Alaska: 4, confidence high. EPA September 2025 Updated 7th DWINSA Service Line Projections: 0 projected lead + 4 galvanized requiring replacement (GRR) out of 125,838 total projected service lines — the lowest buried lead-line count in the United States. [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx)

**People served by water systems that tested above the federal PFAS limits** (`pfas`)
  - Tracks residents served by public water systems exceeding EPA's 2024 PFAS MCLs (or stricter state PFAS MCLs where applicable).
  - Target: Nobody drinks water above enforceable PFAS limits.
  - Alaska: 331,575, confidence high. EPA UCMR 5 July 2026 occurrence archive joined to EPA ECHO active CWS populations: 4 of 30 tested utilities (331,575 residents, 58.3% of tested population) recorded at least one entry-point sample above 2024 federal PFAS MCLs — Anchorage (221k), Fairbanks/Golden Heart (78k), College Utilities (27k), and Utqiagvik/Barrow (4.9k). Single-sample peaks can exceed running-annual-average compliance totals. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

**People drinking from private wells** (`private_well_people`)
  - Private domestic wells are exempt from the federal Safe Drinking Water Act.
  - Alaska: 188,794, confidence high. USGS 2015 County-Level Water Use dataset (usco2015v2.0.csv, sum of borough/census-area domestic self-supplied population DO-SSPop: 188,794 residents, ~25.6% of Alaska's population). Includes private wells (notably Fairbanks/North Pole AFFF plumes and Mat-Su Valley) and unpiped rural households exempt from the federal SDWA. [source](https://doi.org/10.5066/F7TB15V5)

**Assessed water bodies that fail at least one standard** (`impaired_waters`)
  - Clean Water Act Section 305(b) / 303(d) integrated water quality assessment.
  - Target: Clean Water Act goal: every assessed water body meets its standards.
  - Alaska: 37.4, confidence high. EPA ATTAINS (2026 Clean Water Act Section 305(b)/303(d) Integrated Report, Assessment Attribute Summary Table): 67 impaired out of 179 assessed water assessment units (626 total mapped units). [source](https://gispub.epa.gov/arcgis/rest/services/OW/ATTAINS_Assessment/MapServer/4)

**Supply that does not depend on the weather** (`weather_proof_supply`)
  - Desalination and reclaimed water as a share of supply. Directly relevant in arid states; in water-rich cold-climate states track permafrost-resilient, year-round piped supply instead.
  - Alaska: No uniform federal dataset tracks this statewide figure across U.S. jurisdictions; left blank rather than guessed.
  - Israel: 43.6 (range 43.6 to 46), confidence high. Desalinated seawater (21.1%) plus reclaimed effluents (22.5%) out of total national production in 2024. [source](https://www.cbs.gov.il/he/publications/doclib/2025/23.shnatonwaterandsewage/st23_06.pdf)
  - Singapore: 65, confidence medium. Capacity share: NEWater (up to 40%) plus desalination (up to 25%), targeting 85% by 2060. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Brochure/PDF/corporatebrochure2017.pdf)

**Treated water lost between the plant and the customer** (`water_loss`)
  - Real physical leaks plus meter error and unbilled consumption.
  - Target: Netherlands' 6.5% unbilled water benchmark across 121,565 km of cold-climate pipes.
  - Alaska: No uniform federal dataset tracks this statewide figure across U.S. jurisdictions; left blank rather than guessed.
  - Israel: 6 (range 6 to 18), confidence medium. State Comptroller: 6% average in ordinary corporations, 18% in weaker ones. [source](https://library.mevaker.gov.il/sites/DigitalLibrary/Documents/2024/2024.01-74A/EN/2024-74A-305-Water-Taagid-Taktzir-EN.pdf)
  - Singapore: 7.2 (range 7.1 to 7.2), confidence high. Distribution loss in the drinking water network (7.2% in 2025). [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 6.5 (range 6.5 to 6.7), confidence high. Unbilled/non-revenue water across 121,565 km of pipes (Vewin 2025). [source](https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf)
  - Denmark: 6.9 (range 6.8 to 7.5), confidence medium. 6.85% average distribution water loss enforced by Denmark's >10% water-loss penalty tax. [source](https://www.danva.dk/vandital)

**Treated wastewater that is used again** (`wastewater_reuse`)
  - Honest caveat: states that return treated wastewater to abundant rivers or oceans do not automatically need desert-scale farm reuse (Israel's 87%). Leave without a target unless local water scarcity makes reuse a priority.
  - Alaska: No uniform federal dataset tracks this statewide figure across U.S. jurisdictions; left blank rather than guessed.
  - Israel: 87 (range 82 to 90), confidence medium. Mostly reused for agriculture and recharge. [source](https://www.oecd.org/en/publications/ipac-policies-in-practice_22632907-en/israel-s-sustainable-water-management-plans_d81db5f5-en.html)
  - Singapore: 40 (range 23 to 40), confidence medium. A different measure: NEWater capacity as a share of total demand (up to 40%). [source](https://www.pub.gov.sg/-/media/PUB/Publications/Brochure/PDF/corporatebrochure2017.pdf)

**Water used at home, per person per day** (`home_use`)
  - Convert U.S. gallons per capita per day (GPCD) by multiplying by 3.785.
  - Target: Denmark's 97 L/person/day household benchmark (vs. 123 L in the Netherlands and 141 L in Singapore).
  - Alaska: 424, confidence medium. USGS 2015 County-Level Water Use dataset (usco2015v2.0.csv): public-supply domestic deliveries average 112.1 gallons/person/day (424 L/day), inflated in subarctic cities by winter freeze-prevention bleed lines and flat-rate unmetered residential tariffs in Anchorage and Juneau. Marked medium confidence because 2015 is the latest uniform national USGS series. [source](https://doi.org/10.5066/F7TB15V5)
  - Israel: 152, confidence medium. 55.7 m³ per person in 2020 (152 L/day) from Israel CBS household data. [source](https://jerusaleminstitute.org.il/en/blog/water_consumption/)
  - Singapore: 141 (range 141 to 142), confidence high. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 123 (range 117 to 123), confidence high. Vewin/CBS household survey (target: 100 L/day by 2035). [source](https://www.vewin.nl/nieuws/watergebruik-thuis-2025-totaal-drinkwatergebruik-daalt-buitengebruik-stijgt/)
  - Denmark: 97 (range 97 to 108), confidence medium. DANVA 2025 data: 97 L/person/day driven by universal metering and volumetric tariffs. [source](https://www.danva.dk/vandital)

**State and regional bodies that share responsibility for water** (`state_agencies`)
  - Count distinct state agencies and regional authorities splitting water quality, allocation, and financing.
  - Target: Singapore's PUB runs the full water loop under one statutory agency.
  - Alaska: 3, confidence high. Three state bodies split Alaska water: Alaska DEC (SDWA primacy, Village Safe Water & DWSRF/CWSRF), Alaska DNR Water Resources Section (water rights & well logs), and Regulatory Commission of Alaska (RCA — water/wastewater utility rate regulation) — alongside federal Indian Health Service/ANTHC rural village sanitation programs and 408 active community water systems. [source](https://dec.alaska.gov/eh/dw/)
  - Israel: 1, confidence medium. Single Israel Water Authority since 2007. [source](https://documents1.worldbank.org/curated/en/657531504204943236/pdf/Water-management-in-Israel-key-innovations-and-lessons-learned-for-water-scarce-countries.pdf)
  - Singapore: 1, confidence high. PUB runs catchments, treatment, taps, sewers, recycling, and desalination. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)

**Separate public water systems** (`water_systems`)
  - Check EPA SDWIS for total active public water systems and community water systems.
  - Alaska: 1,288 (range 406 to 1,288), confidence high. EPA Envirofacts SDWIS live inventory: 1,288 active public water systems, including 406 state-indexed community water systems (408 in EPA ECHO including Metlakatla) serving year-round residents. [source](https://data.epa.gov/efservice/WATER_SYSTEM/STATE_CODE/AK/PWS_ACTIVITY_CODE/A/COUNT/JSON)
  - Israel: 56, confidence medium. Municipal water corporations under one national regulator. [source](https://library.mevaker.gov.il/sites/DigitalLibrary/Documents/2024/2024.01-74A/EN/2024-74A-305-Water-Taagid-Taktzir-EN.pdf)
  - Singapore: 1, confidence high. Single national piped network serving 100% of residents. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 10, confidence high. Consolidated from >200 utilities down to 10 publicly owned regional companies. [source](https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf)
  - Denmark: 2,300 (range 2,300 to 2,600), confidence medium. Decentralized waterworks paired with a >10% water-loss penalty tax and national aquifer mapping. [source](https://www.danva.dk/vandital)

**Drinking water and wastewater work needed over 20 years** (`funding_need`)
  - Sum of EPA 7th Drinking Water Infrastructure Needs Survey (DWINSA) and 2022 Clean Watersheds Needs Survey (CWNS) 20-year state totals.
  - Alaska: 2.1, confidence high. Sum of EPA 7th DWINSA Alaska state drinking-water need ($1,363 M, Jan 2021 dollars) and EPA 2022 CWNS Report to Congress Table 2 clean-water need ($775 M, Jan 2022 dollars; https://www.epa.gov/system/files/documents/2024-05/2022-cwns-report-to-congress.pdf). Excludes an additional $868 M reported separately under EPA's Alaska Native Village DWINSA line and separate Indian Health Service village wastewater needs (matching how other state totals exclude tribal set-asides). [source](https://www.epa.gov/system/files/other-files/2023-09/7th%20DWINSA%20Total%20Need.xlsx)
