# Hawaii water scorecard

Written by `cargo run -- report` from `data/scorecard.toml`. Do not edit by hand.

**12 measures: 2 at level, 5 behind, 1 not measured, 4 with no target yet.**

"Not measured" means no statewide number could be found. "n/a" means the measure does not apply there or has not been looked up.

## Safe to drink

| Measure | Hawaii | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| Public water systems meeting every federal health standard | 100% (2026) | 99.5% (2024) | 100% (2025) | 99.8% (2025) | 99.5% (2025) | 100% | at level |
| Lead service lines still in the ground | 419 lines (2025) | n/a | n/a | n/a | n/a | 0 lines | **behind** by 419 lines |
| People served by water systems that tested above the federal PFAS limits | 0 people (2026) | n/a | n/a | n/a | n/a | 0 people | at level |
| People drinking from private wells | 56,296 people (2015) | n/a | n/a | n/a | n/a | none yet | no target yet |

## Rivers, lakes and groundwater

| Measure | Hawaii | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| Assessed water bodies that fail at least one standard | 82.5% (2026) | n/a | n/a | n/a | n/a | 0% | **behind** by 82.5% |
| Supply that does not depend on the weather | no number | 43.6% (2024) | 65% (2017) | n/a | n/a | none yet | **not measured** |

## Using it well

| Measure | Hawaii | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| Treated water lost between the plant and the customer | 12.2% (2022) | 6% (2021) | 7.2% (2025) | 6.5% (2024) | 6.9% (2025) | 6.5% | **behind** by 5.7% |
| Treated wastewater that is used again | 14.1% (2022) | 87% (2021) | 40% (2017) | n/a | n/a | none yet | no target yet |
| Water used at home, per person per day | 545 L (2015) | 152 L (2020) | 141 L (2025) | 123 L (2025) | 97 L (2025) | 97 L | **behind** by 448 L |

## Running the system

| Measure | Hawaii | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| State and regional bodies that share responsibility for water | 3 agencies (2026) | 1 agency (2007) | 1 agency (2025) | n/a | n/a | 1 agency | **behind** by 2 agencies |
| Separate public water systems | 134 systems (2026) | 56 systems (2021) | 1 system (2025) | 10 systems (2024) | 2,300 systems (2025) | none yet | no target yet |
| Drinking water and wastewater work needed over 20 years | $5.6 bn (2022) | n/a | n/a | n/a | n/a | none yet | no target yet |

## Notes and sources

