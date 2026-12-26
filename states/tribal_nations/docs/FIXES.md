# Tribal Nations (Indian Country) drinking water: fixes, tradeoffs and costs

Written by `cargo run -- report` from `data/fixes.toml`, `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

No single treatment plant or pipe program removes every hazard. This page maps each intervention to the contaminants it actually removes, anchors costs to real Tribal Nations (Indian Country) capital projects, and checks what each city's current projects close — and leave behind.

**10 fixes cataloged, 2 real Tribal Nations (Indian Country) projects anchored, 8 cities analyzed.**

## Fix catalog

| Fix | Scale | Hazards addressed | Typical cost | Time to deploy | Key tradeoffs |
|---|---|---|---|---|---|
| Full lead service line & premise-plumbing remediation | pipe | Lead | $10,000–$15,000 per service line | 5–10 yrs | Permanently removes buried lead/GRR pipes in older BIA/housing-authority networks (such as Warm Springs 14.0 ppb and Standing Rock 6.27 ppb), but requires 100%-grant Tribal LSLR set-asides. |
| Corrosion control treatment (orthophosphate / pH) | plant | Lead, Copper | $1–$5 per person/yr (est.) | 1–2 yrs | Rapidly stabilizes corrosive water to lower tap lead at Warm Springs and Standing Rock, but requires certified operators and uninterrupted chemical delivery. |
| Granular Activated Carbon (GAC) plant | plant | PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5) | $1,000–$4,500 per person capex | 3–5 yrs | EPA Best Available Technology for PFAS (Mashantucket, Pala, Fort Washakie) and DBP precursors (Navajo Window Rock 84.4 ppb TTHM), but small rural utilities struggle with ongoing media replacement O&M. |
| Anion exchange & adsorptive media (arsenic, nitrate & PFAS) | plant | PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Nitrate (as N), Arsenic | $1,500–$3,500 per person capex | 3–5 yrs | Compact wellhead treatment for Hopi arsenic (18–60.8 ppb), Pala nitrate (12.5 ppm) + PFOA, and Fort Washakie PFOA, though brine/media disposal and O&M funding remain persistent hurdles. |
| Radium & uranium removal (HMO media or ion exchange) | plant | Combined Radium (226 + 228), Gross Alpha Particle Activity, Manganese | $1,000–$3,000 per person capex | 2–4 yrs | Removes natural radionuclides and legacy uranium-belt alpha emitters from Southwest groundwater wells, generating regulated radiological residuals. |
| Oxidation and adsorptive / gravity filtration | plant | Manganese, Arsenic | $1,500–$2,500 per person capex | 2–4 yrs | Co-precipitates arsenic and manganese in remote groundwater systems with simpler chemical handling than membranes, but does not remove nitrate or PFAS. |
| Centralized Reverse Osmosis (RO) & regional waterlines | plant | PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Nitrate (as N), Arsenic, Combined Radium (226 + 228), Gross Alpha Particle Activity, Manganese, Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5) | $2,500–$5,000 per person capex (est.) | 4–7 yrs | Broad-spectrum removal of co-occurring arsenic, nitrate, uranium, and salinity on desert reservations, though rejecting 15–25% of scarce arid inflow as brine. |
| Tribal water-rights settlement pipelines & source protection | source | Nitrate (as N) | $50–$300 per person over 10 yrs (est.) | 5–15 yrs | Regional surface-water pipelines (such as the Navajo-Gallup Water Supply Project) replace contaminated local wells and connect unpiped homes, but take decades of Congressional appropriations. |
| Under-sink Reverse Osmosis (NSF/ANSI 58) | home (POU) | Lead, Copper, PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Manganese, Arsenic, Combined Radium (226 + 228), Gross Alpha Particle Activity, Nitrate (as N), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5) | $300–$800 per home upfront (+$100–$200/yr) | <1 yr | Critical interim drinking/cooking protection for arsenic (Hopi), nitrate (Pala), and lead (Warm Springs), but requires Tribal/IHS-funded cartridge swaps and does not help unpiped homes. |
| Certified carbon filter (NSF/ANSI 53) | home (POU) | Lead, PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5) | $50–$250 per home upfront (+$60–$150/yr) | <1 yr | Affordable interim tap protection for lead, PFOA, and TTHMs, but does NOT remove arsenic or nitrate (requiring RO or anion exchange). |

## Real Tribal Nations (Indian Country) project anchors

Notice how per-person cost rises sharply as city size drops: small and mid-size groundwater cities pay far more per resident than Navajo Nation (Window Rock)'s regional plant.

| City | Project | Total cost | Cost per resident | Target | Status | Funding |
|---|---|---|---|---|---|---|
| Navajo Nation — Shiprock / Farmington Rural (NTUA) | Navajo-Gallup Water Supply Project (Bureau of Reclamation / NTUA) | $1,350M–$1,900M | $88,623–124,729/person | 2029 | under_construction | Congressional San Juan River Basin Water Rights Settlement (P.L. 111-11) & IIJA |
| Hopi Tribe — Polacca (AZ) | Hopi Arsenic Mitigation Project (HAMP — EPA / IHS / BIA) | $25M | $6,427/person | 2027 | under_construction | Federal EPA DWIG-TSA, IHS Sanitation Facilities Construction & BIA grants |

## City gap-to-fix plans

Matched automatically from each city's failing legal or health-bar readings in `data/cities/*.toml`.

### Wind River Reservation — Fort Washakie (WY) (2,620 people)

- **Open health/legal gaps (2):** Lead, PFOA (PFAS)
- **Anchored capital projects in this dataset:** none yet.
- **Municipal fixes for remaining gaps:** Full lead service line & premise-plumbing remediation; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange & adsorptive media (arsenic, nitrate & PFAS); Centralized Reverse Osmosis (RO) & regional waterlines
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Hopi Tribe — Polacca (AZ) (3,890 people)

- **Open health/legal gaps (2):** Lead, Arsenic
- **Current/planned projects:** Hopi Arsenic Mitigation Project (HAMP — EPA / IHS / BIA) ($25M, 2027)
- **Closed by those projects:** Arsenic
- **Still open after those projects:** Lead
- **Municipal fixes for remaining gaps:** Full lead service line & premise-plumbing remediation; Corrosion control treatment (orthophosphate / pH)
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Mashantucket Pequot Tribal Nation (CT) (22,171 people)

- **Open health/legal gaps (2):** Lead, PFOA (PFAS)
- **Anchored capital projects in this dataset:** none yet.
- **Municipal fixes for remaining gaps:** Full lead service line & premise-plumbing remediation; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange & adsorptive media (arsenic, nitrate & PFAS); Centralized Reverse Osmosis (RO) & regional waterlines
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Navajo Nation — Shiprock / Farmington Rural (NTUA) (15,233 people)

- **Open health/legal gaps (1):** Lead
- **Current/planned projects:** Navajo-Gallup Water Supply Project (Bureau of Reclamation / NTUA) ($1,350M–$1,900M, 2029)
- **Closed by those projects:** none
- **Still open after those projects:** Lead
- **Municipal fixes for remaining gaps:** Full lead service line & premise-plumbing remediation; Corrosion control treatment (orthophosphate / pH)
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Navajo Nation — Window Rock / Fort Defiance (NTUA) (12,869 people)

- **Open health/legal gaps (2):** Lead, Total Trihalomethanes (TTHM)
- **Anchored capital projects in this dataset:** none yet.
- **Municipal fixes for remaining gaps:** Full lead service line & premise-plumbing remediation; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Centralized Reverse Osmosis (RO) & regional waterlines
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Pala Band of Mission Indians — Pala North (CA) (14,280 people)

- **Open health/legal gaps (3):** Lead, Nitrate (as N), PFOA (PFAS)
- **Anchored capital projects in this dataset:** none yet.
- **Municipal fixes for remaining gaps:** Full lead service line & premise-plumbing remediation; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange & adsorptive media (arsenic, nitrate & PFAS); Centralized Reverse Osmosis (RO) & regional waterlines; Tribal water-rights settlement pipelines & source protection
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Standing Rock Sioux Tribe — Standing Rock RWS (ND/SD) (6,839 people)

- **Open health/legal gaps (1):** Lead
- **Anchored capital projects in this dataset:** none yet.
- **Municipal fixes for remaining gaps:** Full lead service line & premise-plumbing remediation; Corrosion control treatment (orthophosphate / pH)
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Warm Springs Reservation — Warm Springs WTP (OR) (3,800 people)

- **Open health/legal gaps (1):** Lead
- **Anchored capital projects in this dataset:** none yet.
- **Municipal fixes for remaining gaps:** Full lead service line & premise-plumbing remediation; Corrosion control treatment (orthophosphate / pH)
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

## Notes and sources

**Full lead service line & premise-plumbing remediation** (`lead_line_replacement`)
  - Tradeoffs: Permanently removes buried lead/GRR pipes in older BIA/housing-authority networks (such as Warm Springs 14.0 ppb and Standing Rock 6.27 ppb), but requires 100%-grant Tribal LSLR set-asides.
  - [source](https://www.epa.gov/ground-water-and-drinking-water/lead-and-copper-rule-improvements)

**Corrosion control treatment (orthophosphate / pH)** (`corrosion_control`)
  - Tradeoffs: Rapidly stabilizes corrosive water to lower tap lead at Warm Springs and Standing Rock, but requires certified operators and uninterrupted chemical delivery.
  - [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Granular Activated Carbon (GAC) plant** (`gac_filtration`)
  - Tradeoffs: EPA Best Available Technology for PFAS (Mashantucket, Pala, Fort Washakie) and DBP precursors (Navajo Window Rock 84.4 ppb TTHM), but small rural utilities struggle with ongoing media replacement O&M.
  - [source](https://www.epa.gov/system/files/documents/2024-04/pfas-npdwr_fact-sheet_treatment_4.8.24.pdf)

**Anion exchange & adsorptive media (arsenic, nitrate & PFAS)** (`anion_ion_exchange`)
  - Tradeoffs: Compact wellhead treatment for Hopi arsenic (18–60.8 ppb), Pala nitrate (12.5 ppm) + PFOA, and Fort Washakie PFOA, though brine/media disposal and O&M funding remain persistent hurdles.
  - [source](https://www.epa.gov/system/files/documents/2024-04/pfas-npdwr_fact-sheet_treatment_4.8.24.pdf)

**Radium & uranium removal (HMO media or ion exchange)** (`radium_softening_hmo`)
  - Tradeoffs: Removes natural radionuclides and legacy uranium-belt alpha emitters from Southwest groundwater wells, generating regulated radiological residuals.
  - [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Oxidation and adsorptive / gravity filtration** (`iron_manganese_biofiltration`)
  - Tradeoffs: Co-precipitates arsenic and manganese in remote groundwater systems with simpler chemical handling than membranes, but does not remove nitrate or PFAS.
  - [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Centralized Reverse Osmosis (RO) & regional waterlines** (`centralized_ro`)
  - Tradeoffs: Broad-spectrum removal of co-occurring arsenic, nitrate, uranium, and salinity on desert reservations, though rejecting 15–25% of scarce arid inflow as brine.
  - [source](https://www.epa.gov/system/files/documents/2024-04/pfas-npdwr_fact-sheet_treatment_4.8.24.pdf)

**Tribal water-rights settlement pipelines & source protection** (`source_protection`)
  - Tradeoffs: Regional surface-water pipelines (such as the Navajo-Gallup Water Supply Project) replace contaminated local wells and connect unpiped homes, but take decades of Congressional appropriations.
  - [source](https://www.epa.gov/sourcewaterprotection)

**Under-sink Reverse Osmosis (NSF/ANSI 58)** (`pou_reverse_osmosis`)
  - Tradeoffs: Critical interim drinking/cooking protection for arsenic (Hopi), nitrate (Pala), and lead (Warm Springs), but requires Tribal/IHS-funded cartridge swaps and does not help unpiped homes.
  - [source](https://www.epa.gov/water-research/point-use-and-point-entry-treatment-drinking-water)

**Certified carbon filter (NSF/ANSI 53)** (`pou_nsf53_carbon`)
  - Tradeoffs: Affordable interim tap protection for lead, PFOA, and TTHMs, but does NOT remove arsenic or nitrate (requiring RO or anion exchange).
  - [source](https://www.epa.gov/water-research/point-use-and-point-entry-treatment-drinking-water)

**Navajo-Gallup Water Supply Project (Bureau of Reclamation / NTUA)** (`navajo_gallup_water_supply`)
  - 300-mile regional surface-water pipeline delivering San Juan River water to ~250,000 future residents across 43 Navajo chapters, Jicarilla Apache Nation, and Gallup, NM.
  - Funding: Congressional San Juan River Basin Water Rights Settlement (P.L. 111-11) & IIJA. [source](https://www.usbr.gov/uc/progact/navajo-gallup/)

**Hopi Arsenic Mitigation Project (HAMP — EPA / IHS / BIA)** (`hopi_arsenic_mitigation_project`)
  - Multi-phase new wells, pipelines, and treatment infrastructure to end chronic >10 ppb arsenic MCL exceedances across Hopi villages including Polacca.
  - Funding: Federal EPA DWIG-TSA, IHS Sanitation Facilities Construction & BIA grants. [source](https://www.epa.gov/tribal/drinking-water-grants-tribes)
