# Massachusetts drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Massachusetts Department of Environmental Protection (MassDEP) guidance values) are based on health alone.

**14 hazards tracked: 1 has no legal limit at all, 8 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (MA city must meet) | Health bar | Gap |
|---|---|---|---|
| Lead | 15 ppb (EPA Action Level, 90th pct) | 0 ppb (EPA health goal (MCLG)) | **legal allows 15 ppb**, health goal is 0 |
| Copper | 1,300 ppb (EPA Action Level, 90th pct) | 1,300 ppb (EPA health goal (MCLG)) | same bar |
| PFOA (PFAS) | 4 ppt (EPA MCL, effective 2029 (MassDEP enforces 20 ppt PFAS6 now)) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFOS (PFAS) | 4 ppt (EPA MCL, effective 2029 (MassDEP enforces 20 ppt PFAS6 now)) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFHxS (PFAS) | 10 ppt (EPA MCL, effective 2029) | 10 ppt (EPA health goal (MCLG)) | same bar |
| Arsenic | 10 ppb (EPA MCL) | 0 ppb (EPA health goal (MCLG)) | **legal allows 10 ppb**, health goal is 0 |
| Nitrate (as N) | 10 ppm (EPA MCL) | 10 ppm (EPA health goal (MCLG)) | same bar |
| Manganese | none (unregulated) | 300 ppb (EPA lifetime health advisory) | **no legal limit** |
| Combined Radium (226 + 228) | 5 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 5 pCi/L**, health goal is 0 |
| Gross Alpha Particle Activity | 15 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 15 pCi/L**, health goal is 0 |
| Total Trihalomethanes (TTHM) | 80 ppb (EPA MCL (LRAA)) | No single group MCLG; individual THM compounds carry EPA MCLGs down to 0 ppb. | group limit (individual goals down to 0) |
| Haloacetic Acids (HAA5) | 60 ppb (EPA MCL (LRAA)) | No single group MCLG; dichloroacetic acid carries an EPA MCLG of 0 ppb. | group limit (individual goals down to 0) |
| Sum of 6 PFAS (MA State MCL) | 20 ppt (MassDEP MCL (310 CMR 22.07G)) | 0 ppt (EPA health goal (PFOA/PFOS MCLG)) | **legal allows 20 ppt**, health goal is 0 |
| Perchlorate (MA State MCL) | 2 ppb (MassDEP MCL (310 CMR 22.06)) | 1 ppb (CA OEHHA Public Health Goal (1 ppb)) | **health bar is 2x stricter** |

## Boston Metro vs. global best-in-class

| Dimension | Boston now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| Legacy tap lead in Boston & Cambridge despite clean MWRA source | Boston: 5.8 ppb (Jun 2026) after Dec 2025 22.5 ppb EPA Action Level breach; Cambridge: 8.0 ppb | Cambridge: 8.0 ppb (2023); Boston peaked at 22.5 ppb (Dec 2025) with 51,506 MA lead/GRR lines | **5.0 ppb legal cap; near-zero lead service lines** (Netherlands) | MWRA's protected Quabbin/Wachusett reservoirs arrive pristine, yet legacy lead pipes pushed Boston to 22.5 ppb in Dec 2025 (and 5.8 ppb in Jun 2026) and Cambridge to 8.0 ppb — both failing the Netherlands' 5 ppb cap. [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/MA3035000/JSON) |
| PFAS jump from MassDEP's 20 ppt PFAS6 rule to EPA's 4 ppt limits | Boston (MWRA): non-detect PFAS; statewide: 2.21M MA residents (31.0% tested across 106 utilities) > EPA 4 ppt | Cambridge: 4.8 ppt PFOA; Lowell: 4.6 ppt PFOA; 106 non-MWRA utilities exceed EPA 4 ppt while passing MA 20 ppt | **2.0 ppt legal limit (sum of 4 PFAS)** (Denmark) | Massachusetts pioneered a 20 ppt PFAS6 MCL in 2020, yet 106 mostly local-groundwater and river utilities (31% of tested population) still sit above EPA's 4 ppt PFOA/PFOS limits and Denmark's 2 ppt sum-of-4-PFAS standard. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Boston (BWSC / MWRA) | Cambridge | Lowell | Springfield | Worcester |
|---|---|---|---|---|---|
| Lead | **fails health** | **fails health** | **peak > health** | **fails health** | **fails health** |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | **FAILS LEGAL** | **FAILS LEGAL** | — | — |
| PFOS (PFAS) | — | — | — | — | — |
| PFHxS (PFAS) | — | — | — | — | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |
| Sum of 6 PFAS (MA State MCL) | — | — | — | — | — |
| Perchlorate (MA State MCL) | — | — | — | — | — |

