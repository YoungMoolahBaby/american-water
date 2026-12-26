# Puerto Rico drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Puerto Rico Department of Health & U.S. EPA Region 2 guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (PR city must meet) | Health bar | Gap |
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

## San Juan Metro, Mayaguez, Aguadilla, Ponce & Caguas (PRASA) vs. global best-in-class

| Dimension | San Juan Metro now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| #1 worst SDWA health-violation rate in the U.S. (59.2% of CWS; 125 Serious Violators) + 58 IESWTR violations in San Juan Metro | San Juan Metro (PRASA, 1.08M): 58 SDWIS IESWTR turbidity violations since 2020 (thru Apr 2026) & Serious Violator; Ponce (17 vio), Aguadilla (13 vio incl. E. coli MCL), Mayaguez (1 vio) | 239 of 404 active CWS (59.2%) with 3-year health violations — including 201 of 208 rural non-PRASA community systems (96.6%) and 38 of 196 PRASA systems | **100% WHO drinking-water compliance for ten straight years & 7.2% water loss on a tropical island** (Singapore) | Tropical storm turbidity spikes, fragile electrical grid backup, >50% distribution losses, and 208 under-resourced rural non-PRASA systems drive chronic filtration and microbiological violations. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=PR&p_systyp=CWS&p_act=Y) |
| 60.6% of tested residents (1.83M across 28 PRASA systems) over 2024 EPA PFAS MCLs + 6–7 ppb tap lead in San Juan & Caguas | San Juan Metro (1.08M): 10.9 ppt PFOA & 7.8 ppt PFOS; Ponce (114k): 25.6 ppt PFOS, 16.7 ppt PFHxS & 5.1 ppt PFOA; Aguadilla (125k): 5.3 ppt PFOS; Caguas (47k): 7.4 ppt PFOS & 7.0 ppb lead (2026) | 28 of 99 UCMR 5 tested utilities (1,832,897 residents, 60.6%) exceed 2024 federal PFAS MCLs — peaking at 46.7 ppt PFOS in Aibonito La Plata and 22.0 ppt PFOA in Experimental | **2 ppt sum-of-4-PFAS legal cap (Denmark) & 5 ppb statutory lead cap (Netherlands)** (Denmark) | Widespread industrial, military, and landfill PFAS detections across 28 PRASA treatment networks — plus 6–7 ppb lead leaching from indoor plumbing in San Juan and Caguas — sit simultaneously atop $6.4B in core filtration and pipe needs. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Aguadilla (PRASA) | Caguas Norte (PRASA) | Mayaguez (PRASA) | Ponce (PRASA Ponce Urbano) | San Juan Metro (PRASA Metropolitano) |
|---|---|---|---|---|---|
| Lead | — | **fails health** | — | — | **fails health** |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | — | — | **FAILS LEGAL** | **FAILS LEGAL** |
| PFOS (PFAS) | **FAILS LEGAL** | **FAILS LEGAL** | — | **FAILS LEGAL** | **FAILS LEGAL** |
| PFHxS (PFAS) | — | — | — | **FAILS LEGAL** | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | **FAILS LEGAL** | — | — | — | **FAILS LEGAL** |
| Haloacetic Acids (HAA5) | **FAILS LEGAL** | — | — | — | **FAILS LEGAL** |

## Aguadilla (PRASA) (Puerto Rico Aqueduct and Sewer Authority (PRASA / AAA), 2025)

PWSID `PR0003293` · ~124,782 people · Surface water (Rio Culebrinas & Lago Guajataca / Aguadilla filtration plants). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Puerto Rico's #3 utility serving 125k Northwest residents. EPA UCMR 5 through Dec 2025 hit 5.3 ppt PFOS (1.3x EPA's 4 ppt MCL; no LCR lead entry reported in EPA SDWIS), while EPA SDWIS logged 13 health-based violations since 2020 — including an Oct 2022 RTCR E. coli MCL violation, Jul 2020 Stage 2 DBPR TTHM & HAA5 MCL violations, and repeated IESWTR turbidity failures.

