# Florida drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Florida Department of Environmental Protection (FDEP) guidance values) are based on health alone.

**13 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (FL city must meet) | Health bar | Gap |
|---|---|---|---|
| Lead | 15 ppb (EPA Action Level, 90th pct) | 0 ppb (EPA health goal (MCLG)) | **legal allows 15 ppb**, health goal is 0 |
| Copper | 1,300 ppb (EPA Action Level, 90th pct) | 1,300 ppb (EPA health goal (MCLG)) | same bar |
| PFOA (PFAS) | 4 ppt (EPA MCL, effective 2029) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFOS (PFAS) | 4 ppt (EPA MCL, effective 2029) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFHxS (PFAS) | 10 ppt (EPA MCL, effective 2029) | 10 ppt (EPA health goal (MCLG)) | same bar |
| PFNA (PFAS) | 10 ppt (EPA MCL, effective 2029) | 10 ppt (EPA health goal (MCLG)) | same bar |
| Arsenic | 10 ppb (EPA MCL) | 0 ppb (EPA health goal (MCLG)) | **legal allows 10 ppb**, health goal is 0 |
| Nitrate (as N) | 10 ppm (EPA MCL) | 10 ppm (EPA health goal (MCLG)) | same bar |
| Manganese | none (unregulated) | 300 ppb (EPA lifetime health advisory) | **no legal limit** |
| Combined Radium (226 + 228) | 5 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 5 pCi/L**, health goal is 0 |
| Gross Alpha Particle Activity | 15 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 15 pCi/L**, health goal is 0 |
| Total Trihalomethanes (TTHM) | 80 ppb (EPA MCL (LRAA)) | No single group MCLG; individual THM compounds carry EPA MCLGs down to 0 ppb. | group limit (individual goals down to 0) |
| Haloacetic Acids (HAA5) | 60 ppb (EPA MCL (LRAA)) | No single group MCLG; dichloroacetic acid carries an EPA MCLG of 0 ppb. | group limit (individual goals down to 0) |

## Miami & Tampa Metro vs. global best-in-class

| Dimension | Miami now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| PFAS in shallow coastal aquifers vs. deep Floridan wells | Miami-Dade (Biscayne Aquifer): 33.0 ppt PFOS / 14.0 ppt PFOA; 11.1M Floridians (52.1% tested) > EPA 4 ppt | Miami-Dade: 33.0 ppt PFOS / 14.0 ppt PFOA / 9.4 ppt PFHxS; Palm Beach: 20.0 ppt PFOS / 9.0 ppt PFOA | **2.0 ppt legal limit (sum of 4 PFAS)** (Denmark) | Florida has more residents on PFAS-exceeding public systems (11.1 million) than any other state: shallow unconfined coastal aquifers (Miami-Dade, Palm Beach) and urban rivers (Tampa) run up to 31x Denmark's 2 ppt sum-of-4-PFAS cap, whereas deep confined Floridan Aquifer utilities (Jacksonville, Orlando) test non-detect. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |
| Tap lead & residential water demand | Miami-Dade: 3.1 ppb 90th pct; FL home use: 319 L/person/day (3.3x Denmark) | Miami-Dade: 3.1 ppb (51,707 FL lead/GRR lines; 164 EPA Serious Violators statewide) | **5.0 ppb legal lead cap; 97 L/person/day home use** (Denmark & Netherlands) | Florida's five largest metro utilities keep 90th-percentile lead low (1.4–3.1 ppb), but high outdoor water use (319 L/day) stresses coastal aquifers while 164 mostly small systems sit on EPA's Serious Violator list. [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/FL4130871/JSON) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Jacksonville (JEA Major Grid) | Miami-Dade (MDWASA) | Orlando (OUC) | Palm Beach County | Tampa |
|---|---|---|---|---|---|
| Lead | **fails health** | **fails health** | **fails health** | **fails health** | **fails health** |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | **FAILS LEGAL** | — | **FAILS LEGAL** | **FAILS LEGAL** |
| PFOS (PFAS) | — | **FAILS LEGAL** | — | **FAILS LEGAL** | **FAILS LEGAL** |
| PFHxS (PFAS) | — | ok | — | ok | ok |
| PFNA (PFAS) | — | ok | — | — | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Jacksonville (JEA Major Grid) (JEA (Major Grid Water System), 2024)

PWSID `FL2161328` · ~826,664 people · Deep confined groundwater (Floridan Aquifer — 137 production wells). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/FL2161328/JSON)

