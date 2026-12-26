# Vermont drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Vermont state health/environmental agency guidance values) are based on health alone.

**13 hazards tracked: 1 has no legal limit at all, 7 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (VT city must meet) | Health bar | Gap |
|---|---|---|---|
| Lead | 15 ppb (EPA Action Level, 90th pct) | 0 ppb (EPA health goal (MCLG)) | **legal allows 15 ppb**, health goal is 0 |
| Copper | 1,300 ppb (EPA Action Level, 90th pct) | 1,300 ppb (EPA health goal (MCLG)) | same bar |
| PFOA (PFAS) | 4 ppt (EPA MCL (2029); VT DEC 20 ppt PFAS5 active now) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFOS (PFAS) | 4 ppt (EPA MCL (2029); VT DEC 20 ppt PFAS5 active now) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFHxS (PFAS) | 10 ppt (EPA MCL, effective 2029) | 10 ppt (EPA health goal (MCLG)) | same bar |
| Arsenic | 10 ppb (EPA MCL) | 0 ppb (EPA health goal (MCLG)) | **legal allows 10 ppb**, health goal is 0 |
| Nitrate (as N) | 10 ppm (EPA MCL) | 10 ppm (EPA health goal (MCLG)) | same bar |
| Manganese | none (unregulated) | 300 ppb (EPA lifetime health advisory) | **no legal limit** |
| Combined Radium (226 + 228) | 5 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 5 pCi/L**, health goal is 0 |
| Gross Alpha Particle Activity | 15 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 15 pCi/L**, health goal is 0 |
| Total Trihalomethanes (TTHM) | 80 ppb (EPA MCL (LRAA)) | No single group MCLG; individual THM compounds carry EPA MCLGs down to 0 ppb. | group limit (individual goals down to 0) |
| Haloacetic Acids (HAA5) | 60 ppb (EPA MCL (LRAA)) | No single group MCLG; dichloroacetic acid carries an EPA MCLG of 0 ppb. | group limit (individual goals down to 0) |
| Sum of 5 PFAS (VT State MCL) | 20 ppt (VT DEC MCL (sum of 5 PFAS)) | 0 ppt (EPA health goal (PFOA/PFOS MCLG)) | **legal allows 20 ppt**, health goal is 0 |

## Burlington, South Burlington, Rutland, Barre & Bennington vs. global best-in-class

| Dimension | Burlington now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| 37.8% of Vermonters (244k) on unregulated private wells & $6,050/person ($3.9B) 20-year capital backlog | Burlington, South Burlington, Rutland, Barre & Bennington: non-detect regulated PFAS and 0.0-1.4 ppb lead (2024-2026); statewide home use 164 L/day | 243,796 Vermonters (37.8%) draw from unregulated bedrock private wells (radon, arsenic, uranium & legacy Bennington PFOA plumes); $6,050/resident backlog across 377 small systems | **National aquifer mapping, 2.0 ppt legal PFAS cap & 97 L/day home use** (Denmark) | Vermont pioneered an early 20 ppt sum-of-5-PFAS state MCL and holds U.S.-leading low water use (164 L/day), yet 37.8% of residents remain outside SDWA testing and small rural towns face a $6,050/person infrastructure bill. [source](https://doi.org/10.5066/F7TB15V5) |
| 377 tiny community systems (9 health violators) & historic Bennington tap lead (13.2 ppb in 2023 -> 1.2 ppb in 2026) | Burlington: 1.4 ppb lead (2024); South Burlington, Rutland & Barre: 0.0 ppb lead; Bennington: dropped from 13.2 ppb (2023) to 1.2 ppb (2026) | 9 of 404 active VT CWS (1,121 residents) with 3-year health violations & 4 EPA Serious Violators across 1,253 tiny rural systems | **5.0 ppb legal lead cap & 99.83% compliance across 10 consolidated regional utilities** (Netherlands) | Most Vermont towns serve fewer than 2,000 people across mountainous valleys vulnerable to catastrophic flooding (July 2023 & 2024), multiplying per-capita capital costs to $6,050/resident. [source](https://www.epa.gov/system/files/other-files/2023-09/7th%20DWINSA%20Total%20Need.xlsx) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Barre | Bennington | Burlington | Rutland | South Burlington (Champlain Water District) |
|---|---|---|---|---|---|
| Lead | ok | **fails health** | **fails health** | ok | ok |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | — | — | — | — |
| PFOS (PFAS) | — | — | — | — | — |
| PFHxS (PFAS) | — | — | — | — | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |
| Sum of 5 PFAS (VT State MCL) | — | — | — | — | — |

## Barre (City of Barre Water System, 2024)

PWSID `VT0005254` · ~14,000 people · Surface water (Dix Reservoir / Jail Branch watershed). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/VT0005254/JSON)

Central Vermont regional hub (14k residents) heavily impacted by the catastrophic July 2023 and July 2024 floods. Despite severe storm-resilience pressures, EPA SDWIS records 0 health-based violations since 2020 and 0.0 ppb 90th-percentile tap lead (2024, down from 1.4 ppb in 2021), while EPA UCMR 5 recorded non-detect regulated PFAS through July 2024.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2024-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0 mg/L (non-detect 90th percentile) in EPA SDWIS (down from 1.4 ppb in 2021); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2024.

## Bennington (Town of Bennington Water Department, 2026)

PWSID `VT0005016` · ~13,250 people · Surface water & spring (Bolles Brook & Morgan Spring). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/VT0005016/JSON)

