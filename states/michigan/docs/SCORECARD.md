# Michigan water scorecard

Written by `cargo run -- report` from `data/scorecard.toml`. Do not edit by hand.

**12 measures: 0 at level, 6 behind, 3 not measured, 3 with no target yet.**

"Not measured" means no statewide number could be found. "n/a" means the measure does not apply there or has not been looked up.

## Safe to drink

| Measure | Michigan | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| Public water systems meeting every federal health standard | 97.6% (2026) | 99.5% (2024) | 100% (2025) | 99.8% (2025) | 99.5% (2025) | 100% | **behind** by 2.4% |
| Lead service lines still in the ground | 294,388 lines (2025) | n/a | n/a | n/a | n/a | 0 lines | **behind** by 294,388 lines |
| People served by water systems that tested above enforceable PFAS limits | 239,135 people (2026) | n/a | n/a | n/a | n/a | 0 people | **behind** by 239,135 people |
| People drinking from private wells | 2,600,000 people (2024) | n/a | n/a | n/a | n/a | none yet | no target yet |

## Rivers, lakes and groundwater

| Measure | Michigan | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| Assessed water bodies that fail at least one standard | 44.4% (2026) | n/a | n/a | n/a | n/a | 0% | **behind** by 44.4% |
| Supply that does not depend on the weather | no number | 43.6% (2024) | 65% (2017) | n/a | n/a | none yet | **not measured** |

## Using it well

| Measure | Michigan | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| Treated water lost between the plant and the customer | no number | 6% (2021) | 7.2% (2025) | 6.5% (2024) | 6.9% (2025) | 6.5% | **not measured** |
| Treated wastewater that is used again | no number | 87% (2021) | 40% (2017) | n/a | n/a | none yet | **not measured** |
| Water used at home, per person per day | 248 L (2015) | 152 L (2020) | 141 L (2025) | 123 L (2025) | 97 L (2025) | 97 L | **behind** by 151 L |

## Running the system

| Measure | Michigan | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| State and regional bodies that share responsibility for water | 4 agencies (2025) | 1 agency (2007) | 1 agency (2025) | n/a | n/a | 1 agency | **behind** by 3 agencies |
| Separate public water systems | 11,385 systems (2025) | 56 systems (2021) | 1 system (2025) | 10 systems (2024) | 2,300 systems (2025) | none yet | no target yet |
| Drinking water and wastewater work needed over 20 years | $31.3 bn (2022) | n/a | n/a | n/a | n/a | none yet | no target yet |

## Notes and sources

