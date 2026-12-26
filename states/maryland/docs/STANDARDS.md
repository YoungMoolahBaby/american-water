# Maryland drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Maryland state health/environmental agency guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (MD city must meet) | Health bar | Gap |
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

## Baltimore, Suburban DC (WSSC), Anne Arundel, Howard & Harford vs. global best-in-class

| Dimension | Baltimore now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| Baltimore 2022 E. coli & two consecutive 2026 Stage 2 TTHM MCL violations plus a $25.3B ($4,038/person) backlog | Baltimore (1.6M): 2.74 ppb lead (2024), non-detect PFAS, but Sept 2022 RTCR E. coli MCL violation + Q1 & Q2 2026 Stage 2 TTHM MCL violations | Baltimore City distribution system: two consecutive 2026 TTHM MCL violations; statewide $25.3B 20-year backlog ($4,038/resident) | **99.83% compliance with chlorine-free distribution & near-zero THM disinfection byproducts** (Netherlands) | Aging reservoirs, cast-iron mains, and chlorination chemistry drive recurring TTHM violations and boil-water scares in Baltimore even while WSSC (1.9M), Anne Arundel, Howard, and Harford post clean lead and PFAS tests. [source](https://data.epa.gov/efservice/VIOLATION/PWSID/MD0300002/IS_HEALTH_BASED_IND/Y/JSON) |
| 1.42M Marylanders (22.7%) on unregulated private wells & 168k residents on 16 utilities over EPA PFAS limits | Top 5 regional hubs (4.18M residents, 67% of MD): non-detect regulated PFAS across EPA UCMR 5; statewide: 168,118 residents across 16 of 83 tested utilities > EPA 4 ppt | 1,423,948 Marylanders (22.7%) rely on unregulated private domestic wells; 16 smaller/coastal-plain & military-corridor systems exceeded federal PFAS MCLs | **2.0 ppt legal PFAS limit, national aquifer mapping & 97 L/day home water use** (Denmark) | While Maryland's five largest regional utilities protect two-thirds of the state with clean surface water, 1.42M rural/exurban private-well residents lack mandatory testing and 16 smaller community systems face PFAS plumes. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Anne Arundel County (Glen Burnie / Broadneck) | Baltimore | Harford County (Bel Air / Abingdon) | Howard County (Columbia / Ellicott City) | Suburban DC (WSSC Water) |
|---|---|---|---|---|---|
| Lead | ok | **fails health** | ok | **fails health** | ok |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | — | — | — | — |
| PFOS (PFAS) | — | — | — | — | — |
| PFHxS (PFAS) | — | — | — | — | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | **FAILS LEGAL** | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Anne Arundel County (Glen Burnie / Broadneck) (Anne Arundel County Department of Public Works, 2025)

PWSID `MD0020017` · ~290,606 people · Groundwater (Magothy & Patapsco coastal-plain aquifers). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/MD0020017/JSON)

Maryland's largest county groundwater utility (291k residents in Glen Burnie, Severna Park, and Broadneck). EPA SDWIS records 0 health-based violations since 2020 and 0.0 ppb 90th-percentile tap lead (2018 latest SDWIS filing), while EPA UCMR 5 recorded non-detect regulated PFAS through May 2025.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2018-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0 mg/L (non-detect 90th percentile) in latest EPA SDWIS filing; meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through May 2025.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through May 2025.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through May 2025.

## Baltimore (City of Baltimore Department of Public Works, 2026)

