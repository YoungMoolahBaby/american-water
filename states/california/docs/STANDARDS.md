# California drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and California state health/environmental agency guidance values) are based on health alone.

**15 hazards tracked: 1 has no legal limit at all, 8 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (CA city must meet) | Health bar | Gap |
|---|---|---|---|
| Lead | 15 ppb (EPA Action Level, 90th pct) | 0 ppb (EPA health goal (MCLG)) | **legal allows 15 ppb**, health goal is 0 |
| Copper | 1,300 ppb (EPA Action Level, 90th pct) | 1,300 ppb (EPA health goal (MCLG)) | same bar |
| PFOA (PFAS) | 4 ppt (EPA MCL, effective 2029 (CA DDW NL 4 ppt / RL 10 ppt)) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFOS (PFAS) | 4 ppt (EPA MCL, effective 2029 (CA DDW NL 4 ppt / RL 40 ppt)) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFHxS (PFAS) | 10 ppt (EPA MCL, effective 2029 (CA DDW NL 3 ppt / RL 10 ppt)) | 10 ppt (EPA health goal (MCLG)) | same bar |
| PFNA (PFAS) | 10 ppt (EPA MCL, effective 2029) | 10 ppt (EPA health goal (MCLG)) | same bar |
| Arsenic | 10 ppb (EPA MCL) | 0 ppb (EPA health goal (MCLG)) | **legal allows 10 ppb**, health goal is 0 |
| Nitrate (as N) | 10 ppm (EPA MCL) | 10 ppm (EPA health goal (MCLG)) | same bar |
| Manganese | none (unregulated) | 300 ppb (EPA lifetime health advisory) | **no legal limit** |
| Combined Radium (226 + 228) | 5 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 5 pCi/L**, health goal is 0 |
| Gross Alpha Particle Activity | 15 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 15 pCi/L**, health goal is 0 |
| Total Trihalomethanes (TTHM) | 80 ppb (EPA MCL (LRAA)) | No single group MCLG; individual THM compounds carry EPA MCLGs down to 0 ppb. | group limit (individual goals down to 0) |
| Haloacetic Acids (HAA5) | 60 ppb (EPA MCL (LRAA)) | No single group MCLG; dichloroacetic acid carries an EPA MCLG of 0 ppb. | group limit (individual goals down to 0) |
| Hexavalent Chromium (Cr-6, CA State MCL) | 10 ppb (CA SWRCB MCL (eff. Oct 2024)) | 0.02 ppb (CA OEHHA Public Health Goal (PHG)) | **health bar is 500x stricter** |
| 1,2,3-Trichloropropane (1,2,3-TCP, CA State MCL) | 5 ppt (CA SWRCB MCL (eff. Dec 2017)) | 0.7 ppt (CA OEHHA Public Health Goal (PHG)) | **health bar is 7.1x stricter** |

## Los Angeles, Bay Area & Central Valley vs. global best-in-class

| Dimension | Los Angeles now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| PFAS in Central Valley, Sacramento & Bay Area groundwater vs. imported surface water | Los Angeles (LADWP) & San Diego: non-detect; statewide: 11.14M Californians (28.7% tested across 166 utilities) > EPA 4 ppt | Sacramento: 41.4 ppt PFOS / 19.1 ppt PFHxS / 17.3 ppt PFOA; Fresno: 30.0 ppt PFOS / 30.0 ppt PFHxS / 16.0 ppt PFOA / 8.0 ppt PFNA | **2.0 ppt legal limit (sum of 4 PFAS)** (Denmark) | Imported snowpack and Colorado River supplies keep LA and San Diego non-detect, yet 166 California utilities serving 11.14M residents—including Sacramento, Fresno, and San Jose—test well above EPA's 4 ppt limits and Denmark's 2 ppt sum-of-4-PFAS legal cap. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |
| 505 health-violating community systems (17.3% of CA CWS) despite reinstated 10 ppb Cr-6 & SAFER | Los Angeles: 3.9 ppb lead (2023, down from 5.0 ppb in 2020); 0 active health violations across LA, San Diego, Fresno, Sacramento | 505 of 2,920 CA CWS (1.17M residents; 32 Serious Violators) failed federal health standards in EPA's 3-yr window—concentrated in Central Valley arsenic, nitrate & 1,2,3-TCP groundwater | **100% WHO tap compliance (Singapore) / 99.83% statutory compliance (Netherlands)** (Singapore & Netherlands) | California leads U.S. states on proactive rules like its reinstated Oct 2024 10 ppb Chromium-6 MCL and SB 200 SAFER fund, yet 3,063 fragmented systems leave over 500 mostly small rural utilities failing basic federal limits. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=CA&p_systyp=CWS&p_act=Y) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Fresno | Los Angeles (LADWP) | Sacramento | San Diego | San Jose (San Jose Water) |
|---|---|---|---|---|---|
| Lead | ok | **fails health** | ok | ok | ok |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | **FAILS LEGAL** | — | **FAILS LEGAL** | — | — |
| PFOS (PFAS) | **FAILS LEGAL** | — | **FAILS LEGAL** | — | **FAILS LEGAL** |
| PFHxS (PFAS) | **FAILS LEGAL** | — | **FAILS LEGAL** | — | ok |
| PFNA (PFAS) | ok | — | — | — | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |
| Hexavalent Chromium (Cr-6, CA State MCL) | — | — | — | — | — |
| 1,2,3-Trichloropropane (1,2,3-TCP, CA State MCL) | — | — | — | — | — |

