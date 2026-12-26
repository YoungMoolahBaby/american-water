# Alabama drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Alabama state health/environmental agency guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (AL city must meet) | Health bar | Gap |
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

## Birmingham, Huntsville, Mobile & Montgomery vs. global best-in-class

| Dimension | Birmingham now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| Industrial PFAS along the Tennessee & Coosa Rivers (32.3% of tested Alabamians > EPA 4 ppt) | Birmingham (Central AL Water): non-detect regulated PFAS (7.9 ppt PFBS); statewide: 1.97M Alabamians (32.3% tested across 81 utilities) > EPA 4 ppt | Florence (Tennessee River): 17.0 ppt PFOS / 9.7 ppt PFOA; Huntsville: 9.0 ppt PFOS / 4.7 ppt PFOA (downstream of industrial fluoropolymer & textile corridors) | **2.0 ppt legal limit (sum of 4 PFAS)** (Denmark) | Alabama enforces no state PFAS MCL stricter than EPA's 2029 rule, leaving 81 utilities serving 1.97M residents across the Tennessee and Coosa basins above EPA's 4 ppt limits and Denmark's 2 ppt sum-of-4-PFAS legal cap. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |
| 67,963 projected lead/GRR pipes (13.1 per 1,000) & Mobile's 2024 6.5 ppb lead spike | Birmingham: 1.2 ppb lead (2026); Mobile dropped from 6.5 ppb (2024) to 1.5 ppb (2025) after a Jul 2023 TTHM MCL violation | 67,963 projected lead/GRR service lines statewide (5,138 lead + 62,825 GRR) alongside 281 L/day home use and a $16.2B backlog | **5.0 ppb legal lead cap & 6.5% distribution water loss** (Netherlands) | Legacy galvanized/lead pipes and aging municipal mains (including high audited water loss in Birmingham's newly restructured Central Alabama Water) leave Alabama behind Dutch 5 ppb lead and 6.5% leak standards. [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Birmingham (Central Alabama Water) | Florence (Tennessee River) | Huntsville | Mobile (MAWSS) | Montgomery |
|---|---|---|---|---|---|
| Lead | **fails health** | **fails health** | ok | **fails health** | ok |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | **FAILS LEGAL** | **FAILS LEGAL** | — | — |
| PFOS (PFAS) | — | **FAILS LEGAL** | **FAILS LEGAL** | — | — |
| PFHxS (PFAS) | — | — | — | — | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | **FAILS LEGAL** | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Birmingham (Central Alabama Water) (Central Alabama Water (formerly Birmingham Water Works Board), 2026)

PWSID `AL0000738` · ~653,322 people · Surface water (Cahaba River, Lake Purdy, Mulberry Fork & Inland Lake). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/AL0000738/JSON)

Alabama's largest water utility (653k residents across metro Birmingham; reconstituted from BWWB under Act No. 2025-297). EPA SDWIS records 0 health-based violations since 2020 and 1.2 ppb 90th-percentile lead (2026); EPA UCMR 5 through Sept 2024 recorded non-detect PFOA/PFOS/PFHxS with 7.9 ppt PFBS.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.2 ppb, 90th percentile (EPA SDWIS LCR, period ending 2026-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0012 mg/L (1.2 ppb) 90th-percentile tap lead in EPA SDWIS (down from 1.76 ppb in 2023); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2024 (7.9 ppt PFBS detected).
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2024.

## Florence (Tennessee River) (City of Florence Water & Wastewater Department, 2025)

