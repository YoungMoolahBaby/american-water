# Alaska drinking water: fixes, tradeoffs and costs

Written by `cargo run -- report` from `data/fixes.toml`, `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

No single treatment plant or pipe program removes every hazard. This page maps each intervention to the contaminants it actually removes, anchors costs to real Alaska capital projects, and checks what each city's current projects close — and leave behind.

**10 fixes cataloged, 2 real Alaska projects anchored, 5 cities analyzed.**

## Fix catalog

| Fix | Scale | Hazards addressed | Typical cost | Time to deploy | Key tradeoffs |
|---|---|---|---|---|---|
| Full lead service line replacement | pipe | Lead | $10,000–$15,000 per service line | 5–10 yrs | Permanently removes buried lead/GRR pipes, but does not remove indoor lead solder/brass fixtures and faces high freeze-depth excavation costs in Alaska. |
| Corrosion control treatment (orthophosphate / pH) | plant | Lead, Copper | $1–$5 per person/yr (est.) | 1–2 yrs | Coats pipes to reduce leaching quickly, but leaves lead plumbing in place and adds phosphorus to wastewater. |
| Granular Activated Carbon (GAC) plant | plant | PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5) | $1,000–$4,500 per person capex | 3–5 yrs | EPA Best Available Technology for PFAS and DBP precursors, but heated enclosures and barged/air-freighted media replacement raise Arctic O&M costs. |
| Anion exchange treatment | plant | PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Nitrate (as N), Arsenic | $1,500–$3,500 per person capex | 3–5 yrs | Compact PFAS and arsenic removal suited to cold-climate indoor plants, but spent resin requires regulated off-site disposal. |
| Radium removal (HMO media or cation softening) | plant | Combined Radium (226 + 228), Gross Alpha Particle Activity, Manganese | $1,000–$3,000 per person capex | 2–4 yrs | Removes natural radium and alpha emitters from groundwater wells, but generates radioactive backwash residuals. |
| Oxidation and biological/gravity filtration | plant | Manganese, Arsenic | $1,500–$2,500 per person capex | 2–4 yrs | Removes iron, manganese, and co-precipitated arsenic common in Interior Alaska glacial aquifers without adding sodium, but does not remove PFAS or nitrate. |
| Centralized Reverse Osmosis (RO) plant | plant | PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Nitrate (as N), Arsenic, Combined Radium (226 + 228), Gross Alpha Particle Activity, Manganese, Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5) | $2,500–$5,000 per person capex (est.) | 4–7 yrs | Broad-spectrum removal of dissolved contaminants, but high cold-water pumping pressure and energy costs in subarctic climates. |
| Watershed, recharge & source protection | source | Nitrate (as N) | $50–$300 per person over 10 yrs (est.) | 5–15 yrs | Protects permafrost watersheds and wellheads before treatment is needed, but takes years to remediate legacy military/airport plumes. |
| Under-sink Reverse Osmosis (NSF/ANSI 58) | home (POU) | Lead, Copper, PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Manganese, Arsenic, Combined Radium (226 + 228), Gross Alpha Particle Activity, Nitrate (as N), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5) | $300–$800 per home upfront (+$100–$200/yr) | <1 yr | Immediate point-of-use protection for private wells in Fairbanks/North Pole and Mat-Su, but shifts maintenance burden onto households. |
| Certified carbon filter (NSF/ANSI 53) | home (POU) | Lead, PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5) | $50–$250 per home upfront (+$60–$150/yr) | <1 yr | Affordable interim tap protection for PFAS and lead when certified to NSF/ANSI 53, but fails if cartridges are not replaced on schedule. |

## Real Alaska project anchors

Notice how per-person cost rises sharply as city size drops: small and mid-size groundwater cities pay far more per resident than Anchorage's regional plant.

| City | Project | Total cost | Cost per resident | Target | Status | Funding |
|---|---|---|---|---|---|---|
| Fairbanks (Golden Heart) | Moose Creek / Eielson AFB — North Pole PFAS Municipal Water Pipeline (Fairbanks Borough) | $41.4M | $529/person | 2022 | operating | U.S. Air Force Civil Engineer Center (AFCEC) / USACE federal remediation funding |
| Anchorage (AWWU) | AWWU — Drinking Water Programmatic Financing (475 Loop, Eklutna Disinfection & Girdwood Well) | $29.4M–$46.3M | $133–209/person | 2027 | planned | Alaska Drinking Water Fund (ADEC SRF) Programmatic Financing loans ($29.35M Bowl Pro Fi + $16.99M Girdwood well) |

## City gap-to-fix plans

Matched automatically from each city's failing legal or health-bar readings in `data/cities/*.toml`.

### Anchorage (AWWU) (221,351 people)

- **Open health/legal gaps (3):** Lead, PFOA (PFAS), PFHxS (PFAS)
- **Current/planned projects:** AWWU — Drinking Water Programmatic Financing (475 Loop, Eklutna Disinfection & Girdwood Well) ($29.4M–$46.3M, 2027)
- **Closed by those projects:** Lead
- **Still open after those projects:** PFOA (PFAS), PFHxS (PFAS)
- **Municipal fixes for remaining gaps:** Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### College / West Fairbanks (27,000 people)

- **Open health/legal gaps (3):** Lead, PFOA (PFAS), PFHxS (PFAS)
- **Anchored capital projects in this dataset:** none yet.
- **Municipal fixes for remaining gaps:** Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Fairbanks (Golden Heart) (78,324 people)

- **Open health/legal gaps (2):** Lead, PFOA (PFAS)
- **Current/planned projects:** Moose Creek / Eielson AFB — North Pole PFAS Municipal Water Pipeline (Fairbanks Borough) ($41.4M, 2022)
- **Closed by those projects:** none
- **Still open after those projects:** Lead, PFOA (PFAS)
- **Municipal fixes for remaining gaps:** Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Juneau (38,526 people)

- **Open health/legal gaps (1):** Lead
- **Anchored capital projects in this dataset:** none yet.
- **Municipal fixes for remaining gaps:** Full lead service line replacement; Corrosion control treatment (orthophosphate / pH)
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Utqiagvik / Barrow (BUECI) (4,900 people)

- **Open health/legal gaps (2):** PFOS (PFAS), PFHxS (PFAS)
- **Anchored capital projects in this dataset:** none yet.
- **Municipal fixes for remaining gaps:** Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

## Notes and sources

**Full lead service line replacement** (`lead_line_replacement`)
  - Tradeoffs: Permanently removes buried lead/GRR pipes, but does not remove indoor lead solder/brass fixtures and faces high freeze-depth excavation costs in Alaska.
  - [source](https://www.epa.gov/ground-water-and-drinking-water/lead-and-copper-rule-improvements)

**Corrosion control treatment (orthophosphate / pH)** (`corrosion_control`)
  - Tradeoffs: Coats pipes to reduce leaching quickly, but leaves lead plumbing in place and adds phosphorus to wastewater.
  - [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Granular Activated Carbon (GAC) plant** (`gac_filtration`)
  - Tradeoffs: EPA Best Available Technology for PFAS and DBP precursors, but heated enclosures and barged/air-freighted media replacement raise Arctic O&M costs.
  - [source](https://www.epa.gov/system/files/documents/2024-04/pfas-npdwr_fact-sheet_treatment_4.8.24.pdf)

**Anion exchange treatment** (`anion_ion_exchange`)
  - Tradeoffs: Compact PFAS and arsenic removal suited to cold-climate indoor plants, but spent resin requires regulated off-site disposal.
  - [source](https://www.epa.gov/system/files/documents/2024-04/pfas-npdwr_fact-sheet_treatment_4.8.24.pdf)

**Radium removal (HMO media or cation softening)** (`radium_softening_hmo`)
  - Tradeoffs: Removes natural radium and alpha emitters from groundwater wells, but generates radioactive backwash residuals.
  - [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Oxidation and biological/gravity filtration** (`iron_manganese_biofiltration`)
  - Tradeoffs: Removes iron, manganese, and co-precipitated arsenic common in Interior Alaska glacial aquifers without adding sodium, but does not remove PFAS or nitrate.
  - [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Centralized Reverse Osmosis (RO) plant** (`centralized_ro`)
  - Tradeoffs: Broad-spectrum removal of dissolved contaminants, but high cold-water pumping pressure and energy costs in subarctic climates.
  - [source](https://www.epa.gov/system/files/documents/2024-04/pfas-npdwr_fact-sheet_treatment_4.8.24.pdf)

**Watershed, recharge & source protection** (`source_protection`)
  - Tradeoffs: Protects permafrost watersheds and wellheads before treatment is needed, but takes years to remediate legacy military/airport plumes.
  - [source](https://www.epa.gov/sourcewaterprotection)

**Under-sink Reverse Osmosis (NSF/ANSI 58)** (`pou_reverse_osmosis`)
  - Tradeoffs: Immediate point-of-use protection for private wells in Fairbanks/North Pole and Mat-Su, but shifts maintenance burden onto households.
  - [source](https://www.epa.gov/water-research/point-use-and-point-entry-treatment-drinking-water)

**Certified carbon filter (NSF/ANSI 53)** (`pou_nsf53_carbon`)
  - Tradeoffs: Affordable interim tap protection for PFAS and lead when certified to NSF/ANSI 53, but fails if cartridges are not replaced on schedule.
  - [source](https://www.epa.gov/water-research/point-use-and-point-entry-treatment-drinking-water)

**Moose Creek / Eielson AFB — North Pole PFAS Municipal Water Pipeline (Fairbanks Borough)** (`moose_creek_pfas_pipeline`)
  - 18-mile municipal water transmission and distribution pipeline connecting Moose Creek properties in the Fairbanks North Star Borough to City of North Pole water after AFFF PFAS plumes contaminated private wells near Eielson AFB.
  - Funding: U.S. Air Force Civil Engineer Center (AFCEC) / USACE federal remediation funding. [source](https://dec.alaska.gov/spar/csp/pfas/)

**AWWU — Drinking Water Programmatic Financing (475 Loop, Eklutna Disinfection & Girdwood Well)** (`anchorage_awwu_profi_distribution`)
  - ADEC Alaska Drinking Water Fund priority-list loans funding Anchorage Bowl 475 hydraulic-grade transmission loop conversions, Eklutna Water Treatment Facility disinfection upgrades, and Girdwood New Townsite Well replacement.
  - Funding: Alaska Drinking Water Fund (ADEC SRF) Programmatic Financing loans ($29.35M Bowl Pro Fi + $16.99M Girdwood well). [source](https://dec.alaska.gov/water/technical-assistance-and-financing/state-revolving-fund/)
