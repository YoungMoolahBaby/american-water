# Mississippi drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Mississippi state health/environmental agency guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (MS city must meet) | Health bar | Gap |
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

## Jackson, Gulfport, Southaven, Hattiesburg & Oxford vs. global best-in-class

| Dimension | Jackson now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| Jackson federal receivership & Hattiesburg 10.4 ppb lead breach (2x Dutch cap) | Jackson (JXN Water): EPA Serious Violator under DOJ/EPA receivership (lead dropped to 3.2 ppb Jun 2026 after chronic LCR/turbidity violations) | Hattiesburg: 10.4 ppb lead (2023, breaches both Netherlands' 5 ppb cap and EPA's Nov 2027 10 ppb LCRI Action Level); 26,692 lead/GRR lines statewide | **5.0 ppb legal lead cap & 99.83% statutory compliance across 10 regional utilities** (Netherlands) | Decades of deferred maintenance drove Jackson's 2022 system collapse into federal court receivership (JXN Water), while Hattiesburg hit 10.4 ppb tap lead and 23 MS CWS failed federal health standards. [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/MS0180008/JSON) |
| Severe groundwater PFAS hotspot (Oxford 72.2 ppt PFOS) & 372 L/day home water use | Jackson, Gulfport, Southaven & Hattiesburg: non-detect PFAS; statewide: 98.7k residents across 7 utilities > EPA 4 ppt | Oxford: 72.2 ppt PFOS (18.1x EPA 4 ppt MCL) / 13.6 ppt PFHxS / 4.4 ppt PFOA; statewide home use averages 372 L/day (3.8x Denmark) | **2.0 ppt legal PFAS limit & 97 L/day home water use** (Denmark) | Even though most deep Gulf Coast aquifers test non-detect, Oxford's 72.2 ppt PFOS plume highlights severe localized groundwater vulnerability alongside 372 L/day domestic water use and 988 fragmented utilities. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Gulfport | Hattiesburg | Jackson (JXN Water) | Oxford | Southaven |
|---|---|---|---|---|---|
| Lead | **fails health** | **fails health** | **fails health** | ok | ok |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | — | — | **FAILS LEGAL** | — |
| PFOS (PFAS) | — | — | — | **FAILS LEGAL** | — |
| PFHxS (PFAS) | — | — | — | **FAILS LEGAL** | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | **FAILS LEGAL** | — | — |
| Haloacetic Acids (HAA5) | — | — | **FAILS LEGAL** | — | — |

## Gulfport (City of Gulfport Public Works — Water Division, 2025)

PWSID `MS0240003` · ~75,056 people · Groundwater (deep coastal Miocene aquifers). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/MS0240003/JSON)

Mississippi's second-largest city (75k Gulf Coast residents). Deep confined Miocene aquifers deliver non-detect regulated PFAS through July 2025, 1.5 ppb 90th-percentile lead (2023), and 0 health-based violations since 2020.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.5 ppb, 90th percentile (EPA SDWIS LCR, period ending 2023-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0015 mg/L (1.5 ppb) 90th-percentile tap lead in EPA SDWIS (1.3 ppb in 2020, 3.0 ppb in 2017); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2025.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2025.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2025.

## Hattiesburg (City of Hattiesburg Water & Sewer Department, 2024)

PWSID `MS0180008` · ~43,449 people · Groundwater (Catahoula & Hattiesburg Miocene aquifers). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/MS0180008/JSON)

Pine Belt regional hub serving 43.4k residents. While EPA UCMR 5 through Aug 2024 recorded non-detect regulated PFAS and 0 health-based violations since 2020, 2023 90th-percentile tap lead jumped to 10.4 ppb (up from 2.8 ppb in 2020) — more than 2x the Netherlands' 5 ppb cap and above EPA's Nov 2027 10 ppb LCRI Action Level.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 10.4 ppb, 90th percentile (EPA SDWIS LCR, period ending 2023-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0104 mg/L (10.4 ppb) 90th-percentile tap lead in EPA SDWIS (up from 2.8 ppb in 2020); passes EPA's current 15 ppb Action Level but breaches both the Netherlands' 5.0 ppb cap and EPA's Nov 2027 10.0 ppb LCRI threshold.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2024.

## Jackson (JXN Water) (City of Jackson / JXN Water, Inc. (DOJ/EPA Federal Receivership), 2026)

PWSID `MS0250008` · ~189,673 people · Surface water (Ross Barnett Reservoir / Pearl River — O.B. Curtis & J.H. Fewell plants). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/MS0250008/JSON)

