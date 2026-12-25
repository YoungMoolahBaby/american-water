# Montana drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Montana state health/environmental agency guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (MT city must meet) | Health bar | Gap |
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

## Billings, Missoula, Great Falls, Bozeman & Kalispell vs. global best-in-class

| Dimension | Billings now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| Great Falls rising tap lead (12.0 ppb Jun 2026) & 24 health-violating small systems | Billings: 3.0 ppb lead (2026, down from 5.0 ppb in 2023); Missoula: 2.0 ppb; Bozeman: 1.6 ppb | Great Falls: 12.0 ppb lead (Jun 2026, rising from 7.0 ppb Jun 2025 — breaches Netherlands' 5 ppb cap & EPA's Nov 2027 10 ppb rule); 24 MT CWS health violators & 8 Serious Violators | **5.0 ppb legal lead cap & 99.83% compliance across 10 regional utilities** (Netherlands) | Great Falls' 12.0 ppb lead spike and 816 fragmented small rural systems facing natural bedrock arsenic and operator shortages leave Montana behind Dutch tap-lead and reliability standards. [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/MT0000525/JSON) |
| 448 L/day home water use (4.6x Denmark), 26.6% private wells & Kalispell 6.6 ppt PFOS | Billings, Missoula, Great Falls & Bozeman: non-detect PFAS; statewide: 305k residents (26.6%) on private wells | Kalispell: 6.6 ppt PFOS / 5.0 ppt PFHxS (exceeds EPA 4 ppt MCL); statewide domestic deliveries average 448 L/person/day | **2.0 ppt legal PFAS limit & 97 L/day home water use** (Denmark) | High summer lawn irrigation in semi-arid valleys drives 448 L/day household water use (4.6x Denmark), while 26.6% of Montanans drink from unregulated private wells and Kalispell groundwater exceeds EPA's 4 ppt PFOS limit. [source](https://doi.org/10.5066/F7TB15V5) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Billings | Bozeman | Great Falls | Kalispell | Missoula |
|---|---|---|---|---|---|
| Lead | **fails health** | **fails health** | **fails health** | **fails health** | **fails health** |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | — | — | — | — |
| PFOS (PFAS) | — | — | — | **FAILS LEGAL** | — |
| PFHxS (PFAS) | — | — | — | ok | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Billings (City of Billings Public Works — Water Treatment, 2026)

PWSID `MT0000153` · ~114,000 people · Surface water (Yellowstone River). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/MT0000153/JSON)

Montana's largest municipal water system (114k residents drawing from the Yellowstone River). EPA SDWIS records 0 health-based violations since 2020 and 3.0 ppb 90th-percentile lead (2026, down from 5.0 ppb in 2023), while EPA UCMR 5 recorded non-detect regulated PFAS.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 3 ppb, 90th percentile (EPA SDWIS LCR, period ending 2026-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.003 mg/L (3.0 ppb) 90th-percentile tap lead in EPA SDWIS (down from 5.0 ppb in 2023); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2023.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2023.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2023.

## Bozeman (City of Bozeman Water Treatment & Conservation, 2025)

PWSID `MT0000161` · ~56,000 people · Surface water & springs (Hyalite Creek, Sourdough Creek & Lyman Spring). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/MT0000161/JSON)

Fast-growing Gallatin Valley hub (56k residents) facing tight snowpack supply constraints. Mountain watershed supplies deliver 1.6 ppb 90th-percentile lead (2025), non-detect regulated PFAS through Aug 2024, and 0 health-based violations since 2020.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.6 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0016 mg/L (1.6 ppb) 90th-percentile tap lead in EPA SDWIS (vs. 2.0 ppb in 2021); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2024.

## Great Falls (City of Great Falls Public Works — Water Plant, 2026)

PWSID `MT0000525` · ~60,000 people · Surface water (Missouri River). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/MT0000525/JSON)

Central Montana's Missouri River city (60k residents). While EPA UCMR 5 recorded non-detect regulated PFAS and 0 health-based violations since 2020, 90th-percentile tap lead climbed steadily from 7.0 ppb (Jun 2025) to 8.0 ppb (Dec 2025) to 12.0 ppb (Jun 2026) — more than 2x the Netherlands' 5 ppb cap and above EPA's Nov 2027 10.0 ppb LCRI Action Level.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 12 ppb (range 7–12), 90th percentile (EPA SDWIS LCR, period ending 2026-06-30; low = Jun 2025) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.012 mg/L (12.0 ppb) 90th-percentile tap lead in Jun 2026 (up from 8.0 ppb Dec 2025 and 7.0 ppb Jun 2025); passes EPA's current 15 ppb rule but breaches both the Netherlands' 5.0 ppb cap and EPA's Nov 2027 10.0 ppb LCRI Action Level.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2023.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2023.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2023.

## Kalispell (City of Kalispell Public Works — Water Division, 2023)

PWSID `MT0000259` · ~25,000 people · Groundwater (Flathead Valley deep & shallow alluvial aquifers). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Northwest Montana Flathead Valley hub (25k residents). EPA SDWIS records 0 health-based violations since 2020 and 2.0 ppb lead (2023), while EPA UCMR 5 peaked at 6.6 ppt PFOS (exceeding EPA's 4.0 ppt MCL) and 5.0 ppt PFHxS — one of only two tested Montana utilities exceeding federal PFAS limits.

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2 ppb, 90th percentile (EPA SDWIS LCR, period ending 2023-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | 6.6 ppt (range 0–6.6), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 5 ppt (range 0–5), UCMR 5 max entry-point detection (EPA July 2026 archive) | 10 ppt | 10 ppt | passes both |

### City notes
- **Lead**: 0.002 mg/L (2.0 ppb) 90th-percentile tap lead in EPA SDWIS (down from 3.0 ppb in 2020 and 5.0 ppb in 2017).
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2023.
- **PFOS (PFAS)**: Max entry-point PFOS of 6.6 ppt exceeds EPA's 4.0 ppt MCL (effective 2029) and Denmark's 2.0 ppt sum-of-4-PFAS legal limit.
- **PFHxS (PFAS)**: Max entry-point PFHxS of 5.0 ppt sits below EPA's 10.0 ppt individual MCL while combining with PFOS well past Denmark's 2.0 ppt limit.

## Missoula (City of Missoula — Missoula Water, 2026)

PWSID `MT0000294` · ~68,200 people · Groundwater (Missoula Valley sole-source alluvial aquifer). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/MT0000294/JSON)

Western Montana's largest city system (68.2k residents on the Missoula Valley sole-source aquifer, municipalized in 2017). EPA SDWIS records 0 health-based violations since 2020 and 2.0 ppb 90th-percentile lead (2026), while EPA UCMR 5 through June 2024 recorded non-detect regulated PFAS.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2 ppb, 90th percentile (EPA SDWIS LCR, period ending 2026-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.002 mg/L (2.0 ppb) 90th-percentile tap lead in EPA SDWIS (matching revised 2.0 ppb 2023 filing); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through June 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through June 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through June 2024.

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if Montana enforces a stricter or earlier state MCL.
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
