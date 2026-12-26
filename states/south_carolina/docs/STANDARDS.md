# South Carolina drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and South Carolina Department of Environmental Services (SCDES) guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (SC city must meet) | Health bar | Gap |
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

## Charleston & Columbia vs. global best-in-class

| Dimension | Columbia now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| PFAS across Midlands & Coastal rivers (#5 worst rate in U.S.) | Columbia: 8.6 ppt PFOS / 6.9 ppt PFOA / 9.2 ppt GenX; 2.44M SC residents (53.9% tested) > EPA 4 ppt | Grand Strand (Myrtle Beach): 11.5 ppt PFOS / 11.4 ppt PFOA; Charleston: 6.5/4.7 ppt; Beaufort-Jasper: 5.6/5.3 ppt | **2.0 ppt legal limit (sum of 4 PFAS)** (Denmark) | While Greenville's protected mountain reservoirs test non-detect, every major Midlands and Coastal river system (Columbia, Grand Strand, Charleston, Beaufort-Jasper) exceeds EPA's 4 ppt PFOA and PFOS MCLs — up to 11.4x Denmark's 2 ppt sum-of-4-PFAS cap. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |
| Tap lead, 378 L/day home use & 1.18M private wells | Columbia: 5.0 ppb lead (7.0 ppb in 2020); SC home use: 378 L/person/day (3.9x Denmark) | Columbia: 5.0 ppb lead & Dec 2024 chlorite MCL vio; Charleston: 2025 LCR treatment violations (Serious Violator) | **5.0 ppb legal cap; 97–123 L/day home use; >99.9% on public networks** (Netherlands & Denmark) | South Carolina combines heavy coastal-river disinfection/corrosion challenges with 1.18 million unregulated private-well residents (21.2%) and 378 L/person/day domestic water use. [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/SC4010001/JSON) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Beaufort / Hilton Head (BJWSA) | Charleston | Columbia | Myrtle Beach / Grand Strand (GSWSA) | Greenville |
|---|---|---|---|---|---|
| Lead | **fails health** | **fails health** | **fails health** | **fails health** | ok |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | **FAILS LEGAL** | **FAILS LEGAL** | **FAILS LEGAL** | **FAILS LEGAL** | — |
| PFOS (PFAS) | **FAILS LEGAL** | **FAILS LEGAL** | **FAILS LEGAL** | **FAILS LEGAL** | — |
| PFHxS (PFAS) | — | — | — | — | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | **FAILS LEGAL** | — | — | — | — |

## Beaufort / Hilton Head (BJWSA) (Beaufort-Jasper Water & Sewer Authority (BJWSA), 2024)

PWSID `SC0720003` · ~164,829 people · Surface water (Savannah River canal — Chelsea & Purrysburg Plants). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Serving 165k Lowcountry residents from the Savannah River, BJWSA keeps tap lead very low (0.62 ppb, 2024), but EPA UCMR 5 detected 5.6 ppt PFOA and 5.3 ppt PFOS (both above EPA's 4 ppt MCLs) alongside an Oct 2023 HAA5 MCL violation (69 ppb).

**Summary:** 3 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0.62 ppb (range 0.62–4.6), EPA SDWIS LCR 90th percentile (0.62 ppb in Dec 2024; down from 2.8 ppb in 2021 and 4.6 ppb in 2018) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 5.6 ppt (range 0–5.6), EPA UCMR 5 July 2026 archive entry-point peak (Nov 2023; 660 records through May 2024) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 5.3 ppt (range 0–5.3), EPA UCMR 5 July 2026 archive entry-point peak (Nov 2024; alongside 5.7 ppt PFBS, 3.6 ppt PFPeA, 3.2 ppt PFHxA) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| Haloacetic Acids (HAA5) | 69 ppb, EPA SDWIS Stage 2 DBPR MCL violation (Oct 2023 LRAA = 69.0 ppb vs. 60 ppb federal MCL) | 60 ppb | group (down to 0) | **fails legal limit** |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2023-10-01** (Stage 2 DBPR (Rule 220) · Haloacetic Acids (HAA5)): EPA SDWIS health-based Stage 2 DBPR HAA5 MCL violation at 69.0 ppb LRAA (code 02/2456 vs. 60 ppb federal MCL) recorded in Oct 2023. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/SC0720003/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: Well below EPA and Dutch tap-lead limits; note EPA SDWIS logged an Oct 2023 Haloacetic Acids (HAA5) MCL violation (69 ppb, code 2456).
- **PFOA (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOA MCL (effective 2029).
- **PFOS (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOS MCL (effective 2029) and puts combined PFOA+PFOS at 10.9 ppt (5.4x Denmark's 2 ppt cap).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (660 records through May 2024; all below 3.0 ppt MRL).
- **Haloacetic Acids (HAA5)**: Failed EPA's 60 ppb federal Haloacetic Acids (HAA5) legal limit in Q4 2023.

## Charleston (Charleston Water System, 2025)

PWSID `SC1010001` · ~278,771 people · Surface water (Edisto River & Bushy Park / Cooper River Reservoir — Hanahan Plant). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Charleston holds tap lead at 3.5 ppb (Dec 2024) but is flagged as an EPA Serious Violator following two 2025 Lead and Copper Rule treatment-technique violations, while EPA UCMR 5 detected 6.5 ppt PFOS and 4.7 ppt PFOA (both above EPA's 4 ppt MCLs).

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 3.5 ppb (range 2.1–3.5), EPA SDWIS LCR 90th percentile (3.5 ppb in Dec 2024; up from 2.1 ppb in 2021 and 2.3 ppb in 2018) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 4.7 ppt (range 0–4.7), EPA UCMR 5 July 2026 archive entry-point peak (Dec 2025; 120 records) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 6.5 ppt (range 0–6.5), EPA UCMR 5 July 2026 archive entry-point peak (Sep 2025; alongside 5.0 ppt PFPeA, 4.6 ppt PFHxA, 4.3 ppt PFBS) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2025-07-01** (Lead and Copper Rule (Rule 350) · Lead and Copper Rule): 2 EPA SDWIS health-based violations (Water Quality Parameter (WQP) corrosion-control non-compliance violation, code 59) recorded from 2025-01-01 through 2025-07-01. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/SC1010001/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: Passes EPA and Dutch tap-lead caps, but EPA ECHO flags Charleston as a Serious Violator due to two 2025 LCR treatment-technique violations (code 5000 / 59).
- **PFOA (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOA MCL (effective 2029).
- **PFOS (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOS MCL (effective 2029) and puts combined PFOA+PFOS at 11.2 ppt (5.6x Denmark's 2 ppt cap).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Dec 2025; all below 3.0 ppt MRL).

## Columbia (City of Columbia Water (Columbia Water), 2025)

PWSID `SC4010001` · ~354,068 people · Surface water (Broad River Canal Plant & Lake Murray Plant). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

South Carolina's capital sits right at the Dutch 5.0 ppb lead cap (down from 7.0 ppb in 2020), logged a Dec 2024 chlorite MCL violation (1.33 mg/L), and recorded 8.6 ppt PFOS, 6.9 ppt PFOA, and 9.2 ppt HFPO-DA (GenX) in EPA UCMR 5.

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 5 ppb (range 3.8–7), EPA SDWIS LCR 90th percentile (5.0 ppb in Dec 2023; down from 7.0 ppb in 2020; 3.8 ppb in 2017) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 6.9 ppt (range 0–6.9), EPA UCMR 5 July 2026 archive entry-point peak (Sep 2025; 240 records, alongside 9.2 ppt HFPO-DA/GenX in Dec 2024) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 8.6 ppt (range 0–8.6), EPA UCMR 5 July 2026 archive entry-point peak (Sep 2025; alongside 6.8 ppt PFPeA, 5.7 ppt PFHxA, 5.2 ppt PFBS) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2024-12-01** (Stage 1 DBPR (Rule 210) · Chlorite): EPA SDWIS health-based Stage 1 DBPR Chlorite MCL violation at 1.33 mg/L (code 02/1009 vs. 1.0 mg/L federal MCL) recorded in Dec 2024, alongside a prior RTCR E. coli health violation. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/SC4010001/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: Sits right at the Netherlands' 5.0 ppb legal cap; note EPA SDWIS also logged a Dec 2024 chlorite MCL violation (1.33 mg/L, code 1009).
- **PFOA (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOA MCL (effective 2029).
- **PFOS (PFAS)**: More than 2x EPA's 4.0 ppt federal PFOS MCL (effective 2029) and drives a 15.5 ppt combined PFOA+PFOS peak (7.7x Denmark's 2 ppt cap).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through Sep 2025; all below 3.0 ppt MRL).

## Myrtle Beach / Grand Strand (GSWSA) (Grand Strand Water & Sewer Authority (Bull Creek System), 2026)

PWSID `SC2620004` · ~252,840 people · Surface water (Pee Dee River / Bull Creek — Myrtle Beach & Horry County). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Serving 253k coastal Myrtle Beach and Horry County residents with ultra-low tap lead (0.51 ppb, 2026) and zero recent EPA health violations, Grand Strand recorded 11.5 ppt PFOS and 11.4 ppt PFOA in EPA UCMR 5 — nearly 3x EPA's 4 ppt federal MCLs.

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0.51 ppb (range 0.51–0.64), EPA SDWIS LCR 90th percentile (0.51 ppb in 2026; 0.56 ppb in 2023; 0.64 ppb in 2020) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 11.4 ppt (range 0–11.4), EPA UCMR 5 July 2026 archive entry-point peak (Oct 2023; 615 records through Jan 2024) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 11.5 ppt (range 0–11.5), EPA UCMR 5 July 2026 archive entry-point peak (Jul 2023; alongside 11.8 ppt PFPeA, 7.2 ppt PFBA, 7.2 ppt PFHxA, 5.6 ppt PFBS, 30.1 ug/L lithium) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Well below EPA and Dutch tap-lead limits; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Nearly 3x EPA's 4.0 ppt federal PFOA MCL (effective 2029).
- **PFOS (PFAS)**: Nearly 3x EPA's 4.0 ppt federal PFOS MCL and drives a 22.9 ppt combined PFOA+PFOS peak (11.4x Denmark's 2 ppt sum-of-4-PFAS cap).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (615 records through Jan 2024; all below 3.0 ppt MRL).

## Greenville (Greenville Water, 2025)

PWSID `SC2310001` · ~426,057 people · Protected mountain surface reservoirs (Table Rock, North Saluda & Lake Keowee). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/SC2310001/JSON)

South Carolina's largest utility proves the value of protected headwater watersheds: Greenville Water holds 90th-percentile tap lead at 0.0 ppb (2018–2024), zero recent EPA health violations, and non-detect PFAS across 240 UCMR 5 records.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, EPA SDWIS LCR 90th percentile (0.0 ppb across 2018, 2021, and 2024 compliance cycles) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Meets EPA's 0 ppb health goal at the 90th percentile; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through Jun 2025; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through Jun 2025; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through Jun 2025; all below 3.0 ppt MRL).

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if South Carolina enforces a stricter or earlier state MCL.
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
