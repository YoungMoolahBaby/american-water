# Delaware drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Delaware state health/environmental agency guidance values) are based on health alone.

**13 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (DE city must meet) | Health bar | Gap |
|---|---|---|---|
| Lead | 15 ppb (EPA Action Level, 90th pct) | 0 ppb (EPA health goal (MCLG)) | **legal allows 15 ppb**, health goal is 0 |
| Copper | 1,300 ppb (EPA Action Level, 90th pct) | 1,300 ppb (EPA health goal (MCLG)) | same bar |
| PFOA (PFAS) | 4 ppt (EPA & Delaware SB 72 MCL (4.0 ppt)) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFOS (PFAS) | 4 ppt (EPA & Delaware SB 72 MCL (4.0 ppt)) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFHxS (PFAS) | 10 ppt (EPA & Delaware SB 72 MCL (10 ppt)) | 10 ppt (EPA health goal (MCLG)) | same bar |
| PFNA (PFAS) | 10 ppt (EPA & Delaware SB 72 MCL (10 ppt)) | 10 ppt (EPA health goal (MCLG)) | same bar |
| Arsenic | 10 ppb (EPA MCL) | 0 ppb (EPA health goal (MCLG)) | **legal allows 10 ppb**, health goal is 0 |
| Nitrate (as N) | 10 ppm (EPA MCL) | 10 ppm (EPA health goal (MCLG)) | same bar |
| Manganese | none (unregulated) | 300 ppb (EPA lifetime health advisory) | **no legal limit** |
| Combined Radium (226 + 228) | 5 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 5 pCi/L**, health goal is 0 |
| Gross Alpha Particle Activity | 15 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 15 pCi/L**, health goal is 0 |
| Total Trihalomethanes (TTHM) | 80 ppb (EPA MCL (LRAA)) | No single group MCLG; individual THM compounds carry EPA MCLGs down to 0 ppb. | group limit (individual goals down to 0) |
| Haloacetic Acids (HAA5) | 60 ppb (EPA MCL (LRAA)) | No single group MCLG; dichloroacetic acid carries an EPA MCLG of 0 ppb. | group limit (individual goals down to 0) |

## Wilmington, New Castle County & Dover vs. global best-in-class

| Dimension | Wilmington now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| 77.1% of tested Delawareans (724k people) exceed EPA's 4 ppt PFAS MCLs | Wilmington: 9.9 ppt PFOA; statewide: 724,041 Delawareans (77.1% tested across 14 of 36 systems) > EPA 4 ppt | Newark: 25.3 ppt PFOA / 7.5 ppt PFOS; Veolia DE: 24.4 ppt PFOA / 11.6 ppt PFNA (pre-2025 GAC); Artesian: 23.1 ppt PFOA / 6.0 ppt PFOS / 8.9 ppt PFHxS | **2.0 ppt legal limit (sum of 4 PFAS)** (Denmark) | Industrial fluorochemical plumes and military/airport AFFF across New Castle and Sussex counties push 77.1% of Delaware's tested public-water population above EPA's 4 ppt MCLs and far past Denmark's 2 ppt sum-of-4-PFAS legal cap. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |
| 100% legacy SDWA compliance masks severe PFAS, 9,431 lead lines & 17.1% private wells | Wilmington: 0.0 ppb lead (2023); 0 active EPA SDWIS health violations statewide across 204 CWS | 9,431 projected lead/GRR lines (8.9 per 1,000 residents), 77.1% PFAS exceedance, and 181,640 residents on unregulated private wells | **5.0 ppb lead cap & >99.9% public hookup (Netherlands); 97 L/day home use (Denmark)** (Netherlands & Denmark) | Delaware logs zero federal SDWIS health violations yet has one of the highest PFAS exceedance shares in the U.S. alongside 303 L/day home water use—showing why legacy federal compliance falls short of global best-in-class. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=DE&p_systyp=CWS&p_act=Y) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Artesian Water (New Castle County) | Dover | Newark, DE | Veolia Water Delaware (New Castle County) | Wilmington |
|---|---|---|---|---|---|
| Lead | **fails health** | **fails health** | **fails health** | **fails health** | ok |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | **FAILS LEGAL** | — | **FAILS LEGAL** | **FAILS LEGAL** | **FAILS LEGAL** |
| PFOS (PFAS) | **FAILS LEGAL** | — | **FAILS LEGAL** | — | — |
| PFHxS (PFAS) | ok | — | ok | — | — |
| PFNA (PFAS) | — | — | — | **FAILS LEGAL** | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | ok | ok | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Artesian Water (New Castle County) (Artesian Water Company (PSC-regulated IOU), 2026)

