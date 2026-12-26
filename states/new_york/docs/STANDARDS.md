# New York drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and New York State Department of Health (NYSDOH) guidance values) are based on health alone.

**14 hazards tracked: 1 has no legal limit at all, 7 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (NY city must meet) | Health bar | Gap |
|---|---|---|---|
| Lead | 15 ppb (EPA Action Level, 90th pct) | 0 ppb (EPA health goal (MCLG)) | **legal allows 15 ppb**, health goal is 0 |
| Copper | 1,300 ppb (EPA Action Level, 90th pct) | 1,300 ppb (EPA health goal (MCLG)) | same bar |
| PFOA (PFAS) | 4 ppt (EPA MCL, effective 2029 (NYSDOH enforces 10 ppt now)) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFOS (PFAS) | 4 ppt (EPA MCL, effective 2029 (NYSDOH enforces 10 ppt now)) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFHxS (PFAS) | 10 ppt (EPA MCL, effective 2029) | 10 ppt (EPA health goal (MCLG)) | same bar |
| PFNA (PFAS) | 10 ppt (EPA MCL, effective 2029) | 10 ppt (EPA health goal (MCLG)) | same bar |
| Arsenic | 10 ppb (EPA MCL) | 0 ppb (EPA health goal (MCLG)) | **legal allows 10 ppb**, health goal is 0 |
| Nitrate (as N) | 10 ppm (EPA MCL) | 10 ppm (EPA health goal (MCLG)) | same bar |
| Manganese | none (unregulated) | 300 ppb (EPA lifetime health advisory) | **no legal limit** |
| Combined Radium (226 + 228) | 5 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 5 pCi/L**, health goal is 0 |
| Gross Alpha Particle Activity | 15 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 15 pCi/L**, health goal is 0 |
| Total Trihalomethanes (TTHM) | 80 ppb (EPA MCL (LRAA)) | No single group MCLG; individual THM compounds carry EPA MCLGs down to 0 ppb. | group limit (individual goals down to 0) |
| Haloacetic Acids (HAA5) | 60 ppb (EPA MCL (LRAA)) | No single group MCLG; dichloroacetic acid carries an EPA MCLG of 0 ppb. | group limit (individual goals down to 0) |
| 1,4-Dioxane (NY State MCL) | 1 ppb (NYSDOH MCL (eff. Aug 2020)) | 0.35 ppb (EPA 10^-6 cancer risk reference) | **health bar is 2.9x stricter** |

## New York City Metro vs. global best-in-class

| Dimension | New York City now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| NYC tap lead & 383,390 buried lead lines | NYC: 10.0 ppb 90th pct (Dec 2024; 11.0 ppb in 2022–2023) — 2x Dutch 5 ppb cap | NYC: 10.0 ppb; Monroe County: 5.0 ppb (383,390 projected NY lead/GRR lines) | **5.0 ppb legal cap; near-zero lead service lines** (Netherlands) | Even though NYC's Catskill/Delaware watershed is exceptionally clean at the source, legacy lead service lines and indoor plumbing push NYC's 90th-percentile tap lead to 10.0 ppb (right on EPA's 2027 10 ppb LCRI cliff and double the Dutch 5 ppb cap). [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/NY7003493/JSON) |
| PFAS & 1,4-Dioxane in Long Island & Rockland aquifers | NYC (Catskill/Delaware): non-detect PFAS; statewide: 2.46M New Yorkers (14.4% tested) > EPA 4 ppt | Suffolk County: 17.4 ppt PFOS / 10.8 ppt PFHxS; Veolia NY: 14.0 ppt PFOA (4 active 2025–2026 10 ppt MCL violations) | **2.0 ppt legal limit (sum of 4 PFAS)** (Denmark) | While NYC's protected mountain reservoirs test non-detect, Long Island's sole-source aquifer (Suffolk County) and Rockland County (Veolia NY) still breach both EPA's 4 ppt limits and NYSDOH's 2020 10 ppt state MCLs at peak wellheads. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Buffalo | Monroe County (Rochester Suburbs) | New York City | Suffolk County (Long Island) | Rockland County (Veolia NY) |
|---|---|---|---|---|---|
| Lead | **fails health** | **fails health** | **fails health** | **fails health** | **fails health** |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | — | — | **FAILS LEGAL** | **FAILS LEGAL** |
| PFOS (PFAS) | — | — | — | **FAILS LEGAL** | **FAILS LEGAL** |
| PFHxS (PFAS) | — | — | — | **FAILS LEGAL** | ok |
| PFNA (PFAS) | — | — | — | ok | ok |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |
| 1,4-Dioxane (NY State MCL) | — | — | — | — | — |

## Buffalo (Buffalo Water Authority, 2026)

PWSID `NY1400422` · ~276,000 people · Surface water (Lake Erie / Niagara River intake — Colonel Ward Treatment Facility). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/NY1400422/JSON)

