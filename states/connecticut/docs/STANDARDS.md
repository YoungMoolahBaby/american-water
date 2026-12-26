# Connecticut drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Connecticut Department of Public Health (DPH) guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (CT city must meet) | Health bar | Gap |
|---|---|---|---|
| Lead | 15 ppb (EPA Action Level, 90th pct) | 0 ppb (EPA health goal (MCLG)) | **legal allows 15 ppb**, health goal is 0 |
| Copper | 1,300 ppb (EPA Action Level, 90th pct) | 1,300 ppb (EPA health goal (MCLG)) | same bar |
| PFOA (PFAS) | 4 ppt (EPA MCL, effective 2029 (CT DPH Action Level: 16 ppt)) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFOS (PFAS) | 4 ppt (EPA MCL, effective 2029 (CT DPH Action Level: 10 ppt)) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFHxS (PFAS) | 10 ppt (EPA MCL, effective 2029) | 10 ppt (EPA health goal (MCLG)) | same bar |
| Arsenic | 10 ppb (EPA MCL) | 0 ppb (EPA health goal (MCLG)) | **legal allows 10 ppb**, health goal is 0 |
| Nitrate (as N) | 10 ppm (EPA MCL) | 10 ppm (EPA health goal (MCLG)) | same bar |
| Manganese | none (unregulated) | 300 ppb (EPA lifetime health advisory) | **no legal limit** |
| Combined Radium (226 + 228) | 5 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 5 pCi/L**, health goal is 0 |
| Gross Alpha Particle Activity | 15 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 15 pCi/L**, health goal is 0 |
| Total Trihalomethanes (TTHM) | 80 ppb (EPA MCL (LRAA)) | No single group MCLG; individual THM compounds carry EPA MCLGs down to 0 ppb. | group limit (individual goals down to 0) |
| Haloacetic Acids (HAA5) | 60 ppb (EPA MCL (LRAA)) | No single group MCLG; dichloroacetic acid carries an EPA MCLG of 0 ppb. | group limit (individual goals down to 0) |

## Hartford · New Haven · Fairfield County vs. global best-in-class

| Dimension | Hartford now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| PFAS (Forever Chemicals) | Hartford MDC non-detect (protected watershed reservoirs) | Aquarion Bridgeport 7.7 ppt PFOA (10.9 peak) / 6.3 PFOS; New Haven RWA 5.7 PFOA / 5.7 PFOS (10.7 peak) | **Denmark 2 ppt legal limit (sum of 4 PFAS); Netherlands 4.4 ppt PEQ advisory** (Denmark & Netherlands) | 65.7% of Connecticut's UCMR 5 tested population (1.70M residents across 35/63 utilities — #3 in the Lower 48) exceeds EPA's 2029 4 ppt PFOA/PFOS limits, while CT DPH's 10–16 ppt Action Levels are not enforceable MCLs. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |
| Lead at the Tap (Large Metros vs. Legacy Lines) | Hartford MDC, New Haven RWA, Bridgeport & Stamford all at 0 ppb 90th pct | 11,481 projected lead/GRR lines still remain statewide across older CT neighborhoods | **Netherlands 5 ppb legal limit (nearly zero lead pipes remaining)** (Netherlands) | Connecticut's largest utilities achieve 0 ppb 90th-percentile tap lead through corrosion control, yet 11,481 buried lead/GRR lines remain to be excavated by EPA's 2037 deadline. [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/CT0640011/JSON) |
| Small-System Fragmentation & Private Wells | 4 large metro utilities serve 1.28M residents with zero 3-yr health violations | 125 tiny CWS (26.3% of CT utilities) logged 3-yr health/TT violations + 862,553 people on private bedrock wells | **Netherlands consolidated >200 utilities into 10 regional public companies (99.83% compliance, ~100% piped)** (Netherlands) | Connecticut's public water works well in major metros, but tiny isolated community systems fail federal compliance at the highest percentage rate in the U.S., and 23.4% of residents rely on untested bedrock wells. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=CT&p_systyp=CWS&p_act=Y) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Bridgeport / E. Fairfield (Aquarion) | Northern CT (CT Water Co.) | Hartford (MDC) | New Haven (Regional Water Authority) | Stamford (Aquarion) |
|---|---|---|---|---|---|
| Lead | **peak > health** | **peak > health** | ok | ok | ok |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | **FAILS LEGAL** | **FAILS LEGAL** | — | **FAILS LEGAL** | **FAILS LEGAL** |
| PFOS (PFAS) | **FAILS LEGAL** | **FAILS LEGAL** | — | **FAILS LEGAL** | — |
| PFHxS (PFAS) | — | ok | — | — | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Bridgeport / E. Fairfield (Aquarion) (Aquarion Water Company of CT — Eastern Fairfield County, 2026)