Mississippi's capital city (190k residents) — an EPA Serious Violator placed under federal court receivership (JXN Water) after its 2022 system collapse and repeated 2020-2023 LCR corrosion-control and surface-water turbidity violations. Under federal management, 90th-percentile tap lead declined from 4.5 ppb (Jun 2025) to 3.2 ppb (Jun 2026), and EPA UCMR 5 through Aug 2025 recorded non-detect regulated PFAS.

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 3.2 ppb (range 3.2–4.5), 90th percentile (EPA SDWIS LCR, period ending 2026-06-30; high = Jun 2025) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| Total Trihalomethanes (TTHM) | 92 ppb (range 88–92), EPA SDWIS Stage 2 DBPR MCL violations (88 ppb Oct 2024, 92 ppb Jan 2025, 90 ppb Apr 2025 vs. 80 ppb federal MCL) | 80 ppb | group (down to 0) | **fails legal limit** |
| Haloacetic Acids (HAA5) | 69 ppb (range 61–69), EPA SDWIS Stage 2 DBPR MCL violations (62 ppb Oct 2024, 61 ppb Jan 2025, 69 ppb Apr 2025 vs. 60 ppb federal MCL) | 60 ppb | group (down to 0) | **fails legal limit** |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2025-04-01** (Stage 2 DBPR (Rule 220) · TTHM & HAA5 Disinfection Byproducts): EPA SDWIS health-based Stage 2 DBPR MCL violations at 90 ppb TTHM and 69 ppb HAA5 (following 92/61 ppb in Jan 2025 and 88/62 ppb in Oct 2024) — part of 32 health violations since 2020 (EPA Serious Violator). [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/MS0250008/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0.0032 mg/L (3.2 ppb) 90th-percentile tap lead in Jun 2026 (steadily declining from 4.5 ppb Jun 2025 and 4.1 ppb Dec 2025 under JXN Water corrosion-control stabilization), though system remains an EPA Serious Violator under federal court oversight.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2025.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2025.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2025.
- **Total Trihalomethanes (TTHM)**: Failed EPA's 80 ppb federal TTHM legal limit across multiple compliance quarters into Q2 2025.
- **Haloacetic Acids (HAA5)**: Failed EPA's 60 ppb federal Haloacetic Acids (HAA5) legal limit across three consecutive quarters into Q2 2025.

## Oxford (City of Oxford Utilities, 2025)

PWSID `MS0360011` · ~28,500 people · Groundwater (Meridian-Upper Wilcox aquifer wells). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

North Mississippi university hub (28.5k residents). EPA SDWIS records 0 health-based violations since 2020 and 0.0 ppb lead (2024), yet Sept 2025 EPA UCMR 5 recorded Mississippi's most severe urban PFAS hotspot: 72.2 ppt PFOS (18.1x EPA's 4 ppt MCL), 13.6 ppt PFHxS (above EPA's 10 ppt MCL), and 4.4 ppt PFOA (plus 10.9 ppt PFBS).

**Summary:** 3 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2024-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | 4.4 ppt (range 0–4.4), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 72.2 ppt (range 0–72.2), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 13.6 ppt (range 0–13.6), UCMR 5 max entry-point detection (EPA July 2026 archive) | 10 ppt | 10 ppt | **fails legal limit** |

### City notes
- **Lead**: 0 mg/L (0.0 ppb) 90th-percentile tap lead in EPA SDWIS across consecutive 2021 and 2024 compliance periods.
- **PFOA (PFAS)**: Max entry-point PFOA of 4.4 ppt exceeds EPA's 4.0 ppt MCL (effective 2029).
- **PFOS (PFAS)**: Max entry-point PFOS of 72.2 ppt is 18.1x EPA's 4.0 ppt MCL (plus 10.9 ppt PFBS detected in UCMR 5).
- **PFHxS (PFAS)**: Max entry-point PFHxS of 13.6 ppt exceeds EPA's 10.0 ppt MCL.

## Southaven (City of Southaven Utilities, 2024)

PWSID `MS0170018` · ~56,000 people · Groundwater (Sparta / Memphis Sand aquifer). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/MS0170018/JSON)

DeSoto County's largest municipal utility (56k residents in the North MS / Memphis metro). Deep Sparta/Memphis Sand wells deliver 0.0 ppb 90th-percentile lead (2024), non-detect regulated PFAS through June 2024, and 0 health-based violations since 2020.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2024-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0 mg/L (0.0 ppb) 90th-percentile tap lead in EPA SDWIS (down from 0.6 ppb in 2021 and 0.9 ppb in 2018).
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through June 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through June 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through June 2024.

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if Mississippi enforces a stricter or earlier state MCL.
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
