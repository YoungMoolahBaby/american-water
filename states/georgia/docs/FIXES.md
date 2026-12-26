# Georgia drinking water: fixes, tradeoffs and costs

Written by `cargo run -- report` from `data/fixes.toml`, `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

No single treatment plant or pipe program removes every hazard. This page maps each intervention to the contaminants it actually removes, anchors costs to real Georgia capital projects, and checks what each city's current projects close — and leave behind.

**10 fixes cataloged, 3 real Georgia projects anchored, 5 cities analyzed.**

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

## Real Georgia project anchors

Notice how per-person cost rises sharply as city size drops: small and mid-size groundwater cities pay far more per resident than Atlanta's regional plant.

| City | Project | Total cost | Cost per resident | Target | Status | Funding |
|---|---|---|---|---|---|---|
| Atlanta | Atlanta DWM — Bellwood Quarry Raw Water Tunnel & Hemphill Supply Program | $320M | $294/person | 2021 | operating | Atlanta Department of Watershed Management municipal water revenue bonds & GEFA loans |
| Columbus, GA | Columbus Water Works — North Columbus & Fort Benning PFAS GAC Treatment Upgrades | $100M–$200M | $437–873/person | 2029 | design | Columbus Water Works revenue bonds, GEFA SRF & PFAS manufacturer settlements |
| Savannah | City of Savannah — Industrial & Domestic (I&D) Water Treatment Plant Expansion | $146M | $864/person | 2028 | under_construction | State of Georgia $146M regional coastal water allocation & Savannah utility bonds |

## City gap-to-fix plans

Matched automatically from each city's failing legal or health-bar readings in `data/cities/*.toml`.

### Atlanta (1,089,893 people)

- **Open health/legal gaps (1):** Lead
- **Current/planned projects:** Atlanta DWM — Bellwood Quarry Raw Water Tunnel & Hemphill Supply Program ($320M, 2021)
- **Closed by those projects:** none
- **Still open after those projects:** Lead
- **Municipal fixes for remaining gaps:** Full lead service line replacement; Corrosion control treatment (orthophosphate / pH)
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Augusta (Richmond County) (204,000 people)

- **Open health/legal gaps (4):** Lead, PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Anchored capital projects in this dataset:** none yet.
- **Municipal fixes for remaining gaps:** Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Columbus, GA (229,000 people)

- **Open health/legal gaps (3):** Lead, PFOA (PFAS), PFOS (PFAS)
- **Current/planned projects:** Columbus Water Works — North Columbus & Fort Benning PFAS GAC Treatment Upgrades ($100M–$200M, 2029)
- **Closed by those projects:** PFOA (PFAS), PFOS (PFAS)
- **Still open after those projects:** Lead
- **Municipal fixes for remaining gaps:** Full lead service line replacement; Corrosion control treatment (orthophosphate / pH)
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Gwinnett County (Metro Atlanta) (975,000 people)

- **Open health/legal gaps (0):** none
- **Anchored capital projects in this dataset:** none yet.

### Savannah (168,958 people)

- **Open health/legal gaps (1):** Lead
- **Current/planned projects:** City of Savannah — Industrial & Domestic (I&D) Water Treatment Plant Expansion ($146M, 2028)
- **Closed by those projects:** none
- **Still open after those projects:** Lead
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

**Atlanta DWM — Bellwood Quarry Raw Water Tunnel & Hemphill Supply Program** (`atlanta_water_supply_program`)
  - $320M five-mile raw water conveyance tunnel linking the Chattahoochee River, Hemphill WTP, and a 2.4-billion-gallon quarry reservoir — expanding emergency reserve from 3 days to >30 days (inside Atlanta's $2B 20-year water/sewer modernization plan).
  - Funding: Atlanta Department of Watershed Management municipal water revenue bonds & GEFA loans. [source](https://www.atlantawatershed.org/)

**Columbus Water Works — North Columbus & Fort Benning PFAS GAC Treatment Upgrades** (`columbus_pfas_gac_upgrades`)
  - Multi-phase GAC treatment upgrades estimated at $100M for the North Columbus Water Resources Facility and $100M for the Fort Benning WTP to meet EPA's 2029 4.0 ppt PFAS MCLs.
  - Funding: Columbus Water Works revenue bonds, GEFA SRF & PFAS manufacturer settlements. [source](https://www.cwwga.org/)

**City of Savannah — Industrial & Domestic (I&D) Water Treatment Plant Expansion** (`savannah_id_wtp_expansion`)
  - $146M state-backed expansion of Savannah's surface-water I&D treatment plant and transmission mains to ease pumping stress on the saltwater-threatened Upper Floridan Aquifer.
  - Funding: State of Georgia $146M regional coastal water allocation & Savannah utility bonds. [source](https://www.savannahga.gov/)
