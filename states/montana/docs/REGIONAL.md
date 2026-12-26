# Montana: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Montana paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 2 core regional hub(s) covering ~170,000 hub residents with **+49.5 MGD** combined average-day firm headroom ($108.7M–$190.7M anchor capital, **$639–1,122/person**), paired with **2** priority regionalization corridor case studies ($108.7M–$190.7M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| City of Billings — Gerald D. Underwood (60 MGD) & West End Fraser-O'Donnell (18 MGD) Plants | 3 | 24 / 50 MGD | 60 / 78 MGD | **36 MGD** | $68M–$150M ($596/person) |
| City of Bozeman — Sourdough Canyon Membrane-Filtration Water Treatment Plant | 2 | 8.5 / 17.5 MGD | 22 / 36 MGD | **13.5 MGD** | $40.7M ($727/person) |

## Standalone vs. regional engineering comparisons

### Yellowstone & Gallatin Growth Corridors (Billings & Bozeman): Single-Intake Spill/Wildfire Risk vs. Dual-Plant Regional Hubs (2025)

- **Corridor:** Yellowstone County (Billings/Lockwood) & Gallatin Valley (Bozeman/Belgrade) · **Cities:** Billings, Bozeman
- **Standalone path:** Rely on one river intake (vulnerable to Yellowstone oil spills/ice jams) & fragmented exempt-well suburban sprawl ($108.7M–$190.7M anchors) ($108.7M–$190.7M)
- **Tracked standalone projects in `data/fixes.toml`:** $108.7M–$190.7M
- **Regional path:** Pair Billings' dual-plant/off-stream storage redundancy & Bozeman's scalable membrane hub with regional fringe water-district hookups (cost not publicly released yet)
- **Outcome:** Billings building West End 18 MGD plant + storage lakes; Bozeman operating Sourdough membrane plant while managing rapid Gallatin growth
- **Why:** Past Yellowstone River pipeline spills (2011, 2015) and sub-zero ice jams proved a single river intake puts Billings at acute outage risk, while booming Gallatin Valley subdivisions drill thousands of unregulated exempt wells that deplete streamflows and lack nitrate/arsenic treatment. Off-stream storage plus municipal regional hookups protect both reliability and water quality.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: optimize Billings West End off-stream storage days-of-autonomy against Yellowstone spill/ice-jam shutdowns and evaluate Bozeman–Belgrade regional transmission vs. exempt-well subdivisions.
- [source](https://www.billingsmtpublicworks.gov/)

### Western Valleys & Hi-Line Plains (Missoula, Great Falls, Kalispell & Rural Authorities): Regional Rural Pipelines vs. Isolated Wells (2025)

- **Corridor:** Missoula/Flathead Valleys, Upper Missouri (Great Falls) & Northern Montana Hi-Line · **Cities:** Missoula, Great Falls, Kalispell
- **Standalone path:** Small Plains towns & rural subdivisions on high-arsenic, high-TDS/sulfate shallow wells + aging legacy mains (Missoula/Great Falls)
- **Regional path:** Pair municipal leak-reduction & PFAS/arsenic upgrades with federal Bureau of Reclamation regional pipelines (North Central MT & Dry-Redwater) (cost not publicly released yet)
- **Outcome:** North Central Montana Regional Water System (Rocky Boy's / Hi-Line) expanding federal wholesale lines across rural & Tribal communities
- **Why:** Montana's vast distances make federal Reclamation regional water authorities (like the North Central Montana / Rocky Boy's pipeline and Fort Peck–Dry Prairie system) the only way small Hi-Line and Tribal towns can escape brackish, arsenic-prone groundwater—while western valleys like Missoula (which municipalized its leaky private utility in 2017) focus on cutting 30%+ pipe leakage.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: benchmark Missoula/Great Falls DMA leak-reduction capex vs. rural Montana regional pipeline per-mile cold-climate burial economics under -35F freeze-depth holdouts.
- [source](https://www.bozeman.net/)

## Hub notes and sources

**City of Billings — Gerald D. Underwood (60 MGD) & West End Fraser-O'Donnell (18 MGD) Plants** (`billings_yellowstone_dual_hub`)
  - Source water: Yellowstone River (surface water + West End off-stream storage lakes)
  - Montana's largest drinking-water hub (60 MGD Underwood plant + new $68M–$150M 18 MGD West End membrane plant backed by off-stream storage lakes), eliminating single-intake Yellowstone River oil-spill and ice-jam vulnerability for ~114k+ Yellowstone County residents. [source](https://www.billingsmtpublicworks.gov/)

**City of Bozeman — Sourdough Canyon Membrane-Filtration Water Treatment Plant** (`bozeman_sourdough_membrane_hub`)
  - Source water: Hyalite Creek, Sourdough Creek & Lyman Creek (mountain surface water + springs)
  - Gallatin Valley's modern membrane-filtration anchor ($40.7M Sourdough plant expandable to 36 MGD), serving Montana's fastest-growing metro corridor where snowpack drought and suburban sprawl strain fragmented rural wells. [source](https://www.bozeman.net/)
