# Minnesota drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Minnesota Department of Health guidance values) are based on health alone.

**14 hazards tracked: 3 have no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (MN city must meet) | Health bar | Gap |
|---|---|---|---|
| Lead | 15 ppb (EPA Action Level, 90th pct) | 0 ppb (EPA health goal (MCLG)) | **legal allows 15 ppb**, health goal is 0 |
| PFOA (PFAS) | 4 ppt (EPA MCL, effective 2029) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFOS (PFAS) | 4 ppt (EPA MCL, effective 2029) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFHxS (PFAS) | 10 ppt (EPA MCL, effective 2029) | 10 ppt (EPA health goal (MCLG)) | same bar |
| Manganese | none (unregulated) | 100 ppb (MDH infant guidance) | **no legal limit** |
| Arsenic | 10 ppb (EPA MCL) | 0 ppb (EPA health goal (MCLG)) | **legal allows 10 ppb**, health goal is 0 |
| Radium-226 & 228 (combined) | 5 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 5 pCi/L**, health goal is 0 |
| Gross Alpha (radioactive) | 15 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 15 pCi/L**, health goal is 0 |
| Nitrate (as nitrogen) | 10 ppm (EPA MCL) | 10 ppm (EPA health goal (MCLG)) | same bar |
| Total Trihalomethanes (TTHM) | 80 ppb (EPA MCL, annual avg) | No single group MCLG; bromodichloromethane and bromoform have EPA health goals of 0 ppb (chloroform is 70 ppb). | group limit (individual goals down to 0) |
| Haloacetic Acids (HAA5) | 60 ppb (EPA MCL, annual avg) | No single group MCLG; dichloroacetic acid has an EPA health goal of 0 ppb (trichloroacetic acid is 20 ppb). | group limit (individual goals down to 0) |
| Copper | 1.3 ppm (EPA Action Level, 90th pct) | 1.3 ppm (EPA health goal (MCLG)) | same bar |
| Anatoxin-a (algal toxin) | none (unregulated) | 0.1 ppb (MDH health guidance) | **no legal limit** |
| Sodium | none (unregulated) | 20 ppm (EPA low-sodium guidance) | **no legal limit** |

## St. Paul Metro vs. global best-in-class

