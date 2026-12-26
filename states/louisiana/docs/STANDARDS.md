# Louisiana drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Louisiana Department of Health (Office of Public Health) guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (LA city must meet) | Health bar | Gap |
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

## New Orleans, Baton Rouge, East Jefferson, Shreveport & Tangipahoa vs. global best-in-class

| Dimension | New Orleans now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| PFAS (Forever Chemicals) | New Orleans (SWBNO) 4.1 ppt PFOA & 4.2 ppt PFOS (both over EPA 4 ppt MCL) | New Orleans Carrollton WW (334,903 residents): 8.3 ppt combined PFOA+PFOS + 5.4 ppt GenX | **Denmark 2 ppt legal limit (sum of 4 PFAS); Netherlands 4.4 ppt PEQ advisory** (Denmark & Netherlands) | Mississippi River intakes at New Orleans exceed both EPA's 2029 4 ppt PFOA/PFOS limits and Denmark's 2 ppt sum-of-4 bar, while Louisiana has no state PFAS MCL. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |
| Lead at the Tap & Buried Pipes | New Orleans 6.0 ppb 90th pct (5–9 ppb recent cycles; ~85,000 lead lines) | New Orleans (~$1B replacement estimate) and Tangipahoa Parish (4.0 ppb) | **Netherlands 5 ppb legal limit (nearly zero lead pipes remaining)** (Netherlands) | New Orleans passes EPA's 15 ppb Action Level while failing both EPA's 0 ppb health goal and the Dutch 5 ppb legal limit — compounded by 71.7%–75.1% distribution water loss. [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/LA1071009/JSON) |
| Disinfection Byproducts (TTHM) | New Orleans 29.0 ppb TTHM / 23.0 ppb HAA5 LRAA | Shreveport 95.0 ppb TTHM LRAA (three consecutive EPA MCL violations in 2023) | **Netherlands distributes chlorine-free drinking water (~0 ppb TTHM)** (Netherlands) | Warm, organic-rich Gulf surface water combined with high chlorine residuals drives repeated Stage 2 DBP legal violations across Louisiana utilities. [source](https://data.epa.gov/efservice/VIOLATION/PWSID/LA1017031/IS_HEALTH_BASED_IND/Y/JSON) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Baton Rouge | East Jefferson Parish (Metairie / Kenner) | New Orleans (SWBNO) | Shreveport | Tangipahoa Parish |
|---|---|---|---|---|---|
| Lead | **fails health** | **fails health** | **fails health** | **fails health** | **fails health** |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | — | **FAILS LEGAL** | — | — |
| PFOS (PFAS) | — | — | **FAILS LEGAL** | — | — |
| PFHxS (PFAS) | — | — | — | — | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | legal (group) | **FAILS LEGAL** | — |
| Haloacetic Acids (HAA5) | — | — | legal (group) | — | — |

## Baton Rouge (Baton Rouge Water Company, 2025)

PWSID `LA1033005` · ~596,844 people · Southern Hills Aquifer System (101 deep groundwater wells). [Water quality report](https://brwater.com/water-quality/)

Louisiana's largest public water utility. Drawing from deep Southern Hills Aquifer wells gives Baton Rouge zero EPA SDWIS health violations, non-detect PFAS in UCMR 5, and 1.0 ppb 90th-percentile tap lead — though overpumping threatens saltwater encroachment across the Baton Rouge Fault. Full CCR secondary/DBP tables pending direct PDF extraction.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1 ppb (range 1–2), EPA SDWIS LCR 90th percentile (1–2 ppb across recent compliance cycles) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Well below EPA's 15 ppb Action Level and Dutch 5 ppb bar, above EPA's 0 ppb health goal.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling (lithium detected across 72 wellfield samples averaging 14.9 ppb, peak 45.6 ppb).

## East Jefferson Parish (Metairie / Kenner) (East Jefferson Waterworks District No. 1, 2025)

PWSID `LA1051001` · ~275,163 people · Surface water (Mississippi River — East Bank Water Treatment Plant). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/LA1051001/JSON)

Louisiana's third-largest water utility (275k residents across Metairie, Kenner, and Harahan in suburban New Orleans). EPA SDWIS records 0 health-based violations since 2020 and 2.65 ppb 90th-percentile tap lead (2025, 2.0 ppb in 2022), while EPA UCMR 5 recorded non-detect regulated PFAS through Apr 2024.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2.65 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.002651 mg/L (2.65 ppb) 90th-percentile tap lead in EPA SDWIS (2.0 ppb in 2022); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Apr 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Apr 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Apr 2024.

## New Orleans (SWBNO) (Sewerage and Water Board of New Orleans — Carrollton Water Works, 2025)

PWSID `LA1071009` · ~334,903 people · Mississippi River (surface water). [Water quality report](https://www.swbno.org)

Louisiana's flagship river-water utility. EPA UCMR 5 July 2026 testing detected both PFOA (4.1 ppt) and PFOS (4.2 ppt) above EPA's 2029 4.0 ppt MCLs (plus 5.4 ppt HFPO-DA/GenX). EPA SDWIS shows 90th-percentile tap lead at 6.0 ppb (5–9 ppb across recent cycles; ~85,000 estimated lead lines) and a 2025 surface-water turbidity TT violation — alongside 71.7%–75.1% non-revenue water loss.

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| PFOA (PFAS) | 4.1 ppt, EPA UCMR 5 July 2026 entry-point samples (2 detections at 4.1 ppt) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 4.2 ppt, EPA UCMR 5 July 2026 entry-point samples (2 detections at 4.2 ppt) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| Lead | 6 ppb (range 5–9), EPA SDWIS LCR 90th percentile (5–9 ppb across recent cycles; ~85,000 lead service lines) | 15 ppb | 0 ppb | **passes legal, fails health** |
| Total Trihalomethanes (TTHM) | 29 ppb (range 13–54), SWBNO Eastbank CCR highest LRAA (range 13–54 ppb) | 80 ppb | group (down to 0) | passes legal (group limit) |
| Haloacetic Acids (HAA5) | 23 ppb (range 5–37), SWBNO Eastbank CCR highest LRAA (range 5–37 ppb) | 60 ppb | group (down to 0) | passes legal (group limit) |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2025-01-01** (IESWTR (Rule 122) · Surface Water Turbidity / Filtration): EPA SDWIS health-based monthly combined filter effluent turbidity Treatment Technique violation (code 44) recorded on 2025-01-01. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/LA1071009/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **PFOA (PFAS)**: Exceeds EPA's 4.0 ppt 2029 federal MCL and 0 ppt health goal.
- **PFOS (PFAS)**: Exceeds EPA's 4.0 ppt 2029 federal MCL and 0 ppt health goal.
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (HFPO-DA/GenX detected at 5.4 ppt).
- **Lead**: Passes EPA's 15 ppb Action Level, but exceeds both EPA's 0 ppb health goal and the Dutch 5 ppb legal limit.
- **Total Trihalomethanes (TTHM)**: Passes EPA's 80 ppb group legal limit.
- **Haloacetic Acids (HAA5)**: Passes EPA's 60 ppb group legal limit.

## Shreveport (City of Shreveport Water System, 2026)

PWSID `LA1017031` · ~192,378 people · Cross Lake (surface water, supplemented by Twelve Mile Bayou). [Water quality report](https://data.epa.gov/efservice/VIOLATION/PWSID/LA1017031/IS_HEALTH_BASED_IND/Y/JSON)

Northwest Louisiana's largest system. EPA SDWIS logged 21 health-based violations since 2020, escalating from 85–95 ppb TTHM violations in 2023 to four consecutive quarters of extreme Stage 2 DBPR TTHM MCL exceedances in 2025–2026 (140–157 ppb LRAA, nearly 2x EPA's 80 ppb legal limit), alongside recurring SWTR/IESWTR turbidity and filtration treatment-technique violations through Jan 2026.

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Total Trihalomethanes (TTHM) | 157 ppb (range 85–157), EPA SDWIS Stage 2 DBPR MCL violations (LRAA 144 ppb Apr 2025, 143 ppb Jul 2025, 157 ppb Oct 2025, 140 ppb Jan 2026; 85–95 ppb in 2023) | 80 ppb | group (down to 0) | **fails legal limit** |
| Lead | 1 ppb (range 0–1), EPA SDWIS LCR 90th percentile (0–1.0 ppb across recent compliance cycles) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2026-01-01** (Stage 2 DBPR (Rule 220) · Total Trihalomethanes (TTHM)): EPA SDWIS health-based Stage 2 DBPR TTHM MCL violation at 140 ppb LRAA (vs. 80 ppb EPA MCL), following 157 ppb (Oct 2025), 143 ppb (Jul 2025), and 144 ppb (Apr 2025). [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/LA1017031/IS_HEALTH_BASED_IND/Y/JSON)
- **2026-01-01** (IESWTR (Rule 122) · Surface Water Turbidity / Filtration): EPA SDWIS health-based IESWTR monthly combined filter effluent turbidity Treatment Technique violation (code 44) recorded in Jan 2026 (part of 21 health violations since 2020). [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/LA1017031/IS_HEALTH_BASED_IND/Y/JSON)
- **2025-03-01** (SWTR (Rule 121) · Surface Water Filtration / Disinfection): Five consecutive EPA SDWIS health-based SWTR Treatment Technique violations (code 41) from Oct 2024 through Mar 2025. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/LA1017031/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Total Trihalomethanes (TTHM)**: Failed EPA's 80 ppb federal legal MCL across eight compliance quarters through Jan 2026, peaking at 157 ppb (nearly 2x the federal limit).
- **Lead**: Well below EPA's 15 ppb Action Level, above EPA's 0 ppb health goal.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.

## Tangipahoa Parish (Tangipahoa Parish Water District, 2026)

PWSID `LA1105008` · ~75,873 people · Southern Hills Aquifer (parish groundwater wells). [Water quality report](https://data.epa.gov/efservice/VIOLATION/PWSID/LA1105008/IS_HEALTH_BASED_IND/Y/JSON)

Louisiana's largest community water system flagged with active 3-year health-based SDWA violations in EPA ECHO (5 health-based violations logged 2024–2026 under EPA Groundwater Rule 140 and Rule 351). Illustrates compliance breakdown across rapidly growing parish groundwater districts.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 4 ppb (range 1–4), EPA SDWIS LCR 90th percentile (1.0–4.0 ppb across recent compliance cycles) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2026-05-24** (Ground Water Rule (Rule 140) · Ground Water Rule (Deficiency / 4-Log Treatment)): 4 EPA SDWIS health-based violations (failure to address sanitary-survey significant deficiency (Treatment Technique), code 45) recorded on 2026-05-24. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/LA1105008/IS_HEALTH_BASED_IND/Y/JSON)
- **2024-10-17** (Lead and Copper Rule Revisions (Rule 351) · Lead Service Line Inventory (LCRR)): EPA SDWIS health-based initial Lead Service Line Inventory (LSLI) compliance violation (code 2E) recorded on 2024-10-17. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/LA1105008/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: Passes EPA's 15 ppb Action Level and Dutch 5 ppb bar, above EPA's 0 ppb health goal.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling (lithium averaged 16.1 ppb, peak 28.5 ppb across 22 samples).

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if Louisiana enforces a stricter or earlier state MCL.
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
