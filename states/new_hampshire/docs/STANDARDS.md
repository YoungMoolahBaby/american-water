# New Hampshire drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and New Hampshire Department of Environmental Services (NHDES) guidance values) are based on health alone.

**13 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (NH city must meet) | Health bar | Gap |
|---|---|---|---|
| Lead | 15 ppb (EPA Action Level, 90th pct) | 0 ppb (EPA health goal (MCLG)) | **legal allows 15 ppb**, health goal is 0 |
| Copper | 1,300 ppb (EPA Action Level, 90th pct) | 1,300 ppb (EPA health goal (MCLG)) | same bar |
| PFOA (PFAS) | 4 ppt (EPA MCL (2029); NHDES 12 ppt active now) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFOS (PFAS) | 4 ppt (EPA MCL (2029); NHDES 15 ppt active now) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFHxS (PFAS) | 10 ppt (EPA MCL (2029); NHDES 18 ppt active now) | 10 ppt (EPA health goal (MCLG)) | same bar |
| PFNA (PFAS) | 10 ppt (EPA MCL (2029); NHDES 11 ppt active now) | 10 ppt (EPA health goal (MCLG)) | same bar |
| Arsenic | 5 ppb (NHDES MCL (2x stricter than EPA 10 ppb)) | 0 ppb (EPA health goal (MCLG)) | **legal allows 5 ppb**, health goal is 0 |
| Nitrate (as N) | 10 ppm (EPA MCL) | 10 ppm (EPA health goal (MCLG)) | same bar |
| Manganese | none (unregulated) | 300 ppb (EPA lifetime health advisory) | **no legal limit** |
| Combined Radium (226 + 228) | 5 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 5 pCi/L**, health goal is 0 |
| Gross Alpha Particle Activity | 15 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 15 pCi/L**, health goal is 0 |
| Total Trihalomethanes (TTHM) | 80 ppb (EPA MCL (LRAA)) | No single group MCLG; individual THM compounds carry EPA MCLGs down to 0 ppb. | group limit (individual goals down to 0) |
| Haloacetic Acids (HAA5) | 60 ppb (EPA MCL (LRAA)) | No single group MCLG; dichloroacetic acid carries an EPA MCLG of 0 ppb. | group limit (individual goals down to 0) |

## Manchester · Nashua · Concord · Seacoast vs. global best-in-class

| Dimension | Manchester now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| PFAS (Forever Chemicals) | Manchester 4.5 ppt PFOA (5.0 peak); Nashua/Pennichuck & Concord non-detect | Portsmouth 5.4 ppt PFOA (7.0 peak) / 4.3 PFOS; Aquarion Seacoast 4.7 PFOA / 4.5 PFOS (42.8% of tested NH > 4 ppt) | **Denmark 2 ppt legal limit (sum of 4 PFAS); Netherlands 4.4 ppt PEQ advisory** (Denmark & Netherlands) | NHDES adopted binding 11–18 ppt state PFAS MCLs early, yet EPA's stricter 4 ppt 2029 federal bar leaves 16 of 51 tested NH utilities (313,322 residents) needing additional polishing. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |
| Unregulated Bedrock Private Wells (#2 Highest Share in U.S.) | 496,874 New Hampshire residents (35.1% of state) rely on private domestic wells | Granite bedrock exposes private wells to natural arsenic (NHDES 5 ppb public MCL does not bind private wells), radon, uranium & PFAS | **Denmark maps 100% of aquifers and connects nearly all rural homes to monitored waterworks** (Denmark) | New Hampshire tightened its public arsenic MCL to 5 ppb in 2021, but over one-third of residents drink from private wells outside public-water enforcement. [source](https://doi.org/10.5066/F7TB15V5) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Concord | Manchester | Nashua (Pennichuck) | Portsmouth | Seacoast / Hampton (Aquarion NH) |
|---|---|---|---|---|---|
| Lead | **fails health** | ok | **peak > health** | **peak > health** | ok |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | **FAILS LEGAL** | — | **FAILS LEGAL** | **FAILS LEGAL** |
| PFOS (PFAS) | — | — | — | **FAILS LEGAL** | **FAILS LEGAL** |
| PFHxS (PFAS) | — | — | — | ok | — |
| PFNA (PFAS) | — | — | — | — | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Concord (Concord Water Department, 2025)

PWSID `NH0501010` · ~44,215 people · Penacook Lake & Contoocook River (surface water). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/NH0501010/JSON)

