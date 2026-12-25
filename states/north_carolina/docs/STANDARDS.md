# North Carolina drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and North Carolina state health/environmental agency guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (NC city must meet) | Health bar | Gap |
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

## Charlotte, Research Triangle, Triad & Cape Fear vs. global best-in-class

| Dimension | Charlotte now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| 46.4% of tested North Carolinians (4.15M across 117 utilities) exceed EPA's 4 ppt PFAS MCLs | Charlotte: non-detect PFAS; Raleigh: 5.6 ppt PFOS; Durham: 5.8 ppt PFOS / 4.1 ppt PFOA | Greensboro: 35.6 ppt PFOS / 16.8 ppt PFHxS / 5.6 ppt PFOA; Fayetteville (Cape Fear): 21.8 ppt PFOS / 19.1 ppt PFHxS / 11.0 ppt PFOA | **2.0 ppt legal limit (sum of 4 PFAS)** (Denmark) | Industrial fluorochemical plumes (Chemours Fayetteville Works & upper Haw/Cape Fear textile/industrial discharges) leave 117 NC utilities serving 4.15M residents above EPA's 4 ppt MCLs and far past Denmark's 2 ppt legal limit. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |
| 2.41M North Carolinians (21.5%) on unregulated private wells & $41.1B backlog across 1,960 utilities | Charlotte, Raleigh, Durham, Greensboro & Fayetteville all log 0.0 ppb 90th-percentile tap lead and 0 recent SDWIS violations | 2,407,661 residents on private wells outside SDWA protection (including thousands around Chemours/Cape Fear) + 49 smaller CWS with health violations | **>99.9% public pipe coverage & 99.83% statutory compliance across 10 regional utilities** (Netherlands) | Clean tap-lead scores in major cities mask 2.41 million rural private wells outside federal testing, 1,960 fragmented community systems, and $41.1B ($3,670/person) in 20-year water and sewer capital needs. [source](https://doi.org/10.5066/F7TB15V5) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Charlotte (Charlotte Water) | Durham | Fayetteville (PWC — Cape Fear River) | Greensboro | Raleigh |
|---|---|---|---|---|---|
| Lead | ok | ok | ok | ok | ok |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | **FAILS LEGAL** | **FAILS LEGAL** | **FAILS LEGAL** | — |
| PFOS (PFAS) | — | **FAILS LEGAL** | **FAILS LEGAL** | **FAILS LEGAL** | **FAILS LEGAL** |
| PFHxS (PFAS) | — | — | **FAILS LEGAL** | **FAILS LEGAL** | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Charlotte (Charlotte Water) (Charlotte Water (City of Charlotte / Mecklenburg County), 2025)

PWSID `NC0160010` · ~1,206,285 people · Surface water (Catawba River — Mountain Island Lake & Lake Norman). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/NC0160010/JSON)

North Carolina's largest water utility (1.21M residents across Mecklenburg County). EPA SDWIS records 0 health-based violations since 2020 and 0.0 ppb 90th-percentile lead across 2019, 2022, and 2025, while Catawba River source water delivered non-detect regulated PFAS through EPA UCMR 5.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0 mg/L (0.0 ppb) 90th-percentile tap lead in EPA SDWIS across consecutive 2019, 2022, and 2025 compliance periods.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2023.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2023.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2023.

## Durham (City of Durham Department of Water Management, 2025)

PWSID `NC0332010` · ~333,490 people · Surface water (Lake Michie & Little River Reservoir). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Research Triangle utility serving 333k residents. EPA SDWIS records 0 health-based violations since 2020 and 0.0 ppb lead (2025), while EPA UCMR 5 detected both 5.8 ppt PFOS and 4.1 ppt PFOA—exceeding both of EPA's 4.0 ppt PFAS MCLs (plus 6.5 ppt PFBS).

**Summary:** 2 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | 4.1 ppt (range 0–4.1), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 5.8 ppt (range 0–5.8), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0 mg/L (0.0 ppb) 90th-percentile tap lead in EPA SDWIS across consecutive 2022 and 2025 compliance periods.
- **PFOA (PFAS)**: Max entry-point PFOA of 4.1 ppt exceeds EPA's 4.0 ppt MCL (effective 2029).
- **PFOS (PFAS)**: Max entry-point PFOS of 5.8 ppt exceeds EPA's 4.0 ppt MCL (plus 6.5 ppt PFBS detected in UCMR 5).
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2023.

