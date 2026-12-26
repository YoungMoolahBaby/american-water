# New Jersey drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and New Jersey Department of Environmental Protection (NJDEP) guidance values) are based on health alone.

**14 hazards tracked: 2 have no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (NJ city must meet) | Health bar | Gap |
|---|---|---|---|
| Lead | 15 ppb (EPA Action Level, 90th pct) | 0 ppb (EPA health goal (MCLG)) | **legal allows 15 ppb**, health goal is 0 |
| Copper | 1,300 ppb (EPA Action Level, 90th pct) | 1,300 ppb (EPA health goal (MCLG)) | same bar |
| PFOA (PFAS) | 4 ppt (EPA MCL (2029); NJDEP 14 ppt active now) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFOS (PFAS) | 4 ppt (EPA MCL (2029); NJDEP 13 ppt active now) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFNA (PFAS) | 10 ppt (EPA MCL (2029); NJDEP 13 ppt active since 2018) | 10 ppt (EPA health goal (MCLG)) | same bar |
| PFHxS (PFAS) | 10 ppt (EPA MCL, effective 2029) | 10 ppt (EPA health goal (MCLG)) | same bar |
| Arsenic | 5 ppb (NJDEP MCL (2x stricter than EPA 10 ppb)) | 0 ppb (EPA health goal (MCLG)) | **legal allows 5 ppb**, health goal is 0 |
| Nitrate (as N) | 10 ppm (EPA MCL) | 10 ppm (EPA health goal (MCLG)) | same bar |
| Manganese | none (unregulated) | 300 ppb (EPA lifetime health advisory) | **no legal limit** |
| Combined Radium (226 + 228) | 5 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 5 pCi/L**, health goal is 0 |
| Gross Alpha Particle Activity | 15 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 15 pCi/L**, health goal is 0 |
| Total Trihalomethanes (TTHM) | 80 ppb (EPA MCL (LRAA)) | No single group MCLG; individual THM compounds carry EPA MCLGs down to 0 ppb. | group limit (individual goals down to 0) |
| Haloacetic Acids (HAA5) | 60 ppb (EPA MCL (LRAA)) | No single group MCLG; dichloroacetic acid carries an EPA MCLG of 0 ppb. | group limit (individual goals down to 0) |
| Sodium | none (unregulated) | 20 ppm (EPA low-sodium diet advisory (NJDEP secondary RUL: 50 ppm)) | **no legal limit** |

## North & Central NJ · Trenton vs. global best-in-class

