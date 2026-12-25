# Iowa drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Iowa Department of Natural Resources (Iowa DNR) guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (IA city must meet) | Health bar | Gap |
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

## Des Moines Metro vs. global best-in-class

| Dimension | Des Moines now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| PFAS in alluvial & karst groundwater hubs | Des Moines: non-detect PFAS; statewide: 405,784 Iowans (16.4% tested) > EPA 4/10 ppt MCLs | Sioux City: 35.0 ppt PFHxS / 6.0 ppt PFOA / 4.3 ppt PFOS; Waterloo: 13.0 ppt PFHxS; Davenport: 4.1 ppt PFOA | **2.0 ppt legal limit (sum of 4 PFAS)** (Denmark) | Sioux City's 45.3 ppt combined PFAS peak (22.6x Denmark's 2 ppt legal cap) and Waterloo's 13.0 ppt PFHxS expose Iowa's alluvial and limestone aquifers to AFFF and industrial PFAS plumes. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |
| Lead service line density & farm nitrate pressure | Des Moines: 0.0 ppb lead (runs industrial nitrate-removal plant); 95,724 IA lead/GRR lines (29.6/1k) | Sioux City: 2.0 ppb lead; Cedar Rapids peaked at 5.62 ppb in 2023 before dropping to 1.62 ppb in 2025 | **5.0 ppb lead cap; near-zero lead pipes; source-water nitrate protection** (Netherlands & Denmark) | Iowa carries 29.6 projected lead/GRR lines per 1,000 residents (top-10 worst density in the U.S.) and forces downstream cities like Des Moines to pay tens of thousands per day to strip upstream tile-drained farm nitrate out of source rivers. [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Cedar Rapids | Davenport / Quad Cities (Iowa-American) | Des Moines | Sioux City | Waterloo |
|---|---|---|---|---|---|
| Lead | **fails health** | **fails health** | ok | **fails health** | **fails health** |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | **FAILS LEGAL** | — | **FAILS LEGAL** | — |
| PFOS (PFAS) | — | — | — | **FAILS LEGAL** | — |
| PFHxS (PFAS) | — | — | — | **FAILS LEGAL** | **FAILS LEGAL** |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Cedar Rapids (City of Cedar Rapids Water Division, 2025)

PWSID `IA5715093` · ~142,364 people · Groundwater under direct influence of surface water (Cedar River alluvial collector wells). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/IA5715093/JSON)

Cedar Rapids tested non-detect for PFAS across 240 EPA UCMR 5 records and cut 90th-percentile tap lead from 5.62 ppb (Dec 2023, above the Dutch 5 ppb cap) down to 1.62 ppb (Dec 2025) with zero recent EPA health violations.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.62 ppb (range 1.62–5.62), EPA SDWIS LCR 90th percentile (1.62 ppb in Dec 2025; down from 2.6 ppb in 2024 and 5.62 ppb in 2023) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Rebounded cleanly below the Dutch 5 ppb cap by 2025; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through Oct 2023; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through Oct 2023; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through Oct 2023; all below 3.0 ppt MRL).

## Davenport / Quad Cities (Iowa-American) (Iowa-American Water Company — Quad Cities, 2024)