## Fresno (City of Fresno Water Division, 2025)

PWSID `CA1010007` · ~545,970 people · Surface water & groundwater (Kings/San Joaquin Rivers plus Kings Subbasin municipal wells). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Central Valley's largest municipal system (546k residents). EPA SDWIS records 0 health-based violations since 2020 and 0.0 ppb lead (2025), but EPA UCMR 5 detected multi-compound urban groundwater PFAS breaching three federal MCLs: 30.0 ppt PFOS, 30.0 ppt PFHxS, 16.0 ppt PFOA, and 8.0 ppt PFNA (plus 8.6 ppt PFBS).

**Summary:** 3 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | 16 ppt (range 0–16), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 30 ppt (range 0–30), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 30 ppt (range 0–30), UCMR 5 max entry-point detection (EPA July 2026 archive) | 10 ppt | 10 ppt | **fails legal limit** |
| PFNA (PFAS) | 8 ppt (range 0–8), UCMR 5 max entry-point detection (EPA July 2026 archive) | 10 ppt | 10 ppt | passes both |

### City notes
- **Lead**: 0 mg/L (0.0 ppb) 90th-percentile tap lead in EPA SDWIS across consecutive 2019, 2022, and 2025 periods.
- **PFOA (PFAS)**: Max entry-point PFOA of 16.0 ppt is 4.0x EPA's 4.0 ppt MCL and exceeds California DDW's 10 ppt Response Level.
- **PFOS (PFAS)**: Max entry-point PFOS of 30.0 ppt is 7.5x EPA's 4.0 ppt MCL (plus 8.6 ppt PFBS detected in UCMR 5).
- **PFHxS (PFAS)**: Max entry-point PFHxS of 30.0 ppt is 3.0x EPA's 10.0 ppt MCL and California DDW's 10 ppt Response Level.
- **PFNA (PFAS)**: Max entry-point PFNA of 8.0 ppt sits just below EPA's 10.0 ppt individual MCL while contributing to EPA's PFAS Hazard Index.

## Los Angeles (LADWP) (Los Angeles Department of Water and Power, 2024)

PWSID `CA1910067` · ~3,875,566 people · Surface water & groundwater (LA Aqueduct, MWD State Water Project/Colorado River, San Fernando Valley wells). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/CA1910067/JSON)

Largest municipal water utility in the U.S. (3.88M residents). EPA SDWIS records 0 health-based violations since 2020, 3.9 ppb lead (90th percentile, Dec 2023 — down from 5.0 ppb in 2020 and below the Dutch 5 ppb cap), and non-detect regulated PFAS across EPA UCMR 5 sampling through Sept 2024.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 3.9 ppb, 90th percentile (EPA SDWIS LCR, period ending 2023-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0039 mg/L (3.9 ppb) 90th-percentile tap lead in EPA SDWIS (down from 5.0 ppb in 2020); meets EPA's 15 ppb Action Level and sits below the Netherlands' 5 ppb cap, though above EPA's 0 ppb health goal.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2024.

## Sacramento (City of Sacramento Department of Utilities (Main), 2023)

PWSID `CA3410020` · ~527,979 people · Surface water & groundwater (Sacramento & American Rivers plus groundwater wells). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

California's capital city system (528k residents). EPA SDWIS records 0 health-based violations since 2020 and 0.0 ppb lead (2023), while EPA UCMR 5 recorded severe groundwater entry-point PFAS peaks of 41.4 ppt PFOS (over 10x EPA's 4 ppt MCL and above CA DDW's 40 ppt Response Level), 19.1 ppt PFHxS, and 17.3 ppt PFOA (plus 6.2 ppt PFBS).

**Summary:** 3 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2023-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | 17.3 ppt (range 0–17.3), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 41.4 ppt (range 0–41.4), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 19.1 ppt (range 0–19.1), UCMR 5 max entry-point detection (EPA July 2026 archive) | 10 ppt | 10 ppt | **fails legal limit** |

### City notes
- **Lead**: 0 mg/L (0.0 ppb) 90th-percentile tap lead in EPA SDWIS across consecutive 2017, 2020, and 2023 periods.
- **PFOA (PFAS)**: Max entry-point PFOA of 17.3 ppt is 4.3x EPA's 4.0 ppt MCL and exceeds California DDW's 10 ppt Response Level.
- **PFOS (PFAS)**: Max entry-point PFOS of 41.4 ppt is 10.4x EPA's 4.0 ppt MCL and exceeds California DDW's 40 ppt Response Level (plus 6.2 ppt PFBS detected).
- **PFHxS (PFAS)**: Max entry-point PFHxS of 19.1 ppt is nearly 2x EPA's 10.0 ppt MCL and California DDW's 10 ppt Response Level.

## San Diego (City of San Diego Public Utilities Department, 2026)

PWSID `CA3710020` · ~1,408,937 people · Surface water (imported Colorado River & State Water Project via SDCWA/MWD, plus local reservoirs). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/CA3710020/JSON)