PWSID `AL0000783` · ~77,766 people · Surface water (Tennessee River / Wilson Lake & Cypress Creek). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Shoals regional utility (78k residents) drawing from the Tennessee River downstream of Decatur's historic fluorochemical corridor. EPA SDWIS records 0 health-based violations since 2020 and 3.4 ppb lead (2025), while EPA UCMR 5 peaked at 17.0 ppt PFOS (4.3x EPA's 4 ppt MCL) and 9.7 ppt PFOA (2.4x EPA's 4 ppt MCL, plus 5.1 ppt PFBS).

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 3.4 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 9.7 ppt (range 0–9.7), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 17 ppt (range 0–17), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0034 mg/L (3.4 ppb) 90th-percentile tap lead in EPA SDWIS (3.3 ppb in 2022, 3.7 ppb in 2019); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap, though above EPA's 0 ppb health goal.
- **PFOA (PFAS)**: Max entry-point PFOA of 9.7 ppt is 2.4x EPA's 4.0 ppt MCL (effective 2029).
- **PFOS (PFAS)**: Max entry-point PFOS of 17.0 ppt is 4.3x EPA's 4.0 ppt MCL (plus 5.1 ppt PFBS detected in UCMR 5).
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2023.

## Huntsville (Huntsville Utilities Water Department, 2026)

PWSID `AL0000882` · ~310,107 people · Surface water & groundwater (Tennessee River intakes plus limestone wells/springs). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Alabama's #2 city system (310k residents). EPA SDWIS records 0 health-based violations since 2020 and 0.0 ppb lead (2026), while EPA UCMR 5 detected 9.0 ppt PFOS (2.3x EPA's 4 ppt MCL) and 4.7 ppt PFOA (above EPA's 4 ppt MCL, plus 6.2 ppt PFBS).

**Summary:** 2 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2026-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | 4.7 ppt (range 0–4.7), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 9 ppt (range 0–9), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0 mg/L (0.0 ppb) 90th-percentile tap lead in EPA SDWIS (down from 1.0 ppb in 2023).
- **PFOA (PFAS)**: Max entry-point PFOA of 4.7 ppt exceeds EPA's 4.0 ppt MCL (effective 2029).
- **PFOS (PFAS)**: Max entry-point PFOS of 9.0 ppt is 2.3x EPA's 4.0 ppt MCL (plus 6.2 ppt PFBS detected in UCMR 5).
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2023.

## Mobile (MAWSS) (Mobile Area Water and Sewer System, 2025)

PWSID `AL0001005` · ~279,000 people · Surface water (Big Creek Lake / J.B. Converse Reservoir). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/AL0001005/JSON)

Gulf Coast municipal system serving 279k residents from Big Creek Lake. EPA UCMR 5 through Aug 2025 recorded non-detect regulated PFAS; EPA SDWIS shows 1.5 ppb lead in 2025 (down from a 6.5 ppb spike in 2024 that exceeded the Dutch 5 ppb cap) and one July 2023 Stage 2 TTHM MCL violation.

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.5 ppb (range 1.5–6.5), 90th percentile (EPA SDWIS LCR, period ending 2025-12-31; high = 2024 peak) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| Total Trihalomethanes (TTHM) | 81 ppb, EPA SDWIS Stage 2 DBPR MCL violation (Jul 2023 LRAA = 81.0 ppb vs. 80 ppb federal MCL) | 80 ppb | group (down to 0) | **fails legal limit** |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2023-07-01** (Stage 2 DBPR (Rule 220) · Total Trihalomethanes (TTHM)): EPA SDWIS health-based Stage 2 DBPR TTHM MCL violation at 81.0 ppb LRAA (code 02/2950 vs. 80 ppb federal MCL) recorded in Jul 2023. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/AL0001005/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0.0015 mg/L (1.5 ppb) 90th-percentile tap lead in 2025 after spiking to 6.5 ppb in 2024 (above the Netherlands' 5 ppb cap) and 3.8 ppb in 2023.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2025.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2025.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2025.
- **Total Trihalomethanes (TTHM)**: Exceeded EPA's 80 ppb federal TTHM legal limit in Q3 2023.

## Montgomery (Montgomery Water Works & Sanitary Sewer Board, 2026)

PWSID `AL0001070` · ~276,000 people · Surface water & groundwater (Tallapoosa & Alabama Rivers plus wellfields). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/AL0001070/JSON)

Alabama's state capital system serving 276k residents. EPA SDWIS records 0 health-based violations since 2020 and 0.0 ppb 90th-percentile lead across 2023 and 2026 (down from 5.31 ppb in 2020), while EPA UCMR 5 through Sept 2023 recorded non-detect regulated PFAS.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2026-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0 mg/L (0.0 ppb) 90th-percentile tap lead in EPA SDWIS across 2023 and 2026 (down from 5.31 ppb in 2020).
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2023.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2023.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2023.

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if Alabama enforces a stricter or earlier state MCL.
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