| Dimension | St. Paul now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| Lead in tap water & service lines | 8 ppb 90th pct (peak 63.6 ppb); 17,772 lead lines | St. Paul (8 ppb, 17,772 lines) & South St. Paul (7.99 ppb) | **5 ppb statutory limit; ~0 utility lead service lines** (Netherlands) | St. Paul passes EPA's 15 ppb action level today, yet exceeds the Dutch 5 µg/L statutory limit; Dutch utilities replaced public lead mains in 1995–2006. [source](https://www.ilent.nl/documenten/drinkwater/drinkwater/rapporten/drinkwaterkwaliteit-2025) |
| PFAS ('forever chemicals') | 3.38+ ppt sum (1.6 PFOA + 0.91 PFOS + 0.87 PFHxS) | Woodbury (25.7+ ppt sum) & Hastings (24.6+ ppt sum) | **2 ppt legal max for sum of 4 PFAS (since 2021)** (Denmark) | St. Paul passes EPA's pending 2029 rule (4 ppt each for PFOA/PFOS), yet already exceeds Denmark's legally binding 2 ng/L sum-of-4-PFAS standard (and is 6.7× over MDH's 0.24 ppt PFOA health value). [source](https://www.retsinformation.dk/eli/lta/2025/1272) |
| Chlorination & disinfection byproducts (TTHM / HAA5) | 42 ppb TTHM, 29.4 ppb HAA5 (chloraminated) | Coon Rapids (55.1 ppb TTHM) & Hastings (53 ppb TTHM) | **0 mg/L routine chlorine residual; 25 ppb 90th pct TTHM cap** (Netherlands) | EPA allows 80 ppb TTHM / 60 ppb HAA5; Dutch utilities distribute biologically stable water through tight pipes with no routine chlorine residual, keeping byproducts near zero. [source](https://www.kwrwater.nl/en/) |
| Manganese (infant neurodevelopmental hazard) | Not detected (river supply) | Lino Lakes (293 ppb avg, 479 ppb peak — legally compliant) | **50 ppb statutory EU/Danish parametric limit** (Denmark / EU) | Minnesota has no enforceable manganese limit at all (only 100/300 ppb guidance), leaving 1 in 10 residents on public water above infant guidance; Denmark and the EU set a 50 µg/L statutory bar. [source](https://www.retsinformation.dk/eli/lta/2025/1272) |
| Regional treatment scale & per-resident cost | $556/person (McCarrons plant, 450k people) | $1,747–$4,840/person (Lino Lakes, Hastings, Woodbury) | **10 public regional utilities for 18.05M people (~1.8M avg)** (Netherlands) | St. Paul achieves regional economies of scale, while neighboring metro suburbs build isolated single-hazard plants at 3×–8.7× the cost per resident; the Netherlands consolidated >200 utilities into 10 public regional companies. [source](https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Coon Rapids | Hastings | Inver Grove Heights | Lino Lakes | South St. Paul | St. Paul | Woodbury |
|---|---|---|---|---|---|---|---|
| Lead | **peak > health** | **fails health** | **fails health** | **fails health** | **fails health** | **fails health** | **fails health** |
| PFOA (PFAS) | **fails health** | **FAILS LEGAL** | **fails health** | — | **FAILS LEGAL** | **fails health** | **FAILS LEGAL** |
| PFOS (PFAS) | **fails health** | **fails health** | — | — | **fails health** | **fails health** | **fails health** |
| PFHxS (PFAS) | ok | ok | ok | — | ok | ok | **peak > health** |
| Manganese | — | — | — | **unreg > health** | — | — | — |
| Arsenic | **fails health** | — | — | — | — | — | — |
| Radium-226 & 228 (combined) | **fails health** | — | **fails health** | **fails health** | **fails health** | — | — |
| Gross Alpha (radioactive) | **fails health** | — | **fails health** | **fails health** | **FAILS LEGAL** | — | **fails health** |
| Nitrate (as nitrogen) | ok | ok | — | — | ok | ok | ok |
| Total Trihalomethanes (TTHM) | legal (group) | legal (group) | legal (group) | legal (group) | — | legal (group) | legal (group) |
| Haloacetic Acids (HAA5) | legal (group) | legal (group) | legal (group) | — | — | legal (group) | legal (group) |
| Copper | **peak > health** | ok | ok | ok | ok | ok | ok |
| Anatoxin-a (algal toxin) | — | — | — | — | — | **peak > health** | — |
| Sodium | **unreg > health** | ok | ok | ok | ok | **unreg > health** | **unreg > health** |

## Coon Rapids (City of Coon Rapids Utilities, 2025)

PWSID `MN1020017` · ~63,599 people · Groundwater (22 wells in Tunnel City-Mt. Simon, Wonewoc, Eau Claire, and Quaternary aquifers, 105–700 ft deep). [Water quality report](https://www.coonrapidsmn.gov/Archive/ViewFile/Item/1516)

North Metro groundwater system completing the Minnesota hazard profile with natural arsenic (5.36 ppb — legal under EPA's 10 ppb MCL, which the report itself notes balances cancer risk against treatment cost), bedrock radioactivity (gross alpha 12 pCi/L, radium 3.4 pCi/L), copper peaks over 1.3 ppm, low-level PFOA/PFOS, and sodium over 20 ppm — all with zero formal violations.

**Summary:** 0 legal failures, 5 pass legal but fail the health bar, 3 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb (range 0–12), 90th pct (<2 ppb) of 30 homes, Aug 2023 | 15 ppb | 0 ppb | **peak above health bar** |
| PFOA (PFAS) | 0.6 ppt (range 0–1.1), highest average | 4 ppt | 0 ppt | **passes legal, fails health** |
| PFOS (PFAS) | 0.64 ppt (range 0–0.71), highest average | 4 ppt | 0 ppt | **passes legal, fails health** |
| PFHxS (PFAS) | 0.8 ppt (range 0–1), highest average | 10 ppt | 10 ppt | passes both |
| Manganese | not detected | unregulated | 100 ppb | not detected |
| Arsenic | 5.36 ppb, highest result | 10 ppb | 0 ppb | **passes legal, fails health** |
| Radium-226 & 228 (combined) | 3.4 pCi/L (range 1–3.4), highest result | 5 pCi/L | 0 pCi/L | **passes legal, fails health** |
| Gross Alpha (radioactive) | 12 pCi/L (range 0–12), highest result | 15 pCi/L | 0 pCi/L | **passes legal, fails health** |
| Nitrate (as nitrogen) | 0.4 ppm (range 0–0.4), highest result | 10 ppm | 10 ppm | passes both |
| Total Trihalomethanes (TTHM) | 55.1 ppb (range 47.3–55.1), highest result | 80 ppb | group (down to 0) | passes legal (group limit) |
| Haloacetic Acids (HAA5) | 24.9 ppb (range 13.7–24.9), highest result | 60 ppb | group (down to 0) | passes legal (group limit) |
| Copper | 1.02 ppm (range 0.03–1.53), 90th pct of 30 homes, Aug 2023 | 1.3 ppm | 1.3 ppm | **peak above health bar** |
| Anatoxin-a (algal toxin) | not detected | unregulated | 0.1 ppb | not detected |
| Sodium | 21.1 ppm (range 6.72–21.1), 2023 sample | unregulated | 20 ppm | **unregulated; above health bar** |

### City notes
- **Lead**: 90th percentile was below the 2 ppb reporting limit, while individual homes tested up to 12 ppb (0 of 30 over 15 ppb). As of October 29, 2025, inventory had 0 confirmed lead lines, 90 galvanized requiring replacement, and 4,307 unknown.
- **PFOA (PFAS)**: Passes EPA's 4 ppt 2029 limit, but fails EPA's 0 ppt health goal and exceeds MDH's 0.24 ppt Health-Based Value.
- **PFOS (PFAS)**: Passes EPA's 4 ppt 2029 limit, but fails EPA's 0 ppt health goal.
- **Manganese**: Not reported as detected in Coon Rapids's 2025 CCR tables.
- **Arsenic**: Passes EPA's 10 ppb legal limit, but fails EPA's 0 ppb cancer health goal. Page 6 prints EPA's mandatory disclosure that the 10 ppb limit balances cancer risk against the cost of removing arsenic.
- **Radium-226 & 228 (combined)**: Passes EPA's 5 pCi/L legal limit, fails EPA's 0 pCi/L health goal.
- **Gross Alpha (radioactive)**: Passes EPA's 15 pCi/L legal limit, fails EPA's 0 pCi/L health goal.
- **Copper**: 90th percentile (1.02 ppm) passed the 1.3 ppm action level, while 2 of 30 sampled homes exceeded 1.3 ppm (peak 1.53 ppm).
- **Anatoxin-a (algal toxin)**: Not detected (groundwater supply).
- **Sodium**: Above EPA's 20 ppm guidance for people on severe low-sodium diets; home water softening raises it further.

## Hastings (City of Hastings Public Works, 2025)

PWSID `MN1190012` · ~23,222 people · Groundwater (6 wells in the Jordan aquifer, 280–400 ft deep). [Water quality report](https://www.hastingsmn.gov/media/l4ug45q3/city-of-hastings-2025-drinking-water-report-ccr.pdf)

Dakota County groundwater system hit by both agricultural nitrate and 3M-area PFAS. Hastings passed every currently enforced federal limit in 2025, yet nitrate reached 8.8 ppm (close enough to 10 ppm that the report warns families with infants to consider alternate water) and PFOA hit 18 ppt (4.5 times EPA's 2029 limit and 75 times MDH's 0.24 ppt health value). Hastings is building the first of three water treatment plants required to remove PFAS system-wide.

**Summary:** 1 legal failure, 2 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2.61 ppb (range 0–11.4), 90th pct of 30 homes, Oct 2024 | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 18 ppt (range 3.9–18), highest average | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 3.9 ppt (range 0–4.5), highest average | 4 ppt | 0 ppt | **passes legal, fails health** |
| PFHxS (PFAS) | 2.71 ppt (range 0.97–3.3), highest average | 10 ppt | 10 ppt | passes both |
| Manganese | not detected | unregulated | 100 ppb | not detected |
| Arsenic | not detected | 10 ppb | 0 ppb | not detected |
| Radium-226 & 228 (combined) | not detected | 5 pCi/L | 0 pCi/L | not detected |
| Gross Alpha (radioactive) | not detected | 15 pCi/L | 0 pCi/L | not detected |
| Nitrate (as nitrogen) | 8.8 ppm (range 4.3–8.8), highest result (quarterly testing) | 10 ppm | 10 ppm | passes both |
| Total Trihalomethanes (TTHM) | 53 ppb (range 9.5–53), highest result | 80 ppb | group (down to 0) | passes legal (group limit) |
| Haloacetic Acids (HAA5) | 3.2 ppb (range 1–3.2), highest result | 60 ppb | group (down to 0) | passes legal (group limit) |
| Copper | 0.19 ppm (range 0.04–0.31), 90th pct of 30 homes, Oct 2024 | 1.3 ppm | 1.3 ppm | passes both |
| Anatoxin-a (algal toxin) | not detected | unregulated | 0.1 ppb | not detected |
| Sodium | 17.6 ppm (range 6.73–17.6), highest result | unregulated | 20 ppm | passes both |

### City notes
- **Lead**: 0 of 30 homes exceeded 15 ppb. As of October 29, 2025, inventory had 2 lead lines, 145 galvanized requiring replacement, and 970 unknown.
- **PFOA (PFAS)**: 4.5 times EPA's 4 ppt MCL (effective 2029; marked 'TBD in Future') and 75 times MDH's 0.24 ppt Health-Based Value. Three treatment plants are required for full-system removal.
- **PFOS (PFAS)**: Average (3.9 ppt) sits just below EPA's 4 ppt 2029 limit while peak samples reached 4.5 ppt; fails EPA's 0 ppt health goal.
- **PFHxS (PFAS)**: Hastings also detected 10 other unregulated PFAS compounds in 2025, including PFBA up to 380 ppt.
- **Manganese**: Not reported as detected in Hastings's 2025 CCR tables.
- **Arsenic**: Not reported as detected in Hastings's 2025 CCR tables.
- **Radium-226 & 228 (combined)**: Not reported as detected in Hastings's 2025 CCR tables.
- **Gross Alpha (radioactive)**: Not reported as detected in Hastings's 2025 CCR tables.
- **Nitrate (as nitrogen)**: Legally passes the 10 ppm MCL, but sits close enough that Hastings's report advises families preparing infant formula to consider alternate water or consult a doctor.
- **Copper**: 0 of 30 homes exceeded 1.3 ppm.
- **Anatoxin-a (algal toxin)**: Not detected (groundwater supply).
- **Sodium**: Below EPA's 20 ppm low-sodium diet guidance before home water softening.

## Inver Grove Heights (City of Inver Grove Heights Utilities Division, 2025)

PWSID `MN1190014` · ~34,189 people · Groundwater (6 wells, 360–542 ft deep, Jordan aquifer). [Water quality report](https://www.ighmn.gov/DocumentCenter/View/20057/IGH-2025-Water-Quality-Report)

Dakota County Jordan-aquifer groundwater system directly south of South St. Paul. Had EPA/MDH MCL violations for combined radium (issued Jan 2023 at 6.0 pCi/L) and gross alpha (issued Mar 2025 at 16.6 pCi/L; 2025 peak hit 19.3 pCi/L). After completing a $4.79M water treatment plant filter-media rehabilitation in May 2026, MDH issued a Return-to-Compliance letter on Sept 28, 2026 (rolling averages down to 3.2 pCi/L radium and 9.2 pCi/L gross alpha). Water is very hard (20–22 grains), so most homes run salt water softeners.

**Summary:** 0 legal failures, 4 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2.61 ppb (range 0–3.4), 90th pct of 30 homes | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 1.1 ppt (range 1–1.2), highest average | 4 ppt | 0 ppt | **passes legal, fails health** |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | 0.03 ppt (range 0–0.6), highest average | 10 ppt | 10 ppt | passes both |
| Manganese | not detected | unregulated | 100 ppb | not detected |
| Arsenic | not detected | 10 ppb | 0 ppb | not detected |
| Radium-226 & 228 (combined) | 2.9 pCi/L (range 2.4–3.3), highest average | 5 pCi/L | 0 pCi/L | **passes legal, fails health** |
| Gross Alpha (radioactive) | 13.1 pCi/L (range 7.8–19.3), highest average | 15 pCi/L | 0 pCi/L | **passes legal, fails health** |
| Nitrate (as nitrogen) | not detected | 10 ppm | 10 ppm | not detected |
| Total Trihalomethanes (TTHM) | 40.7 ppb (range 18.3–40.7), highest average | 80 ppb | group (down to 0) | passes legal (group limit) |
| Haloacetic Acids (HAA5) | 7 ppb (range 3.7–7), highest average | 60 ppb | group (down to 0) | passes legal (group limit) |
| Copper | 0.13 ppm (range 0.06–0.24), 90th pct of 30 homes | 1.3 ppm | 1.3 ppm | passes both |
| Anatoxin-a (algal toxin) | not detected | unregulated | 0.1 ppb | not detected |
| Sodium | 7.95 ppm, 2024 sample | unregulated | 20 ppm | passes both |

### City notes
- **Lead**: 0 of 30 homes exceeded 15 ppb. Service line inventory as of Nov 17, 2025 listed 0 confirmed lead lines and 0 galvanized requiring replacement, but 1,757 lines of unknown material (out of 8,576 total).
- **PFOA (PFAS)**: Below EPA's 4 ppt 2029 limit, but above EPA's 0 ppt health goal and MDH's 0.24 ppt Health-Based Value. Note: the printed 2025 CCR p. 6 misprints 'ppm' instead of 'ppt' across the entire PFOA row (including EPA's 4.0 ppt limit); MDH's PFAS dashboard confirms EPA-regulated PFAS were below lab reporting limits (PQL).
- **PFOS (PFAS)**: Not reported as detected in Inver Grove Heights's 2025 CCR; MDH's PFAS dashboard confirms below reporting limits.
- **PFHxS (PFAS)**: Inver Grove Heights also detected PFBA at 64 ppt (range 56–72 ppt), PFHxA at 0.38 ppt, and PFPeA at 2.3 ppt in 2025, plus lithium at 4.8 ppb (range 0–9.6 ppb, 2023).
- **Manganese**: Not reported as detected in Inver Grove Heights's 2025 CCR tables (treated at the city's filtration plant).
- **Arsenic**: Not reported as detected in Inver Grove Heights's 2025 CCR tables.
- **Radium-226 & 228 (combined)**: Marked 'Violation: YES' in the 2025 CCR under the open Jan 2023 compliance agreement (prior avg 6.0 pCi/L). Following May 2026 Greensand Plus/anthracite filter media replacement, MDH cleared the violation on Sept 28, 2026 (3.2 pCi/L rolling avg), though levels remain above EPA's 0 pCi/L health goal.
- **Gross Alpha (radioactive)**: Marked 'Violation: YES' in the 2025 CCR (violation issued Mar 26, 2025 from a Dec 2024 16.6 pCi/L average; 2025 single sample peaked at 19.3 pCi/L). Dropped to a 9.2 pCi/L rolling average by July 2026 after filter replacement and cleared by MDH on Sept 28, 2026, but remains above EPA's 0 pCi/L health goal.
- **Nitrate (as nitrogen)**: Not reported as detected in Inver Grove Heights's 2025 CCR tables.
- **Copper**: 0 of 30 homes exceeded 1.3 ppm.
- **Anatoxin-a (algal toxin)**: Not detected (groundwater supply).
- **Sodium**: Below EPA's 20 ppm low-sodium diet guidance leaving the plant, but the CCR notes 20–22 grain hardness means most homes run salt water softeners that raise tap sodium. Note: the printed 2025 CCR p. 7 misprints 'ppb' instead of 'ppm' for both Sodium (20 ppm guidance) and Sulfate (500 ppm guidance).

## Lino Lakes (City of Lino Lakes Public Works, 2025)

PWSID `MN1020023` · ~18,608 people · Groundwater (6 wells in Prairie du Chien-Jordan and Jordan-St. Lawrence aquifers, 258–338 ft deep). [Water quality report](https://www.linolakes.gov/327/Lino-Lakes-Water-Quality-Report-PDF)

Northeast Metro groundwater system illustrating Minnesota's unregulated-manganese gap. Lino Lakes reports full compliance with every state and federal standard (and has 0 lead and 0 unknown service lines), yet its 2025 report confirms manganese exceeds both MDH's 100 ppb infant guidance and 300 ppb general guidance — prompting construction of the city's first water treatment plant (scheduled for fall 2026).

**Summary:** 0 legal failures, 3 pass legal but fail the health bar, 1 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2.28 ppb (range 0–6.1), 90th pct of 30 homes, Sep 2023 | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| Manganese | 293 ppb (range 52–479), highest monthly supply avg (city log) | unregulated | 100 ppb | **unregulated; above health bar** |
| Arsenic | not detected | 10 ppb | 0 ppb | not detected |
| Radium-226 & 228 (combined) | 1.6 pCi/L, 2023 sample | 5 pCi/L | 0 pCi/L | **passes legal, fails health** |
| Gross Alpha (radioactive) | 5.7 pCi/L, 2023 sample | 15 pCi/L | 0 pCi/L | **passes legal, fails health** |
| Nitrate (as nitrogen) | not detected | 10 ppm | 10 ppm | not detected |
| Total Trihalomethanes (TTHM) | 2.2 ppb (range 1–2.2), highest result | 80 ppb | group (down to 0) | passes legal (group limit) |
| Haloacetic Acids (HAA5) | not detected | 60 ppb | group (down to 0) | not detected |
| Copper | 0.44 ppm (range 0.01–0.51), 90th pct of 30 homes, Sep 2023 | 1.3 ppm | 1.3 ppm | passes both |
| Anatoxin-a (algal toxin) | not detected | unregulated | 0.1 ppb | not detected |
| Sodium | 6.35 ppm, highest result | unregulated | 20 ppm | passes both |

### City notes
- **Lead**: 0 of 30 homes exceeded 15 ppb. As of November 17, 2025, Lino Lakes had 0 lead, 0 galvanized requiring replacement, and 0 unknown service lines out of 6,035.
- **PFOA (PFAS)**: Not reported as detected in Lino Lakes's 2025 CCR tables.
- **PFOS (PFAS)**: Not reported as detected in Lino Lakes's 2025 CCR tables.
- **PFHxS (PFAS)**: Not reported as detected in Lino Lakes's 2025 CCR tables (PFBA up to 47 ppt was detected).
- **Manganese**: Because manganese is unregulated, it does not appear in the CCR compliance table at all; page 6 confirms levels still exceed both MDH's 100 ppb infant guidance and 300 ppb general guidance. The city's supply log (linolakes.us/DocumentCenter/View/714) recorded 52–479 ppb in blended water (and up to 527 ppb at Well #2 on linolakes.gov/549/Manganese). First treatment plant scheduled for fall 2026.
- **Arsenic**: Not reported as detected in Lino Lakes's 2025 CCR tables.
- **Radium-226 & 228 (combined)**: Passes EPA's 5 pCi/L legal limit, fails EPA's 0 pCi/L health goal.
- **Gross Alpha (radioactive)**: Passes EPA's 15 pCi/L legal limit, fails EPA's 0 pCi/L health goal.
- **Nitrate (as nitrogen)**: Not reported as detected in Lino Lakes's 2025 CCR tables.
- **Haloacetic Acids (HAA5)**: Not reported as detected in Lino Lakes's 2025 CCR tables.
- **Copper**: 0 of 30 homes exceeded 1.3 ppm.
- **Anatoxin-a (algal toxin)**: Not detected (groundwater supply).

## South St. Paul (City of South St. Paul Public Works, 2025)

PWSID `MN1190020` · ~20,664 people · Groundwater (5 wells in Prairie du Chien-Jordan and St. Lawrence aquifers, 339–500 ft deep). [Water quality report](https://www.southstpaulmn.gov/432/Current-Water-Quality-Report-PDF)

Dakota County groundwater system directly south of St. Paul showing natural bedrock radioactivity, PFAS, and older lead lines together. Gross alpha reached 21 pCi/L (above EPA's 15 pCi/L legal MCL, though no formal violation was issued due to a compliance agreement with MDH), combined radium hit 3.9 pCi/L, PFOA reached 5.7 ppt, and 737 lead service lines remained as of October 2025.

**Summary:** 2 legal failures, 3 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 7.99 ppb (range 0–16.4), 90th pct of 30 homes | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 5.7 ppt (range 0–6.1), highest average | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 3.4 ppt (range 0–3.6), highest average | 4 ppt | 0 ppt | **passes legal, fails health** |
| PFHxS (PFAS) | 5.1 ppt (range 0–5.5), highest average | 10 ppt | 10 ppt | passes both |
| Manganese | not detected | unregulated | 100 ppb | not detected |
| Arsenic | not detected | 10 ppb | 0 ppb | not detected |
| Radium-226 & 228 (combined) | 3.9 pCi/L (range 0–3.9), highest result | 5 pCi/L | 0 pCi/L | **passes legal, fails health** |
| Gross Alpha (radioactive) | 21 pCi/L (range 3.5–21), highest result | 15 pCi/L | 0 pCi/L | **fails legal limit** |
| Nitrate (as nitrogen) | 2.8 ppm (range 0–2.8), highest result | 10 ppm | 10 ppm | passes both |
| Total Trihalomethanes (TTHM) | not detected | 80 ppb | group (down to 0) | not detected |
| Haloacetic Acids (HAA5) | not detected | 60 ppb | group (down to 0) | not detected |
| Copper | 0.23 ppm (range 0.01–0.39), 90th pct of 30 homes | 1.3 ppm | 1.3 ppm | passes both |
| Anatoxin-a (algal toxin) | not detected | unregulated | 0.1 ppb | not detected |
| Sodium | 6.27 ppm (range 5–6.27), 2024 sample | unregulated | 20 ppm | passes both |

### City notes
- **Lead**: 1 of 30 homes exceeded 15 ppb (peak 16.4 ppb). Oct 2025 inventory listed 737 lead lines, 174 galvanized requiring replacement, and 87 unknown; citywide no-cost replacement began in 2026 and cut the Dec 4, 2026 inventory to 473 lead, 109 galvanized requiring replacement, and 66 unknown.
- **PFOA (PFAS)**: Above EPA's 4 ppt MCL (effective 2029) and 24 times MDH's 0.24 ppt Health-Based Value. City Council reviewed a PFAS treatment feasibility report in February 2026.
- **PFOS (PFAS)**: Below EPA's 4 ppt 2029 limit, but fails EPA's 0 ppt health goal.
- **PFHxS (PFAS)**: South St. Paul also detected 7 other unregulated PFAS compounds in 2025, including PFBA up to 160 ppt.
- **Manganese**: Not reported as detected in South St. Paul's 2025 CCR tables.
- **Arsenic**: Not reported as detected in South St. Paul's 2025 CCR tables.
- **Radium-226 & 228 (combined)**: Below EPA's 5 pCi/L legal limit, but fails EPA's 0 pCi/L health goal for radioactive contaminants.
- **Gross Alpha (radioactive)**: Exceeded EPA's 15 pCi/L legal MCL in 2025; the CCR still lists 'Violation: NO' because South St. Paul signed an agreement with MDH limiting pumping from elevated-radionuclide sources.
- **Total Trihalomethanes (TTHM)**: Not reported as detected in South St. Paul's 2025 CCR tables.
- **Haloacetic Acids (HAA5)**: Not reported as detected in South St. Paul's 2025 CCR tables.
- **Copper**: 0 of 30 homes exceeded 1.3 ppm.
- **Anatoxin-a (algal toxin)**: Not detected (groundwater supply).

## St. Paul (Saint Paul Regional Water Services, 2025)

PWSID `MN1620026` · ~450,000 people · Surface water (Mississippi River and Chain of Lakes). [Water quality report](https://www.stpaul.gov/waterquality)

Serves ~450,000 people across St. Paul and 13 surrounding communities. SPRWS passed every federal drinking water standard in 2025, yet still has 17,772 confirmed lead service lines and 6,084 unknown lines in the ground (as of December 4, 2025) and detects lead, PFOA, PFOS, sodium and peak anatoxin-a above health-based goals.

**Summary:** 0 legal failures, 3 pass legal but fail the health bar, 2 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 8 ppb (range 0–63.6), 90th pct of 105 homes | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 1.6 ppt, highest result | 4 ppt | 0 ppt | **passes legal, fails health** |
| PFOS (PFAS) | 0.91 ppt, highest result | 4 ppt | 0 ppt | **passes legal, fails health** |
| PFHxS (PFAS) | 0.87 ppt, highest result | 10 ppt | 10 ppt | passes both |
| Manganese | not detected | unregulated | 100 ppb | not detected |
| Arsenic | not detected | 10 ppb | 0 ppb | not detected |
| Radium-226 & 228 (combined) | not detected | 5 pCi/L | 0 pCi/L | not detected |
| Gross Alpha (radioactive) | not detected | 15 pCi/L | 0 pCi/L | not detected |
| Nitrate (as nitrogen) | 0.15 ppm, highest result | 10 ppm | 10 ppm | passes both |
| Total Trihalomethanes (TTHM) | 42 ppb (range 21.4–45.8), highest average | 80 ppb | group (down to 0) | passes legal (group limit) |
| Haloacetic Acids (HAA5) | 29.4 ppb (range 12.7–33.8), highest average | 60 ppb | group (down to 0) | passes legal (group limit) |
| Copper | 0.03 ppm (range 0–0.14), 90th pct of 105 homes | 1.3 ppm | 1.3 ppm | passes both |
| Anatoxin-a (algal toxin) | 0.02 ppb (range 0–0.27), highest average | unregulated | 0.1 ppb | **peak above health bar** |
| Sodium | 26.6 ppm, 2024 sample | unregulated | 20 ppm | **unregulated; above health bar** |

### City notes
- **Lead**: 2 of 105 sampled homes exceeded the 15 ppb action level, with a peak tap sample of 63.6 ppb. SPRWS replaced ~4,500 lead lines since 2022 and plans 2,249 more in 2026, with ~$250 million more needed to finish.
- **PFOA (PFAS)**: Passes EPA's 4 ppt legal limit (effective 2029), but fails EPA's 0 ppt health goal and is 6.7 times MDH's 0.24 ppt Health-Based Value.
- **PFOS (PFAS)**: Passes EPA's 4 ppt legal limit (effective 2029), but fails EPA's 0 ppt health goal.
- **Manganese**: Not reported as detected in SPRWS's 2025 tables (surface water supply; manganese is mainly a Minnesota groundwater hazard).
- **Arsenic**: Not reported as detected in SPRWS's 2025 tables (surface water supply; arsenic is mainly a Minnesota groundwater hazard).
- **Radium-226 & 228 (combined)**: Not reported as detected in SPRWS's 2025 tables (surface water supply; radium is mainly a deep bedrock aquifer hazard).
- **Gross Alpha (radioactive)**: Not reported as detected in SPRWS's 2025 tables (surface water supply; alpha radiation is mainly a bedrock groundwater hazard).
- **Total Trihalomethanes (TTHM)**: Meets the 80 ppb federal group limit; SPRWS brought its new $250 million McCarrons treatment plant with ozonation online in fall 2025.
- **Copper**: 0 of 105 homes exceeded the 1.3 ppm action level.
- **Anatoxin-a (algal toxin)**: Average (0.02 ppb) stayed below MDH's 0.1 ppb guidance, but peak sampling reached 0.27 ppb (2.7 times the health comparison value).
- **Sodium**: Above EPA's 20 ppm guidance for people on severe low-sodium diets; home water softening raises it further.

## Woodbury (City of Woodbury Utility Division, 2025)

PWSID `MN1820025` · ~82,643 people · Groundwater (20 wells in the Jordan aquifer, 380–540 ft deep). [Water quality report](https://www.woodburymn.gov/1052/Drinking-Water-Report)

Woodbury's cover page reports zero Safe Drinking Water Act violations in 2025 because federal PFAS limits are not enforceable until 2029. In reality, 9 of 20 wells have MDH PFAS advisories from 3M disposal sites in Washington County, PFOA averaged 12 ppt (3 times EPA's 2029 limit and 50 times MDH's 0.24 ppt health value), and a permanent 32 MGD treatment plant is not scheduled to open until 2028. Unlike St. Paul, Woodbury has 0 confirmed lead service lines (43 unknown out of 26,667) and much lower disinfection byproducts, but detects groundwater radioactivity (gross alpha) and 15+ unregulated PFAS compounds.

**Summary:** 1 legal failure, 3 pass legal but fail the health bar, 2 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2.2 ppb (range 0–22.5), 90th pct of 61 homes, May 2025 | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 12 ppt (range 0–14), highest average | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 4 ppt (range 0–4.2), highest average | 4 ppt | 0 ppt | **passes legal, fails health** |
| PFHxS (PFAS) | 9.7 ppt (range 0–16), highest average | 10 ppt | 10 ppt | **peak above health bar** |
| Manganese | not detected | unregulated | 100 ppb | not detected |
| Arsenic | not detected | 10 ppb | 0 ppb | not detected |
| Radium-226 & 228 (combined) | not detected | 5 pCi/L | 0 pCi/L | not detected |
| Gross Alpha (radioactive) | 8.8 pCi/L (range 0–9.9), highest average | 15 pCi/L | 0 pCi/L | **passes legal, fails health** |
| Nitrate (as nitrogen) | 2.1 ppm (range 0–2.2), highest average | 10 ppm | 10 ppm | passes both |
| Total Trihalomethanes (TTHM) | 13.8 ppb (range 3.5–13.8), highest average | 80 ppb | group (down to 0) | passes legal (group limit) |
| Haloacetic Acids (HAA5) | 2.3 ppb (range 0–2.3), highest average | 60 ppb | group (down to 0) | passes legal (group limit) |
| Copper | 0.24 ppm (range 0.02–0.64), 90th pct of 61 homes, May 2025 | 1.3 ppm | 1.3 ppm | passes both |
| Anatoxin-a (algal toxin) | not detected | unregulated | 0.1 ppb | not detected |
| Sodium | 23.6 ppm (range 5.7–23.6), highest result | unregulated | 20 ppm | **unregulated; above health bar** |

### City notes
- **Lead**: 1 of 61 homes exceeded 15 ppb (peak 22.5 ppb) in May 2025; an earlier January 2025 round (35 homes) had a 90th percentile of 2.4 ppb (range 0–4.6 ppb, 0 over 15 ppb). Woodbury has 0 confirmed lead service lines, showing home plumbing still adds lead.
- **PFOA (PFAS)**: 3 times EPA's 4 ppt MCL (marked 'TBD in Future' because enforcement begins in 2029) and 50 times MDH's 0.24 ppt Health-Based Value. Four temporary plants treat 9 of 20 wells until the permanent 2028 plant opens.
- **PFOS (PFAS)**: Right at EPA's 4 ppt legal limit (with peak samples at 4.2 ppt) and fails EPA's 0 ppt health goal.
- **PFHxS (PFAS)**: Highest average (9.7 ppt) is just under EPA's 10 ppt MCL/MCLG, while peak samples reached 16 ppt. Woodbury also detected 15 other unregulated PFAS compounds in 2025, including PFBA up to 370 ppt.
- **Manganese**: Not reported as detected in Woodbury's 2025 monitoring tables.
- **Arsenic**: Not reported as detected in Woodbury's 2025 monitoring tables.
- **Radium-226 & 228 (combined)**: Not reported as detected in Woodbury's 2025 monitoring tables (gross alpha radiation was detected separately).
- **Gross Alpha (radioactive)**: Passes EPA's 15 pCi/L legal limit, but fails EPA's 0 pCi/L health goal for radioactive contaminants.
- **Nitrate (as nitrogen)**: Passes the 10 ppm legal limit and acute infant MCLG, though 14 times higher than St. Paul's surface water (0.15 ppm).
- **Total Trihalomethanes (TTHM)**: Much lower than St. Paul's 42 ppb because groundwater requires less chlorination than river water.
- **Copper**: 0 of 61 homes exceeded 1.3 ppm in May 2025 (January 2025 round: 90th percentile 0.36 ppm, range 0.04–0.59 ppm, 0 of 35 over).
- **Anatoxin-a (algal toxin)**: Not detected (groundwater supply; anatoxin-a comes from surface-water algae blooms).
- **Sodium**: Above EPA's 20 ppm guidance for people on severe low-sodium diets; home water softening adds further sodium.

## Standards notes and sources

**Lead** (`lead`)
  - Federal rules only require action when more than 10% of sampled homes exceed 15 ppb (dropping to 10 ppb in November 2027), even though EPA and MDH both state there is no safe level of lead.
  - Legal (EPA Action Level, 90th pct): 15 ppb. Triggers corrosion control and public notice if exceeded in more than 10% of sampled homes. EPA's Lead and Copper Rule Improvements lower the action level to 10 ppb in November 2027. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 0 ppb. There is no safe level of lead. Minnesota requires remediation in public schools and child care centers at 5 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFOA (PFAS)** (`pfoa`)
  - EPA's health goal is 0 ppt and MDH's 2024 health-based value is 0.24 ppt, but the federal legal limit was set at 4 ppt because that was the lowest level labs could reliably measure — and it is not enforced until 2029.
  - Legal (EPA MCL, effective 2029): 4 ppt. Finalized in April 2024 with a 2029 compliance deadline (EPA announced in May 2025 it will keep the 4 ppt PFOA limit while proposing to extend compliance timelines). [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 0 ppt. EPA set the MCLG at 0 ppt because no exposure is known to be without risk. MDH's 2024 Health-Based Value for PFOA is 0.24 ppt (over 16 times stricter than the 4 ppt federal limit). [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFOS (PFAS)** (`pfos`)
  - EPA's health goal is 0 ppt, while the enforceable federal limit is 4 ppt (set at reliable lab detection) and does not take effect until 2029.
  - Legal (EPA MCL, effective 2029): 4 ppt. Finalized in April 2024 with a 2029 compliance deadline (EPA announced in May 2025 it will keep the 4 ppt PFOS limit while proposing extra compliance time). [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 0 ppt. EPA set the MCLG at 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFHxS (PFAS)** (`pfhxs`)
  - EPA set both the legal limit and health goal at 10 ppt (effective 2029), but announced in May 2025 that it intends to rescind and reconsider the federal PFHxS standard.
  - Legal (EPA MCL, effective 2029): 10 ppt. Finalized in April 2024; EPA announced in May 2025 its intent to rescind and reconsider the PFHxS MCL. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 10 ppt. MDH's state health risk limit for PFHxS is 47 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Manganese** (`manganese`)
  - There is no enforceable federal or state health limit at all, so a city can serve water above Minnesota's infant health guidance (100 ppb) and still count as 100% compliant.
  - Legal: no enforceable federal or state drinking water limit.
  - Health (MDH infant guidance): 100 ppb. 100 ppb protects infants under 1 year; 300 ppb is MDH's guidance for everyone else. EPA has only an unenforceable Secondary MCL of 50 ppb for taste and staining. [source](https://www.health.state.mn.us/communities/environment/water/contaminants/manganese.html)

**Arsenic** (`arsenic`)
  - EPA's own health goal for arsenic is 0 ppb (cancer risk), but the legal limit was set at 10 ppb as a cost-and-feasibility compromise.
  - Legal (EPA MCL): 10 ppb. Six Minnesota community systems and three noncommunity systems still exceeded this legal limit in 2025. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 0 ppb. Arsenic is a known carcinogen with an EPA health goal of zero. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Radium-226 & 228 (combined)** (`radium`)
  - EPA's health goal is 0 pCi/L (cancer risk), while the legal limit allows up to 5 pCi/L as a four-quarter running average.
  - Legal (EPA MCL): 5 pCi/L. Natural in deep Minnesota bedrock aquifers; 17 community systems serving 98,251 people exceeded even the legal limit in 2025. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 0 pCi/L. EPA sets the health goal for radioactive contaminants at zero. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Gross Alpha (radioactive)** (`gross_alpha`)
  - EPA's health goal for alpha-emitting radioactivity is 0 pCi/L (cancer risk), while the legal limit allows up to 15 pCi/L.
  - Legal (EPA MCL): 15 pCi/L. Measures naturally occurring radioactive alpha emitters in bedrock groundwater. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 0 pCi/L. EPA sets the health goal for radioactive contaminants at zero. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Nitrate (as nitrogen)** (`nitrate`)
  - The 10 ppm legal limit and MCLG match, but they were set to stop acute infant illness ('blue baby syndrome'); MDH's 2025 report notes emerging science pointing to long-term health risks below 10 ppm.
  - Legal (EPA MCL): 10 ppm. Enforced for public water systems only; Minnesota's 1.2 million private-well residents have no ongoing testing requirement. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 10 ppm. Protects infants under six months against methemoglobinemia. MDH's 2025 Drinking Water Annual Report (page 13) notes emerging evidence of chronic health effects below 10 ppm. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Total Trihalomethanes (TTHM)** (`tthm`)
  - Disinfection byproducts formed when chlorine reacts with organic matter in surface water. The legal limit caps the group at 80 ppb, even though two of the four compounds inside it have a health goal of 0 ppb.
  - Legal (EPA MCL, annual avg): 80 ppb. Measured as a locational running annual average. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health: No single group MCLG; bromodichloromethane and bromoform have EPA health goals of 0 ppb (chloroform is 70 ppb).

**Haloacetic Acids (HAA5)** (`haa5`)
  - Disinfection byproducts formed during chlorination. The legal limit caps the five-chemical group at 60 ppb, while dichloroacetic acid inside the group has an EPA health goal of 0 ppb.
  - Legal (EPA MCL, annual avg): 60 ppb. Measured as a locational running annual average. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health: No single group MCLG; dichloroacetic acid has an EPA health goal of 0 ppb (trichloroacetic acid is 20 ppb).

**Copper** (`copper`)
  - The 1.3 ppm legal action level matches EPA's health goal, though like lead it only triggers action when more than 10% of sampled homes exceed it.
  - Legal (EPA Action Level, 90th pct): 1.3 ppm. 23 Minnesota community systems (87,516 people) exceeded the copper action level in 2025. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 1.3 ppm. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Anatoxin-a (algal toxin)** (`anatoxin_a`)
  - Produced by blue-green algae in surface water sources. No enforceable federal or state legal limit exists, only MDH's 0.1 ppb health guidance.
  - Legal: no enforceable federal or state drinking water limit.
  - Health (MDH health guidance): 0.1 ppb. Listed as MDH's human-health comparison value in St. Paul's 2026 Water Quality Report (page 5). [source](https://www.stpaul.gov/waterquality)

**Sodium** (`sodium`)
  - Unregulated in drinking water, even though road salt and water softening push levels above EPA's 20 ppm guidance for people on severe low-sodium diets.
  - Legal: no enforceable federal or state drinking water limit.
  - Health (EPA low-sodium guidance): 20 ppm. Comparison value for people on physician-prescribed sodium-restricted diets; home water softeners add further sodium. [source](https://www.stpaul.gov/waterquality)
