# Hawaii drinking water: fixes, tradeoffs and costs

Written by `cargo run -- report` from `data/fixes.toml`, `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

No single treatment plant or pipe program removes every hazard. This page maps each intervention to the contaminants it actually removes, anchors costs to real Hawaii capital projects, and checks what each city's current projects close — and leave behind.

**10 fixes cataloged, 3 real Hawaii projects anchored, 5 cities analyzed.**

## Fix catalog

| Fix | Scale | Hazards addressed | Typical cost | Time to deploy | Key tradeoffs |
|---|---|---|---|---|---|
| Full lead service line replacement | pipe | Lead | $10,000–$15,000 per service line | 5–10 yrs | Permanently removes the 419 projected galvanized-requiring-replacement (GRR) service lines statewide, though indoor brass fixtures remain homeowner responsibility. |
| Corrosion control treatment (orthophosphate / pH) | plant | Lead, Copper | $1–$5 per person/yr (est.) | 1–2 yrs | Controls pipe leaching rapidly, though Hawaii's volcanic groundwater already shows 0.0 ppb 90th-percentile tap lead across major county systems. |
| Granular Activated Carbon (GAC) plant | plant | PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5) | $1,000–$4,500 per person capex | 3–5 yrs | Already deployed on Oʻahu for legacy agricultural fumigants (DBCP/EDB/TCP) and effective for trace PFHxS and hydrocarbons, but spent carbon must be shipped or reactivated on-island. |
| Anion exchange treatment | plant | PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Nitrate (as N), Arsenic | $1,500–$3,500 per person capex | 3–5 yrs | Compact PFAS and nitrate removal for island wellheads, but generates brine/resin waste requiring regulated disposal. |
| Radium removal (HMO media or cation softening) | plant | Combined Radium (226 + 228), Gross Alpha Particle Activity, Manganese | $1,000–$3,000 per person capex | 2–4 yrs | Removes natural radionuclides from groundwater wells where detected, generating backwash residuals. |
| Oxidation and biological/gravity filtration | plant | Manganese, Arsenic | $1,500–$2,500 per person capex | 2–4 yrs | Removes iron, manganese, and arsenic without adding sodium, but does not address nitrate or synthetic organics. |
| Centralized Reverse Osmosis (RO) & Brackish/Seawater Desalination | plant | PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Nitrate (as N), Arsenic, Combined Radium (226 + 228), Gross Alpha Particle Activity, Manganese, Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5) | $2,500–$5,000 per person capex (est.) | 4–7 yrs | Provides drought-proof island supply and broad-spectrum removal (as planned at Oʻahu's Kalaeloa desalination plant), but carries high island electricity costs and marine brine-outfall permitting. |
| Watershed, recharge & cesspool-conversion source protection | source | Nitrate (as N) | $50–$300 per person over 10 yrs (est.) | 5–15 yrs | Replacing Hawaii's ~88,000 unlined cesspools and protecting native forest recharge zones safeguards island basalt aquifers and coral reefs, but requires multi-billion-dollar homeowner financing. |
| Under-sink Reverse Osmosis (NSF/ANSI 58) | home (POU) | Lead, Copper, PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Manganese, Arsenic, Combined Radium (226 + 228), Gross Alpha Particle Activity, Nitrate (as N), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5) | $300–$800 per home upfront (+$100–$200/yr) | <1 yr | Immediate point-of-use protection for rural rainwater catchment and private-well households, but leaves maintenance to homeowners. |
| Certified carbon filter (NSF/ANSI 53) | home (POU) | Lead, PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5) | $50–$250 per home upfront (+$60–$150/yr) | <1 yr | Affordable interim tap polishing for trace PFHxS and disinfection byproducts when cartridges are replaced on schedule. |

## Real Hawaii project anchors

Notice how per-person cost rises sharply as city size drops: small and mid-size groundwater cities pay far more per resident than Honolulu's regional plant.

| City | Project | Total cost | Cost per resident | Target | Status | Funding |
|---|---|---|---|---|---|---|
| Honolulu–Windward–Pearl Harbor (BWS) | Honolulu BWS / NAVFAC — Red Hill Aquifer Mitigation & P-716 Drinking Water Treatment Plant | $309.7M–$1,200M | $491–1,901/person | 2029 | under_construction | Federal NAVFAC contract ($309.65M Project P-716 10-MGD WTP) & Honolulu BWS $1.2B federal cost-recovery claim |
| Waipahu–Ewa–Waianae (Oʻahu) | Honolulu BWS — Kalaeloa Seawater Desalination Facility (1.7–2.55 MGD) | $187M–$222M | $860–1,021/person | 2028 | under_construction | $109M EPA WIFIA loan, ~$19M U.S. Dept. of the Interior grant, ARPA funds & BWS capital bonds |
| Wailuku / Central Maui | Maui DWS — Lahaina Drinking Water Rebuild & R-1 Recycled Water Recovery | $64.5M–$94.1M | $866–1,263/person | 2028 | under_construction | $64.5M EPA funding package (up to 90% principal forgiveness), $15.6M USBR recycling grant & $14M Lahaina WWRF upgrade |

## City gap-to-fix plans

Matched automatically from each city's failing legal or health-bar readings in `data/cities/*.toml`.

### Hilo (Hawaiʻi Island) (39,477 people)

- **Open health/legal gaps (0):** none
- **Anchored capital projects in this dataset:** none yet.

### Honolulu–Windward–Pearl Harbor (BWS) (631,389 people)

- **Open health/legal gaps (0):** none
- **Current/planned projects:** Honolulu BWS / NAVFAC — Red Hill Aquifer Mitigation & P-716 Drinking Water Treatment Plant ($309.7M–$1,200M, 2029)
- **Closed by those projects:** none
- **Still open after those projects:** none

### Lihue–Kapaa (Kauaʻi) (34,854 people)

- **Open health/legal gaps (0):** none
- **Anchored capital projects in this dataset:** none yet.

### Wailuku / Central Maui (74,511 people)

- **Open health/legal gaps (0):** none
- **Current/planned projects:** Maui DWS — Lahaina Drinking Water Rebuild & R-1 Recycled Water Recovery ($64.5M–$94.1M, 2028)
- **Closed by those projects:** none
- **Still open after those projects:** none

### Waipahu–Ewa–Waianae (Oʻahu) (217,479 people)

- **Open health/legal gaps (0):** none
- **Current/planned projects:** Honolulu BWS — Kalaeloa Seawater Desalination Facility (1.7–2.55 MGD) ($187M–$222M, 2028)
- **Closed by those projects:** none
- **Still open after those projects:** none

## Notes and sources

**Full lead service line replacement** (`lead_line_replacement`)
  - Tradeoffs: Permanently removes the 419 projected galvanized-requiring-replacement (GRR) service lines statewide, though indoor brass fixtures remain homeowner responsibility.
  - [source](https://www.epa.gov/ground-water-and-drinking-water/lead-and-copper-rule-improvements)

**Corrosion control treatment (orthophosphate / pH)** (`corrosion_control`)
  - Tradeoffs: Controls pipe leaching rapidly, though Hawaii's volcanic groundwater already shows 0.0 ppb 90th-percentile tap lead across major county systems.
  - [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Granular Activated Carbon (GAC) plant** (`gac_filtration`)
  - Tradeoffs: Already deployed on Oʻahu for legacy agricultural fumigants (DBCP/EDB/TCP) and effective for trace PFHxS and hydrocarbons, but spent carbon must be shipped or reactivated on-island.
  - [source](https://www.epa.gov/system/files/documents/2024-04/pfas-npdwr_fact-sheet_treatment_4.8.24.pdf)

**Anion exchange treatment** (`anion_ion_exchange`)
  - Tradeoffs: Compact PFAS and nitrate removal for island wellheads, but generates brine/resin waste requiring regulated disposal.
  - [source](https://www.epa.gov/system/files/documents/2024-04/pfas-npdwr_fact-sheet_treatment_4.8.24.pdf)

**Radium removal (HMO media or cation softening)** (`radium_softening_hmo`)
  - Tradeoffs: Removes natural radionuclides from groundwater wells where detected, generating backwash residuals.
  - [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Oxidation and biological/gravity filtration** (`iron_manganese_biofiltration`)
  - Tradeoffs: Removes iron, manganese, and arsenic without adding sodium, but does not address nitrate or synthetic organics.
  - [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Centralized Reverse Osmosis (RO) & Brackish/Seawater Desalination** (`centralized_ro`)
  - Tradeoffs: Provides drought-proof island supply and broad-spectrum removal (as planned at Oʻahu's Kalaeloa desalination plant), but carries high island electricity costs and marine brine-outfall permitting.
  - [source](https://www.epa.gov/system/files/documents/2024-04/pfas-npdwr_fact-sheet_treatment_4.8.24.pdf)

**Watershed, recharge & cesspool-conversion source protection** (`source_protection`)
  - Tradeoffs: Replacing Hawaii's ~88,000 unlined cesspools and protecting native forest recharge zones safeguards island basalt aquifers and coral reefs, but requires multi-billion-dollar homeowner financing.
  - [source](https://health.hawaii.gov/wastewater/)

**Under-sink Reverse Osmosis (NSF/ANSI 58)** (`pou_reverse_osmosis`)
  - Tradeoffs: Immediate point-of-use protection for rural rainwater catchment and private-well households, but leaves maintenance to homeowners.
  - [source](https://www.epa.gov/water-research/point-use-and-point-entry-treatment-drinking-water)

**Certified carbon filter (NSF/ANSI 53)** (`pou_nsf53_carbon`)
  - Tradeoffs: Affordable interim tap polishing for trace PFHxS and disinfection byproducts when cartridges are replaced on schedule.
  - [source](https://www.epa.gov/water-research/point-use-and-point-entry-treatment-drinking-water)

**Honolulu BWS / NAVFAC — Red Hill Aquifer Mitigation & P-716 Drinking Water Treatment Plant** (`honolulu_red_hill_remediation`)
  - NAVFAC's $309.65M Red Hill 10-MGD drinking water treatment plant contract (completion 2029) within Honolulu BWS's $1.2B aquifer protection, replacement-well, and remediation claim after the 2021 Navy fuel/AFFF spills.
  - Funding: Federal NAVFAC contract ($309.65M Project P-716 10-MGD WTP) & Honolulu BWS $1.2B federal cost-recovery claim. [source](https://www.boardofwatersupply.com/)

**Honolulu BWS — Kalaeloa Seawater Desalination Facility (1.7–2.55 MGD)** (`honolulu_kalaeloa_desalination`)
  - Oahu's first seawater RO desalination plant ($204M DBOM contract; $187M–$222M total project cost) easing reliance on the Pearl Harbor basal lens after the Red Hill shaft closures.
  - Funding: $109M EPA WIFIA loan, ~$19M U.S. Dept. of the Interior grant, ARPA funds & BWS capital bonds. [source](https://www.boardofwatersupply.com/)

**Maui DWS — Lahaina Drinking Water Rebuild & R-1 Recycled Water Recovery** (`maui_lahaina_epa_water_rebuild`)
  - Initial federally backed wildfire recovery package rebuilding Lahaina drinking-water mains/storage and expanding West Maui R-1 reclaimed water reliability within broader long-term rebuild estimates.
  - Funding: $64.5M EPA funding package (up to 90% principal forgiveness), $15.6M USBR recycling grant & $14M Lahaina WWRF upgrade. [source](https://www.mauirecovers.org/)
