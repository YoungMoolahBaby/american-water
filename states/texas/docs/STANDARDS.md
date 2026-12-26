# Texas drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Texas state health/environmental agency guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (TX city must meet) | Health bar | Gap |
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

## Houston, San Antonio, Dallas, Austin & Fort Worth vs. global best-in-class

| Dimension | Houston now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| 8.42 million Texans (28.2% tested across 103 utilities) exceed EPA's 4 ppt PFAS MCLs | Houston & San Antonio: non-detect regulated PFAS; Dallas: 6.3 ppt PFOA / 5.1 ppt PFOS; Austin: 4.8 ppt PFOS / 6.2 ppt PFHxS | Fort Worth: 25.8 ppt PFHxS (2.6x EPA 10 ppt MCL) / 8.3 ppt PFOA / 7.3 ppt PFOS; 103 Texas utilities exceed EPA 4 ppt | **2.0 ppt legal limit (sum of 4 PFAS)** (Denmark) | Dallas, Fort Worth, and Austin—serving 3.4M+ Texans directly—all exceed EPA's 4 ppt PFAS MCLs across Trinity and Colorado River reservoirs, far past Denmark's 2 ppt sum-of-4-PFAS legal cap. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |
| #1 U.S. Serious Violator count (282 SV; 315 failing CWS) & $80.1B backlog across 4,631 utilities | Houston: 5.0 ppb lead (Jun 2024) + May 2025 turbidity violation; 143,988 projected lead/GRR lines statewide | 315 of 4,760 TX CWS (416k residents) failed federal health standards with 282 EPA Serious Violators—concentrated in small rural arsenic/radium/DBP systems | **100% WHO tap compliance (Singapore) / 99.83% across 10 regional utilities (Netherlands)** (Singapore & Netherlands) | Texas operates 4,631 community systems (7,190 total PWS)—the most fragmented state network in America—leaving 282 Serious Violators and an $80.1B backlog that voters began addressing via Prop 4's $1B/yr Texas Water Fund. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=TX&p_systyp=CWS&p_act=Y) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Austin | Dallas | Fort Worth | Houston | San Antonio (SAWS) |
|---|---|---|---|---|---|
| Lead | ok | **fails health** | **fails health** | **fails health** | **fails health** |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | **FAILS LEGAL** | **FAILS LEGAL** | — | — |
| PFOS (PFAS) | **FAILS LEGAL** | **FAILS LEGAL** | **FAILS LEGAL** | — | — |
| PFHxS (PFAS) | ok | ok | **FAILS LEGAL** | — | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Austin (Austin Water (City of Austin), 2024)

PWSID `TX2270001` · ~1,115,323 people · Surface water (Colorado River / Highland Lakes — Lake Travis & Lake Austin). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Texas's capital city utility (1.12M residents). EPA SDWIS records 0.0 ppb lead across 2018, 2021, and 2024 alongside a Feb 2022 IESWTR turbidity violation (Ullrich WTP boil-water event), while EPA UCMR 5 through July 2024 peaked at 4.8 ppt PFOS (exceeding EPA's 4 ppt MCL) and 6.2 ppt PFHxS (plus 5.1 ppt PFBS).

**Summary:** 1 legal failure, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2024-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | 4.8 ppt (range 0–4.8), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 6.2 ppt (range 0–6.2), UCMR 5 max entry-point detection (EPA July 2026 archive) | 10 ppt | 10 ppt | passes both |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2022-02-01** (IESWTR (Rule 122) · Surface Water Turbidity / Filtration): EPA SDWIS health-based single combined filter effluent turbidity Treatment Technique violation (code 43) recorded on 2022-02-01. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/TX2270001/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0 mg/L (0.0 ppb) 90th-percentile tap lead in EPA SDWIS across consecutive 2018, 2021, and 2024 periods.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2024.
- **PFOS (PFAS)**: Max entry-point PFOS of 4.8 ppt exceeds EPA's 4.0 ppt MCL (effective 2029; plus 5.1 ppt PFBS detected).
- **PFHxS (PFAS)**: Max entry-point PFHxS of 6.2 ppt sits below EPA's 10.0 ppt individual MCL while combining with PFOS well past Denmark's 2.0 ppt limit.

## Dallas (Dallas Water Utilities (City of Dallas), 2024)

