# Tribal Nations (Indian Country) water scorecard

Written by `cargo run -- report` from `data/scorecard.toml`. Do not edit by hand.

**12 measures: 0 at level, 3 behind, 7 not measured, 2 with no target yet.**

"Not measured" means no statewide number could be found. "n/a" means the measure does not apply there or has not been looked up.

## Safe to drink

| Measure | Tribal Nations (Indian Country) | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| Public water systems meeting every federal health standard | 83.6% (2026) | 99.5% (2024) | 100% (2025) | 99.8% (2025) | 99.5% (2025) | 100% | **behind** by 16.4% |
| Lead service lines still in the ground | no number | n/a | n/a | n/a | n/a | 0 lines | **not measured** |
| People served by water systems that tested above the federal PFAS limits | 51,854 people (2026) | n/a | n/a | n/a | n/a | 0 people | **behind** by 51,854 people |
| People drinking from private wells or unpiped hauled water | no number | n/a | n/a | n/a | n/a | none yet | **not measured** |

## Rivers, lakes and groundwater

| Measure | Tribal Nations (Indian Country) | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| Assessed water bodies that fail at least one standard | no number | n/a | n/a | n/a | n/a | 0% | **not measured** |
| Supply that does not depend on the weather | no number | 43.6% (2024) | 65% (2017) | n/a | n/a | none yet | **not measured** |

## Using it well

| Measure | Tribal Nations (Indian Country) | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| Treated water lost between the plant and the customer | no number | 6% (2021) | 7.2% (2025) | 6.5% (2024) | 6.9% (2025) | 6.5% | **not measured** |
| Treated wastewater that is used again | no number | 87% (2021) | 40% (2017) | n/a | n/a | none yet | **not measured** |
| Water used at home, per person per day | no number | 152 L (2020) | 141 L (2025) | 123 L (2025) | 97 L (2025) | 97 L | **not measured** |

## Running the system

| Measure | Tribal Nations (Indian Country) | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| Federal and Tribal bodies that share responsibility for water | 5 agencies (2026) | 1 agency (2007) | 1 agency (2025) | n/a | n/a | 1 agency | **behind** by 4 agencies |
| Separate public water systems | 1,078 systems (2026) | 56 systems (2021) | 1 system (2025) | 10 systems (2024) | 2,300 systems (2025) | none yet | no target yet |
| Drinking water work needed over 20 years (EPA 7th DWINSA Tribal + ANV only) | $4.1 bn (2021) | n/a | n/a | n/a | n/a | none yet | no target yet |

## Notes and sources

