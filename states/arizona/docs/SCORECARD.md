# Arizona water scorecard

Written by `cargo run -- report` from `data/scorecard.toml`. Do not edit by hand.

**12 measures: 0 at level, 7 behind, 2 not measured, 3 with no target yet.**

"Not measured" means no statewide number could be found. "n/a" means the measure does not apply there or has not been looked up.

## Safe to drink

| Measure | Arizona | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| Public water systems meeting every federal health standard | 92.4% (2026) | 99.5% (2024) | 100% (2025) | 99.8% (2025) | 99.5% (2025) | 100% | **behind** by 7.6% |
| Lead service lines still in the ground | 3,048 lines (2025) | n/a | n/a | n/a | n/a | 0 lines | **behind** by 3,048 lines |
| People served by water systems that tested above the federal PFAS limits | 1,041,906 people (2026) | n/a | n/a | n/a | n/a | 0 people | **behind** by 1,041,906 people |
| People drinking from private wells | 218,170 people (2015) | n/a | n/a | n/a | n/a | none yet | no target yet |

## Rivers, lakes and groundwater

| Measure | Arizona | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| Assessed water bodies that fail at least one standard | 51.3% (2026) | n/a | n/a | n/a | n/a | 0% | **behind** by 51.3% |
| Supply that does not depend on the weather | no number | 43.6% (2024) | 65% (2017) | n/a | n/a | none yet | **not measured** |

## Using it well

| Measure | Arizona | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| Treated water lost between the plant and the customer | no number | 6% (2021) | 7.2% (2025) | 6.5% (2024) | 6.9% (2025) | 7.2% | **not measured** |
| Treated wastewater that is used again | 52% (2025) | 87% (2021) | 40% (2017) | n/a | n/a | 87% | **behind** by 35% |
| Water used at home, per person per day | 553 L (2024) | 152 L (2020) | 141 L (2025) | 123 L (2025) | 97 L (2025) | 141 L | **behind** by 412 L |

## Running the system

| Measure | Arizona | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| State and regional bodies that share responsibility for water | 4 agencies (2025) | 1 agency (2007) | 1 agency (2025) | n/a | n/a | 1 agency | **behind** by 3 agencies |
| Separate public water systems | 1,508 systems (2024) | 56 systems (2021) | 1 system (2025) | 10 systems (2024) | 2,300 systems (2025) | none yet | no target yet |
| Drinking water and wastewater work needed over 20 years | $16.8 bn (2022) | n/a | n/a | n/a | n/a | none yet | no target yet |

## Notes and sources