PWSID `TX0570004` · ~1,356,479 people · Surface water (Trinity & Sabine basin reservoirs — Ray Roberts, Lewisville, Grapevine, Ray Hubbard, Tawakoni & Fork). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Serves 1.36M direct city residents (plus wholesale DFW suburbs). EPA SDWIS records 0 health-based violations since 2020 and 1.09 ppb lead (2024), while EPA UCMR 5 detected PFAS exceeding both federal 4 ppt MCLs: 6.3 ppt PFOA, 5.1 ppt PFOS, and 3.8 ppt PFHxS (plus 7.6 ppt PFBS).

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.09 ppb, 90th percentile (EPA SDWIS LCR, period ending 2024-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 6.3 ppt (range 0–6.3), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 5.1 ppt (range 0–5.1), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 3.8 ppt (range 0–3.8), UCMR 5 max entry-point detection (EPA July 2026 archive) | 10 ppt | 10 ppt | passes both |

### City notes
- **Lead**: 0.00109 mg/L (1.09 ppb) 90th-percentile tap lead in EPA SDWIS; meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Max entry-point PFOA of 6.3 ppt exceeds EPA's 4.0 ppt MCL (effective 2029).
- **PFOS (PFAS)**: Max entry-point PFOS of 5.1 ppt exceeds EPA's 4.0 ppt MCL (plus 7.6 ppt PFBS detected in UCMR 5).
- **PFHxS (PFAS)**: Max entry-point PFHxS of 3.8 ppt sits below EPA's 10.0 ppt individual MCL while combining with PFOA/PFOS far past Denmark's 2.0 ppt limit.

## Fort Worth (City of Fort Worth Water Department, 2025)

PWSID `TX2200012` · ~955,900 people · Surface water (Tarrant Regional Water District reservoirs — Lake Worth, Eagle Mountain, Bridgeport, Cedar Creek & Richland-Chambers). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Serves 956k direct residents (plus >30 wholesale Tarrant County suburbs). EPA SDWIS records 3.0 ppb lead (2025, down from 7.0 ppb in 2021) and a Mar 2021 LT2ESWTR violation during Winter Storm Uri, while EPA UCMR 5 breached all three major federal PFAS MCLs: 25.8 ppt PFHxS (2.6x EPA's 10 ppt MCL), 8.3 ppt PFOA, and 7.3 ppt PFOS (prompting TWDB DWSRF-EC PFAS treatment upgrades at South Holly WTP).

**Summary:** 3 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 3 ppb (range 3–7), 90th percentile (EPA SDWIS LCR, period ending 2025-12-31; high = 2021 peak) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 8.3 ppt (range 0–8.3), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 7.3 ppt (range 0–7.3), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 25.8 ppt (range 0–25.8), UCMR 5 max entry-point detection (EPA July 2026 archive) | 10 ppt | 10 ppt | **fails legal limit** |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2021-03-01** (LT1ESWTR (Rule 123) · Surface Water Turbidity / Filtration (LT1ESWTR)): EPA SDWIS health-based filtration / residual-disinfection Treatment Technique violation (code 41) recorded on 2021-03-01. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/TX2200012/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0.003 mg/L (3.0 ppb) 90th-percentile tap lead in 2025 (down from 3.3 ppb in 2022 and 7.0 ppb in 2021).
- **PFOA (PFAS)**: Max entry-point PFOA of 8.3 ppt is 2.1x EPA's 4.0 ppt MCL (effective 2029).
- **PFOS (PFAS)**: Max entry-point PFOS of 7.3 ppt is 1.8x EPA's 4.0 ppt MCL (plus 4.9 ppt PFBS detected in UCMR 5).
- **PFHxS (PFAS)**: Max entry-point PFHxS of 25.8 ppt is 2.6x EPA's 10.0 ppt MCL.

## Houston (Houston Public Works (City of Houston), 2025)

PWSID `TX1010013` · ~2,970,543 people · Surface water & groundwater (Lake Houston, Lake Conroe, Lake Livingston / Trinity & San Jacinto Rivers + wells). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/TX1010013/JSON)

Texas's largest water utility (2.97M residents). EPA UCMR 5 through Sept 2024 recorded non-detect regulated PFAS, yet EPA SDWIS logged 5.0 ppb 90th-percentile lead (Jun 2024, rising from 3.0 ppb in Dec 2023 — right at the Netherlands' 5 ppb cap) and a May 2025 IESWTR turbidity treatment-technique violation.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 5 ppb (range 3–5), 90th percentile (EPA SDWIS LCR, period ending 2024-06-30; low = Dec 2023) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2025-05-01** (IESWTR (Rule 122) · Surface Water Turbidity / Filtration): EPA SDWIS health-based IESWTR turbidity Treatment Technique violation recorded in May 2025. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/TX1010013/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0.005 mg/L (5.0 ppb) 90th-percentile tap lead in Jun 2024 (up from 3.0 ppb Dec 2023); passes EPA's 15 ppb Action Level but sits right on the Netherlands' 5.0 ppb legal cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2024.

## San Antonio (SAWS) (San Antonio Water System (SAWS), 2024)

PWSID `TX0150018` · ~2,643,729 people · Groundwater & surface water (Edwards Aquifer, Carrizo/Vista Ridge pipeline, brackish desal & ASR). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/TX0150018/JSON)

Texas's #2 water utility (2.64M residents), a national leader in drought supply diversification (brackish desalination, aquifer storage & recovery, and recycled-water loops). EPA SDWIS records 0 health-based violations since 2020 and 1.6 ppb lead (2024); EPA UCMR 5 recorded non-detect PFOA/PFOS/PFHxS (3.8 ppt PFBS).

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.6 ppb, 90th percentile (EPA SDWIS LCR, period ending 2024-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0016 mg/L (1.6 ppb) 90th-percentile tap lead in EPA SDWIS (down from 2.25 ppb in 2021); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2023 (3.8 ppt PFBS detected).
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2023.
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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if Texas enforces a stricter or earlier state MCL.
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
