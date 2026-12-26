# Michigan drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Michigan Department of Environment, Great Lakes, and Energy (EGLE) guidance values) are based on health alone.

**13 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (MI city must meet) | Health bar | Gap |
|---|---|---|---|
| Lead | 12 ppb (Michigan LCR Action Level, eff. 2025) | 0 ppb (EPA health goal (MCLG)) | **legal allows 12 ppb**, health goal is 0 |
| Copper | 1,300 ppb (EPA / MI Action Level, 90th pct) | 1,300 ppb (EPA health goal (MCLG)) | same bar |
| PFOA (PFAS) | 4 ppt (EPA MCL eff. 2029 (MI active MCL: 8 ppt)) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFOS (PFAS) | 4 ppt (EPA MCL eff. 2029 (MI active MCL: 16 ppt)) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFNA (PFAS) | 6 ppt (Michigan state MCL (active since 2020)) | 6 ppt (Michigan health-based MCL) | same bar |
| PFHxS (PFAS) | 10 ppt (EPA MCL eff. 2029 (MI active MCL: 51 ppt)) | 10 ppt (EPA health goal (MCLG)) | same bar |
| Arsenic | 10 ppb (EPA / MI MCL) | 0 ppb (EPA health goal (MCLG)) | **legal allows 10 ppb**, health goal is 0 |
| Nitrate (as N) | 10 ppm (EPA / MI MCL) | 10 ppm (EPA health goal (MCLG)) | same bar |
| Manganese | none (unregulated) | 300 ppb (EPA lifetime health advisory) | **no legal limit** |
| Combined Radium (226 + 228) | 5 pCi/L (EPA / MI MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 5 pCi/L**, health goal is 0 |
| Gross Alpha Particle Activity | 15 pCi/L (EPA / MI MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 15 pCi/L**, health goal is 0 |
| Total Trihalomethanes (TTHM) | 80 ppb (EPA / MI MCL (LRAA)) | No single group MCLG; individual THM compounds carry EPA MCLGs down to 0 ppb. | group limit (individual goals down to 0) |
| Haloacetic Acids (HAA5) | 60 ppb (EPA / MI MCL (LRAA)) | No single group MCLG; dichloroacetic acid carries an EPA MCLG of 0 ppb. | group limit (individual goals down to 0) |

## Detroit, Flint, Grand Rapids, Kalamazoo & Lansing vs. global best-in-class

| Dimension | Detroit now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| Lead at the tap (90th percentile) | 8 ppb (2025, down from 13 ppb in 2024) | >12 ppb in several GLWA member suburbs | **5 ppb statutory limit (Netherlands)** (Netherlands) | Michigan lowered its state Lead Action Level to 12 ppb in 2025, yet Detroit's 8 ppb (2025) and Flint's 6 ppb (late 2025) still exceed the Dutch 5 ppb bar and the 0 ppb health goal while ~294,000 lead/galvanized lines remain statewide. [source](https://www.ilent.nl/documenten/drinkwater/drinkwater/rapporten/drinkwaterkwaliteit-2025) |
| PFAS legal protection | ND (GLWA Great Lakes surface water) | Multiple MI groundwater plumes > state MCLs | **2 ppt sum-of-4-PFAS legal limit** (Denmark) | Michigan's 2020 state PFAS MCLs (6 ppt PFNA, 8 ppt PFOA, 16 ppt PFOS) beat EPA by years, yet Denmark already enforces a 2 ppt combined sum-of-4-PFAS legal limit across all utilities. [source](https://www.danva.dk/vandital) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Detroit | Flint | Grand Rapids | Kalamazoo | Lansing (BWL) |
|---|---|---|---|---|---|
| Lead | **fails health** | **fails health** | **fails health** | **fails health** | ok |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | — | — | **fails health** | — |
| PFOS (PFAS) | — | — | — | **FAILS LEGAL** | — |
| PFNA (PFAS) | — | — | — | — | — |
| PFHxS (PFAS) | — | — | — | ok | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | legal (group) | — | — | — | — |
| Haloacetic Acids (HAA5) | legal (group) | — | — | — | — |

## Detroit (Detroit Water and Sewerage Department (DWSD / GLWA), 2025)

PWSID `MI0001800` · ~639,000 people · Detroit River & Lake Huron (Great Lakes Water Authority wholesale). [Water quality report](https://detroitmi.gov/departments/water-and-sewerage-department/water-quality)

Water leaving GLWA's Great Lakes treatment plants is lead-free and non-detect for PFOA/PFOS, but buried lead service lines drove Detroit's 90th-percentile tap lead to 13 ppb in 2024 before dropping to 8 ppb in 2025 (passing Michigan's stricter 12 ppb Action Level).

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 8 ppb, 90th percentile (1 site > 12 ppb AL; was 13 ppb in 2024) | 12 ppb | 0 ppb | **passes legal, fails health** |
| Total Trihalomethanes (TTHM) | 45 ppb, regional system average | 80 ppb | group (down to 0) | passes legal (group limit) |
| Haloacetic Acids (HAA5) | 24.5 ppb, regional system average | 60 ppb | group (down to 0) | passes legal (group limit) |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |

### City notes
- **Lead**: Passes Michigan's 12 ppb 2025 Action Level, but exceeds both the 0 ppb EPA health goal and the Dutch 5 ppb legal limit.
- **Total Trihalomethanes (TTHM)**: Passes EPA's 80 ppb group MCL.
- **Haloacetic Acids (HAA5)**: Passes EPA's 60 ppb group MCL.
- **PFOA (PFAS)**: Not detected in finished GLWA/Detroit Great Lakes surface water.
- **PFOS (PFAS)**: Not detected in finished GLWA/Detroit Great Lakes surface water.

## Flint (City of Flint Water Department (GLWA source), 2025)

PWSID `MI0002310` · ~81,000 people · Lake Huron (Great Lakes Water Authority wholesale). [Water quality report](https://www.michigan.gov/flintwater)

After switching back to GLWA Great Lakes water and replacing over 10,000 lead and galvanized service lines, Flint has met federal and Michigan's stricter 12 ppb Lead Action Level across consecutive monitoring rounds (3 ppb Jan–Jun 2025; 6 ppb Jul–Dec 2025).

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 6 ppb (range 3–6), 90th percentile (Jul–Dec 2025; 3 ppb Jan–Jun 2025) | 12 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| PFNA (PFAS) | not detected | 6 ppt | 6 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2024-10-17** (Lead and Copper Rule Revisions (Rule 351) · Lead Service Line Inventory (LCRR)): EPA SDWIS health-based initial Lead Service Line Inventory (LSLI) compliance violation (code 2E) recorded on 2024-10-17. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/MI0002310/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: Meets Michigan's 12 ppb 2025 Action Level under 1st/5th-liter sampling, though still above the 0 ppb EPA MCLG and Dutch 5 ppb standard.
- **PFOA (PFAS)**: Not detected across 8 EPA UCMR 5 entry-point samples through Aug 2024 (240 total Flint UCMR 5 records).
- **PFOS (PFAS)**: Not detected across 8 EPA UCMR 5 entry-point samples through Aug 2024.
- **PFHxS (PFAS)**: Not detected across 8 EPA UCMR 5 entry-point samples through Aug 2024.
- **PFNA (PFAS)**: Not detected across 8 EPA UCMR 5 entry-point samples through Aug 2024.

## Grand Rapids (City of Grand Rapids Water System, 2025)

PWSID `MI0002790` · ~306,901 people · Surface water (Lake Michigan — Lake Michigan Filtration Plant). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/MI0002790/JSON)

Michigan's second-largest water utility (307k residents across Grand Rapids and Kent/Ottawa suburbs). Lake Michigan water kept EPA UCMR 5 PFAS at non-detect with 0 SDWIS health violations since 2020, but 90th-percentile tap lead sits at 6.98 ppb (2025, under Michigan's stricter 12 ppb Action Level but failing Netherlands' 5 ppb cap).

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 6.98 ppb, 90th percentile (EPA SDWIS LCR, period ending 2025-12-31) | 12 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.00698 mg/L (6.98 ppb) 90th-percentile tap lead in EPA SDWIS (6.03 ppb in 2024, 7.89 ppb in 2023); meets Michigan's 12 ppb Action Level but fails Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Nov 2023.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Nov 2023.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Nov 2023.

## Kalamazoo (City of Kalamazoo Public Services — Water System, 2026)

PWSID `MI0003520` · ~192,992 people · Groundwater (18 glacial-drift municipal wellfields across Kalamazoo County). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Michigan's largest groundwater utility (193k residents across Kalamazoo and surrounding townships). EPA UCMR 5 detected 6.7 ppt PFOS (above EPA's 4 ppt MCL), 4.2 ppt PFHxS, and 4.0 ppt PFOA through Jan 2024 (below Michigan's earlier 16 ppt PFOS MCL, requiring upgrade for 2029 federal limits). Tap lead dropped to 4.0 ppb in June 2026 (down from 5.3 ppb in 2025) with 0 SDWIS health violations since 2020.

**Summary:** 1 legal failure, 2 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 4 ppb, 90th percentile (EPA SDWIS LCR, period ending 2026-06-30) | 12 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 4 ppt, EPA UCMR 5 peak entry-point sample (through Jan 2024) | 4 ppt | 0 ppt | **passes legal, fails health** |
| PFOS (PFAS) | 6.7 ppt, EPA UCMR 5 peak entry-point sample (through Jan 2024) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 4.2 ppt, EPA UCMR 5 peak entry-point sample (through Jan 2024) | 10 ppt | 10 ppt | passes both |

### City notes
- **Lead**: 0.004 mg/L (4.0 ppb) 90th-percentile tap lead in EPA SDWIS (improved from 5.3 ppb in Dec 2025); meets Michigan's 12 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: 4.0 ppt PFOA peak in EPA UCMR 5 — right at EPA's 4 ppt MCL (effective 2029).
- **PFOS (PFAS)**: 6.7 ppt PFOS peak in EPA UCMR 5 — exceeds EPA's 4 ppt MCL (effective 2029); combined PFOA+PFOS+PFHxS reaches 14.9 ppt (7.4x Denmark's 2 ppt legal cap).
- **PFHxS (PFAS)**: 4.2 ppt PFHxS peak in EPA UCMR 5 (7.6 ppt PFBS also detected).

## Lansing (BWL) (Lansing Board of Water & Light (BWL), 2026)

PWSID `MI0003760` · ~166,000 people · Groundwater (Saginaw Formation sandstone aquifer — Dye & Wise Road Conditioning Plants). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/MI0003760/JSON)

Michigan's capital city utility (166k residents) — national proof-point for full lead service line removal, having eliminated 100% of its buried lead lines ahead of EPA's 2037 mandate. EPA SDWIS records 0.0 ppb 90th-percentile tap lead across 2023 and 2026 (down from 1.6 ppb in 2020) with 0 health violations since 2020, and EPA UCMR 5 recorded non-detect regulated PFAS.

**Summary:** 0 legal failures, 0 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb, 90th percentile (EPA SDWIS LCR, period ending 2026-12-31) | 12 ppb | 0 ppb | passes both |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0 mg/L (non-detect 90th percentile) in both 2023 and 2026 EPA SDWIS cycles following full lead service line removal; meets Michigan's 12 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits across EPA UCMR 5 entry-point monitoring through Aug 2024.

## Standards notes and sources

**Lead** (`lead`)
  - Michigan tightened its enforceable Lead Action Level to 12 ppb in January 2025 (stricter than EPA's 15 ppb federal floor and using tougher 5th-liter sampling), yet both EPA and EGLE affirm there is no safe level of lead.
  - Legal (Michigan LCR Action Level, eff. 2025): 12 ppb. Michigan's 2018 Lead and Copper Rule lowered the state action level from 15 ppb to 12 ppb effective January 1, 2025 and requires 1st- and 5th-liter sampling at lead service line homes. [source](https://www.michigan.gov/egle/about/organization/drinking-water-and-environmental-health/community-water-supply/lead-and-copper-rule)
  - Health (EPA health goal (MCLG)): 0 ppb. No known safe blood lead level. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Copper** (`copper`)
  - EPA and Michigan set both the action level and health goal at 1,300 ppb (1.3 ppm) based on short-term gastrointestinal risk.
  - Legal (EPA / MI Action Level, 90th pct): 1,300 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 1,300 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFOA (PFAS)** (`pfoa`)
  - Michigan enforced an 8 ppt state MCL starting August 2020; EPA's 4 ppt federal MCL (effective 2029) tightens that further, while EPA's health goal remains 0 ppt.
  - Legal (EPA MCL eff. 2029 (MI active MCL: 8 ppt)): 4 ppt. Michigan's 8 ppt state MCL has been legally enforced since August 3, 2020; EPA's 4 ppt federal MCL takes effect in 2029. [source](https://www.michigan.gov/pfasresponse/drinking-water/mcl)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFOS (PFAS)** (`pfos`)
  - Michigan enforced a 16 ppt state MCL starting August 2020; EPA's 4 ppt federal MCL (effective 2029) tightens that further, while EPA's health goal remains 0 ppt.
  - Legal (EPA MCL eff. 2029 (MI active MCL: 16 ppt)): 4 ppt. Michigan's 16 ppt state MCL has been legally enforced since August 3, 2020. [source](https://www.michigan.gov/pfasresponse/drinking-water/mcl)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFNA (PFAS)** (`pfna`)
  - Michigan's enforceable 6 ppt state MCL (active since August 2020) is stricter than EPA's 2024 10 ppt federal PFNA standard (which EPA announced plans to reconsider in May 2025).
  - Legal (Michigan state MCL (active since 2020)): 6 ppt. One of seven enforceable Michigan PFAS MCLs (also PFHxS 51 ppt, HFPO-DA 370 ppt, PFBS 420 ppt, PFHxA 400,000 ppt). [source](https://www.michigan.gov/pfasresponse/drinking-water/mcl)
  - Health (Michigan health-based MCL): 6 ppt. [source](https://www.michigan.gov/pfasresponse/drinking-water/mcl)

**PFHxS (PFAS)** (`pfhxs`)
  - Michigan enforces a 51 ppt state MCL (since August 2020); EPA finalized a 10 ppt federal limit in 2024 (reconsideration announced May 2025).
  - Legal (EPA MCL eff. 2029 (MI active MCL: 51 ppt)): 10 ppt. [source](https://www.michigan.gov/pfasresponse/drinking-water/mcl)
  - Health (EPA health goal (MCLG)): 10 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Arsenic** (`arsenic`)
  - EPA's health goal is 0 ppb (cancer risk), but the federal/Michigan legal limit is 10 ppb — a recurring exceedance in parts of Michigan's Thumb and southeastern groundwater aquifers.
  - Legal (EPA / MI MCL): 10 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 0 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Nitrate (as N)** (`nitrate`)
  - Federal and Michigan legal limit and health goal are both 10 ppm to prevent infant methemoglobinemia.
  - Legal (EPA / MI MCL): 10 ppm. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 10 ppm. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Manganese** (`manganese`)
  - There is no enforceable federal or Michigan health limit for manganese; EPA sets only an unenforceable 50 ppb Secondary MCL for taste/staining and a 300 ppb lifetime health advisory.
  - Legal: no enforceable federal or state drinking water limit.
  - Health (EPA lifetime health advisory): 300 ppb. [source](https://www.epa.gov/sdwa/drinking-water-health-advisories-has)

**Combined Radium (226 + 228)** (`radium`)
  - EPA's health goal for radioactive radium is 0 pCi/L, while the legal limit allows up to 5 pCi/L.
  - Legal (EPA / MI MCL): 5 pCi/L. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 0 pCi/L. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Gross Alpha Particle Activity** (`gross_alpha`)
  - EPA's health goal is 0 pCi/L (cancer risk), while the legal limit is 15 pCi/L.
  - Legal (EPA / MI MCL): 15 pCi/L. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 0 pCi/L. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Total Trihalomethanes (TTHM)** (`tthm`)
  - Regulated as a four-compound disinfection byproduct group at 80 ppb even though individual compounds carry an EPA health goal of 0 ppb.
  - Legal (EPA / MI MCL (LRAA)): 80 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health: No single group MCLG; individual THM compounds carry EPA MCLGs down to 0 ppb.

**Haloacetic Acids (HAA5)** (`haa5`)
  - Regulated as a five-compound disinfection byproduct group at 60 ppb even though dichloroacetic acid has an EPA health goal of 0 ppb.
  - Legal (EPA / MI MCL (LRAA)): 60 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health: No single group MCLG; dichloroacetic acid carries an EPA MCLG of 0 ppb.