**Public water systems meeting every federal health standard** (`meets_standards`)
  - Covers public systems only, not private wells or rainwater catchment. Federal standards do not cover every contaminant.
  - Target: Every public system meets every federal health standard.
  - Hawaii: 100, confidence high. EPA ECHO/SDWIS active Community Water Systems (3-year health-based SDWA compliance window): 0 of 118 active CWS recorded a health-based MCL, MRDL, or Treatment Technique violation and 0 EPA Serious Violators — though EPA's 3-year window falls after the Nov 2021 Red Hill Navy jet-fuel crisis that contaminated Joint Base Pearl Harbor-Hickam and forced Honolulu BWS to shut down its Halawa Shaft. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=HI&p_systyp=CWS&p_act=Y)
  - Israel: 99.5, confidence high. A different measure: share of 109,166 routine microbiological tests in the supply network that met the standard. [source](https://www.cbs.gov.il/he/publications/doclib/2025/23.shnatonwaterandsewage/st23_03.pdf)
  - Singapore: 100, confidence high. A different measure: share of water tests meeting World Health Organization guidelines (100% for ten straight years). [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 99.8 (range 99.8 to 99.9), confidence high. A different measure: share of statutory drinking-water measurements meeting Dutch Drinking Water Decree limits (99.83% in 2025). [source](https://www.ilent.nl/documenten/drinkwater/drinkwater/rapporten/drinkwaterkwaliteit-2025)
  - Denmark: 99.5, confidence medium. A different measure: share of accredited microbiological samples meeting Danish quality requirements. [source](https://www.danva.dk/vandital)

**Lead service lines still in the ground** (`lead_lines`)
  - EPA's Lead and Copper Rule Improvements set a national 2037 deadline for replacing lead service lines.
  - Target: Federal goal: zero lead service lines remaining.
  - Hawaii: 419, confidence high. EPA September 2025 Updated 7th DWINSA Service Line Projections: 0 projected lead + 419 galvanized requiring replacement (GRR) out of 305,725 total projected service lines. [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx)

**People served by water systems that tested above the federal PFAS limits** (`pfas`)
  - Tracks residents served by public water systems exceeding EPA's 2024 PFAS MCLs.
  - Target: Nobody drinks water above enforceable PFAS limits.
  - Hawaii: 0, confidence high. EPA UCMR 5 July 2026 occurrence archive joined to EPA ECHO active CWS populations: 0 of 45 tested Hawaii utilities (1,455,539 residents tested) recorded an entry-point sample above 2024 federal PFAS MCLs (Honolulu BWS recorded 3.0 ppt PFHxS — below EPA's 10 ppt MCL, though above Denmark's 2 ppt sum-of-4-PFAS cap). [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

**People drinking from private wells** (`private_well_people`)
  - Private domestic wells and household rainwater catchment systems are exempt from the federal Safe Drinking Water Act.
  - Hawaii: 56,296, confidence high. USGS 2015 County-Level Water Use dataset (usco2015v2.0.csv, sum of county domestic self-supplied population DO-SSPop: 56,296 residents, 3.9% of population — primarily Big Island and Maui rainwater catchment and private wells exempt from SDWA testing). [source](https://doi.org/10.5066/F7TB15V5)

**Assessed water bodies that fail at least one standard** (`impaired_waters`)
  - Clean Water Act Section 305(b) / 303(d) integrated water quality assessment.
  - Target: Clean Water Act goal: every assessed water body meets its standards.
  - Hawaii: 82.5, confidence high. EPA ATTAINS (2026 Clean Water Act Section 305(b)/303(d) Integrated Report, Assessment Attribute Summary Table): 348 impaired out of 422 assessed water assessment units (631 total mapped units). [source](https://gispub.epa.gov/arcgis/rest/services/OW/ATTAINS_Assessment/MapServer/4)

**Supply that does not depend on the weather** (`weather_proof_supply`)
  - Desalination and reclaimed water as a share of supply. Directly relevant for island aquifers under drought and saltwater-intrusion stress.
  - Hawaii: No uniform federal dataset tracks this statewide figure across U.S. jurisdictions; left blank rather than guessed.
  - Israel: 43.6 (range 43.6 to 46), confidence high. Desalinated seawater (21.1%) plus reclaimed effluents (22.5%) out of total national production in 2024. [source](https://www.cbs.gov.il/he/publications/doclib/2025/23.shnatonwaterandsewage/st23_06.pdf)
  - Singapore: 65, confidence medium. Capacity share: NEWater (up to 40%) plus desalination (up to 25%), targeting 85% by 2060. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Brochure/PDF/corporatebrochure2017.pdf)

**Treated water lost between the plant and the customer** (`water_loss`)
  - Real physical leaks plus meter error and unbilled consumption.
  - Target: Netherlands' 6.5% unbilled water benchmark (Singapore achieves 7.2% across its island network).
  - Hawaii: 12.2 (range 11 to 14), confidence medium. HI CWRM CY 2022 Water Audit Program Summary (Act 169 validated audits) reports 28 MGD real physical water losses out of 230 MGD water supplied (12.2%) across evaluated systems: Oahu 23/163 MGD (14.1%), Kauai 2/13 MGD (15.4%), Maui 4/46 MGD (8.7%), and Hawaii County 0.4/8 MGD (5.0%). A slightly narrower measure than full NRW: covers physical real losses across county/Act 169 potable systems and excludes surface-water-only systems and apparent losses. [source](https://dlnr.hawaii.gov/cwrm/planning/hiwateraudit/)
  - Israel: 6 (range 6 to 18), confidence medium. State Comptroller: 6% average in ordinary corporations, 18% in weaker ones. [source](https://library.mevaker.gov.il/sites/DigitalLibrary/Documents/2024/2024.01-74A/EN/2024-74A-305-Water-Taagid-Taktzir-EN.pdf)
  - Singapore: 7.2 (range 7.1 to 7.2), confidence high. Distribution loss in the drinking water network (7.2% in 2025). [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 6.5 (range 6.5 to 6.7), confidence high. Unbilled/non-revenue water across 121,565 km of pipes (Vewin 2025). [source](https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf)
  - Denmark: 6.9 (range 6.8 to 7.5), confidence medium. 6.85% average distribution water loss enforced by Denmark's >10% water-loss penalty tax. [source](https://www.danva.dk/vandital)

**Treated wastewater that is used again** (`wastewater_reuse`)
  - Island aquifers with limited freshwater recharge make Singapore's NEWater (40% of demand) and Israel's 87% reuse direct operational peers.
  - Hawaii: 14.1 (range 13 to 15.5), confidence high. State of Hawaii Data Book Table 5.30 (Hawaii DOH Wastewater Branch operator reports): 18.90 MGD reused out of 134 MGD treated wastewater statewide in 2022 (14.10%; steady at 14.18% in 2020–2021). [source](https://dbedt.hawaii.gov/economic/databook/)
  - Israel: 87 (range 82 to 90), confidence medium. Mostly reused for agriculture and recharge. [source](https://www.oecd.org/en/publications/ipac-policies-in-practice_22632907-en/israel-s-sustainable-water-management-plans_d81db5f5-en.html)
  - Singapore: 40 (range 23 to 40), confidence medium. A different measure: NEWater capacity as a share of total demand (up to 40%). [source](https://www.pub.gov.sg/-/media/PUB/Publications/Brochure/PDF/corporatebrochure2017.pdf)

**Water used at home, per person per day** (`home_use`)
  - Convert U.S. gallons per capita per day (GPCD) by multiplying by 3.785.
  - Target: Denmark's 97 L/person/day household benchmark (vs. 123 L in the Netherlands and 141 L in Singapore).
  - Hawaii: 545, confidence medium. USGS 2015 County-Level Water Use dataset (usco2015v2.0.csv): public-supply domestic deliveries average 144.0 gallons/person/day (545 L/day — 3.9x Singapore's 141 L/day island benchmark, amplified by year-round landscaping and tourism demand counted in residential public supply). Marked medium confidence because 2015 is the latest uniform national USGS series. [source](https://doi.org/10.5066/F7TB15V5)
  - Israel: 152, confidence medium. 55.7 m³ per person in 2020 (152 L/day) from Israel CBS household data. [source](https://jerusaleminstitute.org.il/en/blog/water_consumption/)
  - Singapore: 141 (range 141 to 142), confidence high. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 123 (range 117 to 123), confidence high. Vewin/CBS household survey (target: 100 L/day by 2035). [source](https://www.vewin.nl/nieuws/watergebruik-thuis-2025-totaal-drinkwatergebruik-daalt-buitengebruik-stijgt/)
  - Denmark: 97 (range 97 to 108), confidence medium. DANVA 2025 data: 97 L/person/day driven by universal metering and volumetric tariffs. [source](https://www.danva.dk/vandital)

**State and regional bodies that share responsibility for water** (`state_agencies`)
  - Count distinct state agencies and regional authorities splitting water quality, allocation, and financing.
  - Target: Singapore's PUB runs the full water loop under one statutory agency.
  - Hawaii: 3, confidence high. Three state bodies split Hawaii water: Hawaii DOH (Safe Drinking Water & Wastewater Branches — SDWA primacy, SRF & cesspool conversion), DLNR Commission on Water Resource Management (CWRM — island aquifer sustainable yields & stream allocation), and Hawaii PUC (private water utilities) — alongside four county water boards/departments (Honolulu BWS, Maui DWS, Hawaii County DWS, Kauai DOW) and military utilities. [source](https://health.hawaii.gov/sdwb/)
  - Israel: 1, confidence medium. Single Israel Water Authority since 2007. [source](https://documents1.worldbank.org/curated/en/657531504204943236/pdf/Water-management-in-Israel-key-innovations-and-lessons-learned-for-water-scarce-countries.pdf)
  - Singapore: 1, confidence high. PUB runs catchments, treatment, taps, sewers, recycling, and desalination. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)

**Separate public water systems** (`water_systems`)
  - Check EPA SDWIS for total active public water systems and community water systems.
  - Hawaii: 134 (range 117 to 134), confidence high. EPA Envirofacts SDWIS live inventory: 134 active public water systems, including 117 community water systems (118 in EPA ECHO) serving year-round residents across the Hawaiian islands. [source](https://data.epa.gov/efservice/WATER_SYSTEM/STATE_CODE/HI/PWS_ACTIVITY_CODE/A/COUNT/JSON)
  - Israel: 56, confidence medium. Municipal water corporations under one national regulator. [source](https://library.mevaker.gov.il/sites/DigitalLibrary/Documents/2024/2024.01-74A/EN/2024-74A-305-Water-Taagid-Taktzir-EN.pdf)
  - Singapore: 1, confidence high. Single national piped network serving 100% of residents. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 10, confidence high. Consolidated from >200 utilities down to 10 publicly owned regional companies. [source](https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf)
  - Denmark: 2,300 (range 2,300 to 2,600), confidence medium. Decentralized waterworks paired with a >10% water-loss penalty tax and national aquifer mapping. [source](https://www.danva.dk/vandital)

**Drinking water and wastewater work needed over 20 years** (`funding_need`)
  - Sum of EPA 7th Drinking Water Infrastructure Needs Survey (DWINSA) and 2022 Clean Watersheds Needs Survey (CWNS) 20-year state totals.
  - Hawaii: 5.6, confidence high. Sum of EPA 7th DWINSA drinking-water need ($2,313 M, Jan 2021 dollars) and EPA 2022 CWNS Report to Congress Table 2 clean-water need ($3,336 M, Jan 2022 dollars; https://www.epa.gov/system/files/documents/2024-05/2022-cwns-report-to-congress.pdf) — $3,943/resident driven by Oahu sewer consent-decree upgrades, island supply redundancy after Red Hill, and Act 125 cesspool conversion. [source](https://www.epa.gov/system/files/other-files/2023-09/7th%20DWINSA%20Total%20Need.xlsx)
