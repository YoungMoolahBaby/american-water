# Georgia drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Georgia state health/environmental agency guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (GA city must meet) | Health bar | Gap |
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

## Atlanta, Gwinnett, Columbus, Augusta & Savannah vs. global best-in-class

| Dimension | Atlanta now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| Severe river-basin PFAS (Augusta 51.2/51.0 ppt; Columbus 33.9 ppt) & carpet-mill plumes | Atlanta & Gwinnett: non-detect regulated PFAS; statewide: 1.74M Georgians (17.7% tested across 43 utilities) > EPA 4 ppt | Augusta: 51.2 ppt PFHxS / 51.0 ppt PFOS / 29.9 ppt PFOA; Columbus: 33.9 ppt PFOA / 8.4 ppt PFOS (plus Dalton/Rome Coosa River carpet-mill plumes) | **2.0 ppt legal limit (sum of 4 PFAS)** (Denmark) | Georgia relies on EPA's 2029 federal floor rather than state PFAS MCLs, leaving major river cities like Augusta and Columbus over 8x-12x EPA limits and far above Denmark's 2 ppt sum-of-4-PFAS legal cap. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |
| $45.2B 20-year backlog ($3,999/person) & 53,857 lead/GRR pipes across 1,722 utilities | Atlanta: 1.4 ppb lead (2024); Savannah: 3.9 ppb (2024); 25 EPA Serious Violators statewide despite 99.9% headline CWS compliance | $45.2B total need ($19.7B drinking water + $25.6B clean water), 53,857 projected lead/GRR lines, and 1.51M residents on unregulated private wells | **99.83% statutory compliance & 6.5% distribution loss across 10 consolidated regional utilities** (Netherlands) | Aging urban water mains (underscored by Atlanta's 2024 trunk-main failures), 25 Serious Violator small systems, and 288 L/day home water use drive one of the Southeast's heaviest per-capita infrastructure backlogs. [source](https://www.epa.gov/system/files/other-files/2023-09/7th%20DWINSA%20Total%20Need.xlsx) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Atlanta | Augusta (Richmond County) | Columbus, GA | Gwinnett County (Metro Atlanta) | Savannah |
|---|---|---|---|---|---|
| Lead | **fails health** | **fails health** | **fails health** | ok | **fails health** |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | **FAILS LEGAL** | **FAILS LEGAL** | — | — |
| PFOS (PFAS) | — | **FAILS LEGAL** | **FAILS LEGAL** | — | — |
| PFHxS (PFAS) | — | **FAILS LEGAL** | ok | — | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Atlanta (City of Atlanta Department of Watershed Management, 2024)

PWSID `GA1210001` · ~1,089,893 people · Surface water (Chattahoochee River). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/GA1210001/JSON)

Georgia's largest municipal water utility (1.09M residents). EPA SDWIS records 0 health-based violations since 2020 and 1.4 ppb 90th-percentile lead (2024, down from 2.4 ppb in 2021), and EPA UCMR 5 recorded non-detect PFOA/PFOS/PFHxS (4.6 ppt PFBS), though aging transmission mains caused major 2024 boil-water outages.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.4 ppb, 90th percentile (EPA SDWIS LCR, period ending 2024-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0014 mg/L (1.4 ppb) 90th-percentile tap lead in EPA SDWIS (down from 2.4 ppb in 2021); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2023 (4.6 ppt PFBS detected).
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2023.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2023.

## Augusta (Richmond County) (Augusta Utilities Department (Richmond County Water System), 2025)

PWSID `GA2450000` · ~204,000 people · Surface water & groundwater (Savannah River / Augusta Canal plus wellfields). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

East Georgia's largest utility (204k residents). EPA SDWIS records 0 health-based violations since 2020 and 1.4 ppb lead (2025), yet EPA UCMR 5 recorded severe multi-compound PFAS breaching all three major federal MCLs: 51.2 ppt PFHxS (5.1x EPA's 10 ppt MCL), 51.0 ppt PFOS (12.8x EPA's 4 ppt MCL), and 29.9 ppt PFOA (7.5x EPA's 4 ppt MCL, plus 5.9 ppt PFBS).

