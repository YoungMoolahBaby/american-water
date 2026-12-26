# Alabama: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Alabama paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 2 core regional hub(s) covering ~932,322 hub residents with **+133 MGD** combined average-day firm headroom ($98.9M–$179.6M anchor capital, **$106–193/person**), paired with **2** priority regionalization corridor case studies ($98.9M–$179.6M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Birmingham Water Works — Shades Mountain, Putnam, Western & Carson Regional Filter Plants | 15 | 105 / 145 MGD | 190 / 210 MGD | **85 MGD** | $85M–$115.6M ($130/person) |
| Mobile Area Water & Sewer System (MAWSS) — E.M. Stickney & H.E. Myers Plants | 4 | 42 / 60 MGD | 90 / 100 MGD | **48 MGD** | $13.9M–$64M ($50/person) |

## Standalone vs. regional engineering comparisons

### Central Alabama & Gulf Coast (Birmingham, Mobile & Montgomery): Aging Mains & Rural Black Belt Systems vs. Regional Hubs (2025)

- **Corridor:** Jefferson/Shelby Metro, Black Belt & Mobile Bay Corridor · **Cities:** Birmingham (Central Alabama Water), Mobile (MAWSS), Montgomery
- **Standalone path:** High water-loss small rural/Black Belt municipal systems running under-maintained wells & legacy mains ($98.9M–$179.6M metro anchors) ($98.9M–$179.6M)
- **Tracked standalone projects in `data/fixes.toml`:** $98.9M–$179.6M
- **Regional path:** Extend regional wholesale water from Birmingham, Montgomery & MAWSS while targeting ADEM DWSRF principal forgiveness to high-loss mains (cost not publicly released yet)
- **Outcome:** Birmingham upgrading Lake Purdy/plants and MAWSS modernizing Stickney while small rural Alabama systems still face 30%–50% leakage
- **Why:** Alabama's major metro utilities sit on abundant surface reservoirs (Cahaba, Big Creek Lake, Tallapoosa/Alabama Rivers), yet dozens of small rural towns and county water authorities lose 30%–50% of treated water through unmonitored leaks and lack capital for DBP or PFAS retrofits. Pairing metro wholesale supply with DMA pressure management and ADEM grant-backed main replacement closes the urban-rural reliability gap.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: optimize regional wholesale tie-ins and DMA leak-reduction sequencing across Central/Gulf Alabama under summer hurricane power-loss and high-TOC TTHM/HAA5 holdouts.
- [source](https://www.bwwb.org/)

### North Alabama Tennessee River PFAS Corridor (Huntsville & Florence): Legacy Fluoropolymer Plumes vs. Regional RO/GAC (2025)

- **Corridor:** Tennessee Valley (Madison, Morgan, Lawrence & Lauderdale Counties) · **Cities:** Huntsville, Florence (Tennessee River)
- **Standalone path:** Small valley water authorities drawing PFAS-impacted Tennessee River water downstream of Decatur fluoropolymer plants
- **Regional path:** Scale West Morgan–East Lawrence (WMEL) RO precedent & regional GAC/IX hubs across Huntsville/North Alabama growth corridor (cost not publicly released yet)
- **Outcome:** WMEL installed regional RO after historic Decatur PFOA/PFOS crisis; Huntsville & valley utilities planning 2029 EPA PFAS compliance
- **Why:** Decades of fluoropolymer manufacturing near Decatur left one of the Southeast's best-documented river PFAS corridors along the Tennessee River—forcing rural West Morgan–East Lawrence Water Authority to build a major RO plant. As Huntsville booms, coordinating river-intake PFAS barriers and regional wholesale sharing across Madison, Morgan, and Lauderdale counties beats fragmented small-system retrofits.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: compare shared Tennessee River GAC/RO treatment hubs against individual valley-authority retrofits under 4.0 ppt PFOA/PFOS and summer low-flow concentration spike holdouts.
- [source](https://www.mawss.com/)

## Hub notes and sources

**Birmingham Water Works — Shades Mountain, Putnam, Western & Carson Regional Filter Plants** (`birmingham_cahaba_mulberry_hub`)
  - Source water: Cahaba River / Lake Purdy, Mulberry Fork & Inland Lake (surface water)
  - Alabama's largest drinking-water network (~653k residents across Jefferson, Shelby, Blount, St. Clair & Walker counties), anchoring $85M–$115.6M in Lake Purdy dam and multi-plant modernization across four interconnected surface-water plants. [source](https://www.bwwb.org/)

**Mobile Area Water & Sewer System (MAWSS) — E.M. Stickney & H.E. Myers Plants** (`mobile_mawss_stickney_hub`)
  - Source water: Big Creek Lake (Converse Reservoir surface water)
  - Gulf Coast Alabama's primary surface-water hub (Stickney + Myers drawing Big Creek Lake), executing $13.9M–$64.0M in reservoir, filter, and transmission resilience upgrades with strong regional wholesale headroom. [source](https://www.mawss.com/)
