# Maine drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Maine state health/environmental agency guidance values) are based on health alone.

**13 hazards tracked: 1 has no legal limit at all, 7 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (ME city must meet) | Health bar | Gap |
|---|---|---|---|
| Lead | 15 ppb (EPA Action Level, 90th pct) | 0 ppb (EPA health goal (MCLG)) | **legal allows 15 ppb**, health goal is 0 |
| Copper | 1,300 ppb (EPA Action Level, 90th pct) | 1,300 ppb (EPA health goal (MCLG)) | same bar |
| PFOA (PFAS) | 4 ppt (EPA & Maine Ch. 231 MCL (4 ppt; interim 20 ppt Maine-6 now)) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFOS (PFAS) | 4 ppt (EPA & Maine Ch. 231 MCL (4 ppt; interim 20 ppt Maine-6 now)) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFHxS (PFAS) | 10 ppt (EPA MCL, effective 2029) | 10 ppt (EPA health goal (MCLG)) | same bar |
| Arsenic | 10 ppb (EPA MCL) | 0 ppb (EPA health goal (MCLG)) | **legal allows 10 ppb**, health goal is 0 |
| Nitrate (as N) | 10 ppm (EPA MCL) | 10 ppm (EPA health goal (MCLG)) | same bar |
| Manganese | none (unregulated) | 300 ppb (EPA lifetime health advisory) | **no legal limit** |
| Combined Radium (226 + 228) | 5 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 5 pCi/L**, health goal is 0 |
| Gross Alpha Particle Activity | 15 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 15 pCi/L**, health goal is 0 |
| Total Trihalomethanes (TTHM) | 80 ppb (EPA MCL (LRAA)) | No single group MCLG; individual THM compounds carry EPA MCLGs down to 0 ppb. | group limit (individual goals down to 0) |
| Haloacetic Acids (HAA5) | 60 ppb (EPA MCL (LRAA)) | No single group MCLG; dichloroacetic acid carries an EPA MCLG of 0 ppb. | group limit (individual goals down to 0) |
| Sum of 6 PFAS (ME State MCL) | 20 ppt (Maine CDC Ch. 231 Interim MCL (PFAS6)) | 0 ppt (EPA health goal (PFOA/PFOS MCLG)) | **legal allows 20 ppt**, health goal is 0 |

## Portland, Bangor, Kennebec & Southern Maine vs. global best-in-class

| Dimension | Portland now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| #1 U.S. private-well share (46.7% / 660k Mainers) exposed to bedrock arsenic & biosolids PFAS | Portland (Sebago Lake): 1.5 ppb lead, non-detect PFAS; yet 660,497 rural Mainers (46.7% of state) sit completely outside SDWA oversight | Sanford: 7.1 ppt PFOS / 6.8 ppt PFOA; Kennebec WD (Waterville): 6.4 ppt PFOA; >1,000 rural sludge/biosolids sites under Maine DEP PFAS investigation | **2.0 ppt legal PFAS limit (Denmark) & >99.9% audited public pipe coverage (Netherlands)** (Denmark & Netherlands) | Nearly half of Maine drinks from unregulated private domestic wells vulnerable to naturally occurring granite-bedrock arsenic and legacy PFAS-tainted municipal biosolids spread on farmland. [source](https://doi.org/10.5066/F7TB15V5) |
| Bangor 7.45 ppb tap lead & $4,241/person infrastructure backlog across 360 small utilities | Portland: 1.5 ppb lead (2026); Bangor: 7.45 ppb lead (2025, failing Netherlands' 5 ppb cap); Sanford: 4.0 ppb | Bangor rose from 3.66 ppb (2022) to 7.45 ppb (2025); Maine faces $6.0B ($4,241/resident) in 20-yr water & sewer needs | **5.0 ppb legal lead cap; 99.83% compliance across 10 regional utilities** (Netherlands) | Even with low statewide home use (201 L/day) and clean Sebago Lake source water, aging local plumbing pushed Bangor to 7.45 ppb lead while 360 small community systems carry a heavy per-capita capital load. [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/ME0090110/JSON) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Bangor | Biddeford & Saco (Maine Water Co.) | Portland, ME | Sanford | Waterville (Kennebec Water District) |
|---|---|---|---|---|---|
| Lead | **fails health** | ok | **fails health** | **fails health** | **fails health** |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | — | — | **FAILS LEGAL** | **FAILS LEGAL** |
| PFOS (PFAS) | — | — | — | **FAILS LEGAL** | — |
| PFHxS (PFAS) | — | — | — | ok | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |
| Sum of 6 PFAS (ME State MCL) | — | — | — | — | — |

## Bangor (Bangor Water District, 2025)

PWSID `ME0090110` · ~27,298 people · Surface water (Floods Pond — protected unfiltered surface watershed). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/ME0090110/JSON)

