# Idaho: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Idaho paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~264,978 hub residents with **+67 MGD** combined average-day firm headroom ($272M anchor capital, **$1,027/person**), paired with **2** priority regionalization corridor case studies ($272M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Boise / Treasure Valley System — Marden (20 MGD), Columbia (10 MGD) & Regional Wellfields | 4 | 38 / 82 MGD | 105 / 120 MGD | **67 MGD** | $272M ($1,027/person) |

## Standalone vs. regional engineering comparisons

### Treasure Valley High-Growth Corridor (Boise, Meridian, Nampa, Caldwell): Municipal Aquifer Competition vs. Conjunctive Surface & Reuse (2025)

- **Corridor:** Ada & Canyon Counties (Treasure Valley) · **Cities:** Boise (Veolia Water Idaho), Meridian, Nampa, Caldwell
- **Standalone path:** Separate municipal wellfields drilling deeper into arsenic/uranium-bearing Treasure Valley zones as population booms ($272M Boise WIFIA anchor) ($272M)
- **Tracked standalone projects in `data/fixes.toml`:** $272M
- **Regional path:** Coordinate Boise River surface-water expansion (Marden/Columbia), purified industrial/potable reuse & Treasure Valley aquifer recharge (cost not publicly released yet)
- **Outcome:** Boise expanding Columbia membrane plant & WIFIA modernization; Meridian, Nampa & Caldwell still operating separate municipal groundwater systems
- **Why:** The Boise–Meridian–Nampa–Caldwell corridor is one of the fastest-growing metro regions in the Mountain West, yet separate municipal systems pull from interconnected Treasure Valley aquifers where natural arsenic, uranium, and agricultural nitrate rise with depth and pumping stress. Expanding conjunctive Boise River filtration and industrial water reuse reduces peak summer groundwater drawdown.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize Boise River surface-plant capacity + Meridian/Nampa/Caldwell seasonal aquifer banking and dual-pipe irrigation offsets under low-snowpack Boise River drought and natural arsenic/uranium holdouts.
- [source](https://mywater.veolia.us/)

### Snake River Plain Groundwater Corridor (Idaho Falls, Nampa & Rural Basin): Private Wells & Micro-Systems vs. Regional Hubs (2025)

- **Corridor:** Eastern Snake Plain Aquifer (ESPA) & Western Snake River Plain · **Cities:** Idaho Falls, Nampa, Caldwell
- **Standalone path:** Hundreds of rural subdivisions & small farm towns on high-nitrate, high-arsenic shallow Snake River Plain wells
- **Regional path:** Extend regional municipal water/ion-exchange hubs from Idaho Falls, Nampa & Caldwell while coupling managed ESPA aquifer recharge (cost not publicly released yet)
- **Outcome:** Idaho Water Resource Board funding large-scale ESPA managed recharge, while rural drinking-water nitrate/arsenic remains fragmented
- **Why:** Intensive irrigated agriculture and dairy corridors across the Snake River Plain push nitrate above 10 mg/L in vulnerable shallow aquifers alongside widespread volcanic arsenic. Individual rural subdivisions cannot afford anion-exchange or adsorptive-media arsenic plants; anchoring peri-urban growth onto municipal hubs with centralized blending and recharge protects both drinking water and senior irrigation water rights.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: compare regional distribution tie-ins and centralized arsenic/nitrate ion-exchange plants against rural community wellhead skids across Ada/Canyon/Bonneville counties under 5.0 mg/L health-bar nitrate holdouts.
- [source](https://www.epa.gov/wifia)

## Hub notes and sources

**Boise / Treasure Valley System — Marden (20 MGD), Columbia (10 MGD) & Regional Wellfields** (`boise_veolia_treasure_valley`)
  - Source water: Boise River (surface water via Marden & Columbia WTPs) plus Treasure Valley groundwater wells
  - Idaho's largest metro water hub serving Boise and adjacent Ada County growth corridors, combining 30 MGD of Boise River surface filtration (Marden 20 MGD + expanded Columbia 10 MGD membrane plant) with 80+ municipal wells and $272M in EPA WIFIA-backed treatment and renewal investments. [source](https://www.epa.gov/wifia)
