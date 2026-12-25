# Nevada drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Nevada state health/environmental agency guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (NV city must meet) | Health bar | Gap |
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

## Las Vegas, Reno/Sparks (TMWA), North Las Vegas, Henderson & Elko vs. global best-in-class

| Dimension | Las Vegas (LVVWD) now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| Reno/Sparks (20.0 ppt PFOS / 15.0 ppt PFHxS) & Elko (46.0 ppt PFOS / 29.0 ppt PFHxS) plus 463 L/day arid home use | Las Vegas (LVVWD), North Las Vegas & Henderson (SNWA Lake Mead, 2.25M): non-detect PFAS; statewide: 488,064 residents (16.0%) > EPA PFAS limits | Elko (23k): 46.0 ppt PFOS / 29.0 ppt PFHxS / 5.9 ppt PFOA; Reno/Sparks TMWA (442k): 20.0 ppt PFOS / 15.0 ppt PFHxS / 5.5 ppt PFOA | **141 L/day urban home use (Singapore) & 87% wastewater reuse (Israel)** (Singapore) | Three northern Nevada utilities (TMWA Reno, Elko, Fernley) breach federal PFAS limits across 488k residents while statewide residential water use (463 L/day) still more than triples Singapore's 141 L/day arid benchmark despite SNWA's indoor recycling. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |
| 26 health-violating rural CWS (12.3%) & 19 EPA Serious Violators outside the Las Vegas SNWA grid | Las Vegas (2.08 ppb lead), North Las Vegas (1.38 ppb), Henderson (3.8 ppb) & Reno (0.0 ppb): 0 SDWIS health violations since 2020 | 26 of 211 active Nevada CWS (12.3%, 16,029 residents) with 3-year health violations & 19 EPA Serious Violators in small desert arsenic/nitrate communities | **99.83% tap compliance across 10 consolidated regional public utilities** (Netherlands) | While SNWA's regional scale delivers zero-violation tap compliance to 2.25M southern Nevadans, tiny rural desert groundwater towns struggle with naturally occurring arsenic, fluoride, and treatment costs. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=NV&p_systyp=CWS&p_act=Y) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Elko | Henderson | Las Vegas (LVVWD) | North Las Vegas | Reno / Sparks (TMWA) |
|---|---|---|---|---|---|
| Lead | **fails health** | **fails health** | **fails health** | **fails health** | ok |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | **FAILS LEGAL** | — | — | — | **FAILS LEGAL** |
| PFOS (PFAS) | **FAILS LEGAL** | — | — | — | **FAILS LEGAL** |
| PFHxS (PFAS) | **FAILS LEGAL** | — | — | — | **FAILS LEGAL** |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Elko (City of Elko Water Department, 2025)

PWSID `NV0000272` · ~23,000 people · Groundwater (Humboldt River basin municipal wells). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Northeastern Nevada regional hub (23k residents) and the highest PFAS concentration detected in Nevada's UCMR 5 monitoring: 46.0 ppt PFOS (11.5x EPA's 4 ppt MCL), 29.0 ppt PFHxS (2.9x EPA's 10 ppt MCL), and 5.9 ppt PFOA (>4 ppt MCL) through Jan 2025. Tap lead is 3.0 ppb (2025) with 0 SDWIS health violations since 2020.

**Summary:** 3 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 3 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 5.9 ppt, EPA UCMR 5 peak entry-point sample (through Jan 2025) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 46 ppt, EPA UCMR 5 peak entry-point sample (through Jan 2025) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 29 ppt, EPA UCMR 5 peak entry-point sample (through Jan 2025) | 10 ppt | 10 ppt | **fails legal limit** |

### City notes
- **Lead**: 0.003 mg/L (3.0 ppb) 90th-percentile tap lead in EPA SDWIS (unchanged from 3.0 ppb in 2022); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: 5.9 ppt PFOA peak in EPA UCMR 5 — exceeds EPA's 4 ppt MCL (effective 2029).
- **PFOS (PFAS)**: 46.0 ppt PFOS peak in EPA UCMR 5 — 11.5x EPA's 4 ppt MCL (effective 2029) and 23x Denmark's 2 ppt sum-of-4-PFAS legal cap.
- **PFHxS (PFAS)**: 29.0 ppt PFHxS peak in EPA UCMR 5 — 2.9x EPA's 10 ppt PFHxS MCL and MCLG (15.0 ppt PFBS also detected).

## Henderson (City of Henderson Department of Utility Services (SNWA member), 2025)

PWSID `NV0000076` · ~336,534 people · Purchased surface water (SNWA Lake Mead / Colorado River). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/NV0000076/JSON)

