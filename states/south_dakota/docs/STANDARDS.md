# South Dakota drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and South Dakota state health/environmental agency guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (SD city must meet) | Health bar | Gap |
|---|---|---|---|
| Lead | 15 ppb (EPA Action Level, 90th pct) | 0 ppb (EPA health goal (MCLG)) | **legal allows 15 ppb**, health goal is 0 |
| Copper | 1,300 ppb (EPA Action Level, 90th pct) | 1,300 ppb (EPA health goal (MCLG)) | same bar |
| PFOA (PFAS) | 4 ppt (EPA MCL, effective 2029) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFOS (PFAS) | 4 ppt (EPA MCL, effective 2029) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFHxS (PFAS) | 10 ppt (EPA MCL, effective 2029) | 10 ppt (EPA health goal (MCLG)) | same bar |
| Arsenic | 10 ppb (EPA MCL) | 0 ppb (EPA health goal (MCLG)) | **legal allows 10 ppb**, health goal is 0 |
| Nitrate (as N) | 10 ppm (EPA MCL) | 10 ppm (EPA health goal (MCLG)) | same bar |
| Manganese | none (unregulated) | 300 ppb (EPA lifetime health advisory) | **no legal limit** |
| Combined Radium (226 + 228) | 5 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 5 pCi/L**, health goal is 0 |
| Gross Alpha Particle Activity | 15 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 15 pCi/L**, health goal is 0 |
| Total Trihalomethanes (TTHM) | 80 ppb (EPA MCL (LRAA)) | No single group MCLG; individual THM compounds carry EPA MCLGs down to 0 ppb. | group limit (individual goals down to 0) |
| Haloacetic Acids (HAA5) | 60 ppb (EPA MCL (LRAA)) | No single group MCLG; dichloroacetic acid carries an EPA MCLG of 0 ppb. | group limit (individual goals down to 0) |

## Sioux Falls, Rapid City, Aberdeen, Brookings & Rapid Valley vs. global best-in-class

| Dimension | Sioux Falls now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| Brookings (8.0 ppb) & Rapid City (6.0 ppb) tap lead over Dutch 5 ppb cap, Aberdeen's 7 IESWTR violations & 14 failing CWS | Sioux Falls (216k): 3.0 ppb lead (2024), non-detect PFAS & 0 violations; Rapid City (72k): 6.0 ppb lead (>Dutch 5 ppb) | Brookings: 8.0 ppb lead (down from 14 ppb in 2021) + 2020 TTHM MCL; Aberdeen: 7 IESWTR turbidity violations (2022-2026); statewide: 14 health-violating CWS & 5,031 lead/GRR pipes | **5.0 ppb legal lead cap & 99.83% compliance across 10 consolidated regional utilities** (Netherlands) | South Dakota's 512 small community systems (serving 935k residents) face recurring surface-water turbidity treatment challenges in smaller cities like Aberdeen and lingering legacy lead plumbing in Brookings and Rapid City. [source](https://data.epa.gov/efservice/VIOLATION/PWSID/SD4600020/IS_HEALTH_BASED_IND/Y/JSON) |
| Ellsworth/Rapid Valley PFAS plume (5.7 ppt PFOS / 5.8 ppt PFHxS), 129k private wells (13.8%) & $3,529/person backlog | Sioux Falls & Aberdeen: non-detect PFAS; Rapid City: 5.6 ppt PFHxS (>Denmark 2 ppt); statewide: 11,408 residents > EPA PFAS limits | Rapid Valley Sanitary District (11.4k, near Ellsworth AFB): 5.7 ppt PFOS & 5.8 ppt PFHxS; 128,711 South Dakotans (13.8%) on unregulated private wells; $3.3B ($3,529/person) backlog | **2.0 ppt legal PFAS limit, national aquifer mapping & 97 L/day home use** (Denmark) | Military AFFF contamination near Rapid City/Ellsworth AFB drives 100% of South Dakota's municipal UCMR 5 PFAS exceedance while 129k rural/tribal residents on private wells remain outside SDWA monitoring. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Aberdeen, SD | Brookings | Rapid City | Rapid Valley (Ellsworth Corridor) | Sioux Falls |
|---|---|---|---|---|---|
| Lead | **fails health** | **fails health** | **fails health** | **fails health** | **fails health** |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | — | — | — | — |
| PFOS (PFAS) | — | — | — | **FAILS LEGAL** | — |
| PFHxS (PFAS) | — | — | ok | ok | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | **FAILS LEGAL** | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Aberdeen, SD (City of Aberdeen Water Treatment Plant, 2026)

PWSID `SD4600020` · ~27,989 people · Surface water (Elm River & Willow Creek reservoirs). [Water quality report](https://data.epa.gov/efservice/VIOLATION/PWSID/SD4600020/IS_HEALTH_BASED_IND/Y/JSON)

Northeastern South Dakota's regional hub (28k residents). While tap lead is 3.0 ppb (June 2025) and EPA UCMR 5 PFAS was non-detect, EPA SDWIS records seven health-based Interim Enhanced Surface Water Treatment Rule (IESWTR) turbidity/filtration Treatment Technique violations from April 2022 through Feb 2026 (codes 43/44-0300-122).

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 3 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-06-30) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2026-02-01** (IESWTR (Rule 122) · Surface Water Turbidity / Filtration): Seven EPA SDWIS health-based IESWTR turbidity Treatment Technique violations (codes 43/44-0300) recorded between Apr 2022 and Feb 2026. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/SD4600020/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0.003 mg/L (3.0 ppb) 90th-percentile tap lead in EPA SDWIS (down from 4.0 ppb in 2024); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Oct 2023.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Oct 2023.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Oct 2023.

## Brookings (Brookings Municipal Utilities, 2023)

PWSID `SD4600071` · ~23,377 people · Groundwater (Big Sioux Aquifer wellfields). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/SD4600071/JSON)

