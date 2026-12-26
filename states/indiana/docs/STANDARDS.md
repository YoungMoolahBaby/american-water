# Indiana drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Indiana Department of Environmental Management (IDEM) guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (IN city must meet) | Health bar | Gap |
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

## Indianapolis · Fort Wayne · NW Indiana · South Bend vs. global best-in-class

| Dimension | Indianapolis now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| Lead Service Line Density (#1 Worst in U.S.) | Indianapolis 3.4 ppb (was 5.2 ppb); NW Indiana 3.0 ppb (was 6.0 ppb); South Bend 4.7 ppb | 262,135 projected Indiana lead/GRR lines (37.6 per 1,000 residents — #1 highest density in Lower 48) | **Netherlands 5 ppb legal limit (nearly zero lead pipes remaining)** (Netherlands) | Indiana has the highest per-capita concentration of buried lead and galvanized-requiring-replacement lines in the contiguous United States (~$2.6B–$3.9B to excavate by EPA's 2037 deadline). [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx) |
| PFAS Plumes (South Bend & 19 Utilities) | Indianapolis, Fort Wayne, NW Indiana & Evansville non-detect in UCMR 5 | South Bend 8.3 ppt PFHxS (25.6 ppt peak — 2.6x EPA MCL) & 7.4 ppt PFOA (10.0 ppt peak); 458k IN residents > MCL | **Denmark 2 ppt legal limit (sum of 4 PFAS)** (Denmark) | Indiana has no state PFAS MCL ahead of EPA's 2029 deadline; industrial groundwater wellfields like South Bend exceed federal PFOA and PFHxS limits sharply. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Evansville | Fort Wayne | Indianapolis (Citizens Water) | Northwest Indiana / Gary (INAW) | South Bend |
|---|---|---|---|---|---|
| Lead | **fails health** | **fails health** | **fails health** | **fails health** | **fails health** |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | — | — | — | **FAILS LEGAL** |
| PFOS (PFAS) | — | — | — | — | — |
| PFHxS (PFAS) | — | — | — | — | **peak > health** |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Evansville (Evansville Water and Sewer Utility, 2025)

PWSID `IN5282002` · ~182,444 people · Ohio River (surface water). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/IN5282002/JSON)

Southwest Indiana's anchor Ohio River utility (~182k residents). Zero recent EPA health violations, low tap lead (1.0 ppb 90th pct; 0 ppb in prior cycles), and non-detect PFAS in EPA UCMR 5.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1 ppb (range 0–1), EPA SDWIS LCR 90th percentile (1.0 ppb latest; 0.0 ppb in prior cycles) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Well below EPA's 15 ppb Action Level and Dutch 5 ppb bar, above EPA's 0 ppb health goal.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.

## Fort Wayne (Fort Wayne City Utilities — Three Rivers Filtration Plant, 2025)

PWSID `IN5202020` · ~269,994 people · St. Joseph River (surface water). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/IN5202020/JSON)

Indiana's second-largest water system (~270k residents). Non-detect for PFAS in EPA UCMR 5, with EPA SDWIS 90th-percentile tap lead reduced from 4.26 ppb down to 2.62 ppb.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2.6 ppb (range 2.6–4.3), EPA SDWIS LCR 90th percentile (2.62 ppb latest; 2.61–4.26 ppb in prior cycles) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2022-01-01** (Lead and Copper Rule (Rule 350) · Lead and Copper Rule): EPA SDWIS health-based Optimal Corrosion Control Treatment (OCCT) study/recommendation violation (code 57) recorded on 2022-01-01. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/IN5202020/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: Passes EPA's 15 ppb Action Level and Dutch 5 ppb bar, above EPA's 0 ppb health goal.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.

## Indianapolis (Citizens Water) (Citizens Water (Citizens Energy Group), 2025)

PWSID `IN5249004` · ~880,345 people · White River, Geist/Morse/Eagle Creek Reservoirs, and groundwater wells. [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/IN5249004/JSON)

Indiana's largest drinking-water utility (~880k residents). Zero recent EPA health violations and non-detect PFAS in UCMR 5; EPA SDWIS 90th-percentile tap lead declined from 5.18 ppb to 3.44 ppb as Citizens Water mobilizes IFA SRF-funded full lead service line replacements.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 3.4 ppb (range 3.4–5.2), EPA SDWIS LCR 90th percentile (3.44 ppb latest; 4.67–5.18 ppb in prior cycles) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA's 15 ppb Action Level and Dutch 5 ppb bar in latest cycle (prior cycle exceeded 5 ppb), above EPA's 0 ppb health goal.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.

## Northwest Indiana / Gary (INAW) (Indiana American Water — Northwest Operations, 2025)

PWSID `IN5245015` · ~210,510 people · Lake Michigan (surface water). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/IN5245015/JSON)

Serves Gary and Northwest Indiana (~211k residents) from Lake Michigan. Non-detect for PFAS in EPA UCMR 5 and zero recent health violations; EPA SDWIS 90th-percentile tap lead fell from 6.0 ppb to 3.0 ppb alongside IFA SRF-backed lead service line replacements.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 3 ppb (range 3–6), EPA SDWIS LCR 90th percentile (3.0 ppb latest; 5.0–6.0 ppb in prior cycles) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA's 15 ppb Action Level and Dutch 5 ppb bar in latest cycle (earlier cycle hit 6.0 ppb), above EPA's 0 ppb health goal.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 July 2026 sampling.

## South Bend (South Bend Water Works, 2026)

PWSID `IN5271014` · ~115,000 people · St. Joseph Aquifer groundwater wellfields. [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Northern Indiana's major groundwater utility (~115k residents). EPA UCMR 5 July 2026 lab data show PFHxS averaging 8.3 ppt (peak 25.6 ppt — 2.56x EPA's 10 ppt MCL) and PFOA averaging 7.4 ppt (peak 10.0 ppt — 2.5x EPA's 4 ppt MCL), while EPA SDWIS 90th-percentile tap lead sits at 4.7 ppb (just under the Dutch 5 ppb bar).

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 1 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| PFHxS (PFAS) | 8.3 ppt (range 3.2–25.6), EPA UCMR 5 July 2026 entry-point samples (5 detections: 3.2–25.6 ppt) | 10 ppt | 10 ppt | **peak above health bar** |
| PFOA (PFAS) | 7.4 ppt (range 4.8–10), EPA UCMR 5 July 2026 entry-point samples (2 detections: 4.8–10.0 ppt) | 4 ppt | 0 ppt | **fails legal limit** |
| Lead | 4.7 ppb (range 2.6–4.7), EPA SDWIS LCR 90th percentile (4.7 ppb latest; 2.6–4.1 ppb in prior cycles) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |

### City notes
- **PFHxS (PFAS)**: Peak sample (25.6 ppt) exceeds EPA's 10.0 ppt 2029 federal MCL and health goal by more than 2.5x.
- **PFOA (PFAS)**: Nearly 2x EPA's 4.0 ppt 2029 federal MCL on average (peak 10.0 ppt).
- **Lead**: Passes EPA's 15 ppb Action Level, sits right under the Dutch 5 ppb bar, and exceeds EPA's 0 ppb health goal.
- **PFOS (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if Indiana enforces a stricter or earlier state MCL.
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