Southwestern Vermont hub (13.3k residents) whose surrounding private wells suffered the historic ChemFab/Saint-Gobain PFOA crisis (leading to public water-main extensions and Vermont's 20 ppt sum-of-5-PFAS MCL). Municipal tap water recorded non-detect PFAS in UCMR 5 and dropped from 13.2 ppb tap lead (2023) and 10.2 ppb (2020) down to 1.2 ppb in 2026, with 0 SDWIS health violations since 2020.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.2 ppb, 90th percentile (EPA SDWIS LCR, period ending 2026-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0012 mg/L (1.2 ppb) 90th-percentile tap lead in EPA SDWIS — sharp drop from 13.2 ppb in 2023 and 10.2 ppb in 2020; now meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits in the municipal surface-water system through July 2023 (contrasting with legacy PFOA contamination in surrounding rural private wells).
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through July 2023.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through July 2023.

## Burlington (Burlington Department of Public Works — Water Resources, 2024)

PWSID `VT0005053` · ~42,000 people · Surface water (Lake Champlain). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/VT0005053/JSON)

Vermont's largest municipal water utility (42k residents supplied from Lake Champlain). EPA SDWIS records 0 health-based violations since 2020 and 1.4 ppb 90th-percentile tap lead (2024, down from 2.1 ppb in 2021 and 2.7 ppb in 2018), while EPA UCMR 5 recorded non-detect regulated PFAS through July 2024.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.4 ppb, 90th percentile (EPA SDWIS LCR, period ending 2024-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0014 mg/L (1.4 ppb) 90th-percentile tap lead in EPA SDWIS (down from 2.1 ppb in 2021 and 2.7 ppb in 2018); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2024.

## Rutland (City of Rutland Department of Public Works, 2025)

PWSID `VT0005229` · ~18,500 people · Surface water (Mendon Brook & East Creek watershed). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/VT0005229/JSON)

Central-western Vermont's largest municipal system (18.5k residents). EPA SDWIS records 0 health-based violations since 2020 and 0.0 ppb 90th-percentile tap lead across three consecutive triennial cycles (2019, 2022, 2025), while EPA UCMR 5 recorded non-detect regulated PFAS through June 2024.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0 mg/L (non-detect 90th percentile) across 2019, 2022, and 2025 EPA SDWIS cycles; meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through June 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through June 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through June 2024.

## South Burlington (Champlain Water District) (South Burlington Water Department (supplied by Champlain Water District), 2024)

PWSID `VT0005091` · ~19,500 people · Purchased surface water (Lake Champlain via Champlain Water District regional plant). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/VT0005091/JSON)

Vermont's second-largest city system (19.5k residents), supplied wholesale by the multi-municipality Champlain Water District — Vermont's strongest model of regional water consolidation. EPA SDWIS records 0 health-based violations since 2020 and 0.0 ppb 90th-percentile tap lead, while EPA UCMR 5 recorded non-detect regulated PFAS.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, 2025-2027 compliance period) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0 mg/L (non-detect 90th percentile) in EPA SDWIS; meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Apr 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Apr 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Apr 2024.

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
  - Vermont enacted a binding 20 ppt sum-of-5 PFAS state MCL in 2020 ahead of EPA, now superseded downward by EPA's 4 ppt federal PFOA limit (effective 2029) against a 0 ppt health goal.
  - Legal (EPA MCL (2029); VT DEC 20 ppt PFAS5 active now): 4 ppt. [source](https://dec.vermont.gov/water/drinking-water/water-quality-monitoring/pfas)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFOS (PFAS)** (`pfos`)
  - Vermont's 20 ppt sum-of-5 PFAS state MCL is active today, dropping to EPA's stricter 4 ppt individual PFOS limit in 2029 against a 0 ppt health goal.
  - Legal (EPA MCL (2029); VT DEC 20 ppt PFAS5 active now): 4 ppt. [source](https://dec.vermont.gov/water/drinking-water/water-quality-monitoring/pfas)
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

**Sum of 5 PFAS (VT State MCL)** (`pfas5_vt`)
  - Vermont enacted a pioneering 20 ppt combined MCL for five PFAS compounds (PFOA, PFOS, PFHxS, PFHpA, PFNA) in 2020 ahead of EPA's 2024 federal 4 ppt individual PFOA/PFOS rules.
  - Legal (VT DEC MCL (sum of 5 PFAS)): 20 ppt. [source](https://dec.vermont.gov/water/drinking-water/water-quality-monitoring/pfas)
  - Health (EPA health goal (PFOA/PFOS MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