Eastern South Dakota university city (23k residents). EPA SDWIS records a July 2020 Stage 2 TTHM MCL violation (code 02/2950/220) and elevated tap lead that improved from 14.0 ppb (June 2021) and 11.0 ppb (2022) down to 8.0 ppb (2023) — still failing Netherlands' 5 ppb lead cap. No regulated PFAS exceedance was recorded in EPA UCMR 5.

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 8 ppb, 90th percentile (EPA SDWIS LCR, period ending 2023-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| Total Trihalomethanes (TTHM) | 81 ppb, EPA SDWIS Stage 2 DBPR MCL violation (Jul 2020 LRAA = 81.0 ppb vs. 80 ppb federal MCL) | 80 ppb | group (down to 0) | **fails legal limit** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2020-07-01** (Stage 2 DBP Rule (Rule 220) · Total Trihalomethanes (TTHM)): EPA SDWIS Stage 2 TTHM MCL violation at 81.0 ppb LRAA (code 02/2950 vs. 80 ppb federal MCL) recorded in July 2020. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/SD4600071/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0.008 mg/L (8.0 ppb) 90th-percentile tap lead in EPA SDWIS (improved from 14.0 ppb in 2021 and 11.0 ppb in 2022); meets EPA's 15 ppb Action Level but still fails Netherlands' 5 ppb cap.
- **Total Trihalomethanes (TTHM)**: Exceeded EPA's 80 ppb federal TTHM legal limit in Q3 2020.
- **PFOA (PFAS)**: Not detected across 4 EPA UCMR 5 entry-point samples through Jun 2024 (120 total Brookings UCMR 5 records; 37.4 ug/L lithium detected).
- **PFOS (PFAS)**: Not detected across 4 EPA UCMR 5 entry-point samples through Jun 2024.
- **PFHxS (PFAS)**: Not detected across 4 EPA UCMR 5 entry-point samples through Jun 2024.

## Rapid City (City of Rapid City Water Division, 2025)

PWSID `SD4600406` · ~72,009 people · Surface water & groundwater (Rapid Creek & Madison/Minnelusa deep aquifers). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/SD4600406/JSON)