PWSID `MD0300002` · ~1,600,000 people · Surface water (Loch Raven, Prettyboy & Liberty Reservoirs; Susquehanna backup). [Water quality report](https://data.epa.gov/efservice/VIOLATION/PWSID/MD0300002/IS_HEALTH_BASED_IND/Y/JSON)

Serves ~1.6M residents across Baltimore City and surrounding counties (plus wholesale deliveries to Howard County). Tap lead dropped to 2.74 ppb (2024, down from 3.53 ppb in 2021) and UCMR 5 PFAS was non-detect, but EPA SDWIS records three major health-based violations since 2020: a Sept 2022 RTCR E. coli MCL violation (West Baltimore boil-water advisory) and two consecutive Stage 2 TTHM MCL violations in Q1 and Q2 2026.

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2.74 ppb, 90th percentile (EPA SDWIS LCR, period ending 2024-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| Total Trihalomethanes (TTHM) | 83 ppb (range 81–83), EPA SDWIS Stage 2 DBPR MCL violations (81 ppb Jan 2026; 83 ppb Apr 2026 vs. 80 ppb federal MCL) | 80 ppb | group (down to 0) | **fails legal limit** |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2026-04-01** (Stage 2 DBP Rule (Rule 220) · Total Trihalomethanes (TTHM)): Two consecutive EPA SDWIS Stage 2 TTHM MCL violations (code 02/2950): 81 ppb in Jan 2026 and 83 ppb in Apr 2026 (vs. 80 ppb federal MCL). [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/MD0300002/IS_HEALTH_BASED_IND/Y/JSON)
- **2022-09-01** (Revised Total Coliform Rule (Rule 111) · E. coli): EPA SDWIS RTCR E. coli MCL violation (code 1A/8000) associated with the Sept 2022 West Baltimore boil-water advisory. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/MD0300002/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0.00274 mg/L (2.74 ppb) 90th-percentile tap lead in EPA SDWIS (down from 3.53 ppb in 2021); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2024.
- **Total Trihalomethanes (TTHM)**: Failed EPA's 80 ppb federal TTHM legal limit across two consecutive quarters in Q1–Q2 2026.

## Harford County (Bel Air / Abingdon) (Harford County Department of Public Works, 2023)

PWSID `MD0120016` · ~104,567 people · Surface water & groundwater (Susquehanna River / Conowingo Pond & county wellfields). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/MD0120016/JSON)

Serves 105k residents northeast of Baltimore using Susquehanna River surface water and county wellfields. EPA SDWIS records 0 health-based violations since 2020 and 0.0 ppb 90th-percentile tap lead (2023), while EPA UCMR 5 recorded non-detect regulated PFAS.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2023-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0 mg/L (non-detect 90th percentile) in EPA SDWIS; meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2023.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2023.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2023.

## Howard County (Columbia / Ellicott City) (Howard County Department of Public Works, 2023)

PWSID `MD0130002` · ~286,158 people · Purchased surface water (Baltimore City reservoirs & WSSC Water). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/MD0130002/JSON)

Serves 286k residents in Columbia and Ellicott City using purchased surface water from Baltimore City and WSSC Water. EPA SDWIS records 0 health-based violations since 2020 and 3.0 ppb 90th-percentile tap lead (2020 latest SDWIS filing), while EPA UCMR 5 recorded non-detect regulated PFAS.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 3 ppb, 90th percentile (EPA SDWIS LCR, period ending 2020-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.003 mg/L (3.0 ppb) 90th-percentile tap lead in latest EPA SDWIS filing; meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2023.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2023.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2023.

## Suburban DC (WSSC Water) (Washington Suburban Sanitary Commission (WSSC Water), 2023)

PWSID `MD0150005` · ~1,900,000 people · Surface water (Potomac & Patuxent Rivers — Potomac & Patuxent Filtration Plants). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/MD0150005/JSON)

Maryland's largest water utility (~1.9M residents across Montgomery and Prince George's Counties — a bi-county regional governance model). EPA SDWIS records 0 health-based violations since 2020 and 0.0 ppb 90th-percentile tap lead (2020 latest filing, down from 1.05 ppb in 2017), while EPA UCMR 5 recorded non-detect regulated PFAS.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2020-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0 mg/L (non-detect 90th percentile) in latest EPA SDWIS filing (down from 1.05 ppb in 2017); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2023.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2023.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2023.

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if Maryland enforces a stricter or earlier state MCL.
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
