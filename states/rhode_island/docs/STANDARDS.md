# Rhode Island drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Rhode Island Department of Health (RIDOH) guidance values) are based on health alone.

**13 hazards tracked: 1 has no legal limit at all, 7 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (RI city must meet) | Health bar | Gap |
|---|---|---|---|
| Lead | 15 ppb (EPA Action Level, 90th pct) | 0 ppb (EPA health goal (MCLG)) | **legal allows 15 ppb**, health goal is 0 |
| Copper | 1,300 ppb (EPA Action Level, 90th pct) | 1,300 ppb (EPA health goal (MCLG)) | same bar |
| PFOA (PFAS) | 4 ppt (EPA MCL (2029); RI PFAS6 20 ppt sum active now) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFOS (PFAS) | 4 ppt (EPA MCL (2029); RI PFAS6 20 ppt sum active now) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFHxS (PFAS) | 10 ppt (EPA MCL, effective 2029) | 10 ppt (EPA health goal (MCLG)) | same bar |
| Arsenic | 10 ppb (EPA MCL) | 0 ppb (EPA health goal (MCLG)) | **legal allows 10 ppb**, health goal is 0 |
| Nitrate (as N) | 10 ppm (EPA MCL) | 10 ppm (EPA health goal (MCLG)) | same bar |
| Manganese | none (unregulated) | 300 ppb (EPA lifetime health advisory) | **no legal limit** |
| Combined Radium (226 + 228) | 5 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 5 pCi/L**, health goal is 0 |
| Gross Alpha Particle Activity | 15 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 15 pCi/L**, health goal is 0 |
| Total Trihalomethanes (TTHM) | 80 ppb (EPA MCL (LRAA)) | No single group MCLG; individual THM compounds carry EPA MCLGs down to 0 ppb. | group limit (individual goals down to 0) |
| Haloacetic Acids (HAA5) | 60 ppb (EPA MCL (LRAA)) | No single group MCLG; dichloroacetic acid carries an EPA MCLG of 0 ppb. | group limit (individual goals down to 0) |
| Sum of 6 PFAS (RI State MCL) | 20 ppt (RIDOH MCL (sum of 6 PFAS)) | 0 ppt (EPA health goal (PFOA/PFOS MCLG)) | **legal allows 20 ppt**, health goal is 0 |

## Providence · Kent County · Pawtucket · Newport vs. global best-in-class

