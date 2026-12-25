# Colorado drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Colorado Department of Public Health and Environment (CDPHE WQCD) guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (CO city must meet) | Health bar | Gap |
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

## Denver Metro vs. global best-in-class

| Dimension | Denver now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| Arid home water demand & Front Range PFAS | Denver: non-detect PFAS; CO home use: 466 L/person/day (3.1x Israel, 3.3x Singapore) | Thornton (downstream South Platte): 7.1 ppt PFOA / 5.0 ppt PFOS / 5.9 ppt PFHxS (9x Denmark 2 ppt cap) | **2.0 ppt PFAS cap (Denmark); 141–152 L/day & 87% reuse (Singapore/Israel)** (Israel & Denmark) | Mountain headwater cities (Denver, Colorado Springs) test non-detect for PFAS, but downstream Front Range utilities like Thornton pull treated urban effluent carrying 7.1 ppt PFOA / 5.0 ppt PFOS while arid-state household demand averages 466 L/day. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |
| Tap lead in older Front Range neighborhoods | Denver: 3.6 ppb (Jun 2026 under EPA-variance Lead Reduction Program); Aurora: 4.7 ppb | Colorado Springs: 5.7 ppb 90th pct (Dec 2025; 6.8 ppb in 2021 — fails Dutch 5 ppb cap) | **5.0 ppb legal cap; near-zero lead service lines** (Netherlands) | Denver Water's nationally watched no-cost Lead Reduction Program keeps Denver at 3.6 ppb, whereas Colorado Springs (5.7 ppb) exceeds the Dutch 5 ppb legal cap and Aurora (4.7 ppb) sits just under it. [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/CO0121150/JSON) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Aurora | Colorado Springs | Denver | Thornton | Westminster |
|---|---|---|---|---|---|
| Lead | **fails health** | **fails health** | **fails health** | **fails health** | **fails health** |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | — | — | **FAILS LEGAL** | — |
| PFOS (PFAS) | — | — | — | **FAILS LEGAL** | — |
| PFHxS (PFAS) | — | — | — | ok | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Aurora (Aurora Water, 2026)

PWSID `CO0103005` · ~533,407 people · Mountain surface water (South Platte, Arkansas & Colorado basins) + Prairie Waters indirect potable reuse. [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/CO0103005/JSON)

Pioneering arid indirect potable reuse (Prairie Waters), Aurora tests non-detect for regulated PFAS across 360 UCMR 5 records (trace short-chain 7.8 ppt PFBA / 7.2 ppt PFPeA) with zero recent EPA health violations, while 90th-percentile tap lead climbed to 4.7 ppb in Jun 2026.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 4.7 ppb (range 1.3–4.7), EPA SDWIS LCR 90th percentile (4.7 ppb in Jun 2026; up from 2.5 ppb in Dec 2025 and 1.3 ppb in 2021) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA's 15 ppb action level, but rose close to the Dutch 5.0 ppb legal cap in Jun 2026.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (360 records through Oct 2023; all below 4.0 ppt MRL; unregulated short-chain PFBA 7.8 ppt and PFPeA 7.2 ppt detected).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (360 records through Oct 2023; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (360 records through Oct 2023; all below 3.0 ppt MRL).

## Colorado Springs (Colorado Springs Utilities, 2025)

PWSID `CO0121150` · ~464,111 people · Mountain snowmelt surface water (Pikes Peak & Arkansas/Colorado trans-basin diversions). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/CO0121150/JSON)

Mountain snowmelt keeps Colorado Springs Utilities non-detect for PFAS across 720 UCMR 5 records with zero recent EPA health violations, but 90th-percentile tap lead sits at 5.7 ppb (Dec 2025; 6.8 ppb in 2021) — exceeding the Netherlands' 5 ppb cap.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 5.7 ppb (range 3.7–6.8), EPA SDWIS LCR 90th percentile (5.7 ppb in Dec 2025; 6.8 ppb in 2021; 3.7 ppb in 2020) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA's 15 ppb action level, but exceeds the Netherlands' 5.0 ppb legal cap across the two most recent compliance rounds.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (720 records through Jul 2025; all below 4.0 ppt MRL; 17.0 ug/L natural lithium detected).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (720 records through Jul 2025; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (720 records through Jul 2025; all below 3.0 ppt MRL).