PWSID `CT0150011` · ~351,756 people · Surface reservoirs and Fairfield County groundwater wellfields. [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Connecticut's third-largest water system (~352k residents across Bridgeport and Eastern Fairfield County). EPA SDWIS shows 0 ppb 90th-percentile tap lead across the last three cycles, but EPA UCMR 5 July 2026 lab data show PFOA averaging 7.7 ppt (peak 10.9 ppt) and PFOS averaging 6.3 ppt (peak 6.6 ppt) — both failing EPA's 2029 4.0 ppt MCLs.

**Summary:** 2 legal failures, 0 pass legal but fail the health bar, 1 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| PFOA (PFAS) | 7.7 ppt (range 4.2–10.9), EPA UCMR 5 July 2026 entry-point samples (3 detections: 4.2–10.9 ppt) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 6.3 ppt (range 5.9–6.6), EPA UCMR 5 July 2026 entry-point samples (2 detections: 5.9–6.6 ppt) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| Lead | 0 ppb (range 0–1.7), EPA SDWIS LCR 90th percentile (0.0 ppb in last 3 cycles; 1.7 ppb prior) | 15 ppb | 0 ppb | **peak above health bar** |

### City notes
- **PFOA (PFAS)**: Nearly 2x EPA's 4.0 ppt 2029 federal MCL on average (peak 10.9 ppt).
- **PFOS (PFAS)**: Exceeds EPA's 4.0 ppt 2029 federal MCL and 0 ppt health goal.
- **PFHxS (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.
- **Lead**: Meets EPA's 0 ppb health goal and 15 ppb Action Level in recent 90th-percentile testing.

## Northern CT (CT Water Co.) (Connecticut Water Company — Northern Region Western System, 2026)

PWSID `CT0473011` · ~101,313 people · Shenipsit Lake reservoir and northern CT groundwater wells. [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Major investor-owned regional system serving ~101k residents in north-central Connecticut. EPA UCMR 5 July 2026 lab data show PFOA averaging 5.3 ppt (peak 8.0 ppt), PFOS averaging 4.8 ppt (peak 6.0 ppt), and PFHxS at 3.0 ppt — failing EPA's 2029 4.0 ppt federal MCLs for both PFOA and PFOS.

**Summary:** 2 legal failures, 0 pass legal but fail the health bar, 1 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| PFOA (PFAS) | 5.3 ppt (range 4–8), EPA UCMR 5 July 2026 entry-point samples (8 detections: 4.0–8.0 ppt) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 4.8 ppt (range 4–6), EPA UCMR 5 July 2026 entry-point samples (4 detections: 4.0–6.0 ppt) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 3 ppt, EPA UCMR 5 July 2026 entry-point sample (1 detection at 3.0 ppt) | 10 ppt | 10 ppt | passes both |
| Lead | 0 ppb (range 0–1.9), EPA SDWIS LCR 90th percentile (0.0 ppb period ending Dec 2026; 1.9 ppb Jun 2026; 1.6 ppb Dec 2025) | 15 ppb | 0 ppb | **peak above health bar** |

### City notes
- **PFOA (PFAS)**: Exceeds EPA's 4.0 ppt 2029 federal MCL (peak 8.0 ppt).
- **PFOS (PFAS)**: Exceeds EPA's 4.0 ppt 2029 federal MCL (peak 6.0 ppt).
- **PFHxS (PFAS)**: Below EPA's 10 ppt MCL/MCLG.
- **Lead**: Meets EPA's 15 ppb Action Level, Dutch 5 ppb cap, and 0 ppb health goal in the latest compliance round.

## Hartford (MDC) (Metropolitan District Commission (MDC), 2025)

PWSID `CT0640011` · ~390,887 people · Barkhamsted & Nepaug protected forested reservoirs (surface water). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/CT0640011/JSON)

Connecticut's cleanest major metro supply (~391k residents in Greater Hartford). Protected forested watersheds keep MDC non-detect for PFOA, PFOS, and PFHxS in EPA UCMR 5 July 2026 testing, with 0 ppb 90th-percentile tap lead across recent EPA SDWIS cycles and zero 3-year health violations.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, EPA SDWIS LCR 90th percentile (0.0 ppb across last 4 compliance cycles) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Meets EPA's 0 ppb health goal, EPA's 15 ppb Action Level, and the Dutch 5 ppb legal bar at the 90th percentile.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling — protected Barkhamsted/Nepaug reservoirs avoid urban PFAS plumes.
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.

## New Haven (Regional Water Authority) (South Central Connecticut Regional Water Authority (RWA), 2026)

PWSID `CT0930011` · ~418,900 people · Surface reservoirs and groundwater wellfields across South Central CT. [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Connecticut's largest drinking-water utility (~419k residents in Greater New Haven). Achieves 0 ppb 90th-percentile tap lead and zero recent SDWIS health violations, yet EPA UCMR 5 July 2026 lab data show both PFOA (5.7 ppt avg, peak 7.1 ppt) and PFOS (5.7 ppt avg, peak 10.7 ppt) exceeding EPA's 2029 4.0 ppt federal MCLs.

**Summary:** 2 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| PFOA (PFAS) | 5.7 ppt (range 4.3–7.1), EPA UCMR 5 July 2026 entry-point samples (4 detections: 4.3–7.1 ppt) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 5.7 ppt (range 4–10.7), EPA UCMR 5 July 2026 entry-point samples (7 detections: 4.0–10.7 ppt) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| Lead | 0 ppb, EPA SDWIS LCR 90th percentile (0.0 ppb across last 4 compliance cycles) | 15 ppb | 0 ppb | passes both |

### City notes
- **PFOA (PFAS)**: Exceeds EPA's 4.0 ppt 2029 federal MCL and Denmark's 2 ppt legal limit.
- **PFOS (PFAS)**: Exceeds EPA's 4.0 ppt 2029 federal MCL (peak 10.7 ppt also exceeds CT DPH's 10 ppt Action Level).
- **PFHxS (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.
- **Lead**: Meets EPA's 0 ppb health goal and 15 ppb Action Level at the 90th percentile.

## Stamford (Aquarion) (Aquarion Water Company of CT — Stamford System, 2026)

PWSID `CT1350011` · ~119,214 people · Laurel & North Stamford Reservoirs (surface water). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Southwest Connecticut's major coastal metro system (~119k residents). Achieves 0 ppb 90th-percentile tap lead and zero SDWIS health violations, while EPA UCMR 5 July 2026 lab data show PFOA at 4.2 ppt (4.2–4.3 ppt) — narrowly exceeding EPA's 2029 4.0 ppt federal MCL.

**Summary:** 1 legal failure, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| PFOA (PFAS) | 4.2 ppt (range 4.2–4.3), EPA UCMR 5 July 2026 entry-point samples (3 detections: 4.2–4.3 ppt) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| Lead | 0 ppb, EPA SDWIS LCR 90th percentile (0.0 ppb across last 4 compliance cycles) | 15 ppb | 0 ppb | passes both |

### City notes
- **PFOA (PFAS)**: Narrowly exceeds EPA's 4.0 ppt 2029 federal MCL and Denmark's 2 ppt legal limit.
- **PFOS (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.
- **PFHxS (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.
- **Lead**: Meets EPA's 0 ppb health goal and 15 ppb Action Level at the 90th percentile.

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
  - CT DPH issued a non-enforceable 16 ppt health-based Action Level, while EPA's 2024 federal legal limit drops to 4 ppt by 2029 against a 0 ppt health goal — leaving 35 of 63 tested CT utilities (65.7% of tested residents) facing PFAS retrofits.
  - Legal (EPA MCL, effective 2029 (CT DPH Action Level: 16 ppt)): 4 ppt. [source](https://portal.ct.gov/dph)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFOS (PFAS)** (`pfos`)
  - CT DPH issued a 10 ppt Action Level, while EPA's 2024 federal legal limit drops to 4 ppt by 2029 against a 0 ppt health goal.
  - Legal (EPA MCL, effective 2029 (CT DPH Action Level: 10 ppt)): 4 ppt. [source](https://portal.ct.gov/dph)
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
