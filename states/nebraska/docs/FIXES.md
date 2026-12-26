# Nebraska drinking water: fixes, tradeoffs and costs

Written by `cargo run -- report` from `data/fixes.toml`, `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

No single treatment plant or pipe program removes every hazard. This page maps each intervention to the contaminants it actually removes, anchors costs to real Nebraska capital projects, and checks what each city's current projects close — and leave behind.

**10 fixes cataloged, 3 real Nebraska projects anchored, 5 cities analyzed.**

## Fix catalog

| Fix | Scale | Hazards addressed | Typical cost | Time to deploy | Key tradeoffs |
|---|---|---|---|---|---|
| Full lead service line replacement | pipe | Lead | $10,000–$15,000 per service line | 5–10 yrs | Permanently removes buried lead pipes, but does not remove indoor lead solder/brass fixtures and requires property-owner consent and street excavation. |
| Corrosion control treatment (orthophosphate / pH) | plant | Lead, Copper | $1–$5 per person/yr (est.) | 1–2 yrs | Coats pipes to reduce leaching quickly, but leaves lead pipes in the ground and adds phosphorus to wastewater. |
| Granular Activated Carbon (GAC) plant | plant | PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5) | $1,000–$4,500 per person capex | 3–5 yrs | EPA Best Available Technology for PFAS and DBP precursors, but does not remove nitrate, arsenic, radium, or manganese; spent media requires reactivation or disposal. |
| Anion exchange treatment | plant | PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Nitrate (as N), Arsenic | $1,500–$3,500 per person capex | 3–5 yrs | Removes PFAS, nitrate, and arsenic in a compact footprint, but generates concentrated brine/resin waste requiring regulated disposal. |
| Radium removal (HMO media or cation softening) | plant | Combined Radium (226 + 228), Gross Alpha Particle Activity, Manganese | $1,000–$3,000 per person capex | 2–4 yrs | Removes natural radium and alpha emitters from groundwater wells, but generates radioactive backwash residuals and (for salt softening) adds sodium/chloride. |
| Oxidation and biological/gravity filtration | plant | Manganese, Arsenic | $1,500–$2,500 per person capex | 2–4 yrs | Removes iron, manganese, and co-precipitated arsenic without adding sodium, but does not remove PFAS, nitrate, or radium. |
| Centralized Reverse Osmosis (RO) plant | plant | PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Nitrate (as N), Arsenic, Combined Radium (226 + 228), Gross Alpha Particle Activity, Manganese, Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5) | $2,500–$5,000 per person capex (est.) | 4–7 yrs | Broad-spectrum removal of nearly all dissolved contaminants, but energy-intensive and rejects 15–25% of inflow as concentrated brine that inland utilities must dispose of carefully. |
| Watershed, recharge & source protection | source | Nitrate (as N) | $50–$300 per person over 10 yrs (est.) | 5–15 yrs | Cuts upstream pollution before treatment is needed, but takes years to decades to improve deep aquifers and requires multi-agency coordination. |
| Under-sink Reverse Osmosis (NSF/ANSI 58) | home (POU) | Lead, Copper, PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Manganese, Arsenic, Combined Radium (226 + 228), Gross Alpha Particle Activity, Nitrate (as N), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5) | $300–$800 per home upfront (+$100–$200/yr) | <1 yr | Immediate point-of-use drinking/cooking protection, but shifts maintenance cost onto households (leaving out renters) and wastes reject water. |
| Certified carbon filter (NSF/ANSI 53) | home (POU) | Lead, PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5) | $50–$250 per home upfront (+$60–$150/yr) | <1 yr | Affordable interim tap protection for lead and PFAS when certified to NSF/ANSI 53, but does not remove nitrate, arsenic, or radium and fails if cartridges are not replaced on schedule. |

## Real Nebraska project anchors

Notice how per-person cost rises sharply as city size drops: small and mid-size groundwater cities pay far more per resident than Omaha (M.U.D.)'s regional plant.

| City | Project | Total cost | Cost per resident | Target | Status | Funding |
|---|---|---|---|---|---|---|
| Lincoln | Lincoln Water System — Water 2.0 Missouri River Second Water Source | $1,300M–$1,400M | $4,392–4,730/person | 2035 | design | City of Lincoln water revenue bonds, $36M federal ARPA grant (98th St transmission phase) & NE DWSRF |
| Omaha (M.U.D.) | Omaha Metropolitan Utilities District (M.U.D.) — Detect. Correct. Protect. LSLR Program | $160M | $242/person | 2035 | under_construction | Nebraska Drinking Water SRF / BIL LSLR allotments ($60M state priority request block) & M.U.D. capital |
| Hastings, NE | Hastings Utilities — Aquifer Storage & Restoration (ASR) Nitrate/Uranium Project | $46M | $1,845/person | 2025 | operating | Nebraska DWSRF, NDEE grants & Hastings Utilities revenue bonds |

## City gap-to-fix plans

Matched automatically from each city's failing legal or health-bar readings in `data/cities/*.toml`.

### Grand Island (51,478 people)

- **Open health/legal gaps (3):** Lead, PFOS (PFAS), PFHxS (PFAS)
- **Anchored capital projects in this dataset:** none yet.
- **Municipal fixes for remaining gaps:** Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Hastings, NE (24,927 people)

- **Open health/legal gaps (3):** Lead, PFOS (PFAS), Nitrate (as N)
- **Current/planned projects:** Hastings Utilities — Aquifer Storage & Restoration (ASR) Nitrate/Uranium Project ($46M, 2025)
- **Closed by those projects:** PFOS (PFAS), Nitrate (as N)
- **Still open after those projects:** Lead
- **Municipal fixes for remaining gaps:** Full lead service line replacement; Corrosion control treatment (orthophosphate / pH)
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Lincoln (296,000 people)

- **Open health/legal gaps (1):** Lead
- **Current/planned projects:** Lincoln Water System — Water 2.0 Missouri River Second Water Source ($1,300M–$1,400M, 2035)
- **Closed by those projects:** none
- **Still open after those projects:** Lead
- **Municipal fixes for remaining gaps:** Full lead service line replacement; Corrosion control treatment (orthophosphate / pH)
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### North Platte (25,000 people)

- **Open health/legal gaps (2):** Lead, PFOS (PFAS)
- **Anchored capital projects in this dataset:** none yet.
- **Municipal fixes for remaining gaps:** Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Omaha (M.U.D.) (660,000 people)

- **Open health/legal gaps (1):** Lead
- **Current/planned projects:** Omaha Metropolitan Utilities District (M.U.D.) — Detect. Correct. Protect. LSLR Program ($160M, 2035)
- **Closed by those projects:** Lead
- **Still open after those projects:** none
- **Municipal fixes for remaining gaps:** Full lead service line replacement; Corrosion control treatment (orthophosphate / pH)
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

## Notes and sources

**Full lead service line replacement** (`lead_line_replacement`)
  - Tradeoffs: Permanently removes buried lead pipes, but does not remove indoor lead solder/brass fixtures and requires property-owner consent and street excavation.
  - [source](https://www.epa.gov/ground-water-and-drinking-water/lead-and-copper-rule-improvements)

**Corrosion control treatment (orthophosphate / pH)** (`corrosion_control`)
  - Tradeoffs: Coats pipes to reduce leaching quickly, but leaves lead pipes in the ground and adds phosphorus to wastewater.
  - [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Granular Activated Carbon (GAC) plant** (`gac_filtration`)
  - Tradeoffs: EPA Best Available Technology for PFAS and DBP precursors, but does not remove nitrate, arsenic, radium, or manganese; spent media requires reactivation or disposal.
  - [source](https://www.epa.gov/system/files/documents/2024-04/pfas-npdwr_fact-sheet_treatment_4.8.24.pdf)

**Anion exchange treatment** (`anion_ion_exchange`)
  - Tradeoffs: Removes PFAS, nitrate, and arsenic in a compact footprint, but generates concentrated brine/resin waste requiring regulated disposal.
  - [source](https://www.epa.gov/system/files/documents/2024-04/pfas-npdwr_fact-sheet_treatment_4.8.24.pdf)

**Radium removal (HMO media or cation softening)** (`radium_softening_hmo`)
  - Tradeoffs: Removes natural radium and alpha emitters from groundwater wells, but generates radioactive backwash residuals and (for salt softening) adds sodium/chloride.
  - [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Oxidation and biological/gravity filtration** (`iron_manganese_biofiltration`)
  - Tradeoffs: Removes iron, manganese, and co-precipitated arsenic without adding sodium, but does not remove PFAS, nitrate, or radium.
  - [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Centralized Reverse Osmosis (RO) plant** (`centralized_ro`)
  - Tradeoffs: Broad-spectrum removal of nearly all dissolved contaminants, but energy-intensive and rejects 15–25% of inflow as concentrated brine that inland utilities must dispose of carefully.
  - [source](https://www.epa.gov/system/files/documents/2024-04/pfas-npdwr_fact-sheet_treatment_4.8.24.pdf)

**Watershed, recharge & source protection** (`source_protection`)
  - Tradeoffs: Cuts upstream pollution before treatment is needed, but takes years to decades to improve deep aquifers and requires multi-agency coordination.
  - [source](https://www.epa.gov/sourcewaterprotection)

**Under-sink Reverse Osmosis (NSF/ANSI 58)** (`pou_reverse_osmosis`)
  - Tradeoffs: Immediate point-of-use drinking/cooking protection, but shifts maintenance cost onto households (leaving out renters) and wastes reject water.
  - [source](https://www.epa.gov/water-research/point-use-and-point-entry-treatment-drinking-water)

**Certified carbon filter (NSF/ANSI 53)** (`pou_nsf53_carbon`)
  - Tradeoffs: Affordable interim tap protection for lead and PFAS when certified to NSF/ANSI 53, but does not remove nitrate, arsenic, or radium and fails if cartridges are not replaced on schedule.
  - [source](https://www.epa.gov/water-research/point-use-and-point-entry-treatment-drinking-water)

**Lincoln Water System — Water 2.0 Missouri River Second Water Source** (`lincoln_water_2_0_second_source`)
  - Generational drought-resiliency program building a secondary Missouri River supply to supplement Lincoln's single-point Platte River wellfield near Ashland.
  - Funding: City of Lincoln water revenue bonds, $36M federal ARPA grant (98th St transmission phase) & NE DWSRF. [source](https://www.lincoln.ne.gov/)

**Omaha Metropolitan Utilities District (M.U.D.) — Detect. Correct. Protect. LSLR Program** (`omaha_mud_lslr_program`)
  - $160M full lead and galvanized service line replacement program addressing Omaha's 12.3 ppb 90th-percentile tap lead before 2035.
  - Funding: Nebraska Drinking Water SRF / BIL LSLR allotments ($60M state priority request block) & M.U.D. capital. [source](https://www.mudomaha.com/)

**Hastings Utilities — Aquifer Storage & Restoration (ASR) Nitrate/Uranium Project** (`hastings_nitrate_asr_project`)
  - $46M Aquifer Storage and Restoration plant tackling agricultural nitrate and mobilized uranium—saving ~$30M vs. a $76M+ conventional treatment plant.
  - Funding: Nebraska DWSRF, NDEE grants & Hastings Utilities revenue bonds. [source](https://www.hastingsutilities.com/)
