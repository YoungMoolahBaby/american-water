# North Carolina water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

This page maps who legally owns each piece of North Carolina's water system, where capital funding actually comes from, and where water quality or supply problems fall between agencies.

**2 North Carolina bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 1 funding stream tracked, 1 structural seam identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** North Carolina's EPA-surveyed infrastructure need ($41.1B over 20 years) is strictly municipal pipes, treatment plants, and sewers; watershed and source-protection spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest SRF loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (temporary federal IIJA grants, one-time state appropriations, or settlements) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $41.1B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$2,055M/yr** ($41.1B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants | not yet cataloged | Yes — directly lowers local bills | State appropriations & grants |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | not yet cataloged | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| *Separate:* Recurring watershed & source protection | not yet cataloged | **No** — lakes, farms, monitoring & source protection | State / regional watershed funding |
| *Separate:* Finite one-time infrastructure pots | not yet cataloged | **Temporary** — expires or restricted by geography | State appropriations, federal IIJA, or settlements |

## Who owns what: North Carolina vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| North Carolina | North Carolina Drinking Water Primacy Agency | regulator | Enforces federal Safe Drinking Water Act rules for public water systems and ranks drinking-water infrastructure projects (replace with exact North Carolina agency scope). | Cannot enforce federal limits on private domestic wells and does not directly own or operate municipal water plants (replace with exact North Carolina statutory limits). |
| North Carolina | North Carolina Local Public Water Systems | operator | Municipal utilities and water districts drill wells, operate treatment plants, maintain distribution pipes, set water rates, and repay capital debt. | Small and mid-size utilities lack regional economies of scale and cannot directly regulate upstream pollution or regional groundwater pumping. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations. | Relies on coastal Mediterranean desalination access that landlocked states do not share. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations. | Operates bulk supply rather than local household service lines. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board running the entire water loop—catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs. | Do not directly regulate upstream farm runoff or industrial PFAS discharges. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities. | Cannot directly remediate indoor private plumbing or transboundary river inflows. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax. | Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| North Carolina Local Water Rates & Municipal Bonds (Placeholder) | North Carolina Local Public Water Systems | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant; Watershed, recharge & source protection | Local ratepayers ultimately carry capital costs not covered by state grants; replace/expand this section with North Carolina's real DWSRF, CWSRF, and state grant annual capacities. |

## Structural seams (where problems fall through)

### Federal legal floor allows tap levels above EPA's own health goals

- **Bodies involved:** North Carolina Drinking Water Primacy Agency; North Carolina Local Public Water Systems
- **Hazards affected:** Lead, PFOA (PFAS), Arsenic, Manganese
- **Scorecard measures:** Public water systems meeting every federal health standard; Lead service lines still in the ground; People served by water systems that tested above the federal PFAS limits
- **What drops through the seam:** A utility can report 100% federal compliance while still delivering lead below the 15 ppb action level, arsenic up to 10 ppb, or unregulated manganese above health guidance.
- **Concrete North Carolina lever:** Adopt state health-based MCLs (where stricter than EPA) and publish annual utility scorecards against health goals, not just federal minimums (tailor to North Carolina statutes).
- **Global benchmark contrast:** The Netherlands enforces a 5 ppb lead bar and Denmark enforces a 2 ppt sum-of-4-PFAS legal limit across public systems.
- [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

## Notes and sources

**North Carolina Drinking Water Primacy Agency** (`state_primacy_agency`) — North Carolina
  - Owns: Enforces federal Safe Drinking Water Act rules for public water systems and ranks drinking-water infrastructure projects (replace with exact North Carolina agency scope).
  - Limit: Cannot enforce federal limits on private domestic wells and does not directly own or operate municipal water plants (replace with exact North Carolina statutory limits). [source](https://www.epa.gov/dwreginfo/primacy-enforcement-responsibility-public-water-systems)

**North Carolina Local Public Water Systems** (`local_utilities`) — North Carolina
  - Owns: Municipal utilities and water districts drill wells, operate treatment plants, maintain distribution pipes, set water rates, and repay capital debt.
  - Limit: Small and mid-size utilities lack regional economies of scale and cannot directly regulate upstream pollution or regional groundwater pumping. [source](https://www.epa.gov/ground-water-and-drinking-water/safe-drinking-water-information-system-sdwis-federal-reporting)

**Israel Water Authority** (`israel_water_authority`) — Israel
  - Owns: Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national tariffs across 56 municipal water corporations.
  - Limit: Relies on coastal Mediterranean desalination access that landlocked states do not share. [source](https://documents1.worldbank.org/curated/en/657531504204943236/pdf/Water-management-in-Israel-key-innovations-and-lessons-learned-for-water-scarce-countries.pdf)

**Mekorot (Israel National Water Company)** (`israel_mekorot`) — Israel
  - Owns: National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipelines supplying local corporations.
  - Limit: Operates bulk supply rather than local household service lines. [source](https://library.mevaker.gov.il/sites/DigitalLibrary/Documents/2024/2024.01-74A/EN/2024-74A-305-Water-Taagid-Taktzir-EN.pdf)

**PUB, Singapore's National Water Agency** (`singapore_pub`) — Singapore
  - Owns: Single national statutory board running the entire water loop—catchments, drinking water, piped distribution, wastewater, NEWater reuse, desalination, drainage, and unified tariffs.
  - Limit: Operates in a dense island city-state with sea outfall for brine. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)

**10 Dutch Public Regional Drinking Water Companies (Vewin)** (`nl_drinking_water_companies`) — Netherlands
  - Owns: Ten publicly owned regional utilities (consolidated from >200 utilities since 1950) supplying 18.05 million residents through chlorine-free pipes funded by full-cost water tariffs.
  - Limit: Do not directly regulate upstream farm runoff or industrial PFAS discharges. [source](https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf)

**Human Environment and Transport Inspectorate (ILT, Netherlands)** (`nl_ilt`) — Netherlands
  - Owns: National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% in 2025) and asset resilience across all 10 regional utilities.
  - Limit: Cannot directly remediate indoor private plumbing or transboundary river inflows. [source](https://www.ilent.nl/documenten/drinkwater/drinkwater/rapporten/drinkwaterkwaliteit-2025)

**Danish Waterworks & National Groundwater Framework (DANVA / GEUS)** (`dk_waterworks_framework`) — Denmark
  - Owns: Decentralized waterworks supplying ~99% groundwater paired with national aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax.
  - Limit: Reliance on minimally treated groundwater makes wellfields sensitive to legacy farm pesticides and nitrate. [source](https://www.danva.dk/vandital)

**North Carolina Local Water Rates & Municipal Bonds (Placeholder)** (`local_utility_rates`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - Bottleneck: Local ratepayers ultimately carry capital costs not covered by state grants; replace/expand this section with North Carolina's real DWSRF, CWSRF, and state grant annual capacities. [source](https://www.epa.gov/dwsrf)
