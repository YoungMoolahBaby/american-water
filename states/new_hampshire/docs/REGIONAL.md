# New Hampshire: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in New Hampshire paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~33,000 hub residents with **+5.5 MGD** combined average-day firm headroom ($14.3M–$30M anchor capital, **$433–909/person**), paired with **2** priority regionalization corridor case studies ($14.3M–$30M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| City of Portsmouth — Madbury WTP & Pease Dual-Train PFAS System | 4 | 4.5 / 7 MGD | 10 / 10 MGD | **5.5 MGD** | $14.3M–$30M ($433/person) |

## Standalone vs. regional engineering comparisons

### Seacoast NH PFAS & Drought Corridor (Portsmouth, Pease & Aquarion): Isolated Coastal Wells vs. Regional Interconnects (2025)

- **Corridor:** Rockingham & Strafford Counties (Seacoast NH) · **Cities:** Portsmouth, Seacoast / Hampton (Aquarion NH)
- **Standalone path:** Treat isolated coastal bedrock/sand wells separately for PFAS & summer tourist demand ($14.3M–$30.0M Pease anchor) ($14.3M–$30M)
- **Tracked standalone projects in `data/fixes.toml`:** $14.3M–$30M
- **Regional path:** Interconnect Portsmouth, Dover, Pease & coastal Aquarion systems via NHDES Drinking Water & Groundwater Trust Fund (DWGTF) trunks (cost not publicly released yet)
- **Outcome:** Portsmouth Pease dual-train PFAS plant operating at non-detect; Portsmouth–Dover Seacoast interconnect advancing with DWGTF grants
- **Why:** Seacoast New Hampshire combines legacy AFFF PFAS plumes (Pease AFB), coastal summer peak surges, and small coastal wellfields vulnerable to drought and saltwater intrusion. Using the state's MtBE-funded DWGTF to finance cross-town interconnects turns Portsmouth's upgraded surface+PFAS treatment hub into a regional shock absorber.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: optimize Seacoast bidirectional interconnect pumping and dual resin+GAC media regeneration schedules across Portsmouth, Dover, and Hampton/Aquarion under summer tourist peaks and strict NH/EPA PFAS limits.
- [source](https://www.cityofportsmouth.com/publicworks/water)

### Southern New Hampshire Regional Water Project (SNHRWP): Contaminated Bedrock Wells vs. Manchester Lake Massabesic Wholesale (2025)

- **Corridor:** Merrimack Valley & Southern NH (Manchester, Derry, Windham, Salem, Plaistow, Nashua) · **Cities:** Manchester, Nashua (Pennichuck), Concord
- **Standalone path:** Hundreds of MtBE-, PFAS-, and arsenic-impacted private bedrock wells & micro-CWS across southern NH towns
- **Regional path:** Wheel wholesale surface water from Manchester Water Works (Lake Massabesic 20.2 MGD safe yield / 50 MGD max plant + 7.2 MGD Merrimack collector) via SNHRWP trunk (cost not publicly released yet)
- **Outcome:** SNHRWP operating with 3.13 MGD committed to Derry, Windham, Salem, Plaistow, Hampstead & Atkinson using NHDES DWGTF funding
- **Why:** Southern New Hampshire has one of the nation's highest densities of contaminated rural bedrock wells (industrial PFAS near Merrimack/Saint-Gobain, legacy MtBE, and natural granite arsenic/radon). Rather than building dozens of fragile small-town plants, NHDES DWGTF financed a regional wholesale transmission spine from Manchester's Lake Massabesic hub—proving New England towns will regionalize when state trust funds underwrite the trunk main.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: size Phase 2 SNHRWP wholesale extensions from Manchester Lake Massabesic and Pennichuck (Nashua) to remaining high-arsenic/PFAS southern NH towns under Lake Massabesic safe-yield drought holdouts.
- [source](https://www.manchesternh.gov/Departments/Water-Works)

## Hub notes and sources

**City of Portsmouth — Madbury WTP & Pease Dual-Train PFAS System** (`portsmouth_seacoast_pfas_hub`)
  - Source water: Bellamy Reservoir surface water & Pease/Madbury groundwater wells
  - Seacoast New Hampshire's regional benchmark hub, combining the Bellamy Reservoir surface plant with the operating $14.3M–$30.0M Pease dual anion-exchange + GAC PFAS plant (achieving non-detect on legacy AFFF plumes) and NHDES-backed Portsmouth–Dover emergency Seacoast interconnects. [source](https://www.cityofportsmouth.com/publicworks/water)
