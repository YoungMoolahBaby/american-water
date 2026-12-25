# Washington drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Washington State Department of Health (WA DOH Office of Drinking Water) guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (WA city must meet) | Health bar | Gap |
|---|---|---|---|
| Lead | 15 ppb (EPA Action Level, 90th pct) | 0 ppb (EPA health goal (MCLG)) | **legal allows 15 ppb**, health goal is 0 |
| Copper | 1,300 ppb (EPA Action Level, 90th pct) | 1,300 ppb (EPA health goal (MCLG)) | same bar |
| PFOA (PFAS) | 4 ppt (EPA MCL, effective 2029 (WA DOH SAL: 10 ppt)) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFOS (PFAS) | 4 ppt (EPA MCL, effective 2029 (WA DOH SAL: 15 ppt)) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFHxS (PFAS) | 10 ppt (EPA MCL, effective 2029) | 10 ppt (EPA health goal (MCLG)) | same bar |
| Arsenic | 10 ppb (EPA MCL) | 0 ppb (EPA health goal (MCLG)) | **legal allows 10 ppb**, health goal is 0 |
| Nitrate (as N) | 10 ppm (EPA MCL) | 10 ppm (EPA health goal (MCLG)) | same bar |
| Manganese | none (unregulated) | 300 ppb (EPA lifetime health advisory) | **no legal limit** |
| Combined Radium (226 + 228) | 5 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 5 pCi/L**, health goal is 0 |
| Gross Alpha Particle Activity | 15 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 15 pCi/L**, health goal is 0 |
| Total Trihalomethanes (TTHM) | 80 ppb (EPA MCL (LRAA)) | No single group MCLG; individual THM compounds carry EPA MCLGs down to 0 ppb. | group limit (individual goals down to 0) |
| Haloacetic Acids (HAA5) | 60 ppb (EPA MCL (LRAA)) | No single group MCLG; dichloroacetic acid carries an EPA MCLG of 0 ppb. | group limit (individual goals down to 0) |

## Seattle Metro vs. global best-in-class

| Dimension | Seattle now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| PFAS in groundwater hubs vs. Cascade snowmelt | Seattle (Cascade snowmelt): non-detect PFAS; statewide: 2.20M WA residents (24.9% tested) > EPA 4 ppt | Vancouver: 18.6 ppt PFOS / 11.5 ppt PFOA (exceeds WA DOH SALs); Clark PUD: 8.4/8.0 ppt; Spokane: 6.1 ppt PFOS | **2.0 ppt legal limit (sum of 4 PFAS)** (Denmark) | Seattle's protected Cedar/Tolt mountain reservoirs test non-detect, yet urban and sole-source groundwater cities (Vancouver, Clark PUD, Spokane) reach up to 18x Denmark's 2 ppt sum-of-4-PFAS cap. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |
| 389 L/day home use & 2,373 separate community systems | Seattle: 1.6 ppb lead, 0 health violations; WA home use: 389 L/day (4.0x Denmark); $34.9B backlog | 2,373 separate CWS (4,753 total PWS), 1.02M on private wells & $4,362/person 20-year backlog | **97–123 L/day home use; 10 consolidated regional public utilities** (Netherlands & Denmark) | Major Puget Sound and Spokane utilities keep tap lead very low (0.0–2.2 ppb), yet Washington runs 2,373 fragmented community systems, averages 389 L/day domestic water use, and leaves 1.02M rural residents on unregulated private wells. [source](https://doi.org/10.5066/F7TB15V5) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Clark County (Clark Public Utilities) | Seattle | Spokane | Tacoma | Vancouver, WA |
|---|---|---|---|---|---|
| Lead | **fails health** | **fails health** | **fails health** | **peak > health** | **fails health** |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | **FAILS LEGAL** | — | — | — | **FAILS LEGAL** |
| PFOS (PFAS) | **FAILS LEGAL** | — | **FAILS LEGAL** | — | **FAILS LEGAL** |
| PFHxS (PFAS) | ok | — | — | ok | ok |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Clark County (Clark Public Utilities) (Clark Public Utilities, 2025)

PWSID `WA5313333` · ~153,526 people · Municipal groundwater wells (Clark County Troutdale & Columbia River aquifers). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Serving 154k suburban Clark County residents with 1.8 ppb tap lead (Dec 2025) and zero recent EPA health violations, Clark Public Utilities recorded 8.4 ppt PFOS, 8.0 ppt PFOA, and 5.3 ppt PFHxS in EPA UCMR 5 — more than double EPA's 4 ppt federal limits.

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.8 ppb (range 1.8–3.7), EPA SDWIS LCR 90th percentile (1.8 ppb in Dec 2025; 2.0 ppb in 2022; 3.7 ppb in 2019) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 8 ppt (range 0–8), EPA UCMR 5 July 2026 archive entry-point peak (Mar 2023; 600 records through Sep 2023) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 8.4 ppt (range 0–8.4), EPA UCMR 5 July 2026 archive entry-point peak (Mar 2023; alongside 4.1 ppt PFBS and 3.3 ppt PFHxA) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 5.3 ppt (range 0–5.3), EPA UCMR 5 July 2026 archive entry-point peak (Mar 2023) | 10 ppt | 10 ppt | passes both |

### City notes
- **Lead**: Passes EPA and Dutch tap-lead limits; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: 2x EPA's 4.0 ppt federal PFOA MCL (effective 2029) while staying under WA DOH's 10 ppt State Action Level.
- **PFOS (PFAS)**: More than 2x EPA's 4.0 ppt federal PFOS MCL and drives a 21.7 ppt combined sum-of-4-PFAS peak (10.8x Denmark's 2 ppt cap).
- **PFHxS (PFAS)**: Below EPA's 10.0 ppt PFHxS MCL, adding to multi-compound PFAS exposure across Clark County.

