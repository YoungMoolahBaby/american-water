# Washington: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Washington paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~373,047 hub residents with **+47 MGD** combined average-day firm headroom ($210M–$235M anchor capital, **$563–630/person**), paired with **2** priority regionalization corridor case studies ($210M–$235M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| City of Vancouver — Regional Orchards/Columbia Aquifer Wellfields & PFAS GAC Program | 2 | 28 / 56 MGD | 75 / 85 MGD | **47 MGD** | $210M–$235M ($563/person) |

## Standalone vs. regional engineering comparisons

### Southwest Washington Aquifer Corridor (Vancouver & Clark PUD): Per-Station PFAS GAC vs. Regional Wellfield Consolidation (2025)

- **Corridor:** Clark County / Lower Columbia Basin (Vancouver & Clark Public Utilities) · **Cities:** Vancouver, WA, Clark County (Clark Public Utilities)
- **Standalone path:** Retrofit every distributed municipal & PUD groundwater station individually with GAC vessels ($210M–$235M Vancouver program) ($210M–$235M)
- **Tracked standalone projects in `data/fixes.toml`:** $210M–$235M
- **Regional path:** Coordinate Vancouver and Clark PUD regional PFAS treatment, shared carbon-reactivation contracts & Paradise Point Columbia alluvial supply (cost not publicly released yet)
- **Outcome:** Vancouver executing multi-station GAC retrofits ahead of 2029 EPA MCL while Clark PUD scales regional Columbia alluvial production
- **Why:** Both Vancouver and Clark Public Utilities pump from shared Clark County aquifers facing widespread urban/industrial PFAS detections alongside rapid suburban growth. Coordinating regional treatment hubs, shared GAC changeout contracts, and clean Columbia River collector-well supplies lowers duplicate peak-capacity capex across the county.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: optimize centralized vs. per-station GAC vessel placement across Vancouver and Clark PUD under EPA 4.0 ppt PFOA/PFOS (2.0 ppt Danish stretch) and summer irrigation peak holdouts.
- [source](https://www.cityofvancouver.us/)

### Puget Sound Cascade Watersheds (Seattle Cedar/Tolt 172 MGD Firm & Tacoma Green River) vs. Inland Groundwater (Spokane) (2025)

- **Corridor:** Central Puget Sound (Seattle, Tacoma) & Spokane Valley–Rathdrum Prairie Aquifer · **Cities:** Seattle, Tacoma, Spokane
- **Standalone path:** Suburban Puget Sound cities relying on shallow urban wells vulnerable to PFAS & low summer baseflow
- **Regional path:** Leverage Seattle Public Utilities (172 MGD firm Cedar/Tolt yield, ~115 MGD avg) & Tacoma Water regional wholesale pipelines (Cascade Water Alliance) (cost not publicly released yet)
- **Outcome:** Seattle & Tacoma wholesale grids already serve ~2M+ Puget Sound residents with low-PFAS Cascade snowmelt; Spokane relies on sole-source aquifer
- **Why:** Seattle Public Utilities (Cedar + Tolt = 172 MGD firm yield serving 1.5M+ via 19 wholesale partners) and Tacoma Water's Regional Water Supply System demonstrate how protected mountain-watershed wholesale authorities eliminate suburban PFAS and water-quality compliance risk. Preserving snowpack storage and seismic transmission resilience—while protecting Spokane's sole-source aquifer from industrial/AFFF plumes—are Washington's core L4 priorities.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: stress-test Seattle/Tacoma regional Cascade transmission interconnects under Cascadia Subduction Zone seismic pipe-break and low-snowpack climate drought holdouts.
- [source](https://www.seattle.gov/utilities)

## Hub notes and sources

**City of Vancouver — Regional Orchards/Columbia Aquifer Wellfields & PFAS GAC Program** (`vancouver_wa_clark_aquifer_hub`)
  - Source water: Troutdale & Orchards regional groundwater aquifers
  - Southwest Washington's largest municipal groundwater hub serving ~373,000 Vancouver/Clark County residents, deploying a $210M–$235M system-wide Granular Activated Carbon (GAC) filtration program across affected water stations to meet EPA's 4 ppt PFAS MCL. [source](https://www.cityofvancouver.us/)
