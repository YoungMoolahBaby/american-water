# Nebraska drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Nebraska state health/environmental agency guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (NE city must meet) | Health bar | Gap |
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

## Omaha (M.U.D.), Lincoln, Grand Island, North Platte & Hastings vs. global best-in-class

| Dimension | Omaha (M.U.D.) now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| Omaha (12.3 ppb, >2027 EPA 10 ppb LCRI cap), North Platte (7.59 ppb) & Hastings (7.5 ppb) lead spikes across 55,754 lead/GRR pipes | Omaha M.U.D. (660k): 12.3 ppb lead (2025, up from 7.59 ppb in 2022 — exceeds EPA's Nov 2027 10 ppb bar); Lincoln (296k): 4.5 ppb | Three of Nebraska's top cities breach Netherlands' 5 ppb cap (Omaha 12.3 ppb, North Platte 7.59 ppb, Hastings 7.5 ppb) amid 55,754 projected lead/GRR lines (27.6 per 1,000) | **5.0 ppb legal lead cap & near-zero buried lead service lines** (Netherlands) | Nebraska's heavy legacy lead-pipe density (23,971 lead + 31,783 GRR lines) pushes Omaha M.U.D. above EPA's 2027 10 ppb limit and puts North Platte and Hastings above Europe's 5 ppb bar. [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/NE3105507/JSON) |
| Grand Island (24.6 ppt PFHxS + 2025 Uranium MCLs), North Platte (17.0 ppt PFOS) & Hastings (2024 Nitrate MCL + 6.6 ppt PFOS) | Omaha & Lincoln: non-detect PFAS; statewide: 108,085 residents across 4 utilities > EPA PFAS limits | Grand Island (51k, EPA Serious Violator): 24.6 ppt PFHxS, 7.5 ppt PFOS & two 2025 Uranium MCL violations; North Platte: 17.0 ppt PFOS; Hastings: Apr 2024 Nitrate MCL violation & 6.6 ppt PFOS | **2.0 ppt legal PFAS limit, national aquifer protection & 97 L/day home use** (Denmark) | Intensive row-crop fertilizer leaching across the Platte and Big Blue basins drives widespread groundwater nitrate and uranium mobilization alongside AFFF/industrial PFAS plumes. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Grand Island | Hastings, NE | Lincoln | North Platte | Omaha (M.U.D.) |
|---|---|---|---|---|---|
| Lead | **fails health** | **fails health** | **fails health** | **fails health** | **fails health** |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | — | — | — | — |
| PFOS (PFAS) | **FAILS LEGAL** | **FAILS LEGAL** | — | **FAILS LEGAL** | — |
| PFHxS (PFAS) | **FAILS LEGAL** | ok | — | ok | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | **FAILS LEGAL** | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Grand Island (City of Grand Island Utilities Department, 2025)

PWSID `NE3107902` · ~51,478 people · Groundwater (Platte River valley municipal wellfield). [Water quality report](https://data.epa.gov/efservice/VIOLATION/PWSID/NE3107902/IS_HEALTH_BASED_IND/Y/JSON)

Central Nebraska hub (51k residents) listed as an EPA Serious Violator after recording two consecutive Combined Uranium MCL violations in Q3 and Q4 2025 (code 02/4006/340). EPA UCMR 5 also detected 24.6 ppt PFHxS (2.5x EPA's 10 ppt MCL) and 7.5 ppt PFOS (1.9x EPA's 4 ppt MCL) through Oct 2023. Tap lead is 1.98 ppb (2025).

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.98 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | 7.5 ppt, EPA UCMR 5 peak entry-point sample (through Oct 2023) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 24.6 ppt, EPA UCMR 5 peak entry-point sample (through Oct 2023) | 10 ppt | 10 ppt | **fails legal limit** |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2025-10-01** (Radionuclides Rule (Rule 340) · Combined Uranium): Two consecutive EPA SDWIS Combined Uranium MCL violations at 32 ug/L (vs. 30 ug/L federal MCL, code 02/4006) recorded in Jul and Oct 2025 (EPA Serious Violator). [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/NE3107902/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0.00198 mg/L (1.98 ppb) 90th-percentile tap lead in EPA SDWIS; meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Oct 2023 (4.8 ppt PFBS also detected).
- **PFOS (PFAS)**: 7.5 ppt PFOS peak in EPA UCMR 5 — 1.9x EPA's 4 ppt MCL (effective 2029).
- **PFHxS (PFAS)**: 24.6 ppt PFHxS peak in EPA UCMR 5 — 2.5x EPA's 10 ppt PFHxS MCL and MCLG (combined PFHxS+PFOS reaches 32.1 ppt, 16x Denmark's 2 ppt legal cap).

## Hastings, NE (Hastings Utilities, 2026)

PWSID `NE3100101` · ~24,927 people · Groundwater (High Plains / Ogallala aquifer wells with ASR nitrate-management project). [Water quality report](https://data.epa.gov/efservice/VIOLATION/PWSID/NE3100101/IS_HEALTH_BASED_IND/Y/JSON)

South-central Nebraska hub (25k residents) facing a triple tap challenge: EPA SDWIS records an Apr 2024 Nitrate-Nitrite MCL violation (code 01/1038/331) and 7.5 ppb 90th-percentile tap lead (June 2026, failing Netherlands' 5 ppb cap, up from 5.99 ppb in 2025), while EPA UCMR 5 detected 6.6 ppt PFOS (>4 ppt EPA MCL) and 6.0 ppt PFHxS.

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 7.5 ppb, 90th percentile (EPA SDWIS LCR, period ending 2026-06-30) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | 6.6 ppt, EPA UCMR 5 peak entry-point sample (through Oct 2023) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 6 ppt, EPA UCMR 5 peak entry-point sample (through Oct 2023) | 10 ppt | 10 ppt | passes both |
| Nitrate (as N) | 11 ppm, EPA SDWIS Nitrate-Nitrite MCL violation (Apr 2024 = 11.0 mg/L vs. 10.0 mg/L federal acute MCL) | 10 ppm | 10 ppm | **fails legal limit** |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2024-04-01** (Nitrate Rule (Rule 331) · Nitrate-Nitrite): EPA SDWIS acute Nitrate-Nitrite MCL violation at 11.0 mg/L (code 01/1038 vs. 10.0 mg/L federal MCL) recorded in April 2024. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/NE3100101/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0.0075 mg/L (7.5 ppb) 90th-percentile tap lead in EPA SDWIS (up from 5.99 ppb in 2025); meets EPA's 15 ppb Action Level but fails Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Oct 2023.
- **PFOS (PFAS)**: 6.6 ppt PFOS peak in EPA UCMR 5 — 1.65x EPA's 4 ppt MCL (effective 2029).
- **PFHxS (PFAS)**: 6.0 ppt PFHxS peak in EPA UCMR 5 — combined PFOS+PFHxS reaches 12.6 ppt (6.3x Denmark's 2 ppt legal cap).
- **Nitrate (as N)**: Exceeded EPA's 10.0 ppm acute federal Nitrate-Nitrite MCL in Apr 2024, reflecting intensive Platte/Ogallala agricultural nitrate loading.

## Lincoln (Lincoln Transportation and Utilities — Lincoln Water System, 2025)

PWSID `NE3110926` · ~296,000 people · Groundwater under surface influence (Platte River alluvial wellfield near Ashland). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/NE3110926/JSON)

Nebraska's capital city utility (296k residents supplied via pipeline from the Platte River wellfield near Ashland). EPA SDWIS records 0 health-based violations since 2020 and 4.5 ppb 90th-percentile tap lead (2025, up from 1.8 ppb in 2022 — approaching Netherlands' 5 ppb cap), while EPA UCMR 5 recorded non-detect regulated PFAS.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 4.5 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0045 mg/L (4.5 ppb) 90th-percentile tap lead in EPA SDWIS (up from 1.8 ppb in 2022); meets EPA's 15 ppb Action Level and sits just under Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2023.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2023.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Sept 2023.

## North Platte (City of North Platte Municipal Light & Water, 2025)

PWSID `NE3111106` · ~25,000 people · Groundwater (Platte Valley & Ogallala alluvial municipal wells). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Western-central Nebraska hub (25k residents) showing dual lead and PFAS gaps: EPA SDWIS 90th-percentile tap lead hit 7.59 ppb in 2025 (failing Netherlands' 5 ppb cap, up from 5.66 ppb in 2022), while EPA UCMR 5 detected 17.0 ppt PFOS (4.25x EPA's 4 ppt MCL) and 6.5 ppt PFHxS through Dec 2023.

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 7.59 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | 17 ppt, EPA UCMR 5 peak entry-point sample (through Dec 2023) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 6.5 ppt, EPA UCMR 5 peak entry-point sample (through Dec 2023) | 10 ppt | 10 ppt | passes both |

### City notes
- **Lead**: 0.00759 mg/L (7.59 ppb) 90th-percentile tap lead in EPA SDWIS (up from 5.66 ppb in 2022); meets EPA's 15 ppb Action Level but fails Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Dec 2023.
- **PFOS (PFAS)**: 17.0 ppt PFOS peak in EPA UCMR 5 — 4.25x EPA's 4 ppt MCL (effective 2029).
- **PFHxS (PFAS)**: 6.5 ppt PFHxS peak in EPA UCMR 5 — below EPA's 10 ppt MCL, but combined PFOS+PFHxS reaches 23.5 ppt (11.7x Denmark's 2 ppt legal cap).

## Omaha (M.U.D.) (Metropolitan Utilities District of Omaha (M.U.D.), 2025)

PWSID `NE3105507` · ~660,000 people · Surface water & alluvial groundwater (Missouri River & Platte River wellfields). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/NE3105507/JSON)

Nebraska's largest public utility (660k residents across the Omaha metro). While EPA UCMR 5 recorded non-detect PFAS through May 2025 and 0 SDWIS health violations since 2020, 90th-percentile tap lead jumped to 12.3 ppb in 2025 (up from 7.59 ppb in 2022 and 7.34 ppb in 2019) — exceeding EPA's Nov 2027 10 ppb LCRI Action Level and 2.5x Netherlands' 5 ppb cap.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 12.3 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0123 mg/L (12.3 ppb) 90th-percentile tap lead in EPA SDWIS (surged from 7.59 ppb in 2022 and 7.34 ppb in 2019); below EPA's current 15 ppb Action Level but already breaches EPA's Nov 2027 10 ppb LCRI bar and 2.5x Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through May 2025.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through May 2025.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through May 2025.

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if Nebraska enforces a stricter or earlier state MCL.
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
