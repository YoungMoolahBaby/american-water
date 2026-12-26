# Alaska drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Alaska Department of Environmental Conservation (DEC) guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (AK city must meet) | Health bar | Gap |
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

## Anchorage, Fairbanks, Juneau, College & Utqiagvik vs. global best-in-class

| Dimension | Anchorage now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| 58.3% of tested Alaskans (332k) over 2024 EPA PFAS MCLs — Anchorage (11.2 ppt PFHxS / 9.1 ppt PFOA), Fairbanks, College & Utqiagvik (46.3 ppt PFOS) | Anchorage (221k): 11.2 ppt PFHxS & 9.1 ppt PFOA; Fairbanks (78k): 5.4 ppt PFOA; College (27k): 10.5 ppt PFHxS & 6.4 ppt PFOA; Utqiagvik (4.9k): 46.3 ppt PFOS & 18.5 ppt PFHxS | 58.3% of UCMR 5 tested Alaska residents (331,575 people) across 4 utilities exceed 2024 federal PFAS limits — driven by legacy airport and military AFFF firefighting foam plumes | **2 ppt sum-of-4-PFAS legal cap across public water supplies** (Denmark) | AFFF firefighting-foam contamination around airports and military installations in Anchorage, Fairbanks, and the Arctic North Slope hits entry-point water supplies well above EPA's 2029 limits and 10x–30x Denmark's 2 ppt cap. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |
| 12.5% of active Alaska CWS with health violations, 76 EPA Serious Violators (18.6%) & 25.6% unmonitored private/rural supply | Anchorage (0.0 ppb lead), Juneau (0.0 ppb), Fairbanks (2.4 ppb) & College (1.0 ppb): near-zero buried lead (only 4 GRR lines statewide), while Utqiagvik logged an Oct 2024 SWTR health violation | 51 of 408 active CWS (14,376 residents) with 3-year health violations, 76 EPA Serious Violators, 188,794 residents outside public supply, plus $868M in separate Alaska Native Village drinking-water needs | **99.83% tap compliance & 6.5% water loss across 10 consolidated regional utilities** (Netherlands) | Extreme subarctic/Arctic distances, thawing permafrost, operator turnover across 408 small off-road community systems, and legacy unpiped villages drive one of the highest Serious Violator rates in the U.S. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=AK&p_systyp=CWS&p_act=Y) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Anchorage (AWWU) | College / West Fairbanks | Fairbanks (Golden Heart) | Juneau | Utqiagvik / Barrow (BUECI) |
|---|---|---|---|---|---|
| Lead | **peak > health** | **fails health** | **fails health** | **peak > health** | ok |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | **FAILS LEGAL** | **FAILS LEGAL** | **FAILS LEGAL** | — | — |
| PFOS (PFAS) | — | — | — | — | **FAILS LEGAL** |
| PFHxS (PFAS) | **FAILS LEGAL** | **FAILS LEGAL** | ok | — | **FAILS LEGAL** |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Anchorage (AWWU) (Anchorage Water and Wastewater Utility (Municipality of Anchorage), 2024)

PWSID `AK2210906` · ~221,351 people · Surface water & groundwater (Eklutna Lake, Ship Creek & supplemental Anchorage wells). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Alaska's largest utility (221k residents — 67% of Alaska's UCMR 5 PFAS exceedance population). EPA SDWIS records 0.0 ppb 90th-percentile tap lead (2024, down from 1.56 ppb in 2021) and 0 health violations since 2020, but EPA UCMR 5 entry-point samples hit 11.2 ppt PFHxS (over EPA's 10 ppt MCL) and 9.1 ppt PFOA (2.3x EPA's 4 ppt MCL) through Oct 2023.

**Summary:** 2 legal failures, 0 pass legal but fail the health bar, 1 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb (range 0–1.56), 90th percentile (EPA SDWIS LCR, period ending 2024-12-31; high = 2021) | 15 ppb | 0 ppb | **peak above health bar** |
| PFOA (PFAS) | 9.1 ppt, EPA UCMR 5 peak entry-point sample (through Oct 2023) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | 11.2 ppt, EPA UCMR 5 peak entry-point sample (through Oct 2023) | 10 ppt | 10 ppt | **fails legal limit** |

### City notes
- **Lead**: 0 mg/L (0.0 ppb) 90th-percentile tap lead in EPA SDWIS (down from 1.56 ppb in 2021); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: 9.1 ppt PFOA peak in EPA UCMR 5 — 2.3x EPA's 4 ppt MCL (effective 2029).
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Oct 2023.
- **PFHxS (PFAS)**: 11.2 ppt PFHxS peak in EPA UCMR 5 — exceeds EPA's 10 ppt PFHxS MCL and MCLG (combined PFHxS+PFOA reaches 20.3 ppt, 10.2x Denmark's 2 ppt cap).

## College / West Fairbanks (College Utilities Corporation, 2025)

PWSID `AK2310900` · ~27,000 people · Purchased groundwater (Tanana River alluvial aquifer via Golden Heart Utilities). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Serves 27k residents in College and West Fairbanks (including the University of Alaska Fairbanks corridor). EPA SDWIS records 1.0 ppb lead (2025, down from 2.2 ppb in 2022) and 0 health violations since 2020, but EPA UCMR 5 entry-point samples through Dec 2024 hit 10.5 ppt PFHxS (above EPA's 10 ppt MCL) and 6.4 ppt PFOA (1.6x EPA's 4 ppt MCL).

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1 ppb (range 1–2.2), 90th percentile (EPA SDWIS LCR, period ending 2025-12-31; high = 2022) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 6.4 ppt, EPA UCMR 5 peak entry-point sample (through Dec 2024) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | 10.5 ppt, EPA UCMR 5 peak entry-point sample (through Dec 2024) | 10 ppt | 10 ppt | **fails legal limit** |

