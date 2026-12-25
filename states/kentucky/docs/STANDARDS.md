# Kentucky drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Kentucky state health/environmental agency guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (KY city must meet) | Health bar | Gap |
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

## Louisville, Lexington, Northern KY, Elizabethtown & Georgetown vs. global best-in-class

| Dimension | Louisville (Louisville Water Co.) now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| 1.34M Kentuckians (27.7%) across 32 utilities over EPA PFAS limits, led by Louisville (7.5 ppt PFOA) & Georgetown (12.0 ppt PFOS / 9.3 ppt PFOA) | Louisville (807k, Ohio River): 7.5 ppt PFOA (1.9x EPA MCL); Northern KY (260k, GAC) & Lexington (669k): non-detect regulated PFAS | Georgetown (45k): 12.0 ppt PFOS / 9.3 ppt PFOA; Hardin Co. WD #2 (76k): 6.2 ppt PFOA / 5.3 ppt PFOS; Harrison Co. (47.9 ppt PFOS) & Big Sandy (25.0 ppt GenX) | **2.0 ppt legal PFAS limit & 97 L/day home water use** (Denmark) | Ohio River and tributary industrial PFAS discharges push 27.7% of Kentucky's tested public-water population (1.34M people across 32 utilities) over 2024 federal MCLs. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |
| 36,093 lead/GRR pipes, Hardin Co. WD #2 at 6.0 ppb lead (>Dutch 5 ppb cap) & $15.3B backlog | Louisville: 1.1 ppb lead (2023); Lexington & Northern KY: 0.0 ppb lead (2024) | Elizabethtown / Hardin Co. WD #2 (76k): 6.0 ppb lead (fails Dutch 5 ppb cap); Georgetown: 5.0 ppb lead; statewide: $15.3B 20-year backlog & chronic rural water loss | **5.0 ppb legal lead cap, 6.5% distribution loss & 99.83% compliance across 10 regional utilities** (Netherlands) | Kentucky's $15.3B 20-year water/sewer backlog ($7.84B drinking water + $7.48B clean water), 36k lead/GRR lines, and high Appalachian rural pipe losses strain small water districts. [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Georgetown, KY | Elizabethtown (Hardin County WD #2) | Lexington (Kentucky American Water) | Louisville (Louisville Water Co.) | Northern Kentucky (Covington / Newport — NKWD) |
|---|---|---|---|---|---|
| Lead | **fails health** | **fails health** | ok | **fails health** | ok |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | **FAILS LEGAL** | **FAILS LEGAL** | — | **FAILS LEGAL** | — |
| PFOS (PFAS) | **FAILS LEGAL** | **FAILS LEGAL** | — | — | — |
| PFHxS (PFAS) | ok | — | — | — | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Georgetown, KY (Georgetown Municipal Water and Sewer Service, 2024)