**Summary:** 3 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | 5.3 ppt, EPA UCMR 5 peak entry-point sample (through Dec 2025) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| Total Trihalomethanes (TTHM) | 109 ppb (range 82–109), EPA SDWIS Stage 2 DBPR MCL violations (82 ppb Jan 2020, 109 ppb Apr 2020, 100 ppb Jul 2020 vs. 80 ppb federal MCL) | 80 ppb | group (down to 0) | **fails legal limit** |
| Haloacetic Acids (HAA5) | 70 ppb (range 62–70), EPA SDWIS Stage 2 DBPR MCL violations (66 ppb Jan 2020, 70 ppb Apr 2020, 62 ppb Jul 2020 vs. 60 ppb federal MCL) | 60 ppb | group (down to 0) | **fails legal limit** |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2022-10-01** (RTCR (Rule 111) · E. coli (Revised Total Coliform Rule)): EPA SDWIS health-based RTCR E. coli MCL violation (code 1A) recorded in Oct 2022 (part of 13 health violations since 2020). [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/PR0003293/IS_HEALTH_BASED_IND/Y/JSON)
- **2020-11-01** (IESWTR (Rule 122) · Surface Water Turbidity / Filtration): EPA SDWIS health-based IESWTR monthly turbidity Treatment Technique violation (code 44) recorded in Nov 2020 (following 4 turbidity violations in Oct 2020). [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/PR0003293/IS_HEALTH_BASED_IND/Y/JSON)
- **2020-07-01** (Stage 2 DBPR (Rule 220) · TTHM & HAA5 Disinfection Byproducts): EPA SDWIS health-based Stage 2 DBPR MCL exceedances for both TTHM (2950) and HAA5 (2456) recorded in Jul 2020. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/PR0003293/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Dec 2025.
- **PFOS (PFAS)**: 5.3 ppt PFOS peak in EPA UCMR 5 — 1.3x EPA's 4 ppt MCL (effective 2029) and 2.7x Denmark's 2 ppt cap.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through Dec 2025.
- **Total Trihalomethanes (TTHM)**: Failed EPA's 80 ppb federal TTHM legal limit across three consecutive quarters in 2020.
- **Haloacetic Acids (HAA5)**: Failed EPA's 60 ppb federal HAA5 legal limit across three consecutive quarters in 2020.

## Caguas Norte (PRASA) (Puerto Rico Aqueduct and Sewer Authority (PRASA / AAA), 2026)

PWSID `PR0005086` · ~47,352 people · Surface water (Rio Grande de Loiza / Caguas filtration plants). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/PR0005086/JSON)

Serves 47.4k residents in the Caguas Valley south of San Juan. EPA SDWIS records 0 health violations since 2020, yet 90th-percentile tap lead hit 7.0 ppb in Jun 2026 (5.0 ppb Dec 2025, 6.0 ppb Jun 2025 — exceeding the Netherlands' 5 ppb cap) and EPA UCMR 5 through Feb 2025 hit 7.4 ppt PFOS (1.85x EPA's 4 ppt MCL).

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 7 ppb (range 5–7), 90th percentile (EPA SDWIS LCR, period ending 2026-06-30; low = Dec 2025) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | 7.4 ppt, EPA UCMR 5 peak entry-point sample (through Feb 2025) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.007 mg/L (7.0 ppb) 90th-percentile tap lead in EPA SDWIS (5.0 ppb Dec 2025, 6.0 ppb Jun 2025); passes EPA's 15 ppb Action Level but fails the Netherlands' 5 ppb statutory lead cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Feb 2025.
- **PFOS (PFAS)**: 7.4 ppt PFOS peak in EPA UCMR 5 — 1.85x EPA's 4 ppt MCL (effective 2029) and 3.7x Denmark's 2 ppt cap.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through Feb 2025.

## Mayaguez (PRASA) (Puerto Rico Aqueduct and Sewer Authority (PRASA / AAA), 2025)