## Boston (BWSC / MWRA) (Boston Water and Sewer Commission (MWRA Wholesale), 2026)

PWSID `MA3035000` · ~675,647 people · Protected upstate surface reservoirs (MWRA Quabbin & Wachusett Reservoirs — ozone/UV/chloramine). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/MA3035000/JSON)

Protected MWRA reservoirs keep Boston completely non-detect for PFAS across 120 UCMR 5 records, yet legacy lead service lines drove a Dec 2025 EPA Lead Action Level breach at 22.5 ppb before rebounding to 5.8 ppb in Jun 2026 (still exceeding the Dutch 5 ppb cap).

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 5.8 ppb (range 5.8–22.5), EPA SDWIS LCR 90th percentile (5.8 ppb in Jun 2026; spiked to 22.5 ppb in Dec 2025 — breaching EPA's 15 ppb action level; 7.96 ppb in Dec 2024) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2020-11-01** (Lead and Copper Rule (Rule 350) · Lead and Copper Rule): EPA SDWIS health-based lead service line replacement / post-CCT compliance violation (code 64) recorded on 2020-11-01. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/MA3035000/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: Rebounded below EPA's 15 ppb limit in Jun 2026 after breaching it in Dec 2025, yet still exceeds the Netherlands' 5.0 ppb legal cap due to remaining lead service lines.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Oct 2024; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Oct 2024; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Oct 2024; all below 3.0 ppt MRL).

## Cambridge (Cambridge Water Department, 2024)

PWSID `MA3049000` · ~118,214 people · Surface water (Hobbs Brook, Stony Brook & Fresh Pond Reservoirs — Walter J. Sullivan GAC Plant). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Operating its own reservoir supply outside MWRA, Cambridge recorded 8.0 ppb 90th-percentile tap lead (Dec 2023 — 1.6x the Dutch 5 ppb cap) and a 4.8 ppt PFOA peak in Dec 2023 EPA UCMR 5 sampling despite upgraded GAC filtration.

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 8 ppb (range 4–8), EPA SDWIS LCR 90th percentile (8.0 ppb in Dec 2023; up from 4.0 ppb in 2020; 7.0 ppb in 2017) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 4.8 ppt (range 0–4.8), EPA UCMR 5 July 2026 archive entry-point peak (Dec 2023; 120 records through Jun 2024, alongside 3.6 ppt PFPeA and 3.1 ppt PFHxA) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA's 15 ppb action level, but reaches 1.6x the Netherlands' 5.0 ppb legal cap.
- **PFOA (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOA MCL (effective 2029) and is 2.4x Denmark's 2 ppt sum-of-4-PFAS cap, while passing MassDEP's 20 ppt PFAS6 MCL.
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Jun 2024; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Jun 2024; all below 3.0 ppt MRL).

## Lowell (Lowell Regional Water Utility, 2025)

PWSID `MA3160000` · ~120,418 people · Surface water (Merrimack River). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Drawing from the Merrimack River downstream of southern New Hampshire industrial corridors, Lowell holds tap lead at 0.0 ppb (Dec 2025) with zero recent SDWA health violations, but EPA UCMR 5 detected 4.6 ppt PFOA — passing MassDEP's 20 ppt PFAS6 rule while exceeding EPA's 4 ppt federal MCL.

**Summary:** 1 legal failure, 0 pass legal but fail the health bar, 1 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb (range 0–1.1), EPA SDWIS LCR 90th percentile (0.0 ppb in Dec 2025 and 2023; 1.1 ppb in 2024) | 15 ppb | 0 ppb | **peak above health bar** |
| PFOA (PFAS) | 4.6 ppt (range 0–4.6), EPA UCMR 5 July 2026 archive entry-point peak (Sep 2023; alongside 4.0 ppt PFHxA and 3.9 ppt PFPeA) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Meets EPA's 0 ppb health goal at the 90th percentile; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOA MCL (effective 2029) and is 2.3x Denmark's 2 ppt sum-of-4-PFAS cap, while staying below MassDEP's 20 ppt PFAS6 MCL.
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Dec 2023; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Dec 2023; all below 3.0 ppt MRL).

## Springfield (Springfield Water and Sewer Commission, 2026)