Deep confined Floridan Aquifer wells keep Jacksonville non-detect for all regulated PFAS across 1,860 UCMR 5 records (only 6.8 ppt PFPeA, 5.2 ppt PFPeS, and 14 ug/L lithium) and hold tap lead to 1.5 ppb with zero recent EPA health violations.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.5 ppb (range 1.1–1.5), EPA SDWIS LCR 90th percentile (1.5 ppb in Dec 2023; 1.3 ppb in 2020; 1.1 ppb in 2017) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| PFNA (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA and Dutch tap-lead limits; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (1,860 records through Sep 2024; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (1,860 records through Sep 2024; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (1,860 records through Sep 2024; all below 3.0 ppt MRL).
- **PFNA (PFAS)**: Not detected in EPA UCMR 5 sampling (1,860 records through Sep 2024; all below 4.0 ppt MRL).

## Miami-Dade (MDWASA) (Miami-Dade Water and Sewer Department (Main System), 2024)

PWSID `FL4130871` · ~2,377,460 people · Shallow unconfined groundwater (Biscayne Aquifer — Hialeah, Preston & Orr Plants). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Serving 2.38 million residents from the shallow, highly permeable Biscayne Aquifer, Miami-Dade holds tap lead at 3.1 ppb (2023) but recorded 33.0 ppt PFOS (8.25x EPA's 4 ppt MCL), 14.0 ppt PFOA, 9.4 ppt PFHxS, 6.5 ppt PFNA, and 190 ppt 6:2 FTS in EPA UCMR 5.

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 3.1 ppb (range 2.5–3.5), EPA SDWIS LCR 90th percentile (3.1 ppb in Dec 2023; 3.5 ppb in 2020; 2.5 ppb in 2019) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 14 ppt (range 0–14), EPA UCMR 5 July 2026 archive entry-point peak (Dec 2023; 240 records through May 2024) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 33 ppt (range 0–33), EPA UCMR 5 July 2026 archive entry-point peak (Dec 2023; alongside 190 ppt 6:2 FTS, 58 ppt PFHxA, 56 ppt PFPeA, 22 ppt PFBA, 20 ppt PFHpA) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 9.4 ppt (range 0–9.4), EPA UCMR 5 July 2026 archive entry-point peak (Dec 2023) | 10 ppt | 10 ppt | passes both |
| PFNA (PFAS) | 6.5 ppt (range 0–6.5), EPA UCMR 5 July 2026 archive entry-point peak (Dec 2023) | 10 ppt | 10 ppt | passes both |

### City notes
- **Lead**: Passes EPA's 15 ppb action level and Dutch 5 ppb cap; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: 3.5x EPA's 4.0 ppt federal PFOA MCL (effective 2029) and 7x Denmark's 2 ppt sum-of-4-PFAS legal limit.
- **PFOS (PFAS)**: 8.25x EPA's 4.0 ppt federal PFOS MCL (effective 2029), reflecting extreme vulnerability of the shallow unconfined Biscayne Aquifer to urban and airport AFFF plumes.
- **PFHxS (PFAS)**: Just under EPA's 10.0 ppt PFHxS MCL while pushing total regulated PFAS mixture far above federal Hazard Index and Danish thresholds.
- **PFNA (PFAS)**: Below EPA's 10.0 ppt PFNA MCL individually, contributing to a 62.9 ppt combined sum-of-4-PFAS peak across PFOA, PFOS, PFHxS, and PFNA (31x Denmark's 2 ppt cap).

## Orlando (OUC) (Orlando Utilities Commission (OUC), 2025)

PWSID `FL3480962` · ~536,466 people · Deep confined groundwater (Lower Floridan Aquifer — 7 water treatment plants). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/FL3480962/JSON)

Protected deep Lower Floridan Aquifer wells keep Orlando completely non-detect across 360 EPA UCMR 5 PFAS records (through Apr 2025) with 2.0 ppb tap lead and zero recent EPA health violations.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2 ppb (range 2–3), EPA SDWIS LCR 90th percentile (2.0 ppb in Dec 2023 and Dec 2020; down from 3.0 ppb in 2017) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| PFNA (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA and Dutch tap-lead limits; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (360 records through Apr 2025; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (360 records through Apr 2025; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (360 records through Apr 2025; all below 3.0 ppt MRL).
- **PFNA (PFAS)**: Not detected in EPA UCMR 5 sampling (360 records through Apr 2025; all below 4.0 ppt MRL).

## Palm Beach County (Palm Beach County Water Utilities Department, 2025)

PWSID `FL4504393` · ~671,114 people · Shallow surficial aquifer & brackish Floridan Aquifer groundwater (membrane softening & RO plants). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Tap lead sits at 1.4 ppb (2023), but EPA UCMR 5 detected 20.0 ppt PFOS (5x EPA's 4 ppt MCL), 9.0 ppt PFOA, and 6.4 ppt PFHxS in May 2025 sampling across Palm Beach County's surficial groundwater supply.

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.4 ppb (range 1.4–2), EPA SDWIS LCR 90th percentile (1.4 ppb in Dec 2023; 2.0 ppb in Dec 2020; 1.8 ppb in Jun 2020) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 9 ppt (range 0–9), EPA UCMR 5 July 2026 archive entry-point peak (May 2025; 240 records) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 20 ppt (range 0–20), EPA UCMR 5 July 2026 archive entry-point peak (May 2025; alongside 13.0 ppt 6:2 FTS, 7.7 ppt PFPeA, 6.5 ppt PFHxA, 6.1 ppt PFBS) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 6.4 ppt (range 0–6.4), EPA UCMR 5 July 2026 archive entry-point peak (May 2025) | 10 ppt | 10 ppt | passes both |
| PFNA (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2023-12-01** (RTCR (Rule 111) · E. coli (Revised Total Coliform Rule)): EPA SDWIS health-based E. coli MCL violation (code 1A) recorded on 2023-12-01. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/FL4504393/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: Passes EPA and Dutch tap-lead caps; EPA SDWIS logged one Dec 2023 Revised Total Coliform Rule violation (code 8000 / 1A).
- **PFOA (PFAS)**: More than 2x EPA's 4.0 ppt federal PFOA MCL (effective 2029).
- **PFOS (PFAS)**: 5x EPA's 4.0 ppt federal PFOS MCL (effective 2029) and drives a 35.4 ppt combined sum-of-4-PFAS peak (17.7x Denmark's 2 ppt cap).
- **PFHxS (PFAS)**: Below EPA's 10.0 ppt PFHxS MCL, adding to total regulated PFAS exposure.
- **PFNA (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through May 2025; all below 4.0 ppt MRL).

## Tampa (City of Tampa Water Department, 2025)

PWSID `FL6290327` · ~733,886 people · Surface water (Hillsborough River — David L. Tippin Water Treatment Facility) & Tampa Bay Water. [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Tampa keeps 90th-percentile tap lead low at 1.5 ppb (Dec 2025) with zero recent EPA health violations, but EPA UCMR 5 detected both PFOS (6.9 ppt) and PFOA (4.6 ppt) above EPA's 4 ppt federal MCLs plus 4.1 ppt PFHxS.

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.5 ppb (range 0.7–1.8), EPA SDWIS LCR 90th percentile (1.5 ppb in Dec 2025; 0.7 ppb in Jun 2025; 1.8 ppb in Dec 2023) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 4.6 ppt (range 0–4.6), EPA UCMR 5 July 2026 archive entry-point peak (Oct 2023; 240 records through Sep 2025) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 6.9 ppt (range 0–6.9), EPA UCMR 5 July 2026 archive entry-point peak (Oct 2023; alongside 8.4 ppt PFPeA, 6.4 ppt PFBA, 6.4 ppt PFBS, 6.0 ppt PFHxA) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 4.1 ppt (range 0–4.1), EPA UCMR 5 July 2026 archive entry-point peak (Oct 2023) | 10 ppt | 10 ppt | passes both |
| PFNA (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA and Dutch tap-lead caps; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOA MCL (effective 2029).
- **PFOS (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOS MCL (effective 2029) and puts Tampa's sum-of-4-PFAS peak (15.6 ppt) at 7.8x Denmark's 2 ppt cap.
- **PFHxS (PFAS)**: Below EPA's 10.0 ppt PFHxS MCL, adding to total regulated PFAS exposure.
- **PFNA (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through Sep 2025; all below 4.0 ppt MRL).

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if Florida enforces a stricter or earlier state MCL.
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

**PFNA (PFAS)** (`pfna`)
  - EPA finalized a 10 ppt PFNA MCL and MCLG in 2024 (reconsideration announced May 2025); Miami-Dade detected 6.5 ppt PFNA in UCMR 5.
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