| Dimension | Providence now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| Buried Lead Pipe Density (#2 Worst in U.S.) | Providence Water cut 2025 90th-pct lead to 2.0 ppb (was 10–22 ppb in prior SDWIS cycles) | 38,998 projected RI lead/GRR lines (35.0 per 1,000 residents — #2 in Lower 48); Kent County 7.6 ppb | **Netherlands 5 ppb legal limit (nearly zero lead pipes remaining)** (Netherlands) | Rhode Island carries one of the densest legacy lead-pipe burdens in America; Providence Water targets 100% replacement by 2033, yet Kent County (7.6 ppb) still exceeds the Dutch 5 ppb legal bar. [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx) |
| PFAS (Forever Chemicals) | Providence Water non-detect for PFAS (Scituate Reservoir) | Kent County 6.3 ppt PFOA (7.5 peak); Woonsocket 5.8 ppt PFOA; 26.0% of tested RI residents > EPA 4 ppt | **Denmark 2 ppt legal limit (sum of 4 PFAS); Netherlands 4.4 ppt PEQ advisory** (Denmark & Netherlands) | Rhode Island's 20 ppt PFAS6 sum MCL is 5x looser than EPA's 2029 4 ppt PFOA/PFOS limits — leaving 11 of 29 tested RI utilities (267,093 residents) needing treatment upgrades. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Kent County (Warwick / Coventry) | Newport | Pawtucket | Providence (Providence Water) | Woonsocket |
|---|---|---|---|---|---|
| Lead | **fails health** | **fails health** | **fails health** | **fails health** | **fails health** |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | **FAILS LEGAL** | — | — | — | **FAILS LEGAL** |
| PFOS (PFAS) | — | — | — | — | — |
| PFHxS (PFAS) | — | — | — | — | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |
| Sum of 6 PFAS (RI State MCL) | — | — | — | — | — |

## Kent County (Warwick / Coventry) (Kent County Water Authority, 2026)

PWSID `RI1559511` · ~94,107 people · Mishnock & groundwater wellfields plus Providence Water (Scituate Reservoir) wholesale. [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Rhode Island's third-largest water system (~94k residents across West Warwick, Coventry, East Greenwich, and parts of Warwick). EPA UCMR 5 July 2026 lab data show PFOA averaging 6.3 ppt (5.3–7.5 ppt — failing EPA's 2029 4.0 ppt MCL) while EPA SDWIS 90th-percentile tap lead climbed to 7.6 ppb (exceeding the Dutch 5 ppb bar).

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| PFOA (PFAS) | 6.3 ppt (range 5.3–7.5), EPA UCMR 5 July 2026 entry-point samples (5 detections: 5.3–7.5 ppt) | 4 ppt | 0 ppt | **fails legal limit** |
| Lead | 7.6 ppb (range 1.9–7.6), EPA SDWIS LCR 90th percentile (7.6 ppb latest; 1.9–3.3 ppb in prior cycles) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **PFOA (PFAS)**: Passes RI's 20 ppt PFAS6 sum rule, but exceeds EPA's 4.0 ppt 2029 federal MCL and Denmark's 2 ppt bar.
- **Lead**: Passes EPA's 15 ppb Action Level, but exceeds EPA's 0 ppb health goal and the Dutch 5 ppb legal limit.
- **PFOS (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.
- **PFHxS (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.

## Newport (City of Newport Water Division, 2025)

PWSID `RI1592010` · ~42,155 people · Aquidneck Island & Sakonnet surface reservoirs. [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/RI1592010/JSON)

Coastal Aquidneck Island utility (~42k residents). Non-detect for PFAS in EPA UCMR 5 and zero recent SDWIS health violations, with EPA SDWIS 90th-percentile tap lead at 4.8 ppb (4.4–8.3 ppb across recent cycles — hovering right at the Dutch 5 ppb legal bar).

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 4.8 ppb (range 4.4–8.3), EPA SDWIS LCR 90th percentile (4.8 ppb latest; 8.3 ppb in prior cycle) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA's 15 ppb Action Level, sits just under the Dutch 5 ppb bar, and exceeds EPA's 0 ppb health goal.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.

## Pawtucket (Pawtucket Water Supply Board, 2025)

PWSID `RI1592021` · ~98,130 people · Diamond Hill & Arnold Mills surface reservoirs. [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/RI1592021/JSON)

Rhode Island's second-largest water system (~98k residents). Zero recent EPA health-based violations, 2.0 ppb 90th-percentile tap lead (0–2.0 ppb across recent SDWIS cycles), and non-detect PFAS in EPA UCMR 5.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2 ppb (range 0–2), EPA SDWIS LCR 90th percentile (2.0 ppb latest; 0.0–2.0 ppb across last 3 cycles) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA's 15 ppb Action Level and Dutch 5 ppb bar, above EPA's 0 ppb health goal.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.

## Providence (Providence Water) (Providence Water Supply Board, 2025)

PWSID `RI1592024` · ~333,142 people · Scituate Reservoir protected watershed (surface water). [Water quality report](https://www.provwater.com/water-quality/lead)

Rhode Island's anchor utility (~333k retail residents plus wholesale suburbs, >50% of the state). Protected Scituate Reservoir water is non-detect for PFAS in EPA UCMR 5, and optimized corrosion control plus free lead-line replacements cut Providence Water's 2025 90th-percentile tap lead to 2.0 ppb (down from 10–22 ppb in earlier EPA SDWIS cycles), while full lead-line removal runs through 2033.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2 ppb (range 2–22), 2025 Providence Water 90th percentile (2.0 ppb in both S1 & S2 2025; earlier EPA SDWIS cycles hit 10–22 ppb) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Corrosion control and accelerated free replacements brought 2025 tap lead well below EPA's 15 ppb AL and Dutch 5 ppb bar, though buried lead lines remain scheduled for removal through 2033.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling — Scituate Reservoir watershed remains PFAS-free.
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.

## Woonsocket (Woonsocket Water Division, 2026)

PWSID `RI1559518` · ~45,828 people · Crookfall Brook & Reservoir No. 3 (surface water). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Northern Rhode Island industrial mill city (~46k residents). EPA UCMR 5 July 2026 testing detected PFOA at 5.8 ppt (failing EPA's 2029 4.0 ppt federal MCL), while EPA SDWIS 90th-percentile tap lead improved from 7.9 ppb down to 2.0 ppb.

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| PFOA (PFAS) | 5.8 ppt, EPA UCMR 5 July 2026 entry-point sample (5.8 ppt) | 4 ppt | 0 ppt | **fails legal limit** |
| Lead | 2 ppb (range 2–7.9), EPA SDWIS LCR 90th percentile (2.0 ppb latest; 6.6–7.9 ppb in prior cycles) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **PFOA (PFAS)**: Exceeds EPA's 4.0 ppt 2029 federal MCL and 0 ppt health goal.
- **Lead**: Passes EPA's 15 ppb Action Level and Dutch 5 ppb bar in latest cycle, above EPA's 0 ppb health goal.
- **PFOS (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.
- **PFHxS (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.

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
  - Rhode Island's PFAS Act established a 20 ppt state MCL for the sum of 6 PFAS (PFAS6), while EPA's 2024 federal legal limit drops PFOA to 4 ppt by 2029 against a 0 ppt health goal — hitting 11 of 29 tested RI utilities (26.0% of tested residents).
  - Legal (EPA MCL (2029); RI PFAS6 20 ppt sum active now): 4 ppt. [source](https://health.ri.gov/water/about/pfas/)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFOS (PFAS)** (`pfos`)
  - Covered under Rhode Island's 20 ppt PFAS6 sum MCL now, dropping to EPA's 4 ppt individual MCL by 2029 against a 0 ppt health goal.
  - Legal (EPA MCL (2029); RI PFAS6 20 ppt sum active now): 4 ppt. [source](https://health.ri.gov/water/about/pfas/)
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

**Sum of 6 PFAS (RI State MCL)** (`pfas6_ri`)
  - Rhode Island enacted a binding 20 ppt sum-of-6 PFAS state MCL (RIGL 46-32-2, enforced July 2024), 5x looser than EPA's 2029 4 ppt individual PFOA/PFOS limits.
  - Legal (RIDOH MCL (sum of 6 PFAS)): 20 ppt. [source](https://health.ri.gov/water/about/pfas/)
  - Health (EPA health goal (PFOA/PFOS MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
