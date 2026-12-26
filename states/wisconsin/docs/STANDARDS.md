# Wisconsin drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Wisconsin Department of Natural Resources (WI DNR) guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (WI city must meet) | Health bar | Gap |
|---|---|---|---|
| Lead | 15 ppb (EPA Action Level, 90th pct) | 0 ppb (EPA health goal (MCLG)) | **legal allows 15 ppb**, health goal is 0 |
| Copper | 1,300 ppb (EPA Action Level, 90th pct) | 1,300 ppb (EPA health goal (MCLG)) | same bar |
| PFOA (PFAS) | 4 ppt (EPA MCL (2029); WI DNR 70 ppt PFOA+PFOS active now) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFOS (PFAS) | 4 ppt (EPA MCL (2029); WI DNR 70 ppt PFOA+PFOS active now) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFHxS (PFAS) | 10 ppt (EPA MCL, effective 2029) | 10 ppt (EPA health goal (MCLG)) | same bar |
| Arsenic | 10 ppb (EPA MCL) | 0 ppb (EPA health goal (MCLG)) | **legal allows 10 ppb**, health goal is 0 |
| Nitrate (as N) | 10 ppm (EPA MCL) | 10 ppm (EPA health goal (MCLG)) | same bar |
| Manganese | none (unregulated) | 300 ppb (EPA lifetime health advisory) | **no legal limit** |
| Combined Radium (226 + 228) | 5 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 5 pCi/L**, health goal is 0 |
| Gross Alpha Particle Activity | 15 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 15 pCi/L**, health goal is 0 |
| Total Trihalomethanes (TTHM) | 80 ppb (EPA MCL (LRAA)) | No single group MCLG; individual THM compounds carry EPA MCLGs down to 0 ppb. | group limit (individual goals down to 0) |
| Haloacetic Acids (HAA5) | 60 ppb (EPA MCL (LRAA)) | No single group MCLG; dichloroacetic acid carries an EPA MCLG of 0 ppb. | group limit (individual goals down to 0) |

## Milwaukee & Madison vs. global best-in-class

| Dimension | Milwaukee now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| Lead at the tap & lead service lines | Milwaukee: 5.3 ppb 90th pct (2023), ~65,000 lead lines remaining | Milwaukee: 5.3 ppb (193,389 projected WI lead/GRR lines = 32.4/1k residents) | **5.0 ppb legal cap; near-zero lead service lines** (Netherlands) | Milwaukee passes EPA's 15 ppb action level while exceeding the Netherlands' 5 ppb cap and carrying ~65,000 lead pipes; Madison proves full removal works (1.8 ppb after early replacement). [source](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/WI2410100/JSON) |
| PFAS in groundwater systems | Milwaukee (Lake Michigan): non-detect (<4 ppt); Madison (GW): 7.3 ppt PFHxS | Eau Claire: 11.0 ppt PFHxS; La Crosse: 5.5 ppt PFOS / 5.1 ppt PFOA | **2.0 ppt legal limit (sum of 4 PFAS)** (Denmark) | Wisconsin's 2022 ch. NR 809 rule set a 70 ppt combined PFOA/PFOS ceiling before federal 4 ppt / 10 ppt limits, leaving groundwater hubs like Eau Claire, La Crosse, and Madison far above Denmark's 2 ppt sum-of-4-PFAS standard. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Eau Claire | Green Bay | La Crosse | Madison | Milwaukee |
|---|---|---|---|---|---|
| Lead | **fails health** | **fails health** | **fails health** | **fails health** | **fails health** |
| Copper | — | — | — | — | — |
| PFOA (PFAS) | — | — | **FAILS LEGAL** | — | — |
| PFOS (PFAS) | — | — | **FAILS LEGAL** | — | — |
| PFHxS (PFAS) | **FAILS LEGAL** | — | — | ok | — |
| Arsenic | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — |
| Manganese | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — |

## Eau Claire (Eau Claire Waterworks, 2023)

PWSID `WI6180230` · ~70,587 people · Municipal groundwater wells (Chippewa River alluvial aquifer). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Tap lead sits at 2.0 ppb (2023), but EPA UCMR 5 recorded 11.0 ppt PFHxS in Eau Claire's municipal groundwater — exceeding EPA's 10 ppt PFHxS federal MCL ahead of 2029 enforcement.

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2 ppb (range 2–4), EPA SDWIS LCR 90th percentile (period ending Jun 2023; down from 4.0 ppb in Dec 2022) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | 11 ppt (range 0–11), EPA UCMR 5 July 2026 archive entry-point peak (Jan 2023; alongside 3.0 ppt PFBS) | 10 ppt | 10 ppt | **fails legal limit** |

### City notes
- **Lead**: Passes EPA's 15 ppb action level and Dutch 5 ppb cap; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (60 records through Jul 2023; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (60 records through Jul 2023; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Exceeds EPA's 10.0 ppt federal PFHxS MCL (effective 2029) and is 5.5x Denmark's 2 ppt sum-of-4-PFAS cap.

## Green Bay (Green Bay Water Utility, 2024)

PWSID `WI4050356` · ~107,369 people · Surface water (Lake Michigan intake). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/WI4050356/JSON)

