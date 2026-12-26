# Kentucky: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Kentucky paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 2 core regional hub(s) covering ~1,476,039 hub residents with **+204 MGD** combined average-day firm headroom ($131M–$181M anchor capital, **$89–123/person**), paired with **2** priority regionalization corridor case studies ($131M–$181M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Louisville Water Company — Crescent Hill & B.E. Payne Plants (300 MGD Combined System) | 10 | 135 / 195 MGD | 300 / 300 MGD | **165 MGD** | $23M–$73M ($29/person) |
| Kentucky American Water — Kentucky River Station II, Richmond Rd & Hardin-Corridor Regional Grid | 14 | 46 / 68 MGD | 85 / 95 MGD | **39 MGD** | $108M ($161/person) |

## Standalone vs. regional engineering comparisons

### Kentucky Golden Triangle (Louisville 300 MGD, Northern KY & Lexington): Regional River Wholesale vs. Ohio River PFAS & Lead (2025)

- **Corridor:** Louisville–Lexington–Northern Kentucky Golden Triangle · **Cities:** Louisville (Louisville Water Co.), Lexington (Kentucky American Water), Northern Kentucky (Covington / Newport — NKWD), Georgetown, KY, Elizabethtown (Hardin County WD #2)
- **Standalone path:** Separate municipal/county utilities along the Ohio & Kentucky rivers adding standalone PFAS barriers ($131M–$181M Louisville + Lexington anchors) ($131M–$181M)
- **Tracked standalone projects in `data/fixes.toml`:** $131M–$181M
- **Regional path:** Scale Louisville Water's riverbank-filtration + regional wholesale reach (Bullitt/Oldham/Shelby/Hardin) & Northern KY Water District's GAC/UV model (cost not publicly released yet)
- **Outcome:** Louisville Water & Northern KY Water District already anchor regional wholesale and eliminated nearly all utility-side lead lines
- **Why:** Louisville Water's riverbank filtration galleries at B.E. Payne naturally pre-filter Ohio River turbidity and industrial spills—cutting chemical and DBP loads dramatically—while Northern Kentucky Water District operates one of the region's most advanced GAC/UV plants. Extending regional wholesale connections into adjacent Bluegrass and Hardin County industrial growth zones beats building fragmented small-river plants.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: compare Ohio River riverbank-filtration + GAC polishing at Louisville/NKWD against conventional standalone river intakes under upstream chemical-spill and 4.0 ppt PFAS holdouts.
- [source](https://www.louisvillewater.com/)

### Eastern Kentucky Appalachian Water Districts: 40%–60% Water Loss & 2022 Flood Damage vs. Regional Consolidation (2025)

- **Corridor:** Eastern Kentucky Coalfields (Martin, Letcher, Knott, Perry & Pike Counties) · **Cities:** Lexington (Kentucky American Water), Elizabethtown (Hardin County WD #2)
- **Standalone path:** Chronically distressed Appalachian county water districts losing 40%–60% of treated water through steep mountain mains
- **Regional path:** Use Kentucky Cleaner Water Program ($500M+ ARPA/SRF) to force DMA leak repair, telemetry & regional multi-county district mergers (cost not publicly released yet)
- **Outcome:** Kentucky PSC & Cleaner Water Program targeting distressed Appalachian districts (e.g., Martin County), yet structural leakage remains severe
- **Why:** Like neighboring West Virginia, Eastern Kentucky's steep topography and shrinking coalfield populations leave small county water districts trapped in a death spiral of 40%–60% pipe leakage, high pumping electricity bills, and recurring boil-water advisories. Merging neighboring districts under regional management with upfront Cleaner Water grant-funded DMA pressure zoning breaks the cycle.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: optimize steep-terrain pressure-reducing zones (PRVs) and regionalized Eastern Kentucky district consolidation vs. standalone emergency line patching under flood-washout holdouts.
- [source](https://www.amwater.com/kyaw/)

## Hub notes and sources

**Louisville Water Company — Crescent Hill & B.E. Payne Plants (300 MGD Combined System)** (`louisville_water_ohio_river_hub`)
  - Source water: Ohio River (surface intake & riverbank filtration galleries)
  - Kentucky's gold-standard public utility (300 MGD combined capacity with riverbank filtration at B.E. Payne serving ~850k+ retail and wholesale residents across Jefferson, Oldham, Bullitt & surrounding counties), investing $23M–$73M in Crescent Hill PFAS upgrades and full customer lead-line removal. [source](https://www.louisvillewater.com/)

**Kentucky American Water — Kentucky River Station II, Richmond Rd & Hardin-Corridor Regional Grid** (`lexington_ky_american_hub`)
  - Source water: Kentucky River (surface water + Pool 3 regional intake)
  - Central Kentucky's 14-county regional Bluegrass network (~669k residents), backed by $108M in treatment and pipeline modernization extending Kentucky River surface supply across Fayette and surrounding counties. [source](https://www.amwater.com/kyaw/)
