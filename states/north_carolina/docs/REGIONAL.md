# North Carolina: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in North Carolina paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 2 core regional hub(s) covering ~546,029 hub residents with **+53.5 MGD** combined average-day firm headroom ($493.1M anchor capital, **$903/person**), paired with **2** priority regionalization corridor case studies ($493.1M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| City of Greensboro — Mitchell & Townsend Water Treatment Plants (Piedmont Triad Hub) | 5 | 38 / 54 MGD | 66 / 76 MGD | **28 MGD** | $338M ($1,058/person) |
| Fayetteville PWC — P.O. Hoffer & Glenville Lake Water Treatment Plants (Cape Fear Basin) | 4 | 32 / 48 MGD | 57.5 / 57.5 MGD | **25.5 MGD** | $155.1M ($685/person) |

## Standalone vs. regional engineering comparisons

### Haw & Cape Fear River PFAS/1,4-Dioxane Corridor (Greensboro, Fayetteville & Lower Cape Fear): Plant-by-Plant vs. Basin Source Control (2025)

- **Corridor:** Haw River & Cape Fear River Basin (Triad to Wilmington) · **Cities:** Greensboro, Fayetteville (PWC — Cape Fear River)
- **Standalone path:** Force every downstream city along 200 miles of river to build $150M–$340M GAC/IX plants ($493.1M combined Greensboro + Fayetteville) ($493.1M)
- **Tracked standalone projects in `data/fixes.toml`:** $493.1M
- **Regional path:** Pair upstream industrial pretreatment/PFAS discharge bans + regional GAC media reactivation & Piedmont Triad Regional Water Authority blending (cost not publicly released yet)
- **Outcome:** Greensboro ($338M), Fayetteville ($155M) & CFPUA Wilmington all forced into massive downstream GAC/IX capital programs
- **Why:** The Haw and Cape Fear River corridor is the nation's textbook example of industrial externality shifting: upstream textile/chemical discharges (PFAS, GenX, 1,4-dioxane) force every single downstream drinking-water plant—from Pittsboro and Sanford to Fayetteville and Wilmington—to spend hundreds of millions on carbon/ozone barriers. Pairing industrial pretreatment enforcement with shared regional carbon reactivation and Randleman/Jordan Lake regional supply cuts lifelong O&M.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: compare basin-wide upstream industrial PFAS pretreatment + shared regional GAC reactivation against standalone municipal plant carbon changeouts under +40% drought concentration spikes and 4.0 ppt PFOA/PFOS holdouts.
- [source](https://www.greensboro-nc.gov/)

### Piedmont Crescent High-Growth Hubs (Charlotte 230 MGD, Raleigh & Durham): Viable Utility Mergers vs. Rural Distress (2025)

- **Corridor:** I-85/I-40 Piedmont Crescent (Mecklenburg, Wake & Durham Counties) · **Cities:** Charlotte (Charlotte Water), Raleigh, Durham
- **Standalone path:** Small distressed Piedmont/rural NC towns (under NC Viable Utility Reserve) running failing legacy plants with >40% leaks
- **Regional path:** Connect distressed neighboring towns onto Charlotte Water (230 MGD Franklin/Vest/Dukes), Raleigh (Falls Lake) & Western Wake/Jordan Lake regional partners (cost not publicly released yet)
- **Outcome:** NC Viable Utility Reserve actively financing mergers and regional interconnects alongside booming Charlotte/Triangle expansions
- **Why:** North Carolina's Viable Utility Reserve (VUR) is one of the smartest state regionalization tools in the U.S.—explicitly identifying financially distressed small utilities and funding physical mergers into high-capacity regional neighbors like Charlotte Water (230 MGD across Franklin, Vest & Dukes) or Triangle regional partners.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: optimize NC VUR grant allocation across Piedmont Crescent distressed-town tie-ins vs. standalone plant rehabs under Catawba/Neuse Basin drought allocation and 2029 PFAS holdouts.
- [source](https://www.charlottenc.gov/water)

## Hub notes and sources

**City of Greensboro — Mitchell & Townsend Water Treatment Plants (Piedmont Triad Hub)** (`greensboro_triad_pfas_hub`)
  - Source water: Lakes Brandt, Higgins & Townsend plus Randleman Regional Reservoir (Haw/Deep River)
  - Piedmont Triad's core municipal hub (~320k residents) tied into the Piedmont Triad Regional Water Authority (Randleman Lake), executing a massive $338M GAC PFAS filtration overhaul across both Mitchell and Townsend plants. [source](https://www.greensboro-nc.gov/)

**Fayetteville PWC — P.O. Hoffer & Glenville Lake Water Treatment Plants (Cape Fear Basin)** (`fayetteville_pwc_cape_fear_hub`)
  - Source water: Cape Fear River & Glenville Lake (surface water)
  - Mid-Cape Fear River regional supplier (~226k residents) investing $155.1M in Granular Activated Carbon (GAC) PFAS barriers at both plants to neutralize upstream industrial/Haw River fluorochemical loads. [source](https://www.faypwc.com/)
