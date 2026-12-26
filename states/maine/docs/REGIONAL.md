# Maine: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Maine paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~135,068 hub residents with **+29 MGD** combined average-day firm headroom ($12M anchor capital, **$89/person**), paired with **2** priority regionalization corridor case studies ($12M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Portland Water District — Sebago Lake Regional Watershed & Ozone/UV Facility | 11 | 21 / 32 MGD | 50 / 55 MGD | **29 MGD** | $12M ($89/person) |

## Standalone vs. regional engineering comparisons

### Southern Maine Coastal Corridor (Portland Sebago, Biddeford-Saco & Sanford): Biosolids/AFFF PFAS vs. Regional Surface Water (2025)

- **Corridor:** Cumberland & York Counties (Southern Maine) · **Cities:** Portland, ME, Biddeford & Saco (Maine Water Co.), Sanford
- **Standalone path:** Small coastal/York County wellfields & private bedrock wells hit by biosolids/AFFF PFAS and natural arsenic ($12M PWD disinfection anchor) ($12M)
- **Tracked standalone projects in `data/fixes.toml`:** $12M
- **Regional path:** Protect Sebago Lake watershed filtration waiver & expand Southern Maine Regional Water Council interconnects (Portland, Biddeford/Saco, Kennebunk, Sanford) (cost not publicly released yet)
- **Outcome:** Southern Maine Regional Water Council coordinating cross-utility interconnects; Sanford & rural districts adding PFAS GAC/IX
- **Why:** Maine enacted the nation's first statewide ban on PFAS-contaminated biosolids land-spreading after farm and residential well contamination spread across rural counties, while ~42% of Mainers rely on untested private bedrock wells prone to natural arsenic and radon. Extending Southern Maine Regional Water Council interconnections from Sebago Lake and Saco River hubs delivers clean surface water far more reliably than isolated rural well retrofits.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: compare Southern Maine Regional Water Council wholesale tie-ins from Sebago Lake against standalone town PFAS GAC/IX plants under Maine's 20 ppt PFAS6 / EPA 4.0 ppt MCL and watershed-waiver protection holdouts.
- [source](https://www.pwd.org/)

### Central & Eastern Maine (Bangor, Waterville/Kennebec & Rural Towns): Tiny Water Districts & Untested Bedrock Wells (2025)

- **Corridor:** Penobscot & Kennebec Valleys (Bangor, Waterville, Augusta) · **Cities:** Bangor, Waterville (Kennebec Water District)
- **Standalone path:** Dozens of shrinking rural Maine quasi-municipal water districts (<500 connections) + ~42% statewide private wells with high arsenic/radon/PFAS
- **Regional path:** Consolidate adjacent valley districts under Kennebec/Bangor regional hubs & scale Maine CDC free private-well testing + POU arsenic/PFAS rebates (cost not publicly released yet)
- **Outcome:** Maine PUC/DWSRF funding targeted consolidations and private-well PFAS relief, yet rural operator shortages persist
- **Why:** Outside Greater Portland, Maine's water map is dotted with century-old village water districts facing declining customer counts, frost-heave main breaks, and certified-operator retirements. Pairing regional hub management (Bangor, Kennebec Water District) with targeted state subsidies for rural private-well arsenic/PFAS filters addresses both public and private gaps honestly.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: evaluate shared-operator regional water districts and targeted main consolidation vs. subsidized NSF-58 POU RO programs for dispersed rural Maine households under deep-frost burial cost holdouts.
- [source](https://www.pwd.org/)

## Hub notes and sources

**Portland Water District — Sebago Lake Regional Watershed & Ozone/UV Facility** (`pwd_sebago_lake_hub`)
  - Source water: Sebago Lake (protected unfiltered surface water with ozone + UV disinfection)
  - Maine's flagship regional water supplier (~200,000+ residents across 11 Greater Portland communities — roughly one-sixth of the entire state), leveraging Sebago Lake's federal filtration waiver and $12M Standish ozone+UV disinfection plant for ultra-low-cost, near-zero-PFAS water. [source](https://www.pwd.org/)
