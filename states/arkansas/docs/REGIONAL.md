# Arkansas: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Arkansas paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 2 core regional hub(s) covering ~484,853 hub residents with **+157 MGD** combined average-day firm headroom ($530M–$770M anchor capital, **$1,093–1,588/person**), paired with **2** priority regionalization corridor case studies ($530M–$770M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Central Arkansas Water — Jack H. Wilson (133->150 MGD) & Ozark Point (24 MGD) Plants | 22 | 65 / 105 MGD | 157 / 174 MGD | **92 MGD** | $230M ($624/person) |
| Beaver Water District — Northwest Arkansas Wholesale Plant (140 MGD -> +80 MGD Expansion) | 4 | 75 / 115 MGD | 140 / 220 MGD | **65 MGD** | $300M–$540M ($2,577/person) |

## Standalone vs. regional engineering comparisons

### Central Arkansas Water & Beaver Water District: Two National Models for Metro Wholesale & Rural Consolidation (2025)

- **Corridor:** Central Arkansas (Little Rock Metro) & Northwest Arkansas (Fayetteville–Springdale–Bentonville) · **Cities:** Little Rock (Central Arkansas Water), Fayetteville, AR, Springdale
- **Standalone path:** Four booming NWA cities & 20+ Central AR suburbs building competing smaller plants ($530M–$770M unified expansion anchors) ($530M–$770M)
- **Tracked standalone projects in `data/fixes.toml`:** $530M–$770M
- **Regional path:** Scale CAW's voluntary acquisition of distressed neighboring districts & BWD's 4-city wholesale +80 MGD plant to lock in regional clean-lake supply (cost not publicly released yet)
- **Outcome:** CAW has absorbed multiple failing small water systems (e.g., Maumelle, Paron-Owensville); BWD building new 80 MGD second plant for NWA
- **Why:** Arkansas proves regionalization works in both slow-growth and hyper-growth metros: Central Arkansas Water protects Lake Maumelle's watershed and steadily absorbs distressed rural neighbors under Arkansas's Act 605 rate/sustainability reforms, while Beaver Water District pools four competing Northwest Arkansas cities onto one world-class Ozark reservoir wholesale hub.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize BWD's +80 MGD second plant staging + raw-water intake redundancy against NWA growth projections and model CAW rural-system absorption capex/rate impacts.
- [source](https://www.carkw.com/)

### Eastern Arkansas Delta & River Valley (Jonesboro, Fort Smith & Rural Delta Towns): Shrinking Small Systems & High Leaks (2025)

- **Corridor:** Mississippi Alluvial Delta (Jonesboro/East AR) & Arkansas River Valley (Fort Smith) · **Cities:** Fort Smith, Jonesboro
- **Standalone path:** Small Delta municipal systems with 35%–50% leaks, chronic boil-water orders & declining Mississippi River Valley Alluvial Aquifer levels
- **Regional path:** Use Arkansas Natural Resources Division (ANRD) ARPA/DWSRF grants to consolidate distressed Delta systems & protect alluvial groundwater (cost not publicly released yet)
- **Outcome:** Arkansas Act 605 requiring rate studies and asset-management plans for every public utility; Delta regional consolidation remains early-stage
- **Why:** While Central and Northwest Arkansas thrive on regional lake hubs, small Delta towns suffer from population loss, heavy agricultural depletion of the Mississippi River Valley Alluvial Aquifer, and underfunded mains. Arkansas's Act 605 fiscal-sustainability rules provide the legal hook to merge failing Delta systems into regional county hubs when paired with DWSRF principal forgiveness.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: prioritize Delta regional pipe interconnections and DMA leak-reduction repairs across small alluvial-aquifer towns under Act 605 affordability and agricultural aquifer-decline holdouts.
- [source](https://www.bwdh2o.org/)

## Hub notes and sources

**Central Arkansas Water — Jack H. Wilson (133->150 MGD) & Ozark Point (24 MGD) Plants** (`caw_central_arkansas_hub`)
  - Source water: Lake Maumelle & Lake Winona (protected Ouachita Mountain watersheds)
  - Arkansas's flagship regional public utility serving ~500,000 residents across Little Rock, North Little Rock, and 20+ Pulaski/Saline/Grant county communities—investing $230M in the Jack H. Wilson plant overhaul (scaling toward 150 MGD) and actively absorbing distressed neighboring rural systems. [source](https://www.carkw.com/)

**Beaver Water District — Northwest Arkansas Wholesale Plant (140 MGD -> +80 MGD Expansion)** (`beaver_water_district_nwa_hub`)
  - Source water: Beaver Lake (White River Ozark impoundment)
  - Northwest Arkansas's powerhouse wholesale district supplying Fayetteville, Springdale, Rogers, and Bentonville (~400k+ booming metro residents), launching a $300M–$540M new 80-MGD second treatment plant to stay ahead of rapid population growth. [source](https://www.bwdh2o.org/)
