# Vermont: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Vermont paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~13,250 hub residents with **+2.5 MGD** combined average-day firm headroom ($40M–$45M anchor capital, **$3,019–3,396/person**), paired with **2** priority regionalization corridor case studies ($40M–$45M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Town of Bennington — Municipal Surface/Well Hub & Saint-Gobain PFOA Extension Grid | 2 | 2 / 3.2 MGD | 4.5 / 5 MGD | **2.5 MGD** | $40M–$45M ($3,019/person) |

## Standalone vs. regional engineering comparisons

### Bennington Industrial PFOA Plume: Perpetual Private-Well Filters vs. Polluter-Funded Municipal Water Extensions (2025)

- **Corridor:** Bennington County (Bennington & North Bennington) · **Cities:** Bennington
- **Standalone path:** Maintain hundreds of individual household POET carbon tanks indefinitely across rural Bennington ($40M–$45M municipal extension anchor) ($40M–$45M)
- **Tracked standalone projects in `data/fixes.toml`:** $40M–$45M
- **Regional path:** Extend municipal water trunk mains under Vermont DEC consent decree (paid by responsible polluter) to permanently retire contaminated private wells (cost not publicly released yet)
- **Outcome:** West and East Bennington municipal line extensions completed/operating under landmark Saint-Gobain settlement
- **Why:** When PTFE coating stacks contaminated hundreds of private wells across Bennington with PFOA, Vermont proved that forcing the polluter to fund permanent municipal water main extensions—and tightening Vermont's legal limit to 20 ppt PFAS5—eliminates multi-decade homeowner filter-failure risk.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: benchmark rural New England municipal main extension cost-per-home against 30-year NPV of monitored POET GAC maintenance under Vermont's 20 ppt PFAS5 / EPA 4.0 ppt PFOA holdouts.
- [source](https://dec.vermont.gov/)

### Champlain Water District (25 MGD Lake Champlain Wholesale) vs. Fragmented Rural Vermont Towns (Barre, Rutland) (2025)

- **Corridor:** Chittenden County (Burlington/South Burlington) & Central/Southern VT (Barre, Rutland) · **Cities:** Burlington, South Burlington (Champlain Water District), Barre, Rutland
- **Standalone path:** Over 400 tiny Vermont municipal/fire-district systems (<500 people) exposed to extreme flood damage (2023/2024) & PFAS/lead backlogs
- **Regional path:** Replicate Champlain Water District's 12-system Lake Champlain wholesale hub (~10 MGD avg / 25 MGD capacity) & regional circuit-rider operators (cost not publicly released yet)
- **Outcome:** Champlain Water District delivers award-winning regional wholesale across Chittenden County while rural mountain towns recover from 2023–2024 floods
- **Why:** Champlain Water District supplies ~75,000 Chittenden County residents across 12 municipal systems (including South Burlington) from one world-class Lake Champlain filtration plant—proving Vermont's regional wholesale district law works. Outside Chittenden County, mountainous terrain limits physical pipes, making flood-resilient micro-hubs, shared certified operators, and VT DEC DWSRF forgiveness essential for towns like Barre and Rutland.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: evaluate flood-hardened plant elevation + regional emergency interconnects in Barre/Rutland and compare shared-operator district economics against isolated village water boards.
- [source](https://www.champlainwater.gov/)

## Hub notes and sources

**Town of Bennington — Municipal Surface/Well Hub & Saint-Gobain PFOA Extension Grid** (`bennington_pfoa_municipal_hub`)
  - Source water: Bolles Brook surface water & Morgan Spring (expanded to replace PFOA-contaminated private wells)
  - Vermont's landmark polluter-pays municipal water extension hub: $40M–$45M in Saint-Gobain-funded municipal water mains connecting >450 rural Bennington homes whose private wells were contaminated by industrial PFOA air deposition. [source](https://dec.vermont.gov/)
