# Ohio drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Ohio Environmental Protection Agency (Ohio EPA) guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (OH city must meet) | Health bar | Gap |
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

## Columbus & Cleveland vs. global best-in-class

| Dimension | Columbus now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| PFAS in major river & reservoir metros | Columbus: 5.3 ppt PFOA (2024); 3.83M Ohioans (38.7% tested) > EPA 4 ppt MCL | Akron: 7.3 ppt PFOA; Cincinnati: 6.1 ppt PFOS; Columbus: 5.3 ppt PFOA | **2.0 ppt legal limit (sum of 4 PFAS)** (Denmark) | Three of Ohio's five largest metro utilities (Columbus, Cincinnati, Akron) recorded UCMR 5 PFAS peaks above EPA's 2024 4 ppt MCL — 2.6x to 3.7x Denmark's 2 ppt sum-of-4-PFAS legal limit — while Lake Erie hubs (Cleveland, Toledo) tested non-detect. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |
| Buried lead service line inventory | Columbus: 1.2 ppb 90th pct; 406,565 projected OH lead/GRR lines (34.2/1k) | Akron: 2.67 ppb; Cincinnati: 2.05 ppb (406,565 buried lines statewide — top 3 U.S. density) | **5.0 ppb legal cap; near-zero lead service lines** (Netherlands) | Strong orthophosphate corrosion control keeps 90th-percentile tap lead low across Ohio's five largest cities (0.0–2.67 ppb), masking 406,565 buried lead/GRR pipes (34.2 per 1,000 residents) that still risk disturbance spikes until physically removed. [source](https://www.epa.gov/system/files/documents/2025-09/2025-updated-service-line-projections.xlsx) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Akron | Cincinnati | Cleveland | Columbus | Toledo |
|---|---|---|---|---|---|
| Lead | **fails health** | **fails health** | **peak > health** | **fails health** | ok |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | **FAILS LEGAL** | — | — | **FAILS LEGAL** | — |
| PFOS (PFAS) | — | **FAILS LEGAL** | — | — | — |
| PFHxS (PFAS) | — | — | — | — | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | **FAILS LEGAL** | — | — | — | — |

## Akron (Akron Water Supply Bureau, 2025)

PWSID `OH7700011` · ~280,000 people · Surface water (Upper Cuyahoga River — Lake Rockwell Reservoir). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Akron posted both a 7.3 ppt PFOA peak in EPA UCMR 5 (nearly 2x EPA's 4 ppt federal MCL) and a July 2025 health-based Haloacetic Acids (HAA5) MCL violation in EPA SDWIS; tap lead stays at 2.67 ppb.

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2.67 ppb (range 1.03–2.67), EPA SDWIS LCR 90th percentile (period ending Dec 2025; 1.83 ppb in 2024, 1.03 ppb in 2023) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 7.3 ppt (range 0–7.3), EPA UCMR 5 July 2026 archive entry-point peak (Jul 2023; 120 records, alongside 5.0 ppt PFBA) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| Haloacetic Acids (HAA5) | 62 ppb, EPA SDWIS Stage 2 DBPR MCL violation (Jul 2025 LRAA = 62.0 ppb vs. 60 ppb federal MCL) | 60 ppb | group (down to 0) | **fails legal limit** |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2025-07-01** (Stage 2 DBPR (Rule 220) · Haloacetic Acids (HAA5)): EPA SDWIS health-based Stage 2 DBPR HAA5 MCL violation at 62.0 ppb LRAA (0.062 mg/L vs. 60 ppb federal MCL) beginning Jul 2025. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/OH7700011/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: Passes EPA and Dutch tap-lead caps; EPA SDWIS also logged a health-based HAA5 MCL violation (contaminant code 2456, violation code 02) beginning Jul 2025.
- **PFOA (PFAS)**: Nearly 2x EPA's 4.0 ppt federal PFOA MCL (effective 2029) and 3.6x Denmark's 2 ppt sum-of-4-PFAS cap.
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Dec 2023; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Dec 2023; all below 3.0 ppt MRL).
- **Haloacetic Acids (HAA5)**: Failed EPA's 60 ppb federal Haloacetic Acids (HAA5) legal limit in Q3 2025 in Lake Rockwell surface-water distribution.

## Cincinnati (Greater Cincinnati Water Works, 2026)