Western South Dakota's largest utility (72k residents). EPA SDWIS records 0 health-based violations since 2020, but 90th-percentile tap lead rose to 6.0 ppb in 2024 (failing Netherlands' 5 ppb cap, up from 2.0 ppb in 2021) and EPA UCMR 5 detected 5.6 ppt PFHxS through Sept 2025 (below EPA's 10 ppt MCL but 2.8x Denmark's 2 ppt sum-of-4-PFAS legal cap).

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 6 ppb, 90th percentile (EPA SDWIS LCR, period ending 2024-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | 5.6 ppt, EPA UCMR 5 peak entry-point sample (through Sept 2025) | 10 ppt | 10 ppt | passes both |

### City notes
- **Lead**: 0.006 mg/L (6.0 ppb) 90th-percentile tap lead in EPA SDWIS (up from 2.0 ppb in 2021); meets EPA's 15 ppb Action Level but fails Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Sept 2025.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Sept 2025.
- **PFHxS (PFAS)**: 5.6 ppt PFHxS peak in EPA UCMR 5 — below EPA's 10 ppt MCL, but 2.8x Denmark's 2 ppt sum-of-4-PFAS legal cap.

## Rapid Valley (Ellsworth Corridor) (Rapid Valley Sanitary District, 2024)

PWSID `SD4600274` · ~11,408 people · Surface water (Rapid Creek — Rapid Valley WTP near Ellsworth AFB). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Eastern Rapid City / Box Elder corridor utility (11.4k residents near Ellsworth Air Force Base) accounting for 100% of South Dakota's municipal UCMR 5 PFAS exceedance total: entry-point samples hit 5.7 ppt PFOS (>EPA's 4 ppt MCL) and 5.8 ppt PFHxS through Dec 2024. Tap lead is 3.0 ppb (2024) with 0 SDWIS health violations since 2020.

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 3 ppb, 90th percentile (EPA SDWIS LCR, period ending 2024-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | 5.7 ppt, EPA UCMR 5 peak entry-point sample (through Dec 2024) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 5.8 ppt, EPA UCMR 5 peak entry-point sample (through Dec 2024) | 10 ppt | 10 ppt | passes both |

### City notes
- **Lead**: 0.003 mg/L (3.0 ppb) 90th-percentile tap lead in EPA SDWIS; meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Dec 2024.
- **PFOS (PFAS)**: 5.7 ppt PFOS peak in EPA UCMR 5 — exceeds EPA's 4 ppt MCL (effective 2029).
- **PFHxS (PFAS)**: 5.8 ppt PFHxS peak in EPA UCMR 5 — below EPA's 10 ppt MCL, but combined PFOS+PFHxS reaches 11.5 ppt (5.75x Denmark's 2 ppt legal cap).

## Sioux Falls (City of Sioux Falls Water Purification Plant, 2024)

PWSID `SD4600294` · ~216,462 people · Surface water & groundwater (Big Sioux River, Skunk Creek aquifer & Lewis & Clark Regional Missouri River pipeline). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/SD4600294/JSON)

South Dakota's largest municipal utility (216k residents — backed by the tri-state Lewis & Clark Regional Water System Missouri River pipeline). EPA SDWIS records 0 health-based violations since 2020 and 3.0 ppb 90th-percentile tap lead (2024, up from 1.0 ppb in 2021), while EPA UCMR 5 recorded non-detect regulated PFAS through May 2024.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 3 ppb, 90th percentile (EPA SDWIS LCR, period ending 2024-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.003 mg/L (3.0 ppb) 90th-percentile tap lead in EPA SDWIS (up from 1.0 ppb in 2021); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through May 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through May 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through May 2024.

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if South Dakota enforces a stricter or earlier state MCL.
  - Legal (EPA MCL, effective 2029): 4 ppt. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFOS (PFAS)** (`pfos`)
  - EPA's health goal is 0 ppt, while the enforceable federal limit is 4 ppt (effective 2029).
  - Legal (EPA MCL, effective 2029): 4 ppt. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFHxS (PFAS)** (`pfhxs`)
  - EPA finalized a 10 ppt MCL and MCLG in 2024 (reconsideration announced May 2025). Some states enforce stricter state PFHxS MCLs.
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