Serves 1.41M residents primarily from imported Colorado River and State Water Project surface water while scaling Pure Water San Diego potable reuse. EPA SDWIS records 0 health-based violations since 2020, 0.0 ppb 90th-percentile lead (2026), and non-detect regulated PFAS across EPA UCMR 5.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2026-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0 mg/L (0.0 ppb) 90th-percentile tap lead in EPA SDWIS across consecutive 2020, 2023, and 2026 compliance periods.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2023.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2023.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2023.

## San Jose (San Jose Water) (San Jose Water Company (CPUC-regulated IOU), 2025)

PWSID `CA4310011` · ~1,039,920 people · Surface water & groundwater (Santa Clara Valley aquifer, Valley Water imported supplies, and Santa Cruz Mountains watersheds). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Investor-owned utility regulated by CPUC serving 1.04M Silicon Valley residents. EPA SDWIS records 0.0 ppb 90th-percentile lead (2025) and one June 2023 Surface Water Treatment Rule (SWTR) treatment-technique violation; EPA UCMR 5 peaked at 6.2 ppt PFOS (above EPA's 4 ppt MCL) and 5.5 ppt PFHxS.

**Summary:** 1 legal failure, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | 6.2 ppt (range 0–6.2), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 5.5 ppt (range 0–5.5), UCMR 5 max entry-point detection (EPA July 2026 archive) | 10 ppt | 10 ppt | passes both |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2023-06-01** (SWTR (Rule 121) · Surface Water Filtration / Disinfection): EPA SDWIS health-based filtration / residual-disinfection Treatment Technique violation (code 41) recorded on 2023-06-01. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/CA4310011/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0 mg/L (0.0 ppb) 90th-percentile tap lead in EPA SDWIS across consecutive 2019, 2022, and 2025 monitoring periods.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 monitoring through Aug 2023.
- **PFOS (PFAS)**: Max entry-point PFOS of 6.2 ppt exceeds EPA's 4.0 ppt MCL (effective 2029) and California DDW's 4 ppt Notification Level.
- **PFHxS (PFAS)**: Max entry-point PFHxS of 5.5 ppt exceeds California DDW's 3 ppt Notification Level while remaining below EPA's 10 ppt MCL.

## Standards notes and sources

**Lead** (`lead`)
  - Federal rules only trigger action when more than 10% of sampled homes exceed 15 ppb (dropping to 10 ppb in November 2027), even though EPA states there is no safe level of lead.
  - Legal (EPA Action Level, 90th pct): 15 ppb. EPA's Lead and Copper Rule Improvements lower the action level to 10 ppb in November 2027. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 0 ppb. No known safe blood lead level. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Copper** (`copper`)
  - EPA sets both the action level and health goal at 1,300 ppb (1.3 ppm) based on short-term gastrointestinal risk.
  - Legal (EPA Action Level, 90th pct): 1,300 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 1,300 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFOA (PFAS)** (`pfoa`)
  - EPA's health goal is 0 ppt while the federal legal limit is 4 ppt (effective 2029); California DDW already enforces a 4 ppt Notification Level and 10 ppt Response Level.
  - Legal (EPA MCL, effective 2029 (CA DDW NL 4 ppt / RL 10 ppt)): 4 ppt. California State Water Board DDW enforces a 4 ppt Notification Level and 10 ppt Response Level (running annual average) ahead of EPA's binding 4.0 ppt MCL. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFOS (PFAS)** (`pfos`)
  - EPA's health goal is 0 ppt while the federal legal limit is 4 ppt (effective 2029); California DDW enforces a 4 ppt Notification Level and 40 ppt Response Level.
  - Legal (EPA MCL, effective 2029 (CA DDW NL 4 ppt / RL 40 ppt)): 4 ppt. California DDW enforces a 4 ppt Notification Level and 40 ppt Response Level ahead of EPA's binding 4.0 ppt MCL. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFHxS (PFAS)** (`pfhxs`)
  - EPA finalized a 10 ppt MCL and MCLG in 2024 (reconsideration announced May 2025); California DDW sets a 3 ppt Notification Level and 10 ppt Response Level.
  - Legal (EPA MCL, effective 2029 (CA DDW NL 3 ppt / RL 10 ppt)): 10 ppt. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 10 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFNA (PFAS)** (`pfna`)
  - EPA finalized a 10 ppt MCL and MCLG in 2024 (reconsideration announced May 2025) for long-chain PFNA detected in Central Valley urban groundwater.
  - Legal (EPA MCL, effective 2029): 10 ppt. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 10 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Arsenic** (`arsenic`)
  - EPA's health goal is 0 ppb (cancer risk), but the federal legal limit is 10 ppb as a cost-and-feasibility compromise.
  - Legal (EPA MCL): 10 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 0 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Nitrate (as N)** (`nitrate`)
  - Federal legal limit and health goal are both 10 ppm to prevent infant methemoglobinemia (blue baby syndrome), though epidemiology flags lower chronic risks.
  - Legal (EPA MCL): 10 ppm. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 10 ppm. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Manganese** (`manganese`)
  - There is no enforceable federal health limit for manganese; EPA sets only an unenforceable 50 ppb Secondary MCL for taste and staining and a 300 ppb lifetime health advisory (100 ppb infant guidance in several states).
  - Legal: no enforceable federal or state drinking water limit.
  - Health (EPA lifetime health advisory): 300 ppb. Many state health agencies advise 100 ppb for bottle-fed infants. [source](https://www.epa.gov/sdwa/drinking-water-health-advisories-has)

**Combined Radium (226 + 228)** (`radium`)
  - EPA's health goal for radioactive radium is 0 pCi/L, while the legal limit allows up to 5 pCi/L.
  - Legal (EPA MCL): 5 pCi/L. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 0 pCi/L. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Gross Alpha Particle Activity** (`gross_alpha`)
  - EPA's health goal is 0 pCi/L (cancer risk), while the legal limit is 15 pCi/L.
  - Legal (EPA MCL): 15 pCi/L. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 0 pCi/L. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Total Trihalomethanes (TTHM)** (`tthm`)
  - Regulated as a four-compound disinfection byproduct group at 80 ppb even though individual compounds (like bromodichloromethane and bromoform) carry an EPA health goal of 0 ppb.
  - Legal (EPA MCL (LRAA)): 80 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health: No single group MCLG; individual THM compounds carry EPA MCLGs down to 0 ppb.

**Haloacetic Acids (HAA5)** (`haa5`)
  - Regulated as a five-compound disinfection byproduct group at 60 ppb even though dichloroacetic acid has an EPA health goal of 0 ppb.
  - Legal (EPA MCL (LRAA)): 60 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health: No single group MCLG; dichloroacetic acid carries an EPA MCLG of 0 ppb.

**Hexavalent Chromium (Cr-6, CA State MCL)** (`chromium_6`)
  - California reinstated the nation's only binding Hexavalent Chromium MCL (10 ppb, effective Oct 1, 2024; EPA only regulates total chromium at 100 ppb), yet California OEHHA's cancer-based Public Health Goal is 500x stricter at 0.02 ppb.
  - Legal (CA SWRCB MCL (eff. Oct 2024)): 10 ppb. [source](https://www.waterboards.ca.gov/drinking_water/certlic/drinkingwater/Chromium6.html)
  - Health (CA OEHHA Public Health Goal (PHG)): 0.02 ppb. [source](https://oehha.ca.gov/water/public-health-goal/hexavalent-chromium-phg)

**1,2,3-Trichloropropane (1,2,3-TCP, CA State MCL)** (`tcp_123`)
  - California enforces a binding 5 ppt (0.005 ppb) MCL for this legacy Central Valley soil-fumigant carcinogen (EPA has no federal MCL), while OEHHA's Public Health Goal is 0.7 ppt.
  - Legal (CA SWRCB MCL (eff. Dec 2017)): 5 ppt. [source](https://www.waterboards.ca.gov/drinking_water/certlic/drinkingwater/123TCP.html)
  - Health (CA OEHHA Public Health Goal (PHG)): 0.7 ppt. [source](https://oehha.ca.gov/water/public-health-goal/public-health-goal-123-trichloropropane-drinking-water)
