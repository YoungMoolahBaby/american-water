# Pennsylvania drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Pennsylvania Department of Environmental Protection (PA DEP) guidance values) are based on health alone.

**13 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (PA city must meet) | Health bar | Gap |
|---|---|---|---|
| Lead | 15 ppb (EPA Action Level, 90th pct) | 0 ppb (EPA health goal (MCLG)) | **legal allows 15 ppb**, health goal is 0 |
| Copper | 1,300 ppb (EPA Action Level, 90th pct) | 1,300 ppb (EPA health goal (MCLG)) | same bar |
| PFOA (PFAS) | 4 ppt (EPA MCL, effective 2029 (PA DEP enforces 14 ppt now)) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFOS (PFAS) | 4 ppt (EPA MCL, effective 2029 (PA DEP enforces 18 ppt now)) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFHxS (PFAS) | 10 ppt (EPA MCL, effective 2029) | 10 ppt (EPA health goal (MCLG)) | same bar |
| PFNA (PFAS) | 10 ppt (EPA MCL, effective 2029) | 10 ppt (EPA health goal (MCLG)) | same bar |
| Arsenic | 10 ppb (EPA MCL) | 0 ppb (EPA health goal (MCLG)) | **legal allows 10 ppb**, health goal is 0 |
| Nitrate (as N) | 10 ppm (EPA MCL) | 10 ppm (EPA health goal (MCLG)) | same bar |
| Manganese | none (unregulated) | 300 ppb (EPA lifetime health advisory) | **no legal limit** |
| Combined Radium (226 + 228) | 5 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 5 pCi/L**, health goal is 0 |
| Gross Alpha Particle Activity | 15 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 15 pCi/L**, health goal is 0 |
| Total Trihalomethanes (TTHM) | 80 ppb (EPA MCL (LRAA)) | No single group MCLG; individual THM compounds carry EPA MCLGs down to 0 ppb. | group limit (individual goals down to 0) |
| Haloacetic Acids (HAA5) | 60 ppb (EPA MCL (LRAA)) | No single group MCLG; dichloroacetic acid carries an EPA MCLG of 0 ppb. | group limit (individual goals down to 0) |

## Philadelphia & Pittsburgh vs. global best-in-class

