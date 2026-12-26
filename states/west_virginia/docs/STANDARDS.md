# West Virginia drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and West Virginia Bureau for Public Health (OEHS) guidance values) are based on health alone.

**13 hazards tracked: 2 have no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (WV city must meet) | Health bar | Gap |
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
| Sodium | none (unregulated) | 20 ppm (EPA low-sodium diet advisory) | **no legal limit** |

## Charleston, Huntington, Morgantown, Parkersburg & Wheeling vs. global best-in-class

| Dimension | Charleston now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| PFAS (Forever Chemicals) | Charleston ND; Huntington 2.3 ppt (4.3 ppt peak) | Parkersburg 29.1 ppt avg / 46.5 ppt peak PFOA (11.6x EPA MCL) | **Denmark 2 ppt legal limit (sum of 4 PFAS); Netherlands 4.4 ppt PEQ advisory** (Denmark & Netherlands) | West Virginia has no state PFAS MCL ahead of EPA's 2029 federal deadline; Ohio River corridor systems like Parkersburg and Huntington already exceed both EPA and Danish limits. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |
| Disinfection Byproducts (TTHM) | Charleston 58.0 ppb LRAA (101.2 ppb peak) | Huntington 73.0 ppb LRAA (103.1 ppb peak — 91% of EPA limit) | **Netherlands distributes chlorine-free drinking water (~0 ppb TTHM)** (Netherlands) | Heavy surface-water chlorination across long Appalachian distribution mains pushes TTHM peaks over 100 ppb even in WV's largest utilities. [source](https://www.amwater.com/ccr/huntington.pdf) |
| Lead at the Tap | Charleston ND 90th pct (max 1.0 ppb) | Huntington 1.0 ppb 90th pct, but 1 of 32 homes hit 59.0 ppb | **Netherlands 5 ppb legal limit (nearly 0 lead pipes remaining)** (Netherlands) | EPA's 90th-percentile action level lets individual homes test nearly 4x over 15 ppb while the utility remains legally compliant, and 13,792 lead/GRR lines remain statewide. [source](https://www.amwater.com/ccr/huntington.pdf) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Charleston (Kanawha Valley) | Huntington | Morgantown | Parkersburg | Wheeling |
|---|---|---|---|---|---|
| Lead | **peak > health** | **fails health** | **fails health** | **fails health** | ok |
| Copper | ok | ok | — | — | — |
| PFOA (PFAS) | — | **fails health** | — | **FAILS LEGAL** | — |
| PFOS (PFAS) | — | — | — | — | — |
| PFHxS (PFAS) | — | — | — | — | ok |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | ok | ok | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | **fails health** | — | — | — | — |
| Total Trihalomethanes (TTHM) | legal (group) | legal (group) | — | — | — |
| Haloacetic Acids (HAA5) | legal (group) | legal (group) | — | — | — |
| Sodium | ok | **unreg > health** | — | — | — |

## Charleston (Kanawha Valley) (West Virginia American Water — Kanawha Valley District, 2025)

