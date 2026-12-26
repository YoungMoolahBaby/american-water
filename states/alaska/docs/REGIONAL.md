# Alaska: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Alaska paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~78,324 hub residents with **+4.7 MGD** combined average-day firm headroom ($41.4M anchor capital, **$529/person**), paired with **2** priority regionalization corridor case studies ($41.4M tracked corridor project capital).

## Core regional supply & treatment hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Golden Heart Utilities — Fairbanks / Interior Alluvial Water System | 2 | 5.5 / 8 MGD | 10.2 / 10.2 MGD | **4.7 MGD** | $41.4M ($529/person) |

## Standalone vs. regional engineering comparisons

### Fairbanks North Star Borough & Moose Creek AFFF Plume: Private Well POET vs. Heated Municipal Pipeline Extension (2022)

- **Corridor:** Fairbanks–North Pole–Eielson AFB Interior Corridor · **Cities:** Fairbanks (Golden Heart), College / West Fairbanks
- **Standalone path:** Perpetual point-of-entry GAC filters & bottled water across hundreds of rural PFAS-contaminated wells ($41.4M)
- **Tracked standalone projects in `data/fixes.toml`:** $41.4M
- **Regional path:** 18-mile freeze-protected municipal water main extending City of North Pole water to Moose Creek ($41.4M federal AFCEC build) (cost not publicly released yet)
- **Outcome:** Operating municipal pipeline built by USACE/AFCEC, eliminating recurring private-well POET filter failures
- **Why:** Legacy firefighting foam (AFFF) plumes from Eielson AFB and Fairbanks regional airports contaminated shallow Tanana Valley private wells with high PFOA/PFOS. In subarctic permafrost soils, long-term household filter maintenance and cold-weather changeouts fail unevenly; extending a single heated municipal trunk proved more reliable once federal DoD funding covered the high per-mile Arctic burial cost.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: compare insulated/heat-traced municipal trunk extensions against 30-year NPV of household POET carbon systems across remaining Fairbanks/College PFAS and arsenic plumes under -40F freeze-protection energy holdouts.
- [source](https://dec.alaska.gov/spar/csp/pfas/)

### Anchorage Bowl Supply Redundancy (Eklutna + Ship Creek) vs. Isolated Subarctic & Arctic Micro-Systems (2025)

- **Corridor:** Southcentral (Anchorage) & Off-Road Arctic Communities (Utqiagvik, Juneau) · **Cities:** Anchorage (AWWU), Juneau, Utqiagvik / Barrow (BUECI)
- **Standalone path:** Single-source vulnerability (Eklutna supplies ~94% of Anchorage) & isolated high-cost rural Arctic village plants
- **Regional path:** Dual-source Anchorage transmission hardening (Eklutna 32–35 MGD + Ship Creek 10–17 MGD) & regionalized remote operator/spares hubs (cost not publicly released yet)
- **Outcome:** AWWU maintaining dual Eklutna/Ship Creek backup while rural off-road Alaska remains structurally un-interconnectable
- **Why:** Unlike the Lower 48, Alaska's roadless geography makes physical inter-community pipes impossible for remote hubs like Utqiagvik (utilidor/desalination/tundra lake) and Juneau. In the road-connected Anchorage Bowl, the real consolidation challenge is seismic and glacial-silt redundancy between Eklutna (~32–35 MGD) and Ship Creek (10–17 MGD); off the road system, regionalization means shared certified-operator pools, standardized modular membranes, and pooled fuel/chemical logistics.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: stress-test Anchorage seismic/turbidity outage transfer from Ship Creek + wells when Eklutna is offline, and model shared-spares modular RO/UF O&M economics for off-road Arctic utilities.
- [source](https://www.awwu.biz/)

## Hub notes and sources

**Golden Heart Utilities — Fairbanks / Interior Alluvial Water System** (`fairbanks_ghu_interior`)
  - Source water: Tanana River alluvial groundwater (heated distribution loop)
  - Interior Alaska's core municipal potable treatment hub (10.2 MGD design capacity with heated recirculating mains for -40F subarctic winters), anchoring regional groundwater compliance alongside the $41.4M 18-mile Moose Creek / North Pole PFAS municipal pipeline extension. [source](https://dec.alaska.gov/spar/csp/pfas/)
