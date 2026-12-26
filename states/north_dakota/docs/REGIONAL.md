# North Dakota: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in North Dakota paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~120,762 hub residents with **+27 MGD** combined average-day firm headroom ($1,160M–$1,240M anchor capital, **$9,606–10,268/person**), paired with **2** priority regionalization corridor case studies ($1,160M–$1,240M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| City of Fargo — 45 MGD Lime-Softening & Membrane Water Treatment Complex (RRVWSP Anchor) | 5 | 18 / 34 MGD | 45 / 45 MGD | **27 MGD** | $1,160M–$1,240M ($9,606/person) |

## Standalone vs. regional engineering comparisons

### Red River Valley Water Supply Project (Fargo, West Fargo & Grand Forks): 1930s-Style Drought Collapse vs. 165-cfs Missouri River Backbone (2025)

- **Corridor:** Central & Eastern North Dakota (Missouri River to Fargo–Moorhead & Grand Forks) · **Cities:** Fargo, West Fargo, Grand Forks
- **Standalone path:** Leave 35+ eastern ND cities & rural water systems exposed to a repeat 1930s Red/Sheyenne River multi-year zero-flow drought ($1.16B–$1.24B RRVWSP) ($1,160M–$1,240M)
- **Tracked standalone projects in `data/fixes.toml`:** $1,160M–$1,240M
- **Regional path:** Build the shared 125-mile buried Missouri River-to-Sheyenne/Red River RRVWSP pipeline pooling 35+ municipal & rural water districts (cost not publicly released yet)
- **Outcome:** Garrison Diversion & Lake Agassiz Water Authority actively constructing early RRVWSP pipeline segments with state oil-revenue Resources Trust Fund backing
- **Why:** In the 1930s Dust Bowl, the Red River stopped flowing in Fargo for months; today the same watershed supports nearly half of North Dakota's economy and population. No single city could finance a 125-mile buried drought transmission line from the Missouri River, so 35+ cities and rural water systems pooled into the Lake Agassiz Water Authority with North Dakota's Resources Trust Fund covering ~75% of construction.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize RRVWSP 165-cfs pipeline pump staging, Fargo's 45 MGD lime/RO blend ratio, and Grand Forks regional interconnection under 1930s-severity 5-year Red River drought holdouts.
- [source](https://www.garrisondiversion.org/)

### Central & Western North Dakota (Bismarck, Minot & NAWS/SWPP): High-TDS Prairie Wells vs. Missouri River Regional Pipelines (2025)

- **Corridor:** Missouri River (Bismarck), Souris Basin (Minot / NAWS) & Southwest Pipeline Project · **Cities:** Bismarck, Minot
- **Standalone path:** Small prairie towns & farms relying on brackish, high-sulfate, high-arsenic shallow glacial wells
- **Regional path:** Complete Northwest Area Water Supply (NAWS — Lake Sakakawea to Minot) & Southwest Pipeline Project (SWPP) wholesale networks (cost not publicly released yet)
- **Outcome:** SWPP serves >60,000 rural SW ND residents; NAWS Biota Water Treatment Plant & pipeline advancing to supply Minot and 10+ counties
- **Why:** North Dakota leads the Northern Plains in rural water regionalization: using state Resources Trust Fund oil taxes, the Southwest Pipeline Project and NAWS replace terrible prairie well water with treated Missouri River water across tens of thousands of square miles—eliminating chronic arsenic, nitrate, and sulfate issues.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: benchmark NAWS biota-treatment + regional booster pumping energy costs against standalone small-town RO plants under -35F winter burial and Bakken demand-swing holdouts.
- [source](https://www.garrisondiversion.org/)

## Hub notes and sources

**City of Fargo — 45 MGD Lime-Softening & Membrane Water Treatment Complex (RRVWSP Anchor)** (`fargo_red_river_rrvwsp_hub`)
  - Source water: Red River of the North & Sheyenne River (backed by planned 165-cfs Missouri River RRVWSP pipeline)
  - North Dakota's largest metro water hub serving Fargo, West Fargo, and regional Cass County partners with a 45 MGD combined lime-softening and reverse-osmosis/membrane plant, anchoring the $1.16B–$1.24B Red River Valley Water Supply Project (RRVWSP) Missouri River drought lifeline. [source](https://www.garrisondiversion.org/)
