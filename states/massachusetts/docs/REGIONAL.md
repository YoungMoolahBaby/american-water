# Massachusetts: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Massachusetts paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~675,647 hub residents with **+75 MGD** combined average-day firm headroom ($2,100M anchor capital, **$3,108/person**), paired with **2** priority regionalization corridor case studies ($2,102M–$2,109M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| MWRA — John J. Carroll Water Treatment Plant (Quabbin & Wachusett Reservoirs) | 53 | 200 / 275 MGD | 275 / 405 MGD | **75 MGD** | $2,100M ($3,108/person) |

## Standalone vs. regional engineering comparisons

### Greater Boston MWRA Backbone vs. Suburban PFAS-Contaminated Towns (Cambridge, South Shore & MetroWest) (2025)

- **Corridor:** Greater Boston, MetroWest & South Shore (MWRA Service & Expansion Area) · **Cities:** Boston (BWSC / MWRA), Cambridge
- **Standalone path:** PFAS-impacted suburban towns spending tens of millions on standalone wellhead GAC plants while MWRA sits on ~100 MGD spare capacity ($2.1B tunnel anchor) ($2,102M–$2,109M)
- **Tracked standalone projects in `data/fixes.toml`:** $2,102M–$2,109M
- **Regional path:** Pair MWRA's $2.1B Metropolitan Water Tunnel redundancy with streamlined MWRA regional expansion to PFAS-stressed MetroWest & South Shore towns (cost not publicly released yet)
- **Outcome:** Cambridge used its MWRA interconnect as a zero-PFAS lifeline while rebuilding GAC; MWRA advancing expansion studies for 11+ neighboring towns
- **Why:** When Cambridge's Fresh Pond water exceeded Massachusetts' strict 20 ppt PFAS6 MCL, its emergency MWRA connection allowed an immediate switch to near-zero-PFAS Quabbin water while media was upgraded. Dozens of outer Boston suburbs lack that tie-in and face crushing standalone PFAS capex—even though MWRA's water demand fell from >300 MGD in the 1980s to ~200 MGD today, leaving massive safe-yield headroom.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: compare MWRA wholesale trunk extensions to PFAS-impacted South Shore/MetroWest towns against standalone town GAC/IX plants under Massachusetts 20 ppt PFAS6 / EPA 4.0 ppt MCL and single-tunnel outage holdouts.
- [source](https://www.mwra.com/)

### Merrimack Valley & Central/Western MA (Lowell, Worcester, Springfield): Legacy Industrial Rivers & Lead Lines vs. Regional Watersheds (2025)

- **Corridor:** Merrimack River (Lowell), Blackstone (Worcester) & Pioneer Valley (Springfield) · **Cities:** Lowell, Worcester, Springfield
- **Standalone path:** Separate Gateway Cities tackling century-old lead pipes, Merrimack River PFAS & high DBP precursors on constrained municipal tax bases
- **Regional path:** Expand Springfield Water & Sewer Commission (Cobble Mountain) & Worcester upland wholesale interconnects + state SRF principal forgiveness (cost not publicly released yet)
- **Outcome:** Springfield upgrading West Parish Filters ($300M+ WIFIA); Merrimack Valley towns adding PFAS barriers ahead of 2029 federal limits
- **Why:** Outside MWRA, Massachusetts Gateway Cities rely on either protected upland reservoirs (Springfield's Cobble Mountain, Worcester's reservoirs) or urban rivers like the Merrimack (Lowell, Lawrence, Methuen) carrying upstream New Hampshire industrial PFAS. Coordinating Merrimack River regional PFAS treatment and upland wholesale interconnections prevents smaller valley towns from duplicating costly carbon plants.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: optimize Merrimack Valley shared GAC/IX PFAS capacity and Gateway City LSLR scheduling under Massachusetts Clean Water Trust SRF forgiveness caps.
- [source](https://www.cambridgema.gov/water)

## Hub notes and sources

**MWRA — John J. Carroll Water Treatment Plant (Quabbin & Wachusett Reservoirs)** (`mwra_carroll_quabbin_hub`)
  - Source water: Protected Quabbin & Wachusett Reservoirs (unfiltered upland surface water, ozone + UV)
  - New England's premier regional water authority: 275 MGD average / 405 MGD peak ozone+UV plant drawing ultra-clean, near-zero-PFAS Quabbin/Wachusett water for ~3.1 million residents across 53 communities (~200 MGD current demand = huge spare headroom), reinforced by the $2.1B Metropolitan Water Tunnel redundancy program. [source](https://www.mwra.com/)
