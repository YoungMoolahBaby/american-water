# New Mexico drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and New Mexico Environment Department (NMED Drinking Water Bureau) guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (NM city must meet) | Health bar | Gap |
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

## Albuquerque Metro vs. global best-in-class

| Dimension | Albuquerque now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| Public system health-standard compliance | Albuquerque: 0.0 ppb lead, 0 health violations; statewide: 20.7% of CWS violated health standards (#1 worst in U.S.) | Roswell (EPA Serious Violator, 2025 GWR violations) & Rio Rancho (Mar 2026 GWR violation) + 132 rural/mutual-domestic CWS | **100% WHO tap compliance; unified national operator** (Singapore) | New Mexico posts the worst public-system health violation rate in the lower 48 states (134 of 648 CWS = 20.7%, affecting 291,338 residents), driven by tiny underfunded rural and mutual-domestic groundwater systems facing naturally occurring arsenic and unaddressed sanitary deficiencies. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_st=NM&p_systyp=CWS&p_act=Y) |
| PFAS plumes & arid household water demand | Albuquerque: non-detect PFAS; NM home use: 306 L/person/day (2.0x Israel) | Alamogordo (Holloman corridor): 7.4 ppt PFOA (exceeds EPA 4 ppt MCL & 3.7x Denmark 2 ppt cap) | **2.0 ppt PFAS cap (Denmark); 141–152 L/day & 87% reuse (Singapore/Israel)** (Israel & Denmark) | Military AFFF plumes (Holloman and Cannon AFB corridors) push local systems like Alamogordo above EPA's 4 ppt PFOA limit while arid Rio Grande and Ogallala basins still average 306 L/person/day — double Israel's 152 L/day benchmark. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Alamogordo | Albuquerque | Las Cruces | Rio Rancho | Roswell |
|---|---|---|---|---|---|
| Lead | **fails health** | **peak > health** | **fails health** | **fails health** | **peak > health** |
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

## Alamogordo (City of Alamogordo Domestic Water System, 2024)

PWSID `NM3513319` · ~35,301 people · Surface water (Sacramento Mountains springs/La Luz Creek) & Tularosa Basin groundwater wells. [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Near the Holloman Air Force Base corridor, Alamogordo holds tap lead at 2.0 ppb (Dec 2024) with zero recent SDWA violations, but EPA UCMR 5 recorded a 7.4 ppt PFOA peak — nearly 2x EPA's 4 ppt federal MCL.

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2 ppb (range 2–3), EPA SDWIS LCR 90th percentile (2.0 ppb in Dec 2024; down from 3.0 ppb in 2021 and 2018) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 7.4 ppt (range 0–7.4), EPA UCMR 5 July 2026 archive entry-point peak (Nov 2023; 420 records through May 2024) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA and Dutch tap-lead limits; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOA MCL (effective 2029) and is 3.7x Denmark's 2 ppt sum-of-4-PFAS cap.
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (420 records through May 2024; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (420 records through May 2024; all below 3.0 ppt MRL).

## Albuquerque (Albuquerque Bernalillo County Water Utility Authority (ABCWUA), 2024)

PWSID `NM3510701` · ~560,326 people · Conjunctive surface water (San Juan-Chama / Rio Grande) & Santa Fe Group groundwater wells. [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/NM3510701/JSON)

Serving 560k residents (over a quarter of New Mexico), Albuquerque posts 0.0 ppb 90th-percentile tap lead (Dec 2024), zero recent EPA health violations, and non-detect PFAS across 1,560 EPA UCMR 5 records (with 71.4 ug/L natural lithium).

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 1 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb (range 0–2), EPA SDWIS LCR 90th percentile (0.0 ppb in Dec 2024; down from 2.0 ppb in 2021 and 1.0 ppb in 2018) | 15 ppb | 0 ppb | **peak above health bar** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Meets EPA's 0 ppb health goal at the 90th percentile; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (1,560 records through Dec 2024; all below 4.0 ppt MRL; 71.4 ug/L unregulated lithium detected).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (1,560 records through Dec 2024; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (1,560 records through Dec 2024; all below 3.0 ppt MRL).

## Las Cruces (Las Cruces Utilities (Municipal Water System), 2024)

PWSID `NM3511707` · ~98,175 people · Groundwater wells (Mesilla Bolson and Jornada del Muerto aquifers). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/NM3511707/JSON)

Southern New Mexico's largest utility holds tap lead at 2.0 ppb (Dec 2024) with zero recent EPA health violations and non-detect PFAS in UCMR 5 (171 ug/L natural lithium).

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2 ppb (range 2–3), EPA SDWIS LCR 90th percentile (2.0 ppb in Dec 2024; down from 3.0 ppb in 2022 and 2021) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA and Dutch tap-lead limits; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (420 records through Aug 2023; all below 4.0 ppt MRL; 171 ug/L natural lithium detected).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (420 records through Aug 2023; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (420 records through Aug 2023; all below 3.0 ppt MRL).

## Rio Rancho (City of Rio Rancho Water and Wastewater Services, 2026)

PWSID `NM3509623` · ~107,350 people · Deep groundwater wells (Middle Rio Grande / Santa Fe Group aquifer). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/NM3509623/JSON)

Rio Rancho holds tap lead at 2.0 ppb (2026) and tests non-detect for PFAS in UCMR 5, but logged a March 2026 Groundwater Rule significant-deficiency health violation in EPA SDWIS and recorded 467 ug/L natural lithium.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2 ppb (range 1–2), EPA SDWIS LCR 90th percentile (2.0 ppb in 2026 and 2025; 1.0 ppb in 2022) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2026-03-23** (Ground Water Rule (Rule 140) · Ground Water Rule (Deficiency / 4-Log Treatment)): EPA SDWIS health-based failure to address sanitary-survey significant deficiency (Treatment Technique) (code 45) recorded on 2026-03-23. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/NM3509623/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: Passes EPA and Dutch tap-lead limits; note EPA SDWIS recorded a Mar 2026 Groundwater Rule health-based treatment violation (code 0700 / 45).
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (420 records through Jul 2025; all below 4.0 ppt MRL; elevated natural lithium reached 467 ug/L).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (420 records through Jul 2025; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (420 records through Jul 2025; all below 3.0 ppt MRL).

## Roswell (City of Roswell Municipal Water System, 2025)

PWSID `NM3520203` · ~54,025 people · Groundwater wells (Roswell Artesian Basin). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/NM3520203/JSON)

Despite 0.0 ppb tap lead (Dec 2024) and non-detect PFAS in UCMR 5, Roswell is flagged as an EPA Serious Violator after posting two June 2025 Groundwater Rule health-based treatment violations (unaddressed significant deficiencies).

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 1 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb (range 0–2), EPA SDWIS LCR 90th percentile (0.0 ppb in Dec 2024; down from 2.0 ppb in 2021 and 2018) | 15 ppb | 0 ppb | **peak above health bar** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2025-06-01** (Ground Water Rule (Rule 140) · Ground Water Rule (Deficiency / 4-Log Treatment)): 2 EPA SDWIS health-based violations (failure to address sanitary-survey significant deficiency (Treatment Technique), code 45) recorded on 2025-06-01. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/NM3520203/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: Tap lead is non-detect, but EPA ECHO flags Roswell as a Serious Violator due to two Jun 2025 Groundwater Rule health-based violations (code 0700 / 45).
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (780 records through Jan 2024; all below 4.0 ppt MRL; 18.5 ug/L natural lithium detected).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (780 records through Jan 2024; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (780 records through Jan 2024; all below 3.0 ppt MRL).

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if New Mexico enforces a stricter or earlier state MCL.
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
