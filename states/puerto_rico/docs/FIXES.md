# Puerto Rico drinking water: fixes, tradeoffs and costs

Written by `cargo run -- report` from `data/fixes.toml`, `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

No single treatment plant or pipe program removes every hazard. This page maps each intervention to the contaminants it actually removes, anchors costs to real Puerto Rico capital projects, and checks what each city's current projects close — and leave behind.

**10 fixes cataloged, 3 real Puerto Rico projects anchored, 5 cities analyzed.**

## Fix catalog

| Fix | Scale | Hazards addressed | Typical cost | Time to deploy | Key tradeoffs |
|---|---|---|---|---|---|
| Full lead service line replacement | pipe | Lead | $10,000–$15,000 per service line | 5–10 yrs | Eliminates the 218 projected lead/GRR service lines statewide, though elevated 6–7 ppb tap lead in San Juan and Caguas also requires optimized corrosion control for indoor premise plumbing. |
| Corrosion control treatment (orthophosphate / pH) | plant | Lead, Copper | $1–$5 per person/yr (est.) | 1–2 yrs | Stabilizes soft tropical surface water to curb indoor lead leaching in Caguas (7.0 ppb) and San Juan (6.0 ppb) without replacing household plumbing. |
| Granular Activated Carbon (GAC) plant | plant | PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5) | $1,000–$4,500 per person capex | 3–5 yrs | EPA Best Available Technology for the 28 PRASA networks exceeding 2024 PFAS MCLs (1.83M residents) and high-DOC tropical DBP precursors, though requiring resilient pre-filtration against storm turbidity. |
| Anion exchange treatment | plant | PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Nitrate (as N), Arsenic | $1,500–$3,500 per person capex | 3–5 yrs | Compact PFAS removal for land-constrained PRASA wellheads and urban filtration plants, though generating spent resin requiring regulated disposal. |
| Radium removal (HMO media or cation softening) | plant | Combined Radium (226 + 228), Gross Alpha Particle Activity, Manganese | $1,000–$3,000 per person capex | 2–4 yrs | Removes natural radionuclides from karst groundwater wells where present. |
| Enhanced coagulation, clarification & gravity filtration | plant | Manganese, Arsenic | $1,500–$2,500 per person capex | 2–4 yrs | Upgrades surface-water turbidity removal and backup-power filtration resilience to eliminate chronic IESWTR violations in San Juan, Ponce, and Aguadilla. |
| Centralized Reverse Osmosis (RO) plant | plant | PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Nitrate (as N), Arsenic, Combined Radium (226 + 228), Gross Alpha Particle Activity, Manganese, Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5) | $2,500–$5,000 per person capex (est.) | 4–7 yrs | Broad-spectrum PFAS and brackish-coastal removal, but energy-intensive on Puerto Rico's fragile electrical grid. |
| Watershed reforestation, reservoir dredging & source protection | source | Nitrate (as N) | $50–$300 per person over 10 yrs (est.) | 5–15 yrs | Reduces sediment and turbidity loading into Carraizo, La Plata, and Dos Bocas reservoirs before storm events overwhelm treatment plants. |
| Under-sink Reverse Osmosis (NSF/ANSI 58) | home (POU) | Lead, Copper, PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Manganese, Arsenic, Combined Radium (226 + 228), Gross Alpha Particle Activity, Nitrate (as N), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5) | $300–$800 per home upfront (+$100–$200/yr) | <1 yr | Immediate household protection against PFAS and lead, though unaffordable for lower-income households without subsidy. |
| Certified carbon filter (NSF/ANSI 53) | home (POU) | Lead, PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5) | $50–$250 per home upfront (+$60–$150/yr) | <1 yr | Affordable interim tap protection for PFAS (San Juan, Ponce, Aguadilla, Caguas) and lead when cartridges are replaced on schedule; does not replace boil-water disinfection during turbidity outages. |

## Real Puerto Rico project anchors

Notice how per-person cost rises sharply as city size drops: small and mid-size groundwater cities pay far more per resident than San Juan Metro's regional plant.

| City | Project | Total cost | Cost per resident | Target | Status | Funding |
|---|---|---|---|---|---|---|
| San Juan Metro (PRASA Metropolitano) | PRASA — Federally Funded Drinking Water & System Recovery Portfolio (FEMA FAAST) | $1,400M | $1,291/person | 2030 | under_construction | FEMA FAAST / COR3 disaster recovery grants, CDBG-DR, EPA DWSRF & IIJA Emerging Contaminants ($11.4M EC-SDC) |
| San Juan Metro (PRASA Metropolitano) | PRASA — Island-Wide Ultrasonic Smart Water Meter Replacement (1.4M Meters) | $711M | $656/person | 2029 | under_construction | FEMA Public Assistance grant ($711M) & COR3 |
| San Juan Metro (PRASA Metropolitano) | PRASA — La Plata (Enrique Ortega, $133.1M) & Sergio Cuevas ($152M) WTP Rebuilds | $285.1M–$392.1M | $263–362/person | 2029 | under_construction | FEMA Section 428 FAASt / Public Assistance ($133.12M La Plata WTP), PRASA ACCIONA contract ($152M Sergio Cuevas) & CDBG-DR ($86M–$107M Carraizo dredging) |

## City gap-to-fix plans

Matched automatically from each city's failing legal or health-bar readings in `data/cities/*.toml`.

### Aguadilla (PRASA) (124,782 people)

- **Open health/legal gaps (3):** PFOS (PFAS), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5)
- **Anchored capital projects in this dataset:** none yet.
- **Municipal fixes for remaining gaps:** Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Caguas Norte (PRASA) (47,352 people)

- **Open health/legal gaps (2):** Lead, PFOS (PFAS)
- **Anchored capital projects in this dataset:** none yet.
- **Municipal fixes for remaining gaps:** Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Mayaguez (PRASA) (152,342 people)

- **Open health/legal gaps (0):** none
- **Anchored capital projects in this dataset:** none yet.

### Ponce (PRASA Ponce Urbano) (113,972 people)

- **Open health/legal gaps (3):** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Anchored capital projects in this dataset:** none yet.
- **Municipal fixes for remaining gaps:** Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### San Juan Metro (PRASA Metropolitano) (1,084,637 people)

- **Open health/legal gaps (5):** Lead, PFOA (PFAS), PFOS (PFAS), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5)
- **Current/planned projects:** PRASA — Federally Funded Drinking Water & System Recovery Portfolio (FEMA FAAST) ($1,400M, 2030); PRASA — Island-Wide Ultrasonic Smart Water Meter Replacement (1.4M Meters) ($711M, 2029); PRASA — La Plata (Enrique Ortega, $133.1M) & Sergio Cuevas ($152M) WTP Rebuilds ($285.1M–$392.1M, 2029)
- **Closed by those projects:** PFOA (PFAS), PFOS (PFAS), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5)
- **Still open after those projects:** Lead
- **Municipal fixes for remaining gaps:** Full lead service line replacement; Corrosion control treatment (orthophosphate / pH)
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

## Notes and sources

**Full lead service line replacement** (`lead_line_replacement`)
  - Tradeoffs: Eliminates the 218 projected lead/GRR service lines statewide, though elevated 6–7 ppb tap lead in San Juan and Caguas also requires optimized corrosion control for indoor premise plumbing.
  - [source](https://www.epa.gov/ground-water-and-drinking-water/lead-and-copper-rule-improvements)

**Corrosion control treatment (orthophosphate / pH)** (`corrosion_control`)
  - Tradeoffs: Stabilizes soft tropical surface water to curb indoor lead leaching in Caguas (7.0 ppb) and San Juan (6.0 ppb) without replacing household plumbing.
  - [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Granular Activated Carbon (GAC) plant** (`gac_filtration`)
  - Tradeoffs: EPA Best Available Technology for the 28 PRASA networks exceeding 2024 PFAS MCLs (1.83M residents) and high-DOC tropical DBP precursors, though requiring resilient pre-filtration against storm turbidity.
  - [source](https://www.epa.gov/system/files/documents/2024-04/pfas-npdwr_fact-sheet_treatment_4.8.24.pdf)

**Anion exchange treatment** (`anion_ion_exchange`)
  - Tradeoffs: Compact PFAS removal for land-constrained PRASA wellheads and urban filtration plants, though generating spent resin requiring regulated disposal.
  - [source](https://www.epa.gov/system/files/documents/2024-04/pfas-npdwr_fact-sheet_treatment_4.8.24.pdf)

**Radium removal (HMO media or cation softening)** (`radium_softening_hmo`)
  - Tradeoffs: Removes natural radionuclides from karst groundwater wells where present.
  - [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Enhanced coagulation, clarification & gravity filtration** (`iron_manganese_biofiltration`)
  - Tradeoffs: Upgrades surface-water turbidity removal and backup-power filtration resilience to eliminate chronic IESWTR violations in San Juan, Ponce, and Aguadilla.
  - [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Centralized Reverse Osmosis (RO) plant** (`centralized_ro`)
  - Tradeoffs: Broad-spectrum PFAS and brackish-coastal removal, but energy-intensive on Puerto Rico's fragile electrical grid.
  - [source](https://www.epa.gov/system/files/documents/2024-04/pfas-npdwr_fact-sheet_treatment_4.8.24.pdf)

**Watershed reforestation, reservoir dredging & source protection** (`source_protection`)
  - Tradeoffs: Reduces sediment and turbidity loading into Carraizo, La Plata, and Dos Bocas reservoirs before storm events overwhelm treatment plants.
  - [source](https://www.epa.gov/sourcewaterprotection)

**Under-sink Reverse Osmosis (NSF/ANSI 58)** (`pou_reverse_osmosis`)
  - Tradeoffs: Immediate household protection against PFAS and lead, though unaffordable for lower-income households without subsidy.
  - [source](https://www.epa.gov/water-research/point-use-and-point-entry-treatment-drinking-water)

**Certified carbon filter (NSF/ANSI 53)** (`pou_nsf53_carbon`)
  - Tradeoffs: Affordable interim tap protection for PFAS (San Juan, Ponce, Aguadilla, Caguas) and lead when cartridges are replaced on schedule; does not replace boil-water disinfection during turbidity outages.
  - [source](https://www.epa.gov/water-research/point-use-and-point-entry-treatment-drinking-water)

**PRASA — Federally Funded Drinking Water & System Recovery Portfolio (FEMA FAAST)** (`prasa_fema_faast_recovery`)
  - PRASA's ~$1.4B active federally supported recovery portfolio (within a broader ~$6B 10-year CIP, including $66.9M FEMA obligations for the Rio Blanco and Maricao WTPs) rehabilitating filtration plants, intakes, and distribution resilience island-wide.
  - Funding: FEMA FAAST / COR3 disaster recovery grants, CDBG-DR, EPA DWSRF & IIJA Emerging Contaminants ($11.4M EC-SDC). [source](https://www.acueductospr.com/)

**PRASA — Island-Wide Ultrasonic Smart Water Meter Replacement (1.4M Meters)** (`prasa_ultrasonic_smart_meters`)
  - Landmark $711M FEMA grant replacing ~1.4 million mechanical water meters with ultrasonic AMI smart meters island-wide to expose leaks and commercial loss inside PRASA's 60–65% NRW.
  - Funding: FEMA Public Assistance grant ($711M) & COR3. [source](https://www.acueductospr.com/)

**PRASA — La Plata (Enrique Ortega, $133.1M) & Sergio Cuevas ($152M) WTP Rebuilds** (`prasa_la_plata_sergio_cuevas_rehab`)
  - Core San Juan metro surface-water plant modernizations and Carraizo Reservoir dredging reducing TTHM organic precursors and hurricane outage risk.
  - Funding: FEMA Section 428 FAASt / Public Assistance ($133.12M La Plata WTP), PRASA ACCIONA contract ($152M Sergio Cuevas) & CDBG-DR ($86M–$107M Carraizo dredging). [source](https://www.acueductospr.com/)
