# New Mexico: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in New Mexico paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~560,326 hub residents with **+37 MGD** combined average-day firm headroom ($300M anchor capital, **$535/person**), paired with **2** priority regionalization corridor case studies ($300M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Albuquerque Bernalillo County Water Utility Authority — San Juan-Chama WTP & ASR Grid | 4 | 55 / 82 MGD | 92 / 120 MGD | **37 MGD** | $300M ($535/person) |

## Standalone vs. regional engineering comparisons

### Middle Rio Grande Corridor (Albuquerque, Rio Rancho & Santa Fe BDD): Aquifer Mining vs. Conjunctive Surface & Reuse (2025)

- **Corridor:** Bernalillo, Sandoval & Santa Fe Counties (Middle Rio Grande) · **Cities:** Albuquerque, Rio Rancho
- **Standalone path:** Pump deep arsenic-bearing Rio Grande basin groundwater independently as Rio Rancho & fringe suburbs expand ($300M ABCWUA anchor) ($300M)
- **Tracked standalone projects in `data/fixes.toml`:** $300M
- **Regional path:** Pair ABCWUA's 92 MGD San Juan-Chama/ASR hub & Santa Fe's 15 MGD joint City-County Buckman Direct Diversion with regional potable/non-potable reuse (cost not publicly released yet)
- **Outcome:** ABCWUA & Santa Fe BDD proving conjunctive surface+ASR management works; Rio Rancho pursuing direct potable/aquifer recharge
- **Why:** Before ABCWUA merged Albuquerque and Bernalillo County water systems and built the 92 MGD San Juan-Chama plant, aquifer levels were plunging and deep wells required costly arsenic treatment. Together with Santa Fe's 15 MGD City/County Buckman Direct Diversion, the corridor shows arid Southwest cities must pool surface diversions, reclaimed water, and ASR rather than mining fossil groundwater in isolation.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize Rio Grande San Juan-Chama seasonal diversions, ASR aquifer banking, and Rio Rancho/West Side purified-water recharge under -25% Colorado/Rio Grande snowpack drought and natural arsenic holdouts.
- [source](https://www.bddproject.org/)

### Southern & Eastern NM Basins (Las Cruces, Roswell, Alamogordo): Tiny Mutual-Domestic Systems & AFFF PFAS vs. Regional Hubs (2025)

- **Corridor:** Mesilla Valley, Pecos Basin & Tularosa Basin (Southern/Eastern NM) · **Cities:** Alamogordo, Las Cruces, Roswell
- **Standalone path:** Hundreds of tiny New Mexico Mutual Domestic Water Consumers Associations (MDWCAs) & isolated military-base PFAS/brackish wells
- **Regional path:** Consolidate rural MDWCAs onto municipal hubs (Las Cruces, Roswell, Alamogordo) + regional brackish desalination & shared AFFF PFAS hubs (cost not publicly released yet)
- **Outcome:** New Mexico Water Trust Board & EPA funding targeted regionalization grants, yet >500 tiny rural systems remain standalone
- **Why:** New Mexico has one of the highest shares of tiny, volunteer-run rural water associations (MDWCAs) alongside severe arid-basin salinity, natural arsenic/uranium, and legacy military AFFF PFAS plumes (Cannon/Holloman AFB). Small systems lack certified operators or capital to run brackish RO or PFAS GAC trains; regionalizing adjacent rural colonias and MDWCAs onto city hubs is the only financially viable path.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: compare regional distribution extensions from Las Cruces/Alamogordo/Roswell + shared brackish RO concentrate evaporation ponds against standalone rural arsenic/PFAS skids under arid evaporation-loss holdouts.
- [source](https://www.abcwua.org/)

## Hub notes and sources

**Albuquerque Bernalillo County Water Utility Authority — San Juan-Chama WTP & ASR Grid** (`abcwua_san_juan_chama`)
  - Source water: San Juan-Chama trans-basin Rio Grande surface water & Santa Fe Group Aquifer (conjunctive ASR)
  - New Mexico's anchor regional water authority: 92 MGD San Juan-Chama surface plant (expandable to 120 MGD) paired with aquifer storage and recovery (ASR) and $300M West Side reclamation/resilience upgrades that stabilized Albuquerque's once-collapsing aquifer. [source](https://www.abcwua.org/)
