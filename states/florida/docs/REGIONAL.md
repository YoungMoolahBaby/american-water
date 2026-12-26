# Florida: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Florida paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 2 core regional hub(s) covering ~3,111,346 hub residents with **+154 MGD** combined average-day firm headroom ($437M–$495M anchor capital, **$140–159/person**), paired with **2** priority regionalization corridor case studies ($437M–$495M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Tampa Bay Water — Regional Surface Water Treatment Plant & Blended Supply Grid | 6 | 95 / 115 MGD | 120 / 132.5 MGD | **25 MGD** | $181M–$239M ($247/person) |
| Miami-Dade WASD — Alexander Orr, Hialeah/Preston & Brackish Floridan RO Regional Grid | 15 | 335 / 395 MGD | 464 / 464 MGD | **129 MGD** | $256M ($108/person) |

## Standalone vs. regional engineering comparisons

### Tampa Bay Regional Surface/Desal Grid vs. Central Florida Floridan Aquifer Over-Pumping (2025)

- **Corridor:** Tampa Bay Tri-County & I-4 Central Florida Corridor (Tampa, Orlando) · **Cities:** Tampa, Orlando (OUC)
- **Standalone path:** Individual county wellfields competing over depleted Floridan Aquifer springs & wetlands ($181M–$239M Tampa expansion anchor) ($181M–$239M)
- **Tracked standalone projects in `data/fixes.toml`:** $181M–$239M
- **Regional path:** Pool regional alternative water supplies (surface reservoir + brackish/seawater desal + reclaimed water) under unified wholesale governance (cost not publicly released yet)
- **Outcome:** Tampa Bay Water broke ground on its +12.5 MGD surface plant expansion; Central Florida Water Initiative (CFWI) coordinating regional caps
- **Why:** Before Tampa Bay Water pooled Hillsborough, Pinellas, and Pasco counties plus Tampa, St. Petersburg, and New Port Richey into one wholesale authority, standalone groundwater pumping dried lakes and sparked costly litigation. Pooling surface skimming, a 15.5-billion-gallon off-stream reservoir, and desal cut regional groundwater withdrawals in half—providing the blueprint Central Florida utilities now need as Floridan Aquifer limits bind.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize Tampa Bay surface-reservoir storage, desal energy dispatch, and Central Florida brackish RO + reclaimed-water offsets under multi-year El Nino/La Nina drought and TOC/DBP holdouts.
- [source](https://www.tampabaywater.org/)

### South & Northeast Florida Coastal Aquifers (Miami-Dade, Palm Beach, Jacksonville): Shallow Wells vs. Regional RO & Reuse (2025)

- **Corridor:** Atlantic Coastal Corridor (Miami-Dade, Palm Beach & Duval Counties) · **Cities:** Miami-Dade (MDWASA), Palm Beach County, Jacksonville (JEA Major Grid)
- **Standalone path:** Standalone municipal lime-softening plants drawing vulnerable shallow Biscayne/surficial wells ($256M Hialeah/Preston anchor) ($256M)
- **Tracked standalone projects in `data/fixes.toml`:** $256M
- **Regional path:** Regionalize brackish Upper Floridan RO, membrane softening & indirect potable reuse while hardening coastal grids against sea-level rise (cost not publicly released yet)
- **Outcome:** Miami-Dade WASD upgrading Hialeah/Preston + brackish RO; Florida already leads the nation at ~58% wastewater reuse
- **Why:** Rising sea levels and heavy coastal pumping push saltwater inland into South Florida's shallow Biscayne Aquifer while urban runoff and legacy AFFF plumes introduce PFAS and DBP precursors. Regional membrane/RO plants and deep-well salinity barriers require county-scale capital and concentrate-disposal permits that smaller coastal municipalities cannot finance alone.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: optimize Biscayne freshwater vs. Upper Floridan brackish RO blending ratios and deep-injection brine disposal across Southeast Florida under +2 ft sea-level saltwater-intrusion and hurricane power-loss holdouts.
- [source](https://www.miamidade.gov/global/water/home.page)

## Hub notes and sources

**Tampa Bay Water — Regional Surface Water Treatment Plant & Blended Supply Grid** (`tampa_bay_water_regional`)
  - Source water: Hillsborough/Alafia Rivers, Tampa Bypass Canal, 15.5-Bgal C.W. Bill Young Reservoir, seawater desal & wellfields
  - America's premier interlocal regional water authority: created in 1998 to end Tampa Bay's groundwater 'water wars,' blending surface skimming (120 MGD plant expanding by +12.5 MGD via a $181M–$239M project), seawater desalination, and managed wellfields for 2.5M+ residents across Hillsborough, Pinellas, and Pasco counties. [source](https://www.tampabaywater.org/)

**Miami-Dade WASD — Alexander Orr, Hialeah/Preston & Brackish Floridan RO Regional Grid** (`miami_dade_wasd_hub`)
  - Source water: Biscayne Aquifer (fresh) & Upper Floridan Aquifer (brackish RO blending)
  - Southeast Florida's 464 MGD permitted regional backbone supplying ~2.4 million retail and wholesale residents, pairing $256M in Hialeah/Preston plant modernization with brackish Upper Floridan RO to relieve saltwater-threatened Biscayne Aquifer wellfields. [source](https://www.miamidade.gov/global/water/home.page)
