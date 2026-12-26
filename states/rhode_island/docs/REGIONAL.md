# Rhode Island: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Rhode Island paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~333,142 hub residents with **+79 MGD** combined average-day firm headroom ($26.3M anchor capital, **$79/person**), paired with **2** priority regionalization corridor case studies ($26.3M tracked corridor project capital).

## Core regional supply & treatment hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Providence Water — Philip J. Holton Water Purification Works (Scituate Reservoir) | 10 | 65 / 105 MGD | 144 / 144 MGD | **79 MGD** | $26.3M ($79/person) |

## Standalone vs. regional engineering comparisons

### Greater Providence Scituate Wholesale Network: Fragmented Retail Lead Replacement vs. Coordinated Statewide LSLR (2025)

- **Corridor:** Providence, Kent County & Blackstone Valley Wholesale Corridor · **Cities:** Providence (Providence Water), Kent County (Warwick / Coventry), Pawtucket
- **Standalone path:** Separate municipal lead-line programs & aging wholesale distribution mains across Providence, Pawtucket & Kent County ($26.3M)
- **Tracked standalone projects in `data/fixes.toml`:** $26.3M
- **Regional path:** Leverage Providence Water's 144 MGD Scituate hub + RI Infrastructure Bank pooled DWSRF/IIJA principal forgiveness for unified LSLR (cost not publicly released yet)
- **Outcome:** Providence Water executing zero-cost homeowner LSLR phases via RIIB DWSRF while wholesale customers manage separate local pipes
- **Why:** Rhode Island already solved raw-water fragmentation around the Scituate Reservoir, delivering low-PFAS upland surface water to ~60% of the state. The remaining public-health bottleneck sits in the last 50 feet—thousands of pre-1950 lead service lines and high-corrosion old cast-iron mains across Providence, Pawtucket, and East Providence where wholesale customers have uneven capacity to finance full public+private replacements.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: optimize multi-utility LSLR crew scheduling, corrosion-control orthophosphate stability across wholesale transfer points, and RIIB DWSRF forgiveness allocation to hit 100% lead-line removal before 2037.
- [source](https://www.riib.org/)

### Woonsocket & Aquidneck Island (Newport): Vulnerable Local Surface Ponds vs. Cross-Bay & Northern Interconnect Resilience (2025)

- **Corridor:** Northern RI (Woonsocket) & Aquidneck Island (Newport) · **Cities:** Woonsocket, Newport
- **Standalone path:** Rely on shallow eutrophic island ponds (Newport) & legacy local plants prone to seasonal TTHM/HAA5 DBP spikes
- **Regional path:** Harden emergency interconnects & advanced precursor removal (GAC/ozone) linked to regional backup supply (cost not publicly released yet)
- **Outcome:** Newport upgraded treatment plants (Station 1 & Lawton Valley) while remaining hydraulically constrained by Narragansett Bay crossings
- **Why:** Unlike the Scituate-served mainland, Aquidneck Island (Newport, Middletown, Portsmouth) relies on shallow local surface reservoirs with high natural organic carbon that drives TTHM/HAA5 disinfection-byproduct pressure and drought vulnerability, while Woonsocket operates its own northern supply. Co-optimizing precursor-removal GAC/biofiltration with redundant regional interconnects prevents summer DBP exceedances without overbuilding island-only backup storage.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: compare advanced DBP-precursor GAC/biofiltration upgrades on Aquidneck Island against redundant East Bay / mainland transmission interconnects under summer algal-bloom TOC and TTHM/HAA5 Goodhart holdouts.
- [source](https://www.provwater.com/water-quality/lead)

## Hub notes and sources

**Providence Water — Philip J. Holton Water Purification Works (Scituate Reservoir)** (`providence_scituate_holton`)
  - Source water: Scituate Reservoir protected upland watershed (surface water)
  - Rhode Island's dominant regional hub: the 144 MGD Holton plant filters protected Scituate Reservoir surface water for roughly 60% of Rhode Island's entire population (~600,000 retail and wholesale residents across 10+ cities and water districts), pairing ample treatment headroom with aggressive DWSRF-backed lead service line replacement ($26.3M active phase). [source](https://www.provwater.com/)