## Seattle (Seattle Public Utilities (SPU), 2025)

PWSID `WA5377050` · ~1,161,961 people · Protected Cascade mountain surface watersheds (Cedar River & South Fork Tolt River — ozone/UV/filtration). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/WA5377050/JSON)

Protected mountain watersheds plus modern treatment keep Seattle non-detect for PFAS across 240 UCMR 5 records, zero recent EPA health violations, and 90th-percentile tap lead low at 1.6 ppb (Dec 2025, down from 3.5 ppb in 2023–2024).

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.6 ppb (range 1.6–3.5), EPA SDWIS LCR 90th percentile (1.6 ppb in Dec 2025; down from 3.5 ppb in 2024 and 2023) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Well below EPA's 15 ppb action level and Dutch 5 ppb cap; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through Dec 2023; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through Dec 2023; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through Dec 2023; all below 3.0 ppt MRL).

## Spokane (City of Spokane Water Department, 2025)

PWSID `WA5383100` · ~346,138 people · Sole-source groundwater (Spokane Valley-Rathdrum Prairie Aquifer). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Drawing from the sole-source Spokane Valley-Rathdrum Prairie Aquifer, Spokane holds tap lead at 2.0 ppb (Dec 2024) with zero recent EPA health violations, but EPA UCMR 5 recorded 6.1 ppt PFOS (Feb 2024) — exceeding EPA's 4 ppt federal MCL.

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2 ppb (range 1.4–2), EPA SDWIS LCR 90th percentile (2.0 ppb in Dec 2024; 1.7 ppb in 2021; 1.4 ppb in 2018) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | 6.1 ppt (range 0–6.1), EPA UCMR 5 July 2026 archive entry-point peak (Feb 2024; 360 records through Jan 2025, alongside 3.9 ppt PFBS and 3.5 ppt PFHxA) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA and Dutch tap-lead limits; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (360 records through Jan 2025; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOS MCL (effective 2029) and is 3.0x Denmark's 2 ppt sum-of-4-PFAS cap.
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (360 records through Jan 2025; all below 3.0 ppt MRL).

## Tacoma (Tacoma Water, 2025)

PWSID `WA5386800` · ~446,245 people · Surface water (Green River Filtration Facility) & South Tacoma groundwater wells. [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Tacoma holds 90th-percentile tap lead at 0.0 ppb (Dec 2025) with zero recent EPA health violations, while EPA UCMR 5 detected 5.1 ppt PFHxS (Apr 2025) in blended groundwater — below EPA's 10 ppt MCL yet above Denmark's 2 ppt sum-of-4-PFAS cap.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 1 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb (range 0–1), EPA SDWIS LCR 90th percentile (0.0 ppb in Dec 2025; down from 1.0 ppb in 2022 and 2019) | 15 ppb | 0 ppb | **peak above health bar** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | 5.1 ppt (range 0–5.1), EPA UCMR 5 July 2026 archive entry-point peak (Apr 2025; alongside 3.3 ppt PFBS) | 10 ppt | 10 ppt | passes both |

### City notes
- **Lead**: Meets EPA's 0 ppb health goal at the 90th percentile; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through Oct 2025; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through Oct 2025; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Below EPA's 10.0 ppt PFHxS MCL, but 2.5x Denmark's 2 ppt sum-of-4-PFAS legal limit.

## Vancouver, WA (City of Vancouver Water Utility, 2024)

PWSID `WA5391200` · ~373,047 people · Municipal groundwater wells (Columbia River valley Troutdale & alluvial aquifers — 9 water stations). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Holding tap lead at 2.2 ppb (2023) with zero recent SDWA health violations, Vancouver recorded Washington's sharpest major-city PFAS peaks in EPA UCMR 5: 18.6 ppt PFOS, 11.5 ppt PFOA, and 6.6 ppt PFHxS — exceeding BOTH EPA's 4 ppt MCLs and WA DOH's 10/15 ppt State Action Levels.

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2.2 ppb (range 1.6–2.2), EPA SDWIS LCR 90th percentile (2.2 ppb in Dec 2023; 1.7 ppb in 2020; 1.6 ppb in 2017) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 11.5 ppt (range 0–11.5), EPA UCMR 5 July 2026 archive entry-point peak (Nov 2023; 600 records) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 18.6 ppt (range 0–18.6), EPA UCMR 5 July 2026 archive entry-point peak (Nov 2023; alongside 7.6 ppt PFBS, 7.4 ppt PFPeA, 7.3 ppt PFHxA) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 6.6 ppt (range 0–6.6), EPA UCMR 5 July 2026 archive entry-point peak (May 2023) | 10 ppt | 10 ppt | passes both |

### City notes
- **Lead**: Passes EPA and Dutch tap-lead limits; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Nearly 3x EPA's 4.0 ppt federal PFOA MCL and breaches WA DOH's 10 ppt State Action Level, driving major municipal PFAS filtration construction.
- **PFOS (PFAS)**: 4.6x EPA's 4.0 ppt federal PFOS MCL and breaches WA DOH's 15 ppt State Action Level (combined sum-of-4-PFAS peak 36.7 ppt = 18.3x Denmark's 2 ppt cap).
- **PFHxS (PFAS)**: Below EPA's 10.0 ppt PFHxS MCL, contributing to elevated multi-compound PFAS exposure across Southwest Washington.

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
  - WA DOH enacted a 10 ppt State Action Level (SAL) under WAC 246-290, while EPA finalized a stricter 4 ppt federal MCL (effective 2029) against a 0 ppt health goal.
  - Legal (EPA MCL, effective 2029 (WA DOH SAL: 10 ppt)): 4 ppt. WA DOH enforces a 10 ppt State Action Level for public notification and monitoring ahead of EPA's 4.0 ppt federal MCL (2029). [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFOS (PFAS)** (`pfos`)
  - WA DOH enacted a 15 ppt State Action Level (SAL) under WAC 246-290, while EPA finalized a stricter 4 ppt federal MCL (effective 2029) against a 0 ppt health goal.
  - Legal (EPA MCL, effective 2029 (WA DOH SAL: 15 ppt)): 4 ppt. WA DOH enforces a 15 ppt State Action Level for public notification and monitoring ahead of EPA's 4.0 ppt federal MCL (2029). [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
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