Lake Michigan supply tests non-detect for PFAS in EPA UCMR 5 and holds tap lead at 2.5 ppb (2023), passing both federal and Dutch tap-lead limits while clearing remaining galvanized lines.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2.5 ppb (range 2.5–3.3), EPA SDWIS LCR 90th percentile (period ending Sep 2023; down from 3.3 ppb in 2021) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes both EPA's 15 ppb action level and the Dutch 5 ppb cap; zero health-based SDWA violations since 2020.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Oct 2024; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Oct 2024; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (120 records through Oct 2024; all below 3.0 ppt MRL).

## La Crosse (La Crosse Waterworks, 2026)

PWSID `WI6320309` · ~53,000 people · Municipal groundwater wells (Mississippi River valley sand-and-gravel aquifer). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

EPA UCMR 5 detected both PFOA (5.1 ppt) and PFOS (5.5 ppt) above EPA's 4 ppt federal MCLs in La Crosse's municipal groundwater; tap lead spiked to 10.9 ppb in Sep 2025 before dropping back to 1.34 ppb in Jun 2026.

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.34 ppb (range 1.34–10.9), EPA SDWIS LCR 90th percentile (period ending Jun 2026; spiked to 10.9 ppb in Sep 2025) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 5.1 ppt (range 0–5.1), EPA UCMR 5 July 2026 archive entry-point peak (Nov 2023; 4.4–4.8 ppt in May 2023) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 5.5 ppt (range 0–5.5), EPA UCMR 5 July 2026 archive entry-point peak (Nov 2023; 4.3 ppt in May 2023) | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Rebounded to 1.34 ppb in Jun 2026 after a 10.9 ppb spike in Sep 2025 (above EPA's upcoming 2027 10 ppb action level).
- **PFOA (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOA MCL (effective 2029) and Denmark's 2 ppt sum-of-4-PFAS cap.
- **PFOS (PFAS)**: Exceeds EPA's 4.0 ppt federal PFOS MCL (effective 2029).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (all below 3.0 ppt MRL).

## Madison (Madison Water Utility, 2024)

PWSID `WI1130224` · ~272,000 people · Deep municipal groundwater wells (Cambrian-Ordovician sandstone aquifer). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/WI1130224/JSON)

Early full lead-line removal keeps Madison's tap lead down at 1.8 ppb, but EPA UCMR 5 detected 7.3 ppt PFHxS (and 46.5 ppt PFBA) in municipal groundwater — below EPA's 10 ppt limit yet well above Denmark's 2 ppt sum-of-4-PFAS bar.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.8 ppb (range 1.8–3.24), EPA SDWIS LCR 90th percentile (period ending Sep 2023; down from 3.24 ppb in 2020) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | 7.3 ppt (range 0–7.3), EPA UCMR 5 July 2026 archive entry-point peak (Apr 2024; alongside 46.5 ppt PFBA) | 10 ppt | 10 ppt | passes both |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2024-10-17** (Lead and Copper Rule Revisions (Rule 351) · Lead Service Line Inventory (LCRR)): EPA SDWIS health-based initial Lead Service Line Inventory (LSLI) compliance violation (code 2E) recorded on 2024-10-17. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/WI1130224/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: Madison became an early national pioneer by replacing nearly all utility- and private-side lead service lines in the 2000s.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (1,200 records through Apr 2024; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (1,200 records through Apr 2024; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Below EPA's 10.0 ppt PFHxS MCL, but 3.6x Denmark's 2 ppt sum-of-4-PFAS legal limit.

## Milwaukee (Milwaukee Water Works, 2023)

PWSID `WI2410100` · ~626,000 people · Surface water (Lake Michigan — Linnwood and Howard Avenue treatment plants). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/WI2410100/JSON)

Lake Michigan water tests non-detect for PFAS in EPA UCMR 5, but Milwaukee's 5.3 ppb 90th-percentile lead (2023) fails the Netherlands' 5 ppb cap while ~65,000 lead service lines remain in the ground.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 5.3 ppb (range 5.3–7.2), EPA SDWIS LCR 90th percentile (period ending Sep 2023; 6.2 ppb in 2020, 7.2 ppb in 2017) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: Passes EPA's 15 ppb action level via orthophosphate corrosion control, but exceeds the Dutch 5 ppb cap while ~65,000 lead service lines remain slated for removal by 2037.
- **PFOA (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through Nov 2023; all below 4.0 ppt MRL).
- **PFOS (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through Nov 2023; all below 4.0 ppt MRL).
- **PFHxS (PFAS)**: Not detected in EPA UCMR 5 sampling (240 records through Nov 2023; all below 3.0 ppt MRL).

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
  - Wisconsin DNR enacted a binding 70 ppt combined PFOA+PFOS state MCL in 2022, now superseded downward by EPA's 4 ppt federal PFOA limit (effective 2029) against a 0 ppt health goal.
  - Legal (EPA MCL (2029); WI DNR 70 ppt PFOA+PFOS active now): 4 ppt. [source](https://dnr.wisconsin.gov/topic/PFAS/Standards.html)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFOS (PFAS)** (`pfos`)
  - Wisconsin DNR's 70 ppt combined PFOA+PFOS state MCL is active today, dropping to EPA's stricter 4 ppt individual PFOS limit in 2029 against a 0 ppt health goal.
  - Legal (EPA MCL (2029); WI DNR 70 ppt PFOA+PFOS active now): 4 ppt. [source](https://dnr.wisconsin.gov/topic/PFAS/Standards.html)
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