PWSID `DE0000552` · ~231,114 people · Purchased surface water & regional groundwater (New Castle County wellfields + interconnections). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Delaware's largest water utility (231k residents — over 21% of the state). EPA SDWIS records 0 active 3-yr primary health violations and 1.0 ppb lead (2026), while EPA UCMR 5 through Aug 2024 peaked at 23.1 ppt PFOA (5.8x EPA's 4 ppt MCL), 6.0 ppt PFOS, and 8.9 ppt PFHxS (plus 8.7 ppt PFBS).

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1 ppb, 90th percentile (EPA SDWIS LCR, period ending 2026-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 23.1 ppt (range 0–23.1), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 6 ppt (range 0–6), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 8.9 ppt (range 0–8.9), UCMR 5 max entry-point detection (EPA July 2026 archive) | 10 ppt | 10 ppt | passes both |
| PFNA (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| Manganese | 78 ppb, EPA SDWIS Delaware state manganese exceedance (May 2020 = 0.078 mg/L / 78 ppb vs. 50 ppb state SMCL) | unregulated | 300 ppb | passes both |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2020-05-19** (State Primary/Secondary Rule (Rule 500) · Manganese (State Standard)): EPA SDWIS health-based single-sample MCL exceedance (code 01) recorded on 2020-05-19 (peak recorded value 0.078 MG/L). [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/DE0000552/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0.001 mg/L (1.0 ppb) 90th-percentile tap lead in EPA SDWIS (unchanged from 1.0 ppb in 2023); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Max entry-point PFOA of 23.1 ppt is 5.8x EPA's and Delaware SB 72's 4.0 ppt MCL.
- **PFOS (PFAS)**: Max entry-point PFOS of 6.0 ppt exceeds EPA's and Delaware SB 72's 4.0 ppt MCL (plus 8.7 ppt PFBS detected in UCMR 5).
- **PFHxS (PFAS)**: Max entry-point PFHxS of 8.9 ppt sits just under EPA's 10.0 ppt individual MCL while contributing to EPA's PFAS Hazard Index.
- **PFNA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2024.
- **Manganese**: Exceeded Delaware's 50 ppb state manganese standard in May 2020 (below EPA's 300 ppb health advisory and 100 ppb infant guidance).

## Dover (City of Dover Department of Public Works — Water Division, 2026)

PWSID `DE0000571` · ~39,491 people · Groundwater (deep confined Piney Point, Cheswold & Columbia coastal-plain aquifers). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/DE0000571/JSON)

Delaware's state capital (39.5k residents in Kent County). Deep confined coastal-plain aquifers deliver non-detect regulated PFAS across EPA UCMR 5 through Sept 2024 and 2.0 ppb lead (2026) with 0 active primary health violations (1 Feb 2023 state secondary manganese tracking entry)—a stark contrast to New Castle County's surface-water PFAS plumes.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2 ppb, 90th percentile (EPA SDWIS LCR, period ending 2026-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| PFNA (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| Manganese | 100 ppb, EPA SDWIS Delaware state manganese exceedance (Feb 2023 = 0.100 mg/L / 100 ppb vs. 50 ppb state SMCL) | unregulated | 300 ppb | passes both |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2023-02-02** (State Primary/Secondary Rule (Rule 500) · Manganese (State Standard)): EPA SDWIS health-based single-sample MCL exceedance (code 01) recorded on 2023-02-02 (peak recorded value 0.1 MG/L). [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/DE0000571/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0.002 mg/L (2.0 ppb) 90th-percentile tap lead in EPA SDWIS (unchanged from 2.0 ppb in 2024); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2024.
- **PFNA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2024.
- **Manganese**: Exceeded Delaware's 50 ppb state manganese standard in Feb 2023 and reached the 100 ppb infant health benchmark.

## Newark, DE (City of Newark Water & Wastewater Department, 2024)

PWSID `DE0000630` · ~40,000 people · Surface water & groundwater (White Clay Creek + Newark South Well Field). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Municipal system serving 40k residents including the University of Delaware. EPA SDWIS records 0 health-based violations since 2020 and 1.0 ppb lead (2024), while EPA UCMR 5 peaked at 25.3 ppt PFOA (6.3x EPA's 4 ppt MCL), 7.5 ppt PFOS, and 5.5 ppt PFHxS (plus 6.6 ppt PFBS) despite GAC installation at its South Well Field.

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1 ppb, 90th percentile (EPA SDWIS LCR, period ending 2024-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 25.3 ppt (range 0–25.3), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 7.5 ppt (range 0–7.5), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 5.5 ppt (range 0–5.5), UCMR 5 max entry-point detection (EPA July 2026 archive) | 10 ppt | 10 ppt | passes both |
| PFNA (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.001 mg/L (1.0 ppb) 90th-percentile tap lead in EPA SDWIS across consecutive 2021 and 2024 compliance periods.
- **PFOA (PFAS)**: Max entry-point PFOA of 25.3 ppt is 6.3x EPA's and Delaware SB 72's 4.0 ppt MCL.
- **PFOS (PFAS)**: Max entry-point PFOS of 7.5 ppt is nearly 2x EPA's 4.0 ppt MCL (plus 6.6 ppt PFBS detected in UCMR 5).
- **PFHxS (PFAS)**: Max entry-point PFHxS of 5.5 ppt sits below EPA's 10.0 ppt individual MCL while contributing to EPA's PFAS Hazard Index.
- **PFNA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2023.

## Veolia Water Delaware (New Castle County) (Veolia Water Delaware, Inc. (PSC-regulated IOU), 2023)

PWSID `DE0000564` · ~100,495 people · Surface water & purchased surface water (Red Clay, White Clay & Christina Creeks via Stanton WTP). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Serves 100k+ New Castle County residents. EPA SDWIS records 0 health-based violations since 2020 and 2.0 ppb lead (2023), while May 2023 EPA UCMR 5 peaked at 24.4 ppt PFOA (6.1x EPA's 4 ppt MCL) and 11.6 ppt PFNA (above EPA's 10 ppt MCL; plus 3.7 ppt PFBS). In June 2025, Veolia commissioned a $35M Granular Activated Carbon (GAC) PFAS facility at its Stanton Water Treatment Plant to scrub Red Clay Creek inflows.

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2 ppb, 90th percentile (EPA SDWIS LCR, period ending 2023-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 24.4 ppt (range 0–24.4), UCMR 5 max entry-point detection (EPA July 2026 archive; pre-June 2025 Stanton GAC) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| PFNA (PFAS) | 11.6 ppt (range 0–11.6), UCMR 5 max entry-point detection (EPA July 2026 archive; pre-June 2025 Stanton GAC) | 10 ppt | 10 ppt | **fails legal limit** |

### City notes
- **Lead**: 0.002 mg/L (2.0 ppb) 90th-percentile tap lead in EPA SDWIS (down from 4.0 ppb in 2020).
- **PFOA (PFAS)**: May 2023 UCMR 5 entry-point peak of 24.4 ppt PFOA (6.1x EPA's 4.0 ppt MCL) preceded Veolia's $35M Stanton WTP GAC PFAS filtration commissioning in June 2025.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across May 2023 UCMR 5 sampling (3.7 ppt PFBS detected).
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across May 2023 UCMR 5 sampling.
- **PFNA (PFAS)**: May 2023 UCMR 5 entry-point peak of 11.6 ppt PFNA breached EPA's and Delaware SB 72's 10.0 ppt MCL prior to Veolia's June 2025 Stanton GAC commissioning.

## Wilmington (City of Wilmington Department of Public Works — Water Division, 2023)

PWSID `DE0000663` · ~107,976 people · Surface water (Brandywine Creek & Hoopes Reservoir). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Delaware's largest city municipal utility (108k residents across Wilmington and northern New Castle County). EPA SDWIS records 0 health-based violations since 2020 and 0.0 ppb lead (2023, down from 2.2 ppb in 2020 and 5.6 ppb in 2017), while EPA UCMR 5 peaked at 9.9 ppt PFOA (2.5x EPA's 4 ppt MCL) plus 3.6 ppt PFBS.

**Summary:** 1 legal failure, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2023-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | 9.9 ppt (range 0–9.9), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| PFNA (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0 mg/L (0.0 ppb) 90th-percentile tap lead in EPA SDWIS (down from 2.2 ppb in 2020 and 5.6 ppb in 2017).
- **PFOA (PFAS)**: Max entry-point PFOA of 9.9 ppt is 2.5x EPA's and Delaware SB 72's 4.0 ppt MCL (plus 3.6 ppt PFBS detected in UCMR 5).
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2023.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2023.
- **PFNA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2023.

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
  - EPA's health goal is 0 ppt while the enforceable limit is 4 ppt; Delaware's 2025 Forever Chemicals Mandatory Reporting Act (SB 72, 16 Del. C. § 3002R) codified the 4 ppt limit and mandatory public reporting into state law.
  - Legal (EPA & Delaware SB 72 MCL (4.0 ppt)): 4 ppt. Delaware SB 72 (2025) codifies EPA's 4.0 ppt PFOA/PFOS limits and mandates public PFAS reporting via the DPH Office of Drinking Water. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFOS (PFAS)** (`pfos`)
  - EPA's health goal is 0 ppt while the federal and Delaware SB 72 enforceable limit is 4 ppt.
  - Legal (EPA & Delaware SB 72 MCL (4.0 ppt)): 4 ppt. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFHxS (PFAS)** (`pfhxs`)
  - EPA finalized a 10 ppt MCL and MCLG in 2024 (reconsideration announced May 2025), and Delaware SB 72 (2025) codified the 10 ppt limit into state law.
  - Legal (EPA & Delaware SB 72 MCL (10 ppt)): 10 ppt. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 10 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFNA (PFAS)** (`pfna`)
  - EPA finalized a 10 ppt MCL and MCLG in 2024 and Delaware SB 72 (2025) codified 10 ppt into state law; Veolia Water Delaware peaked at 11.6 ppt PFNA in UCMR 5 prior to commissioning its June 2025 Stanton GAC facility.
  - Legal (EPA & Delaware SB 72 MCL (10 ppt)): 10 ppt. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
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
