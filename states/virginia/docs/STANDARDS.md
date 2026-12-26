# Virginia drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Virginia Department of Health (VDH Office of Drinking Water) guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (VA city must meet) | Health bar | Gap |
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

## Northern Virginia & Richmond vs. global best-in-class

| Dimension | Richmond now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| PFAS across Northern VA, Hampton Roads & Roanoke | Richmond (James River): non-detect PFAS; statewide: 2.46M Virginians (35.3% tested) > EPA 4 ppt MCLs | Roanoke (WVWA): 8.9 ppt PFOA / 6.3 ppt PFOS; Fairfax Water: 7.4 ppt PFOA / 5.7 ppt PFOS; Newport News: 6.1 ppt PFOS; Norfolk: 5.8 ppt PFOS | **2.0 ppt legal limit (sum of 4 PFAS)** (Denmark) | Four of Virginia's five major regional water hubs exceed EPA's 2024 4 ppt federal PFAS limits (up to 7.6x Denmark's 2 ppt sum-of-4-PFAS cap), putting over a third of tested Virginians in line for major GAC or ion-exchange treatment upgrades before 2029. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |
| $55.2B capital backlog & 1.56M private wells | Richmond: 3.59 ppb lead; VA 20-yr backlog: $55.2B ($6,216/person — #7 highest per capita in U.S.) | Richmond: 3.59 ppb lead; 1.56M Virginians (17.5%) on unregulated private wells; 303 L/day home use | **5.0 ppb lead cap; >99.9% on public networks; 97–123 L/day home use** (Netherlands & Denmark) | Virginia keeps major-city tap lead low (0.0–3.59 ppb) and has relatively few lead service lines (18,404), but faces a massive $45.8B clean-water/Chesapeake Bay backlog plus $9.4B in drinking-water upgrades alongside 1.56M unregulated private wells. [source](https://www.epa.gov/system/files/other-files/2023-09/7th%20DWINSA%20Total%20Need.xlsx) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Fairfax County / Northern VA (Fairfax Water) | Newport News (Peninsula) | Norfolk (also supplying Virginia Beach) | Richmond | Roanoke (Western VA Water Authority) |
|---|---|---|---|---|---|
| Lead | **fails health** | ok | ok | **fails health** | ok |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | **FAILS LEGAL** | — | — | — | **FAILS LEGAL** |
| PFOS (PFAS) | **FAILS LEGAL** | **FAILS LEGAL** | **FAILS LEGAL** | — | **FAILS LEGAL** |
| PFHxS (PFAS) | — | ok | — | — | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | **FAILS LEGAL** |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Fairfax County / Northern VA (Fairfax Water) (Fairfax County Water Authority (Fairfax Water), 2024)

PWSID `VA6059501` · ~1,121,613 people · Surface water (Potomac River — Corbalis Plant; Occoquan Reservoir — Griffith Plant). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Virginia's largest water utility (1.12M direct customers, ~2M including wholesale) holds tap lead very low at 1.2 ppb (2023) with zero recent SDWA health violations, but EPA UCMR 5 detected 7.4 ppt PFOA and 5.7 ppt PFOS (both above EPA's 4 ppt MCLs) plus 21.5 ppt PFPeA and 17.6 ppt PFBA.

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.2 ppb (range 0.63–1.2), EPA SDWIS LCR 90th percentile (1.2 ppb in Dec 2023; 1.0 ppb in 2020; 0.63 ppb in 2017) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 7.4 ppt (range 0–7.4), EPA UCMR 5 July 2026 archive entry-point peak (Sep 2024; 720 records through Dec 2024) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 5.7 ppt (range 0–5.7), EPA UCMR 5 July 2026 archive entry-point peak (Sep 2024; alongside 21.5 ppt PFPeA, 17.6 ppt PFBA, 17.1 ppt PFHxA, 10.1 ppt 6:2 FTS, 8.1 ppt PFBS) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA and Dutch tap-lead limits; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Nearly 2x EPA's 4.0 ppt federal PFOA MCL (effective 2029).
- **PFOS (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOS MCL (effective 2029) and drives a 13.1 ppt combined PFOA+PFOS peak (6.5x Denmark's 2 ppt sum-of-4-PFAS cap).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (720 records through Dec 2024; all below 3.0 ppt MRL).

## Newport News (Peninsula) (Newport News Waterworks, 2025)

PWSID `VA3700500` · ~407,300 people · Surface water (Chickahominy River & coastal reservoirs) + brackish groundwater RO plant. [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Serving 407k Virginia Peninsula residents with 0.0 ppb 90th-percentile tap lead (2019–2025) and zero recent EPA health violations, Newport News recorded 6.1 ppt PFOS (exceeding EPA's 4 ppt federal MCL) and 5.0 ppt PFHxS in EPA UCMR 5.

**Summary:** 1 legal failure, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, EPA SDWIS LCR 90th percentile (0.0 ppb across 2019, 2022, and 2025 compliance cycles) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | 6.1 ppt (range 0–6.1), EPA UCMR 5 July 2026 archive entry-point peak (Jun 2023; 240 records through Jan 2024) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 5 ppt (range 0–5), EPA UCMR 5 July 2026 archive entry-point peak (Apr 2023; alongside 6.2 ppt PFBA, 5.0 ppt PFPeA, 4.9 ppt PFHxA) | 10 ppt | 10 ppt | passes both |

### City notes
- **Lead**: Meets EPA's 0 ppb health goal at the 90th percentile; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through Jan 2024; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOS MCL (effective 2029).
- **PFHxS (PFAS)**: Below EPA's 10.0 ppt PFHxS MCL, pushing combined regulated PFAS to 11.1 ppt (5.5x Denmark's 2 ppt sum-of-4-PFAS cap).

## Norfolk (also supplying Virginia Beach) (City of Norfolk Department of Utilities, 2023)

PWSID `VA3710100` · ~234,220 people · Surface water (Lake Gaston pipeline, Western Tidewater reservoirs & Nottoway/Blackwater Rivers). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Treating water for 234k Norfolk residents plus 438k wholesale Virginia Beach customers, Norfolk holds tap lead at 0.0 ppb (2017–2023) with zero recent SDWA health violations, but EPA UCMR 5 detected 5.8 ppt PFOS — exceeding EPA's 4 ppt federal MCL.

**Summary:** 1 legal failure, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, EPA SDWIS LCR 90th percentile (0.0 ppb across 2017, 2020, and 2023 compliance cycles) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | 5.8 ppt (range 0–5.8), EPA UCMR 5 July 2026 archive entry-point peak (Feb 2023; 240 records through Nov 2023) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Meets EPA's 0 ppb health goal at the 90th percentile; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through Nov 2023; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOS MCL (effective 2029) and is 2.9x Denmark's 2 ppt sum-of-4-PFAS cap.
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through Nov 2023; all below 3.0 ppt MRL).

## Richmond (City of Richmond Department of Public Utilities, 2025)

PWSID `VA4760100` · ~233,655 people · Surface water (James River — Richmond Water Treatment Plant). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/VA4760100/JSON)

Virginia's capital tests non-detect for PFAS across 120 EPA UCMR 5 records (through Aug 2024) and holds 90th-percentile tap lead at 3.59 ppb (Dec 2025), while prioritizing aging James River plant resilience and backup power after a 2020 TOC treatment-technique notice.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 3.59 ppb (range 2.5–3.7), EPA SDWIS LCR 90th percentile (3.59 ppb in Dec 2025; 3.7 ppb in 2022; 2.5 ppb in 2019) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2020-07-01** (Stage 1 DBPR (Rule 210) · Total Organic Carbon (DBP Precursors)): EPA SDWIS health-based insufficient Total Organic Carbon (DBP precursor) removal Treatment Technique violation (code 46) recorded on 2020-07-01. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/VA4760100/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: Passes EPA's 15 ppb action level and Dutch 5 ppb cap; EPA SDWIS logged one Jul 2020 total organic carbon treatment-technique notice (code 2920 / 46).
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Aug 2024; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Aug 2024; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Aug 2024; all below 3.0 ppt MRL).

## Roanoke (Western VA Water Authority) (Western Virginia Water Authority (WVWA), 2025)

PWSID `VA2770900` · ~182,700 people · Surface water (Carvins Cove, Spring Hollow & Smith Mountain Lake reservoirs) & karst springs/wells. [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Serving 183k Roanoke Valley residents with 0.0 ppb tap lead (2022–2025), WVWA logged Virginia's highest major-hub PFAS detections in EPA UCMR 5: 8.9 ppt PFOA, 6.3 ppt PFOS (both above EPA's 4 ppt MCLs), and 6.0 ppt HFPO-DA (GenX).

**Summary:** 3 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, EPA SDWIS LCR 90th percentile (0.0 ppb across 2022 and 2025 compliance cycles) | 15 ppb | 0 ppb | passes both |
| PFOA (PFAS) | 8.9 ppt (range 0–8.9), EPA UCMR 5 July 2026 archive entry-point peak (Sep 2023; 1,140 records through Mar 2024; alongside 6.0 ppt HFPO-DA/GenX and 22.8 ug/L lithium) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 6.3 ppt (range 0–6.3), EPA UCMR 5 July 2026 archive entry-point peak (Mar 2024) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| Total Trihalomethanes (TTHM) | 81 ppb, EPA SDWIS Stage 2 DBPR MCL violation (Jan 2020 LRAA = 81.0 ppb vs. 80 ppb federal MCL) | 80 ppb | group (down to 0) | **fails legal limit** |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2020-01-01** (Stage 2 DBPR (Rule 220) · Total Trihalomethanes (TTHM)): EPA SDWIS health-based Stage 2 DBPR TTHM MCL violation at 81.0 ppb LRAA (code 02/2950 vs. 80 ppb federal MCL) recorded in Jan 2020. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/VA2770900/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: Meets EPA's 0 ppb health goal at the 90th percentile; note EPA SDWIS logged one Jan 2020 TTHM MCL violation (81 ppb, code 2950).
- **PFOA (PFAS)**: More than 2x EPA's 4.0 ppt federal PFOA MCL (effective 2029) and triggered upstream industrial PFAS tracing.
- **PFOS (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOS MCL (effective 2029), driving a 15.2 ppt combined PFOA+PFOS peak (7.6x Denmark's 2 ppt cap).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (1,140 records through Mar 2024; all below 3.0 ppt MRL).
- **Total Trihalomethanes (TTHM)**: Exceeded EPA's 80 ppb federal TTHM legal limit in Q1 2020.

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029). Override `[standard.legal]` if Virginia enforces a stricter or earlier state MCL.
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
