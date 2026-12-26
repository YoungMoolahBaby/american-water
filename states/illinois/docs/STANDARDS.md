# Illinois drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Illinois state health/environmental agency guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (IL city must meet) | Health bar | Gap |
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

## Chicago, Aurora, Joliet, Rockford & Peoria vs. global best-in-class

| Dimension | Chicago now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| #1 U.S. lead-pipe state (631,642 lines) — all 5 major IL metros fail the Dutch 5 ppb cap | Chicago: 6.4 ppb lead (Jun 2026, down from 8.8 ppb Dec 2025) across ~400,000 buried lead pipes; Joliet: 6.53 ppb | Aurora: 25.7 ppb lead (Jun 2026 — breaches EPA's 15 ppb Action Level!); Peoria: 11.0 ppb; Rockford: 10.0 ppb — all 5 top IL metros fail Dutch 5 ppb cap | **5.0 ppb legal lead cap; near-zero buried lead lines** (Netherlands) | Chicago mandated lead service lines until 1986, leaving Illinois with 631,642 projected lead/GRR pipes (49.7 per 1,000 residents — #1 in U.S.) and pushing Aurora (25.7 ppb), Peoria (11.0 ppb), Rockford (10.0 ppb), Joliet (6.53 ppb), and Chicago (6.4 ppb) above the Netherlands' 5 ppb legal limit. [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/IL0894070/JSON) |
| River & groundwater PFAS (Peoria 6.5 ppt PFOS; Rockford 6.6 ppt PFHxS) & 73 CWS health violators | Chicago & Joliet: non-detect PFAS; statewide: 517k residents across 29 utilities > EPA 4 ppt | Peoria (IL American): 6.5 ppt PFOS; Rockford: 6.6 ppt PFHxS; 73 IL CWS with health violations (38 Serious Violators) & 303 L/day home use | **2.0 ppt legal PFAS limit & 97 L/day home water use** (Denmark) | Lake Michigan keeps Chicago non-detect for PFAS, yet downstate Illinois River and industrial groundwater cities exceed EPA/Danish PFAS limits while 1,784 fragmented utilities generate 73 health violators. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Aurora, IL | Chicago | Joliet | Peoria (Illinois American Water) | Rockford |
|---|---|---|---|---|---|
| Lead | **FAILS LEGAL** | **fails health** | **fails health** | **fails health** | **fails health** |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | — | — | — | — |
| PFOS (PFAS) | — | — | — | **FAILS LEGAL** | — |
| PFHxS (PFAS) | — | — | — | — | ok |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Aurora, IL (City of Aurora Water Production Division, 2026)

PWSID `IL0894070` · ~183,000 people · Surface water & groundwater (Fox River plus deep sandstone & shallow wells). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/IL0894070/JSON)

Illinois's second-largest city (183k residents). While EPA UCMR 5 recorded non-detect PFOA/PFOS/PFHxS (3.7 ppt PFBS), EPA SDWIS shows consecutive federal Lead Action Level breaches: 24.0 ppb in Dec 2025 and 25.7 ppb in Jun 2026 — 1.7x EPA's current 15 ppb Action Level and 5.1x the Netherlands' 5 ppb cap.

**Summary:** 1 legal failure, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 25.7 ppb (range 24–25.7), 90th percentile (EPA SDWIS LCR, period ending 2026-06-30; low = Dec 2025 peak) | 15 ppb | 0 ppb | **fails legal limit** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0257 mg/L (25.7 ppb) 90th-percentile tap lead in Jun 2026 (following 24.0 ppb in Dec 2025); breaches EPA's current 15.0 ppb federal Action Level and is 5.1x the Netherlands' 5.0 ppb legal cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2024 (3.7 ppt PFBS detected).
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2024.

## Chicago (City of Chicago Department of Water Management, 2026)

PWSID `IL0316000` · ~2,721,308 people · Surface water (Lake Michigan — Jardine & Sawyer purification plants). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/IL0316000/JSON)

Serves 2.72M city residents (plus >2M wholesale suburban customers) from Lake Michigan, which tests non-detect for regulated PFAS through July 2024 with 0 recent health-based SDWIS violations. However, Chicago mandated lead service lines until 1986 (~400,000 buried lead pipes — #1 in U.S.), and June 2026 90th-percentile tap lead sits at 6.4 ppb (down from 8.8 ppb in Dec 2025) — still failing the Netherlands' 5.0 ppb legal cap.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 6.4 ppb (range 6.4–8.8), 90th percentile (EPA SDWIS LCR, period ending 2026-06-30; high = Dec 2025) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0064 mg/L (6.4 ppb) 90th-percentile tap lead in Jun 2026 (8.8 ppb Dec 2025, 7.3 ppb Jun 2025); passes EPA's 15 ppb Action Level but fails the Netherlands' 5.0 ppb legal cap across ~400,000 buried lead pipes.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through July 2024.

## Joliet (City of Joliet Public Utilities (transitioning to Lake Michigan via Grand Prairie Water Commission), 2026)

PWSID `IL1970450` · ~160,000 people · Groundwater (overdrafted deep Cambrian-Ordovician sandstone aquifer; transitioning to Lake Michigan). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/IL1970450/JSON)