| Dimension | Philadelphia now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| PFAS in southeastern PA surface & mixed water | Philadelphia: 8.1 ppt PFOA / 6.0 ppt PFOS; 4.79M PA residents (45.2% tested) > EPA 4 ppt | Aqua PA Main: 12.6 ppt PFOA / 12.0 ppt PFNA / 9.2 ppt PFOS (passes PA's 14/18 ppt rule) | **2.0 ppt legal limit (sum of 4 PFAS)** (Denmark) | Both Philadelphia and Aqua PA Main legally passed Pennsylvania's 2023 state PFAS rule (14 ppt PFOA / 18 ppt PFOS) while exceeding EPA's 2024 federal 4 ppt limits and running 7x–20x above Denmark's 2 ppt sum-of-4-PFAS cap. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |
| Legacy lead pipes & unregulated private wells | Philadelphia & PWSA: 2.0 ppb 90th pct; 264,961 PA lead/GRR lines; 3.47M on private wells | PA American Pittsburgh: 4.0 ppb lead; 3.47M rural residents (#1 in U.S.) have zero well code | **5.0 ppb legal cap; >99.9% on regulated public networks** (Netherlands) | Orthophosphate and Pittsburgh's post-2016 replacement surge cut major-city tap lead below 5 ppb, yet 264,961 lead/GRR lines remain buried and Pennsylvania has the largest unregulated private-well population in America. [source](https://doi.org/10.5066/F7TB15V5) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | SE PA Suburbs (Aqua PA Main) | Erie | Greater Pittsburgh (PA American) | Philadelphia | Pittsburgh (PWSA) |
|---|---|---|---|---|---|
| Lead | **peak > health** | **fails health** | **fails health** | **fails health** | **fails health** |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | **FAILS LEGAL** | — | — | **FAILS LEGAL** | — |
| PFOS (PFAS) | **FAILS LEGAL** | — | — | **FAILS LEGAL** | — |
| PFHxS (PFAS) | ok | — | — | — | — |
| PFNA (PFAS) | **FAILS LEGAL** | — | — | ok | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## SE PA Suburbs (Aqua PA Main) (Aqua Pennsylvania — Main System, 2025)

PWSID `PA1460073` · ~822,600 people · Surface water (Schuylkill River, Neshaminy/Perkiomen/Crum/Ridley/Chester Creeks) & suburban wells. [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Serving 823k suburban Philadelphia residents across Montgomery, Chester, Delaware, and Bucks counties, Aqua PA Main held tap lead to 0.0 ppb (2025) but posted 12.6 ppt PFOA, 12.0 ppt PFNA, 9.2 ppt PFOS, and 7.7 ppt PFHxS in EPA UCMR 5.

**Summary:** 3 legal failures, 0 pass legal but fail the health bar, 1 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb (range 0–3.91), EPA SDWIS LCR 90th percentile (0.0 ppb in Sep 2025; down from 3.4 ppb in 2022 and 3.91 ppb in 2019) | 15 ppb | 0 ppb | **peak above health bar** |
| PFOA (PFAS) | 12.6 ppt (range 0–12.6), EPA UCMR 5 July 2026 archive entry-point peak (Aug 2024; 1,500 records) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 9.2 ppt (range 0–9.2), EPA UCMR 5 July 2026 archive entry-point peak (Aug 2024) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 7.7 ppt (range 0–7.7), EPA UCMR 5 July 2026 archive entry-point peak (Sep 2024; alongside 21.8 ppt PFPeA and 17.2 ppt PFHxA) | 10 ppt | 10 ppt | passes both |
| PFNA (PFAS) | 12 ppt (range 0–12), EPA UCMR 5 July 2026 archive entry-point peak (Nov 2024) | 10 ppt | 10 ppt | **fails legal limit** |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2024-11-01** (Ground Water Rule (Rule 140) · Ground Water Rule (Deficiency / 4-Log Treatment)): EPA SDWIS health-based filtration / residual-disinfection Treatment Technique violation (code 41) recorded on 2024-11-01. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/PA1460073/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: Passes EPA and Dutch tap-lead limits; EPA SDWIS logged one Nov 2024 treatment-technique violation (code 0700 / 41).
- **PFOA (PFAS)**: Over 3x EPA's 4.0 ppt federal PFOA MCL (effective 2029), yet legally below PA DEP's 14 ppt state MCL.
- **PFOS (PFAS)**: Over 2x EPA's 4.0 ppt federal PFOS MCL (effective 2029), yet legally below PA DEP's 18 ppt state MCL.
- **PFHxS (PFAS)**: Below EPA's 10.0 ppt PFHxS MCL, contributing to elevated multi-compound PFAS exposure across suburban Philadelphia.
- **PFNA (PFAS)**: Exceeds EPA's 10.0 ppt federal PFNA MCL (effective 2029) and is 6x Denmark's 2 ppt sum-of-4-PFAS cap.

## Erie (Erie City Water Authority (Erie Water Works), 2025)

PWSID `PA6250028` · ~220,001 people · Surface water (Lake Erie offshore intakes — Sommerheim and Chestnut Plants). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/PA6250028/JSON)

Lake Erie offshore intakes deliver non-detect PFAS across 240 UCMR 5 records and 1.08 ppb tap lead (Sep 2025) with zero recent EPA health violations.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.08 ppb (range 0–1.08), EPA SDWIS LCR 90th percentile (1.08 ppb in Sep 2025 and Sep 2022; 0.0 ppb in 2019) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| PFNA (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA and Dutch tap-lead bars; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through Oct 2023; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through Oct 2023; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through Oct 2023; all below 3.0 ppt MRL).
- **PFNA (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through Oct 2023; all below 4.0 ppt MRL).

## Greater Pittsburgh (PA American) (Pennsylvania American Water — Pittsburgh District, 2025)

PWSID `PA5020039` · ~686,000 people · Surface water (Monongahela River & Allegheny River intakes). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/PA5020039/JSON)

Serving 686k Pittsburgh-area residents with zero recent EPA health violations and non-detect PFAS in UCMR 5 (only 19.6 ug/L lithium), tap lead sits at 4.0 ppb (Sep 2025) — below EPA and Dutch limits but above EPA's 0 ppb health goal.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 4 ppb (range 1–4), EPA SDWIS LCR 90th percentile (4.0 ppb in Sep 2025; 3.8 ppb in 2022; 1.0 ppb in 2019) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| PFNA (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA's 15 ppb action level and Dutch 5 ppb cap, though trending upward from 1.0 ppb in 2019 as lead lines await full removal.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (360 records through Oct 2024; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (360 records through Oct 2024; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (360 records through Oct 2024; all below 3.0 ppt MRL).
- **PFNA (PFAS)**: Not detected in EPA UCMR 5 sampling (360 records through Oct 2024; all below 4.0 ppt MRL).

## Philadelphia (Philadelphia Water Department, 2025)

PWSID `PA1510001` · ~1,600,000 people · Surface water (Delaware River — Baxter Plant; Schuylkill River — Queen Lane & Belmont Plants). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Serving 1.60 million residents with zero recent EPA health violations and 2.0 ppb tap lead (2025), Philadelphia recorded 8.1 ppt PFOA and 6.0 ppt PFOS in EPA UCMR 5 — passing PA DEP's 2023 state limits (14/18 ppt) while exceeding EPA's 4 ppt federal MCLs.

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2 ppb (range 2–3), EPA SDWIS LCR 90th percentile (2.0 ppb in Sep 2025 and Sep 2022; down from 3.0 ppb in 2019) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 8.1 ppt (range 0–8.1), EPA UCMR 5 July 2026 archive entry-point peak (Aug 2024; 360 records, alongside 10.0 ppt PFBS, 9.9 ppt PFPeA, 9.1 ppt PFHxA) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 6 ppt (range 0–6), EPA UCMR 5 July 2026 archive entry-point peak (Aug 2024) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| PFNA (PFAS) | 4.5 ppt (range 0–4.5), EPA UCMR 5 July 2026 archive entry-point peak (Aug 2024) | 10 ppt | 10 ppt | passes both |

### City notes
- **Lead**: Passes EPA's 15 ppb action level and Dutch 5 ppb cap via corrosion control; legacy lead service lines remain under replacement ahead of 2037.
- **PFOA (PFAS)**: More than 2x EPA's 4.0 ppt federal PFOA MCL (effective 2029) and 4x Denmark's 2 ppt sum-of-4-PFAS cap, while staying under PA DEP's 14 ppt state MCL.
- **PFOS (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOS MCL (effective 2029), while staying under PA DEP's 18 ppt state MCL.
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (360 records through Oct 2024; all below 3.0 ppt MRL).
- **PFNA (PFAS)**: Below EPA's 10.0 ppt federal PFNA MCL, but adds to total long-chain PFAS load above Denmark's 2 ppt sum-of-4-PFAS standard.

## Pittsburgh (PWSA) (Pittsburgh Water and Sewer Authority (PWSA), 2025)

PWSID `PA5020038` · ~520,000 people · Surface water (Allegheny River — Aspinwall Water Treatment Plant). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/PA5020038/JSON)

Following its 2016 lead crisis, PWSA added orthophosphate corrosion control and replaced over 10,000 lead service lines, driving 90th-percentile tap lead down to 2.0 ppb (Sep 2025) alongside non-detect PFAS in EPA UCMR 5.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2 ppb (range 2–3.58), EPA SDWIS LCR 90th percentile (2.0 ppb in Sep 2025; down from 3.58 ppb in Dec 2023 and 22 ppb during the 2016 crisis) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| PFNA (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Zero health-based SDWA violations since 2020; demonstrates how orthophosphate plus aggressive full lead-line replacement lowers tap lead below the 5 ppb Dutch cap.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Oct 2024; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Oct 2024; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Oct 2024; all below 3.0 ppt MRL).
- **PFNA (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Oct 2024; all below 4.0 ppt MRL).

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
  - PA DEP enacted an enforceable 14 ppt state PFOA MCL in January 2023, while EPA finalized a stricter 4 ppt federal MCL (effective 2029) against a 0 ppt health goal.
  - Legal (EPA MCL, effective 2029 (PA DEP enforces 14 ppt now)): 4 ppt. PA DEP's binding 14 ppt state PFOA MCL took effect Jan 14, 2023; systems must meet EPA's 4.0 ppt limit by 2029. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFOS (PFAS)** (`pfos`)
  - PA DEP enacted an enforceable 18 ppt state PFOS MCL in January 2023, while EPA finalized a stricter 4 ppt federal MCL (effective 2029) against a 0 ppt health goal.
  - Legal (EPA MCL, effective 2029 (PA DEP enforces 18 ppt now)): 4 ppt. PA DEP's binding 18 ppt state PFOS MCL took effect Jan 14, 2023; systems must meet EPA's 4.0 ppt limit by 2029. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFHxS (PFAS)** (`pfhxs`)
  - EPA finalized a 10 ppt MCL and MCLG in 2024 (reconsideration announced May 2025). Some states enforce stricter state PFHxS MCLs.
  - Legal (EPA MCL, effective 2029): 10 ppt. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 10 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFNA (PFAS)** (`pfna`)
  - EPA finalized a 10 ppt PFNA MCL and MCLG in 2024 (reconsideration announced May 2025); Aqua PA Main detected 12.0 ppt PFNA in UCMR 5.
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