## Fayetteville (PWC — Cape Fear River) (Fayetteville Public Works Commission (PWC), 2025)

PWSID `NC0326010` · ~226,441 people · Surface water (Cape Fear River & Glenville Lake). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Major Cape Fear River utility (226k residents in Cumberland County). EPA SDWIS records 0 health-based violations since 2020 and 0.0 ppb lead (2025), while EPA UCMR 5 through July 2024 breached three federal PFAS MCLs: 21.8 ppt PFOS (5.5x EPA's 4 ppt MCL), 19.1 ppt PFHxS (1.9x EPA's 10 ppt MCL), and 11.0 ppt PFOA (2.8x EPA's 4 ppt MCL, plus 12.1 ppt PFBS).

**Summary:** 3 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | 11 ppt (range 0–11), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 21.8 ppt (range 0–21.8), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 19.1 ppt (range 0–19.1), UCMR 5 max entry-point detection (EPA July 2026 archive) | 10 ppt | 10 ppt | **fails legal limit** |

### City notes
- **Lead**: 0 mg/L (0.0 ppb) 90th-percentile tap lead in EPA SDWIS across consecutive 2022, 2025, and 2028-cycle filings.
- **PFOA (PFAS)**: Max entry-point PFOA of 11.0 ppt is 2.8x EPA's 4.0 ppt MCL (effective 2029).
- **PFOS (PFAS)**: Max entry-point PFOS of 21.8 ppt is 5.5x EPA's 4.0 ppt MCL (plus 12.1 ppt PFBS detected in UCMR 5).
- **PFHxS (PFAS)**: Max entry-point PFHxS of 19.1 ppt is 1.9x EPA's 10.0 ppt MCL.

## Greensboro (City of Greensboro Water Resources Department, 2025)

PWSID `NC0241010` · ~319,588 people · Surface water (Lakes Brandt, Townsend & Higgins — upper Cape Fear / Haw River watershed). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Piedmont Triad hub (320k residents in the upper Haw/Cape Fear basin). EPA SDWIS records 0 health-based violations since 2020 and 0.0 ppb lead (2025), yet EPA UCMR 5 recorded severe multi-compound PFAS breaching three federal MCLs: 35.6 ppt PFOS (8.9x EPA's 4 ppt MCL), 16.8 ppt PFHxS (1.7x EPA's 10 ppt MCL), and 5.6 ppt PFOA (plus 5.3 ppt PFBS).

**Summary:** 3 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | 5.6 ppt (range 0–5.6), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 35.6 ppt (range 0–35.6), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 16.8 ppt (range 0–16.8), UCMR 5 max entry-point detection (EPA July 2026 archive) | 10 ppt | 10 ppt | **fails legal limit** |

### City notes
- **Lead**: 0 mg/L (0.0 ppb) 90th-percentile tap lead in EPA SDWIS across consecutive 2019, 2022, and 2025 compliance periods.
- **PFOA (PFAS)**: Max entry-point PFOA of 5.6 ppt exceeds EPA's 4.0 ppt MCL (effective 2029).
- **PFOS (PFAS)**: Max entry-point PFOS of 35.6 ppt is 8.9x EPA's 4.0 ppt MCL (plus 5.3 ppt PFBS detected in UCMR 5).
- **PFHxS (PFAS)**: Max entry-point PFHxS of 16.8 ppt is 1.7x EPA's 10.0 ppt MCL.

## Raleigh (Raleigh Water (City of Raleigh Public Utilities), 2025)

PWSID `NC0392010` · ~650,000 people · Surface water (Falls Lake / Neuse River & Swift Creek / Lake Benson). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

North Carolina's capital metro utility serving 650k Wake County residents. EPA SDWIS records 0 health-based violations since 2020 and 0.0 ppb lead (2025), while EPA UCMR 5 peaked at 5.6 ppt PFOS (exceeding EPA's 4.0 ppt MCL, plus 3.3 ppt PFBS).

**Summary:** 1 legal failure, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | 5.6 ppt (range 0–5.6), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0 mg/L (0.0 ppb) 90th-percentile tap lead in EPA SDWIS across consecutive 2019, 2022, and 2025 compliance periods.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2023.
- **PFOS (PFAS)**: Max entry-point PFOS of 5.6 ppt exceeds EPA's 4.0 ppt MCL (effective 2029) and Denmark's 2.0 ppt sum-of-4-PFAS limit (plus 3.3 ppt PFBS detected).
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2023.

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if North Carolina enforces a stricter or earlier state MCL.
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