Eastern Maine's regional hub (27.3k residents). Protected Floods Pond water delivers non-detect regulated PFAS through Aug 2024 with 0 health-based violations since 2020, yet 2025 90th-percentile tap lead climbed to 7.45 ppb (up from 3.66 ppb in 2022) — passing EPA's 15 ppb Action Level but failing the Netherlands' 5.0 ppb legal cap.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 7.45 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.00745 mg/L (7.45 ppb) 90th-percentile tap lead in EPA SDWIS (up from 3.66 ppb in 2022 and 2.21 ppb in 2019); passes EPA's 15 ppb rule but fails the Netherlands' 5.0 ppb legal cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2024.

## Biddeford & Saco (Maine Water Co.) (Maine Water Company — Biddeford & Saco Division (MPUC-regulated IOU), 2024)

PWSID `ME0090170` · ~42,508 people · Surface water (Saco River). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/ME0090170/JSON)

Maine's second-largest water system (42.5k residents in York County, operated by IOU Maine Water Co.). EPA UCMR 5 through Aug 2024 recorded non-detect regulated PFAS, and 2024 tap lead dropped to 0.0 ppb (down from 5.78 ppb in Jun 2021), following an Aug 2021 IESWTR turbidity treatment-technique violation prior to commissioning its new Saco River treatment facility.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2024-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2021-08-01** (IESWTR (Rule 122) · Surface Water Turbidity / Filtration): EPA SDWIS health-based monthly combined filter effluent turbidity Treatment Technique violation (code 44) recorded on 2021-08-01. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/ME0090170/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0 mg/L (0.0 ppb) 90th-percentile tap lead in EPA SDWIS (down from 5.78 ppb in June 2021).
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2024.

## Portland, ME (Portland Water District (Greater Portland), 2026)

PWSID `ME0091300` · ~135,068 people · Surface water (Sebago Lake — EPA filtration-waiver protected watershed with ozone/UV disinfection). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/ME0091300/JSON)

Maine's largest water utility (135k residents across Greater Portland). Protected Sebago Lake source water delivers non-detect regulated PFAS through Sept 2024, 1.5 ppb 90th-percentile lead (2026, down from 3.3 ppb in 2020), and 0 health-based violations since 2020.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.5 ppb, 90th percentile (EPA SDWIS LCR, period ending 2026-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0015 mg/L (1.5 ppb) 90th-percentile tap lead in EPA SDWIS (down from 1.9 ppb in 2023 and 3.3 ppb in 2020); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2024.

## Sanford (Sanford Water District, 2026)

