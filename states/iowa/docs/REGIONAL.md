# Iowa: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Iowa paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~246,055 hub residents with **+55 MGD** combined average-day firm headroom ($25M anchor capital, **$102/person**), paired with **2** priority regionalization corridor case studies ($25M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Central Iowa Water Works (CIWW) — Fleur Drive (75 MGD), McMullen (25 MGD), Saylorville (10->20 MGD) & A.C. Ward (10 MGD) | 12 | 65 / 108 MGD | 120 / 130 MGD | **55 MGD** | $25M ($102/person) |

## Standalone vs. regional engineering comparisons

### Central Iowa Water Works (CIWW): Suburban Well-Drilling & Nitrate Battles vs. 12-Member Regional Wholesale Production (2025)

- **Corridor:** Des Moines Metro (Polk, Dallas & Warren Counties) · **Cities:** Des Moines
- **Standalone path:** Core city bearing Raccoon/Des Moines River agricultural nitrate removal ($25M expansion) alone while suburbs build redundant plants ($25M)
- **Tracked standalone projects in `data/fixes.toml`:** $25M
- **Regional path:** Pool all 12 metro agencies under CIWW to share Fleur Drive (75 MGD), McMullen (25 MGD) & Saylorville UF/RO (10->20 MGD) capital & blending (cost not publicly released yet)
- **Outcome:** CIWW formally launched in 2024–2025, unifying regional wholesale production and governance across Des Moines and 11 suburban partners
- **Why:** Des Moines Water Works operates one of the world's largest ion-exchange nitrate-removal facilities to scrub agricultural tile-drainage runoff from the Raccoon and Des Moines Rivers—frequently spiking above the 10 mg/L federal MCL in spring. After years of governance friction with fast-growing suburbs, pooling all production assets into CIWW gave suburbs a board seat while spreading the heavy capital cost of RO/nitrate redundancy across the entire metro tax base.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize CIWW's four-plant blending dispatch (Fleur Drive ion-exchange + Saylorville 20 MGD UF/RO + McMullen + ASR wells) under spring 18+ mg/L Raccoon River nitrate spikes and 5.0 mg/L health-bar holdouts.
- [source](https://www.ciww.gov/)

### Iowa River-Valley Cities (Cedar Rapids, Davenport, Waterloo, Sioux City): Standalone Agricultural Nitrate/PFAS vs. Regional Rural Hubs (2025)

- **Corridor:** Cedar, Mississippi & Missouri River Corridors · **Cities:** Cedar Rapids, Davenport / Quad Cities (Iowa-American), Sioux City, Waterloo
- **Standalone path:** Small Iowa farming towns running aging shallow alluvial wells vulnerable to spring nitrate spikes, radium & PFAS
- **Regional path:** Pair Cedar Rapids/Davenport/Sioux City collector-well hubs with Iowa's rural water associations (Xenia/Iowa Lakes/SIRWA) & source-water wetlands (cost not publicly released yet)
- **Outcome:** Rural water associations connect thousands of farms, yet dozens of small municipal systems remain exposed to seasonal nitrate & deep-aquifer radium
- **Why:** Iowa sits at the epicenter of Midwest agricultural nitrate loading, and hundreds of small towns under 1,000 residents cannot afford standalone ion-exchange or RO plants plus brine disposal. Pairing major metro alluvial collector hubs and regional rural water associations with upstream saturated buffers/wetlands delivers safer water at a fraction of standalone small-town treatment costs.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: compare regional rural-water trunk connections and centralized nitrate/radium RO hubs against standalone town treatment plants plus watershed wetland-nitrate reduction credits.
- [source](https://www.dmww.com/)

## Hub notes and sources

**Central Iowa Water Works (CIWW) — Fleur Drive (75 MGD), McMullen (25 MGD), Saylorville (10->20 MGD) & A.C. Ward (10 MGD)** (`ciww_des_moines_regional`)
  - Source water: Raccoon & Des Moines Rivers (infiltration galleries/surface) plus alluvial & Jordan aquifers
  - One of the newest landmark regionalization models in the U.S.: 12 central Iowa water utilities pooled their production plants (120 MGD combined capacity, expanding Saylorville UF/RO from 10 to 20 MGD plus a $25M nitrate-removal expansion at Fleur Drive) into a single joint wholesale authority serving ~600,000+ metro residents. [source](https://www.ciww.gov/)
