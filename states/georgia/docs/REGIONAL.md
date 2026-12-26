# Georgia: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Georgia paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~1,089,893 hub residents with **+75 MGD** combined average-day firm headroom ($320M anchor capital, **$294/person**), paired with **2** priority regionalization corridor case studies ($320M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Atlanta Dept. of Watershed Management — Hemphill (137 MGD), Chattahoochee (65 MGD) & Bellwood Quarry Reserve | 5 | 105 / 145 MGD | 180 / 202 MGD | **75 MGD** | $320M ($294/person) |

## Standalone vs. regional engineering comparisons

### Metro Atlanta Chattahoochee/Lake Lanier Basin (Atlanta & Gwinnett County): Tri-State Water Wars & Aging Trunk Mains vs. Regional Redundancy (2025)

- **Corridor:** Metropolitan North Georgia Water Planning District (Fulton, DeKalb, Gwinnett & Cobb) · **Cities:** Atlanta, Gwinnett County (Metro Atlanta)
- **Standalone path:** Fragmented county distribution grids & century-old unlooped Atlanta transmission mains ($320M Bellwood raw-water reserve anchor) ($320M)
- **Tracked standalone projects in `data/fixes.toml`:** $320M
- **Regional path:** Pair Atlanta's 2.4-Bgal Bellwood Quarry reserve + Gwinnett's 225 MGD Lake Lanier plants with high-capacity inter-county emergency interconnects & DMA leak control (cost not publicly released yet)
- **Outcome:** Bellwood Quarry storage operating; May 2024 Atlanta major trunk-main ruptures underscored urgent distribution-looping and interconnect needs
- **Why:** Metro Atlanta sits high in the tiny headwaters of the Chattahoochee River with no major groundwater aquifer beneath it—making Lake Lanier allocation, Bellwood Quarry storage, and Gwinnett/Cobb/Atlanta cross-county interconnects vital. While Bellwood solved raw-water drought risk, Atlanta's May 2024 main breaks proved raw-water storage must be matched by redundant treated-water transmission loops and active leak control.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize Atlanta–Gwinnett–DeKalb bidirectional treated-water interconnects, Bellwood Quarry drought drawdown, and high-risk cast-iron trunk replacement under 100-year Apalachicola-Chattahoochee-Flint drought holdouts.
- [source](https://www.atlantawatershed.org/)

### Coastal & Fall-Line Georgia (Savannah, Augusta, Columbus) & NW Georgia Carpet-Corridor PFAS: Standalone Plants vs. Regional Surface Hubs (2025)

- **Corridor:** Savannah/Floridan Coast, Savannah River (Augusta) & Chattahoochee Fall Line (Columbus) · **Cities:** Savannah, Augusta (Richmond County), Columbus, GA
- **Standalone path:** Coastal Floridan Aquifer pumping driving saltwater intrusion (Savannah/Hilton Head) + NW Georgia Coosa Basin industrial PFAS
- **Regional path:** Expand Savannah River surface-water wholesale (I&D plant) to relieve coastal Floridan wells & pool regional GAC/RO PFAS treatment (cost not publicly released yet)
- **Outcome:** Georgia EPD capping coastal Floridan Aquifer permits, pushing Savannah/Bryan/Effingham growth onto regional surface-water pipelines
- **Why:** Georgia's coastal industrial boom (Savannah/Bryan County) runs straight into Floridan Aquifer saltwater-intrusion caps, requiring regional Savannah River surface-water pipelines, while Northwest Georgia's legacy carpet-manufacturing corridor (Rome/Calhoun) faces steep river PFAS GAC/RO costs that smaller valley utilities cannot shoulder independently.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: optimize Coastal Georgia surface-water vs. Floridan Aquifer blending ratios under EPD saltwater-intrusion permit caps and industrial/residential demand growth holdouts.
- [source](https://www.atlantawatershed.org/)

## Hub notes and sources

**Atlanta Dept. of Watershed Management — Hemphill (137 MGD), Chattahoochee (65 MGD) & Bellwood Quarry Reserve** (`atlanta_chattahoochee_bellwood_hub`)
  - Source water: Chattahoochee River (180 MGD permitted withdrawal) backed by 2.4-Bgal Bellwood Quarry raw-water storage
  - Metro Atlanta's flagship urban hub (~1.1M daytime/resident service population), anchored by the $320M Bellwood Quarry 5-mile deep rock tunnel that expanded Atlanta's emergency raw-water reserve from 3 days to >30 days—critical after 2024 aging-main failures. [source](https://www.atlantawatershed.org/)