Serves 337k residents southeast of Las Vegas as an SNWA member utility. EPA SDWIS records 0 health-based violations since 2020 and 3.8 ppb 90th-percentile tap lead (2025, up from 2.0 ppb in 2022), while EPA UCMR 5 recorded non-detect regulated PFAS through June 2025.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 3.8 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0038 mg/L (3.8 ppb) 90th-percentile tap lead in EPA SDWIS (up from 2.0 ppb in 2022); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through June 2025.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through June 2025.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through June 2025.

## Las Vegas (LVVWD) (Las Vegas Valley Water District (SNWA member), 2025)

PWSID `NV0000090` · ~1,539,277 people · Purchased surface water & groundwater (SNWA Lake Mead / Colorado River ~90% + Las Vegas Valley wells). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/NV0000090/JSON)

Nevada's largest water utility (1.54M residents across Las Vegas and unincorporated Clark County), supplied by SNWA's regional Lake Mead treatment plants. EPA SDWIS records 0 health-based violations since 2020 and 2.08 ppb 90th-percentile tap lead (2025), while EPA UCMR 5 recorded non-detect regulated PFAS through Dec 2025.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2.08 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.00208 mg/L (2.08 ppb) 90th-percentile tap lead in EPA SDWIS; meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Dec 2025.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Dec 2025.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Dec 2025.

## North Las Vegas (City of North Las Vegas Utilities Department (SNWA member), 2025)

PWSID `NV0000175` · ~376,515 people · Purchased surface water & groundwater (SNWA Lake Mead / Colorado River + local wells). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/NV0000175/JSON)

Serves 377k residents as a founding SNWA member utility. EPA SDWIS records 0 health-based violations since 2020 and 1.38 ppb 90th-percentile tap lead (2024), while EPA UCMR 5 recorded non-detect regulated PFAS through Nov 2025.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.38 ppb, 90th percentile (EPA SDWIS LCR, period ending 2024-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.00138 mg/L (1.38 ppb) 90th-percentile tap lead in EPA SDWIS; meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Nov 2025.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Nov 2025.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Nov 2025.

## Reno / Sparks (TMWA) (Truckee Meadows Water Authority (TMWA), 2025)

PWSID `NV0000190` · ~442,000 people · Surface water & groundwater (Truckee River ~85% + Washoe Valley production wells). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Northern Nevada's regional water utility (442k residents across Reno, Sparks, and Washoe County) — representing over 90% of Nevada's statewide UCMR 5 PFAS exposure. Entry-point groundwater samples hit 20.0 ppt PFOS (5x EPA MCL), 15.0 ppt PFHxS (>10 ppt MCL), and 5.5 ppt PFOA (>4 ppt MCL) through Aug 2024. Tap lead is 0.0 ppb (2025) with 0 SDWIS health violations since 2020.

**Summary:** 3 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | 5.5 ppt, EPA UCMR 5 peak entry-point sample (through Aug 2024) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 20 ppt, EPA UCMR 5 peak entry-point sample (through Aug 2024) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 15 ppt, EPA UCMR 5 peak entry-point sample (through Aug 2024) | 10 ppt | 10 ppt | **fails legal limit** |

### City notes
- **Lead**: 0.0 mg/L (non-detect 90th percentile) in EPA SDWIS; meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: 5.5 ppt PFOA peak in EPA UCMR 5 — exceeds EPA's 4 ppt MCL (effective 2029).
- **PFOS (PFAS)**: 20.0 ppt PFOS peak in EPA UCMR 5 — 5x EPA's 4 ppt MCL (effective 2029) and 10x Denmark's 2 ppt sum-of-4-PFAS legal cap.
- **PFHxS (PFAS)**: 15.0 ppt PFHxS peak in EPA UCMR 5 — exceeds EPA's 10 ppt PFHxS MCL and MCLG (5.7 ppt PFBS also detected).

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if Nevada enforces a stricter or earlier state MCL.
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
