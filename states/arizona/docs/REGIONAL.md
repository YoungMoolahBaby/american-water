# Arizona: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Arizona paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 2 core regional hub(s) covering ~2,450,000 hub residents with **+310 MGD** combined average-day firm headroom ($357M–$460M anchor capital, **$146–188/person**), paired with **2** priority regionalization corridor case studies ($357M–$460M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| City of Phoenix — Union Hills (160 MGD), Val Vista (130+ MGD), Deer Valley (100 MGD) & North Gateway AWP | 4 | 265 / 385 MGD | 490 / 550 MGD | **225 MGD** | $300M–$350M ($176/person) |
| Tucson Water — Clearwater Renewable Resource Facility & TARP/Northwest PFAS Treatment Grid | 3 | 95 / 135 MGD | 180 / 200 MGD | **85 MGD** | $57M–$110M ($76/person) |

## Standalone vs. regional engineering comparisons

### Phoenix Metro / Valley of the Sun (Phoenix, Mesa, Gilbert, Tempe): Colorado River CAP Cutbacks vs. Regional Potable Reuse (2025)

- **Corridor:** Maricopa County / Salt River Valley (Phoenix, Mesa, Tempe, Gilbert) · **Cities:** Phoenix, Mesa, Gilbert, Tempe
- **Standalone path:** Wildcat fringe subdivisions relying on depleted unreplenished groundwater & separate city-by-city CAP drought scrambles ($300M–$350M Phoenix AWP anchor) ($300M–$350M)
- **Tracked standalone projects in `data/fixes.toml`:** $300M–$350M
- **Regional path:** Pair shared Phoenix–Mesa Val Vista & Sub-Regional Operating Group (SROG) wastewater assets into valley-wide Advanced Water Purification (DPR/IPR) (cost not publicly released yet)
- **Outcome:** Phoenix breaking ground on North Gateway AWP; Arizona adopted Direct Potable Reuse (DPR) rules in 2025 to scale valley-wide purified water
- **Why:** Phoenix, Mesa, Tempe, Scottsdale, and Glendale already co-own the massive 91st Avenue regional wastewater plant (SROG) and share facilities like Val Vista WTP. As post-2026 Colorado River CAP cutbacks deepen and Arizona halts groundwater-only sprawl certificates in parts of Maricopa County, converting SROG effluent into regional AWP potable reuse is the fastest drought-proof supply expansion.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize SRP Salt/Verde surface supply, CAP Colorado River Tier 2/3 cuts, and valley-wide AWP/DPR purification capacity (North Gateway + SROG) under +20% desert heatwave peak holdouts.
- [source](https://www.phoenix.gov/waterservices)

### Tucson Basin AFFF PFAS Plume (TARP/Northwest) & Rural Arizona Basins: Unregulated Rural Pumping vs. Regional Remediation (2025)

- **Corridor:** Pima County (Tucson Basin) & Rural Arizona Groundwater Basins · **Cities:** Tucson
- **Standalone path:** Shut down municipal wells piecemeal as legacy Davis-Monthan/Air Guard AFFF PFAS plumes migrate ($57M–$110M Tucson remediation) ($57M–$110M)
- **Tracked standalone projects in `data/fixes.toml`:** $57M–$110M
- **Regional path:** Operate hydraulic-containment PFAS ion-exchange/GAC barriers (TARP + Northwest) integrated with Avra Valley CAP underground banking (cost not publicly released yet)
- **Outcome:** Tucson Water using state/federal funds to build permanent PFAS hydraulic containment while banking CAP water underground
- **Why:** Tucson proved decades ago that recharging Colorado River CAP water in Avra Valley aquifers and recovering blended groundwater beats high-evaporation surface reservoirs. Protecting that central urban aquifer from migrating AFFF PFAS plumes via permanent ion-exchange containment preserves critical local drought storage when CAP deliveries are curtailed.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize Tucson TARP/Northwest PFAS plume capture pumping rates, resin/GAC media life, and Avra Valley CAP recovery under -30% CAP allocation and 4.0 ppt PFOA/PFOS holdouts.
- [source](https://www.tucsonaz.gov/Departments/Water)

## Hub notes and sources

**City of Phoenix — Union Hills (160 MGD), Val Vista (130+ MGD), Deer Valley (100 MGD) & North Gateway AWP** (`phoenix_salt_cap_awp_hub`)
  - Source water: Salt/Verde Rivers (SRP), Central Arizona Project (Colorado River) & North Gateway Advanced Water Purification
  - Arizona's largest municipal hub (sharing Val Vista WTP with Mesa plus Union Hills, Deer Valley, 24th St & Lake Pleasant), building the $300M–$350M North Gateway Advanced Water Purification plant to replace Colorado River CAP shortages with local potable reuse. [source](https://www.phoenix.gov/waterservices)

**Tucson Water — Clearwater Renewable Resource Facility & TARP/Northwest PFAS Treatment Grid** (`tucson_cap_tarp_hub`)
  - Source water: Central Arizona Project (CAP) recharged & recovered via Avra Valley aquifers plus remediated urban wells
  - Southern Arizona's arid-basin recharge pioneer (~750k residents), pairing large-scale Avra Valley CAP underground banking with $57M–$110M in TARP ion-exchange and Northwest PFAS wellhead treatment to intercept legacy Air Force/airport AFFF plumes. [source](https://www.tucsonaz.gov/Departments/Water)