**Public water systems meeting every federal health standard** (`meets_standards`)
  - Covers ADEQ-regulated public systems only, excluding tribal systems (EPA-regulated) and private domestic wells.
  - Target: Every public system meets every federal health standard.
  - Arizona: 92.4, confidence high. EPA ECHO/SDWIS active Community Water Systems (3-year health-based SDWA compliance window): 70 of 920 active CWS (173,276 residents served) recorded at least one health-based MCL, MRDL, or Treatment Technique violation, with 48 EPA Serious Violators. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=AZ&p_systyp=CWS&p_act=Y)
  - Israel: 99.5, confidence high. A different measure: share of 109,166 routine microbiological tests in the supply network that met the standard. [source](https://www.cbs.gov.il/he/publications/doclib/2025/23.shnatonwaterandsewage/st23_03.pdf)
  - Singapore: 100, confidence high. A different measure: share of water tests meeting World Health Organization guidelines (100% for ten straight years). [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 99.8 (range 99.8 to 99.9), confidence high. A different measure: share of statutory drinking-water measurements meeting Dutch Drinking Water Decree limits (99.83% in 2025). [source](https://www.ilent.nl/documenten/drinkwater/drinkwater/rapporten/drinkwaterkwaliteit-2025)
  - Denmark: 99.5, confidence medium. A different measure: share of accredited microbiological samples meeting Danish quality requirements. [source](https://www.danva.dk/vandital)

**Lead service lines still in the ground** (`lead_lines`)
  - Most Arizona cities grew rapidly after lead pipes were phased out, so Arizona's lead-line count is far smaller than older Midwest states, though EPA LCRR inventories are still resolving unknown-material lines.
  - Target: Federal goal: zero lead service lines remaining by 2037.
  - Arizona: 3,048, confidence high. EPA September 2025 Updated 7th DWINSA Service Line Projections: 0 projected lead + 3,048 galvanized requiring replacement (GRR) out of 2,586,124 projected service lines — confirming Arizona's post-lead growth era keeps lead-pipe exposure far below older Midwest states. [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx)

**People served by water systems that tested above the federal PFAS limits** (`pfas`)
  - Tracks residents served by public water systems exceeding EPA's 2024 PFAS MCLs (PFOA/PFOS 4 ppt, PFHxS 10 ppt); military and industrial plumes affect parts of Tucson and Phoenix.
  - Target: Nobody drinks water above enforceable PFAS limits.
  - Arizona: 1,041,906, confidence high. EPA UCMR 5 July 2026 occurrence archive joined to EPA ECHO active CWS populations: 25 of 152 tested utilities (1,041,906 residents, 15.4% of tested population) recorded at least one entry-point sample above 2024 federal PFAS MCLs (PFOA/PFOS > 4 ppt or PFHxS/PFNA/HFPO-DA > 10 ppt). Single-sample peaks can exceed running-annual-average compliance totals. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

**People drinking from private wells** (`private_well_people`)
  - Private domestic wells are exempt from the Safe Drinking Water Act and, outside Arizona's Active Management Areas, face minimal groundwater pumping limits.
  - Arizona: 218,170, confidence high. USGS 2015 County-Level Water Use dataset (usco2015v2.0.csv, sum of county domestic self-supplied population DO-SSPop). Outside Arizona's Active Management Areas, rural domestic wells face minimal pumping protection. [source](https://doi.org/10.5066/F7TB15V5)

**Assessed water bodies that fail at least one standard** (`impaired_waters`)
  - Clean Water Act Section 305(b) / 303(d) integrated water quality assessment.
  - Target: Clean Water Act goal: every assessed water body meets its standards.
  - Arizona: 51.3, confidence high. EPA ATTAINS (2026 Clean Water Act Section 305(b)/303(d) Integrated Report, Assessment Attribute Summary Table): 143 impaired out of 279 assessed water assessment units (349 total mapped units). [source](https://gispub.epa.gov/arcgis/rest/services/OW/ATTAINS_Assessment/MapServer/4)

**Supply that does not depend on the weather** (`weather_proof_supply`)
  - Unlike water-rich northern states, arid Arizona depends heavily on the over-allocated Colorado River (~36%–40% of total supply) and groundwater, making potable reuse, recharge, and brackish desalination directly relevant.
  - Arizona: No single official statewide percentage combining potable reuse and desalination is published yet; ADWR/GPEC report reclaimed water supplies roughly 5% of Arizona's overall water portfolio (~12% in Greater Phoenix). [source](https://www.azwater.gov/)
  - Israel: 43.6 (range 43.6 to 46), confidence high. Desalinated seawater (21.1%) plus reclaimed effluents (22.5%) out of total national production in 2024. [source](https://www.cbs.gov.il/he/publications/doclib/2025/23.shnatonwaterandsewage/st23_06.pdf)
  - Singapore: 65, confidence medium. Capacity share: NEWater (up to 40%) plus desalination (up to 25%), targeting 85% by 2060. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Brochure/PDF/corporatebrochure2017.pdf)

**Treated water lost between the plant and the customer** (`water_loss`)
  - Real physical leaks plus meter error and unbilled consumption. Large AMA municipal providers report lost-and-unaccounted-for water to ADWR (10% target for large providers).
  - Target: Singapore's audited 7.2% drinking-water distribution loss (Netherlands reaches 6.5%).
  - Arizona: Not yet compiled as a single statewide weighted average across all 751 community systems from ADWR AMA annual reports. [source](https://www.azwater.gov/conservation/public-resources)
  - Israel: 6 (range 6 to 18), confidence medium. State Comptroller: 6% average in ordinary corporations, 18% in weaker ones. [source](https://library.mevaker.gov.il/sites/DigitalLibrary/Documents/2024/2024.01-74A/EN/2024-74A-305-Water-Taagid-Taktzir-EN.pdf)
  - Singapore: 7.2 (range 7.1 to 7.2), confidence high. Distribution loss in the drinking water network (7.2% in 2025). [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 6.5 (range 6.5 to 6.7), confidence high. Unbilled/non-revenue water across 121,565 km of pipes (Vewin 2025). [source](https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf)
  - Denmark: 6.9 (range 6.8 to 7.5), confidence medium. 6.85% average distribution water loss enforced by Denmark's >10% water-loss penalty tax. [source](https://www.danva.dk/vandital)

**Treated wastewater that is used again** (`wastewater_reuse`)
  - In arid Arizona, Israel's 87% wastewater reuse is a direct operational benchmark. Greater Phoenix already reuses >89% of its municipal effluent (for irrigation, Palo Verde nuclear cooling, and aquifer recharge), though rural reuse lags.
  - Target: Arid-climate benchmark: Israel reuses ~87% of treated wastewater for irrigation and recharge.
  - Arizona: 52 (range 48 to 60), confidence medium. UCLA IoES & NRDC (April 2025 Colorado River Basin analysis of EPA/state records): Arizona recycles ~52% of treated municipal wastewater statewide (with Greater Phoenix reusing >89% of municipal effluent and 93% of Arizona's 100 largest WWTPs distributing reclaimed water). [source](https://www.ioes.ucla.edu/project/as-the-colorado-river-shrinks-states-fail-to-tap-one-of-their-most-promising-and-accessible-water-sources/)
  - Israel: 87 (range 82 to 90), confidence medium. Mostly reused for agriculture and recharge. [source](https://www.oecd.org/en/publications/ipac-policies-in-practice_22632907-en/israel-s-sustainable-water-management-plans_d81db5f5-en.html)
  - Singapore: 40 (range 23 to 40), confidence medium. A different measure: NEWater capacity as a share of total demand (up to 40%). [source](https://www.pub.gov.sg/-/media/PUB/Publications/Brochure/PDF/corporatebrochure2017.pdf)

**Water used at home, per person per day** (`home_use`)
  - Outdoor turf and pools drive huge spreads across Arizona cities: Tucson has cut residential use to ~76–80 GPCD (~288–303 L/day) through desert xeriscaping, while older Phoenix suburbs still run 140–190+ GPCD.
  - Target: Singapore's 141 L/person/day household benchmark (global arid/urban best practice; Denmark reaches 97 L/day).
  - Arizona: 553 (range 288 to 719), confidence medium. ADWR reports ~146 gallons per capita per day (553 L/day) statewide residential average. Range spans Tucson (~76 GPCD / 288 L/day) up to high-turf Phoenix-area suburbs (~190 GPCD / 719 L/day). [source](https://www.azwater.gov/conservation/public-resources)
  - Israel: 152, confidence medium. 55.7 m³ per person in 2020 (152 L/day) from Israel CBS household data. [source](https://jerusaleminstitute.org.il/en/blog/water_consumption/)
  - Singapore: 141 (range 141 to 142), confidence high. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 123 (range 117 to 123), confidence high. Vewin/CBS household survey (target: 100 L/day by 2035). [source](https://www.vewin.nl/nieuws/watergebruik-thuis-2025-totaal-drinkwatergebruik-daalt-buitengebruik-stijgt/)
  - Denmark: 97 (range 97 to 108), confidence medium. DANVA 2025 data: 97 L/person/day driven by universal metering and volumetric tariffs. [source](https://www.danva.dk/vandital)

**State and regional bodies that share responsibility for water** (`state_agencies`)
  - Arizona splits water across ADWR (quantity, Colorado River & AMAs), ADEQ (drinking water & reclaimed water quality), WIFA (SRF loans & water augmentation), and CAP/CAWCD (Colorado River canal delivery), plus the Arizona Corporation Commission for private utilities and SRP in Phoenix.
  - Target: Singapore's PUB runs the full water loop under one statutory agency.
  - Arizona: 4 (range 4 to 6), confidence medium. Four core state/regional statutory bodies (ADWR, ADEQ, WIFA, CAP/CAWCD); high end (6) includes the Arizona Corporation Commission (private water company rates) and Salt River Project (major Phoenix surface-water supplier). [source](https://www.azwater.gov/)
  - Israel: 1, confidence medium. Single Israel Water Authority since 2007. [source](https://documents1.worldbank.org/curated/en/657531504204943236/pdf/Water-management-in-Israel-key-innovations-and-lessons-learned-for-water-scarce-countries.pdf)
  - Singapore: 1, confidence high. PUB runs catchments, treatment, taps, sewers, recycling, and desalination. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)

**Separate public water systems** (`water_systems`)
  - Over 95% of Arizona's ADEQ-regulated systems are small utilities serving fewer than 10,000 people; tribal public water systems are regulated separately by EPA.
  - Arizona: 1,508 (range 751 to 1,508), confidence high. ADEQ regulates 1,508 public water systems: 751 community water systems (low end), 197 non-transient non-community systems, and 560 transient non-community systems (excluding EPA-regulated tribal systems). [source](https://www.azdeq.gov/drinking-water-compliance)
  - Israel: 56, confidence medium. Municipal water corporations under one national regulator. [source](https://library.mevaker.gov.il/sites/DigitalLibrary/Documents/2024/2024.01-74A/EN/2024-74A-305-Water-Taagid-Taktzir-EN.pdf)
  - Singapore: 1, confidence high. Single national piped network serving 100% of residents. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 10, confidence high. Consolidated from >200 utilities down to 10 publicly owned regional companies. [source](https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf)
  - Denmark: 2,300 (range 2,300 to 2,600), confidence medium. Decentralized waterworks paired with a >10% water-loss penalty tax and national aquifer mapping. [source](https://www.danva.dk/vandital)

**Drinking water and wastewater work needed over 20 years** (`funding_need`)
  - Sum of EPA's 7th Drinking Water Infrastructure Needs Survey ($12.049B drinking water, Jan 2021 dollars) and EPA's 2022 Clean Watersheds Needs Survey Report to Congress Table 2 ($4.784B clean water, Jan 2022 dollars) = $16.833B (~$842M/yr). Left without a target because it is an infrastructure inventory.
  - Arizona: 16.8, confidence high. Exact sum of EPA 7th DWINSA drinking-water need ($12,049M, Jan 2021 dollars) and EPA 2022 CWNS Report to Congress Table 2 clean-water need ($4,784M, Jan 2022 dollars; https://www.epa.gov/system/files/documents/2024-05/2022-cwns-report-to-congress.pdf). [source](https://www.epa.gov/system/files/other-files/2023-09/7th%20DWINSA%20Total%20Need.xlsx)