PWSID `MA1281000` · ~169,170 people · Surface water (Cobble Mountain & Borden Brook Reservoirs — West Parish Filters). [Water quality report](https://data.epa.gov/efservice/VIOLATION/PWSID/MA1281000/IS_HEALTH_BASED_IND/Y/JSON)

While testing non-detect for PFAS in UCMR 5 and holding tap lead at 3.5 ppb (Dec 2024), Springfield is flagged as an EPA Serious Violator after posting three consecutive Haloacetic Acids (HAA5) MCL violations in Oct 2025, Jan 2026, and Apr 2026 while constructing a new West Parish filtration plant.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 3.5 ppb (range 0–3.5), EPA SDWIS LCR 90th percentile (3.5 ppb in Dec 2024; 0.0 ppb in Sep 2024 and 2021) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2026-04-01** (Stage 2 DBPR (Rule 220) · Haloacetic Acids (HAA5) & TTHM): EPA SDWIS Serious Violator with 28 health-based Stage 2 DBPR TTHM/HAA5 violations since 2020, including consecutive HAA5 MCL violations from Oct 2025 through Apr 2026 during West Parish filtration plant construction. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/MA1281000/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: Passes EPA and Dutch tap-lead limits, but EPA ECHO flags Springfield as a Serious Violator due to three consecutive HAA5 MCL violations (code 2456 / 02) from Oct 2025 through Apr 2026.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Nov 2023; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Nov 2023; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Nov 2023; all below 3.0 ppt MRL).

## Worcester (City of Worcester DPW&P — Water Supply Division, 2024)

PWSID `MA2348000` · ~206,518 people · Protected surface reservoirs (10-reservoir upland system — Holden Filtration Plant). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/MA2348000/JSON)

New England's second-largest city holds 90th-percentile tap lead low at 2.0 ppb (Dec 2024) with zero recent EPA health violations and non-detect regulated PFAS across 116 UCMR 5 records (only 3.2 ppt PFPeA).

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2 ppb (range 2–3), EPA SDWIS LCR 90th percentile (2.0 ppb in Dec 2024; down from 3.0 ppb in 2021; 2.0 ppb in 2018) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA and Dutch tap-lead limits; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (116 records through Apr 2024; all below 4.0 ppt MRL; only 3.2 ppt unregulated PFPeA detected).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (116 records through Apr 2024; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (116 records through Apr 2024; all below 3.0 ppt MRL).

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
  - MassDEP enacted a binding 20 ppt PFAS6 (sum of 6 PFAS) MCL in October 2020, while EPA finalized a stricter 4 ppt individual PFOA MCL (effective 2029) against a 0 ppt health goal.
  - Legal (EPA MCL, effective 2029 (MassDEP enforces 20 ppt PFAS6 now)): 4 ppt. MassDEP enforces a binding 20 ppt sum-of-6 PFAS MCL (PFOA+PFOS+PFHxS+PFNA+PFHpA+PFDA) ahead of EPA's 4.0 ppt individual PFOA/PFOS limits. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFOS (PFAS)** (`pfos`)
  - MassDEP enforces a binding 20 ppt PFAS6 combined MCL, while EPA finalized a stricter 4 ppt individual PFOS MCL (effective 2029) against a 0 ppt health goal.
  - Legal (EPA MCL, effective 2029 (MassDEP enforces 20 ppt PFAS6 now)): 4 ppt. MassDEP enforces a binding 20 ppt sum-of-6 PFAS MCL ahead of EPA's 4.0 ppt individual PFOS MCL. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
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

**Sum of 6 PFAS (MA State MCL)** (`pfas6_ma`)
  - Massachusetts enacted a binding 20 ppt combined PFAS6 MCL (PFOA, PFOS, PFNA, PFHxS, PFHpA, PFDA) in Oct 2020 ahead of EPA, now superseded downward by EPA's 2029 4 ppt individual PFOA/PFOS rules.
  - Legal (MassDEP MCL (310 CMR 22.07G)): 20 ppt. [source](https://www.mass.gov/info-details/per-and-polyfluoroalkyl-substances-pfas)
  - Health (EPA health goal (PFOA/PFOS MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Perchlorate (MA State MCL)** (`perchlorate_ma`)
  - Massachusetts enforces the strictest binding perchlorate MCL in the U.S. (2.0 ppb, active since 2006; EPA still has no federal perchlorate MCL) to protect infant thyroid development.
  - Legal (MassDEP MCL (310 CMR 22.06)): 2 ppb. [source](https://www.mass.gov/guides/perchlorate-in-drinking-water)
  - Health (CA OEHHA Public Health Goal (1 ppb)): 1 ppb. [source](https://oehha.ca.gov/water/public-health-goal/public-health-goal-perchlorate-drinking-water)