**Summary:** 3 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.4 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 29.9 ppt (range 0–29.9), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 51 ppt (range 0–51), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 51.2 ppt (range 0–51.2), UCMR 5 max entry-point detection (EPA July 2026 archive) | 10 ppt | 10 ppt | **fails legal limit** |

### City notes
- **Lead**: 0.0014 mg/L (1.4 ppb) 90th-percentile tap lead in EPA SDWIS (1.6 ppb in 2019 and 2022).
- **PFOA (PFAS)**: Max entry-point PFOA of 29.9 ppt is 7.5x EPA's 4.0 ppt MCL (effective 2029).
- **PFOS (PFAS)**: Max entry-point PFOS of 51.0 ppt is 12.8x EPA's 4.0 ppt MCL (plus 5.9 ppt PFBS detected in UCMR 5).
- **PFHxS (PFAS)**: Max entry-point PFHxS of 51.2 ppt is 5.1x EPA's 10.0 ppt MCL.

## Columbus, GA (Columbus Water Works, 2025)

PWSID `GA2150000` · ~229,000 people · Surface water (Chattahoochee River / Lake Oliver). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

West-central Georgia's regional utility (229k residents) drawing from the Chattahoochee River below metro Atlanta and LaGrange. EPA SDWIS records 0 health-based violations since 2020 and 1.4 ppb lead (2025), yet EPA UCMR 5 through Aug 2024 peaked at 33.9 ppt PFOA (8.5x EPA's 4 ppt MCL), 8.4 ppt PFOS, and 4.7 ppt PFHxS (plus 5.0 ppt PFBS).

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.4 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 33.9 ppt (range 0–33.9), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 8.4 ppt (range 0–8.4), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 4.7 ppt (range 0–4.7), UCMR 5 max entry-point detection (EPA July 2026 archive) | 10 ppt | 10 ppt | passes both |

### City notes
- **Lead**: 0.0014 mg/L (1.4 ppb) 90th-percentile tap lead in EPA SDWIS (down from 1.8 ppb in 2022 and 2.2 ppb in 2021).
- **PFOA (PFAS)**: Max entry-point PFOA of 33.9 ppt is 8.5x EPA's 4.0 ppt MCL (effective 2029).
- **PFOS (PFAS)**: Max entry-point PFOS of 8.4 ppt is 2.1x EPA's 4.0 ppt MCL (plus 5.0 ppt PFBS detected in UCMR 5).
- **PFHxS (PFAS)**: Max entry-point PFHxS of 4.7 ppt sits below EPA's 10.0 ppt individual MCL while combining with PFOA/PFOS far past Denmark's 2.0 ppt sum-of-4-PFAS limit.

## Gwinnett County (Metro Atlanta) (Gwinnett County Department of Water Resources, 2026)

PWSID `GA1350004` · ~975,000 people · Surface water (Lake Lanier / Chattahoochee River — Lanier & Shoal Creek filter plants). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/GA1350004/JSON)

Georgia's second-largest water utility (975k metro Atlanta residents). Drawing directly from upstream Lake Lanier delivers 0.0 ppb 90th-percentile lead (2026), non-detect regulated PFAS through Sept 2024, and 0 health-based violations since 2020.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2026-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0 mg/L (0.0 ppb) 90th-percentile tap lead in EPA SDWIS across consecutive 2023 and 2026 compliance periods (down from 1.2 ppb in 2020).
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2024.

## Savannah (City of Savannah Water Supply & Treatment (Main), 2025)

PWSID `GA0510003` · ~168,958 people · Groundwater & surface water (Upper Floridan aquifer wells plus Abercorn Creek I&D plant). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/GA0510003/JSON)

Coastal Georgia's flagship system (169k residents). EPA SDWIS records 0 health-based violations since 2020 and EPA UCMR 5 through Sept 2025 recorded non-detect regulated PFAS, while 90th-percentile tap lead rose from 2.3 ppb (2021) to 3.9 ppb (2024) — passing EPA's 15 ppb rule and sitting below the Dutch 5 ppb cap.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 3.9 ppb, 90th percentile (EPA SDWIS LCR, period ending 2024-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0039 mg/L (3.9 ppb) 90th-percentile tap lead in EPA SDWIS (up from 2.3 ppb in 2021 and 2.0 ppb in 2020); passes EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2025.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2025.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2025.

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if Georgia enforces a stricter or earlier state MCL.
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
