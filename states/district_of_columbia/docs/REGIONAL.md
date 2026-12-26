# District of Columbia: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in District of Columbia paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~632,323 hub residents with **+185 MGD** combined average-day firm headroom ($1,500M–$1,800M anchor capital, **$2,372–2,847/person**), paired with **1** priority regionalization corridor case studies ($1,500M–$1,800M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| USACE Washington Aqueduct — Dalecarlia & McMillan Plants (Wholesale to DC Water) | 4 | 135 / 210 MGD | 320 / 320 MGD | **185 MGD** | $1,500M–$1,800M ($2,372/person) |

## Standalone vs. regional engineering comparisons

### National Capital Region (DC Water & USACE Washington Aqueduct): Single-River Vulnerability & 42,000+ Lead Service Lines (2025)

- **Corridor:** District of Columbia & Potomac River Basin (DC, Arlington, Falls Church) · **Cities:** Washington, D.C. (DC Water), Joint Base Anacostia–Bolling, Washington Navy Yard (NSF)
- **Standalone path:** Finance 42,000+ Lead Free DC replacements ($1.5B–$1.8B) via local rates while relying solely on run-of-river Potomac intake ($1,500M–$1,800M)
- **Tracked standalone projects in `data/fixes.toml`:** $1,500M–$1,800M
- **Regional path:** Pair federal/IIJA-backed Lead Free DC block-by-block removal with Travilah Quarry regional drought storage & WSSC/Fairfax emergency interconnects (cost not publicly released yet)
- **Outcome:** DC Water accelerating block-by-block Lead Free DC replacements while USACE/ICPRB evaluate off-stream quarry backup storage
- **Why:** The District of Columbia owns zero raw-water reservoirs and buys finished water wholesale from the U.S. Army Corps of Engineers' Washington Aqueduct (Dalecarlia & McMillan plants). While regional wholesale scale keeps treatment costs low, DC inherits a century-old legacy lead distribution network and acute single-river vulnerability—requiring joint ICPRB quarry storage and hardened WSSC/Fairfax Water emergency interconnects.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize Travilah Quarry drought-storage dispatch + WSSC/Fairfax bidirectional interconnects with Lead Free DC block-level crew phasing under Potomac low-flow and 2037 federal LCRI holdouts.
- [source](https://www.nab.usace.army.mil/Missions/Washington-Aqueduct/)

## Hub notes and sources

**USACE Washington Aqueduct — Dalecarlia & McMillan Plants (Wholesale to DC Water)** (`washington_aqueduct_dc`)
  - Source water: Potomac River (Great Falls & Little Falls intakes)
  - Federally operated 320 MGD Potomac River wholesale hub supplying DC Water (~632k residents plus federal campuses), Arlington County, and Falls Church/Fairfax Water—paired with DC Water's $1.5B–$1.8B Lead Free DC program replacing 42,000+ lead, galvanized, and brass lines. [source](https://www.dcwater.com/lead)