## Denver (Denver Water, 2026)

PWSID `CO0116001` · ~1,287,000 people · Mountain snowmelt surface water (South Platte River & trans-basin Colorado River diversions). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/CO0116001/JSON)

Serving 1.29 million metro residents from high-elevation snowmelt, Denver Water tests non-detect for PFAS across 450 UCMR 5 records (zero recent EPA health violations) and holds tap lead at 3.6 ppb (Jun 2026) under its nationally watched no-cost Lead Reduction Program.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 3.6 ppb (range 3.1–3.9), EPA SDWIS LCR 90th percentile (3.6 ppb in Jun 2026; 3.1 ppb in Dec 2025; 3.9 ppb in Jun 2025) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA's 15 ppb action level and Dutch 5 ppb cap; EPA-approved Lead Reduction Program combines pH adjustment, free NSF-53 filters, and no-cost full lead service line replacement.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (450 records through Apr 2025; all below 4.0 ppt MRL; 10.8 ug/L natural lithium detected).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (450 records through Apr 2025; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (450 records through Apr 2025; all below 3.0 ppt MRL).

## Thornton (City of Thornton Water Utilities, 2025)

PWSID `CO0101150` · ~226,465 people · Surface water (Clear Creek & downstream South Platte River alluvial gravel lakes). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Drawing downstream of the Denver metro along the South Platte and Clear Creek, Thornton holds tap lead at 2.3 ppb (Dec 2025) with zero recent SDWA violations, but EPA UCMR 5 detected 7.1 ppt PFOA and 5.0 ppt PFOS (both above EPA's 4 ppt federal MCLs) plus 5.9 ppt PFHxS.

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2.3 ppb (range 1.4–2.3), EPA SDWIS LCR 90th percentile (2.3 ppb in Dec 2025; 1.4 ppb in 2024 and 2023) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 7.1 ppt (range 0–7.1), EPA UCMR 5 July 2026 archive entry-point peak (Feb 2023; 210 records through Nov 2023) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 5 ppt (range 0–5), EPA UCMR 5 July 2026 archive entry-point peak (Feb 2023; alongside 12.6 ppt PFHxA, 12.4 ppt PFPeA, 10.4 ppt PFBA, 8.1 ppt PFBS, 34 ug/L lithium) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 5.9 ppt (range 0–5.9), EPA UCMR 5 July 2026 archive entry-point peak (Feb 2023) | 10 ppt | 10 ppt | passes both |

### City notes
- **Lead**: Passes EPA and Dutch tap-lead caps; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOA MCL (effective 2029).
- **PFOS (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOS MCL (effective 2029) and drives an 18.0 ppt combined sum-of-4-PFAS peak (9x Denmark's 2 ppt cap).
- **PFHxS (PFAS)**: Below EPA's 10.0 ppt PFHxS MCL, contributing to downstream South Platte multi-PFAS exposure.

## Westminster (City of Westminster Public Works and Utilities, 2025)

PWSID `CO0101170` · ~202,078 people · Surface water (Standley Lake fed by Clear Creek snowmelt). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/CO0101170/JSON)

Standley Lake snowmelt storage keeps Westminster non-detect for PFAS across 240 EPA UCMR 5 records and holds 90th-percentile tap lead low at 1.3 ppb (Dec 2025) with zero recent EPA health violations.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.3 ppb (range 1.3–2.6), EPA SDWIS LCR 90th percentile (1.3 ppb in Dec 2025; down from 2.0 ppb in 2021 and 2.6 ppb in 2020) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA and Dutch tap-lead limits; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through Dec 2024; all below 4.0 ppt MRL; 21.3 ug/L natural lithium detected).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through Dec 2024; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through Dec 2024; all below 3.0 ppt MRL).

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if Colorado enforces a stricter or earlier state MCL.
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
