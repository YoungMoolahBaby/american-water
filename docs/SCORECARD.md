# Minnesota water scorecard

Written by `cargo run -- report` from `data/scorecard.toml`. Do not edit by hand.

**18 measures: 0 at level, 11 behind, 3 not measured, 4 with no target yet.**

"Not measured" means no statewide number could be found. "n/a" means the measure does not apply there or has not been looked up.

## Safe to drink

| Measure | Minnesota | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| Public water systems meeting every federal health standard | 99.1% (2025) | 99.5% (2024) | 100% (2025) | 99.8% (2025) | 99.5% (2025) | 100% | **behind** by 0.9% |
| Lead service lines still in the ground | 100,000 lines (2026) | n/a | n/a | n/a | n/a | 0 lines | **behind** by 100,000 lines |
| People on public water with manganese above the infant guidance (100 µg/L) | 10% (2026) | n/a | n/a | n/a | n/a | 0% | **behind** by 10% |
| People drinking from a private well | 1,200,000 people (2024) | n/a | 0 people (2025) | 0 people (2024) | n/a | none yet | no target yet |
| Private wells above the nitrate limit (10 mg/L) | no number | n/a | n/a | n/a | n/a | 0% | **not measured** |
| New private wells above the arsenic limit (10 µg/L) | 11% (2020) | n/a | n/a | n/a | n/a | none yet | no target yet |
| People served by water systems that tested above the federal PFAS limits | 264,871 people (2026) | n/a | n/a | n/a | n/a | 0 people | **behind** by 264,871 people |

## Rivers, lakes and groundwater

| Measure | Minnesota | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| Assessed water bodies that fail at least one standard | 56% (2025) | n/a | n/a | n/a | n/a | 0% | **behind** by 56% |
| Waters impaired by salt (chloride) | 69 waters (2026) | n/a | n/a | n/a | n/a | 0 waters | **behind** by 69 waters |
| Supply that does not depend on the weather | no number | 43.6% (2024) | 65% (2017) | n/a | n/a | none yet | **not measured** |

## Using it well

| Measure | Minnesota | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| Treated water lost between the plant and the customer | 6.6% (2020) | 6% (2021) | 7.2% (2025) | 6.5% (2024) | 6.9% (2025) | 6.5% | **behind** by 0.1% |
| Large utilities that keep water loss under 10% | 61% (2020) | n/a | n/a | n/a | n/a | 100% | **behind** by 39% |
| Treated wastewater that is used again | no number | 87% (2021) | 40% (2017) | n/a | n/a | none yet | **not measured** |
| Water used at home, per person per day | 208 L (2018) | 152 L (2020) | 141 L (2025) | 123 L (2025) | 97 L (2025) | 97 L | **behind** by 111 L |

## Running the system

| Measure | Minnesota | Israel | Singapore | Netherlands | Denmark | Target | Status |
|---|---|---|---|---|---|---|---|
| State and regional bodies that share responsibility for water | 7 agencies (2026) | 1 agency (2007) | 1 agency (2025) | n/a | n/a | 1 agency | **behind** by 6 agencies |
| Separate public water systems | 6,582 systems (2025) | 56 systems (2021) | 1 system (2025) | 10 systems (2024) | 2,300 systems (2025) | none yet | no target yet |
| Water systems hit in the July 2026 cyberattack | 36 systems (2026) | n/a | n/a | n/a | n/a | 0 systems | **behind** by 36 systems |
| Drinking water and wastewater work needed over 20 years | $16.9 bn (2022) | n/a | n/a | n/a | n/a | none yet | no target yet |

## Notes and sources