**Public water systems meeting every federal health standard** (`meets_standards`)
  - Covers active Tribal public water systems only, not unpiped homes or hauled water.
  - Target: Every public system meets every federal health standard.
  - Tribal Nations (Indian Country): 83.6, confidence high. EPA ECHO/SDWIS active Indian Country Community Water Systems (3-year health-based SDWA compliance window): 123 of 748 active Tribal CWS (16.4%, serving 184,060 residents out of 1,122,991 total CWS population) recorded at least one health-based MCL, MRDL, or Treatment Technique violation, with 86 EPA Serious Violators (11.5%). [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_ico=Y&p_systyp=CWS&p_act=Y)
  - Israel: 99.5, confidence high. A different measure: share of 109,166 routine microbiological tests in the supply network that met the standard. [source](https://www.cbs.gov.il/he/publications/doclib/2025/23.shnatonwaterandsewage/st23_03.pdf)
  - Singapore: 100, confidence high. A different measure: share of water tests meeting World Health Organization guidelines (100% for ten straight years). [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 99.8 (range 99.8 to 99.9), confidence high. A different measure: share of statutory drinking-water measurements meeting Dutch Drinking Water Decree limits (99.83% in 2025). [source](https://www.ilent.nl/documenten/drinkwater/drinkwater/rapporten/drinkwaterkwaliteit-2025)
  - Denmark: 99.5, confidence medium. A different measure: share of accredited microbiological samples meeting Danish quality requirements. [source](https://www.danva.dk/vandital)

**Lead service lines still in the ground** (`lead_lines`)
  - EPA's Lead and Copper Rule Improvements set a national 2037 deadline for replacing lead service lines.
  - Target: Federal goal: zero lead service lines remaining.
  - Tribal Nations (Indian Country): Not published separately for Tribal Nations: EPA's September 2025 Updated 7th DWINSA Service Line Projections workbook lists 50 states, D.C., and 5 territories without a Tribal / Indian Country row.

**People served by water systems that tested above the federal PFAS limits** (`pfas`)
  - Tracks residents served by Tribal public water systems exceeding EPA's 2024 PFAS MCLs.
  - Target: Nobody drinks water above enforceable PFAS limits.
  - Tribal Nations (Indian Country): 51,854, confidence high. EPA UCMR 5 July 2026 occurrence archive (EPA Regions 01-10 + NN primacy) joined to EPA ECHO Indian Country active CWS populations: 6 of 115 tested Tribal systems (51,854 residents, 7.8% of 668,359 tested population) recorded an entry-point sample above 2024 federal PFAS MCLs â€” led by Mashantucket Pequot, CT (22.2k, 7.4 ppt PFOA), Pala North, CA (14.3k, 6.1 ppt PFOA), Rincon Northern, CA (7.0k, 8.9 ppt PFOS / 5.6 ppt PFOA), Pottawatomie Co. RWD #3, OK (5.8k, 4.1 ppt PFOS), and Fort Washakie / Wind River, WY (2.6k, 9.3 ppt PFOA). [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

**People drinking from private wells or unpiped hauled water** (`private_well_people`)
  - Private wells and unpiped hauled-water homes are exempt from the federal Safe Drinking Water Act.
  - Tribal Nations (Indian Country): Not broken out in USGS 2015 county water-use tables. Separately, the Indian Health Service (IHS) Sanitation Deficiency System Annual Report to Congress tracks over 100,000 American Indian and Alaska Native homes requiring safe water or sanitation facilities â€” including thousands of homes lacking indoor piped water altogether (notably across the Navajo Nation and rural Alaska Native Villages).

**Assessed water bodies that fail at least one standard** (`impaired_waters`)
  - Clean Water Act Section 305(b) / 303(d) integrated water quality assessment.
  - Target: Clean Water Act goal: every assessed water body meets its standards.
  - Tribal Nations (Indian Country): No uniform nationwide Indian Country % exists because only a small subset of the 574 Tribes hold Clean Water Act TAS assessment reporting in EPA ATTAINS (among those reporting in EPA ATTAINS MapServer Table 4, 135 of 229 assessed Tribal water units — 59.0% — are impaired).

**Supply that does not depend on the weather** (`weather_proof_supply`)
  - Desalination and reclaimed water as a share of supply â€” directly relevant for arid Southwest Tribes facing Colorado River and aquifer depletion.
  - Tribal Nations (Indian Country): Not measured uniformly across all 574 federally recognized Tribes.
  - Israel: 43.6 (range 43.6 to 46), confidence high. Desalinated seawater (21.1%) plus reclaimed effluents (22.5%) out of total national production in 2024. [source](https://www.cbs.gov.il/he/publications/doclib/2025/23.shnatonwaterandsewage/st23_06.pdf)
  - Singapore: 65, confidence medium. Capacity share: NEWater (up to 40%) plus desalination (up to 25%), targeting 85% by 2060. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Brochure/PDF/corporatebrochure2017.pdf)

**Treated water lost between the plant and the customer** (`water_loss`)
  - Real physical leaks plus meter error and unbilled consumption.
  - Target: Netherlands' 6.5% unbilled water benchmark across 121,565 km of pipes.
  - Tribal Nations (Indian Country): No uniform national AWWA water-loss audit dataset exists across the 748 Tribal CWS.
  - Israel: 6 (range 6 to 18), confidence medium. State Comptroller: 6% average in ordinary corporations, 18% in weaker ones. [source](https://library.mevaker.gov.il/sites/DigitalLibrary/Documents/2024/2024.01-74A/EN/2024-74A-305-Water-Taagid-Taktzir-EN.pdf)
  - Singapore: 7.2 (range 7.1 to 7.2), confidence high. Distribution loss in the drinking water network (7.2% in 2025). [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 6.5 (range 6.5 to 6.7), confidence high. Unbilled/non-revenue water across 121,565 km of pipes (Vewin 2025). [source](https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf)
  - Denmark: 6.9 (range 6.8 to 7.5), confidence medium. 6.85% average distribution water loss enforced by Denmark's >10% water-loss penalty tax. [source](https://www.danva.dk/vandital)

**Treated wastewater that is used again** (`wastewater_reuse`)
  - Honest caveat: varies dramatically between arid Southwest reservations (where reuse is vital) and water-rich Great Lakes / Pacific Northwest / Alaska Tribes.
  - Tribal Nations (Indian Country): Not measured uniformly across Indian Country.
  - Israel: 87 (range 82 to 90), confidence medium. Mostly reused for agriculture and recharge. [source](https://www.oecd.org/en/publications/ipac-policies-in-practice_22632907-en/israel-s-sustainable-water-management-plans_d81db5f5-en.html)
  - Singapore: 40 (range 23 to 40), confidence medium. A different measure: NEWater capacity as a share of total demand (up to 40%). [source](https://www.pub.gov.sg/-/media/PUB/Publications/Brochure/PDF/corporatebrochure2017.pdf)

**Water used at home, per person per day** (`home_use`)
  - Convert U.S. gallons per capita per day (GPCD) by multiplying by 3.785.
  - Target: Denmark's 97 L/person/day household benchmark (note: unpiped water-hauling homes on reservations often survive on a fraction of basic WHO health minimums).
  - Tribal Nations (Indian Country): Not published as an Indian Country total in USGS 2015 county water-use tables.
  - Israel: 152, confidence medium. 55.7 mÂ³ per person in 2020 (152 L/day) from Israel CBS household data. [source](https://jerusaleminstitute.org.il/en/blog/water_consumption/)
  - Singapore: 141 (range 141 to 142), confidence high. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 123 (range 117 to 123), confidence high. Vewin/CBS household survey (target: 100 L/day by 2035). [source](https://www.vewin.nl/nieuws/watergebruik-thuis-2025-totaal-drinkwatergebruik-daalt-buitengebruik-stijgt/)
  - Denmark: 97 (range 97 to 108), confidence medium. DANVA 2025 data: 97 L/person/day driven by universal metering and volumetric tariffs. [source](https://www.danva.dk/vandital)

**Federal and Tribal bodies that share responsibility for water** (`state_agencies`)
  - Count distinct federal and Tribal institutional layers splitting SDWA primacy, construction, water rights, and O&M.
  - Target: Singapore's PUB runs the full water loop under one statutory agency.
  - Tribal Nations (Indian Country): 5, confidence high. Five separate federal/Tribal agency layers split Indian Country water: U.S. EPA Regions 1-10 (direct SDWA primacy over 599 Tribal CWS + Tribal DWSRF set-asides), Navajo Nation EPA (sole Tribe with SDWA primacy, 149 CWS), Indian Health Service (IHS Sanitation Facilities Construction & SDS), Bureau of Indian Affairs / Education (water rights, trust land & BIE school systems), and USDA Rural Development / Bureau of Reclamation â€” alongside 574 Tribal governments. [source](https://www.epa.gov/tribal/drinking-water-grants-tribes)
  - Israel: 1, confidence medium. Single Israel Water Authority since 2007. [source](https://documents1.worldbank.org/curated/en/657531504204943236/pdf/Water-management-in-Israel-key-innovations-and-lessons-learned-for-water-scarce-countries.pdf)
  - Singapore: 1, confidence high. PUB runs catchments, treatment, taps, sewers, recycling, and desalination. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)

**Separate public water systems** (`water_systems`)
  - Check EPA SDWIS/ECHO for total active Indian Country public water systems and community water systems.
  - Tribal Nations (Indian Country): 1,078 (range 748 to 1,078), confidence high. Exact 100% match between EPA ECHO (`p_ico=Y`) and EPA Envirofacts (`PRIMACY_AGENCY_CODE` = NN + EPA Regions 01-10): 1,078 active Tribal public water systems, including 748 active community water systems (149 under Navajo Nation primacy + 599 under EPA Regions 1-10 direct primacy) serving 1,122,991 residents. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_ico=Y&p_act=Y)
  - Israel: 56, confidence medium. Municipal water corporations under one national regulator. [source](https://library.mevaker.gov.il/sites/DigitalLibrary/Documents/2024/2024.01-74A/EN/2024-74A-305-Water-Taagid-Taktzir-EN.pdf)
  - Singapore: 1, confidence high. Single national piped network serving 100% of residents. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 10, confidence high. Consolidated from >200 utilities down to 10 publicly owned regional companies. [source](https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf)
  - Denmark: 2,300 (range 2,300 to 2,600), confidence medium. Decentralized waterworks paired with a >10% water-loss penalty tax and national aquifer mapping. [source](https://www.danva.dk/vandital)

**Drinking water work needed over 20 years (EPA 7th DWINSA Tribal + ANV only)** (`funding_need`)
  - EPA 7th Drinking Water Infrastructure Needs Survey (DWINSA) Indian Country + Alaska Native Village total (excludes Tribal wastewater, which EPA CWNS omits and IHS tracks separately).
  - Tribal Nations (Indian Country): 4.1, confidence high. EPA 7th DWINSA drinking-water need alone ($4,072 M, Jan 2021 dollars, strictly excluded from all 52 state/territory totals): $668 M Navajo Nation + $868 M Alaska Native Villages + $2,536 M EPA Regions 1-10 Indian Country ($911M R9, $696M R8, $279M R10, $251M R6, $230M R5, $89M R4, $37M R7, $34M R2, $10M R1, $1M R3). Does not include Tribal wastewater or unpiped-home sanitation needs, which EPA 2022 CWNS excludes and IHS tracks separately at billions more (https://www.ihs.gov/newsroom/reports-to-congress/). [source](https://www.epa.gov/system/files/other-files/2023-09/7th%20DWINSA%20Total%20Need.xlsx)