PWSID `PR0003283` · ~152,342 people · Surface water (Rio Grande de Anasco & Mayaguez treatment plants). [Water quality report](https://data.epa.gov/efservice/VIOLATION/PWSID/PR0003283/IS_HEALTH_BASED_IND/Y/JSON)

Puerto Rico's #2 utility serving 152k West Coast residents. EPA UCMR 5 through Dec 2025 recorded non-detect regulated PFAS (no 90th-percentile lead entry is reported in EPA SDWIS LCR_SAMPLE_RESULT), while EPA SDWIS logged 1 health-based IESWTR turbidity Treatment Technique violation in Sept 2022.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2022-09-01** (IESWTR (Rule 122) · Surface Water Turbidity / Filtration): EPA SDWIS health-based IESWTR single combined filter effluent turbidity Treatment Technique violation (code 43) recorded in Sept 2022. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/PR0003283/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Dec 2025.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Dec 2025.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through Dec 2025.

## Ponce (PRASA Ponce Urbano) (Puerto Rico Aqueduct and Sewer Authority (PRASA / AAA), 2024)

PWSID `PR0003824` · ~113,972 people · Surface water (Lago Cerrillos / Rio Portugues & Ponce filtration plants). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Southern Puerto Rico's largest utility (114k residents). Fails all three primary EPA 2024 PFAS limits simultaneously in UCMR 5 through Mar 2024 — 25.6 ppt PFOS (6.4x EPA MCL), 16.7 ppt PFHxS (1.7x EPA MCL), and 5.1 ppt PFOA (1.3x EPA MCL; combined 47.4 ppt = 23.7x Denmark's 2 ppt cap) — alongside 17 EPA SDWIS IESWTR turbidity/filtration health violations since 2020 (through Jan 2024). No LCR lead result reported in EPA SDWIS.

**Summary:** 3 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| PFOA (PFAS) | 5.1 ppt, EPA UCMR 5 peak entry-point sample (through Mar 2024) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 25.6 ppt, EPA UCMR 5 peak entry-point sample (through Mar 2024) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 16.7 ppt, EPA UCMR 5 peak entry-point sample (through Mar 2024) | 10 ppt | 10 ppt | **fails legal limit** |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2024-01-01** (IESWTR (Rule 122) · Surface Water Turbidity / Filtration): EPA SDWIS health-based IESWTR turbidity Treatment Technique violation (code 43) recorded in Jan 2024 — part of 17 health violations since 2020. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/PR0003824/IS_HEALTH_BASED_IND/Y/JSON)
- **2023-08-01** (IESWTR (Rule 122) · Surface Water Turbidity / Filtration): Multiple EPA SDWIS health-based IESWTR turbidity Treatment Technique violations (codes 43 & 44) recorded in Aug 2023. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/PR0003824/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **PFOA (PFAS)**: 5.1 ppt PFOA peak in EPA UCMR 5 — 1.3x EPA's 4 ppt MCL (effective 2029).
- **PFOS (PFAS)**: 25.6 ppt PFOS peak in EPA UCMR 5 — 6.4x EPA's 4 ppt MCL (effective 2029).
- **PFHxS (PFAS)**: 16.7 ppt PFHxS peak in EPA UCMR 5 — 1.67x EPA's 10 ppt PFHxS MCL and MCLG (combined PFOA+PFOS+PFHxS reaches 47.4 ppt).

## San Juan Metro (PRASA Metropolitano) (Puerto Rico Aqueduct and Sewer Authority (PRASA / AAA), 2026)

