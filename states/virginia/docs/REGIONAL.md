# Virginia: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Virginia paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 2 core regional hub(s) covering ~1,355,268 hub residents with **+239 MGD** combined average-day firm headroom ($1,733M anchor capital, **$1,279/person**), paired with **2** priority regionalization corridor case studies ($1,733M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Fairfax Water — Corbalis (225 MGD Potomac) & Griffith (120 MGD Occoquan) Regional System | 6 | 170 / 245 MGD | 345 / 376 MGD | **175 MGD** | $1,700M ($1,516/person) |
| City of Richmond — James River Water Treatment Plant | 4 | 68 / 102 MGD | 132 / 132 MGD | **64 MGD** | $32.8M ($140/person) |

## Standalone vs. regional engineering comparisons

### Northern Virginia Potomac/Occoquan Backbone (Fairfax Water & Washington Aqueduct): Dual-Basin Resilience for 2M+ Residents (2025)

- **Corridor:** Northern Virginia (Fairfax, Loudoun, Prince William & Arlington) · **Cities:** Fairfax County / Northern VA (Fairfax Water)
- **Standalone path:** Single-basin vulnerability or fragmented county plants trying to meet explosive NoVA data-center & suburban demand ($1.7B 10-yr CIP anchor) ($1,700M)
- **Tracked standalone projects in `data/fixes.toml`:** $1,700M
- **Regional path:** Operate dual-source Potomac (225 MGD) + Occoquan (120 MGD) + Washington Aqueduct (31 MGD) wholesale grid with shared quarry drought storage (cost not publicly released yet)
- **Outcome:** Fairfax Water delivering wholesale resilience across 6+ Northern Virginia jurisdictions while expanding ozone/GAC PFAS & DBP controls
- **Why:** Fairfax Water absorbed legacy municipal and private utilities across Northern Virginia into a single regional authority with two independent river basins (Potomac and Occoquan) plus interstate Washington Aqueduct backup and off-stream quarry storage. That scale allows it to finance $1.7B in proactive ozone/GAC and main-renewal upgrades without rate shock—providing a direct template for the rest of Virginia.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: stress-test Northern Virginia's Potomac/Occoquan/quarry-storage dispatch under Potomac low-flow drought, Loudoun data-center cooling demand growth, and 4.0 ppt PFAS holdouts.
- [source](https://www.fairfaxwater.org/)

### Richmond Single-Plant Outage (Jan 2025) & Hampton Roads / Roanoke Interconnects: Isolated Failure vs. Bidirectional Backup (2025)

- **Corridor:** Central Virginia (Richmond Metro), Hampton Roads (Norfolk/Newport News) & Roanoke Valley · **Cities:** Richmond, Norfolk (also supplying Virginia Beach), Newport News (Peninsula), Roanoke (Western VA Water Authority)
- **Standalone path:** Rely on one aging 132 MGD plant (Richmond) without automatic backup switchgear or bidirectional county transfer valves ($32.8M initial fix) ($32.8M)
- **Tracked standalone projects in `data/fixes.toml`:** $32.8M
- **Regional path:** Build hardened bidirectional interconnects linking Richmond, Henrico (80 MGD) & Chesterfield while scaling Hampton Roads SWIFT aquifer recharge (cost not publicly released yet)
- **Outcome:** Virginia Department of Health & regional mayors launching emergency post-outage audits and interconnect upgrades after Jan 2025 boil-water crisis
- **Why:** When a January 2025 winter storm knocked out electrical systems and flooded pumps at Richmond's single James River plant, hundreds of thousands of residents across Richmond and neighboring counties lost water pressure for days. Regionalization without bidirectional backup valves creates a single point of failure; pairing Richmond's plant modernization with Henrico/Chesterfield transfer loops—and Hampton Roads' SWIFT purified aquifer recharge—turns single hubs into fail-safe grids.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: optimize bidirectional Richmond–Henrico–Chesterfield emergency transfer valves, elevated clearwell autonomy (>=48 hr), and backup N+1 switchgear under winter grid-outage holdouts.
- [source](https://www.rva.gov/public-utilities)

## Hub notes and sources

**Fairfax Water — Corbalis (225 MGD Potomac) & Griffith (120 MGD Occoquan) Regional System** (`fairfax_water_nova_hub`)
  - Source water: Potomac River & Occoquan Reservoir (surface water, plus 31 MGD Washington Aqueduct contract)
  - Virginia's largest water utility serving ~2 million retail and wholesale Northern Virginians (Fairfax, Prince William, Loudoun, Alexandria, Falls Church & Herndon), backed by a $1.7B 10-year capital plan reinforcing dual Potomac/Occoquan source diversity and advanced ozone/GAC treatment. [source](https://www.fairfaxwater.org/)

**City of Richmond — James River Water Treatment Plant** (`richmond_james_river_hub`)
  - Source water: James River (surface water)
  - Central Virginia's 132 MGD regional wholesale supplier to Richmond, Henrico, Chesterfield, and Hanover—whose January 2025 winter electrical/flooding outage exposed single-plant regional failure risk and catalyzed urgent $32.8M+ filter, switchgear, and redundancy upgrades. [source](https://www.rva.gov/public-utilities)
