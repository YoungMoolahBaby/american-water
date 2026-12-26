# District of Columbia drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and U.S. EPA Region 3 & D.C. Department of Energy and Environment (DOEE) guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (DC city must meet) | Health bar | Gap |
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

## Washington, D.C. (DC Water), Joint Base Anacostia-Bolling & Navy Yard vs. global best-in-class

| Dimension | Washington, D.C. now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| #1 highest per-capita backlog in U.S. ($8,073/person) & 18,978 lead/GRR lines (27.4/1k residents) | DC Water (632k): 2.0 ppb lead (Jun 2026 via orthophosphate control), ND PFAS & 0 SDWIS violations; Washington Navy Yard (16.8k): 85 ppb TTHM MCL exceedance (2025) | $5.6B 20-year capital need ($3.36B drinking-water mains/lead pipes + $2.22B Clean Rivers CSO/sewer) across 694k residents; 18,978 lead/GRR lines remain despite orthophosphate chemistry | **Near-zero buried lead pipes, 5 ppb legal lead cap & 99.83% statutory compliance without chlorine residuals** (Netherlands) | Century-old cast-iron distribution mains, 18,767 remaining lead service lines after D.C.'s 2001–2004 lead crisis, and federal CSO tunnel mandates saddle D.C. residents with $8,073/person in 20-year infrastructure need. [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx) |
| 4-way federal/District split (Army Corps treatment, DC Water pipes, EPA Region 3 primacy, DoD bases) | DC Water (632k) holds 0 health violations since 2020, yet Joint Base Anacostia-Bolling (20.4k) is an EPA Serious Violator (3 SWTR violations) and Navy Yard (16.8k) failed TTHM MCLs twice in 2025 | Consecutive military distribution systems purchasing treated Potomac water from Washington Aqueduct logged 6 SDWIS health violations since 2021 (SWTR filtration/disinfection, RTCR, and 85 ppb TTHM) | **One unified statutory agency (PUB) operating treatment, distribution, and compliance end-to-end (100% WHO compliance)** (Singapore) | Splitting wholesale Potomac treatment (Army Corps), municipal distribution (DC Water), federal enclave plumbing (DoD bases), and SDWA primacy (EPA Region 3) creates water-age and compliance seams inside military distribution loops. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=DC&p_systyp=CWS&p_act=Y&p_reg=03) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Joint Base Anacostia–Bolling | Washington, D.C. (DC Water) | Washington Navy Yard (NSF) |
|---|---|---|---|
| Lead | **fails health** | **fails health** | **fails health** |
| Copper | — | — | — |
| PFOA (PFAS) | — | — | — |
| PFOS (PFAS) | — | — | — |
| PFHxS (PFAS) | — | — | — |
| Arsenic | — | — | — |
| Nitrate (as N) | — | — | — |
| Manganese | — | — | — |
| Combined Radium (226 + 228) | — | — | — |
| Gross Alpha Particle Activity | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | **FAILS LEGAL** |
| Haloacetic Acids (HAA5) | — | — | — |

## Joint Base Anacostia–Bolling (Joint Base Anacostia–Bolling Water System (DoD), 2025)

PWSID `DC0000004` · ~20,411 people · Purchased surface water (Potomac River via Washington Aqueduct / DC Water). [Water quality report](https://data.epa.gov/efservice/VIOLATION/PWSID/DC0000004/IS_HEALTH_BASED_IND/Y/JSON)

Federal military consecutive system serving 20.4k personnel and base residents in Southeast D.C. Tap lead is 0.5 ppb (2024, down from 2.0 ppb in 2021) and UCMR 5 PFAS was non-detect through Dec 2023, yet EPA ECHO flags the base as an EPA Serious Violator after 3 SDWIS health-based SWTR treatment-technique violations (Jan 2021, Oct 2022, and Sept 2025).

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0.5 ppb (range 0.5–2), 90th percentile (EPA SDWIS LCR, period ending 2024-12-31; high = 2021) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2025-09-01** (SWTR (Rule 121) · Surface Water Disinfection / Treatment): EPA SDWIS health-based SWTR Treatment Technique violation (code 41) recorded in Sept 2025 (3rd since 2021; EPA Serious Violator). [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/DC0000004/IS_HEALTH_BASED_IND/Y/JSON)
- **2022-10-01** (SWTR (Rule 121) · Surface Water Disinfection / Treatment): EPA SDWIS health-based SWTR Treatment Technique violation (code 41) recorded in Oct 2022. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/DC0000004/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0.0005 mg/L (0.5 ppb) 90th-percentile tap lead in EPA SDWIS (down from 2.0 ppb in 2021).
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Dec 2023.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Dec 2023.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through Dec 2023.

## Washington, D.C. (DC Water) (District of Columbia Water and Sewer Authority (DC Water), 2026)

PWSID `DC0000002` · ~632,323 people · Purchased surface water (Potomac River treated by U.S. Army Corps Washington Aqueduct at Dalecarlia & McMillan). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/DC0000002/JSON)

