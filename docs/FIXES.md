# Minnesota drinking water: fixes, tradeoffs and costs

Written by `cargo run -- report` from `data/fixes.toml`, `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

No single treatment plant or pipe program removes every hazard. This page maps each intervention to the contaminants it actually removes, anchors costs to real Minnesota capital projects, and checks what each city's current projects close — and leave behind.

**11 fixes cataloged, 20 real Minnesota projects anchored, 16 cities analyzed.**

## Fix catalog

| Fix | Scale | Hazards addressed | Typical cost | Time to deploy | Key tradeoffs |
|---|---|---|---|---|---|
| Full lead service line replacement | pipe | Lead | $10,000–$15,000 per service line | 5–10 yrs | Permanently removes the buried lead pipe, but does not remove lead solder or brass fixtures inside homes and requires property-owner consent and excavation. |
| Corrosion control treatment (orthophosphate / pH) | plant | Lead, Copper | $1–$5 per person/yr (est.) | 1–2 yrs | Coats pipes to cut leaching quickly, but does not remove lead pipes and cannot guarantee zero lead at every tap; orthophosphate adds phosphorus to wastewater. |
| Granular Activated Carbon (GAC) plant | plant | PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5), Anatoxin-a (algal toxin) | $1,000–$4,500 per person capex | 3–5 yrs | Removes PFAS, algal toxins and disinfection-byproduct precursors, but does not remove nitrate, arsenic, radium, manganese or sodium; spent carbon must be reactivated or disposed of. |
| Anion exchange treatment | plant | PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Nitrate (as nitrogen), Arsenic | $1,500–$3,500 per person capex | 3–5 yrs | Removes nitrate, PFAS and arsenate in a smaller footprint than GAC, but creates concentrated brine/resin waste that landlocked Minnesota utilities must haul or manage carefully; does not remove radium or manganese. |
| Radium removal (HMO media or cation softening) | plant | Radium-226 & 228 (combined), Gross Alpha (radioactive), Manganese | $1,000–$3,000 per person capex | 2–4 yrs | Strips natural radium and alpha emitters from deep bedrock wells, but salt-based softening adds sodium and chloride, and radioactive filter backwash requires regulated disposal. |
| Oxidation and biological/gravity filtration | plant | Manganese, Arsenic | $1,500–$2,500 per person capex | 2–4 yrs | Removes iron, manganese and co-precipitated arsenic without adding sodium, but does not remove PFAS, nitrate or radium. |
| Surface-water plant upgrade with ozonation | plant | Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5), Anatoxin-a (algal toxin) | $500–$1,200 per person capex | 4–7 yrs | Destroys algal toxins and cuts chlorine disinfection byproducts at large scale, but does not remove PFAS, dissolved salts, or lead leached from service lines. |
| Centralized Reverse Osmosis (RO) plant | plant | PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Nitrate (as nitrogen), Arsenic, Radium-226 & 228 (combined), Gross Alpha (radioactive), Manganese, Sodium, Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5) | $2,500–$5,000 per person capex (est.) | 4–7 yrs | Removes nearly every dissolved contaminant including sodium, but uses heavy electricity, rejects 15–25% of water as salty brine with no ocean outfall in Minnesota, and needs remineralization so pipes do not corrode. |
| Watershed & salt/fertilizer source protection | source | Nitrate (as nitrogen), Sodium, Anatoxin-a (algal toxin) | $50–$300 per person over 10 yrs (est.) | 5–15 yrs | Stops nitrate, road salt and nutrient runoff before treatment is needed, but takes years to show up in deep aquifers and requires multi-agency and farm/road-salt coordination. |
| Under-sink Reverse Osmosis (NSF/ANSI 58) | home (POU) | Lead, Copper, PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Manganese, Arsenic, Radium-226 & 228 (combined), Gross Alpha (radioactive), Nitrate (as nitrogen), Sodium, Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5), Anatoxin-a (algal toxin) | $300–$800 per home upfront (+$100–$200/yr) | <1 yr | Protects drinking and cooking water at one tap immediately at a fraction of plant cost, but shifts upkeep onto residents (neglected filters fail, renters get left out), wastes reject water, and does not kill bacteria. |
| Certified carbon filter (NSF/ANSI 53) | home (POU) | Lead, PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Total Trihalomethanes (TTHM), Haloacetic Acids (HAA5) | $50–$250 per home upfront (+$60–$150/yr) | <1 yr | Low-cost, immediate reduction for lead and PFAS at one faucet or pitcher when NSF/ANSI 53 certified, but does not remove nitrate, arsenic, radium, manganese or sodium and fails if cartridges are not swapped on time. |

## Real Minnesota project anchors

Notice how per-person cost rises sharply as city size drops: small and mid-size groundwater cities pay far more per resident than St. Paul's regional plant.

| City | Project | Total cost | Cost per resident | Target | Status | Funding |
|---|---|---|---|---|---|---|
| St. Paul | New McCarrons Water Treatment Plant (ozonation & clarifiers) | $250M | $556/person | 2025 | online (fall 2025) | SPRWS capital financing and water rates |
| St. Paul | Lead Free SPRWS (remaining lead service lines) | $250M | $556/person | 2033 | underway (~4,500 replaced; 2,249 planned in 2026) | State PFA grants ($35M in 2026) plus federal IIJA; additional state funding needed to finish |
| Woodbury | Permanent 32 MGD PFAS treatment plant & well pipelines | $300M–$400M | $3,630–4,840/person | 2028 | under construction (first half 2028) | Primarily State of Minnesota 3M PFAS settlement funds |
| Hastings | Three decentralized PFAS & nitrate treatment plants (Central, East, West) | $68.9M | $2,967/person | 2029 | Central plant under construction | 3M settlement, $17.5M 2026 state bonding, $3.2M MPCA grant, state PFA grants/loans, city rates |
| Lino Lakes | First Drinking Water Treatment Plant (8.6 MGD iron & manganese) | $32.5M–$34M | $1,747–1,827/person | 2026 | nearing completion (fall 2026) | Minnesota Public Facilities Authority financing ($32.5M) and city utility funds |
| Inver Grove Heights | Water Treatment Plant Rehabilitation (Greensand Plus/anthracite filter media) | $4.79M | $140/person | 2026 | completed (May 2026; MDH cleared Sept 2026) | $2.5M ARPA, $2.17M PFA Drinking Water Revolving Fund loan, $128k city water capital fund |
| South St. Paul | Well No. 3 Water Treatment Plant (radium, iron & manganese) | $9.99M | $483/person | 2025 | funded & built (PFA loan closed Oct 2023) | $9.99M PFA Drinking Water Revolving Fund 20-year loan (2.301%) |
| South St. Paul | Citywide Lead Service Line Replacement (Phase 1) | $3.48M | $168/person | 2026 | underway (737 lead lines cut to 473 by Dec 2026) | 100% PFA Lead Service Line Replacement grant ($3.48M awarded June 2026) |
| Coon Rapids | 2026 Lead Service Line Replacement | $0.65M–$1.6M | $10–25/person | 2026 | 2026 PFA IUP approved ($650k cap of $1.6M request) | State/federal PFA Lead Service Line Replacement program (IUP Fundable-B) |
| Cottage Grove | Low Zone Permanent PFAS Water Treatment Plant (GAC & Well #13) | $41M–$42M | $938–961/person | 2025 | operational (June 2025) | 100% State of Minnesota 3M PFAS settlement grant |
| Cottage Grove | Intermediate Zone Permanent PFAS Water Treatment Plant (Anion Exchange) | $101.6M | $2,326/person | 2028 | under construction (operational 2028) | 100% State of Minnesota 3M PFAS settlement grant ($101,610,295) |
| Oakdale | Hadley Avenue PFAS Water Treatment Facility (2,400 gpm GAC) | $2.5M | $83/person | 2006 | operational (since 2006; ongoing 3M settlement upgrades) | 3M initial construction funding (~$2.5M) plus State 3M settlement planning/upgrades |
| Stillwater | Proposed Decentralized PFAS Treatment Plants (up to 3 plants & mains) | $40M | $1,942/person | 2029 | proposed ($33M state bonding requested in SF 1010) | Requested $33M state bonding grant (SF 1010) plus local/federal funds (outside 3M priority grants) |
| Stillwater | Galvanized & Lead Service Line Replacement (Contract Stillwater_LSLR_01) | $1.26M | $61/person | 2026 | funded (PFA grant awarded Aug 12, 2025) | 100% PFA Lead Service Line Replacement grant ($1,259,186) |
| Apple Valley | Centralized Membrane / RO Water Treatment Plant Overhaul (20–24 MGD) | $100M–$106M | $1,810–1,919/person | 2029 | planned ($9.1M May 2026 state bonding vs. $40M requested) | $9.1M May 2026 state bonding grant, local water rates/debt, national PFAS settlements (outside East Metro 3M settlement) |
| Brooklyn Park | Centralized PFAS Treatment & Softening Plant Upgrade | $50M–$80M | $598–958/person | 2029 | pilot study & engineering underway | Local water rates/debt, national PFAS settlements, and state/federal grants (outside East Metro 3M settlement) |
| Burnsville | Burnsville-Savage 1976 Water Treatment Plant Modernization | $8.55M | $131/person | 2028 | funded ($2.75M May 2026 state bonding approved) | $2.75M May 2026 state bonding grant plus joint Burnsville-Savage utility capital funds |
| Lake Elmo | 3M Settlement Drinking Water Capital Plan (Well Filtration, Mains & Woodbury Interconnect) | $31.85M | $2,084/person | 2028 | underway (Well #2 filtration, mains & interconnect phased) | 100% State of Minnesota 3M PFAS settlement grants ($31.85M capital out of $40.23M 20-yr plan) |
| Minneapolis | 2026 Lead Service Line Replacement (Green Zones & Streets Year 3) | $21.38M | $50/person | 2026 | 2026 PFA IUP approved ($21.38M cap vs. 38,473 known lead lines) | 100% PFA Lead Service Line Replacement grants (state/federal IIJA); hundreds of millions more needed by 2033 |
| Minneapolis | Columbia Heights Ultrafiltration Membrane Plant (78 MGD) | $56M | $132/person | 2006 | operational (core 78 MGD Mississippi River membrane plant) | Minneapolis Water Works capital financing and water rates |

## City gap-to-fix plans

Matched automatically from each city's failing legal or health-bar readings in `data/cities/*.toml`.

### Apple Valley (55,248 people)

- **Open health/legal gaps (6):** Lead, PFOA (PFAS), PFOS (PFAS), Radium-226 & 228 (combined), Gross Alpha (radioactive), Sodium
- **Current/planned projects:** Centralized Membrane / RO Water Treatment Plant Overhaul (20–24 MGD) ($100M–$106M, 2029)
- **Closed by those projects:** PFOA (PFAS), PFOS (PFAS), Radium-226 & 228 (combined), Gross Alpha (radioactive), Sodium
- **Still open after those projects:** Lead
- **Municipal fixes for remaining gaps:** Full lead service line replacement; Corrosion control treatment (orthophosphate / pH)
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Brooklyn Park (83,543 people)

- **Open health/legal gaps (6):** Lead, PFOA (PFAS), PFOS (PFAS), Radium-226 & 228 (combined), Gross Alpha (radioactive), Sodium
- **Current/planned projects:** Centralized PFAS Treatment & Softening Plant Upgrade ($50M–$80M, 2029)
- **Closed by those projects:** PFOA (PFAS), PFOS (PFAS)
- **Still open after those projects:** Lead, Radium-226 & 228 (combined), Gross Alpha (radioactive), Sodium
- **Municipal fixes for remaining gaps:** Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Radium removal (HMO media or cation softening); Centralized Reverse Osmosis (RO) plant; Watershed & salt/fertilizer source protection
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Burnsville (65,244 people)

- **Open health/legal gaps (5):** Lead, PFOS (PFAS), Radium-226 & 228 (combined), Gross Alpha (radioactive), Sodium
- **Current/planned projects:** Burnsville-Savage 1976 Water Treatment Plant Modernization ($8.55M, 2028)
- **Closed by those projects:** none
- **Still open after those projects:** Lead, PFOS (PFAS), Radium-226 & 228 (combined), Gross Alpha (radioactive), Sodium
- **Municipal fixes for remaining gaps:** Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Centralized Reverse Osmosis (RO) plant; Watershed & salt/fertilizer source protection
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Coon Rapids (63,599 people)

- **Open health/legal gaps (8):** Lead, PFOA (PFAS), PFOS (PFAS), Arsenic, Radium-226 & 228 (combined), Gross Alpha (radioactive), Copper, Sodium
- **Current/planned projects:** 2026 Lead Service Line Replacement ($0.65M–$1.6M, 2026)
- **Closed by those projects:** Lead
- **Still open after those projects:** PFOA (PFAS), PFOS (PFAS), Arsenic, Radium-226 & 228 (combined), Gross Alpha (radioactive), Copper, Sodium
- **Municipal fixes for remaining gaps:** Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed & salt/fertilizer source protection
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Cottage Grove (43,690 people)

- **Open health/legal gaps (4):** Lead, PFOA (PFAS), Radium-226 & 228 (combined), Gross Alpha (radioactive)
- **Current/planned projects:** Low Zone Permanent PFAS Water Treatment Plant (GAC & Well #13) ($41M–$42M, 2025); Intermediate Zone Permanent PFAS Water Treatment Plant (Anion Exchange) ($101.6M, 2028)
- **Closed by those projects:** PFOA (PFAS)
- **Still open after those projects:** Lead, Radium-226 & 228 (combined), Gross Alpha (radioactive)
- **Municipal fixes for remaining gaps:** Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Radium removal (HMO media or cation softening); Centralized Reverse Osmosis (RO) plant
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Hastings (23,222 people)

- **Open health/legal gaps (3):** Lead, PFOA (PFAS), PFOS (PFAS)
- **Current/planned projects:** Three decentralized PFAS & nitrate treatment plants (Central, East, West) ($68.9M, 2029)
- **Closed by those projects:** PFOA (PFAS), PFOS (PFAS)
- **Still open after those projects:** Lead
- **Municipal fixes for remaining gaps:** Full lead service line replacement; Corrosion control treatment (orthophosphate / pH)
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Inver Grove Heights (34,189 people)

- **Open health/legal gaps (4):** Lead, PFOA (PFAS), Radium-226 & 228 (combined), Gross Alpha (radioactive)
- **Current/planned projects:** Water Treatment Plant Rehabilitation (Greensand Plus/anthracite filter media) ($4.79M, 2026)
- **Closed by those projects:** Radium-226 & 228 (combined), Gross Alpha (radioactive)
- **Still open after those projects:** Lead, PFOA (PFAS)
- **Municipal fixes for remaining gaps:** Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Lake Elmo (15,280 people)

- **Open health/legal gaps (2):** Lead, PFOA (PFAS)
- **Current/planned projects:** 3M Settlement Drinking Water Capital Plan (Well Filtration, Mains & Woodbury Interconnect) ($31.85M, 2028)
- **Closed by those projects:** PFOA (PFAS)
- **Still open after those projects:** Lead
- **Municipal fixes for remaining gaps:** Full lead service line replacement; Corrosion control treatment (orthophosphate / pH)
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Lino Lakes (18,608 people)

- **Open health/legal gaps (4):** Lead, Manganese, Radium-226 & 228 (combined), Gross Alpha (radioactive)
- **Current/planned projects:** First Drinking Water Treatment Plant (8.6 MGD iron & manganese) ($32.5M–$34M, 2026)
- **Closed by those projects:** Manganese
- **Still open after those projects:** Lead, Radium-226 & 228 (combined), Gross Alpha (radioactive)
- **Municipal fixes for remaining gaps:** Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Radium removal (HMO media or cation softening); Centralized Reverse Osmosis (RO) plant
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Minneapolis (425,300 people)

- **Open health/legal gaps (4):** Lead, Copper, Anatoxin-a (algal toxin), Sodium
- **Current/planned projects:** 2026 Lead Service Line Replacement (Green Zones & Streets Year 3) ($21.38M, 2026); Columbia Heights Ultrafiltration Membrane Plant (78 MGD) ($56M, 2006)
- **Closed by those projects:** Lead, Anatoxin-a (algal toxin)
- **Still open after those projects:** Copper, Sodium
- **Municipal fixes for remaining gaps:** Corrosion control treatment (orthophosphate / pH); Centralized Reverse Osmosis (RO) plant; Watershed & salt/fertilizer source protection
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Oakdale (30,047 people)

- **Open health/legal gaps (4):** Lead, PFOA (PFAS), PFOS (PFAS), Sodium
- **Current/planned projects:** Hadley Avenue PFAS Water Treatment Facility (2,400 gpm GAC) ($2.5M, 2006)
- **Closed by those projects:** PFOA (PFAS), PFOS (PFAS)
- **Still open after those projects:** Lead, Sodium
- **Municipal fixes for remaining gaps:** Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Centralized Reverse Osmosis (RO) plant; Watershed & salt/fertilizer source protection
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### South St. Paul (20,664 people)

- **Open health/legal gaps (5):** Lead, PFOA (PFAS), PFOS (PFAS), Radium-226 & 228 (combined), Gross Alpha (radioactive)
- **Current/planned projects:** Well No. 3 Water Treatment Plant (radium, iron & manganese) ($9.99M, 2025); Citywide Lead Service Line Replacement (Phase 1) ($3.48M, 2026)
- **Closed by those projects:** Lead, Radium-226 & 228 (combined), Gross Alpha (radioactive)
- **Still open after those projects:** PFOA (PFAS), PFOS (PFAS)
- **Municipal fixes for remaining gaps:** Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### St. Paul (450,000 people)

- **Open health/legal gaps (5):** Lead, PFOA (PFAS), PFOS (PFAS), Anatoxin-a (algal toxin), Sodium
- **Current/planned projects:** New McCarrons Water Treatment Plant (ozonation & clarifiers) ($250M, 2025); Lead Free SPRWS (remaining lead service lines) ($250M, 2033)
- **Closed by those projects:** Lead, Anatoxin-a (algal toxin)
- **Still open after those projects:** PFOA (PFAS), PFOS (PFAS), Sodium
- **Municipal fixes for remaining gaps:** Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant; Watershed & salt/fertilizer source protection
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Stillwater (20,600 people)

- **Open health/legal gaps (3):** Lead, PFOA (PFAS), PFOS (PFAS)
- **Current/planned projects:** Proposed Decentralized PFAS Treatment Plants (up to 3 plants & mains) ($40M, 2029); Galvanized & Lead Service Line Replacement (Contract Stillwater_LSLR_01) ($1.26M, 2026)
- **Closed by those projects:** Lead, PFOA (PFAS), PFOS (PFAS)
- **Still open after those projects:** none
- **Municipal fixes for remaining gaps:** Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### White Bear Lake (24,339 people)

- **Open health/legal gaps (4):** Lead, PFOA (PFAS), PFOS (PFAS), Radium-226 & 228 (combined)
- **Anchored capital projects in this dataset:** none yet.
- **Municipal fixes for remaining gaps:** Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Centralized Reverse Osmosis (RO) plant
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

### Woodbury (82,643 people)

- **Open health/legal gaps (6):** Lead, PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS), Gross Alpha (radioactive), Sodium
- **Current/planned projects:** Permanent 32 MGD PFAS treatment plant & well pipelines ($300M–$400M, 2028)
- **Closed by those projects:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Still open after those projects:** Lead, Gross Alpha (radioactive), Sodium
- **Municipal fixes for remaining gaps:** Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Radium removal (HMO media or cation softening); Centralized Reverse Osmosis (RO) plant; Watershed & salt/fertilizer source protection
- **Interim home (drinking/cooking) options today:** Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53)

## Notes and sources

**Full lead service line replacement** (`lead_line_replacement`)
  - Tradeoffs: Permanently removes the buried lead pipe, but does not remove lead solder or brass fixtures inside homes and requires property-owner consent and excavation.
  - Minnesota prices statewide replacement at roughly $15,000 per line ($1.5 billion for ~100,000 lines); St. Paul's remaining ~$250 million for ~17,772 lines works out to ~$14,000 per line.
  - [source](https://www.lrl.mn.gov/docs/2026/mandated/261349.pdf)

**Corrosion control treatment (orthophosphate / pH)** (`corrosion_control`)
  - Tradeoffs: Coats pipes to cut leaching quickly, but does not remove lead pipes and cannot guarantee zero lead at every tap; orthophosphate adds phosphorus to wastewater.
  - Per-person chemical operating cost range is a rough utility estimate; capital cost depends on existing chemical feed systems.
  - [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Granular Activated Carbon (GAC) plant** (`gac_filtration`)
  - Tradeoffs: Removes PFAS, algal toxins and disinfection-byproduct precursors, but does not remove nitrate, arsenic, radium, manganese or sodium; spent carbon must be reactivated or disposed of.
  - EPA Best Available Technology for PFAS. Capital cost per person varies sharply with city size and how many scattered wells must be piped together (Hastings ~$2,967/person; Woodbury ~$3,630–$4,840/person).
  - [source](https://www.epa.gov/system/files/documents/2024-04/pfas-npdwr_fact-sheet_treatment_4.8.24.pdf)

**Anion exchange treatment** (`anion_ion_exchange`)
  - Tradeoffs: Removes nitrate, PFAS and arsenate in a smaller footprint than GAC, but creates concentrated brine/resin waste that landlocked Minnesota utilities must haul or manage carefully; does not remove radium or manganese.
  - Used alongside GAC in Hastings to knock down both PFAS and agricultural nitrate.
  - [source](https://www.epa.gov/system/files/documents/2024-04/pfas-npdwr_fact-sheet_treatment_4.8.24.pdf)

**Radium removal (HMO media or cation softening)** (`radium_softening_hmo`)
  - Tradeoffs: Strips natural radium and alpha emitters from deep bedrock wells, but salt-based softening adds sodium and chloride, and radioactive filter backwash requires regulated disposal.
  - Seventeen Minnesota community systems (98,251 people) exceeded even the federal radionuclide MCL in 2025; South St. Paul recently built radium treatment and Inver Grove Heights replaced filter media to regain compliance.
  - [source](https://www2cdn.web.health.state.mn.us/communities/environment/water/docs/report2025.pdf)

**Oxidation and biological/gravity filtration** (`iron_manganese_biofiltration`)
  - Tradeoffs: Removes iron, manganese and co-precipitated arsenic without adding sodium, but does not remove PFAS, nitrate or radium.
  - Anchored by Lino Lakes's ~$32.5 million iron-and-manganese filtration plant for 18,608 people (~$1,747/person).
  - [source](https://www.linolakes.gov/548/Water-Treatment-Facility)

**Surface-water plant upgrade with ozonation** (`ozonation_plant_upgrade`)
  - Tradeoffs: Destroys algal toxins and cuts chlorine disinfection byproducts at large scale, but does not remove PFAS, dissolved salts, or lead leached from service lines.
  - Anchored by St. Paul's $250 million McCarrons plant rebuild serving ~450,000 people (~$556/person), illustrating large-system economies of scale.
  - [source](https://www.stpaul.gov/waterquality)

**Centralized Reverse Osmosis (RO) plant** (`centralized_ro`)
  - Tradeoffs: Removes nearly every dissolved contaminant including sodium, but uses heavy electricity, rejects 15–25% of water as salty brine with no ocean outfall in Minnesota, and needs remineralization so pipes do not corrode.
  - Cost range is an engineering estimate for inland municipal RO including concentrate management; Israel and Singapore discharge desalination/RO brine to the sea, which Minnesota cannot do.
  - [source](https://www.epa.gov/system/files/documents/2024-04/pfas-npdwr_fact-sheet_treatment_4.8.24.pdf)

**Watershed & salt/fertilizer source protection** (`source_protection`)
  - Tradeoffs: Stops nitrate, road salt and nutrient runoff before treatment is needed, but takes years to show up in deep aquifers and requires multi-agency and farm/road-salt coordination.
  - Cost range is a rough policy-program estimate because spending varies widely by watershed; once chloride enters a lake or aquifer it does not settle out.
  - [source](https://www.eqb.state.mn.us/sites/eqb/files/appendix_a_0.pdf)

**Under-sink Reverse Osmosis (NSF/ANSI 58)** (`pou_reverse_osmosis`)
  - Tradeoffs: Protects drinking and cooking water at one tap immediately at a fraction of plant cost, but shifts upkeep onto residents (neglected filters fail, renters get left out), wastes reject water, and does not kill bacteria.
  - MDH recommends units certified to NSF/ANSI 58 (and NSF/ANSI 53 for lead/PFAS) only on biologically safe water.
  - [source](https://www.health.state.mn.us/communities/environment/hazardous/topics/pfashometreat.html)

**Certified carbon filter (NSF/ANSI 53)** (`pou_nsf53_carbon`)
  - Tradeoffs: Low-cost, immediate reduction for lead and PFAS at one faucet or pitcher when NSF/ANSI 53 certified, but does not remove nitrate, arsenic, radium, manganese or sodium and fails if cartridges are not swapped on time.
  - Standard taste-and-odor filters (NSF 42 only) do not remove lead or PFAS; look for NSF/ANSI 53 certification for the specific contaminant.
  - [source](https://www.health.state.mn.us/communities/environment/hazardous/topics/pfashometreat.html)

**New McCarrons Water Treatment Plant (ozonation & clarifiers)** (`st_paul_mccarrons`)
  - 84 MGD facility replacing the 1920 plant; adds ozonation for algal-toxin and taste/odor control and redundancy for ~450,000 customers.
  - Funding: SPRWS capital financing and water rates. [source](https://www.stpaul.gov/waterquality)

**Lead Free SPRWS (remaining lead service lines)** (`st_paul_lead_free`)
  - SPRWS estimates an additional $250 million is needed to remove the ~17,772 remaining lead service lines at no direct cost to property owners.
  - Funding: State PFA grants ($35M in 2026) plus federal IIJA; additional state funding needed to finish. [source](https://www.stpaul.gov/waterquality)

**Permanent 32 MGD PFAS treatment plant & well pipelines** (`woodbury_pfas_plant`)
  - Treats all 20 Jordan aquifer wells for PFAS (replacing 4 temporary facilities covering 9 wells). Does not remove natural gross alpha radiation or plumbing lead.
  - Funding: Primarily State of Minnesota 3M PFAS settlement funds. [source](https://www.woodburymn.gov/faq.aspx?TID=21)

**Three decentralized PFAS & nitrate treatment plants (Central, East, West)** (`hastings_three_plants`)
  - Pairs Granular Activated Carbon for PFAS (up to 18 ppt PFOA) with Ion Exchange to cut nitrate (up to 8.8 ppm).
  - Funding: 3M settlement, $17.5M 2026 state bonding, $3.2M MPCA grant, state PFA grants/loans, city rates. [source](https://www.hastingsmn.gov/home-living/pfas-and-drinking-water/water-treatment-plant-projects/)

**First Drinking Water Treatment Plant (8.6 MGD iron & manganese)** (`lino_lakes_manganese_plant`)
  - Conventional and biological filtration built specifically for unregulated manganese exceeding MDH's 100 ppb infant and 300 ppb general guidelines.
  - Funding: Minnesota Public Facilities Authority financing ($32.5M) and city utility funds. [source](https://www.linolakes.gov/548/Water-Treatment-Facility)

**Water Treatment Plant Rehabilitation (Greensand Plus/anthracite filter media)** (`inver_grove_heights_wtp_rehab`)
  - Approved budget $4,792,901 ($4.03M construction bid + engineering & contingency) to rehabilitate an existing plant's 25-year-old filter media—far cheaper per person than building a new plant from scratch. Brought radium and gross alpha back under EPA legal limits (MDH Return-to-Compliance letter Sept 28, 2026), while leaving low-level PFOA (1.1 ppt) and 1,757 unknown service lines open.
  - Funding: $2.5M ARPA, $2.17M PFA Drinking Water Revolving Fund loan, $128k city water capital fund. [source](https://www.ighmn.gov/DocumentCenter/View/16522/RFCA---WTP-Contract-Award-2024-05-13)

**Well No. 3 Water Treatment Plant (radium, iron & manganese)** (`south_st_paul_well3_plant`)
  - PFA binding loan commitment of $9,986,235 (on an $8.09M construction bid awarded Oct 2, 2023) to treat natural radium (8.4 pCi/L raw) at Well No. 3. Leaves South St. Paul's PFAS exceedances (5.7 ppt PFOA; Feb 2026 feasibility study weighing treatment vs. connecting to St. Paul) open.
  - Funding: $9.99M PFA Drinking Water Revolving Fund 20-year loan (2.301%). [source](https://mn.gov/deed/assets/2024-drinking-water-annual-report_tcm1045-678041.pdf)

**Citywide Lead Service Line Replacement (Phase 1)** (`south_st_paul_lslr`)
  - State/federal PFA grant of $3,483,451 (Contract South Saint Paul_LSLR_01) replacing private lead service lines at no direct cost to property owners.
  - Funding: 100% PFA Lead Service Line Replacement grant ($3.48M awarded June 2026). [source](https://mn.gov/deed/assets/mpfa-2026-lead-service-line-replacement-report_tcm1045-768161.pdf)

**2026 Lead Service Line Replacement** (`coon_rapids_lslr`)
  - 2026 Intended Use Plan Project 1020017-05 (91 known lead lines; capped at $650k of $1.6M requested due to statewide LSLR funding cap). Leaves Coon Rapids's PFAS, arsenic, radium, gross alpha, copper and sodium gaps unaddressed.
  - Funding: State/federal PFA Lead Service Line Replacement program (IUP Fundable-B). [source](https://mn.gov/deed/assets/mpfa-2026-lead-service-line-replacement-report_tcm1045-768161.pdf)

**Low Zone Permanent PFAS Water Treatment Plant (GAC & Well #13)** (`cottage_grove_low_zone_wtp`)
  - Permanent Granular Activated Carbon plant at Ideal Ave S & 110th St S serving Cottage Grove's low zone south and west of Highway 61. Leaves natural groundwater gross alpha (14.9 pCi/L) and radium (4.0 pCi/L) open.
  - Funding: 100% State of Minnesota 3M PFAS settlement grant. [source](https://www.cottagegrovemn.gov/665/Low-Zone-Water-Treatment-Plant-Completed)

**Intermediate Zone Permanent PFAS Water Treatment Plant (Anion Exchange)** (`cottage_grove_intermediate_wtp`)
  - Permanent anion-exchange plant behind Central Fire Station on 80th St serving intermediate and high zones north and east of Highway 61. Combined with Low Zone WTP (~$143M total = ~$3,280/person), illustrating East Metro standalone plant costs.
  - Funding: 100% State of Minnesota 3M PFAS settlement grant ($101,610,295). [source](https://www.cottagegrovemn.gov/666/Intermediate-Zone-Water-Treatment-Plant)

**Hadley Avenue PFAS Water Treatment Facility (2,400 gpm GAC)** (`oakdale_hadley_gac`)
  - First full-scale municipal PFAS GAC treatment plant in the nation (7,000 sq ft at 1900 Hadley Ave), keeping Oakdale under EPA's 4 ppt limits while low-level PFOA/PFOS (1.2/1.1 ppt), high sodium (36.4 ppm), and 2,863 unknown service lines remain.
  - Funding: 3M initial construction funding (~$2.5M) plus State 3M settlement planning/upgrades. [source](https://www.oakdalemn.gov/340/Drinking-Water)

**Proposed Decentralized PFAS Treatment Plants (up to 3 plants & mains)** (`stillwater_pfas_plants`)
  - Estimated $40M (~$1,942/person) to treat decentralized wells after PFOS hit 11 ppt (2.75× EPA's 2029 limit) and forced shutdown of Wells 6 and 10.
  - Funding: Requested $33M state bonding grant (SF 1010) plus local/federal funds (outside 3M priority grants). [source](https://www.revisor.mn.gov/bills/94/2025/0/SF/1010/?body=senate)

**Galvanized & Lead Service Line Replacement (Contract Stillwater_LSLR_01)** (`stillwater_lslr`)
  - PFA Contract Stillwater_LSLR_01 (Project 1820024-01) replacing galvanized-requiring-replacement service lines (691 on Nov 2025 inventory; 0 confirmed lead, 0 unknown).
  - Funding: 100% PFA Lead Service Line Replacement grant ($1,259,186). [source](https://mn.gov/deed/assets/mpfa-2026-lead-service-line-replacement-report_tcm1045-768161.pdf)

**Centralized Membrane / RO Water Treatment Plant Overhaul (20–24 MGD)** (`apple_valley_membrane_wtp`)
  - Comprehensive membrane/RO upgrade targeting both PFAS (PFOA peaking at 5.3 ppt) and deep-aquifer radioactivity (combined radium 4.6 pCi/L, gross alpha 12 pCi/L), costing ~$1,810–$1,919/person.
  - Funding: $9.1M May 2026 state bonding grant, local water rates/debt, national PFAS settlements (outside East Metro 3M settlement). [source](https://www.applevalleymn.gov/908/PFAS)

**Centralized PFAS Treatment & Softening Plant Upgrade** (`brooklyn_park_pfas_upgrade`)
  - Addresses Minnesota's largest PFAS-exceeding utility (8.3 ppt PFOA, 8.4 ppt PFOS, 23.47 ppt sum-of-4) while leaving bedrock gross alpha (13 pCi/L) and radium (1.4 pCi/L) dependent on treatment selection.
  - Funding: Local water rates/debt, national PFAS settlements, and state/federal grants (outside East Metro 3M settlement). [source](https://www.brooklynpark.org/city-utilities/drinking-water-report/)

**Burnsville-Savage 1976 Water Treatment Plant Modernization** (`burnsville_savage_wtp_rehab`)
  - Modernizes the 50-year-old shared Kraemer Quarry / groundwater plant serving Burnsville and Savage (~$131/person across Burnsville alone); does not strip sodium (41.1 ppm) or deep-well radium/PFAS.
  - Funding: $2.75M May 2026 state bonding grant plus joint Burnsville-Savage utility capital funds. [source](https://www.burnsvillemn.gov/2452/Drinking-Water-Quality-and-Long-Term-Pla)

**3M Settlement Drinking Water Capital Plan (Well Filtration, Mains & Woodbury Interconnect)** (`lake_elmo_3m_capital_plan`)
  - Addresses Lake Elmo's 10.2 ppt PFOA exceedance (~$2,084/person in capital) via wellhead treatment, neighborhood main extensions, and a regional Woodbury interconnection.
  - Funding: 100% State of Minnesota 3M PFAS settlement grants ($31.85M capital out of $40.23M 20-yr plan). [source](https://www.lakeelmo.gov/262/PFAS-Treatment)

**2026 Lead Service Line Replacement (Green Zones & Streets Year 3)** (`minneapolis_lslr_2026`)
  - 2026 IUP Projects 1270024-16/20/25 capped at $21,375,000 (~$50/person for the 2026 tranche); replacing all 38,473 known lead lines at Minnesota's ~$15,000/line benchmark implies ~$577M total.
  - Funding: 100% PFA Lead Service Line Replacement grants (state/federal IIJA); hundreds of millions more needed by 2033. [source](https://mn.gov/deed/assets/mpfa-2026-lead-service-line-replacement-report_tcm1045-768161.pdf)

**Columbia Heights Ultrafiltration Membrane Plant (78 MGD)** (`minneapolis_columbia_heights_uf`)
  - Large-scale 78 MGD membrane filtration plant costing $56M (~$132/person across ~425k direct residents) — demonstrating massive core-city economies of scale compared to $1,747–$4,840/person suburban groundwater plants.
  - Funding: Minneapolis Water Works capital financing and water rates. [source](https://www.minneapolismn.gov/resident-services/utility-services/water/water-quality/)
