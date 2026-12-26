# Missouri: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Missouri paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 2 core regional hub(s) covering ~1,415,709 hub residents with **+405 MGD** combined average-day firm headroom ($584M–$685M anchor capital, **$413–484/person**), paired with **2** priority regionalization corridor case studies ($584M–$685M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| City of St. Louis Water Division — Chain of Rocks & Howard Bend Plants | 2 | 120 / 175 MGD | 360 / 380 MGD | **240 MGD** | $500M ($1,641/person) |
| Missouri American Water — St. Louis County Regional Plants (Central, North, South & Meramec) | 88 | 165 / 260 MGD | 330 / 360 MGD | **165 MGD** | $84M–$185M ($76/person) |

## Standalone vs. regional engineering comparisons

### St. Louis City–County Water Divide: 240+ MGD Idle City Capacity & $500M LSLR vs. Integrated Regional Grid (2025)

- **Corridor:** Greater St. Louis (City of St. Louis & St. Louis County) · **Cities:** St. Louis City, St. Louis & St. Charles Counties (Missouri American Water)
- **Standalone path:** Operate two separate 300+ MGD river networks side-by-side while St. Louis City bears $500M urban lead replacement on 300k residents ($584M–$685M)
- **Tracked standalone projects in `data/fixes.toml`:** $584M–$685M
- **Regional path:** Pair wholesale surplus river-plant integration & Missouri DNR IIJA lead principal forgiveness across both sides of the city-county line (cost not publicly released yet)
- **Outcome:** City and Missouri American executing separate LSLR/main programs with minimal wholesale operational pooling
- **Why:** St. Louis City's Chain of Rocks and Howard Bend plants were sized for an 850,000-person industrial city and now serve ~300,000 residents—leaving massive spare capacity next door to St. Louis County's separate 88-municipality network. Coordinating regional emergency backup and concentrating federal IIJA forgiveness on the city's dense lead-line core avoids ratepayer collapse.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: evaluate bidirectional St. Louis City–County emergency wholesale transfers and pooled LSLR crew dispatch under Mississippi/Missouri River flood turbidity and 2037 LCRI holdouts.
- [source](https://www.stlouis-mo.gov/government/departments/public-utilities/water/)

### Kansas City (240 MGD Missouri River Hub) & Ozarks/Mid-Missouri Growth (Springfield, Columbia): Karst & Aquifer Stress vs. Regional Hubs (2025)

- **Corridor:** Kansas City Metro, Mid-Missouri (Columbia) & Ozarks Plateau (Springfield) · **Cities:** Kansas City (KC Water), Springfield, MO, Columbia, MO
- **Standalone path:** Small rural Missouri towns & Ozark karst-aquifer systems facing nitrate, radium & drought vulnerability
- **Regional path:** Leverage KC Water (240 MGD Missouri River + alluvial wells) wholesale capacity & Tri-State/Ozarks regional surface reservoir partnerships (cost not publicly released yet)
- **Outcome:** KC Water wholesales across metro suburbs; Springfield/Ozarks advancing regional Stockton/Table Rock surface-water partnerships
- **Why:** Kansas City's 240 MGD river+alluvial plant anchors western Missouri wholesale supply, whereas the booming Ozarks plateau sits atop fractured karst limestone vulnerable to rapid contamination and regional aquifer drawdown. Expanding joint regional surface-water pipelines across southwest and mid-Missouri prevents small towns from running out of safe groundwater.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: compare Ozarks regional surface-water wholesale pipelines (Stockton/Fellows Lake) against standalone karst-well treatment under Midwest multi-year drought and agricultural DBP/nitrate holdouts.
- [source](https://www.kcwater.us/)

## Hub notes and sources

**City of St. Louis Water Division — Chain of Rocks & Howard Bend Plants** (`st_louis_city_rivers_hub`)
  - Source water: Mississippi River (Chain of Rocks) & Missouri River (Howard Bend)
  - One of the Midwest's largest dual-river treatment hubs (360–380 MGD combined capacity operating with >200 MGD average headroom), confronting a massive $500M legacy private lead service line replacement backlog on a shrunk urban population base. [source](https://www.stlouis-mo.gov/government/departments/public-utilities/water/)

**Missouri American Water — St. Louis County Regional Plants (Central, North, South & Meramec)** (`moam_st_louis_county_hub`)
  - Source water: Missouri River & Meramec River (surface water)
  - Multi-plant regional investor-owned network serving ~1.1 million residents across 88 St. Louis County municipalities, backed by $84M–$185M in EPA WIFIA-assisted main replacement and lead abatement. [source](https://www.amwater.com/moaw/)