PWSID `IA8222001` · ~147,720 people · Surface water (Mississippi River — East River Station). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Serving 148k Quad Cities residents from the Mississippi River, Iowa-American holds tap lead at 1.0 ppb (Dec 2024) with zero recent EPA health violations, but EPA UCMR 5 recorded 4.1 ppt PFOA (just above EPA's 4.0 ppt federal MCL) plus 14.8 ppt PFBA.

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1 ppb (range 0–1), EPA SDWIS LCR 90th percentile (1.0 ppb in Dec 2024; 0.0 ppb in 2021; 1.0 ppb in 2018) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 4.1 ppt (range 0–4.1), EPA UCMR 5 July 2026 archive entry-point peak (Nov 2023; alongside 14.8 ppt PFBA) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA and Dutch tap-lead limits; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOA MCL (effective 2029) and is 2x Denmark's 2 ppt sum-of-4-PFAS cap.
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (95 records through Nov 2023; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (95 records through Nov 2023; all below 3.0 ppt MRL).

## Des Moines (Des Moines Water Works (Central Iowa Water Works), 2024)

PWSID `IA7727031` · ~246,055 people · Surface water (Raccoon River, Des Moines River) & alluvial infiltration galleries. [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/IA7727031/JSON)

Des Moines holds 90th-percentile tap lead at 0.0 ppb (Dec 2024), zero recent EPA health violations, and non-detect PFAS across 360 UCMR 5 records, while operating one of the world's largest municipal ion-exchange denitrification facilities to strip agricultural nitrate spikes out of the Raccoon and Des Moines Rivers.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, EPA SDWIS LCR 90th percentile (0.0 ppb across 2020, 2021, and 2024 compliance cycles) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Zero health-based SDWA violations since 2020; strong corrosion control keeps tap lead non-detect while legacy lead service lines await removal.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (360 records through Nov 2023; all below 4.0 ppt MRL; 28 ug/L natural lithium detected).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (360 records through Nov 2023; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (360 records through Nov 2023; all below 3.0 ppt MRL).

## Sioux City (Sioux City Water Supply, 2025)

PWSID `IA9778054` · ~85,791 people · Groundwater under direct influence of surface water (Missouri River alluvial collector wells). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Sioux City holds tap lead at 2.0 ppb (Dec 2025), but EPA UCMR 5 recorded Iowa's sharpest major-city PFAS exceedance: 35.0 ppt PFHxS (3.5x EPA's 10 ppt MCL), 6.0 ppt PFOA, and 4.3 ppt PFOS — alongside 240 ug/L lithium.

**Summary:** 3 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2 ppb (range 2–3), EPA SDWIS LCR 90th percentile (2.0 ppb in Dec 2025; down from 3.0 ppb in 2022) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 6 ppt (range 0–6), EPA UCMR 5 July 2026 archive entry-point peak (Jan 2024; 240 records through Jul 2024) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 4.3 ppt (range 0–4.3), EPA UCMR 5 July 2026 archive entry-point peak (Jan 2024) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 35 ppt (range 0–35), EPA UCMR 5 July 2026 archive entry-point peak (Jan 2024; alongside 33 ppt PFHxA, 22 ppt PFPeA, 21 ppt PFBS, 14 ppt PFPeS, and 240 ug/L lithium) | 10 ppt | 10 ppt | **fails legal limit** |

### City notes
- **Lead**: Passes EPA and Dutch tap-lead limits; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOA MCL (effective 2029).
- **PFOS (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOS MCL (effective 2029).
- **PFHxS (PFAS)**: 3.5x EPA's 10.0 ppt federal PFHxS MCL and pushes combined regulated PFAS to 45.3 ppt (22.6x Denmark's 2 ppt sum-of-4-PFAS cap).

## Waterloo (Waterloo Water Works, 2025)

PWSID `IA0790074` · ~69,504 people · Municipal groundwater wells (Devonian Silurian-Devonian limestone aquifer). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Waterloo holds tap lead at 1.8 ppb (Dec 2025) with zero recent EPA health violations, but EPA UCMR 5 detected 13.0 ppt PFHxS in municipal groundwater — exceeding EPA's 10 ppt federal PFHxS MCL.

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.8 ppb (range 1.2–2), EPA SDWIS LCR 90th percentile (1.8 ppb in Dec 2025; 2.0 ppb in 2024; 1.2 ppb in 2023) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | 13 ppt (range 0–13), EPA UCMR 5 July 2026 archive entry-point peak (Feb 2023; alongside 4.8 ppt PFPeA, 3.2 ppt PFBS, and 20 ug/L lithium) | 10 ppt | 10 ppt | **fails legal limit** |

### City notes
- **Lead**: Passes EPA and Dutch tap-lead limits; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (540 records through Aug 2023; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (540 records through Aug 2023; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Exceeds EPA's 10.0 ppt federal PFHxS MCL (effective 2029) and is 6.5x Denmark's 2 ppt sum-of-4-PFAS cap.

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if Iowa enforces a stricter or earlier state MCL.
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
