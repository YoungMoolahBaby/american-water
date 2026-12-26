# Oregon: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Oregon paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~666,200 hub residents with **+40 MGD** combined average-day firm headroom ($2,460M–$2,560M anchor capital, **$3,693–3,843/person**), paired with **2** priority regionalization corridor case studies ($2,460M–$2,560M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Portland Water Bureau — Bull Run Filtration Facility (135 MGD, Expandable to 225 MGD) & Columbia South Shore Wells | 20 | 95 / 145 MGD | 135 / 225 MGD | **40 MGD** | $2,460M–$2,560M ($3,693/person) |

## Standalone vs. regional engineering comparisons

### Portland Metro Dual-Source Shift (Bull Run Filtration vs. Tualatin Valley Willamette Water Supply): Wholesale Exit vs. Regional Resilience (2026)

- **Corridor:** Multnomah, Washington & Clackamas Counties (Portland Metro) · **Cities:** Portland, Tualatin Valley (Beaverton / Aloha)
- **Standalone path:** Build two parallel multi-billion-dollar seismically hardened treatment grids (Bull Run $2.5B + Willamette $1.6B) as major suburbs leave Portland wholesale ($2,460M–$2,560M)
- **Tracked standalone projects in `data/fixes.toml`:** $2,460M–$2,560M
- **Regional path:** Pair Bull Run (135->225 MGD) + Willamette Water Supply Program (60->120 MGD) with bidirectional seismic interconnects across all metro partners (cost not publicly released yet)
- **Outcome:** Tualatin Valley Water District & Hillsboro launching Willamette Water Supply in 2026 as Portland builds Bull Run Filtration under federal deadline
- **Why:** Portland's historically unfiltered Bull Run supply triggered an EPA Cryptosporidium filtration mandate just as fast-growing Washington County suburbs (Tualatin Valley, Hillsboro, Beaverton) built their own $1.6B seismically resilient Willamette River supply. While dual river/watershed diversity gives the metro unmatched earthquake resilience, the loss of wholesale volume pushes steeper Bull Run capital rates onto Portland retail ratepayers.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize bidirectional seismic emergency transfers between Bull Run Filtration, Columbia South Shore wells, and the Willamette Water Supply Program under Cascadia M9.0 earthquake and wildfire-ash turbidity holdouts.
- [source](https://www.portland.gov/water)

### Mid-Willamette & High-Desert Corridors (Salem, Eugene, Bend): Cyanotoxin & Wildfire Risk vs. Interconnected Regional Plants (2025)

- **Corridor:** Willamette Valley (Salem, Eugene) & Central Oregon (Bend) · **Cities:** Salem, Eugene (EWEB), Bend
- **Standalone path:** Single-watershed municipal systems vulnerable to summer harmful algal blooms (2018 Salem cyanotoxin crisis) & Cascade wildfire runoff
- **Regional path:** Pair ozone/GAC algal-toxin barriers, ASR groundwater backup & regional Santiam/McKenzie/Deschutes interconnects (cost not publicly released yet)
- **Outcome:** Salem added ozone treatment + ASR backup after 2018 Detroit Lake cyanotoxin advisory; Eugene expanding secondary Willamette source
- **Why:** Salem's 2018 cyanotoxin 'do not drink' advisory (which hit ~200,000 people for weeks) and the 2020 Labor Day wildfires proved single-watershed Oregon utilities cannot rely on pristine snowmelt alone. Adding dual-source intakes, ozone/GAC barriers, and inter-city emergency ties protects small neighboring Santiam and McKenzie valley towns alongside core cities.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: evaluate ozone/GAC + ASR storage sizing for Salem and Eugene against severe wildfire-watershed turbidity and summer cyanotoxin (microcystin/cylindrospermopsin) holdouts.
- [source](https://www.portland.gov/water)

## Hub notes and sources

**Portland Water Bureau — Bull Run Filtration Facility (135 MGD, Expandable to 225 MGD) & Columbia South Shore Wells** (`portland_bull_run_hub`)
  - Source water: Bull Run Watershed (Mt. Hood surface water) plus Columbia South Shore backup wellfield
  - Oregon's flagship regional wholesale supplier (~1 million Portland and suburban wholesale residents across 19 partner utilities), building the $2.46B–$2.56B Bull Run 135-MGD filtration facility (scalable to 225 MGD) to remove Cryptosporidium and harden against wildfire turbidity and earthquakes. [source](https://www.portland.gov/water)