**Public water systems meeting every federal health standard** (`meets_standards`)
  - Covers public systems regulated under Act 399 only; excludes ~2.6 million residents on private domestic wells.
  - Target: Every public system meets every enforceable federal and Michigan health standard.
  - Michigan: 97.6, confidence high. EPA ECHO/SDWIS active Community Water Systems (3-year health-based SDWA compliance window): 34 of 1,391 active CWS (87,060 residents served) recorded at least one health-based MCL, MRDL, or Treatment Technique violation, with 12 EPA Serious Violators. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=MI&p_systyp=CWS&p_act=Y)
  - Israel: 99.5, confidence high. A different measure: share of 109,166 routine microbiological tests in the supply network that met the standard. [source](https://www.cbs.gov.il/he/publications/doclib/2025/23.shnatonwaterandsewage/st23_03.pdf)
  - Singapore: 100, confidence high. A different measure: share of water tests meeting World Health Organization guidelines (100% for ten straight years). [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 99.8 (range 99.8 to 99.9), confidence high. A different measure: share of statutory drinking-water measurements meeting Dutch Drinking Water Decree limits (99.83% in 2025). [source](https://www.ilent.nl/documenten/drinkwater/drinkwater/rapporten/drinkwaterkwaliteit-2025)
  - Denmark: 99.5, confidence medium. A different measure: share of accredited microbiological samples meeting Danish quality requirements. [source](https://www.danva.dk/vandital)

**Lead service lines still in the ground** (`lead_lines`)
  - Michigan carries one of the heaviest legacy lead-pipe burdens in the United States. State law mandates full lead and galvanized-requiring-replacement removal (at least 5%/yr) and tightened the state Action Level to 12 ppb in January 2025.
  - Target: Michigan Lead and Copper Rule mandates 100% replacement of all lead and galvanized-requiring-replacement service lines.
  - Michigan: 294,388, confidence high. EPA September 2025 Updated 7th DWINSA Service Line Projections: 230,346 projected lead + 64,042 galvanized requiring replacement (GRR) = 294,388 lines out of 2,641,715 total projected service lines. [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx)

**People served by water systems that tested above enforceable PFAS limits** (`pfas`)
  - Michigan led the nation by enacting 7 enforceable state PFAS MCLs in August 2020 (including PFNA 6 ppt, PFOA 8 ppt, PFOS 16 ppt) ahead of EPA's 2024 federal 4 ppt PFOA/PFOS rule.
  - Target: Nobody drinks water above enforceable state or federal PFAS limits.
  - Michigan: 239,135, confidence high. EPA UCMR 5 July 2026 occurrence archive joined to EPA ECHO active CWS populations: 7 of 319 tested utilities (239,135 residents, 3.5% of tested population) recorded at least one entry-point sample above 2024 federal PFAS MCLs (PFOA/PFOS > 4 ppt or PFHxS/PFNA/HFPO-DA > 10 ppt). Single-sample peaks can exceed running-annual-average compliance totals. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

**People drinking from private wells** (`private_well_people`)
  - Roughly 30% of Michigan residents (~1.12 million households) rely on private domestic wells exempt from the Safe Drinking Water Act, with ~15,000 new wells drilled annually.
  - Michigan: 2,600,000 (range 2,600,000 to 3,000,000), confidence medium. EGLE and MDHHS report nearly 1.12 million private residential wells serving over 2.6 million Michiganders (low end 2.6M is the agency floor; high end 3.0M is ~30% of Michigan's ~10 million population). [source](https://www.michigan.gov/egle/about/organization/drinking-water-and-environmental-health/water-well-construction)

**Assessed water bodies that fail at least one standard** (`impaired_waters`)
  - Clean Water Act Section 305(b) / 303(d) integrated water quality assessment.
  - Target: Clean Water Act goal: every assessed water body meets its standards.
  - Michigan: 44.4, confidence high. EPA ATTAINS (2026 Clean Water Act Section 305(b)/303(d) Integrated Report, Assessment Attribute Summary Table): 3,484 impaired out of 7,850 assessed water assessment units (7,881 total mapped units). [source](https://gispub.epa.gov/arcgis/rest/services/OW/ATTAINS_Assessment/MapServer/4)

**Supply that does not depend on the weather** (`weather_proof_supply`)
  - Honest caveat: bordered by four Great Lakes, Michigan does not need seawater desalination; its resilience challenge is aging treatment/pipes, algal blooms (Western Lake Erie), and localized groundwater plumes.
  - Michigan: Not measured as a single statewide index; Great Lakes surface intakes supply major metros while rural areas draw groundwater. [source](https://www.michigan.gov/egle)
  - Israel: 43.6 (range 43.6 to 46), confidence high. Desalinated seawater (21.1%) plus reclaimed effluents (22.5%) out of total national production in 2024. [source](https://www.cbs.gov.il/he/publications/doclib/2025/23.shnatonwaterandsewage/st23_06.pdf)
  - Singapore: 65, confidence medium. Capacity share: NEWater (up to 40%) plus desalination (up to 25%), targeting 85% by 2060. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Brochure/PDF/corporatebrochure2017.pdf)

**Treated water lost between the plant and the customer** (`water_loss`)
  - Aging century-old cast-iron mains in Rust Belt cities lose treated water and drive main breaks.
  - Target: Netherlands' 6.5% unbilled water benchmark across 121,565 km of cold-climate pipes.
  - Michigan: Not yet published as a single statewide AWWA water-loss audit average across Michigan utilities. [source](https://www.michigan.gov/egle)
  - Israel: 6 (range 6 to 18), confidence medium. State Comptroller: 6% average in ordinary corporations, 18% in weaker ones. [source](https://library.mevaker.gov.il/sites/DigitalLibrary/Documents/2024/2024.01-74A/EN/2024-74A-305-Water-Taagid-Taktzir-EN.pdf)
  - Singapore: 7.2 (range 7.1 to 7.2), confidence high. Distribution loss in the drinking water network (7.2% in 2025). [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 6.5 (range 6.5 to 6.7), confidence high. Unbilled/non-revenue water across 121,565 km of pipes (Vewin 2025). [source](https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf)
  - Denmark: 6.9 (range 6.8 to 7.5), confidence medium. 6.85% average distribution water loss enforced by Denmark's >10% water-loss penalty tax. [source](https://www.danva.dk/vandital)

**Treated wastewater that is used again** (`wastewater_reuse`)
  - Honest caveat: Great Lakes Compact return-flow rules return treated wastewater to the Great Lakes basin, so desert-scale farm reuse (Israel's 87%) is not the right target for Michigan.
  - Michigan: No statewide wastewater-reuse percentage published; treated effluent returns to Great Lakes tributaries. [source](https://www.michigan.gov/egle)
  - Israel: 87 (range 82 to 90), confidence medium. Mostly reused for agriculture and recharge. [source](https://www.oecd.org/en/publications/ipac-policies-in-practice_22632907-en/israel-s-sustainable-water-management-plans_d81db5f5-en.html)
  - Singapore: 40 (range 23 to 40), confidence medium. A different measure: NEWater capacity as a share of total demand (up to 40%). [source](https://www.pub.gov.sg/-/media/PUB/Publications/Brochure/PDF/corporatebrochure2017.pdf)

**Water used at home, per person per day** (`home_use`)
  - Convert U.S. gallons per capita per day (GPCD) by multiplying by 3.785.
  - Target: Denmark's 97 L/person/day cold-climate household benchmark (vs. 123 L in the Netherlands and 141 L in Singapore).
  - Michigan: 248, confidence medium. USGS 2015 County-Level Water Use dataset (usco2015v2.0.csv): public-supply domestic deliveries average 65.6 gallons/person/day (248 L/day). Marked medium confidence because 2015 is the latest uniform national USGS state series. [source](https://doi.org/10.5066/F7TB15V5)
  - Israel: 152, confidence medium. 55.7 mÂ³ per person in 2020 (152 L/day) from Israel CBS household data. [source](https://jerusaleminstitute.org.il/en/blog/water_consumption/)
  - Singapore: 141 (range 141 to 142), confidence high. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 123 (range 117 to 123), confidence high. Vewin/CBS household survey (target: 100 L/day by 2035). [source](https://www.vewin.nl/nieuws/watergebruik-thuis-2025-totaal-drinkwatergebruik-daalt-buitengebruik-stijgt/)
  - Denmark: 97 (range 97 to 108), confidence medium. DANVA 2025 data: 97 L/person/day driven by universal metering and volumetric tariffs. [source](https://www.danva.dk/vandital)

**State and regional bodies that share responsibility for water** (`state_agencies`)
  - EGLE consolidates drinking water, wastewater, PFAS, and SRF financing under one department, though public health (MDHHS), MPART (interagency PFAS response), 45 local health departments (private wells), and GLWA (Southeast Michigan wholesale) still split duties.
  - Target: Singapore's PUB runs the full water loop under one statutory agency.
  - Michigan: 4 (range 3 to 5), confidence medium. Core actors: EGLE, MDHHS, local county health departments (private/noncommunity wells), and GLWA (regional wholesale); high end includes MPART interagency PFAS team. [source](https://www.michigan.gov/egle)
  - Israel: 1, confidence medium. Single Israel Water Authority since 2007. [source](https://documents1.worldbank.org/curated/en/657531504204943236/pdf/Water-management-in-Israel-key-innovations-and-lessons-learned-for-water-scarce-countries.pdf)
  - Singapore: 1, confidence high. PUB runs catchments, treatment, taps, sewers, recycling, and desalination. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)

**Separate public water systems** (`water_systems`)
  - Approximately 1,385 community water systems serve ~7.45 million residents, alongside ~10,000 non-community supplies regulated by EGLE and local health departments.
  - Michigan: 11,385 (range 11,000 to 11,500), confidence medium. EGLE tracks ~1,377â€“1,387 active community water supplies (serving ~7.45M people) plus roughly 10,000 non-community public water supplies. [source](https://www.michigan.gov/egle/about/organization/drinking-water-and-environmental-health/community-water-supply)
  - Israel: 56, confidence medium. Municipal water corporations under one national regulator. [source](https://library.mevaker.gov.il/sites/DigitalLibrary/Documents/2024/2024.01-74A/EN/2024-74A-305-Water-Taagid-Taktzir-EN.pdf)
  - Singapore: 1, confidence high. Single national piped network serving 100% of residents. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 10, confidence high. Consolidated from >200 utilities down to 10 publicly owned regional companies. [source](https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf)
  - Denmark: 2,300 (range 2,300 to 2,600), confidence medium. Decentralized waterworks paired with a >10% water-loss penalty tax and national aquifer mapping. [source](https://www.danva.dk/vandital)

**Drinking water and wastewater work needed over 20 years** (`funding_need`)
  - Sum of EPA's 7th Drinking Water Infrastructure Needs Survey ($16.258B drinking water, Jan 2021 dollars) and EPA's 2022 Clean Watersheds Needs Survey Report to Congress Table 2 ($15.072B clean water, Jan 2022 dollars) = $31.330B (~$1.57B/yr). Left without a target because it is an infrastructure inventory.
  - Michigan: 31.3, confidence high. Exact sum of EPA 7th DWINSA drinking-water need ($16,258M, Jan 2021 dollars) and EPA 2022 CWNS Report to Congress Table 2 clean-water need ($15,072M, Jan 2022 dollars; https://www.epa.gov/system/files/documents/2024-05/2022-cwns-report-to-congress.pdf). [source](https://www.epa.gov/system/files/other-files/2023-09/7th%20DWINSA%20Total%20Need.xlsx)
