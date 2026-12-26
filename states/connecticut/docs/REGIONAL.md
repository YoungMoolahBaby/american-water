# Connecticut: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Connecticut paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 2 core regional hub(s) covering ~453,069 hub residents with **+58 MGD** combined average-day firm headroom ($340M–$350M anchor capital, **$750–773/person**), paired with **2** priority regionalization corridor case studies ($340M–$350M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Aquarion Water Co. — Southwest Regional Pipeline (SWRP) & Bridgeport System | 22 | 58 / 85 MGD | 100 / 115 MGD | **42 MGD** | $150M ($426/person) |
| Connecticut Water Co. — Northern & Shenipsit Lake Regional System | 18 | 16 / 24 MGD | 32 / 36 MGD | **16 MGD** | $190M–$200M ($1,875/person) |

## Standalone vs. regional engineering comparisons

### Fairfield County Southwest Regional Pipeline (SWRP): Local Wellhead PFAS Retrofits vs. Regional Surface Backbone (2025)

- **Corridor:** Fairfield County (Bridgeport, Greenwich, Stamford & Darien) · **Cities:** Bridgeport / E. Fairfield (Aquarion), Stamford (Aquarion)
- **Standalone path:** Retrofit scattered small wellheads with standalone GAC/IX skids ($150M program) ($150M)
- **Tracked standalone projects in `data/fixes.toml`:** $150M
- **Regional path:** Expand SWRP surface-reservoir transfers & pool PFAS treatment at regional booster hubs (cost not publicly released yet)
- **Outcome:** Aquarion pairing SWRP 36-inch transmission reinforcement with targeted wellhead GAC/IX upgrades ahead of 2029 EPA MCLs
- **Why:** Southwestern Connecticut suffers from summer irrigation demand spikes and localized groundwater PFAS hits across dense coastal suburbs. Shifting base and peak demand onto Bridgeport's larger surface-reservoir network avoids building high-O&M carbon vessels on marginal wellfields while adding drought resilience across Greenwich, Stamford, and Darien.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: optimize SWRP transmission loop sizing vs. distributed wellhead GAC/IX skids under coastal drought-yield reductions and EPA 4.0 ppt PFOA/PFOS (2.0 ppt Danish stretch) Goodhart holdouts.
- [source](https://www.aquarionwater.com/)

### North-Central CT Groundwater PFAS Corridor: Well-by-Well GAC vs. MDC Hartford Upland Surface Interconnects (2026)

- **Corridor:** Hartford–Tolland–New Haven Interstate Water Corridor · **Cities:** Northern CT (CT Water Co.), Hartford (MDC), New Haven (Regional Water Authority)
- **Standalone path:** Install standalone GAC trains across CT Water's Northern groundwater wellfields ($190M–$200M) ($190M–$200M)
- **Tracked standalone projects in `data/fixes.toml`:** $190M–$200M
- **Regional path:** Use Water Utility Coordinating Committee (WUCC) interconnects to wheel surplus MDC upland surface water (~50 MGD avg vs. 86–100 MGD capacity) (cost not publicly released yet)
- **Outcome:** CT Water proceeding with multi-site GAC compliance plan alongside regional WUCC interconnect evaluations
- **Why:** MDC Greater Hartford holds clean upland surface-water headroom from the Barkhamsted and Nepaug reservoirs (West Hartford 44 MGD avg / 86 MGD max plus Reservoir #6), while neighboring groundwater systems face dispersed PFAS and natural radionuclide exposure. Rate-base ownership boundaries between municipal districts (MDC, RWA New Haven) and investor-owned utilities slow wholesale wheeling even where pipes sit miles apart.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: compare wholesale surface-water wheeling from MDC Hartford and RWA New Haven against standalone Northern Region GAC/IX wellhead plants under wholesale tariff sweeps and 2029 PFAS compliance deadlines.
- [source](https://www.ctwater.com/)

## Hub notes and sources

**Aquarion Water Co. — Southwest Regional Pipeline (SWRP) & Bridgeport System** (`aquarion_swrp_bridgeport`)
  - Source water: Trap Falls, Hemlocks & Saugatuck surface reservoirs plus Fairfield County wellfields
  - Connecticut's largest investor-owned regional water network, linking Fairfield County surface reservoirs and wellfields via the Southwest Regional Pipeline (12–13 MGD west-bound transfer corridor reinforced by 36-inch transmission upgrades) alongside a $150M multi-site GAC/ion-exchange PFAS compliance buildout. [source](https://www.aquarionwater.com/)

**Connecticut Water Co. — Northern & Shenipsit Lake Regional System** (`ctwater_northern_grid`)
  - Source water: Shenipsit Lake / Rockville surface water & North-Central alluvial wellfields
  - Multi-town regional network spanning North-Central Connecticut, pairing Rockville surface filtration with dozens of scattered glacial-valley wellfields that drive Connecticut Water's $190M–$200M statewide PFAS GAC retrofit program. [source](https://www.ctwater.com/)
