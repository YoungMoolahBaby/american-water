# Tennessee drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Tennessee state health/environmental agency guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (TN city must meet) | Health bar | Gap |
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

## Nashville, Memphis, Knoxville, Chattanooga & Jackson vs. global best-in-class

| Dimension | Nashville now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| 1.02M Tennesseans (13.2%) across 37 utilities over federal PFAS limits, led by Jackson (20.0 ppt PFOS / 16.3 ppt PFHxS) | Nashville, Memphis, Knoxville & Chattanooga: non-detect regulated PFAS (KUB 3.7 ppt & Chattanooga 9.5 ppt PFBS); statewide: 1,016,845 residents across 37 utilities > EPA 4 ppt | Jackson, TN (91k): 20.0 ppt PFOS (5x EPA MCL) & 16.3 ppt PFHxS; Fort Campbell (33.6 ppt PFHxS / 27.3 ppt PFOS); Savannah Valley UD (35.0 ppt PFOA / 18.0 ppt PFOS) | **2.0 ppt legal PFAS limit & 97 L/day home water use** (Denmark) | Industrial, military AFFF, and river-corridor PFAS plumes push 37 Tennessee utilities above federal MCLs across Middle, West, and East Tennessee, while household use averages 307 L/day (3.2x Denmark). [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |
| 81,796 lead/GRR pipes (11.2 per 1,000), Memphis near 5 ppb cap & $15.4B 20-year backlog | Nashville: 0.8 ppb lead (2025); Knoxville: 0.6 ppb; Chattanooga: 1.0 ppb; Jackson: 0.5 ppb | Memphis (MLGW, 660k): 4.73 ppb lead (2025, down from 5.7 ppb in 2022 and 8.75 ppb in 2019); statewide: 81,796 lead/GRR lines & 12 EPA Serious Violators | **5.0 ppb legal lead cap, near-zero buried lead pipes & 99.83% compliance across 10 regional utilities** (Netherlands) | While Tennessee's major river utilities hold low tap lead, 81,796 legacy lead/GRR service lines (29,357 lead + 52,439 GRR) and 454 separate community systems leave a $15.4B 20-year capital need. [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Chattanooga (Tennessee American Water) | Jackson, TN | Knoxville | Memphis | Nashville |
|---|---|---|---|---|---|
| Lead | **fails health** | **fails health** | **fails health** | **fails health** | **fails health** |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | — | — | — | — |
| PFOS (PFAS) | — | **FAILS LEGAL** | — | — | — |
| PFHxS (PFAS) | — | **FAILS LEGAL** | — | — | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Chattanooga (Tennessee American Water) (Tennessee American Water, 2025)

PWSID `TN0000107` · ~207,046 people · Surface water (Tennessee River — Citico WTP). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/TN0000107/JSON)

Serves 207k Chattanooga-area residents as Tennessee's largest investor-owned utility (rate-regulated by TPUC). EPA SDWIS records 0 health-based violations since 2020 and 1.0 ppb 90th-percentile tap lead (2025, down from 2.0 ppb in 2022); EPA UCMR 5 detected 9.5 ppt PFBS with non-detect PFOA, PFOS, and PFHxS.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.001 mg/L (1.0 ppb) 90th-percentile tap lead in EPA SDWIS (down from 2.0 ppb in 2022); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Dec 2024 (9.5 ppt PFBS detected along the Tennessee River corridor).
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Dec 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through Dec 2024.

## Jackson, TN (Jackson Energy Authority (Jackson Water System), 2025)

PWSID `TN0000299` · ~91,111 people · Groundwater (Fort Pillow & Memphis Sand wellfields). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

West Tennessee regional hub (91k residents) and one of Tennessee's largest UCMR 5 PFAS exceedances: entry-point groundwater samples hit 20.0 ppt PFOS (5x EPA's 4 ppt MCL) and 16.3 ppt PFHxS (above EPA's 10 ppt MCL) through Nov 2024. Tap lead is low (0.5 ppb in 2025) with 0 SDWIS health violations since 2020.

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0.5 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | 20 ppt, EPA UCMR 5 peak entry-point sample (through Nov 2024) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 16.3 ppt, EPA UCMR 5 peak entry-point sample (through Nov 2024) | 10 ppt | 10 ppt | **fails legal limit** |

### City notes
- **Lead**: 0.0005 mg/L (0.5 ppb) 90th-percentile tap lead in EPA SDWIS; meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Nov 2024 (3.7 ppt PFBS also detected).
- **PFOS (PFAS)**: 20.0 ppt PFOS peak in EPA UCMR 5 (5x EPA's 4 ppt MCL effective 2029 and 10x Denmark's 2 ppt sum-of-4-PFAS legal cap).
- **PFHxS (PFAS)**: 16.3 ppt PFHxS peak in EPA UCMR 5 — exceeds EPA's 10 ppt PFHxS MCL and MCLG.

## Knoxville (Knoxville Utilities Board (KUB), 2025)

PWSID `TN0000366` · ~254,671 people · Surface water (Tennessee River — Mark B. Whitaker WTP). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/TN0000366/JSON)

East Tennessee's largest municipal water utility (255k residents). EPA SDWIS records 0 health-based violations since 2020 and 0.6 ppb 90th-percentile tap lead (2025); EPA UCMR 5 detected trace PFBS (3.7 ppt, well below EPA's 2,000 ppt health advisory) with non-detect PFOA, PFOS, and PFHxS.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0.6 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0006 mg/L (0.6 ppb) 90th-percentile tap lead in EPA SDWIS (down from 1.0 ppb in 2022); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Oct 2024 (trace 3.7 ppt PFBS detected).
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Oct 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through Oct 2024.

## Memphis (Memphis Light, Gas and Water (MLGW), 2025)

PWSID `TN0000450` · ~659,500 people · Groundwater (Memphis Sand Aquifer — 175+ deep artesian wells). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/TN0000450/JSON)

Serves 660k residents across Shelby County from the deep Memphis Sand Aquifer. EPA SDWIS records 0 health-based violations since 2020 and UCMR 5 PFAS was non-detect, while 90th-percentile tap lead dropped from 8.75 ppb (2019) and 5.7 ppb (2022) to 4.73 ppb (2025) — just below the Netherlands' 5 ppb cap.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 4.73 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.00473 mg/L (4.73 ppb) 90th-percentile tap lead in EPA SDWIS (improved from 5.7 ppb in 2022 and 8.75 ppb in 2019); meets EPA's 15 ppb Action Level and sits just under Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Oct 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Oct 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Oct 2024.

## Nashville (Metro Water Services (Nashville & Davidson County), 2025)

PWSID `TN0000494` · ~789,969 people · Surface water (Cumberland River — Omohundro & K.R. Harrington WTPs). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/TN0000494/JSON)

Tennessee's largest public water utility (790k residents across Davidson County and wholesale customers). EPA SDWIS records 0 health-based violations since 2020 and 0.8 ppb 90th-percentile tap lead (2025, down from 1.0 ppb in 2022 and 1.6 ppb in 2019), while EPA UCMR 5 recorded non-detect regulated PFAS.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0.8 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0008 mg/L (0.8 ppb) 90th-percentile tap lead in EPA SDWIS (down from 1.0 ppb in 2022 and 1.6 ppb in 2019); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Nov 2023.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Nov 2023.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Nov 2023.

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if Tennessee enforces a stricter or earlier state MCL.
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