PWSID `WV3302016` · ~209,283 people · Elk River (surface water). [Water quality report](https://www.amwater.com/ccr/kanawhavalley.pdf)

West Virginia's largest water system (site of the 2014 Elk River MCHM spill; absorbed distressed Armstrong PSD & Montgomery Heights in Sept 2025). Met all federal legal limits in 2025 with non-detect PFAS and lead, but outer distribution sites still saw TTHM peaks hit 100.5–101.2 ppb (single samples above the 80 ppb LRAA limit) and Gross Alpha at 1.3 pCi/L.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 1 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Total Trihalomethanes (TTHM) | 58 ppb (range 7–101.2), highest LRAA across 8 sites (Sissonville 58.0 ppb; single samples hit 101.2 ppb) | 80 ppb | group (down to 0) | passes legal (group limit) |
| Haloacetic Acids (HAA5) | 32.4 ppb (range 7.8–59.1), highest LRAA across 8 sites (Julian 32.4 ppb; peak 59.1 ppb at Pocatalico) | 60 ppb | group (down to 0) | passes legal (group limit) |
| Gross Alpha Particle Activity | 1.3 pCi/L, treatment plant compliance sample | 15 pCi/L | 0 pCi/L | **passes legal, fails health** |
| Lead | 0 ppb (range 0–1), 90th percentile ND (range ND–1.0 ppb across 50 tap sites; 0 above 15 ppb AL) | 15 ppb | 0 ppb | **peak above health bar** |
| Copper | 148 ppb (range 0–253), 90th percentile (0.148 ppm across 50 sites; range ND–0.253 ppm) | 1,300 ppb | 1,300 ppb | passes both |
| Nitrate (as N) | 0.19 ppm, treatment plant compliance sample | 10 ppm | 10 ppm | passes both |
| Sodium | 10.6 ppm, water leaving treatment facility | unregulated | 20 ppm | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| Arsenic | not detected | 10 ppb | 0 ppb | not detected |
| Manganese | not detected | unregulated | 300 ppb | not detected |
| Combined Radium (226 + 228) | not detected | 5 pCi/L | 0 pCi/L | not detected |

### City notes
- **Total Trihalomethanes (TTHM)**: Passes EPA's 80 ppb LRAA legal limit, though summer single-sample peaks exceeded 100 ppb at Sissonville and Pocatalico.
- **Haloacetic Acids (HAA5)**: Passes EPA's 60 ppb LRAA legal limit; individual peak samples approached 60 ppb.
- **Gross Alpha Particle Activity**: Well below EPA's 15 pCi/L legal limit, above EPA's 0 pCi/L cancer health goal.
- **Lead**: Not detected at the 90th percentile in 2025 tap sampling (max individual sample 1.0 ppb).
- **Copper**: Well below EPA's 1,300 ppb Action Level and health goal.
- **Nitrate (as N)**: Very low — well below the 10 ppm legal and health bar.
- **Sodium**: Below EPA's 20 ppm low-sodium diet advisory.
- **PFOA (PFAS)**: Not detected in UCMR 5 / treatment plant monitoring.
- **PFOS (PFAS)**: Not detected in UCMR 5 / treatment plant monitoring.
- **PFHxS (PFAS)**: Not detected in UCMR 5 monitoring.
- **Arsenic**: Tested for, not detected.
- **Manganese**: Tested for, not detected leaving the treatment plant.
- **Combined Radium (226 + 228)**: Radium-228 not detected in radiological compliance monitoring.

## Huntington (West Virginia American Water — Huntington District, 2025)

PWSID `WV3300608` · ~98,647 people · Ohio River (surface water). [Water quality report](https://www.amwater.com/ccr/huntington.pdf)

West Virginia's second-largest water system, drawing directly from the Ohio River downstream of industrial chemical corridors. Passed 2025 legal limits, but sits at 91% of the TTHM limit (73.0 ppb LRAA; 103.1 ppb peak), detected PFOA up to 4.3 ppt (over the 2029 4.0 ppt EPA MCL), logged one home lead sample at 59.0 ppb, and exceeded EPA's 20 ppm low-sodium advisory.

**Summary:** 0 legal failures, 2 pass legal but fail the health bar, 1 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| PFOA (PFAS) | 2.3 ppt (range 0–4.3), highest running annual average at treatment plant (range <2.0–4.3 ppt) | 4 ppt | 0 ppt | **passes legal, fails health** |
| Total Trihalomethanes (TTHM) | 73 ppb (range 13.6–103.1), highest LRAA across 8 sites (7933 Ohio River Rd 73.0 ppb; peaks hit 103.1 ppb) | 80 ppb | group (down to 0) | passes legal (group limit) |
| Haloacetic Acids (HAA5) | 37.2 ppb (range 11.7–51.8), highest LRAA across 8 sites (7933 Ohio River Rd 37.2 ppb) | 60 ppb | group (down to 0) | passes legal (group limit) |
| Lead | 1 ppb (range 0–59), 90th percentile across 32 tap sites (1 home hit 59.0 ppb, above 15 ppb AL) | 15 ppb | 0 ppb | **passes legal, fails health** |
| Copper | 398 ppb (range 0–602), 90th percentile (0.398 ppm across 32 sites; range ND–0.602 ppm) | 1,300 ppb | 1,300 ppb | passes both |
| Sodium | 23.9 ppm, water leaving treatment facility | unregulated | 20 ppm | **unregulated; above health bar** |
| Nitrate (as N) | 0.53 ppm, treatment plant compliance sample | 10 ppm | 10 ppm | passes both |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| Arsenic | not detected | 10 ppb | 0 ppb | not detected |
| Manganese | not detected | unregulated | 300 ppb | not detected |
| Combined Radium (226 + 228) | not detected | 5 pCi/L | 0 pCi/L | not detected |
| Gross Alpha Particle Activity | not detected | 15 pCi/L | 0 pCi/L | not detected |

### City notes
- **PFOA (PFAS)**: 2025 plant sampling averaged 2.3 ppt (above EPA's 0 ppt health goal and Denmark's 2 ppt legal bar) with a peak of 4.3 ppt exceeding EPA's 4.0 ppt 2029 MCL.
- **Total Trihalomethanes (TTHM)**: Passes EPA's 80 ppb legal limit by just 7 ppb on LRAA, with multiple individual samples reaching 87–103.1 ppb.
- **Haloacetic Acids (HAA5)**: Passes EPA's 60 ppb group legal limit.
- **Lead**: 90th percentile (1.0 ppb) passes EPA's 15 ppb Action Level, but 1 of 32 tested homes reached 59.0 ppb (nearly 4x the federal action level) and exceeds EPA's 0 ppb health goal.
- **Copper**: Well below EPA's 1,300 ppb Action Level and health goal.
- **Sodium**: Unregulated legally, but exceeds EPA's 20 ppm guidance for people on low-sodium diets.
- **Nitrate (as N)**: Well below the 10 ppm legal and health bar.
- **PFOS (PFAS)**: Not detected in 2025 treatment plant monitoring or UCMR 5.
- **PFHxS (PFAS)**: Not detected in UCMR 5 monitoring.
- **Arsenic**: Tested for, not detected.
- **Manganese**: Tested for, not detected leaving the treatment plant.
- **Combined Radium (226 + 228)**: Radium-228 not detected in 2025 compliance monitoring.
- **Gross Alpha Particle Activity**: Not detected in 2025 radiological compliance monitoring.

## Morgantown (Morgantown Utility Board (MUB), 2025)

PWSID `WV3303111` · ~66,851 people · Surface water (Monongahela River & Cobun Creek Reservoir). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/WV3303111/JSON)

North-central West Virginia's largest municipal water utility (67k residents in Monongalia County). EPA SDWIS records 0 health-based violations since 2020 and 0.38 ppb 90th-percentile tap lead (2025, down from 0.58 ppb in 2022), while EPA UCMR 5 recorded non-detect regulated PFAS.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0.38 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.00038 mg/L (0.38 ppb) 90th-percentile tap lead in EPA SDWIS (down from 0.58 ppb in 2022); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Oct 2023.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Oct 2023.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Oct 2023.

## Parkersburg (Parkersburg Utility Board (PUB), 2026)

PWSID `WV3305407` · ~34,251 people · Ohio River alluvial aquifer wellfield (groundwater under industrial C8/PFOA legacy corridor). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Ohio River Valley city near the historic Washington Works C8/PFOA fluoropolymer facility. EPA UCMR 5 July 2026 primary lab data show PFOA averaging 29.1 ppt (peak 46.5 ppt — 11.6x EPA's 4.0 ppt federal legal limit), while EPA SDWIS LCR tap lead sits at 0.44 ppb (down from 1.6 ppb in 2025) alongside 2 Ground Water Rule health-based violations in Oct 2023.

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| PFOA (PFAS) | 29.1 ppt (range 11.7–46.5), EPA UCMR 5 July 2026 entry-point samples (2/2 detections: 11.7 and 46.5 ppt) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| Lead | 0.44 ppb (range 0.44–1.6), EPA SDWIS LCR 90th percentile (0.44 ppb latest cycle; 1.6 ppb in 2025; 0.82 ppb in 2022) | 15 ppb | 0 ppb | **passes legal, fails health** |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2023-10-29** (Ground Water Rule (Rule 140) · Ground Water Rule (Deficiency / 4-Log Treatment)): 2 EPA SDWIS health-based violations (failure to address sanitary-survey significant deficiency (Treatment Technique), code 45) recorded on 2023-10-29. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/WV3305407/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **PFOA (PFAS)**: Fails EPA's 4.0 ppt federal MCL by more than 7x on average and 11.6x on peak; requires full-scale GAC or anion-exchange PFAS remediation ahead of 2029.
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (0/2 samples).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (0/2 samples).
- **Lead**: Well below EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.

## Wheeling (City of Wheeling Water Department, 2025)

PWSID `WV3303516` · ~29,899 people · Surface water (Ohio River — Wheeling WTP). [Water quality report](https://data.epa.gov/efservice/VIOLATION/PWSID/WV3303516/IS_HEALTH_BASED_IND/Y/JSON)

Northern Panhandle Ohio River hub (30k residents) flagged in EPA ECHO as an active health-based violator: EPA SDWIS records three Long Term 2 Enhanced Surface Water Treatment Rule (LT2ESWTR) microbial/Cryptosporidium Treatment Technique violations (Feb 2021 and two in Aug 2025). Tap lead is 0.0 ppb (2025), and UCMR 5 detected 3.3 ppt PFHxS (>Denmark's 2 ppt legal cap).

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | 3.3 ppt, EPA UCMR 5 peak entry-point sample (through Nov 2024) | 10 ppt | 10 ppt | passes both |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2025-08-01** (LT2ESWTR (Rule 123) · Cryptosporidium / Microbial Treatment Technique): Two EPA SDWIS health-based Treatment Technique violations (code 45/0800) recorded for Aug 2025 following an earlier Feb 2021 LT2ESWTR violation. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/WV3303516/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0.0 mg/L (non-detect 90th percentile) in EPA SDWIS (down from 0.97 ppb in 2022 and 4.2 ppb in 2019); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Nov 2024 (3.7 ppt PFBS also detected).
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Nov 2024.
- **PFHxS (PFAS)**: 3.3 ppt PFHxS peak in EPA UCMR 5 — below EPA's 10 ppt MCL, but exceeds Denmark's 2 ppt sum-of-4-PFAS legal cap.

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if West Virginia enforces a stricter or earlier state MCL.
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

**Sodium** (`sodium`)
  - Unregulated under federal drinking-water law; EPA issues a 20 ppm guidance value for people on physician-prescribed low-sodium diets.
  - Legal: no enforceable federal or state drinking water limit.
  - Health (EPA low-sodium diet advisory): 20 ppm. [source](https://www.epa.gov/sdwa/drinking-water-health-advisories-has)
