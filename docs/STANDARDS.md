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
| PFAS ('forever chemicals') | 3.38+ ppt sum (1.6 PFOA + 0.91 PFOS + 0.87 PFHxS) | Woodbury (25.7+ ppt), Hastings (24.6+ ppt), Stillwater (24.3 ppt) & Brooklyn Park (23.5 ppt) | **2 ppt legal max for sum of 4 PFAS (since 2021)** (Denmark) | St. Paul passes EPA's pending 2029 rule (4 ppt each for PFOA/PFOS), yet already exceeds Denmark's legally binding 2 ng/L sum-of-4-PFAS standard (and is 6.7× over MDH's 0.24 ppt PFOA health value). [source](https://www.retsinformation.dk/eli/lta/2025/1272) |
| Chlorination & disinfection byproducts (TTHM / HAA5) | 42 ppb TTHM, 29.4 ppb HAA5 (chloraminated) | Coon Rapids (55.1 ppb TTHM) & Hastings (53 ppb TTHM) | **0 mg/L routine chlorine residual; 25 ppb 90th pct TTHM cap** (Netherlands) | EPA allows 80 ppb TTHM / 60 ppb HAA5; Dutch utilities distribute biologically stable water through tight pipes with no routine chlorine residual, keeping byproducts near zero. [source](https://www.kwrwater.nl/en/) |
| Manganese (infant neurodevelopmental hazard) | Not detected (river supply) | Lino Lakes (293 ppb avg, 479 ppb peak — legally compliant) | **50 ppb statutory EU/Danish parametric limit** (Denmark / EU) | Minnesota has no enforceable manganese limit at all (only 100/300 ppb guidance), leaving 1 in 10 residents on public water above infant guidance; Denmark and the EU set a 50 µg/L statutory bar. [source](https://www.retsinformation.dk/eli/lta/2025/1272) |
| Regional treatment scale & per-resident cost | $556/person (McCarrons plant, 450k people) | $1,747–$4,840/person (Lino Lakes, Hastings, Woodbury) | **10 public regional utilities for 18.05M people (~1.8M avg)** (Netherlands) | St. Paul achieves regional economies of scale, while neighboring metro suburbs build isolated single-hazard plants at 3×–8.7× the cost per resident; the Netherlands consolidated >200 utilities into 10 public regional companies. [source](https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf) |

## CortenForge Goodhart-gated plan: St. Paul (SPRWS) to global best-in-class

Generated by `cortenforge 0.10.0 (sim::codesign)` (`models/st_paul_upgrade` -> `data/st_paul_upgrade_model.toml`). St. Paul passes every US EPA rule today yet fails 11/12 global best-in-class checks (8.0 ppb lead across 17,772 lead lines, 3.38 ppt PFAS vs. Denmark's 2 ppt legal limit, 42 ppb pre-ozone / 33.6 ppb post-ozone TTHM, and 9.7% water loss). An ungated NPV optimizer cheats across all three subsystems and FAILS (2/12), while tripling main replacement to 24 mi/yr without DMA acoustic leak sensors still FAILS the 6.5% Dutch leak bar (stalling at 8.0% while adding $211M in extra excavation). CortenForge's Goodhart-gated plan passes 12/12 checks (including unseen +40% DOC/+50% PFAS summer drought, -25C Polar Vortex freeze, and 55% unknown-line lead shocks) while obeying US EPA SWTR chloramine law: ~2200 lead lines/yr + 95% interim NSF-53 filters, 15.0-min McCarrons post-filter GAC polishing (0.95-yr reactivation), 100% DMA/acoustic grid coverage, and 14.0 mi/yr cast-iron renewal. McCarrons GAC polishing alone costs just $67.0M ($149/person — 12-32x cheaper than isolated suburban PFAS plants); total non-lead plant + leak modernization is $236.0M ($524/person); total program incl. Lead Free SPRWS is $512.7M ($13.67/mo net per household after 50% LSLR grants), dropping to $10.50/mo if SPRWS sells 15 MGD of its 44 MGD idle average headroom to neighboring suburbs at $2.00/kgal wholesale.

> **US EPA SWTR constraint:** US EPA Surface Water Treatment Rule legally mandates a detectable disinfectant residual everywhere in distribution, so St. Paul cannot legally copy the Netherlands' 0 mg/L chlorine model; instead, this design pairs McCarrons's fall-2025 ozone with post-filter GAC polishing under locked chloramine residual to beat the Dutch 25 ppb TTHM cap and Denmark's 2 ppt PFAS legal bar.

> **Anchors vs. assumptions:** Verified primary anchors: SPRWS 450,000 pop (~180,000 eq households), 40/70/84/112 MGD McCarrons capacity (+44 MGD avg headroom; $250M ozone/clarifier rebuild online fall 2025), Dec 4 2025 inventory of 17,772 confirmed lead + 6,084 unknown lines (~$250M remaining estimate; 2,249 planned in 2026), 2025 CCR tap levels (8.0 ppb lead, 3.38 ppt sum-PFAS, 42 ppb TTHM, 29.4 ppb HAA5, 0.27 ppb peak anatoxin-a), and SPRWS Water Supply Plan grid (1,200 mi mains, 28% >100 yrs old, ~9.7% 10-yr water loss, ~11 breaks/100 mi/yr, ~8 mi/yr baseline renewal). Modeled assumptions: 35% nominal / 55% shock lead rate among unknown lines, $13,800/line base LSLR (+50% assumed state/federal LSLR grant share; if LSLR grants expire to 0%, net bill rises ~$4.10/mo), conservative 20% ozone-only TTHM reduction (33.6 ppb pending SPRWS's 2026 full-year post-ozone CCR), post-filter GAC contactor sizing at 70 MGD peak ($16M + $3.4M/min EBCT; $1.35/lb reactivation), $22k/mi DMA acoustic sensors, $2.2M/mi urban main renewal (incremental above 8 mi/yr baseline), 3.5% real discount rate over 20 years, and optional 15 MGD Phase-1 wholesale sharing at $1.25/kgal net margin ($2.00 bulk - $0.75 variable O&M).

| Scenario | Lead / Filters | McCarrons GAC | DMA / Mains | Lead / PFAS / TTHM / Loss | Non-Lead Capex | Total Capex | Net Bill/Mo | Goodhart Gate |
|---|---|---|---|---|---|---|---|---|
| Status Quo (EPA Legal Today, 2025/2026) | 1400/yr (0% PoU) | none | 0% / 8.0 mi/yr | 8.0 ppb / 3.38 ppt / 33.6 ppb / 9.70% | **$0.0M** ($0/p) | $276.8M | **$3.50** | FAIL (1/12) |
| Naive NPV Proxy (ungated) | 1983/yr (0% PoU) | 4.3m / 0.65yr | 86% / 4.0 mi/yr | 1.9 ppb / 2.02 ppt / 28.6 ppb / 6.60% | **$53.4M** ($119/p) | $330.2M | **$7.00** | FAIL (2/12) |
| Brute-Force Dig-Only (No DMA Sensors, 24 mi/yr) | 2300/yr (100% PoU) | 14.0m / 0.90yr | 0% / 24.0 mi/yr | 1.8 ppb / 0.47 ppt / 17.1 ppb / 8.03% | **$443.8M** ($986/p) | $720.5M | **$18.38** | FAIL (10/12) |
| Goodhart-Gated Global Best-in-Class (St. Paul Standalone) | 2200/yr (95% PoU) | 15.0m / 0.95yr | 100% / 14.0 mi/yr | 1.8 ppb / 0.45 ppt / 16.9 ppb / 5.35% | **$236.0M** ($524/p) | $512.7M | **$13.67** | **PASS (12/12)** |
| Global Best-in-Class + 15 MGD Regional Wholesale Sharing | 2200/yr (95% PoU) | 15.0m / 0.95yr | 100% / 14.0 mi/yr | 1.8 ppb / 0.45 ppt / 16.9 ppb / 5.35% | **$236.0M** ($524/p) | $512.7M | **$10.50** | **PASS (12/12)** |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Apple Valley | Brooklyn Park | Burnsville | Coon Rapids | Cottage Grove | Hastings | Inver Grove Heights | Lake Elmo | Lino Lakes | Minneapolis | Oakdale | South St. Paul | St. Paul | Stillwater | White Bear Lake | Woodbury |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Lead | **peak > health** | **fails health** | **peak > health** | **peak > health** | **fails health** | **fails health** | **fails health** | **peak > health** | **fails health** | **fails health** | **fails health** | **fails health** | **fails health** | **fails health** | **fails health** | **fails health** |
| PFOA (PFAS) | **fails health** | **FAILS LEGAL** | — | **fails health** | **fails health** | **FAILS LEGAL** | **fails health** | **FAILS LEGAL** | — | — | **fails health** | **FAILS LEGAL** | **fails health** | **fails health** | **fails health** | **FAILS LEGAL** |
| PFOS (PFAS) | **fails health** | **FAILS LEGAL** | **fails health** | **fails health** | — | **fails health** | — | — | — | — | **fails health** | **fails health** | **fails health** | **FAILS LEGAL** | **fails health** | **fails health** |
| PFHxS (PFAS) | ok | ok | ok | ok | ok | ok | ok | ok | — | — | ok | ok | ok | ok | ok | **peak > health** |
| Manganese | — | — | — | — | ok | — | — | — | **unreg > health** | — | — | — | — | — | — | — |
| Arsenic | — | — | — | **fails health** | — | — | — | — | — | — | — | — | — | — | — | — |
| Radium-226 & 228 (combined) | **fails health** | **fails health** | **fails health** | **fails health** | **fails health** | — | **fails health** | — | **fails health** | — | — | **fails health** | — | — | **fails health** | — |
| Gross Alpha (radioactive) | **fails health** | **fails health** | **fails health** | **fails health** | **fails health** | — | **fails health** | — | **fails health** | — | — | **FAILS LEGAL** | — | — | — | **fails health** |
| Nitrate (as nitrogen) | ok | ok | ok | ok | ok | ok | — | ok | — | ok | ok | ok | ok | ok | ok | ok |
| Total Trihalomethanes (TTHM) | legal (group) | legal (group) | legal (group) | legal (group) | legal (group) | legal (group) | legal (group) | — | legal (group) | legal (group) | legal (group) | — | legal (group) | legal (group) | legal (group) | legal (group) |
| Haloacetic Acids (HAA5) | legal (group) | legal (group) | legal (group) | legal (group) | legal (group) | legal (group) | legal (group) | — | — | legal (group) | — | — | legal (group) | — | — | legal (group) |
| Copper | ok | ok | ok | **peak > health** | ok | ok | ok | ok | ok | **peak > health** | ok | ok | ok | ok | ok | ok |
| Anatoxin-a (algal toxin) | — | — | — | — | — | — | — | — | — | **unreg > health** | — | — | **peak > health** | — | — | — |
| Sodium | **unreg > health** | **unreg > health** | **unreg > health** | **unreg > health** | ok | ok | ok | ok | ok | **peak > health** | **unreg > health** | ok | **unreg > health** | ok | ok | **unreg > health** |

## Apple Valley (City of Apple Valley Public Works, 2025)

PWSID `MN1190001` · ~55,248 people · Groundwater (15 wells in Prairie du Chien-Jordan, Mt. Simon, and Jordan aquifers, 493–1,127 ft deep). [Water quality report](https://www.applevalleymn.gov/307/Drinking-Water-System)

South Metro Dakota County groundwater utility outside the 3M East Metro settlement area. Apple Valley has 100% verified non-lead service lines (0 lead, 0 galvanized, 0 unknown out of 18,023 lines) and zero 2025 federal violations, yet faces both bedrock radioactivity (combined radium 4.6 pCi/L — 0.4 under EPA's 5 pCi/L limit — and gross alpha 12 pCi/L) and PFAS (PFOA peaking at 5.3 ppt, 7.03 ppt combined PFAS). To remove both simultaneously, Apple Valley is planning a $100M–$106M centralized membrane/RO plant overhaul (~$1,810–$1,919/person), having received only $9.1M of a $40M state bonding request in May 2026.

**Summary:** 0 legal failures, 4 pass legal but fail the health bar, 2 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb (range 0–2.3), 90th pct (<2 ppb) of 30 homes, 2023 | 15 ppb | 0 ppb | **peak above health bar** |
| PFOA (PFAS) | 2.9 ppt (range 0–5.3), highest average (2024) | 4 ppt | 0 ppt | **passes legal, fails health** |
| PFOS (PFAS) | 2.1 ppt (range 0–3.7), highest average (2024) | 4 ppt | 0 ppt | **passes legal, fails health** |
| PFHxS (PFAS) | 2.03 ppt (range 0–3.3), highest average (2024) | 10 ppt | 10 ppt | passes both |
| Manganese | not detected | unregulated | 100 ppb | not detected |
| Arsenic | not detected | 10 ppb | 0 ppb | not detected |
| Radium-226 & 228 (combined) | 4.6 pCi/L, highest result | 5 pCi/L | 0 pCi/L | **passes legal, fails health** |
| Gross Alpha (radioactive) | 12 pCi/L, highest result | 15 pCi/L | 0 pCi/L | **passes legal, fails health** |
| Nitrate (as nitrogen) | 0.29 ppm, highest result | 10 ppm | 10 ppm | passes both |
| Total Trihalomethanes (TTHM) | 29.5 ppb (range 9–29.5), highest result | 80 ppb | group (down to 0) | passes legal (group limit) |
| Haloacetic Acids (HAA5) | 4.6 ppb (range 2.1–4.6), highest result | 60 ppb | group (down to 0) | passes legal (group limit) |
| Copper | 0.16 ppm (range 0.01–0.31), 90th pct of 30 homes, 2023 | 1.3 ppm | 1.3 ppm | passes both |
| Anatoxin-a (algal toxin) | not detected | unregulated | 0.1 ppb | not detected |
| Sodium | 20.9 ppm, 2023 sample | unregulated | 20 ppm | **unregulated; above health bar** |

### City notes
- **Lead**: 90th percentile was below the 2 ppb reporting limit while peak tap sample reached 2.3 ppb (0 of 30 over 15 ppb). As of November 5, 2025, inventory had 0 lead, 0 galvanized requiring replacement, 0 unknown, and 18,023 non-lead service lines.
- **PFOA (PFAS)**: Average (2.9 ppt) sits below EPA's 4 ppt 2029 limit while peak samples reached 5.3 ppt; fails EPA's 0 ppt health goal and is 12 times MDH's 0.24 ppt Health-Based Value.
- **PFOS (PFAS)**: Passes EPA's 4 ppt 2029 limit (peak 3.7 ppt), but fails EPA's 0 ppt health goal.
- **PFHxS (PFAS)**: Passes EPA's 10 ppt MCL/MCLG, though combined PFOA+PFOS+PFHxS (7.03 ppt) is 3.5 times Denmark's 2 ppt legal limit. Apple Valley also detected PFBA up to 21.7 ppt and lithium up to 19.7 ppb (avg 9.9 ppb).
- **Manganese**: Not reported as detected in Apple Valley's 2025 CCR monitoring tables.
- **Arsenic**: Not reported as detected in Apple Valley's 2025 CCR monitoring tables.
- **Radium-226 & 228 (combined)**: Just 0.4 pCi/L below EPA's 5 pCi/L legal limit and fails EPA's 0 pCi/L cancer health goal.
- **Gross Alpha (radioactive)**: Passes EPA's 15 pCi/L legal limit, fails EPA's 0 pCi/L cancer health goal.
- **Nitrate (as nitrogen)**: Passes EPA's 10 ppm limit.
- **Copper**: 0 of 30 homes exceeded 1.3 ppm.
- **Anatoxin-a (algal toxin)**: Not detected (groundwater supply).
- **Sodium**: Above EPA's 20 ppm guidance for people on severe low-sodium diets; home water softeners add further sodium.

## Brooklyn Park (City of Brooklyn Park Operations & Maintenance, 2025)

PWSID `MN1270005` · ~83,543 people · Groundwater (16 wells in Prairie du Chien-Jordan, Jordan, St. Lawrence, and Tunnel City aquifers, 223–674 ft deep). [Water quality report](https://www.brooklynpark.org/wp-content/uploads/2026/06/CCR_Report_PWS_1270005_2025.pdf)

The single largest public water system in Minnesota testing above EPA's 2029 PFAS legal limits — and completely outside the 3M East Metro settlement area. In 2025, Brooklyn Park failed BOTH EPA's 4 ppt PFOA limit (8.3 ppt avg, peak 9.6) AND EPA's 4 ppt PFOS limit (8.4 ppt avg, peak 9.5), totaling 23.47 ppt across the four regulated PFAS (nearly 12 times Denmark's 2 ppt legal limit). Brooklyn Park also detects bedrock gross alpha (13 pCi/L), radium (1.4 pCi/L), sodium (22.3 ppm), lithium (11.7 ppb), and trace TCE (0.16 ppb), while weighing $50M–$80M in centralized PFAS treatment upgrades.

**Summary:** 2 legal failures, 3 pass legal but fail the health bar, 1 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.2 ppb (range 0–4.5), 90th pct of 30 homes, 2023 | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 8.3 ppt (range 0–9.6), highest average | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | 8.4 ppt (range 0–9.5), highest average | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 5.25 ppt (range 0–6.7), highest average | 10 ppt | 10 ppt | passes both |
| Manganese | not detected | unregulated | 100 ppb | not detected |
| Arsenic | not detected | 10 ppb | 0 ppb | not detected |
| Radium-226 & 228 (combined) | 1.4 pCi/L, 2021 sample | 5 pCi/L | 0 pCi/L | **passes legal, fails health** |
| Gross Alpha (radioactive) | 13 pCi/L (range 0–13), highest result (2021) | 15 pCi/L | 0 pCi/L | **passes legal, fails health** |
| Nitrate (as nitrogen) | 0.67 ppm, highest result | 10 ppm | 10 ppm | passes both |
| Total Trihalomethanes (TTHM) | 30.3 ppb (range 15.8–31.1), highest average | 80 ppb | group (down to 0) | passes legal (group limit) |
| Haloacetic Acids (HAA5) | 7.9 ppb (range 4.3–8.1), highest average | 60 ppb | group (down to 0) | passes legal (group limit) |
| Copper | 0.25 ppm (range 0.04–0.42), 90th pct of 30 homes, 2023 | 1.3 ppm | 1.3 ppm | passes both |
| Anatoxin-a (algal toxin) | not detected | unregulated | 0.1 ppb | not detected |
| Sodium | 22.3 ppm (range 15.6–22.3), 2023 sample | unregulated | 20 ppm | **unregulated; above health bar** |

### City notes
- **Lead**: 0 of 30 homes exceeded 15 ppb. As of December 15, 2025, inventory had 0 confirmed lead lines, 0 galvanized requiring replacement, 65 unknown, and 23,612 non-lead service lines.
- **PFOA (PFAS)**: More than double EPA's 4 ppt 2029 legal MCL (marked 'TBD in Future') and 34.6 times MDH's 0.24 ppt Health-Based Value; Brooklyn Park cannot use East Metro 3M settlement grants.
- **PFOS (PFAS)**: More than double EPA's 4 ppt 2029 legal MCL (marked 'TBD in Future') and fails EPA's 0 ppt health goal.
- **PFHxS (PFAS)**: Passes EPA's 10 ppt MCL/MCLG individually, but combines with PFOA (8.3), PFOS (8.4), and PFNA (1.52) to 23.47 ppt — nearly 12 times Denmark's 2 ppt legal standard. Also detected PFBA up to 28.4 ppt, lithium at 11.7 ppb, and TCE at 0.16 ppb.
- **Manganese**: Not reported as detected in Brooklyn Park's 2025 CCR tables.
- **Arsenic**: Not reported as detected in Brooklyn Park's 2025 CCR tables.
- **Radium-226 & 228 (combined)**: Passes EPA's 5 pCi/L legal limit, fails EPA's 0 pCi/L cancer health goal.
- **Gross Alpha (radioactive)**: Within 2 pCi/L of EPA's 15 pCi/L legal limit and fails EPA's 0 pCi/L cancer health goal.
- **Nitrate (as nitrogen)**: Passes EPA's 10 ppm limit.
- **Copper**: 0 of 30 homes exceeded 1.3 ppm.
- **Anatoxin-a (algal toxin)**: Not detected (groundwater supply).
- **Sodium**: Above EPA's 20 ppm guidance for people on severe low-sodium diets; home water softeners add further sodium.

## Burnsville (City of Burnsville Public Works (Burnsville-Savage WTP), 2025)

PWSID `MN1190002` · ~65,244 people · Hybrid surface water (Kraemer Quarry) and groundwater (14 wells in Prairie du Chien-Jordan, Mt. Simon, and Jordan aquifers, 298–1,030 ft deep). [Water quality report](https://www.burnsvillemn.gov/DocumentCenter/View/31490)

Dakota County utility running a unique hybrid surface-water (Kraemer Quarry) and deep-well plant shared with neighboring Savage (built in 1976). Burnsville has 0 confirmed lead lines and only 14 unknown out of 17,018 lines (99.9% verified non-lead) and met every federal standard in 2025 — yet records the highest tap sodium in the 15-city metro dataset (41.1 ppm, over twice EPA's 20 ppm guidance), plus bedrock gross alpha (6.7 pCi/L), radium (2.3 pCi/L), low-level PFOS/PFHxS (2.65 ppt combined), lithium (10.2 ppb), and surface-water disinfection byproducts (TTHM up to 48.1 ppb).

**Summary:** 0 legal failures, 3 pass legal but fail the health bar, 2 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb (range 0–3.7), 90th pct (<2 ppb) of 30 homes, 2024 | 15 ppb | 0 ppb | **peak above health bar** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | 1.2 ppt (range 0–1.2), 2023 sample | 4 ppt | 0 ppt | **passes legal, fails health** |
| PFHxS (PFAS) | 1.45 ppt (range 0–1.45), 2023 sample | 10 ppt | 10 ppt | passes both |
| Manganese | not detected | unregulated | 100 ppb | not detected |
| Arsenic | not detected | 10 ppb | 0 ppb | not detected |
| Radium-226 & 228 (combined) | 2.3 pCi/L, 2023 sample | 5 pCi/L | 0 pCi/L | **passes legal, fails health** |
| Gross Alpha (radioactive) | 6.7 pCi/L, 2023 sample | 15 pCi/L | 0 pCi/L | **passes legal, fails health** |
| Nitrate (as nitrogen) | 0.36 ppm (range 0.25–0.36), highest result | 10 ppm | 10 ppm | passes both |
| Total Trihalomethanes (TTHM) | 29.3 ppb (range 6.8–48.1), highest average | 80 ppb | group (down to 0) | passes legal (group limit) |
| Haloacetic Acids (HAA5) | 6.1 ppb (range 1.1–8.4), highest average | 60 ppb | group (down to 0) | passes legal (group limit) |
| Copper | 0.56 ppm (range 0–0.72), 90th pct of 30 homes, 2024 | 1.3 ppm | 1.3 ppm | passes both |
| Anatoxin-a (algal toxin) | not detected | unregulated | 0.1 ppb | not detected |
| Sodium | 41.1 ppm, 2024 sample | unregulated | 20 ppm | **unregulated; above health bar** |

### City notes
- **Lead**: 90th percentile was below the 2 ppb reporting limit while peak tap sample reached 3.7 ppb (0 of 30 over 15 ppb). As of November 11, 2025, inventory had 0 lead, 0 galvanized requiring replacement, 14 unknown, and 17,004 non-lead service lines.
- **PFOA (PFAS)**: Not reported as detected in Burnsville's 2025 CCR tables.
- **PFOS (PFAS)**: Passes EPA's 4 ppt 2029 limit, but fails EPA's 0 ppt health goal.
- **PFHxS (PFAS)**: Passes EPA's 10 ppt MCL/MCLG, though combined PFOS+PFHxS (2.65 ppt) exceeds Denmark's 2 ppt legal limit. Burnsville also detected PFBA at 19.6 ppt, lithium at 10.2 ppb (peak 11.7 ppb), and endothall herbicide at 5.5 ppb.
- **Manganese**: Not reported as detected in Burnsville's 2025 CCR tables.
- **Arsenic**: Not reported as detected in Burnsville's 2025 CCR tables.
- **Radium-226 & 228 (combined)**: Passes EPA's 5 pCi/L legal limit, fails EPA's 0 pCi/L cancer health goal.
- **Gross Alpha (radioactive)**: Passes EPA's 15 pCi/L legal limit, fails EPA's 0 pCi/L cancer health goal.
- **Nitrate (as nitrogen)**: Passes EPA's 10 ppm limit.
- **Total Trihalomethanes (TTHM)**: Higher than pure groundwater utilities because Kraemer Quarry surface water requires stronger chlorination.
- **Copper**: 0 of 30 homes exceeded 1.3 ppm.
- **Anatoxin-a (algal toxin)**: Not reported as detected in Burnsville's 2025 CCR tables.
- **Sodium**: Highest tap sodium among all tracked metro cities — more than double EPA's 20 ppm low-sodium diet guidance before home softening.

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

## Cottage Grove (City of Cottage Grove Public Works, 2024)

PWSID `MN1820004` · ~43,690 people · Groundwater (12 wells in the Jordan aquifer, 284–475 ft deep). [Water quality report](https://www.cottagegrovemn.gov/DocumentCenter/View/6036)

Fast-growing East Metro 3M PFAS settlement hub running seven interim PFAS plants while building two permanent 3M-funded facilities (Low Zone GAC plant online June 2025 at ~$41M–$42M; Intermediate Zone Anion Exchange plant under construction for 2028 with $101.6M in settlement funding — roughly $3,280/person combined). Cottage Grove met every federal limit in its 2025 report (2024 monitoring), yet natural groundwater gross alpha hit 14.9 pCi/L (0.1 pCi/L under EPA's 15 pCi/L legal ceiling) and combined radium reached 4.0 pCi/L.

**Summary:** 0 legal failures, 4 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2 ppb (range 0–18.1), 90th pct (EPA SDWIS LCR 2023–2025 compliance period, Sept 2025) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 1.9 ppt (range 0–3), highest average | 4 ppt | 0 ppt | **passes legal, fails health** |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | 0.66 ppt (range 0–0.91), highest average | 10 ppt | 10 ppt | passes both |
| Manganese | 58.7 ppb (range 19.1–58.8), highest average (2020 UCMR4) | unregulated | 100 ppb | passes both |
| Arsenic | not detected | 10 ppb | 0 ppb | not detected |
| Radium-226 & 228 (combined) | 4 pCi/L (range 1.1–4), highest result | 5 pCi/L | 0 pCi/L | **passes legal, fails health** |
| Gross Alpha (radioactive) | 14.9 pCi/L (range 6.8–14.9), highest result | 15 pCi/L | 0 pCi/L | **passes legal, fails health** |
| Nitrate (as nitrogen) | 1.2 ppm (range 0.08–1.2), highest result | 10 ppm | 10 ppm | passes both |
| Total Trihalomethanes (TTHM) | 8.3 ppb (range 0–8.3), highest result | 80 ppb | group (down to 0) | passes legal (group limit) |
| Haloacetic Acids (HAA5) | 1.2 ppb (range 0–1.2), highest result | 60 ppb | group (down to 0) | passes legal (group limit) |
| Copper | 0.09 ppm (range 0.01–0.16), 90th pct of 30 homes, Aug 2022 | 1.3 ppm | 1.3 ppm | passes both |
| Anatoxin-a (algal toxin) | not detected | unregulated | 0.1 ppb | not detected |
| Sodium | 11.4 ppm (range 3.92–11.4), highest result | unregulated | 20 ppm | passes both |

### City notes
- **Lead**: EPA SDWIS 90th-percentile tap lead fell to 2.0 ppb (0.002 mg/L) in the 2023–2025 compliance cycle (down from 2.1 ppb in Aug 2022 when 1 of 30 homes hit 18.1 ppb). As of October 16, 2024, inventory listed 0 confirmed lead lines, 0 galvanized requiring replacement, 537 unknown, and 13,852 non-lead service lines.
- **PFOA (PFAS)**: Passes EPA's 4 ppt 2029 limit (CCR notes table includes wells not currently supplying water directly while 7 interim PFAS plants operate), but fails EPA's 0 ppt health goal and exceeds MDH's 0.24 ppt Health-Based Value.
- **PFOS (PFAS)**: Not reported as detected in Cottage Grove's 2025 CCR monitoring tables (2024 data).
- **PFHxS (PFAS)**: Passes EPA's 10 ppt MCL/MCLG. Cottage Grove also detected 7 other unregulated PFAS compounds, including PFBA up to 370 ppt (avg 226 ppt).
- **Manganese**: Passes MDH's 100 ppb infant guidance, though above EPA's 50 ppb secondary taste/staining bar and the EU/Danish 50 µg/L statutory parametric limit.
- **Arsenic**: Not reported as detected in Cottage Grove's 2025 CCR tables.
- **Radium-226 & 228 (combined)**: Passes EPA's 5 pCi/L legal limit (within 1 pCi/L), but fails EPA's 0 pCi/L cancer health goal; PFAS GAC/anion-exchange plants do not remove cation radium.
- **Gross Alpha (radioactive)**: Just 0.1 pCi/L below EPA's 15 pCi/L legal limit and fails EPA's 0 pCi/L health goal; uranium was also detected at 7.6 µg/L.
- **Nitrate (as nitrogen)**: Passes EPA's 10 ppm limit.
- **Copper**: 0 of 30 homes exceeded 1.3 ppm.
- **Anatoxin-a (algal toxin)**: Not detected (groundwater supply).
- **Sodium**: Below EPA's 20 ppm guidance leaving the plant, though 17-grain hardness (298 ppm) means most homes run salt water softeners.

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

### Documented EPA SDWIS health-based violations (2020–2026)
- **2021-10-01** (Nitrate Rule (Rule 331) · Nitrate): EPA SDWIS health-based running-annual-average MCL exceedance (code 02) recorded on 2021-10-01 (peak recorded value 11.5 MG/L). [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/MN1190012/IS_HEALTH_BASED_IND/Y/JSON)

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

### Documented EPA SDWIS health-based violations (2020–2026)
- **2026-04-01** (Radionuclides Rule (Rule 340) · Gross Alpha Particle Activity): 7 EPA SDWIS health-based violations (running-annual-average MCL exceedance, code 02) recorded from 2024-10-01 through 2026-04-01 (peak recorded value 19.3 PCI/L). [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/MN1190014/IS_HEALTH_BASED_IND/Y/JSON)
- **2026-04-01** (Radionuclides Rule (Rule 340) · Combined Radium (-226 & -228)): 15 EPA SDWIS health-based violations (running-annual-average MCL exceedance, code 02) recorded from 2022-10-01 through 2026-04-01 (peak recorded value 6.2 PCI/L). [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/MN1190014/IS_HEALTH_BASED_IND/Y/JSON)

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

## Lake Elmo (City of Lake Elmo Public Works, 2024)

PWSID `MN1820009` · ~15,280 people · Groundwater (4 wells in Jordan and Mt. Simon aquifers, 540–891 ft deep). [Water quality report](https://www.lakeelmo.gov/DocumentCenter/View/336/Consumer-Confidence-Reports-2024-PDF)

Fast-growing Washington County city sitting directly between Oakdale, Woodbury, and Stillwater on the 3M East Metro PFAS plume. Lake Elmo's latest published CCR (2024 monitoring) recorded PFOA averaging 10.2 ppt (peak 11.0 ppt — 2.55 times EPA's 4 ppt 2029 legal limit and 42.5 times MDH's 0.24 ppt health value), forcing Well #2 shutdown/treatment and a $31.85M 3M-settlement capital plan (~$2,084/person) covering filtration, water mains, and a regional Woodbury interconnection.

**Summary:** 1 legal failure, 0 pass legal but fail the health bar, 1 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 0 ppb (range 0–5.2), 90th pct (<5 ppb) of 20 homes, 2023 | 15 ppb | 0 ppb | **peak above health bar** |
| PFOA (PFAS) | 10.2 ppt (range 1.3–11), highest average | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | 0.87 ppt (range 0–1.3), highest average | 10 ppt | 10 ppt | passes both |
| Manganese | not detected | unregulated | 100 ppb | not detected |
| Arsenic | not detected | 10 ppb | 0 ppb | not detected |
| Radium-226 & 228 (combined) | not detected | 5 pCi/L | 0 pCi/L | not detected |
| Gross Alpha (radioactive) | not detected | 15 pCi/L | 0 pCi/L | not detected |
| Nitrate (as nitrogen) | 4.1 ppm (range 3–4.1), highest result | 10 ppm | 10 ppm | passes both |
| Total Trihalomethanes (TTHM) | not detected | 80 ppb | group (down to 0) | not detected |
| Haloacetic Acids (HAA5) | not detected | 60 ppb | group (down to 0) | not detected |
| Copper | 0.16 ppm (range 0–0.19), 90th pct of 20 homes, 2023 | 1.3 ppm | 1.3 ppm | passes both |
| Anatoxin-a (algal toxin) | not detected | unregulated | 0.1 ppb | not detected |
| Sodium | 7.69 ppm, 2022 sample | unregulated | 20 ppm | passes both |

### City notes
- **Lead**: 90th percentile was below the 5 ppb reporting limit while peak tap sample reached 5.2 ppb (0 of 20 over 15 ppb). As of September 2024, inventory listed 0 confirmed lead lines, 2 galvanized requiring replacement, 911 unknown, and 1,781 non-lead service lines.
- **PFOA (PFAS)**: 2.55 times EPA's 4 ppt 2029 legal MCL (marked 'TBD in Future') and 42.5 times MDH's 0.24 ppt Health-Based Value; triggered 3M settlement Well #2 filtration and regional interconnect plans.
- **PFOS (PFAS)**: Not reported as detected in Lake Elmo's 2024 CCR tables.
- **PFHxS (PFAS)**: Passes EPA's 10 ppt MCL/MCLG individually; combined PFOA+PFHxS (11.07 ppt) is 5.5 times Denmark's 2 ppt legal limit. Lake Elmo also detected PFBA up to 180 ppt (avg 150 ppt).
- **Manganese**: Not reported as detected in Lake Elmo's 2024 CCR tables.
- **Arsenic**: Not reported as detected in Lake Elmo's 2024 CCR tables.
- **Radium-226 & 228 (combined)**: Not reported as detected in Lake Elmo's 2024 CCR tables.
- **Gross Alpha (radioactive)**: Not reported as detected in Lake Elmo's 2024 CCR tables.
- **Nitrate (as nitrogen)**: Passes EPA's 10 ppm limit, though elevated relative to St. Paul's surface water (0.15 ppm).
- **Total Trihalomethanes (TTHM)**: Not reported as detected in Lake Elmo's 2024 CCR tables.
- **Haloacetic Acids (HAA5)**: Not reported as detected in Lake Elmo's 2024 CCR tables.
- **Copper**: 0 of 20 homes exceeded 1.3 ppm.
- **Anatoxin-a (algal toxin)**: Not detected (groundwater supply).
- **Sodium**: Below EPA's 20 ppm guidance before home water softening.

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

## Minneapolis (Minneapolis Water Treatment & Distribution Services, 2025)

PWSID `MN1270024` · ~425,300 people · Surface water (Mississippi River; 78 MGD Columbia Heights ultrafiltration & Fridley softening plants). [Water quality report](https://www.minneapolismn.gov/media/-www-content-assets/documents/2025-CCR-Revised-(2).pdf)

Twin Cities core surface-water peer directly across the Mississippi River from St. Paul (serving ~425,300 people directly plus wholesale suburbs). Drawing upstream of the East Metro 3M plumes, Minneapolis had zero regulated PFOA/PFOS/PFHxS detections in 2025 and holds lead's 90th percentile to 2 ppb via orthophosphate corrosion control and high pH (9.06) — despite having 38,473 known lead service lines (more than double St. Paul's 17,772, with 2026 PFA LSLR aid capped at $21.38M). Shares St. Paul's river challenges: unregulated algal toxin anatoxin-a hit 0.20 ppb (2× MDH's 0.1 ppb guidance), chloraminated TTHM averaged 36.8 ppb (peak 66.1 ppb), and seasonal river sodium peaked at 22.2 ppm.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 3 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2 ppb (range 0–4), 90th pct of 67 homes, Aug 2024 | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |
| Manganese | not detected | unregulated | 100 ppb | not detected |
| Arsenic | not detected | 10 ppb | 0 ppb | not detected |
| Radium-226 & 228 (combined) | not detected | 5 pCi/L | 0 pCi/L | not detected |
| Gross Alpha (radioactive) | not detected | 15 pCi/L | 0 pCi/L | not detected |
| Nitrate (as nitrogen) | 0.67 ppm (range 0.65–0.67), highest single result | 10 ppm | 10 ppm | passes both |
| Total Trihalomethanes (TTHM) | 36.8 ppb (range 8.5–66.1), highest average | 80 ppb | group (down to 0) | passes legal (group limit) |
| Haloacetic Acids (HAA5) | 23.6 ppb (range 2.2–40.9), highest average | 60 ppb | group (down to 0) | passes legal (group limit) |
| Copper | 0.07 ppm (range 0–1.48), 90th pct of 67 homes, Aug 2024 | 1.3 ppm | 1.3 ppm | **peak above health bar** |
| Anatoxin-a (algal toxin) | 0.2 ppb (range 0–0.2), highest result (1 of 14 events, May–Nov) | unregulated | 0.1 ppb | **unregulated; above health bar** |
| Sodium | 18.7 ppm (range 14.6–22.2), 2025 CCR & Plant Effluent Record of Data | unregulated | 20 ppm | **peak above health bar** |

### City notes
- **Lead**: Passes EPA's 15 ppb action level (and even the Dutch 5 ppb tap bar) on 90th percentile via orthophosphate (0.84 ppm PO4) and pH 9.06, while 1 of 67 homes hit an outlier 133,000 ppb (follow-up <2 ppb). Minneapolis still has 38,473 known lead service lines (property owners own the entire line to the main); 2026 PFA LSLR funding was capped at $21.38M.
- **PFOA (PFAS)**: Not detected in Minneapolis's 2025 CCR (Mississippi River intake is upstream of East Metro 3M plumes; only short-chain unregulated PFBA 10.12 ppt, PFPeA 1.9 ppt, PFHxA 1.28 ppt, and PFBS 1.16 ppt were detected).
- **PFOS (PFAS)**: Not detected in Minneapolis's 2025 CCR tables.
- **PFHxS (PFAS)**: Not detected in Minneapolis's 2025 CCR tables.
- **Manganese**: Not detected (<10 ppb in 2025 Plant Effluent Record of Data; surface water supply).
- **Arsenic**: Not detected in Minneapolis's 2025 CCR tables (surface water supply).
- **Radium-226 & 228 (combined)**: Not detected in Minneapolis's 2025 CCR tables (surface water supply).
- **Gross Alpha (radioactive)**: Not detected in Minneapolis's 2025 CCR tables (surface water supply).
- **Nitrate (as nitrogen)**: Passes EPA's 10 ppm limit.
- **Total Trihalomethanes (TTHM)**: Meets EPA's 80 ppb group limit and runs slightly below St. Paul (42 ppb), though peak samples hit 66.1 ppb — far above Dutch chlorine-free distribution.
- **Copper**: 90th percentile (0.07 ppm) is well below 1.3 ppm, while 1 of 67 homes peaked at 1.48 ppm (follow-up <0.07 ppm).
- **Anatoxin-a (algal toxin)**: Unregulated algal toxin from Mississippi River blue-green algae — reached 2 times MDH's 0.1 ppb health comparison value (detected once in 14 May–November events; cylindrospermopsin also peaked at 0.18 ppb).
- **Sodium**: Average (18.6–18.7 ppm) sits just under EPA's 20 ppm low-sodium diet guidance, while seasonal Mississippi River peaks hit 22.2 ppm.

## Oakdale (City of Oakdale Public Works, 2025)

PWSID `MN1820016` · ~30,047 people · Groundwater (5 wells in the Jordan aquifer, 501–563 ft deep). [Water quality report](https://www.oakdalemn.gov/DocumentCenter/View/2041)

East Metro city directly bordering St. Paul's eastern suburbs and home to the 3M Oakdale Disposal Superfund site. Oakdale built the first full-scale municipal PFAS GAC treatment plant (2,400 gpm on Hadley Ave) in 2006, so it passes every U.S. federal drinking-water limit in 2025 — yet still detects 1.2 ppt PFOA, 1.1 ppt PFOS, 2.29 ppt PFHxS (4.59 ppt combined — more than twice Denmark's 2 ppt legal sum-of-4 limit), PFBA up to 2,900 ppt, sodium at 36.4 ppm (highest among tracked metro cities), and 2,863 unknown service lines.

**Summary:** 0 legal failures, 3 pass legal but fail the health bar, 1 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.6 ppb (range 0–2), 90th pct of 30 homes | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 1.2 ppt (range 0–1.5), highest average | 4 ppt | 0 ppt | **passes legal, fails health** |
| PFOS (PFAS) | 1.1 ppt (range 0–1.5), highest average | 4 ppt | 0 ppt | **passes legal, fails health** |
| PFHxS (PFAS) | 2.29 ppt (range 0–2.6), highest average | 10 ppt | 10 ppt | passes both |
| Manganese | not detected | unregulated | 100 ppb | not detected |
| Arsenic | not detected | 10 ppb | 0 ppb | not detected |
| Radium-226 & 228 (combined) | not detected | 5 pCi/L | 0 pCi/L | not detected |
| Gross Alpha (radioactive) | not detected | 15 pCi/L | 0 pCi/L | not detected |
| Nitrate (as nitrogen) | 2.4 ppm (range 0–2.4), highest result | 10 ppm | 10 ppm | passes both |
| Total Trihalomethanes (TTHM) | 3.4 ppb (range 0–3.4), highest result | 80 ppb | group (down to 0) | passes legal (group limit) |
| Haloacetic Acids (HAA5) | not detected | 60 ppb | group (down to 0) | not detected |
| Copper | 0.14 ppm (range 0.04–0.24), 90th pct of 30 homes | 1.3 ppm | 1.3 ppm | passes both |
| Anatoxin-a (algal toxin) | not detected | unregulated | 0.1 ppb | not detected |
| Sodium | 36.4 ppm (range 11.3–36.4), highest result | unregulated | 20 ppm | **unregulated; above health bar** |

### City notes
- **Lead**: 0 of 30 homes exceeded 15 ppb. As of November 17, 2025, inventory listed 24 lead lines, 11 galvanized requiring replacement, 2,863 unknown material, and 5,465 non-lead service lines.
- **PFOA (PFAS)**: Passes EPA's 4 ppt 2029 limit thanks to Oakdale's Hadley Ave GAC filtration plant, but fails EPA's 0 ppt health goal and is 5 times MDH's 0.24 ppt Health-Based Value.
- **PFOS (PFAS)**: Passes EPA's 4 ppt 2029 limit, but fails EPA's 0 ppt health goal.
- **PFHxS (PFAS)**: Below EPA's 10 ppt MCL/MCLG, though combined PFOA+PFOS+PFHxS (4.59 ppt) exceeds Denmark's 2 ppt legal limit. Oakdale also detected 6 other unregulated PFAS compounds in 2025, including PFBA averaging 1,313.2 ppt (peak 2,900 ppt).
- **Manganese**: Not reported as detected in Oakdale's 2025 CCR tables.
- **Arsenic**: Not reported as detected in Oakdale's 2025 CCR tables.
- **Radium-226 & 228 (combined)**: Not reported as detected in Oakdale's 2025 CCR tables.
- **Gross Alpha (radioactive)**: Not reported as detected in Oakdale's 2025 CCR tables.
- **Nitrate (as nitrogen)**: Passes EPA's 10 ppm limit and acute infant MCLG.
- **Total Trihalomethanes (TTHM)**: Very low disinfection byproducts compared to surface-water systems like St. Paul (42 ppb).
- **Haloacetic Acids (HAA5)**: Not reported as detected in Oakdale's 2025 CCR tables.
- **Copper**: 0 of 30 homes exceeded 1.3 ppm.
- **Anatoxin-a (algal toxin)**: Not detected (groundwater supply).
- **Sodium**: Nearly double EPA's 20 ppm guidance for people on severe low-sodium diets; home water softeners add further sodium.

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

### Documented EPA SDWIS health-based violations (2020–2026)
- **2020-01-01** (Radionuclides Rule (Rule 340) · Gross Alpha Particle Activity): EPA SDWIS health-based running-annual-average MCL exceedance (code 02) recorded on 2020-01-01 (peak recorded value 14 PCI/L). [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/MN1190020/IS_HEALTH_BASED_IND/Y/JSON)
- **2020-01-01** (Radionuclides Rule (Rule 340) · Combined Radium (-226 & -228)): EPA SDWIS health-based running-annual-average MCL exceedance (code 02) recorded on 2020-01-01 (peak recorded value 8.4 PCI/L). [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/MN1190020/IS_HEALTH_BASED_IND/Y/JSON)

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

### Documented EPA SDWIS health-based violations (2020–2026)
- **2022-04-01** (Lead and Copper Rule (Rule 350) · Lead and Copper Rule): EPA SDWIS health-based Water Quality Parameter (WQP) corrosion-control non-compliance violation (code 59) recorded on 2022-04-01. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/MN1620026/IS_HEALTH_BASED_IND/Y/JSON)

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

## Stillwater (City of Stillwater Public Works, 2025)

PWSID `MN1820024` · ~20,600 people · Groundwater (8 wells in Prairie du Chien-Jordan and Jordan aquifers, 83–305 ft deep). [Water quality report](https://www.stillwatermn.gov/DocumentCenter/View/437)

Washington County city on the St. Croix River outside the core 3M settlement priority grants. Stillwater's 2025 report confirms PFOS averaged 11 ppt (2.75 times EPA's 4 ppt 2029 legal limit, peak 12 ppt), PFOA hit 4 ppt, PFHxS hit 7.77 ppt, and PFNA hit 1.5 ppt (24.27 ppt sum — 12 times Denmark's 2 ppt legal limit). With decentralized wells and no central treatment plant, Stillwater estimates $40 million (~$1,942/person) for up to three PFAS plants and requested $33M in state bonding (SF 1010), while replacing 691 galvanized-requiring-replacement service lines with a $1.26M PFA grant.

**Summary:** 1 legal failure, 2 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2 ppb (range 0–2.6), 90th pct of 30 homes | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 4 ppt (range 0–4), highest average | 4 ppt | 0 ppt | **passes legal, fails health** |
| PFOS (PFAS) | 11 ppt (range 0–12), highest average | 4 ppt | 0 ppt | **fails legal limit** |
| PFHxS (PFAS) | 7.77 ppt (range 0–8.4), highest average | 10 ppt | 10 ppt | passes both |
| Manganese | not detected | unregulated | 100 ppb | not detected |
| Arsenic | not detected | 10 ppb | 0 ppb | not detected |
| Radium-226 & 228 (combined) | not detected | 5 pCi/L | 0 pCi/L | not detected |
| Gross Alpha (radioactive) | not detected | 15 pCi/L | 0 pCi/L | not detected |
| Nitrate (as nitrogen) | 3.9 ppm (range 1.7–3.9), highest result | 10 ppm | 10 ppm | passes both |
| Total Trihalomethanes (TTHM) | 2.4 ppb (range 1.1–2.4), highest result | 80 ppb | group (down to 0) | passes legal (group limit) |
| Haloacetic Acids (HAA5) | not detected | 60 ppb | group (down to 0) | not detected |
| Copper | 0.51 ppm (range 0.02–1.02), 90th pct of 30 homes | 1.3 ppm | 1.3 ppm | passes both |
| Anatoxin-a (algal toxin) | not detected | unregulated | 0.1 ppb | not detected |
| Sodium | 6.5 ppm, highest result | unregulated | 20 ppm | passes both |

### City notes
- **Lead**: 0 of 30 homes exceeded 15 ppb. As of November 7, 2025, inventory had 0 confirmed lead lines, 691 galvanized requiring replacement, 0 unknown, and 5,958 non-lead lines; Stillwater received a $1.26M PFA LSLR grant in August 2025.
- **PFOA (PFAS)**: Right at EPA's 4 ppt 2029 legal limit (marked 'TBD in Future'), fails EPA's 0 ppt health goal, and is 16.7 times MDH's 0.24 ppt Health-Based Value.
- **PFOS (PFAS)**: 2.75 times EPA's 4 ppt 2029 legal MCL (marked 'TBD in Future'); Stillwater proactively shut down impacted wells and is working with a consultant on up to three treatment plants ($40M est.).
- **PFHxS (PFAS)**: Passes EPA's 10 ppt MCL/MCLG individually, but contributes to a 24.27 ppt sum-of-4 PFAS (with 1.5 ppt PFNA) — 12 times Denmark's 2 ppt legal standard. Stillwater also detected 10+ other unregulated PFAS compounds, including PFBA up to 118 ppt, plus lithium at 10.9 ppb.
- **Manganese**: Not reported as detected in Stillwater's 2025 CCR tables.
- **Arsenic**: Not reported as detected in Stillwater's 2025 CCR tables.
- **Radium-226 & 228 (combined)**: Not reported as detected in Stillwater's 2025 CCR tables.
- **Gross Alpha (radioactive)**: Not reported as detected in Stillwater's 2025 CCR tables.
- **Nitrate (as nitrogen)**: Passes EPA's 10 ppm limit, though elevated relative to St. Paul's river supply (0.15 ppm).
- **Total Trihalomethanes (TTHM)**: Very low disinfection byproducts.
- **Haloacetic Acids (HAA5)**: Not reported as detected in Stillwater's 2025 CCR tables.
- **Copper**: 0 of 30 homes exceeded 1.3 ppm.
- **Anatoxin-a (algal toxin)**: Not detected (groundwater supply).
- **Sodium**: Below EPA's 20 ppm guidance leaving the wells, though 13.2-grain hardness (225 ppm) leads many homes to run salt softeners.

## White Bear Lake (City of White Bear Lake Public Works, 2025)

PWSID `MN1620024` · ~24,339 people · Groundwater (3 wells in Prairie du Chien-Jordan and Jordan aquifers, 476–513 ft deep). [Water quality report](https://www.whitebearlakemn.gov/DocumentCenter/View/3086/2025-Consumer-Confidence-Report)

Ramsey County suburb directly north of St. Paul Regional Water Services territory. White Bear Lake centrally softens its groundwater from 11 grains down to 5–7 grains (reducing household salt softeners) and passed every federal limit in 2025, yet detects low-level PFOA (0.81 ppt), PFOS (1.0 ppt), PFHxS (1.47 ppt — 3.28 ppt combined, above Denmark's 2 ppt legal limit) and combined radium (0.5 pCi/L), while 5,014 of 7,915 service lines (63%) remain of unknown material with no major PFAS or LSLR capital project currently funded.

**Summary:** 0 legal failures, 4 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.6 ppb (range 0–3), 90th pct of 30 homes | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 0.81 ppt (range 0–1.2), highest average | 4 ppt | 0 ppt | **passes legal, fails health** |
| PFOS (PFAS) | 1 ppt (range 0.8–1.1), highest average | 4 ppt | 0 ppt | **passes legal, fails health** |
| PFHxS (PFAS) | 1.47 ppt (range 1.24–1.72), highest average | 10 ppt | 10 ppt | passes both |
| Manganese | not detected | unregulated | 100 ppb | not detected |
| Arsenic | not detected | 10 ppb | 0 ppb | not detected |
| Radium-226 & 228 (combined) | 0.5 pCi/L, 2024 sample | 5 pCi/L | 0 pCi/L | **passes legal, fails health** |
| Gross Alpha (radioactive) | not detected | 15 pCi/L | 0 pCi/L | not detected |
| Nitrate (as nitrogen) | 0.39 ppm, highest result | 10 ppm | 10 ppm | passes both |
| Total Trihalomethanes (TTHM) | 13.5 ppb (range 9.5–13.5), highest result | 80 ppb | group (down to 0) | passes legal (group limit) |
| Haloacetic Acids (HAA5) | not detected | 60 ppb | group (down to 0) | not detected |
| Copper | 0.05 ppm (range 0–0.13), 90th pct of 30 homes | 1.3 ppm | 1.3 ppm | passes both |
| Anatoxin-a (algal toxin) | not detected | unregulated | 0.1 ppb | not detected |
| Sodium | 14.1 ppm, 2023 sample | unregulated | 20 ppm | passes both |

### City notes
- **Lead**: 0 of 30 homes exceeded 15 ppb. As of October 17, 2025, inventory listed 1 confirmed lead line, 91 galvanized requiring replacement, 5,014 unknown material (63% of all lines), and 2,809 non-lead service lines.
- **PFOA (PFAS)**: Passes EPA's 4 ppt 2029 limit, but fails EPA's 0 ppt health goal and is 3.4 times MDH's 0.24 ppt Health-Based Value.
- **PFOS (PFAS)**: Passes EPA's 4 ppt 2029 limit, but fails EPA's 0 ppt health goal.
- **PFHxS (PFAS)**: Passes EPA's 10 ppt MCL/MCLG, though combined PFOA+PFOS+PFHxS (3.28 ppt) exceeds Denmark's 2 ppt legal limit. White Bear Lake also detected PFBA up to 72 ppt (avg 64.45 ppt) and PFBS up to 1.35 ppt.
- **Manganese**: Not reported as detected in White Bear Lake's 2025 CCR tables.
- **Arsenic**: Not reported as detected in White Bear Lake's 2025 CCR tables.
- **Radium-226 & 228 (combined)**: Well below EPA's 5 pCi/L legal limit, but above EPA's 0 pCi/L cancer health goal.
- **Gross Alpha (radioactive)**: Not reported as detected in White Bear Lake's 2025 CCR tables.
- **Nitrate (as nitrogen)**: Passes EPA's 10 ppm limit.
- **Haloacetic Acids (HAA5)**: Not reported as detected in White Bear Lake's 2025 CCR tables.
- **Copper**: 0 of 30 homes exceeded 1.3 ppm.
- **Anatoxin-a (algal toxin)**: Not detected (groundwater supply).
- **Sodium**: Below EPA's 20 ppm guidance; centralized softening at White Bear Lake's plant (11 grains down to 5–7 grains) reduces the need for household salt softeners.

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
