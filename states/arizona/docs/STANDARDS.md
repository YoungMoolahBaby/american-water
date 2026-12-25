# Arizona drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and Arizona Department of Environmental Quality (ADEQ) guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (AZ city must meet) | Health bar | Gap |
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

## Phoenix Metro vs. global best-in-class

| Dimension | Phoenix now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| Arsenic in desert groundwater | 7.0 ppb RAA (peaks 8.5 ppb) | 8.5 ppb peak (passes 10 ppb EPA MCL) | **0 ppb health goal (<1 ppb Dutch target)** (EPA MCLG / Netherlands) | Phoenix legally complies with EPA's 10 ppb arsenic MCL, yet sits 70%–85% of the way to the legal ceiling for a known carcinogen whose EPA health goal is 0 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations) |
| Chlorine disinfection byproducts (TTHM) | 49 ppb LRAA (peaks 68 ppb) | 68 ppb peak (passes 80 ppb EPA MCL) | **0 ppb chlorine-free (Netherlands)** (Netherlands) | Warm desert distribution pipes accelerate trihalomethane formation from chlorination; advanced pretreatment (ozone/GAC) lowers DBP precursors even when US law still requires a disinfectant residual. [source](https://www.ilent.nl/documenten/drinkwater/drinkwater/rapporten/drinkwaterkwaliteit-2025) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Phoenix | Tucson |
|---|---|---|
| Lead | **fails health** | **fails health** |
| Copper | — | — |
| PFOA (PFAS) | — | — |
| PFOS (PFAS) | — | — |
| PFHxS (PFAS) | — | — |
| Arsenic | **fails health** | **fails health** |
| Nitrate (as N) | — | — |
| Manganese | — | — |
| Combined Radium (226 + 228) | — | — |
| Gross Alpha Particle Activity | — | — |
| Total Trihalomethanes (TTHM) | legal (group) | — |
| Haloacetic Acids (HAA5) | — | — |

## Phoenix (City of Phoenix Water Services, 2024)

PWSID `AZ0407025` · ~1,700,000 people · Salt/Verde rivers (SRP), Colorado River (CAP), and groundwater wells. [Water quality report](https://www.phoenix.gov/waterservices/waterquality)

Phoenix's surface-plus-groundwater mix passes every EPA legal limit, but naturally occurring arsenic (7.0 ppb RAA, up to 8.5 ppb) and warm-water TTHMs (49 ppb LRAA, up to 68 ppb) sit well above health-based goals.

**Summary:** 0 legal failures, 2 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Arsenic | 7 ppb (range 0–8.5), highest running annual average | 10 ppb | 0 ppb | **passes legal, fails health** |
| Lead | 3 ppb (range 0–41.8), 90th percentile (2 of 56 sites > 15 ppb) | 15 ppb | 0 ppb | **passes legal, fails health** |
| Total Trihalomethanes (TTHM) | 49 ppb (range 4–68), highest LRAA | 80 ppb | group (down to 0) | passes legal (group limit) |

### City notes
- **Arsenic**: Passes EPA's 10 ppb legal limit, but fails EPA's 0 ppb health goal (MCLG).
- **Lead**: Passes the 15 ppb EPA Action Level (2.7–3.0 ppb 90th pct), though individual older taps reached 41.8 ppb.
- **Total Trihalomethanes (TTHM)**: Passes the 80 ppb federal group MCL, though individual trihalomethanes carry health goals down to 0 ppb.

## Tucson (Tucson Water, 2024)

PWSID `AZ0410112` · ~750,000 people · Colorado River (CAP) recharged & recovered groundwater blend. [Water quality report](https://www.tucsonaz.gov/Departments/Water/About-Your-Water-Quality/Water-Quality-Reports)

Tucson Water recharges Colorado River water underground and recovers a blended supply, maintains one of the Southwest's lowest residential water-use rates (~76–80 GPCD), and proactively shuts down wells approaching PFAS limits.

**Summary:** 0 legal failures, 2 pass legal but fail the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Arsenic | 2.1 ppb, system average (EWG/CCR summary) | 10 ppb | 0 ppb | **passes legal, fails health** |
| Lead | 0.9 ppb, 90th percentile | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |

### City notes
- **Arsenic**: Well below EPA's 10 ppb legal limit, though still above EPA's 0 ppb cancer health goal.
- **Lead**: Well below EPA's 15 ppb Action Level; Tucson runs an active 'Get the Lead Out' service-line program.
- **PFOA (PFAS)**: Not detected in active finished drinking-water supply; Tucson Water takes affected wells offline when monitoring approaches PFAS thresholds.
- **PFOS (PFAS)**: Not detected in active finished drinking-water supply; Tucson Water removes impacted wells from service.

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
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (lab detection limit, effective 2029).
  - Legal (EPA MCL, effective 2029): 4 ppt. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFOS (PFAS)** (`pfos`)
  - EPA's health goal is 0 ppt, while the enforceable federal limit is 4 ppt (effective 2029).
  - Legal (EPA MCL, effective 2029): 4 ppt. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFHxS (PFAS)** (`pfhxs`)
  - EPA finalized a 10 ppt MCL and MCLG in 2024 (reconsideration announced May 2025).
  - Legal (EPA MCL, effective 2029): 10 ppt. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 10 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Arsenic** (`arsenic`)
  - EPA's health goal is 0 ppb (cancer risk), but the federal legal limit is 10 ppb as a cost-and-feasibility compromise — leaving Arizona's naturally arsenic-rich groundwater legally compliant even at 7–9 ppb.
  - Legal (EPA MCL): 10 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 0 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Nitrate (as N)** (`nitrate`)
  - Federal legal limit and health goal are both 10 ppm to prevent infant methemoglobinemia (blue baby syndrome), though epidemiology flags lower chronic risks.
  - Legal (EPA MCL): 10 ppm. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 10 ppm. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Manganese** (`manganese`)
  - There is no enforceable federal health limit for manganese; EPA sets only an unenforceable 50 ppb Secondary MCL for taste and staining and a 300 ppb lifetime health advisory.
  - Legal: no enforceable federal or state drinking water limit.
  - Health (EPA lifetime health advisory): 300 ppb. [source](https://www.epa.gov/sdwa/drinking-water-health-advisories-has)

**Combined Radium (226 + 228)** (`radium`)
  - EPA's health goal for radioactive radium is 0 pCi/L, while the legal limit allows up to 5 pCi/L.
  - Legal (EPA MCL): 5 pCi/L. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 0 pCi/L. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Gross Alpha Particle Activity** (`gross_alpha`)
  - EPA's health goal is 0 pCi/L (cancer risk), while the legal limit is 15 pCi/L.
  - Legal (EPA MCL): 15 pCi/L. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 0 pCi/L. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Total Trihalomethanes (TTHM)** (`tthm`)
  - Warm desert surface water reacts faster with chlorine to form disinfection byproducts; regulated as a group at 80 ppb even though individual compounds carry an EPA health goal of 0 ppb.
  - Legal (EPA MCL (LRAA)): 80 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health: No single group MCLG; individual THM compounds carry EPA MCLGs down to 0 ppb.

**Haloacetic Acids (HAA5)** (`haa5`)
  - Regulated as a five-compound disinfection byproduct group at 60 ppb even though dichloroacetic acid has an EPA health goal of 0 ppb.
  - Legal (EPA MCL (LRAA)): 60 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health: No single group MCLG; dichloroacetic acid carries an EPA MCLG of 0 ppb.
