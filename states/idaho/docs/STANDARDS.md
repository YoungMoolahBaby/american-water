# Idaho drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Idaho Department of Environmental Quality (Idaho DEQ) guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (ID city must meet) | Health bar | Gap |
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

## Boise Metro vs. global best-in-class

| Dimension | Boise now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| Arid household water use (#1 highest in U.S.) & Treasure Valley PFAS | Boise: non-detect PFAS; ID home use: 704 L/person/day (5.0x Singapore, 4.6x Israel) | Meridian: 4.9 ppt PFOS / 3.8 ppt PFHxS (exceeds EPA 4 ppt MCL & 4.3x Denmark 2 ppt cap) | **2.0 ppt PFAS cap (Denmark); 141–152 L/day & 87% reuse (Singapore/Israel)** (Israel & Denmark) | Idaho averages 704 L/person/day in domestic public-supply deliveries (highest of all 48 lower states) amid rapid Treasure Valley growth and Snake River Plain aquifer stress, while Meridian's Mar 2025 4.9 ppt PFOS detection drives nearly all of Idaho's 173,570 PFAS exceedance population. [source](https://doi.org/10.5066/F7TB15V5) |
| Rural compliance tail & unregulated private wells | Boise: 2.0 ppb lead, 0 health violations; statewide: 42 EPA Serious Violators (5.4% CWS) & 396k on private wells | Meridian: 3.9 ppb lead; 30 rural CWS with recent health-based violations (19.5% of Idahoans on private wells) | **99.83% compliance across 10 regional public utilities; >99.9% on public networks** (Netherlands) | Idaho's five largest cities stay well below 5 ppb tap lead with zero recent health violations, yet 42 mostly small rural systems sit on EPA's Serious Violator list and 396k private-well residents lack SDWA protection against volcanic arsenic and Canyon County farm nitrate. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=ID&p_systyp=CWS&p_act=Y) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Boise (Veolia Water Idaho) | Caldwell | Idaho Falls | Meridian | Nampa |
|---|---|---|---|---|---|
| Lead | **fails health** | ok | **fails health** | **fails health** | **fails health** |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | — | — | — | — |
| PFOS (PFAS) | — | — | — | **FAILS LEGAL** | — |
| PFHxS (PFAS) | — | — | — | ok | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Boise (Veolia Water Idaho) (Veolia Water Idaho, 2026)

PWSID `ID4010016` · ~264,978 people · Surface water (Boise River — Columbia & Marden Plants) & deep Treasure Valley groundwater wells. [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/ID4010016/JSON)

Serving 265k Boise-metro residents under IPUC rate regulation, Veolia Water Idaho tests non-detect for PFAS across 720 EPA UCMR 5 records (24.3 ug/L lithium) and holds 90th-percentile tap lead at 2.0 ppb (Jun 2026) with zero recent EPA health violations.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2 ppb (range 2–3), EPA SDWIS LCR 90th percentile (2.0 ppb in Jun 2026 and Dec 2025; down from 3.0 ppb in Jun 2025) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA and Dutch tap-lead limits; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (720 records through Oct 2023; all below 4.0 ppt MRL; 24.3 ug/L natural lithium detected).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (720 records through Oct 2023; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (720 records through Oct 2023; all below 3.0 ppt MRL).

## Caldwell (City of Caldwell Water Department, 2026)

PWSID `ID3140013` · ~78,740 people · Deep municipal groundwater wells (Western Treasure Valley / Canyon County aquifer). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/ID3140013/JSON)

Caldwell posts 0.0 ppb 90th-percentile tap lead across three consecutive SDWIS cycles (2020–2026), zero recent EPA health violations, and non-detect PFAS across 887 EPA UCMR 5 records (16 ug/L lithium).

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, EPA SDWIS LCR 90th percentile (0.0 ppb across 2020, 2023, and 2026 compliance cycles) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Meets EPA's 0 ppb health goal at the 90th percentile; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (887 records through Aug 2025; all below 4.0 ppt MRL; 16.0 ug/L natural lithium detected).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (887 records through Aug 2025; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (887 records through Aug 2025; all below 3.0 ppt MRL).

