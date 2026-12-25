# Oklahoma drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Oklahoma state health/environmental agency guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (OK city must meet) | Health bar | Gap |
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

## Oklahoma City, Tulsa, Broken Arrow, Norman & Stillwater vs. global best-in-class

| Dimension | Oklahoma City now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| Broken Arrow 51.3 ppt PFOS (12.8x EPA MCL) & 367k Oklahomans across 13 utilities over federal PFAS limits | Oklahoma City & Tulsa: non-detect regulated PFAS; statewide: 367,204 residents (12.1% of tested pop) across 13 utilities > EPA 4 ppt | Broken Arrow (116k, Verdigris River): 51.3 ppt PFOS & 15.2 ppt PFHxS; Stillwater (53k): 8.6 ppt PFOS; Wagoner Co. RWDs #4/#5: 29.5-34.0 ppt PFOS | **2.0 ppt legal PFAS limit & 97 L/day home water use** (Denmark) | Verdigris River basin and industrial/military PFAS plumes push Broken Arrow to 12.8x the federal PFOS MCL and contaminate 12 other Oklahoma utilities, while household use averages 263 L/day. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |
| 101 health-violating utilities (11.2% of CWS) & 46 EPA Serious Violators across 885 fragmented systems | Oklahoma City (0.0 ppb lead) & Tulsa (1.53 ppb lead): 0 SDWIS health violations since 2020 | 101 of 901 active CWS (11.2%, 102,629 residents) with 3-year health violations & 46 EPA Serious Violators; Stillwater recorded 6 health violations (2021-2023) | **99.83% tap compliance across 10 consolidated regional public utilities** (Netherlands) | Oklahoma's 885 separate towns and rural water districts generate one of the nation's highest small-system health-violation rates (11.2% failing CWS) alongside a $13.1B 20-year backlog. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=OK&p_systyp=CWS&p_act=Y) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Broken Arrow | Norman | Oklahoma City | Stillwater | Tulsa |
|---|---|---|---|---|---|
| Lead | ok | ok | ok | **fails health** | **fails health** |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | — | — | — | — |
| PFOS (PFAS) | **FAILS LEGAL** | — | — | **FAILS LEGAL** | — |
| PFHxS (PFAS) | **FAILS LEGAL** | — | — | ok | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Broken Arrow (Broken Arrow Municipal Authority, 2026)

PWSID `OK1021508` · ~116,330 people · Surface water (Verdigris River — Verdigris River WTP). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Oklahoma's third-largest municipal utility (116k residents in the Tulsa metro) and the state's largest PFAS hotspot: EPA UCMR 5 entry-point samples from the Verdigris River plant hit 51.3 ppt PFOS (12.8x EPA's 4 ppt MCL) and 15.2 ppt PFHxS (above EPA's 10 ppt MCL). Tap lead is 0.0 ppb (2026) with 0 SDWIS health violations since 2020.

**Summary:** 2 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2026-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | 51.3 ppt, EPA UCMR 5 peak entry-point sample (through Dec 2023) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 15.2 ppt, EPA UCMR 5 peak entry-point sample (through Dec 2023) | 10 ppt | 10 ppt | **fails legal limit** |

### City notes
- **Lead**: 0.0 mg/L (non-detect 90th percentile) in EPA SDWIS (down from 2.0 ppb in 2025); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Dec 2023 (4.5 ppt PFBS also detected).
- **PFOS (PFAS)**: 51.3 ppt PFOS peak in EPA UCMR 5 — 12.8x EPA's 4 ppt MCL (effective 2029) and 25x Denmark's 2 ppt sum-of-4-PFAS legal cap.
- **PFHxS (PFAS)**: 15.2 ppt PFHxS peak in EPA UCMR 5 — exceeds EPA's 10 ppt PFHxS MCL and MCLG.

## Norman (Norman Utilities Authority, 2026)

PWSID `OK1020801` · ~104,868 people · Surface water & groundwater (Lake Thunderbird, Garber-Wellington Aquifer & OKC supplemental). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/OK1020801/JSON)