PWSID `ME0091410` · ~14,328 people · Groundwater (sand-and-gravel municipal wellfields). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Southern Maine groundwater district serving 14.3k residents in York County. EPA SDWIS records 0 health-based violations since 2020 and 4.0 ppb lead (2026), while EPA UCMR 5 through Aug 2024 detected multi-compound PFAS breaching both federal 4 ppt limits: 7.1 ppt PFOS, 6.8 ppt PFOA, and 3.3 ppt PFHxS.

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 4 ppb, 90th percentile (EPA SDWIS LCR, period ending 2026-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 6.8 ppt (range 0–6.8), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 7.1 ppt (range 0–7.1), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 3.3 ppt (range 0–3.3), UCMR 5 max entry-point detection (EPA July 2026 archive) | 10 ppt | 10 ppt | passes both |

### City notes
- **Lead**: 0.004 mg/L (4.0 ppb) 90th-percentile tap lead in EPA SDWIS (3.0 ppb in 2023, 4.0 ppb in 2020); sits just under the Netherlands' 5.0 ppb legal cap.
- **PFOA (PFAS)**: Max entry-point PFOA of 6.8 ppt exceeds EPA's and Maine Chapter 231's 4.0 ppt MCL (effective 2029).
- **PFOS (PFAS)**: Max entry-point PFOS of 7.1 ppt exceeds EPA's and Maine Chapter 231's 4.0 ppt MCL (effective 2029).
- **PFHxS (PFAS)**: Max entry-point PFHxS of 3.3 ppt sits below EPA's 10.0 ppt MCL while combining with PFOA and PFOS well past Denmark's 2.0 ppt sum-of-4-PFAS limit.

## Waterville (Kennebec Water District) (Kennebec Water District, 2024)

PWSID `ME0090750` · ~22,060 people · Surface water (China Lake). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Central Maine regional district serving 22.1k residents across Waterville, Winslow, Fairfield, Benton, and Vassalboro. EPA SDWIS records 0 health-based violations since 2020 and 1.87 ppb lead (2024), while EPA UCMR 5 peaked at 6.4 ppt PFOA (exceeding EPA's 4.0 ppt MCL while passing Maine's interim 20 ppt Maine-6 bridge).

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.87 ppb, 90th percentile (EPA SDWIS LCR, period ending 2024-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 6.4 ppt (range 0–6.4), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.00187 mg/L (1.87 ppb) 90th-percentile tap lead in EPA SDWIS (1.79 ppb in 2021); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Max entry-point PFOA of 6.4 ppt exceeds EPA's and Maine Chapter 231's 4.0 ppt MCL (effective 2029).
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2023.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2023.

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
  - Maine CDC enforced an interim 20 ppt sum-of-6 PFAS standard (LD 129) before amending Chapter 231 to adopt EPA's stricter 4 ppt individual PFOA MCL (effective 2029) against a 0 ppt health goal.
  - Legal (EPA & Maine Ch. 231 MCL (4 ppt; interim 20 ppt Maine-6 now)): 4 ppt. Maine enforces a 20 ppt interim sum-of-6 PFAS standard (PFOA+PFOS+PFHxS+PFNA+PFHpA+PFDA) as a bridge to EPA's 4.0 ppt individual PFOA/PFOS MCLs. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFOS (PFAS)** (`pfos`)
  - Maine enforces an interim 20 ppt sum-of-6 PFAS bridge standard alongside Chapter 231 adoption of EPA's 4 ppt individual PFOS MCL (effective 2029) against a 0 ppt health goal.
  - Legal (EPA & Maine Ch. 231 MCL (4 ppt; interim 20 ppt Maine-6 now)): 4 ppt. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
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

**Sum of 6 PFAS (ME State MCL)** (`pfas6_me`)
  - Maine enacted a 20 ppt interim combined PFAS6 standard in 2021 (LD 129) ahead of EPA's 2024 4 ppt PFOA/PFOS rules while investigating >1,000 rural biosolids land-spreading sites.
  - Legal (Maine CDC Ch. 231 Interim MCL (PFAS6)): 20 ppt. [source](https://www.maine.gov/dhhs/mecdc/environmental-health/dwp/pws/pfas.shtml)
  - Health (EPA health goal (PFOA/PFOS MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