## Idaho Falls (City of Idaho Falls Water Division, 2025)

PWSID `ID7100039` · ~69,450 people · Municipal groundwater wells (Eastern Snake River Plain basalt aquifer). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/ID7100039/JSON)

Drawing from the vast Eastern Snake River Plain Aquifer, Idaho Falls tests non-detect for PFAS across 900 UCMR 5 records (57.4 ug/L lithium) and lowered 90th-percentile tap lead from 5.0 ppb (2019) to 3.0 ppb (Dec 2025), while working to meter legacy unmetered residential connections.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 3 ppb (range 3–5), EPA SDWIS LCR 90th percentile (3.0 ppb in Dec 2025; down from 4.0 ppb in 2022 and 5.0 ppb in 2019) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA and Dutch tap-lead limits; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (900 records through Apr 2024; all below 4.0 ppt MRL; 57.4 ug/L natural lithium detected).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (900 records through Apr 2024; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (900 records through Apr 2024; all below 3.0 ppt MRL).

## Meridian (City of Meridian Water Division, 2026)

PWSID `ID4010097` · ~152,070 people · Municipal groundwater wells (Treasure Valley sedimentary/volcanic aquifer). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Idaho's second-largest utility holds tap lead at 3.9 ppb (Jun 2026) with zero recent SDWA health violations, but EPA UCMR 5 recorded 4.9 ppt PFOS (Mar 2025 — exceeding EPA's 4.0 ppt federal PFOS MCL) plus 3.8 ppt PFHxS and 99.5 ug/L lithium.

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 3.9 ppb (range 2.5–3.9), EPA SDWIS LCR 90th percentile (3.9 ppb in Jun 2026; 3.6 ppb in Dec 2025; 2.5 ppb in Jun 2025) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | 4.9 ppt (range 0–4.9), EPA UCMR 5 July 2026 archive entry-point peak (Mar 2025; 1,440 records, alongside 99.5 ug/L natural lithium) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 3.8 ppt (range 0–3.8), EPA UCMR 5 July 2026 archive entry-point peak (Mar 2025) | 10 ppt | 10 ppt | passes both |

### City notes
- **Lead**: Passes EPA's 15 ppb action level and Dutch 5 ppb cap, though trending upward from 2.5 to 3.9 ppb across recent cycles.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (1,440 records through Mar 2025; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOS MCL (effective 2029) and accounts for the vast majority of Idaho's 173,570 PFAS exceedance population.
- **PFHxS (PFAS)**: Below EPA's 10.0 ppt PFHxS MCL, pushing combined sum-of-4-PFAS to 8.7 ppt (4.3x Denmark's 2 ppt cap).

## Nampa (City of Nampa Waterworks Division, 2026)

PWSID `ID3140080` · ~100,200 people · Deep municipal groundwater wells (Canyon County / Treasure Valley aquifer). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/ID3140080/JSON)

Deep municipal wells keep Nampa non-detect for PFAS across 780 EPA UCMR 5 records (42.1 ug/L lithium) and hold tap lead at 1.0 ppb with zero recent EPA health violations, contrasting with high nitrate risk in surrounding shallow Canyon County private wells.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1 ppb (range 0–2), EPA SDWIS LCR 90th percentile (1.0 ppb in 2025–2027 cycle; 2.0 ppb in 2024; 0.0 ppb in 2021) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA and Dutch tap-lead limits; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (780 records through Jan 2025; all below 4.0 ppt MRL; 42.1 ug/L natural lithium detected).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (780 records through Jan 2025; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (780 records through Jan 2025; all below 3.0 ppt MRL).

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if Idaho enforces a stricter or earlier state MCL.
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
