# Tennessee: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Tennessee paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~789,969 hub residents with **+78 MGD** combined average-day firm headroom ($39.5M–$77.9M anchor capital, **$50–99/person**), paired with **2** priority regionalization corridor case studies ($39.5M–$77.9M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Nashville Metro Water Services — Omohundro (90->150 MGD) & K.R. Harrington (90 MGD) Plants | 8 | 102 / 148 MGD | 180 / 240 MGD | **78 MGD** | $39.5M–$77.9M ($50/person) |

## Standalone vs. regional engineering comparisons

### Middle Tennessee Boom Corridor (Nashville Omohundro & Surrounding Utility Districts): Fragmented Districts vs. Flood-Hardened Regional Hubs (2025)

- **Corridor:** Davidson, Williamson, Rutherford & Sumner Counties (Middle Tennessee) · **Cities:** Nashville
- **Standalone path:** Patchwork of suburban Middle TN utility districts competing over Cumberland/Harpeth/Duck River intakes ($39.5M–$77.9M Nashville anchor) ($39.5M–$77.9M)
- **Tracked standalone projects in `data/fixes.toml`:** $39.5M–$77.9M
- **Regional path:** Pair Nashville's 240 MGD flood-hardened Omohundro/Harrington expansion with regional Cumberland wholesale interconnects & water-loss enforcement (cost not publicly released yet)
- **Outcome:** Nashville expanding Omohundro to 150 MGD with hardened power; Tennessee Board of Utility Regulation enforcing >35% water-loss corrective plans
- **Why:** Middle Tennessee's rapid growth stretches smaller suburban utility districts drawing flashier tributaries (Harpeth, Duck, Stones Rivers), while Nashville's twin Cumberland River plants hold massive flow security once hardened against 500-year floods and grid outages. Tennessee's Board of Utility Regulation actively forces chronically leaky or insolvent small utility districts to merge with stronger neighbors.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize Nashville's 240 MGD Cumberland hub + regional wholesale interconnects to Williamson/Rutherford districts under 2010-style Cumberland flood and Duck River drought holdouts.
- [source](https://www.nashville.gov/departments/water)

### West & East Tennessee (Memphis Sand Aquifer, Jackson, Knoxville & Chattanooga): Aquifer Protection & Tennessee River PFAS (2025)

- **Corridor:** Memphis Sand Aquifer (West TN) & Tennessee River Valley (Knoxville, Chattanooga) · **Cities:** Memphis, Jackson, TN, Knoxville, Chattanooga (Tennessee American Water)
- **Standalone path:** Over-pumping & industrial legacy plumes threatening the pristine Memphis Sand Aquifer + Tennessee River PFAS/DBP exposure in East TN
- **Regional path:** Enforce regional Memphis Sand Aquifer wellhead protection/monitoring (MLGW + DeSoto MS) & pool East TN Tennessee River GAC/IX upgrades (cost not publicly released yet)
- **Outcome:** Memphis Light, Gas & Water (MLGW) expanding aquifer monitoring/clay-breach mapping; Knoxville/Chattanooga preparing 2029 EPA PFAS compliance
- **Why:** Memphis sits atop one of North America's cleanest artesian aquifers (Memphis Sand), providing low-cost, naturally filtered drinking water to 660k+ residents—yet clay-layer breaches near legacy industrial/coal-ash sites and heavy suburban/interstate pumping create long-term contamination risk. Protecting that shared regional aquifer is orders of magnitude cheaper than building a future Mississippi River filtration plant.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: model interstate Memphis Sand Aquifer drawdown/clay-breach contaminant migration (Shelby TN + DeSoto MS) alongside East TN shared river-intake PFAS GAC economics.
- [source](https://www.nashville.gov/departments/water)

## Hub notes and sources

**Nashville Metro Water Services — Omohundro (90->150 MGD) & K.R. Harrington (90 MGD) Plants** (`nashville_cumberland_dual_hub`)
  - Source water: Cumberland River (surface water)
  - Middle Tennessee's 180 MGD baseline hub (expanding Omohundro from 90 to 150 MGD -> 240 MGD system-wide), investing $39.5M–$77.9M+ in flood/electrical power resilience and transmission mains after the 2010 Cumberland flood exposed single-site outage risks. [source](https://www.nashville.gov/departments/water)