**Public water systems meeting every federal health standard** (`meets_standards`)
  - Covers public systems only, not private wells. Federal standards do not cover everything: manganese, for one, has only a health guidance value.
  - Target: Every system meets every standard.
  - Minnesota: 99.1 (range 97.5 to 99.4), confidence high. MDH's 2025 annual report says 'more than 99%' of all 6,582 public systems met federal health standards: 97.5% of the 965 community systems where people live (low end) and 99.4% of the 5,617 noncommunity systems (high end), or 99.1% combined. Among community systems, 17 exceeded radionuclide limits (98,251 people), 6 arsenic (711) and 4 disinfection byproducts (4,889), plus 23 copper (87,516) and 7 lead (28,277) action-level exceedances. [source](https://www2cdn.web.health.state.mn.us/communities/environment/water/docs/report2025.pdf)
  - Israel: 99.5, confidence high. A different measure: share of 109,166 routine microbiological tests in the supply network that met the standard (0.5% exceeded), from Ministry of Health data via the Central Bureau of Statistics. Chemical tests are not in this table. [source](https://www.cbs.gov.il/he/publications/doclib/2025/23.shnatonwaterandsewage/st23_03.pdf)
  - Singapore: 100, confidence high. A different measure: share of water tests that meet World Health Organization guidelines. 100% every year for ten years. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 99.8 (range 99.8 to 99.9), confidence high. A different measure: share of statutory drinking-water measurements meeting Dutch Drinking Water Decree limits (99.83% in 2025, 99.84% in 2024, 99.9% in 2023), distributed without residual chlorine. ILT warns raw-source pressure from PFAS and farm runoff is rising. [source](https://www.ilent.nl/documenten/drinkwater/drinkwater/rapporten/drinkwaterkwaliteit-2025)
  - Denmark: 99.5, confidence medium. A different measure: share of accredited microbiological drinking-water samples meeting Danish quality requirements in DANVA's Vand i tal 2026 (2025 data); Denmark supplies ~99% groundwater with minimal or no chlorination. [source](https://www.danva.dk/vandital)

**Lead service lines still in the ground** (`lead_lines`)
  - At $15,000 a line the state prices the job at $1.5 billion. So far $527 million is committed (state $258 million, federal $269 million). In 2026 cities asked for $376 million and the state had to cap it at $229 million. St. Paul alone has about 17,000.
  - Target: State goal: all lead lines replaced by 2033 (federal deadline 2037).
  - Minnesota: 100,000 (range 86,316 to 136,873), confidence medium. State estimate. Low end: lines confirmed as lead on 1 September 2026. High end: the EPA's 2023 projection. Another 196,990 lines are still of unknown material, out of 1.52 million. [source](https://www.lrl.mn.gov/docs/2026/mandated/261349.pdf)

**People on public water with manganese above the infant guidance (100 µg/L)** (`manganese_people`)
  - Manganese is natural in Minnesota groundwater. There is no enforceable limit, only guidance, so systems are not required to treat it. About 3% get water above 300 µg/L, the guidance for everyone else. News reports say more than three dozen cities have warned residents; the fix is a treatment plant, which small cities struggle to pay for.
  - Target: Nobody is served water above the health guidance value.
  - Minnesota: 10, confidence medium. State estimate: about 90% of people on community systems are below 100 µg/L. The page gives no date for the estimate. [source](https://www.health.state.mn.us/communities/environment/water/contaminants/manganese.html)

**People drinking from a private well** (`private_well_people`)
  - Not bad in itself. But each of these homes is its own water utility: after the well is drilled, nobody is required to test the water again. No target until we have a better measure, such as the share of wells tested each year.
  - Minnesota: 1,200,000 (range 1,000,000 to 1,200,000), confidence medium. About 21% of Minnesotans. [source](https://www.health.mn.gov/communities/environment/water/cwf/wells.html)
  - Singapore: 0, confidence high. 100% of Singapore's population is served by PUB's piped water supply (2023 to 2025). [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 0 (range 0 to 20,000), confidence high. Effectively zero (~99.9%+ connected): Vewin's Kerngegevens 2025 records 18,048,000 residents across 8.69 million piped connections served by the 10 regional public water companies (high end allows for <0.1% remote off-grid residences). [source](https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf)

**Private wells above the nitrate limit (10 mg/L)** (`wells_nitrate`)
  - Comes from farm fertilizer and manure leaching past the roots. Worst in the southeast karst counties and the Central Sands.
  - Target: Nobody drinks water above the federal limit.
  - Minnesota: No statewide random survey. In the Department of Agriculture's Township Testing Program across 344 vulnerable townships (2013 to 2019), 9.1% of 32,217 wells exceeded 10 mg/L on initial tests (4.7% of 28,932 in the final fertilizer-attributed set, and 143 townships had 10% or more over). In the 2024 Southeast Volunteer Nitrate Monitoring Network (376 wells across 8 karst counties), 9.8% exceeded 10 mg/L (2008 to 2023 range: 7.5% to 14.6%); Central Sands network runs ~2% (2011 to 2023 range: 1.1% to 4.5%). [source](https://www.eqb.state.mn.us/sites/eqb/files/appendix_a_0.pdf)

**New private wells above the arsenic limit (10 µg/L)** (`wells_arsenic`)
  - Arsenic is natural here, so this share will not fall. The measure that matters is how many households drink it untreated, and nobody counts that yet.
  - Minnesota: 11 (range 10 to 11), confidence high. Wells drilled 2008 to 2020. Over 35% in some counties. [source](https://www.usgs.gov/news/not-all-arsenic-tests-are-created-equal)

**People served by water systems that tested above the federal PFAS limits** (`pfas`)
  - 13 community systems tested above the federal MCLs (led by Brooklyn Park, Woodbury, Hastings, South St. Paul and Stillwater), plus Scanlon which buys from Cloquet — down from 22 systems and 309,000 people in April 2024. Systems have until 2029 to meet the limits, and the EPA proposed changes to the rule in May 2026. The east metro plume (3M) is still spreading toward the Mississippi and St. Croix despite treatment in the cities.
  - Target: Nobody drinks water above the federal PFAS limits.
  - Minnesota: 264,871 (range 263,868 to 264,871), confidence high. MDH PFAS dashboard dataset (PFAS_Unified_Feature_Layer, updated 23 December 2026): 13 community systems directly above federal MCLs (263,868 people, low end) plus Scanlon (1,003 people), which purchases water from Cloquet. Only 1 system (Waite Park, 8,354 people) is above Minnesota's Health Risk Index of 1. [source](https://www.health.state.mn.us/communities/environment/water/pfasmap.html)

**Assessed water bodies that fail at least one standard** (`impaired_waters`)
  - MPCA's August 2026 final Impaired Waters List (wq-iw1-85.xlsx) has 3,998 unique impaired water bodies with 6,518 impairments (3,198 on the 303(d) TMDL list); 49 impairments were delisted in 2026.
  - Target: Clean Water Act goal: every water meets its standards.
  - Minnesota: 56, confidence medium. MPCA and MDA's September 2025 five-year assessment states 'about 56% of surface waters do not meet basic water quality standards' (page 3). Confidence is medium because neither the summary nor the 2026 Impaired Waters List workbook includes unimpaired assessed waters to give the exact denominator. [source](https://www.eqb.state.mn.us/sites/eqb/files/appendix_a_0.pdf)

**Waters impaired by salt (chloride)** (`chloride_waters`)
  - Mostly road and sidewalk salt, plus water softeners. Salt does not break down or settle out, so a salted lake stays salted.
  - Target: Clean Water Act goal: every water meets its standards.
  - Minnesota: 69, confidence high. Exact count from MPCA's August 2026 Impaired Waters List workbook (wq-iw1-85.xlsx): 69 chloride impairments across 69 distinct water bodies (up from 68 in 2024 and 50 on the 2018 list). [source](https://www.pca.state.mn.us/air-water-land-climate/minnesotas-impaired-waters-list)

**Supply that does not depend on the weather** (`weather_proof_supply`)
  - This is the heart of what Israel and Singapore did: desalination and recycled water. Minnesota does not need seawater plants. Its version of this measure is the share of supply drawn from sources that are not being drawn down, and nobody publishes that.
  - Minnesota: Not measured. In the DNR's 2025 assessment of 374 observation wells (2005 to 2024), 5.3% showed downward trends statewide — 16% in the Red River watershed and 15.4% in south-central Minnesota — while the metro province was stable or upward except one well. [source](https://www.eqb.state.mn.us/sites/eqb/files/appendix_c.pdf)
  - Israel: 43.6 (range 43.6 to 46), confidence high. Desalinated seawater (560 million m³, 21.1%) plus reclaimed effluents (596 million m³, 22.5%) out of 2,652 million m³ produced in 2024 (46.0% in 2023), from Water Authority data via the Central Bureau of Statistics. Desalination covers most drinking water; reclaimed effluents go mainly to farms. [source](https://www.cbs.gov.il/he/publications/doclib/2025/23.shnatonwaterandsewage/st23_06.pdf)
  - Singapore: 65, confidence medium. Capacity, not actual yearly share: PUB reported NEWater could meet up to 40% of demand and desalination up to 25% in 2017 (goal: 85% by 2060). Three more desalination plants opened by 2022, raising capacity further. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Brochure/PDF/corporatebrochure2017.pdf)

**Treated water lost between the plant and the customer** (`water_loss`)
  - Leaks, meter error and theft. Every lost gallon was pumped and treated for nothing. Singapore's famous 5% was an older, narrower measure; it switched in 2019 to one that counts every leak. Tightened to the Netherlands' cold-climate benchmark (6.5%).
  - Target: Netherlands' cold-climate level (unbilled water across 121,565 km of pipes).
  - Minnesota: 6.6 (range 6.6 to 11), confidence medium. All the water of the 236 large utilities with believable data, taken together. It was 8.9% in 2017. Not the whole state: 106 other large utilities did not report believable data, and small utilities lose about 11%. Recent Minn. Stat. 103G.291 updates shift utilities toward AWWA real-loss vs. apparent-loss audits, but no newer statewide average is published yet. [source](https://files.dnr.state.mn.us/waters/watermgmt_section/water_conservation/statewide-report.pdf)
  - Israel: 6 (range 6 to 18), confidence medium. State Comptroller: 6% on average in the ordinary water corporations, 18% in the 13 weak ones. No single national figure given. [source](https://library.mevaker.gov.il/sites/DigitalLibrary/Documents/2024/2024.01-74A/EN/2024-74A-305-Water-Taagid-Taktzir-EN.pdf)
  - Singapore: 7.2 (range 7.1 to 7.2), confidence high. Distribution loss in the drinking water network: 7.2% in 2023, 7.1% in 2024, 7.2% in 2025. The older measure was 5.0% to 5.6% in 2016 to 2019. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 6.5 (range 6.5 to 6.7), confidence high. Unbilled/non-revenue water from Vewin's Kerngegevens Drinkwater 2025: 75 million m³ out of 1,160 million m³ produced in 2024 (6.5%, provisional; 77 of 1,158 million m³ or 6.6% in 2023). Includes physical leaks, main flushing, firefighting, and meter error across 121,565 km of pipes. [source](https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf)
  - Denmark: 6.9 (range 6.8 to 7.5), confidence medium. DANVA Vand i tal 2026 (2025 data) reports 6.85% average distribution water loss across reporting utilities (down from ~7.5% in 2024). Denmark levies a penalty tax on utilities exceeding 10% water loss, keeping national losses well below the ~20% European average. [source](https://www.danva.dk/vandital)

**Large utilities that keep water loss under 10%** (`loss_goal_met`)
  - The total looks good because the biggest utilities are tight. This row shows the tail: 143 of 236 met the goal, so about 4 in 10 did not.
  - Target: State goal for every city serving over 1,000 people.
  - Minnesota: 61, confidence high. [source](https://files.dnr.state.mn.us/waters/watermgmt_section/water_conservation/statewide-report.pdf)

**Treated wastewater that is used again** (`wastewater_reuse`)
  - Honest caveat: Minnesota puts treated wastewater back in rivers that carry it downstream, so desert-scale farm reuse (Israel's 87%) is not the right formal target here. No target set until Minnesota picks a groundwater-recharge or industrial-reuse benchmark.
  - Minnesota: No statewide number published. A few dozen cities reuse some: about 32 cities irrigated with it in 2009, and Mankato reused about 400 million gallons in 2013. [source](https://www.health.mn.gov/communities/environment/water/docs/cwf/2018report.pdf)
  - Israel: 87 (range 82 to 90), confidence medium. Mostly to farm irrigation. Three sources give 82%, 87% and nearly 90%. [source](https://www.oecd.org/en/publications/ipac-policies-in-practice_22632907-en/israel-s-sustainable-water-management-plans_d81db5f5-en.html)
  - Singapore: 40 (range 23 to 40), confidence medium. A different measure: NEWater capacity as a share of total water demand (up to 40%), not share of wastewater. Low end (23%) is direct NEWater sales in PUB's 2025/2026 report (153.8 of 669.3 million m³ sold), which leaves out NEWater blended into reservoirs. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Brochure/PDF/corporatebrochure2017.pdf)

**Water used at home, per person per day** (`home_use`)
  - Minnesota's figure is 55 gallons. The state goal is 75 gallons; 88% of large utilities met it in 2020, dropping to 83% in the dry summer of 2023.
  - Target: Denmark's global best-in-class cold-climate level (vs. 123 L in the Netherlands and 141 L in Singapore).
  - Minnesota: 208 (range 197 to 208), confidence medium. 52 gallons in 2017 (measured over 3.4 million people, also DNR's current indoor baseline estimate), rising to 55 gallons (208 L) in 2018. No newer statewide average is published; the 2020 report shows only an unlabeled chart, and the 2025 EQB Water Availability Report notes 83% of reporting suppliers met the 75-gallon goal in 2023 (down from 92% in 2018 during dry summers). [source](https://files.dnr.state.mn.us/waters/watermgmt_section/water_conservation/2018-water-conservation-report.pdf)
  - Israel: 152, confidence medium. 55.7 m³ per person in 2020 (152 L/day), reported by the Jerusalem Institute for Policy Research from Israel Central Bureau of Statistics household data. Broader municipal use including public and commercial water was 79.9 m³ per person (218 L/day) in 2024. [source](https://jerusaleminstitute.org.il/en/blog/water_consumption/)
  - Singapore: 141 (range 141 to 142), confidence high. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 123 (range 117 to 123), confidence high. Vewin/CBS Watergebruik Thuis 2025 household survey recorded 123 L/person/day (down from 128 L in 2021). Low end (117 L) is 2024 household utility sales on Vewin's Drinkwaterdashboard. National target is 100 L/day by 2035. [source](https://www.vewin.nl/nieuws/watergebruik-thuis-2025-totaal-drinkwatergebruik-daalt-buitengebruik-stijgt/)
  - Denmark: 97 (range 97 to 108), confidence medium. DANVA Vand i tal 2026 (2025 data) reports a record-low 97 L/person/day at home, driven by universal metering, water-saving fixtures, and volumetric water pricing (Statistics Denmark broader series ranges up to ~108 L depending on year and method). [source](https://www.danva.dk/vandital)

**State and regional bodies that share responsibility for water** (`state_agencies`)
  - Minnesota: Health (drinking water), Pollution Control (pollution), Natural Resources (quantity), Agriculture (fertilizer and pesticide), Board of Water and Soil Resources (land), Public Facilities Authority (money), Met Council (Twin Cities). A 2019 legislative subcommittee said this 'may be standing in the way of achieving clean water goals'; a 2021 draft floated one Department of Water Resources.
  - Target: Singapore's PUB runs the whole loop: rain, reservoirs, taps, sewers, recycling.
  - Minnesota: 7 (range 6 to 9), confidence medium. The count depends on who you include. [source](https://bwsr.state.mn.us/state-agencies)
  - Israel: 1, confidence medium. One Water Authority since 2007. [source](https://documents1.worldbank.org/curated/en/657531504204943236/pdf/Water-management-in-Israel-key-innovations-and-lessons-learned-for-water-scarce-countries.pdf)
  - Singapore: 1, confidence high. PUB was reconstituted as Singapore's national water agency in 2001 and runs the whole water loop under one statutory board. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)

**Separate public water systems** (`water_systems`)
  - 965 are community systems (729 run by a city or town); the rest serve places like schools, resorts and factories. Most are tiny, and tiny systems are the ones that struggle to pay for treatment and security. No target: merging is not always the answer, shared services may be.
  - Minnesota: 6,582, confidence high. [source](https://www2cdn.web.health.state.mn.us/communities/environment/water/docs/report2025.pdf)
  - Israel: 56, confidence medium. A different measure: city water and sewage corporations, all under one national regulator. The plan was to merge them down to 30. [source](https://library.mevaker.gov.il/sites/DigitalLibrary/Documents/2024/2024.01-74A/EN/2024-74A-305-Water-Taagid-Taktzir-EN.pdf)
  - Singapore: 1, confidence high. PUB operates Singapore's single piped drinking water network, serving 100% of the population. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)
  - Netherlands: 10, confidence high. Consolidated from over 200 local utilities in 1950 down to 10 publicly owned regional drinking water companies serving 18.05 million residents (Vewin Kerngegevens 2025, p. 3 & 11) — achieving regional scale while keeping public ownership. [source](https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf)
  - Denmark: 2,300 (range 2,300 to 2,600), confidence medium. Honest contrast: Denmark keeps ~2,300–2,600 decentralized local waterworks (including cooperative rural plants) alongside ~78 larger regulated municipal utilities — showing low leaks and 97 L/day use are achievable even without full consolidation when paired with a >10% water-loss penalty tax and national groundwater mapping. [source](https://www.danva.dk/vandital)

**Water systems hit in the July 2026 cyberattack** (`cyber_systems_hit`)
  - Attackers reached control equipment; one city's well was switched off. One city said the affected equipment was connected by cellular. The water stayed safe to drink. How they got in has not been published.
  - Target: No outsider can operate a pump or a valve.
  - Minnesota: 36 (range 30 to 36), confidence medium. [source](https://www.mprnews.org/story/2026/07/28/30-minnesota-municipal-water-systems-targeted-cyberattack)

**Drinking water and wastewater work needed over 20 years** (`funding_need`)
  - From the two EPA surveys. Drinking water $10.2 billion, of which $6.0 billion is pipes. Wastewater and stormwater $6.7 billion, of which about $3.1 billion is septic and other small on-site systems. Equals ~$845M/yr over 20 years against $50M–$100M/yr in recurring state capital grants and $200M–$400M/yr in repayable PFA loans (tracked in docs/GOVERNANCE.md); left without a target because it is an inventory of needed work rather than a zero-spending goal.
  - Minnesota: 16.9, confidence medium. Drinking water in January 2021 dollars, wastewater in January 2022 dollars (https://www.epa.gov/system/files/documents/2024-05/2022-cwns-report-to-congress.pdf). The wastewater total was read by adding up its parts, because the table in the file is scrambled; it matches a second source. These are needs utilities reported, so the real figure is likely higher. [source](https://www.epa.gov/system/files/documents/2023-09/Seventh%20DWINSA_September2023_Final.pdf)