New Hampshire's state capital (~44k residents). Zero recent EPA health violations, low tap lead (1.0 ppb latest 90th pct; 3.0–5.0 ppb prior), and non-detect PFAS in EPA UCMR 5.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1 ppb (range 1–5), EPA SDWIS LCR 90th percentile (1.0 ppb latest; 3.0–5.0 ppb in prior cycles) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| PFNA (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA's 15 ppb Action Level and Dutch 5 ppb bar, above EPA's 0 ppb health goal.
- **PFOA (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.
- **PFOS (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.
- **PFHxS (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.
- **PFNA (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.

## Manchester (Manchester Water Works, 2026)

PWSID `NH1471010` · ~123,500 people · Lake Massabesic (surface water). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

New Hampshire's largest public water utility (~124k residents). Zero recent EPA health violations and 0.0 ppb 90th-percentile tap lead across the last 3 EPA SDWIS cycles, yet EPA UCMR 5 July 2026 testing detected PFOA averaging 4.5 ppt (4.0–5.0 ppt) — passing NHDES's 12 ppt state MCL while exceeding EPA's 2029 4.0 ppt federal limit.

**Summary:** 1 legal failure, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| PFOA (PFAS) | 4.5 ppt (range 4–5), EPA UCMR 5 July 2026 entry-point samples (4 detections: 4.0–5.0 ppt) | 4 ppt | 0 ppt | **fails legal limit** |
| Lead | 0 ppb, EPA SDWIS LCR 90th percentile (0.0 ppb across last 3 compliance cycles) | 15 ppb | 0 ppb | passes both |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| PFNA (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **PFOA (PFAS)**: Passes NHDES's 12 ppt state MCL, but exceeds EPA's 4.0 ppt 2029 federal MCL and Denmark's 2 ppt limit.
- **Lead**: Meets EPA's 0 ppb health goal, EPA's 15 ppb Action Level, and the Dutch 5 ppb bar at the 90th percentile.
- **PFOS (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.
- **PFHxS (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.
- **PFNA (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.

## Nashua (Pennichuck) (Pennichuck Water Works, 2025)

PWSID `NH1621010` · ~88,853 people · Pennichuck Brook ponds & Merrimack River (surface water). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/NH1621010/JSON)

New Hampshire's second-largest water utility (~89k residents in Greater Nashua). Zero recent EPA health violations, 0.0 ppb latest 90th-percentile tap lead (2.0 ppb prior), and non-detect PFAS in EPA UCMR 5.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 1 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb (range 0–2), EPA SDWIS LCR 90th percentile (0.0 ppb in last 2 cycles; 2.0 ppb prior) | 15 ppb | 0 ppb | **peak above health bar** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| PFNA (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Meets EPA's 0 ppb health goal and Dutch 5 ppb bar in recent 90th-percentile testing.
- **PFOA (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.
- **PFOS (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.
- **PFHxS (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.
- **PFNA (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.

## Portsmouth (Portsmouth Water Works, 2026)

PWSID `NH1951010` · ~33,000 people · Bellamy Reservoir & Seacoast groundwater wells (near Pease AFFF corridor). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Seacoast regional hub (~33k residents; adjacent to the historic Pease Air Force Base AFFF PFAS site). Achieves 0.0 ppb latest 90th-percentile tap lead, while EPA UCMR 5 July 2026 lab data show PFOA averaging 5.4 ppt (peak 7.0 ppt), PFOS averaging 4.3 ppt (peak 5.0 ppt), and PFHxS at 4.3 ppt — exceeding EPA's 2029 4.0 ppt PFOA/PFOS MCLs.

**Summary:** 2 legal failures, 0 pass legal but fail the health bar, 1 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| PFOA (PFAS) | 5.4 ppt (range 4–7), EPA UCMR 5 July 2026 entry-point samples (5 detections: 4.0–7.0 ppt) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 4.3 ppt (range 4–5), EPA UCMR 5 July 2026 entry-point samples (3 detections: 4.0–5.0 ppt) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 4.3 ppt (range 4–5), EPA UCMR 5 July 2026 entry-point samples (3 detections: 4.0–5.0 ppt) | 10 ppt | 10 ppt | passes both |
| Lead | 0 ppb (range 0–1), EPA SDWIS LCR 90th percentile (0.0 ppb latest; 1.0 ppb in prior cycles) | 15 ppb | 0 ppb | **peak above health bar** |
| PFNA (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **PFOA (PFAS)**: Exceeds EPA's 4.0 ppt 2029 federal MCL (peak 7.0 ppt) and Denmark's 2 ppt bar.
- **PFOS (PFAS)**: Exceeds EPA's 4.0 ppt 2029 federal MCL (peak 5.0 ppt).
- **PFHxS (PFAS)**: Below EPA's 10 ppt MCL/MCLG, reflects legacy AFFF mixture.
- **Lead**: Meets EPA's 0 ppb health goal and Dutch 5 ppb bar in latest 90th-percentile testing.
- **PFNA (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.

## Seacoast / Hampton (Aquarion NH) (Aquarion Water Company of New Hampshire, 2026)

PWSID `NH1051010` · ~34,000 people · Seacoast coastal groundwater wellfields (Hampton, North Hampton & Rye). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Coastal Seacoast utility (~34k residents). Achieves 0.0 ppb 90th-percentile tap lead, yet EPA UCMR 5 July 2026 lab data show both PFOA (4.7 ppt) and PFOS (4.5 ppt) exceeding EPA's 2029 4.0 ppt federal MCLs.

**Summary:** 2 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| PFOA (PFAS) | 4.7 ppt, EPA UCMR 5 July 2026 entry-point sample (4.7 ppt) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 4.5 ppt, EPA UCMR 5 July 2026 entry-point sample (4.5 ppt) | 4 ppt | 0 ppt | **fails legal limit** |
| Lead | 0 ppb, EPA SDWIS LCR 90th percentile (0.0 ppb across last 3 compliance cycles) | 15 ppb | 0 ppb | passes both |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| PFNA (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **PFOA (PFAS)**: Exceeds EPA's 4.0 ppt 2029 federal MCL and Denmark's 2 ppt bar.
- **PFOS (PFAS)**: Exceeds EPA's 4.0 ppt 2029 federal MCL and 0 ppt health goal.
- **Lead**: Meets EPA's 0 ppb health goal and Dutch 5 ppb bar at the 90th percentile.
- **PFHxS (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.
- **PFNA (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.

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
  - New Hampshire enacted a binding 12 ppt state PFOA MCL in 2019–2020 ahead of EPA, now superseded downward by EPA's 4 ppt federal limit (effective 2029) against a 0 ppt health goal — hitting 16 of 51 tested NH utilities (42.8% of tested residents).
  - Legal (EPA MCL (2029); NHDES 12 ppt active now): 4 ppt. [source](https://www.des.nh.gov/water/drinking-water/public-water-systems/pfas-and-drinking-water)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFOS (PFAS)** (`pfos`)
  - NHDES enacted a binding 15 ppt state PFOS MCL in 2019–2020, now dropping to EPA's 4 ppt federal limit (effective 2029) against a 0 ppt health goal.
  - Legal (EPA MCL (2029); NHDES 15 ppt active now): 4 ppt. [source](https://www.des.nh.gov/water/drinking-water/public-water-systems/pfas-and-drinking-water)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFHxS (PFAS)** (`pfhxs`)
  - NHDES enacted a binding 18 ppt state PFHxS MCL in 2019–2020; EPA finalized a stricter 10 ppt MCL and MCLG in 2024.
  - Legal (EPA MCL (2029); NHDES 18 ppt active now): 10 ppt. [source](https://www.des.nh.gov/water/drinking-water/public-water-systems/pfas-and-drinking-water)
  - Health (EPA health goal (MCLG)): 10 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFNA (PFAS)** (`pfna`)
  - NHDES enacted a binding 11 ppt state PFNA MCL in 2019–2020; EPA finalized a 10 ppt federal MCL and health goal in 2024.
  - Legal (EPA MCL (2029); NHDES 11 ppt active now): 10 ppt. [source](https://www.des.nh.gov/water/drinking-water/public-water-systems/pfas-and-drinking-water)
  - Health (EPA health goal (MCLG)): 10 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Arsenic** (`arsenic`)
  - New Hampshire tightened its state arsenic MCL to 5 ppb in July 2021 — twice as strict as EPA's 10 ppb federal limit — to confront natural granite-bedrock arsenic across NH groundwater, though EPA's cancer health goal remains 0 ppb.
  - Legal (NHDES MCL (2x stricter than EPA 10 ppb)): 5 ppb. [source](https://www.des.nh.gov/water/drinking-water)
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