PWSID `OH3102612` · ~800,000 people · Surface water (Ohio River — Miller GAC Plant) & Great Miami Aquifer groundwater (Bolton Plant). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Despite pioneering large-scale GAC filtration on the Ohio River and holding tap lead to 2.05 ppb (2026), Cincinnati logged a 6.1 ppt PFOS peak in EPA UCMR 5 — exceeding EPA's 4 ppt federal MCL.

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2.05 ppb (range 1.4–2.05), EPA SDWIS LCR 90th percentile (period ending Jun 2026; 1.9 ppb in Dec 2025, 1.4 ppb in Jun 2025) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | 6.1 ppt (range 0–6.1), EPA UCMR 5 July 2026 archive entry-point peak (Nov 2023; alongside 5.2 ppt PFBA and 4.1 ppt PFBS) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Zero health-based SDWA violations since 2020; active HELP program targets remaining lead service lines.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (180 records through Nov 2023; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOS MCL (effective 2029) and is 3.0x Denmark's 2 ppt sum-of-4-PFAS cap.
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (180 records through Nov 2023; all below 3.0 ppt MRL).

## Cleveland (Cleveland Water Department, 2025)

PWSID `OH1801212` · ~1,308,955 people · Surface water (Lake Erie — four offshore intakes and treatment plants). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/OH1801212/JSON)

Lake Erie intakes keep Cleveland non-detect for PFAS across 480 UCMR 5 samples and orthophosphate holds 90th-percentile tap lead at 0.0 ppb (2024), though legacy 1856–1953 lead service lines still require multi-year WSRLA removal.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 1 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb (range 0–1.73), EPA SDWIS LCR 90th percentile (0.0 ppb in Dec 2024 and Dec 2021; down from 1.73 ppb in 2018) | 15 ppb | 0 ppb | **peak above health bar** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Zero health-based SDWA violations since 2020, though pre-1954 lead connections remain under multi-phase WSRLA replacement.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (480 records through Jun 2025; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (480 records through Jun 2025; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (480 records through Jun 2025; all below 3.0 ppt MRL).

## Columbus (Columbus Water & Power, 2024)

PWSID `OH2504412` · ~1,309,468 people · Surface water (Scioto River, Big Walnut Creek reservoirs) & South Wellfield groundwater. [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Serving 1.31 million central Ohioans, Columbus holds tap lead at 1.2 ppb (2023) while starting full lead-line removal in 2025, but EPA UCMR 5 detected 5.3 ppt PFOA (above EPA's 4 ppt federal MCL) plus 18.2 ppt PFHxA and 17.0 ppt PFBA.

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.2 ppb (range 0–1.2), EPA SDWIS LCR 90th percentile (period ending Dec 2023; 0.0 ppb in 2020 and 2017) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 5.3 ppt (range 0–5.3), EPA UCMR 5 July 2026 archive entry-point peak (Nov 2024; 300 records, alongside 18.2 ppt PFHxA, 17.0 ppt PFBA, 14.2 ppt PFPeA, 11.1 ppt PFBS) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Zero health-based SDWA violations since 2020; accelerated WSRLA-backed curb-to-tap lead line replacement began in 2025.
- **PFOA (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOA MCL (effective 2029) and is 2.6x Denmark's 2 ppt sum-of-4-PFAS cap.
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (300 records through Nov 2024; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (300 records through Nov 2024; all below 3.0 ppt MRL).

## Toledo (City of Toledo Division of Water Treatment, 2026)

PWSID `OH4801411` · ~360,000 people · Surface water (Western Basin of Lake Erie — Collins Park Water Treatment Plant). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/OH4801411/JSON)

Western Lake Erie tests non-detect for regulated PFAS (only 5.0 ppt PFBA in UCMR 5) and holds 90th-percentile tap lead at 0.0 ppb, while Toledo's primary threat remains summer cyanotoxin blooms from agricultural phosphorus runoff.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, EPA SDWIS LCR 90th percentile (0.0 ppb across 2024, 2025, and 2026 compliance windows) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2023-03-01** (IESWTR (Rule 122) · Surface Water Turbidity / Filtration): EPA SDWIS health-based monthly combined filter effluent turbidity Treatment Technique violation (code 44) recorded on 2023-03-01. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/OH4801411/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: Passes EPA and Dutch tap-lead limits; EPA SDWIS logged one 2023 Surface Water Treatment Rule turbidity treatment-technique notice (code 0300).
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Mar 2025; only unregulated PFBA detected at 5.0 ppt in Jun 2024).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Mar 2025; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Mar 2025; all below 3.0 ppt MRL).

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if Ohio enforces a stricter or earlier state MCL.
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