### City notes
- **Lead**: 0.001 mg/L (1.0 ppb) 90th-percentile tap lead in EPA SDWIS (down from 2.2 ppb in 2022); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: 6.4 ppt PFOA peak in EPA UCMR 5 — 1.6x EPA's 4 ppt MCL (effective 2029).
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Dec 2024.
- **PFHxS (PFAS)**: 10.5 ppt PFHxS peak in EPA UCMR 5 — exceeds EPA's 10 ppt PFHxS MCL and MCLG (combined PFOA+PFHxS hits 16.9 ppt).

## Fairbanks (Golden Heart) (Golden Heart Utilities, 2025)

PWSID `AK2310730` · ~78,324 people · Groundwater (Tanana River alluvial aquifer wells). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Alaska's #2 utility serving 78k Interior residents. EPA SDWIS records 2.4 ppb 90th-percentile lead (2025, 2.5 ppb in 2022) and 0 health violations since 2020, while EPA UCMR 5 entry-point samples through Jan 2025 reached 5.4 ppt PFOA (above EPA's 4 ppt MCL) and 8.8 ppt PFHxS (combined 14.2 ppt — 7.1x Denmark's 2 ppt legal cap).

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2.4 ppb (range 2.4–2.5), 90th percentile (EPA SDWIS LCR, period ending 2025-12-31; high = 2022) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 5.4 ppt, EPA UCMR 5 peak entry-point sample (through Jan 2025) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | 8.8 ppt, EPA UCMR 5 peak entry-point sample (through Jan 2025) | 10 ppt | 10 ppt | passes both |

### City notes
- **Lead**: 0.0024 mg/L (2.4 ppb) 90th-percentile tap lead in EPA SDWIS (2.5 ppb in 2022); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap, though above EPA's 0 ppb health goal.
- **PFOA (PFAS)**: 5.4 ppt PFOA peak in EPA UCMR 5 — 1.35x EPA's 4 ppt MCL (effective 2029).
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Jan 2025.
- **PFHxS (PFAS)**: 8.8 ppt PFHxS peak in EPA UCMR 5 — below EPA's 10 ppt MCL, but pushes combined PFOA+PFHxS to 14.2 ppt (7.1x Denmark's 2 ppt cap).

## Juneau (City and Borough of Juneau Water Utility, 2025)

PWSID `AK2110342` · ~38,526 people · Surface water & groundwater (Salmon Creek Reservoir & Last Chance Basin wells). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/AK2110342/JSON)

Alaska's state capital (38.5k residents). Clean across primary federal checks: 0.0 ppb 90th-percentile tap lead (2025, down from 0.6 ppb in 2022), non-detect regulated PFAS across EPA UCMR 5 monitoring through Aug 2025, and 0 SDWIS health violations since 2020.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 1 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb (range 0–0.6), 90th percentile (EPA SDWIS LCR, period ending 2025-12-31; high = 2022) | 15 ppb | 0 ppb | **peak above health bar** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0 mg/L (0.0 ppb) 90th-percentile tap lead in EPA SDWIS (0.6 ppb in 2022).
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Aug 2025.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Aug 2025.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through Aug 2025.

## Utqiagvik / Barrow (BUECI) (Barrow Utilities and Electric Cooperative, Inc. (BUECI), 2026)

PWSID `AK2320078` · ~4,900 people · Surface water (Isatkoak Lagoon, Arctic North Slope). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

America's northernmost public water utility (4,900 Arctic residents). Tap lead is 0.0 ppb (2026), yet EPA UCMR 5 samples through Dec 2024 hit 46.3 ppt PFOS (11.6x EPA's 4 ppt MCL) and 18.5 ppt PFHxS (1.85x EPA's 10 ppt MCL — the worst regulated PFAS peak in Alaska), alongside an Oct 2024 EPA SDWIS SWTR filtration/disinfection health violation.

**Summary:** 2 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2026-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | 46.3 ppt, EPA UCMR 5 peak entry-point sample (through Dec 2024) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 18.5 ppt, EPA UCMR 5 peak entry-point sample (through Dec 2024) | 10 ppt | 10 ppt | **fails legal limit** |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2024-10-01** (SWTR (Rule 121) · Surface Water Treatment / Filtration): EPA SDWIS health-based Surface Water Treatment Rule (SWTR) Treatment Technique violation (code 41) recorded in Oct 2024. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/AK2320078/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0 mg/L (0.0 ppb) 90th-percentile tap lead in EPA SDWIS across 2023, 2025, and 2026.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Dec 2024.
- **PFOS (PFAS)**: 46.3 ppt PFOS peak in EPA UCMR 5 — 11.6x EPA's 4 ppt MCL (effective 2029) and 23x Denmark's 2 ppt sum-of-4-PFAS cap.
- **PFHxS (PFAS)**: 18.5 ppt PFHxS peak in EPA UCMR 5 — 1.85x EPA's 10 ppt PFHxS MCL and MCLG (combined PFOS+PFHxS reaches 64.8 ppt).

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (effective 2029). Alaska DEC adopts federal EPA MCLs.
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
