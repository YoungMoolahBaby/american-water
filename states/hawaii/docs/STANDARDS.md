# Hawaii drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Hawaii Department of Health (DOH) Safe Drinking Water Branch guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (HI city must meet) | Health bar | Gap |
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

## Honolulu, Waipahu-Ewa, Wailuku (Maui), Hilo & Lihue-Kapaa vs. global best-in-class

| Dimension | Honolulu now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| 545 L/day island home use (3.9x Singapore's 141 L/day) & Oʻahu Red Hill aquifer redundancy shock | Honolulu (631k): 0.0 ppb lead & 3.0 ppt PFHxS (passes EPA 10 ppt, >Denmark 2 ppt cap); Waipahu-Ewa, Wailuku (Maui), Hilo & Lihue-Kapaa: 0.0 ppb lead, ND PFAS & 0 SDWIS violations | 545 L/person/day public-supply residential use across finite volcanic island aquifers; Nov 2021 Red Hill Navy fuel spill forced Honolulu BWS to shut down Halawa Shaft (20% of urban Honolulu capacity) | **141 L/day urban home use, 100% WHO tap compliance & 65% weather-proof NEWater/desalination capacity** (Singapore) | Hawaii's volcanic basalt aquifers deliver clean baseline tap water (100% 3-year ECHO compliance, 0 UCMR 5 PFAS exceedances, 0 projected lead lines), but 545 L/day consumption and military fuel/legacy plantation plumes leave island supply margins thin. [source](https://doi.org/10.5066/F7TB15V5) |
| $5.6B ($3,908/person) 20-year water/sewer backlog & ~88,000 unlined cesspools threatening coastal reefs and groundwater | All 5 major county systems across Oʻahu, Maui, Hawaiʻi Island, and Kauaʻi hold 0 SDWIS health violations since 2020 and 0.0 ppb tap lead | $3.34B clean-water need (CWNS: #4 highest per-capita secondary treatment & conveyance backlog in U.S.) + $2.31B drinking-water need (DWINSA), alongside Act 125's 2050 deadline to convert ~88,000 cesspools | **99.83% tap compliance & unified sewer/drinking-water asset management across consolidated public utilities** (Netherlands) | Unlined cesspools discharge raw sewage directly into volcanic soils and coastal waters on Big Island, Maui, Kauaʻi, and rural Oʻahu, driving $3,908/resident in combined 20-year water and wastewater capital needs. [source](https://www.epa.gov/system/files/other-files/2023-09/7th%20DWINSA%20Total%20Need.xlsx) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Hilo (Hawaiʻi Island) | Honolulu–Windward–Pearl Harbor (BWS) | Lihue–Kapaa (Kauaʻi) | Wailuku / Central Maui | Waipahu–Ewa–Waianae (Oʻahu) |
|---|---|---|---|---|---|
| Lead | ok | ok | ok | ok | ok |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | — | — | — | — |
| PFOS (PFAS) | — | — | — | — | — |
| PFHxS (PFAS) | — | ok | — | — | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Hilo (Hawaiʻi Island) (County of Hawaiʻi Department of Water Supply, 2024)

PWSID `HI0000101` · ~39,477 people · Groundwater & surface water (Hilo basal wells & Wailuku River mountain intakes). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/HI0000101/JSON)

Largest public water system on Hawaiʻi Island (39.5k residents). Clean across primary federal checks: 0.0 ppb 90th-percentile lead (2022, also 0.0 ppb in 2019), non-detect regulated PFAS through Oct 2024, and 0 SDWIS health violations since 2020 — though Big Island holds the majority of Hawaii's unlined cesspools and rural catchment households.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2022-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0 mg/L (0.0 ppb) 90th-percentile tap lead in EPA SDWIS across 2016, 2019, and 2022.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Oct 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Oct 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through Oct 2024.

## Honolulu–Windward–Pearl Harbor (BWS) (Honolulu Board of Water Supply (BWS), 2025)

PWSID `HI0000331` · ~631,389 people · Groundwater (Oʻahu volcanic basalt aquifers, shafts & artesian wells). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Hawaii's largest utility (631k Oʻahu residents). Honolulu BWS Water Quality Reports & EPA SDWIS record 0.0 ppb (ND) 90th-percentile tap lead and 0 health violations since 2020, and EPA UCMR 5 through Dec 2025 passed all 2024 EPA PFAS limits — detecting 3.0 ppt PFHxS (below EPA's 10 ppt MCL, though above Denmark's 2 ppt sum-of-4-PFAS cap). BWS shut down its Halawa Shaft (~20% of urban Honolulu supply) after the Nov 2021 Red Hill Navy fuel spill.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (Honolulu BWS 2024 Water Quality Report & EPA SDWIS LCR) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | 3 ppt, EPA UCMR 5 peak entry-point sample (through Dec 2025) | 10 ppt | 10 ppt | passes both |

### City notes
- **Lead**: Non-detect (0.0 ppb) 90th-percentile tap lead with 0 sites above EPA's 15 ppb Action Level; Hawaii reported 419 lead/GRR service lines statewide in EPA's Sept 2025 inventory.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Dec 2025.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Dec 2025.
- **PFHxS (PFAS)**: 3.0 ppt PFHxS detected in EPA UCMR 5 — passes EPA's 10 ppt MCL and MCLG, though above Denmark's 2 ppt sum-of-4-PFAS legal cap.

## Lihue–Kapaa (Kauaʻi) (County of Kauaʻi Department of Water, 2024)

PWSID `HI0000400` · ~34,854 people · Surface water & groundwater (Wailua/Kapaia surface treatment & Kauaʻi volcanic wells). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/HI0000400/JSON)

Kauaʻi's largest public water system serving 34.9k East/Central Kauaʻi residents. Clean across primary federal checks: 0.0 ppb 90th-percentile lead (2021, also 0.0 ppb in 2018), non-detect regulated PFAS through Jul 2024, and 0 SDWIS health violations since 2020.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2021-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0 mg/L (0.0 ppb) 90th-percentile tap lead in EPA SDWIS across 2018 and 2021.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Jul 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Jul 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through Jul 2024.

## Wailuku / Central Maui (Maui County Department of Water Supply, 2023)

PWSID `HI0000212` · ~74,511 people · Surface water & groundwater (Iao Aquifer wells & Waihee/Iao mountain streams). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/HI0000212/JSON)

