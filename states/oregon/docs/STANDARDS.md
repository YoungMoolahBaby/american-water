# Oregon drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Oregon Health Authority (OHA Drinking Water Services) guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (OR city must meet) | Health bar | Gap |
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

## Portland Metro vs. global best-in-class

| Dimension | Portland now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| Tap lead from soft mountain water & indoor solder (0 lead service lines) | Portland: 5.01 ppb 90th pct (2026, 0 lead service lines); Tualatin Valley: 5.3 ppb | Tualatin Valley: 5.3 ppb; Portland: 5.01 ppb; Eugene: 4.5 ppb (all fail or near Dutch 5 ppb cap) | **5.0 ppb legal cap; mineralized non-corrosive distribution** (Netherlands) | Even with zero projected lead service lines statewide, naturally soft Bull Run mountain water still leaches indoor pre-1985 lead solder and brass — pushing Portland (5.01 ppb) and Tualatin Valley (5.3 ppb) slightly over the Netherlands' 5 ppb cap despite Portland's Improved Corrosion Control plant. [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/OR4100657/JSON) |
| Central Oregon PFAS, 396 L/day home use & 60 rural Serious Violators | Portland: non-detect PFAS; OR home use: 396 L/person/day (4.1x Denmark) | Bend: 7.9 ppt PFOA (nearly 2x EPA 4 ppt MCL & 4x Denmark 2 ppt cap); 60 rural Serious Violators | **2.0 ppt PFAS cap; 97 L/day home use; 99.83% compliance (Netherlands)** (Denmark & Netherlands) | Cascade snowmelt watersheds keep Willamette Valley cities non-detect for PFAS, yet Bend hit 7.9 ppt PFOA, 60 rural systems sit on EPA's Serious Violator list, and statewide home water use averages 396 L/day. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Bend | Eugene (EWEB) | Portland | Salem | Tualatin Valley (Beaverton / Aloha) |
|---|---|---|---|---|---|
| Lead | ok | **fails health** | **fails health** | **fails health** | **fails health** |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | **FAILS LEGAL** | — | — | — | — |
| PFOS (PFAS) | — | — | — | — | — |
| PFHxS (PFAS) | — | — | — | — | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Bend (City of Bend Water Utility, 2024)

PWSID `OR4100100` · ~77,704 people · Surface water (Bridge Creek / Cascade snowmelt) & Deschutes Basin groundwater wells. [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Central Oregon's fast-growing hub holds 90th-percentile tap lead at 0.0 ppb (2017–2023) with zero recent SDWA health violations, but EPA UCMR 5 detected 7.9 ppt PFOA (nearly 2x EPA's 4.0 ppt federal MCL) plus 8.7 ppt PFPeA.

**Summary:** 1 legal failure, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, EPA SDWIS LCR 90th percentile (0.0 ppb across 2017, 2020, and 2023 compliance cycles) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | 7.9 ppt (range 0–7.9), EPA UCMR 5 July 2026 archive entry-point peak (May 2023; 600 records through May 2024, alongside 8.7 ppt PFPeA, 4.7 ppt PFHxA, 4.2 ppt PFHpA) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Meets EPA's 0 ppb health goal at the 90th percentile; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Nearly 2x EPA's 4.0 ppt federal PFOA MCL (effective 2029) and 4x Denmark's 2 ppt sum-of-4-PFAS cap.
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (600 records through May 2024; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (600 records through May 2024; all below 3.0 ppt MRL).

## Eugene (EWEB) (Eugene Water & Electric Board (EWEB), 2024)

PWSID `OR4100287` · ~176,000 people · Surface water (McKenzie River — Hayden Bridge Filtration Plant). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/OR4100287/JSON)

McKenzie River water tests non-detect for PFAS across 120 UCMR 5 records with zero recent EPA health violations, while soft Cascade water keeps 90th-percentile tap lead at 4.5 ppb (Dec 2024; 5.11 ppb in 2018).

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 4.5 ppb (range 2.8–5.11), EPA SDWIS LCR 90th percentile (4.5 ppb in Dec 2024; 2.8 ppb in 2021; 5.11 ppb in 2018) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA and Dutch 5 ppb caps in the latest cycle; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Nov 2023; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Nov 2023; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Nov 2023; all below 3.0 ppt MRL).

## Portland (Portland Water Bureau, 2026)

PWSID `OR4100657` · ~666,200 people · Protected mountain watershed (Bull Run Watershed — unfiltered, filtration plant under construction) & Columbia South Shore Well Field. [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/OR4100657/JSON)

Protected Bull Run water tests non-detect for PFAS across 180 UCMR 5 records and Portland has zero buried lead service lines, yet naturally soft water leaching indoor pre-1985 solder keeps 90th-percentile tap lead at 5.01 ppb (2026 — just over the Dutch 5 ppb cap) while Portland builds a >$2B filtration plant under federal Cryptosporidium compliance order.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 5.01 ppb (range 4.4–5.01), EPA SDWIS LCR 90th percentile (5.01 ppb in 2026; 4.89 ppb in 2025; 4.4 ppb in 2024) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA's 15 ppb action level (and Improved Corrosion Control sharply cut historic >15 ppb peaks), yet sits just above the Netherlands' 5.0 ppb legal cap purely from indoor plumbing corrosion despite zero lead service lines.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (180 records through Oct 2024; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (180 records through Oct 2024; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (180 records through Oct 2024; all below 3.0 ppt MRL).

## Salem (City of Salem Public Works, 2025)

PWSID `OR4100731` · ~199,820 people · Surface water (North Santiam River — Geren Island ozone & slow-sand filtration plant). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/OR4100731/JSON)

Following its 2018 cyanotoxin advisory, Salem added ozone treatment at Geren Island; tap lead fell from 5.6 ppb (2023) down to 2.0 ppb (Dec 2025) alongside non-detect PFAS across 180 UCMR 5 records and zero recent EPA health violations.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2 ppb (range 2–5.6), EPA SDWIS LCR 90th percentile (2.0 ppb in Dec 2025; down from 2.4 ppb in 2024 and 5.6 ppb in 2023) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Dropped cleanly below the Dutch 5 ppb cap after 2023; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (180 records through May 2024; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (180 records through May 2024; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (180 records through May 2024; all below 3.0 ppt MRL).

## Tualatin Valley (Beaverton / Aloha) (Tualatin Valley Water District (TVWD), 2026)

PWSID `OR4100665` · ~224,600 people · Purchased Bull Run surface water, Joint Water Commission (Tualatin River) & Willamette Water Supply. [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/OR4100665/JSON)

Serving 225k western Portland-metro residents with non-detect PFAS across 300 UCMR 5 records and zero recent EPA health violations, TVWD's 90th-percentile tap lead climbed from 3.7 ppb (2024) to 5.3 ppb (2026) — exceeding the Dutch 5 ppb cap despite zero lead service lines.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 5.3 ppb (range 3.7–5.3), EPA SDWIS LCR 90th percentile (5.3 ppb in 2026; up from 4.5 ppb in 2025 and 3.7 ppb in 2024) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA's 15 ppb action level, but exceeds the Netherlands' 5.0 ppb legal cap in the latest 2026 round.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (300 records through Apr 2024; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (300 records through Apr 2024; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (300 records through Apr 2024; all below 3.0 ppt MRL).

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if Oregon enforces a stricter or earlier state MCL.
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
