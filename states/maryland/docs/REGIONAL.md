# Maryland: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Maryland paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 2 core regional hub(s) covering ~3,500,000 hub residents with **+413 MGD** combined average-day firm headroom ($522.1M–$565.7M anchor capital, **$149–162/person**), paired with **1** priority regionalization corridor case studies ($522.1M–$565.7M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Baltimore DPW — Montebello I & II (240 MGD), Ashburton (165 MGD) & Fullerton Regional System | 6 | 210 / 275 MGD | 405 / 405 MGD | **195 MGD** | $500M–$543.6M ($313/person) |
| WSSC Water — Potomac (283 MGD) & Patuxent (100–110 MGD) Filtration Plants | 2 | 165 / 240 MGD | 383 / 393 MGD | **218 MGD** | $22.1M ($12/person) |

## Standalone vs. regional engineering comparisons

### Central Maryland Twin Regional Grids (Baltimore City/County & WSSC): Governance Reform & Legacy Main Modernization (2025)

- **Corridor:** Baltimore–Washington I-95 Corridor (Baltimore, Howard, Anne Arundel, Harford, Montgomery & PG) · **Cities:** Baltimore, Suburban DC (WSSC Water), Howard County (Columbia / Ellicott City), Anne Arundel County (Glen Burnie / Broadneck), Harford County (Bel Air / Abingdon)
- **Standalone path:** Operate Baltimore City/County water under a 1972 municipal contract with aging 100-year mains & separate county wells ($522M–$565.7M anchors) ($522.1M–$565.7M)
- **Tracked standalone projects in `data/fixes.toml`:** $522.1M–$565.7M
- **Regional path:** Pair WSSC's proven bi-county authority governance with Baltimore City–County regional water-authority reforms & Patuxent/Susquehanna drought interconnects (cost not publicly released yet)
- **Outcome:** Maryland Task Force studied a Baltimore Regional Water Governance Authority; WSSC & Baltimore advancing reservoir-cover & LSLR rebuilds
- **Why:** Maryland already avoids small-town fragmentation across its urban core thanks to WSSC Water (383+ MGD bi-county) and Baltimore DPW (405 MGD serving surrounding counties). The structural friction in Baltimore is governance and deferred pipe capital inside the city boundary—where creating a shared city-county authority (modeled on WSSC or GLWA) unlocks regional financing for aging mains and lead-line removal.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize Central Maryland inter-hub backup transfers (Baltimore–Howard–WSSC–Anne Arundel) and buried-reservoir/main replacement sequencing under Potomac/Patapsco drought and main-break holdouts.
- [source](https://www.wsscwater.com/)

## Hub notes and sources

**Baltimore DPW — Montebello I & II (240 MGD), Ashburton (165 MGD) & Fullerton Regional System** (`baltimore_metro_reservoirs_hub`)
  - Source water: Loch Raven, Prettyboy & Liberty Reservoirs (Gunpowder & Patapsco watersheds + Susquehanna backup)
  - Central Maryland's 405 MGD gravity-fed surface-water hub supplying ~1.8 million residents across Baltimore City, Baltimore County, and wholesale partners (Howard, Anne Arundel, Harford & Carroll), backed by $500M–$543.6M in Fullerton/plant modernization and lead-line removal. [source](https://mde.maryland.gov/)

**WSSC Water — Potomac (283 MGD) & Patuxent (100–110 MGD) Filtration Plants** (`wssc_water_potomac_patuxent_hub`)
  - Source water: Potomac River & Patuxent River (Triadelphia & T. Howard Duckett Reservoirs)
  - One of America's largest bi-county regional water authorities (~1.9 million residents across Montgomery and Prince George's counties), operating dual Potomac/Patuxent river plants with >200 MGD average headroom and proactive LSLR ($22.1M+ initial phase). [source](https://www.wsscwater.com/)
