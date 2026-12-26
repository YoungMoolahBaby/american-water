# District of Columbia drinking water: fixes, tradeoffs and costs

Written by `cargo run -- report` from `data/fixes.toml`, `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

No single treatment plant or pipe program removes every hazard. This page maps each intervention to the contaminants it actually removes, anchors costs to real District of Columbia capital projects, and checks what each city's current projects close — and leave behind.

**10 fixes cataloged, 2 real District of Columbia projects anchored, 3 cities analyzed.**

## Fix catalog

| Fix | Scale | Hazards addressed | Typical cost | Time to deploy | Key tradeoffs |
|---|---|---|---|---|---|
| Full lead service line replacement (Lead Free DC) | pipe | Lead | $10,000–$15,000 per service line | 5–10 yrs | Permanently eliminates all 18,978 projected buried lead/GRR lines across D.C., but requires homeowner consent on private property and dense urban street excavation. |
| Corrosion control treatment (orthophosphate / pH) | plant | Lead, Copper | $1–$5 per person/yr (est.) | 1–2 yrs | Washington Aqueduct's orthophosphate dosing keeps DC Water 90th-percentile tap lead at 2.0 ppb, but leaves buried lead pipes in the ground and requires constant chemistry vigilance. |
| Granular Activated Carbon (GAC) & DBP precursor removal | plant | PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5) | $1,000–$4,500 per person capex | 3–5 yrs | Removes Potomac organic DBP precursors (preventing TTHM spikes like Washington Navy Yard's 85 ppb exceedance) and future-proofs against upstream PFAS, but requires media reactivation. |
| Anion exchange treatment | plant | PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Nitrate (as N), Arsenic | $1,500–$3,500 per person capex | 3–5 yrs | Compact PFAS and nitrate removal, though generating concentrated regenerant waste. |
| Radium removal (HMO media or cation softening) | plant | Combined Radium (226 + 228), Gross Alpha Particle Activity, Manganese | $1,000–$3,000 per person capex | 2–4 yrs | Removes natural radionuclides where present in groundwater. |
| Oxidation and biological/gravity filtration | plant | Manganese, Arsenic | $1,500–$2,500 per person capex | 2–4 yrs | Removes seasonal surface-water manganese and arsenic without adding sodium. |
| Centralized Reverse Osmosis (RO) plant | plant | PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Nitrate (as N), Arsenic, Combined Radium (226 + 228), Gross Alpha Particle Activity, Manganese, Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5) | $2,500–$5,000 per person capex (est.) | 4–7 yrs | Broad-spectrum dissolved contaminant removal, though energy-intensive for large Potomac surface-water plants. |
| Potomac watershed & source protection | source | Nitrate (as N) | $50–$300 per person over 10 yrs (est.) | 5–15 yrs | Protects upstream Potomac River water quality across MD, VA, WV, and PA, requiring interstate coordination via ICPRB. |
| Under-sink Reverse Osmosis (NSF/ANSI 58) | home (POU) | Lead, Copper, PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Manganese, Arsenic, Combined Radium (226 + 228), Gross Alpha Particle Activity, Nitrate (as N), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5) | $300–$800 per home upfront (+$100–$200/yr) | <1 yr | Immediate point-of-use protection for lead and TTHMs, though shifting upkeep onto households. |
| Certified carbon filter (NSF/ANSI 53) | home (POU) | Lead, PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5) | $50–$250 per home upfront (+$60–$150/yr) | <1 yr | Affordable interim tap protection for homes with remaining lead service lines or elevated TTHMs when cartridges are replaced on schedule. |

## Real District of Columbia project anchors

Notice how per-person cost rises sharply as city size drops: small and mid-size groundwater cities pay far more per resident than Washington, D.C.'s regional plant.

| City | Project | Total cost | Cost per resident | Target | Status | Funding |
|---|---|---|---|---|---|---|
| Washington, D.C. (DC Water) | DC Water — Lead Free DC Program (42,000+ lead, galvanized & brass lines) | $1,500M–$1,800M | $2,372–2,847/person | 2037 | under_construction | DC Water revenue bonds, federal IIJA LSLR grants & DOEE DWSRF |
| Washington, D.C. (DC Water) | DC Water — Bryant Street Water Pumping & Storage Facilities Modernization | $146M | $231/person | 2029 | under_construction | DC Water Capital Improvement Program revenue bonds & federal SRF financing |

## City gap-to-fix plans

Matched automatically from each city's failing legal or health-bar readings in `data/cities/*.toml`.

### Joint Base Anacostia–Bolling (20,411 people)

- **Open health/legal gaps (1):** Lead
- **Anchored capital projects in this dataset:** none yet.
- **Municipal fixes for remaining gaps:** Full lead service line replacement (Lead Free DC); Corrosion control treatment (orthophosphate / pH)
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Washington, D.C. (DC Water) (632,323 people)

- **Open health/legal gaps (1):** Lead
- **Current/planned projects:** DC Water — Lead Free DC Program (42,000+ lead, galvanized & brass lines) ($1,500M–$1,800M, 2037); DC Water — Bryant Street Water Pumping & Storage Facilities Modernization ($146M, 2029)
- **Closed by those projects:** Lead
- **Still open after those projects:** none
- **Municipal fixes for remaining gaps:** Full lead service line replacement (Lead Free DC); Corrosion control treatment (orthophosphate / pH)
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Washington Navy Yard (NSF) (16,800 people)

- **Open health/legal gaps (2):** Lead, Total Trihalomethanes (TTHM)
- **Anchored capital projects in this dataset:** none yet.
- **Municipal fixes for remaining gaps:** Full lead service line replacement (Lead Free DC); Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) & DBP precursor removal; Centralized Reverse Osmosis (RO) plant
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

## Notes and sources

**Full lead service line replacement (Lead Free DC)** (`lead_line_replacement`)
  - Tradeoffs: Permanently eliminates all 18,978 projected buried lead/GRR lines across D.C., but requires homeowner consent on private property and dense urban street excavation.
  - [source](https://www.epa.gov/ground-water-and-drinking-water/lead-and-copper-rule-improvements)

**Corrosion control treatment (orthophosphate / pH)** (`corrosion_control`)
  - Tradeoffs: Washington Aqueduct's orthophosphate dosing keeps DC Water 90th-percentile tap lead at 2.0 ppb, but leaves buried lead pipes in the ground and requires constant chemistry vigilance.
  - [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Granular Activated Carbon (GAC) & DBP precursor removal** (`gac_filtration`)
  - Tradeoffs: Removes Potomac organic DBP precursors (preventing TTHM spikes like Washington Navy Yard's 85 ppb exceedance) and future-proofs against upstream PFAS, but requires media reactivation.
  - [source](https://www.epa.gov/system/files/documents/2024-04/pfas-npdwr_fact-sheet_treatment_4.8.24.pdf)

**Anion exchange treatment** (`anion_ion_exchange`)
  - Tradeoffs: Compact PFAS and nitrate removal, though generating concentrated regenerant waste.
  - [source](https://www.epa.gov/system/files/documents/2024-04/pfas-npdwr_fact-sheet_treatment_4.8.24.pdf)

**Radium removal (HMO media or cation softening)** (`radium_softening_hmo`)
  - Tradeoffs: Removes natural radionuclides where present in groundwater.
  - [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Oxidation and biological/gravity filtration** (`iron_manganese_biofiltration`)
  - Tradeoffs: Removes seasonal surface-water manganese and arsenic without adding sodium.
  - [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Centralized Reverse Osmosis (RO) plant** (`centralized_ro`)
  - Tradeoffs: Broad-spectrum dissolved contaminant removal, though energy-intensive for large Potomac surface-water plants.
  - [source](https://www.epa.gov/system/files/documents/2024-04/pfas-npdwr_fact-sheet_treatment_4.8.24.pdf)

**Potomac watershed & source protection** (`source_protection`)
  - Tradeoffs: Protects upstream Potomac River water quality across MD, VA, WV, and PA, requiring interstate coordination via ICPRB.
  - [source](https://www.epa.gov/sourcewaterprotection)

**Under-sink Reverse Osmosis (NSF/ANSI 58)** (`pou_reverse_osmosis`)
  - Tradeoffs: Immediate point-of-use protection for lead and TTHMs, though shifting upkeep onto households.
  - [source](https://www.epa.gov/water-research/point-use-and-point-entry-treatment-drinking-water)

**Certified carbon filter (NSF/ANSI 53)** (`pou_nsf53_carbon`)
  - Tradeoffs: Affordable interim tap protection for homes with remaining lead service lines or elevated TTHMs when cartridges are replaced on schedule.
  - [source](https://www.epa.gov/water-research/point-use-and-point-entry-treatment-drinking-water)

**DC Water — Lead Free DC Program (42,000+ lead, galvanized & brass lines)** (`dc_lead_free_dc`)
  - Initial 2023 estimate of $1.5B rose to $1.8B after adding ~9,000 brass lines and updated urban excavation/restoration bid costs.
  - Funding: DC Water revenue bonds, federal IIJA LSLR grants & DOEE DWSRF. [source](https://www.dcwater.com/lead)

**DC Water — Bryant Street Water Pumping & Storage Facilities Modernization** (`dc_bryant_street_pumping_storage`)
  - Progressive design-build contract ($146M, awarded May 2026) modernizing DC Water's core Bryant Street pumping and storage hub alongside DC Water's $350M–$500M 10-year Washington Aqueduct capital share.
  - Funding: DC Water Capital Improvement Program revenue bonds & federal SRF financing. [source](https://www.dcwater.com/)
