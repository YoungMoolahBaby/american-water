# Wyoming drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and U.S. EPA Region 8 (Direct SDWA Primacy) & Wyoming DEQ guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (WY city must meet) | Health bar | Gap |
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

## Cheyenne · Casper · Laramie · Riverton vs. global best-in-class

| Dimension | Cheyenne now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| Arid Household Water Use | Wyoming statewide home use: 667 L/person/day (176 GPCD — arid high-plains lawn irrigation) | 4.7x Singapore's 141 L/day and 4.4x Israel's 152 L/day | **Singapore 141 L/day; Israel 152 L/day (arid peer benchmarks)** (Singapore & Israel) | High-plains outdoor irrigation and low volumetric price signals drive one of the highest household water consumption rates in the U.S. despite arid snowpack constraints. [source](https://doi.org/10.5066/F7TB15V5) |
| Lead at the Tap (Cheyenne vs. LCRI 2027) | Cheyenne 15.0 ppb 90th pct (9–15 ppb recent EPA SDWIS cycles) | Cheyenne sits right on EPA's 15 ppb AL (over EPA's Nov 2027 10 ppb AL); 5,326 WY lead/GRR lines left | **Netherlands 5 ppb legal limit (nearly zero lead pipes remaining)** (Netherlands) | Wyoming's capital city sits at 3x the Dutch 5 ppb legal limit and already exceeds EPA's upcoming 10 ppb LCRI Action Level. [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/WY5600011/JSON) |
| Localized PFAS Plumes (Riverton) | Cheyenne, Casper, Laramie & Gillette non-detect for PFAS in UCMR 5 | Riverton 37.0 ppt PFHxS (3.7x EPA 10 ppt MCL) & 7.0 ppt PFOS (1.75x EPA 4 ppt MCL) | **Denmark 2 ppt legal limit (sum of 4 PFAS)** (Denmark) | Most Wyoming snowpack/deep-aquifer cities are PFAS-free, but localized AFFF plumes like Riverton exceed federal limits sharply. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Casper | Cheyenne | Gillette | Laramie | Riverton |
|---|---|---|---|---|---|
| Lead | **fails health** | **fails health** | **fails health** | **fails health** | **fails health** |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | — | — | — | — |
| PFOS (PFAS) | — | — | — | — | **FAILS LEGAL** |
| PFHxS (PFAS) | — | — | — | — | **FAILS LEGAL** |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Casper (City of Casper Public Utilities, 2025)

PWSID `WY5601415` · ~59,000 people · North Platte River & alluvial groundwater wellfield. [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/WY5601415/JSON)

Wyoming's second-largest utility (~59k residents). Zero recent EPA Region 8 health violations, 1.0 ppb 90th-percentile tap lead, and non-detect PFAS in UCMR 5 (naturally occurring lithium averaged 38.6 ppb, peak 56.7 ppb across 8 UCMR 5 samples).

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1 ppb, EPA SDWIS LCR 90th percentile (1.0 ppb across last 3 compliance cycles) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Well below EPA's 15 ppb Action Level and Dutch 5 ppb bar, above EPA's 0 ppb health goal.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.

## Cheyenne (Cheyenne Board of Public Utilities (BOPU), 2025)

PWSID `WY5600011` · ~64,165 people · Medicine Bow / Sierra Madre mountain snowpack reservoirs & groundwater wellfields. [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/WY5600011/JSON)

Wyoming's capital and largest water utility (~64k residents), regulated directly by EPA Region 8. Non-detect for PFAS in UCMR 5, but EPA SDWIS 90th-percentile tap lead hit 15.0 ppb (9.0–15.0 ppb across recent cycles) — right on EPA's 15 ppb Action Level, 3x the Dutch 5 ppb bar, and above EPA's Nov 2027 10 ppb LCRI threshold.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 15 ppb (range 9–15), EPA SDWIS LCR 90th percentile (15.0 ppb latest; 9.0–10.0 ppb in prior cycles) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Sits right at EPA's 15 ppb Action Level, exceeds EPA's 0 ppb health goal and Nov 2027 10 ppb LCRI bar, and is 3x the Dutch 5 ppb legal limit.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.

## Gillette (City of Gillette Utilities, 2025)

PWSID `WY5600019` · ~32,222 people · Madison, Fort Union & Lance/Fox Hills deep groundwater aquifers (regional pipeline). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/WY5600019/JSON)

Powder River Basin energy hub (~32k residents) served via a long-distance regional Madison Aquifer pipeline. Zero recent EPA Region 8 health violations, 2.0 ppb 90th-percentile tap lead, and non-detect PFAS in EPA UCMR 5.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2 ppb (range 2–4), EPA SDWIS LCR 90th percentile (2.0 ppb latest; 3.0–4.0 ppb in prior cycles) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Well below EPA's 15 ppb Action Level and Dutch 5 ppb bar, above EPA's 0 ppb health goal.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.

## Laramie (City of Laramie Water System, 2025)

PWSID `WY5600029` · ~32,395 people · Laramie River & Casper Aquifer springs/wells. [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/WY5600029/JSON)

Home to the University of Wyoming (~32k residents). Zero recent EPA Region 8 health violations, low tap lead (1.3 ppb 90th pct; 0 ppb in prior cycles), and non-detect PFAS in EPA UCMR 5.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.3 ppb (range 0–1.3), EPA SDWIS LCR 90th percentile (1.28 ppb latest; 0.0 ppb in prior cycles) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Well below EPA's 15 ppb Action Level and Dutch 5 ppb bar, above EPA's 0 ppb health goal.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.

## Riverton (City of Riverton Water System, 2026)

PWSID `WY5600047` · ~10,330 people · Wind River & Wind River Formation groundwater wells. [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Wyoming's standout PFAS hotspot in EPA UCMR 5 July 2026 testing: Riverton recorded 37.0 ppt PFHxS (3.7x EPA's 10 ppt federal MCL) and 7.0 ppt PFOS (1.75x EPA's 4.0 ppt MCL) — accounting for all 10,330 Wyoming residents on UCMR 5 PFAS-exceeding systems.

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| PFHxS (PFAS) | 37 ppt, EPA UCMR 5 July 2026 entry-point sample (37.0 ppt) | 10 ppt | 10 ppt | **fails legal limit** |
| PFOS (PFAS) | 7 ppt, EPA UCMR 5 July 2026 entry-point sample (7.0 ppt) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| Lead | 3 ppb (range 3–5), EPA SDWIS LCR 90th percentile (3.0 ppb period ending Dec 2026; 4.0 ppb in 2023; 5.0 ppb in 2020) | 15 ppb | 0 ppb | **passes legal, fails health** |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2023-06-01** (LT1ESWTR (Rule 123) · Surface Water Turbidity / Filtration (LT1ESWTR)): 2 EPA SDWIS health-based violations (failure to address sanitary-survey significant deficiency (Treatment Technique), code 45, 41) recorded from 2021-05-01 through 2023-06-01. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/WY5600047/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **PFHxS (PFAS)**: Fails EPA's 10.0 ppt 2029 federal MCL and health goal by 3.7x.
- **PFOS (PFAS)**: Fails EPA's 4.0 ppt 2029 federal MCL and 0 ppt health goal.
- **PFOA (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.
- **Lead**: Meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap; steadily declining from 5.0 ppb in 2020.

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if Wyoming enforces a stricter or earlier state MCL.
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