| Dimension | Newark now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| PFAS (Forever Chemicals) | Newark 4.8 ppt PFOA; NJAW Raritan 7.0 ppt PFOA / 6.0 ppt PFOS | Passaic Valley 9.9 ppt PFOA / 6.9 ppt PFOS; Veolia Hackensack 9.3 ppt PFOA (14.0 ppt peak) | **Denmark 2 ppt legal limit (sum of 4 PFAS); Netherlands 4.4 ppt PEQ advisory** (Denmark & Netherlands) | 78.5% of NJ's UCMR 5 tested population (6.81M residents across 156/265 utilities — #1 in the Lower 48) exceeds EPA's 2029 4 ppt PFOA/PFOS limits, sitting between NJ's 2020 13–14 ppt bar and EPA's 4 ppt rule. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |
| Lead at the Tap & 2031 Removal Mandate | Newark cut 90th-pct lead to 4.0 ppb (0–4.0) after replacing ~23,000 lead lines | Veolia Hackensack 5.8 ppb (was 11.0 ppb); Trenton Water Works 6.0 ppb (205,771 NJ lines left) | **Netherlands 5 ppb legal limit (nearly zero lead pipes remaining)** (Netherlands) | New Jersey's 2021 law mandates 100% lead-line removal by 2031 (6 years ahead of EPA), yet 205,771 lead/GRR lines remain statewide and major utilities still exceed the Dutch 5 ppb legal bar. [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/NJ0238001/JSON) |
| Disinfection Byproducts & Governance | NJAW Raritan 46 ppb TTHM / 35 ppb HAA5 | Trenton Water Works 81.0 ppb TTHM LRAA violation (Q4 2024; NJDEP UAO & voided lab data) | **Netherlands distributes chlorine-free water (~0 ppb TTHM) with 99.83% ILT audit compliance** (Netherlands) | Municipal governance breakdowns like Trenton Water Works (8 rules violated in 3 years, >2,100 falsified samples voided) contrast starkly with audited regional water companies. [source](https://data.epa.gov/efservice/VIOLATION/PWSID/NJ1111001/IS_HEALTH_BASED_IND/Y/JSON) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Hackensack / Bergen (Veolia NJ) | Newark | Passaic Valley (Paterson / Clifton) | Raritan / Central NJ (NJAW) | Trenton (Trenton Water Works) |
|---|---|---|---|---|---|
| Lead | **fails health** | **fails health** | **fails health** | **fails health** | **fails health** |
| Copper | — | — | — | ok | — |
| PFOA (PFAS) | **FAILS LEGAL** | **FAILS LEGAL** | **FAILS LEGAL** | **FAILS LEGAL** | — |
| PFOS (PFAS) | **FAILS LEGAL** | — | **FAILS LEGAL** | **FAILS LEGAL** | — |
| PFNA (PFAS) | — | — | — | — | — |
| PFHxS (PFAS) | ok | — | ok | ok | — |
| Arsenic | — | — | — | **fails health** | — |
| Nitrate (as N) | — | — | — | ok | — |
| Manganese | — | — | — | ok | — |
| Combined Radium (226 + 228) | — | — | — | **fails health** | — |
| Gross Alpha Particle Activity | — | — | — | **fails health** | — |
| Total Trihalomethanes (TTHM) | — | — | — | legal (group) | **FAILS LEGAL** |
| Haloacetic Acids (HAA5) | — | **FAILS LEGAL** | — | legal (group) | — |
| Sodium | — | — | — | **unreg > health** | — |

## Hackensack / Bergen (Veolia NJ) (Veolia Water New Jersey — Hackensack System, 2026)

PWSID `NJ0238001` · ~792,713 people · Oradell Reservoir / Hackensack River & Wanaque Reservoir (surface water). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

New Jersey's largest single drinking-water system (~793k residents across Bergen & Hudson counties). EPA UCMR 5 July 2026 primary lab data show PFOA averaging 9.3 ppt (peak 14.0 ppt — right at NJDEP's 14 ppt MCL and 3.5x EPA's 4 ppt 2029 MCL) and PFOS averaging 6.3 ppt (peak 8.1 ppt). EPA SDWIS 90th-percentile tap lead sits at 5.8 ppb (down from 11.0 ppb, still above the Dutch 5 ppb bar).

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| PFOA (PFAS) | 9.3 ppt (range 5.1–14), EPA UCMR 5 July 2026 entry-point samples (12 detections: 5.1–14.0 ppt) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 6.3 ppt (range 5–8.1), EPA UCMR 5 July 2026 entry-point samples (8 detections: 5.0–8.1 ppt) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 3.9 ppt (range 3.3–4.7), EPA UCMR 5 July 2026 entry-point samples (7 detections: 3.3–4.7 ppt) | 10 ppt | 10 ppt | passes both |
| Lead | 5.8 ppb (range 5.8–11), EPA SDWIS LCR 90th percentile (5.8 ppb latest; 7.1–11.0 ppb in prior cycles) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFNA (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2021-01-01** (Lead and Copper Rule (Rule 350) · Lead and Copper Rule): EPA SDWIS health-based lead service line replacement / post-CCT compliance violation (code 64) recorded on 2021-01-01. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/NJ0238001/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **PFOA (PFAS)**: More than double EPA's 4.0 ppt 2029 federal MCL on average (peak 14.0 ppt hits NJ's 2020 state limit); requires major PFAS treatment expansion.
- **PFOS (PFAS)**: Exceeds EPA's 4.0 ppt 2029 federal MCL and 0 ppt health goal.
- **PFHxS (PFAS)**: Below EPA's 10 ppt MCL/MCLG, adds to cumulative PFAS mixture.
- **Lead**: Passes EPA's 15 ppb Action Level, but exceeds EPA's 0 ppb health goal and the Dutch 5 ppb legal limit.
- **PFNA (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.

## Newark (Newark Department of Water and Sewer Utilities, 2025)

PWSID `NJ0714001` · ~294,274 people · Pequannock Watershed & Wanaque Reservoir (surface water). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/NJ0714001/JSON)

National proof-of-concept for lead removal: Newark replaced ~23,000 lead service lines block-by-block and cut 90th-percentile tap lead to 0–4.03 ppb (passing both EPA's 15 ppb AL and the Dutch 5 ppb legal bar). However, EPA UCMR 5 July 2026 lab data show Newark's PFOA averaging 4.8 ppt (4.3–5.3 ppt) — exceeding EPA's 2029 4.0 ppt federal MCL.

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| PFOA (PFAS) | 4.8 ppt (range 4.3–5.3), EPA UCMR 5 July 2026 entry-point samples (4 detections: 4.3–5.3 ppt) | 4 ppt | 0 ppt | **fails legal limit** |
| Lead | 4 ppb (range 0–4), EPA SDWIS LCR 90th percentile (0.0–4.03 ppb across recent post-replacement cycles) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| PFNA (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| Haloacetic Acids (HAA5) | 66 ppb, EPA SDWIS Stage 2 DBPR MCL violation (Jan 2020 LRAA = 66.0 ppb vs. 60 ppb federal MCL) | 60 ppb | group (down to 0) | **fails legal limit** |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2022-07-01** (LCR (Rule 350) · Lead and Copper Rule): EPA SDWIS health-based Lead and Copper Rule corrosion-control Treatment Technique violation (code 59) recorded in Jul 2022. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/NJ0714001/IS_HEALTH_BASED_IND/Y/JSON)
- **2020-01-01** (Stage 2 DBPR (Rule 220) · Haloacetic Acids (HAA5)): EPA SDWIS health-based Stage 2 DBPR HAA5 MCL violation at 66.0 ppb LRAA (vs. 60 ppb EPA MCL), alongside Sep 2020 SWTR/IESWTR filtration Treatment Technique violations. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/NJ0714001/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **PFOA (PFAS)**: Passes NJDEP's 2020 14 ppt state MCL, but exceeds EPA's 4.0 ppt 2029 federal MCL and Denmark's 2 ppt legal limit.
- **Lead**: Dramatically reduced after replacing ~23,000 lead lines; passes EPA's 15 ppb AL and Dutch 5 ppb bar, above EPA's 0 ppb health goal.
- **PFOS (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.
- **PFHxS (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.
- **PFNA (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.
- **Haloacetic Acids (HAA5)**: Exceeded EPA's 60 ppb Haloacetic Acids (HAA5) legal limit in Q1 2020 prior to Pequannock plant optimization.

## Passaic Valley (Paterson / Clifton) (Passaic Valley Water Commission (PVWC), 2026)

PWSID `NJ1605002` · ~310,483 people · Passaic River & Wanaque Reservoir (surface water). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Major northern NJ regional public water commission serving Paterson, Passaic, and Clifton. EPA UCMR 5 July 2026 lab data show PFOA averaging 9.9 ppt (peak 11.5 ppt — nearly 3x EPA's 4.0 ppt 2029 MCL) and PFOS averaging 6.9 ppt (peak 7.7 ppt) from urban Passaic River intakes, while tap lead stays low (1.62 ppb 90th pct).

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| PFOA (PFAS) | 9.9 ppt (range 6.3–11.5), EPA UCMR 5 July 2026 entry-point samples (4 detections: 6.3–11.5 ppt) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 6.9 ppt (range 5.8–7.7), EPA UCMR 5 July 2026 entry-point samples (3 detections: 5.8–7.7 ppt) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 3.2 ppt (range 3.1–3.2), EPA UCMR 5 July 2026 entry-point samples (2 detections: 3.1–3.2 ppt) | 10 ppt | 10 ppt | passes both |
| Lead | 1.6 ppb (range 1.6–4), EPA SDWIS LCR 90th percentile (1.62 ppb latest; 2.4–4.0 ppb in prior cycles) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFNA (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2021-07-01** (Lead and Copper Rule (Rule 350) · Lead and Copper Rule): EPA SDWIS health-based Water Quality Parameter (WQP) corrosion-control non-compliance violation (code 59) recorded on 2021-07-01. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/NJ1605002/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **PFOA (PFAS)**: Passes NJDEP's 14 ppt state MCL, but fails EPA's 4.0 ppt 2029 federal MCL by ~2.5x on average.
- **PFOS (PFAS)**: Passes NJDEP's 13 ppt state MCL, but fails EPA's 4.0 ppt 2029 federal MCL.
- **PFHxS (PFAS)**: Below EPA's 10 ppt MCL/MCLG.
- **Lead**: Passes EPA's 15 ppb Action Level and Dutch 5 ppb bar, above EPA's 0 ppb health goal.
- **PFNA (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.

## Raritan / Central NJ (NJAW) (New Jersey American Water — Raritan System, 2025)

PWSID `NJ2004002` · ~615,430 people · Raritan & Millstone Rivers, D&R Canal, and groundwater wells. [Water quality report](https://www.amwater.com/ccr/raritan.pdf)

New Jersey's second-largest water system (~615k residents across central NJ). Met NJDEP's 2025 state rules, but its 2025 CCR shows PFOA at 7.0 ppt and PFOS at 6.0 ppt (both failing EPA's 2029 4.0 ppt federal MCLs) and road-salt-driven sodium spiking to 99 ppm — nearly double NJDEP's 50 ppm secondary limit and 5x EPA's 20 ppm low-sodium advisory.

**Summary:** 2 legal failures, 4 pass legal but fail the health bar, 1 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| PFOA (PFAS) | 7 ppt (range 0–7), 2025 CCR highest compliance result at treatment plant (range ND–7.0 ppt; UCMR 5 peak 7.5 ppt) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 6 ppt (range 0–6), 2025 CCR highest compliance result at treatment plant (range ND–6.0 ppt; UCMR 5 peak 6.8 ppt) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 3.6 ppt (range 3.5–3.6), EPA UCMR 5 July 2026 entry-point samples (2 detections: 3.5–3.6 ppt) | 10 ppt | 10 ppt | passes both |
| Sodium | 99 ppm (range 32–99), 2025 CCR treatment plant highest result (range 32–99 ppm) | unregulated | 20 ppm | **unregulated; above health bar** |
| Total Trihalomethanes (TTHM) | 46 ppb (range 6–67), 2025 CCR highest LRAA across 14 distribution sites (DBP2-2: 46 ppb; range 6–67 ppb) | 80 ppb | group (down to 0) | passes legal (group limit) |
| Haloacetic Acids (HAA5) | 35 ppb (range 2–53), 2025 CCR highest LRAA across 14 distribution sites (Site 5: 35 ppb; range 2–53 ppb) | 60 ppb | group (down to 0) | passes legal (group limit) |
| Lead | 2 ppb (range 0–15), 2025 CCR 90th percentile across 54 homes (range ND–15 ppb; 0 above AL) | 15 ppb | 0 ppb | **passes legal, fails health** |
| Copper | 300 ppb (range 0–350), 2025 CCR 90th percentile (0.30 ppm across 54 homes; range ND–0.35 ppm) | 1,300 ppb | 1,300 ppb | passes both |
| Arsenic | 1 ppb (range 0–1), 2025 CCR treatment plant compliance sample (range ND–1.0 ppb) | 5 ppb | 0 ppb | **passes legal, fails health** |
| Gross Alpha Particle Activity | 4 pCi/L (range 0–4), 2025 CCR treatment plant compliance sample (range ND–4.0 pCi/L) | 15 pCi/L | 0 pCi/L | **passes legal, fails health** |
| Combined Radium (226 + 228) | 1 pCi/L (range 0–1), 2025 CCR combined radium 226+228 compliance sample (range ND–1.0 pCi/L) | 5 pCi/L | 0 pCi/L | **passes legal, fails health** |
| Manganese | 50 ppb (range 0–50), 2025 CCR treatment plant highest result (0.05 ppm; range ND–0.05 ppm) | unregulated | 300 ppb | passes both |
| Nitrate (as N) | 2 ppm (range 0.6–2), 2025 CCR treatment plant compliance sample (range 0.6–2.0 ppm) | 10 ppm | 10 ppm | passes both |
| PFNA (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **PFOA (PFAS)**: Passes NJDEP's 14 ppt state MCL, but fails EPA's 4.0 ppt 2029 federal MCL and 0 ppt health goal.
- **PFOS (PFAS)**: Passes NJDEP's 13 ppt state MCL, but fails EPA's 4.0 ppt 2029 federal MCL and 0 ppt health goal.
- **PFHxS (PFAS)**: Below EPA's 10 ppt MCL/MCLG.
- **Sodium**: Unregulated federally, but nearly 2x NJDEP's 50 ppm secondary Recommended Upper Limit and nearly 5x EPA's 20 ppm low-sodium diet advisory.
- **Total Trihalomethanes (TTHM)**: Passes EPA's 80 ppb group MCL.
- **Haloacetic Acids (HAA5)**: Passes EPA's 60 ppb group MCL.
- **Lead**: Passes EPA's 15 ppb Action Level and Dutch 5 ppb bar, above EPA's 0 ppb health goal.
- **Copper**: Well below EPA's 1,300 ppb Action Level and health goal.
- **Arsenic**: Passes NJDEP's stricter 5 ppb state MCL, above EPA's 0 ppb cancer health goal.
- **Gross Alpha Particle Activity**: Passes EPA's 15 pCi/L legal limit, above EPA's 0 pCi/L health goal.
- **Combined Radium (226 + 228)**: Passes EPA's 5 pCi/L legal limit, above EPA's 0 pCi/L health goal.
- **Manganese**: At EPA's 50 ppb secondary staining threshold; well below EPA's 300 ppb lifetime health advisory.
- **Nitrate (as N)**: Well below the 10 ppm legal and health bar.
- **PFNA (PFAS)**: Not detected above MRL in EPA UCMR 5 July 2026 sampling.

## Trenton (Trenton Water Works) (Trenton Water Works (TWW), 2025)

PWSID `NJ1111001` · ~217,000 people · Delaware River (surface water). [Water quality report](https://data.epa.gov/efservice/VIOLATION/PWSID/NJ1111001/IS_HEALTH_BASED_IND/Y/JSON)

New Jersey's capital utility (serving Trenton, Ewing, Hamilton, Lawrence, and Hopewell) — operating under an NJDEP Unilateral Administrative Order since Oct 2022 with 8 rules violated in 3 years. EPA SDWIS logged an 81.0 ppb TTHM MCL violation in Q4 2024 (failing the 80 ppb federal limit) and 6.0 ppb 90th-percentile tap lead, alongside a late-2024 scandal in which NJDEP voided >2,100 falsified samples and levied a $235,000 fine.

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Total Trihalomethanes (TTHM) | 81 ppb (range 81–82), EPA SDWIS Stage 2 DBP MCL violations (Q4 2024 LRAA = 81.0 ppb; Q3 2021 LRAA = 82.0 ppb vs. 80 ppb limit) | 80 ppb | group (down to 0) | **fails legal limit** |
| Lead | 6 ppb (range 3.3–6), EPA SDWIS LCR 90th percentile (6.0 ppb latest; 3.3–4.4 ppb in prior cycles) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| PFNA (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2024-10-01** (Stage 2 DBPR (Rule 220) · Total Trihalomethanes (TTHM)): EPA SDWIS health-based Stage 2 DBPR TTHM MCL violation at 81.0 ppb LRAA (vs. 80 ppb EPA MCL), repeating an 82.0 ppb violation in Jul 2021. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/NJ1111001/IS_HEALTH_BASED_IND/Y/JSON)
- **2021-07-01** (IESWTR (Rule 122) · Surface Water Turbidity / Filtration): EPA SDWIS health-based IESWTR single combined filter effluent turbidity Treatment Technique violation (code 43) alongside an 82.0 ppb TTHM MCL violation. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/NJ1111001/IS_HEALTH_BASED_IND/Y/JSON)
- **2021-01-01** (LCR (Rule 350) · Lead and Copper Rule): EPA SDWIS health-based Lead and Copper Rule corrosion-control / treatment-technique violations (code 59 in Jan 2021; code 64 in May 2020). [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/NJ1111001/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Total Trihalomethanes (TTHM)**: Failed EPA's 80 ppb federal legal MCL in dead-end distribution mains in both 2021 and 2024.
- **Lead**: Passes EPA's 15 ppb Action Level, but exceeds EPA's 0 ppb health goal and the Dutch 5 ppb legal limit.
- **PFOA (PFAS)**: Not detected across 4 EPA UCMR 5 entry-point samples through Apr 2023 (120 total Trenton UCMR 5 records).
- **PFOS (PFAS)**: Not detected across 4 EPA UCMR 5 entry-point samples through Apr 2023.
- **PFHxS (PFAS)**: Not detected across 4 EPA UCMR 5 entry-point samples through Apr 2023.
- **PFNA (PFAS)**: Not detected across 4 EPA UCMR 5 entry-point samples through Apr 2023.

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
  - NJDEP enacted a binding 14 ppt state PFOA MCL in 2020 (ahead of EPA), but EPA's 2024 federal limit drops the bar to 4 ppt by 2029 against a 0 ppt health goal — leaving 156 of 265 tested NJ utilities in a steep compliance cliff.
  - Legal (EPA MCL (2029); NJDEP 14 ppt active now): 4 ppt. [source](https://www.nj.gov/dep/watersupply/pfas/)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFOS (PFAS)** (`pfos`)
  - NJDEP enacted a binding 13 ppt state PFOS MCL in 2020, now superseded downward by EPA's 4 ppt federal limit (effective 2029) against a 0 ppt health goal.
  - Legal (EPA MCL (2029); NJDEP 13 ppt active now): 4 ppt. [source](https://www.nj.gov/dep/watersupply/pfas/)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFNA (PFAS)** (`pfna`)
  - New Jersey became the first U.S. state to adopt a binding PFNA MCL (13 ppt in 2018); EPA finalized a stricter 10 ppt federal MCL and health goal in 2024.
  - Legal (EPA MCL (2029); NJDEP 13 ppt active since 2018): 10 ppt. [source](https://www.nj.gov/dep/watersupply/pfas/)
  - Health (EPA health goal (MCLG)): 10 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFHxS (PFAS)** (`pfhxs`)
  - EPA finalized a 10 ppt MCL and MCLG in 2024 (reconsideration announced May 2025). Some states enforce stricter state PFHxS MCLs.
  - Legal (EPA MCL, effective 2029): 10 ppt. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 10 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Arsenic** (`arsenic`)
  - New Jersey enforces a 5 ppb state arsenic MCL — twice as strict as EPA's 10 ppb federal limit — though EPA's cancer health goal remains 0 ppb.
  - Legal (NJDEP MCL (2x stricter than EPA 10 ppb)): 5 ppb. [source](https://www.nj.gov/dep/watersupply/dw-standards.html)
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

**Sodium** (`sodium`)
  - NJDEP sets a 50 ppm secondary Recommended Upper Limit (not federally enforceable), while EPA advises 20 ppm for people on physician-prescribed low-sodium diets. Winter road salt drives urban NJ water supplies well above both.
  - Legal: no enforceable federal or state drinking water limit.
  - Health (EPA low-sodium diet advisory (NJDEP secondary RUL: 50 ppm)): 20 ppm. [source](https://www.epa.gov/sdwa/drinking-water-health-advisories-has)
