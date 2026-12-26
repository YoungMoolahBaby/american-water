# Indiana: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Indiana paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~880,345 hub residents with **+95 MGD** combined average-day firm headroom ($490M–$500M anchor capital, **$557–568/person**), paired with **2** priority regionalization corridor case studies ($490M–$500M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Citizens Energy Group — Indianapolis White River & Fall Creek Regional System | 12 | 135 / 195 MGD | 230 / 255 MGD | **95 MGD** | $490M–$500M ($557/person) |

## Standalone vs. regional engineering comparisons

### Central Indiana Regional Water Supply & Indianapolis LSLR: Ring-Suburb Aquifer Stress vs. Integrated Surface Expansion (2025)

- **Corridor:** Marion, Hamilton, Hendricks & Boone Counties (Central Indiana) · **Cities:** Indianapolis (Citizens Water)
- **Standalone path:** Pace Indianapolis 55k–75k lead line replacement ($490M–$500M) separately from booming ring-suburb industrial/residential water quests ($490M–$500M)
- **Tracked standalone projects in `data/fixes.toml`:** $490M–$500M
- **Regional path:** Coordinate Citizens Reservoir + White River North (34 -> 59 MGD) regional capacity with Indiana Finance Authority pooled LSLR financing (cost not publicly released yet)
- **Outcome:** Citizens expanding White River North WTP and Citizens Reservoir while executing multi-year Marion County LSLR
- **Why:** Central Indiana's rapid suburban and industrial growth (including Boone/Hamilton County corridors) outstrips local groundwater yields, sparking high-cost inter-basin transfer debates, while Indianapolis proper still carries one of the Midwest's largest legacy lead service line inventories. Aligning regional wholesale growth revenues with Indiana Finance Authority DWSRF/IIJA principal forgiveness prevents core-city ratepayers from bearing LSLR costs alone.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize White River North (59 MGD) + Citizens Reservoir peak storage against suburban wholesale transfers while scheduling Marion County LSLR zones to maximize lead-risk reduction per DWSRF dollar.
- [source](https://www.citizensenergygroup.com/)

### Northern Indiana Lake Michigan & Three Rivers Hubs vs. Legacy Industrial Distribution & Small Groundwater Towns (2025)

- **Corridor:** Lake Michigan Shore (Northwest Indiana), South Bend & Fort Wayne · **Cities:** Fort Wayne, Northwest Indiana / Gary (INAW), South Bend
- **Standalone path:** Fragmented Northwest Indiana municipal distribution systems & aging industrial-era lead/PFAS plumes
- **Regional path:** Consolidate small Lake/Porter County systems onto Lake Michigan surface-water wholesale & Fort Wayne Three Rivers (72 MGD) regional capacity (cost not publicly released yet)
- **Outcome:** Fort Wayne (72 MGD Three Rivers) and Indiana American Water NW IN operate large hubs while smaller neighboring systems face rising compliance costs
- **Why:** Lake Michigan and Fort Wayne's 72 MGD Three Rivers Filtration Plant provide abundant surface-water capacity across northern Indiana, yet legacy industrial cities (Gary, Hammond, East Chicago, South Bend) confront dense lead service lines, aging mains, and localized PFAS/arsenic groundwater detections in surrounding towns. Regional wholesale interconnection paired with coordinated LSLR lowers per-customer compliance costs across small Great Lakes-basin systems.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: compare wholesale Lake Michigan / Three Rivers regional interconnections against standalone PFAS/arsenic wellhead retrofits across northern Indiana counties under Great Lakes Compact boundary and cold-weather main-break holdouts.
- [source](https://utilities.cityoffortwayne.org/)

## Hub notes and sources

**Citizens Energy Group — Indianapolis White River & Fall Creek Regional System** (`citizens_indianapolis_white_river`)
  - Source water: White River, Geist & Morse Reservoirs, and Eagle Creek (surface water + alluvial wells)
  - Central Indiana's public-trust multi-plant hub serving Marion County and surrounding ring suburbs—anchored by the White River North WTP expansion (34 MGD rising to 59 MGD by 2028) and the $490M–$500M citywide program to remove 55,000–75,000 lead service lines. [source](https://www.citizensenergygroup.com/)