PWSID `KY1050157` · ~44,608 people · Surface water & spring (Royal Spring / North Elkhorn Creek & Kentucky River). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Fast-growing Bluegrass industrial hub (45k residents north of Lexington) showing both PFAS and lead pressure: EPA UCMR 5 detected 12.0 ppt PFOS (3x EPA's 4 ppt MCL), 9.3 ppt PFOA (2.3x EPA's 4 ppt MCL), and 3.0 ppt PFHxS through Nov 2023, while 90th-percentile tap lead rose to 5.0 ppb in 2024 (at Netherlands' 5 ppb cap, up from 4.0 ppb in 2021 and 2.0 ppb in 2018).

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 5 ppb, 90th percentile (EPA SDWIS LCR, period ending 2024-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 9.3 ppt, EPA UCMR 5 peak entry-point sample (through Nov 2023) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 12 ppt, EPA UCMR 5 peak entry-point sample (through Nov 2023) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 3 ppt, EPA UCMR 5 peak entry-point sample (through Nov 2023) | 10 ppt | 10 ppt | passes both |

### City notes
- **Lead**: 0.005 mg/L (5.0 ppb) 90th-percentile tap lead in EPA SDWIS (rising from 2.0 ppb in 2018 and 4.0 ppb in 2021); meets EPA's 15 ppb Action Level and sits right at Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: 9.3 ppt PFOA peak in EPA UCMR 5 — 2.3x EPA's 4 ppt MCL (effective 2029).
- **PFOS (PFAS)**: 12.0 ppt PFOS peak in EPA UCMR 5 — 3x EPA's 4 ppt MCL (effective 2029); combined PFOA+PFOS+PFHxS reaches 24.3 ppt (12x Denmark's 2 ppt legal cap).
- **PFHxS (PFAS)**: 3.0 ppt PFHxS peak in EPA UCMR 5 (9.4 ppt PFBS also detected).

## Elizabethtown (Hardin County WD #2) (Hardin County Water District #2, 2025)

PWSID `KY0470175` · ~76,326 people · Surface water & spring (Nolin River, White Mills Spring & City Lake). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Central Kentucky regional district (76k residents in the Elizabethtown/Glendale corridor) showing dual lead and PFAS gaps: EPA SDWIS 90th-percentile tap lead rose to 6.0 ppb in 2024 (exceeding Netherlands' 5 ppb cap, up from 2.0 ppb in 2021), while EPA UCMR 5 detected 6.2 ppt PFOA and 5.3 ppt PFOS (both above EPA's 4 ppt MCL) plus 4.7 ppt PFNA through Aug 2025.

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 6 ppb, 90th percentile (EPA SDWIS LCR, period ending 2024-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 6.2 ppt, EPA UCMR 5 peak entry-point sample (through Aug 2025) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 5.3 ppt, EPA UCMR 5 peak entry-point sample (through Aug 2025) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.006 mg/L (6.0 ppb) 90th-percentile tap lead in EPA SDWIS (up from 2.0 ppb in 2021); meets EPA's 15 ppb Action Level but fails Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: 6.2 ppt PFOA peak in EPA UCMR 5 — exceeds EPA's 4 ppt MCL (effective 2029).
- **PFOS (PFAS)**: 5.3 ppt PFOS peak in EPA UCMR 5 — exceeds EPA's 4 ppt MCL (4.7 ppt PFNA and 5.2 ppt PFBS also detected).
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through Aug 2025.

## Lexington (Kentucky American Water) (Kentucky American Water Company, 2024)

PWSID `KY0340250` · ~669,042 people · Surface water (Kentucky River & Jacobson Reservoir — KPSC-regulated). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/KY0340250/JSON)

Kentucky's second-largest water utility (669k residents across Lexington/Fayette County and central Kentucky, investor-owned under KPSC regulation). EPA SDWIS records 0 health-based violations since 2020 and 0.0 ppb 90th-percentile tap lead across 2018, 2021, and 2024, while EPA UCMR 5 detected trace PFBS (3.6 ppt) with non-detect PFOA, PFOS, and PFHxS.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2024-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0 mg/L (non-detect 90th percentile) across 2018, 2021, and 2024 EPA SDWIS cycles; meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Sept 2023 (trace 3.6 ppt PFBS detected).
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Sept 2023.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through Sept 2023.

## Louisville (Louisville Water Co.) (Louisville Water Company, 2023)

PWSID `KY0560258` · ~806,997 people · Surface water (Ohio River — Crescent Hill & B.E. Payne riverbank filtration). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Kentucky's largest public water utility (807k residents across Louisville/Jefferson County and wholesale neighbors — representing ~60% of Kentucky's 1.34M-resident UCMR 5 PFAS exceedance count). EPA UCMR 5 detected 7.5 ppt PFOA (nearly 2x EPA's 4 ppt MCL) along the Ohio River corridor through Aug 2023. Tap lead is 1.1 ppb (2023, down from 4.7 ppb in 2017) with 0 SDWIS health violations since 2020.

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.1 ppb, 90th percentile (EPA SDWIS LCR, period ending 2023-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 7.5 ppt, EPA UCMR 5 peak entry-point sample (through Aug 2023) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0011 mg/L (1.1 ppb) 90th-percentile tap lead in EPA SDWIS (down from 4.7 ppb in 2017); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: 7.5 ppt PFOA peak in EPA UCMR 5 (nearly 2x EPA's 4 ppt MCL effective 2029 and 3.75x Denmark's 2 ppt sum-of-4-PFAS legal cap; 3.0 ppt PFBS also detected).
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Aug 2023.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through Aug 2023.

## Northern Kentucky (Covington / Newport — NKWD) (Northern Kentucky Water District (NKWD), 2024)

PWSID `KY0590220` · ~259,949 people · Surface water (Ohio River & Licking River with GAC filtration). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/KY0590220/JSON)

Serves 260k residents across Boone, Campbell, and Kenton Counties opposite Cincinnati. Granular Activated Carbon (GAC) treatment kept Ohio River entry points at non-detect for regulated PFAS across EPA UCMR 5 through Jan 2024, while EPA SDWIS records 0.0 ppb tap lead (2024) and 0 health violations since 2020.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2024-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0 mg/L (non-detect 90th percentile) in 2021 and 2024 EPA SDWIS cycles; meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Jan 2024 (existing GAC treatment controls Ohio River PFAS).
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Jan 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through Jan 2024.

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if Kentucky enforces a stricter or earlier state MCL.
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