Serves 105k residents south of Oklahoma City from Lake Thunderbird and Garber-Wellington groundwater wells. EPA SDWIS records 0.0 ppb 90th-percentile tap lead (2026, 0.55 ppb in 2025) and one Oct 2024 LCRR health-based violation (code 2E/351), while EPA UCMR 5 detected trace PFBS (3.0 ppt) with non-detect PFOA, PFOS, and PFHxS.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2026-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2024-10-17** (Lead & Copper Rule Revisions (Rule 351) · Lead & Copper Rule Treatment Technique): EPA SDWIS health-based LCRR violation (code 2E/5200) recorded in October 2024. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/OK1020801/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0.0 mg/L (non-detect 90th percentile) in EPA SDWIS (0.55 ppb in 2025); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Apr 2024 (trace 3.0 ppt PFBS detected).
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Apr 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through Apr 2024.

## Oklahoma City (Oklahoma City Utilities Department, 2025)

PWSID `OK1020902` · ~644,000 people · Surface water (Lakes Hefner, Overholser, Atoka, Stanley Draper & McGee Creek). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/OK1020902/JSON)

Oklahoma's largest municipal water utility (644k residents served via multi-reservoir pipelines across central and southeastern Oklahoma). EPA SDWIS records 0 health-based violations since 2020 and 0.0 ppb 90th-percentile tap lead (2025, down from 4.1 ppb in 2024), while EPA UCMR 5 recorded non-detect regulated PFAS.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0 mg/L (non-detect 90th percentile) in EPA SDWIS (down from 4.1 ppb in 2024); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Oct 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Oct 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Oct 2024.

## Stillwater (Stillwater Utilities Authority, 2026)

PWSID `OK1021220` · ~53,000 people · Surface water (Kaw Lake via 35-mile pipeline). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Serves 53k residents in north-central Oklahoma from Kaw Lake. EPA UCMR 5 detected 8.6 ppt PFOS (2.15x EPA's 4 ppt MCL) and 6.4 ppt PFHxS through Sept 2024; EPA SDWIS records 2.6 ppb tap lead (2026) alongside six health-based Treatment Technique violations in 2021-2023 (four Stage 1 DBP precursor/TOC violations plus two Feb 2023 Surface Water Treatment Rule violations).

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2.6 ppb, 90th percentile (EPA SDWIS LCR, period ending 2026-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | 8.6 ppt, EPA UCMR 5 peak entry-point sample (through Sept 2024) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 6.4 ppt, EPA UCMR 5 peak entry-point sample (through Sept 2024) | 10 ppt | 10 ppt | passes both |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2023-02-01** (SWTR & Stage 1 DBP (Rules 121 / 210) · Surface Water Treatment & TOC Precursors): Six EPA SDWIS health-based Treatment Technique violations recorded across 2021-2023 (four DBP precursor/TOC violations plus two Feb 2023 SWTR violations). [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/OK1021220/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0.0026 mg/L (2.6 ppb) 90th-percentile tap lead in EPA SDWIS (up slightly from 2.1 ppb in 2025); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Sept 2024 (3.0 ppt PFBS also detected).
- **PFOS (PFAS)**: 8.6 ppt PFOS peak in EPA UCMR 5 — 2.15x EPA's 4 ppt MCL (effective 2029) and 4.3x Denmark's 2 ppt sum-of-4-PFAS legal cap.
- **PFHxS (PFAS)**: 6.4 ppt PFHxS peak in EPA UCMR 5 — below EPA's 10 ppt MCL, but combined with 8.6 ppt PFOS pushes sum-of-4 PFAS to 15.0 ppt (7.5x Denmark's 2 ppt legal cap).

## Tulsa (City of Tulsa Water and Sewer Department, 2026)

PWSID `OK1020418` · ~413,000 people · Surface water (Lakes Spavinaw, Eucha & Oologah — Mohawk & A.B. Jewell WTPs). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/OK1020418/JSON)

Oklahoma's second-largest water utility (413k residents, plus wholesale regional suburbs). EPA SDWIS records 0 health-based violations since 2020 and 1.53 ppb 90th-percentile tap lead (2026, 1.2 ppb in 2025), while EPA UCMR 5 recorded non-detect regulated PFAS.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.53 ppb, 90th percentile (EPA SDWIS LCR, period ending 2026-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.00153 mg/L (1.53 ppb) 90th-percentile tap lead in EPA SDWIS (1.2 ppb in 2025); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Oct 2023.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Oct 2023.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Oct 2023.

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if Oklahoma enforces a stricter or earlier state MCL.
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