Illinois's third-largest city (160k residents), building a regional Lake Michigan pipeline as its deep sandstone aquifer depletes. EPA UCMR 5 through Aug 2025 recorded non-detect regulated PFAS, while Jun 2026 tap lead sits at 6.53 ppb (down from 9.03 ppb in Dec 2025 — still failing the Dutch 5 ppb cap) alongside an Oct 2024 LCRR initial inventory violation.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 6.53 ppb (range 6.53–9.03), 90th percentile (EPA SDWIS LCR, period ending 2026-06-30; high = Dec 2025) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2024-10-17** (Lead and Copper Rule Revisions (Rule 351) · Lead Service Line Inventory (LCRR)): EPA SDWIS health-based initial Lead Service Line Inventory (LSLI) compliance violation (code 2E) recorded on 2024-10-17. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/IL1970450/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0.00653 mg/L (6.53 ppb) 90th-percentile tap lead in Jun 2026 (down from 9.03 ppb in Dec 2025); passes EPA's 15 ppb Action Level but fails the Netherlands' 5.0 ppb legal cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2025.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2025.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2025.

## Peoria (Illinois American Water) (Illinois American Water — Peoria District (ICC-regulated IOU), 2026)

PWSID `IL1435030` · ~137,575 people · Surface water & groundwater (Illinois River plus Sankoty & alluvial wells). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/IL1435030/JSON)

Central Illinois's largest system (138k residents, operated by ICC-regulated IOU Illinois American Water). EPA SDWIS records 0 health-based violations since 2020, yet Jun 2026 tap lead sits at 11.0 ppb (after spiking up to 21.0 ppb / 13.0 ppb in Dec 2025 — above both the Dutch 5 ppb cap and EPA's Nov 2027 10 ppb LCRI threshold) and EPA UCMR 5 peaked at 6.5 ppt PFOS (exceeding EPA's 4 ppt MCL, plus 4.8 ppt PFBS).

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 11 ppb (range 11–21), 90th percentile (EPA SDWIS LCR, period ending 2026-06-30; high = Dec 2025 peak) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | 6.5 ppt (range 0–6.5), UCMR 5 max entry-point detection (EPA July 2026 archive) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.011 mg/L (11.0 ppb) 90th-percentile tap lead in Jun 2026 (after Dec 2025 readings of 13.0–21.0 ppb); breaches both the Netherlands' 5.0 ppb cap and EPA's Nov 2027 10.0 ppb LCRI Action Level.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2024.
- **PFOS (PFAS)**: Max entry-point PFOS of 6.5 ppt exceeds EPA's 4.0 ppt MCL (effective 2029) and Denmark's 2.0 ppt sum-of-4-PFAS limit (plus 4.8 ppt PFBS detected).
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2024.

## Rockford (City of Rockford Public Works — Water Division, 2026)

PWSID `IL2010300` · ~147,051 people · Groundwater (deep sandstone & shallow glacial sand-and-gravel wells). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/IL2010300/JSON)

Northern Illinois's largest city outside metro Chicago (147k residents). EPA SDWIS records 0 health-based violations since 2020, yet Jun 2026 90th-percentile tap lead hit 10.0 ppb (after 14.0 ppb in Jun 2025 — 2x the Netherlands' 5 ppb cap and right at EPA's Nov 2027 10 ppb LCRI threshold), while EPA UCMR 5 detected 6.6 ppt PFHxS.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 10 ppb (range 8.4–14), 90th percentile (EPA SDWIS LCR, period ending 2026-06-30; range = Jun 2025 to Jun 2026) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | 6.6 ppt (range 0–6.6), UCMR 5 max entry-point detection (EPA July 2026 archive) | 10 ppt | 10 ppt | passes both |

### City notes
- **Lead**: 0.01 mg/L (10.0 ppb) 90th-percentile tap lead in Jun 2026 (14.0 ppb Jun 2025, 8.4 ppb Dec 2025); hits EPA's upcoming Nov 2027 10.0 ppb LCRI Action Level and is 2x the Netherlands' 5.0 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through May 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through May 2024.
- **PFHxS (PFAS)**: Max entry-point PFHxS of 6.6 ppt sits below EPA's 10.0 ppt individual MCL while exceeding Denmark's 2.0 ppt sum-of-4-PFAS legal limit.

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if Illinois enforces a stricter or earlier state MCL.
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