Lake Erie intake tests non-detect for PFAS in EPA UCMR 5 and holds 90th-percentile tap lead at 3.0 ppb (Jun 2026) with zero recent EPA health violations, though Buffalo still carries tens of thousands of legacy lead service lines.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 3 ppb, EPA SDWIS LCR 90th percentile (3.0 ppb across Jun 2025, Dec 2025, and Jun 2026 cycles) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| PFNA (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA's 15 ppb action level and Dutch 5 ppb cap via orthophosphate; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (95 records through Nov 2023; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (95 records through Nov 2023; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (95 records through Nov 2023; all below 3.0 ppt MRL).
- **PFNA (PFAS)**: Not detected in EPA UCMR 5 sampling (95 records through Nov 2023; all below 4.0 ppt MRL).

## Monroe County (Rochester Suburbs) (Monroe County Water Authority (MCWA), 2026)

PWSID `NY2701047` · ~525,262 people · Surface water (Lake Ontario — Shoremont Treatment Plant & Lake Erie/Hemlock Lake). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/NY2701047/JSON)

Lake Ontario supply tests non-detect for PFAS across 540 UCMR 5 records (only 12.1 ug/L lithium), while 90th-percentile tap lead reached 5.0 ppb in Jun 2026 alongside a Jan 2025 Lead and Copper Rule treatment violation in EPA SDWIS.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 5 ppb (range 4–5), EPA SDWIS LCR 90th percentile (5.0 ppb in Jun 2026; 4.0 ppb in Dec 2025; 4.7 ppb in Jun 2025) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| PFNA (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2025-01-01** (Lead and Copper Rule (Rule 350) · Lead and Copper Rule): EPA SDWIS health-based Optimal Corrosion Control Treatment (OCCT) installation/demonstration violation (code 58) recorded on 2025-01-01. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/NY2701047/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: Sits right at the Netherlands' 5.0 ppb legal cap; EPA SDWIS also logged a Jan 2025 Lead and Copper Rule treatment-technique violation (code 5000 / 58).
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (540 records through May 2024; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (540 records through May 2024; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (540 records through May 2024; all below 3.0 ppt MRL).
- **PFNA (PFAS)**: Not detected in EPA UCMR 5 sampling (540 records through May 2024; all below 4.0 ppt MRL).

## New York City (NYC Department of Environmental Protection (NYC DEP), 2025)

PWSID `NY7003493` · ~8,271,000 people · Protected upstate surface reservoirs (Catskill/Delaware unfiltered watershed & Croton Filtration Plant). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/NY7003493/JSON)

Serving 8.27 million residents from protected mountain watersheds that test non-detect for PFAS across 480 UCMR 5 records, NYC's primary tap-water risk is legacy lead plumbing: 90th-percentile tap lead sits at 10.0 ppb (Dec 2024; 11.0 ppb in 2022–2023) — 2x the Dutch 5 ppb cap and right on EPA's upcoming 2027 10 ppb LCRI action level.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 10 ppb (range 10–11), EPA SDWIS LCR 90th percentile (10.0 ppb in Dec 2024; 11.0 ppb in Dec 2023 and Dec 2022) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| PFNA (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA's current 15 ppb action level, but sits right at EPA's Nov 2027 10 ppb LCRI threshold and doubles the Netherlands' 5 ppb legal cap due to legacy lead service lines.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (480 records through Jan 2025; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (480 records through Jan 2025; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (480 records through Jan 2025; all below 3.0 ppt MRL).
- **PFNA (PFAS)**: Not detected in EPA UCMR 5 sampling (480 records through Jan 2025; all below 4.0 ppt MRL).

## Suffolk County (Long Island) (Suffolk County Water Authority (SCWA), 2025)

PWSID `NY5110526` · ~1,100,000 people · Sole-source groundwater (Long Island Upper Glacial, Magothy, and Lloyd aquifers — >600 wells). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

America's largest groundwater supplier keeps tap lead very low at 1.25 ppb, but across 14,418 EPA UCMR 5 samples its sole-source Long Island wells recorded peaks of 17.4 ppt PFOS, 10.8 ppt PFHxS, 6.5 ppt PFOA, and 5.7 ppt PFNA — exceeding federal 4/10 ppt limits and NYSDOH's 10 ppt PFOS rule at peak wellheads.

**Summary:** 3 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.25 ppb (range 1.25–2.32), EPA SDWIS LCR 90th percentile (1.25 ppb in 2025–2027 cycle; 1.27 ppb in 2025; down from 2.32 ppb in 2024) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 6.5 ppt (range 0–6.5), EPA UCMR 5 July 2026 archive entry-point peak (Mar 2023; 14,418 total SCWA records) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 17.4 ppt (range 0–17.4), EPA UCMR 5 July 2026 archive entry-point peak (Nov 2023; alongside 43.5 ppt PFHxA, 39.4 ppt PFPeA, 23.6 ppt 6:2 FTS) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 10.8 ppt (range 0–10.8), EPA UCMR 5 July 2026 archive entry-point peak (Feb 2023) | 10 ppt | 10 ppt | **fails legal limit** |
| PFNA (PFAS) | 5.7 ppt (range 0–5.7), EPA UCMR 5 July 2026 archive entry-point peak (Jul 2023) | 10 ppt | 10 ppt | passes both |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2020-07-01** (Phase II IOC Rule (Rule 333) · Asbestos (Fibers >10 um)): EPA SDWIS health-based Asbestos MCL violation at 26.62 million fibers/L (MFL) vs. EPA's 7.0 MFL legal limit (code 1094) recorded in Jul 2020. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/NY5110526/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: Passes EPA and Dutch tap-lead caps; well-protected corrosion control across Long Island distribution mains.
- **PFOA (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOA MCL (effective 2029) while staying under NYSDOH's 2020 10 ppt state MCL.
- **PFOS (PFAS)**: Over 4x EPA's 4.0 ppt federal PFOS MCL and exceeds NYSDOH's 10.0 ppt state MCL at peak wellhead, driving major GAC/AOP wellhead retrofits.
- **PFHxS (PFAS)**: Exceeds EPA's 10.0 ppt federal PFHxS MCL (effective 2029).
- **PFNA (PFAS)**: Below EPA's 10.0 ppt PFNA MCL individually, contributing to a 40.4 ppt combined sum-of-4-PFAS peak across wellheads (20x Denmark's 2 ppt cap).

## Rockland County (Veolia NY) (Veolia Water New York, 2026)

PWSID `NY4303673` · ~270,000 people · Surface water (Lake DeForest Reservoir) & Rockland County groundwater wells. [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Serving 270k suburban Rockland County residents with 3.0 ppb tap lead, Veolia Water NY logged 16 health-based state PFAS MCL violations in EPA SDWIS from Oct 2023 through Apr 2026 — including 15.5 ppt PFOS (Jul 2025) and repeated 10.1–12.6 ppt PFOA exceedances (10.8 ppt in Apr 2026) under NYSDOH's 10 ppt rule, alongside 14.0 ppt PFOA, 6.2 ppt PFHxS, and 5.4 ppt PFNA in EPA UCMR 5.

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 3 ppb, EPA SDWIS LCR 90th percentile (3.0 ppb across Dec 2023, Jun 2025, and Jun 2026 cycles) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 14 ppt (range 0–14), EPA UCMR 5 entry-point peak (14.0 ppt, May 2023; 2,193 records) + EPA SDWIS active state MCL violations of 10.4–11.3 ppt (Oct 2025–Apr 2026, code 2806) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 15.5 ppt (range 0–15.5), EPA SDWIS state PFOS MCL violation (15.5 ppt, Jul 2025, code 2805; 6.8 ppt in 2023 UCMR 5) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 6.2 ppt (range 0–6.2), EPA UCMR 5 July 2026 archive entry-point peak (May 2023) | 10 ppt | 10 ppt | passes both |
| PFNA (PFAS) | 5.4 ppt (range 0–5.4), EPA UCMR 5 July 2026 archive entry-point peak (Dec 2023) | 10 ppt | 10 ppt | passes both |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2026-04-01** (NYSDOH PFAS Rule (Rule 500) · PFOA): Two EPA SDWIS health-based state PFOA MCL violations at 10.8 ppt and 10.7 ppt (vs. NYSDOH's 10.0 ppt MCL and EPA's 4.0 ppt 2029 MCL), extending a 16-violation streak from Oct 2023 through Apr 2026. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/NY4303673/IS_HEALTH_BASED_IND/Y/JSON)
- **2025-07-01** (NYSDOH PFAS Rule (Rule 500) · PFOS & PFOA): EPA SDWIS health-based state MCL violations of 15.5 ppt PFOS (code 2805) and 12.6 ppt / 10.8 ppt PFOA (code 2806) recorded in Jul 2025. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/NY4303673/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: Passes EPA and Dutch tap-lead limits.
- **PFOA (PFAS)**: 3.5x EPA's 4.0 ppt federal PFOA MCL and actively breaching NYSDOH's binding 10.0 ppt state PFOA MCL across four compliance quarters into April 2026.
- **PFOS (PFAS)**: Nearly 4x EPA's 4.0 ppt federal PFOS MCL (effective 2029) and breached NYSDOH's binding 10.0 ppt state PFOS MCL in Jul 2025.
- **PFHxS (PFAS)**: Below EPA's 10.0 ppt PFHxS MCL, contributing to a 32.4 ppt combined sum-of-4-PFAS peak (16x Denmark's 2 ppt cap).
- **PFNA (PFAS)**: Below EPA's 10.0 ppt PFNA MCL individually, adding to multi-compound PFAS exposure.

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
  - NYSDOH enacted a binding 10 ppt state PFOA MCL in August 2020, while EPA finalized a stricter 4 ppt federal MCL (effective 2029) against a 0 ppt health goal.
  - Legal (EPA MCL, effective 2029 (NYSDOH enforces 10 ppt now)): 4 ppt. NYSDOH's binding 10.0 ppt state PFOA MCL took effect Aug 2020 (and triggered active violations at Veolia NY in 2025–2026); EPA's 4.0 ppt MCL takes effect in 2029. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFOS (PFAS)** (`pfos`)
  - NYSDOH enacted a binding 10 ppt state PFOS MCL in August 2020, while EPA finalized a stricter 4 ppt federal MCL (effective 2029) against a 0 ppt health goal.
  - Legal (EPA MCL, effective 2029 (NYSDOH enforces 10 ppt now)): 4 ppt. NYSDOH's binding 10.0 ppt state PFOS MCL took effect Aug 2020; EPA's 4.0 ppt MCL takes effect in 2029. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFHxS (PFAS)** (`pfhxs`)
  - EPA finalized a 10 ppt MCL and MCLG in 2024 (reconsideration announced May 2025); Suffolk County Water Authority hit 10.8 ppt PFHxS in UCMR 5.
  - Legal (EPA MCL, effective 2029): 10 ppt. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 10 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFNA (PFAS)** (`pfna`)
  - EPA finalized a 10 ppt PFNA MCL and MCLG in 2024 (reconsideration announced May 2025); both Suffolk County and Veolia NY detected PFNA above 5 ppt in UCMR 5.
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

**1,4-Dioxane (NY State MCL)** (`dioxane_14`)
  - New York enforces the nation's first and only binding drinking-water MCL for 1,4-dioxane (1.0 ppb, effective Aug 2020; EPA has no federal MCL), targeting widespread Long Island industrial-solvent plumes against EPA's 0.35 ppb 1-in-10^6 cancer reference.
  - Legal (NYSDOH MCL (eff. Aug 2020)): 1 ppb. [source](https://www.health.ny.gov/environmental/water/drinking/14dioxane/)
  - Health (EPA 10^-6 cancer risk reference): 0.35 ppb. [source](https://www.epa.gov/assessing-and-managing-chemicals-under-tsca/risk-evaluation-14-dioxane)