Serves 94.5% of D.C.'s retail drinking-water population (632k residents). EPA SDWIS records 0 health violations since 2020 and 2.0 ppb 90th-percentile tap lead (Jun 2026, holding 1.0–2.0 ppb across 2025–2026 via orthophosphate corrosion control), while EPA UCMR 5 through Oct 2024 recorded non-detect regulated PFAS — yet 18,978 buried lead/GRR lines still remain across the District.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2 ppb (range 1–2), 90th percentile (EPA SDWIS LCR, period ending 2026-06-30; low = Jun 2025) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.002 mg/L (2.0 ppb) 90th-percentile tap lead in EPA SDWIS (2.0 ppb Dec 2025, 1.0 ppb Jun 2025); passes EPA's 15 ppb Action Level and Netherlands' 5 ppb cap, though above EPA's 0 ppb health goal while ~18,978 lead/GRR lines await replacement.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Oct 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Oct 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through Oct 2024.

## Washington Navy Yard (NSF) (Naval Station Washington — Washington Navy Yard (DoD), 2025)

PWSID `DC0000003` · ~16,800 people · Purchased surface water (Potomac River via Washington Aqueduct / DC Water). [Water quality report](https://data.epa.gov/efservice/VIOLATION/PWSID/DC0000003/IS_HEALTH_BASED_IND/Y/JSON)

Federal military consecutive system serving 16.8k personnel along the Anacostia River. Tap lead dropped to 0.81 ppb (2023, down from 5.0 ppb in 2020) and UCMR 5 PFAS was non-detect through Oct 2024, but EPA SDWIS logged 3 health violations since 2023 — including consecutive Stage 2 DBPR TTHM MCL exceedances of 85 ppb (Apr 2025) and 82 ppb (Jul 2025) above EPA's 80 ppb legal limit.

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0.81 ppb (range 0.81–5), 90th percentile (EPA SDWIS LCR, period ending 2023-12-31; high = 2020) | 15 ppb | 0 ppb | **passes legal, fails health** |
| Total Trihalomethanes (TTHM) | 85 ppb (range 82–85), Locational Running Annual Average (EPA SDWIS Stage 2 DBPR MCL violations, Apr & Jul 2025) | 80 ppb | group (down to 0) | **fails legal limit** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2025-07-01** (Stage 2 DBPR (Rule 220) · Total Trihalomethanes (TTHM)): EPA SDWIS health-based Stage 2 DBPR MCL exceedance at 82 ppb LRAA (above EPA's 80 ppb legal limit) in Jul 2025. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/DC0000003/IS_HEALTH_BASED_IND/Y/JSON)
- **2025-04-01** (Stage 2 DBPR (Rule 220) · Total Trihalomethanes (TTHM)): EPA SDWIS health-based Stage 2 DBPR MCL exceedance at 85 ppb LRAA (above EPA's 80 ppb legal limit) in Apr 2025. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/DC0000003/IS_HEALTH_BASED_IND/Y/JSON)
- **2023-01-01** (RTCR (Rule 111) · Total Coliform / Assessment): EPA SDWIS health-based Revised Total Coliform Rule Treatment Technique violation (code 2A) recorded in Jan 2023. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/DC0000003/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0.00081 mg/L (0.81 ppb) 90th-percentile tap lead in EPA SDWIS (down from 5.0 ppb in 2020).
- **Total Trihalomethanes (TTHM)**: 0.085 mg/L (85 ppb) in Apr 2025 and 0.082 mg/L (82 ppb) in Jul 2025 — fails EPA's 80 ppb TTHM legal limit.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Oct 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Oct 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through Oct 2024.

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (effective 2029). EPA Region 3 directly enforces federal limits in D.C.
  - Legal (EPA MCL, effective 2029): 4 ppt. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFOS (PFAS)** (`pfos`)
  - EPA's health goal is 0 ppt, while the enforceable federal limit is 4 ppt (effective 2029).
  - Legal (EPA MCL, effective 2029): 4 ppt. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFHxS (PFAS)** (`pfhxs`)
  - EPA finalized a 10 ppt MCL and MCLG in 2024 (reconsideration announced May 2025).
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
  - There is no enforceable federal health limit for manganese; EPA sets only an unenforceable 50 ppb Secondary MCL for taste and staining and a 300 ppb lifetime health advisory.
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
  - Regulated as a four-compound disinfection byproduct group at 80 ppb even though individual compounds carry an EPA health goal of 0 ppb.
  - Legal (EPA MCL (LRAA)): 80 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health: No single group MCLG; individual THM compounds carry EPA MCLGs down to 0 ppb.

**Haloacetic Acids (HAA5)** (`haa5`)
  - Regulated as a five-compound disinfection byproduct group at 60 ppb even though dichloroacetic acid has an EPA health goal of 0 ppb.
  - Legal (EPA MCL (LRAA)): 60 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health: No single group MCLG; dichloroacetic acid carries an EPA MCLG of 0 ppb.