PWSID `PR0002591` · ~1,084,637 people · Surface water (Sergio Cuevas / Carraizo Reservoir, Superaqueduct / Dos Bocas & La Plata Reservoir). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Puerto Rico's flagship system serving 1.08M residents across San Juan, Bayamon, Carolina, Guaynabo, and Trujillo Alto (34% of the entire island). EPA UCMR 5 through Jan 2025 hit 10.9 ppt PFOA (2.7x EPA's 4 ppt MCL) and 7.8 ppt PFOS (1.95x EPA's 4 ppt MCL); EPA SDWIS logs 58 health-based IESWTR turbidity/filtration violations since 2020 (through Apr 2026, EPA Serious Violator), and its last SDWIS LCR lead record (2016) was 6.0 ppb (>Dutch 5 ppb cap).

**Summary:** 4 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 6 ppb, 90th percentile (latest EPA SDWIS LCR record, period ending 2016-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 10.9 ppt, EPA UCMR 5 peak entry-point sample (through Jan 2025) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 7.8 ppt, EPA UCMR 5 peak entry-point sample (through Jan 2025) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| Total Trihalomethanes (TTHM) | 133 ppb (range 86–133), EPA SDWIS Stage 2 DBPR MCL violations (133 ppb Apr 2020, 125 ppb Jul 2020, 102 ppb Oct 2020, 86 ppb Jan 2021 vs. 80 ppb federal MCL) | 80 ppb | group (down to 0) | **fails legal limit** |
| Haloacetic Acids (HAA5) | 62 ppb (range 61–62), EPA SDWIS Stage 2 DBPR MCL violations (62 ppb Apr 2020, 61 ppb Oct 2020 vs. 60 ppb federal MCL) | 60 ppb | group (down to 0) | **fails legal limit** |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2026-04-01** (IESWTR (Rule 122) · Surface Water Turbidity / Filtration): EPA SDWIS health-based IESWTR single combined filter effluent turbidity Treatment Technique violation (code 43) — part of 58 health violations since 2020 (EPA Serious Violator). [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/PR0002591/IS_HEALTH_BASED_IND/Y/JSON)
- **2026-02-01** (IESWTR (Rule 122) · Surface Water Turbidity / Filtration): EPA SDWIS health-based IESWTR monthly combined filter effluent turbidity Treatment Technique violation (code 44) recorded in Feb 2026. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/PR0002591/IS_HEALTH_BASED_IND/Y/JSON)
- **2025-05-01** (IESWTR (Rule 122) · Surface Water Turbidity / Filtration): Multiple EPA SDWIS health-based IESWTR turbidity Treatment Technique violations (codes 43 & 44) recorded in May 2025. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/PR0002591/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0.006 mg/L (6.0 ppb) 90th-percentile tap lead in EPA SDWIS (2016 — no newer LCR result reported in EPA Envirofacts); passes EPA's 15 ppb Action Level but exceeds the Netherlands' 5 ppb statutory cap.
- **PFOA (PFAS)**: 10.9 ppt PFOA peak in EPA UCMR 5 — 2.7x EPA's 4 ppt MCL (effective 2029).
- **PFOS (PFAS)**: 7.8 ppt PFOS peak in EPA UCMR 5 — 1.95x EPA's 4 ppt MCL (effective 2029; combined PFOA+PFOS reaches 18.7 ppt, 9.4x Denmark's 2 ppt cap).
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through Jan 2025.
- **Total Trihalomethanes (TTHM)**: Failed EPA's 80 ppb federal TTHM legal limit across four consecutive quarters in 2020–2021.
- **Haloacetic Acids (HAA5)**: Exceeded EPA's 60 ppb Haloacetic Acids (HAA5) federal legal limit in 2020.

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (effective 2029). Puerto Rico enforces federal EPA MCLs under SDWA.
  - Legal (EPA MCL, effective 2029): 4 ppt. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFOS (PFAS)** (`pfos`)
  - EPA's health goal is 0 ppt, while the enforceable federal limit is 4 ppt (effective 2029).
  - Legal (EPA MCL, effective 2029): 4 ppt. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFHxS (PFAS)** (`pfhxs`)
  - EPA finalized a 10 ppt MCL and MCLG in 2024 (reconsideration announced May 2025).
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
  - There is no enforceable federal health limit for manganese; EPA sets only an unenforceable 50 ppb Secondary MCL for taste and staining and a 300 ppb lifetime health advisory.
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
  - Regulated as a four-compound disinfection byproduct group at 80 ppb even though individual compounds carry an EPA health goal of 0 ppb.
  - Legal (EPA MCL (LRAA)): 80 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health: No single group MCLG; individual THM compounds carry EPA MCLGs down to 0 ppb.

**Haloacetic Acids (HAA5)** (`haa5`)
  - Regulated as a five-compound disinfection byproduct group at 60 ppb even though dichloroacetic acid has an EPA health goal of 0 ppb.
  - Legal (EPA MCL (LRAA)): 60 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health: No single group MCLG; dichloroacetic acid carries an EPA MCLG of 0 ppb.