Maui's largest public water system serving 74.5k Central Maui residents (Wailuku, Kahului, Kihei corridor). Clean across primary federal checks: 0.0 ppb lead (2018), non-detect regulated PFAS through Dec 2023, and 0 SDWIS health violations since 2020 — while Maui's CWRM-designated Iao aquifer faces drought and wildfire-recovery infrastructure demands.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2018-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0 mg/L (0.0 ppb) 90th-percentile tap lead in EPA SDWIS.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Dec 2023.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Dec 2023.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through Dec 2023.

## Waipahu–Ewa–Waianae (Oʻahu) (Honolulu Board of Water Supply (BWS), 2023)

PWSID `HI0000335` · ~217,479 people · Groundwater (Pearl Harbor & Ewa basalt aquifers, plus planned Kalaeloa desalination). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/HI0000335/JSON)

Hawaii's #2 public water system serving 217k West Oʻahu residents. Clean across primary federal checks: 0.0 ppb 90th-percentile lead (2018), non-detect regulated PFAS across EPA UCMR 5 monitoring through Nov 2023, and 0 SDWIS health violations since 2020 — though West Oʻahu faces long-term aquifer chloride and growth pressure.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2018-12-31) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0 mg/L (0.0 ppb) 90th-percentile tap lead in EPA SDWIS.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Nov 2023.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Nov 2023.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through Nov 2023.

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (effective 2029). Hawaii DOH adopts federal EPA PFAS MCLs.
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
