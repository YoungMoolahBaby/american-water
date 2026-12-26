# Puerto Rico: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Puerto Rico paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~1,084,637 hub residents with **+40 MGD** combined average-day firm headroom ($1,400M anchor capital, **$1,291/person**), paired with **2** priority regionalization corridor case studies ($1,400M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| PRASA — Sergio Cuevas WTP (~95 MGD) & North Coast Superaqueduct (~100 MGD) Metro Backbone | 12 | 155 / 185 MGD | 195 / 200 MGD | **40 MGD** | $1,400M ($1,291/person) |

## Standalone vs. regional engineering comparisons

### PRASA Island-Wide Grid (San Juan, Caguas, Ponce, Mayaguez, Aguadilla): 65% Non-Revenue Water Loss & Power Outages vs. DMA Modernization (2025)

- **Corridor:** Island-Wide PRASA Trunk Network (San Juan Metro, North Superaqueduct & South/West Coasts) · **Cities:** San Juan Metro (PRASA Metropolitano), Caguas Norte (PRASA), Ponce (PRASA Ponce Urbano), Mayaguez (PRASA), Aguadilla (PRASA)
- **Standalone path:** Treat and pump 2.8x required water volume through leaking mains (~65% non-revenue loss per FOMB) with fragile LUMA grid power ($1.4B FAAST anchor) ($1,400M)
- **Tracked standalone projects in `data/fixes.toml`:** $1,400M
- **Regional path:** Pair FEMA FAAST plant/dam dredging (Carraizo/La Plata) with island-wide DMA pressure zoning, AMI metering & microgrid/generator pump resilience (cost not publicly released yet)
- **Outcome:** PRASA already has single-agency governance (like Israel/Singapore), yet FOMB audits still show ~65% non-revenue water and recurring hurricane/power outages
- **Why:** Puerto Rico is proof that single-agency consolidation alone is not enough without leak control and power resilience: PRASA serves ~97% of the island under one utility, yet loses nearly two-thirds of treated water to pipe leaks, unbilled consumption, and pressure surges while Carraizo Reservoir siltation shrinks drought storage. Cutting NRW from 65% toward 15% would effectively create >100 MGD of 'new' drought-proof supply without building a single dam.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize PRASA DMA pressure-reducing valves, AMI meter rollouts, and backup N+1 diesel/solar-battery pump stations across San Juan/Ponce/Mayaguez under Category 4 hurricane grid-loss and 65%->15% NRW holdouts.
- [source](https://www.acueductospr.com/)

### Rural Mountain Non-PRASA Communities (~240 Independent Systems): Chronic Microbial/DBP Failures vs. Micro-Hub & PRASA Integration (2025)

- **Corridor:** Cordillera Central & Interior Rural Barrios (Island-Wide) · **Cities:** Caguas Norte (PRASA), Mayaguez (PRASA)
- **Standalone path:** 240+ volunteer-run mountain Non-PRASA community systems (~100k residents) with chronic coliform/turbidity violations & zero operator pay
- **Regional path:** Tie feasible peri-urban Non-PRASA barrios into PRASA trunk mains & equip remote mountain hubs with standardized solar-powered UF/chlorination + circuit-rider operators (cost not publicly released yet)
- **Outcome:** EPA & PR Dept. of Health providing IIJA technical assistance and solar-microgrid filtration pilots to Non-PRASA systems
- **Why:** Roughly 3% of Puerto Rico's population lives in steep interior barrios outside PRASA's pipes, served by ~240 tiny volunteer-run 'Non-PRASA' intakes that drive a disproportionate share of the island's EPA SDWIS health violations. Where steep terrain makes PRASA pipe extensions prohibitively expensive, regional circuit-rider operators and standardized solar-backed membrane skids provide the only durable fix.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: determine elevation/distance crossover between PRASA booster-main tie-ins vs. standardized solar-backed UF+chlorination community hubs for Puerto Rico's 240 Non-PRASA barrios.
- [source](https://www.acueductospr.com/)

## Hub notes and sources

**PRASA — Sergio Cuevas WTP (~95 MGD) & North Coast Superaqueduct (~100 MGD) Metro Backbone** (`prasa_san_juan_superaqueduct_hub`)
  - Source water: Carraizo Reservoir (Rio Grande de Loiza) & Dos Bocas / Rio Grande de Arecibo (Superaqueduct)
  - Puerto Rico's island-wide single public authority (PRASA/AAA) operates the 95 MGD Sergio Cuevas plant and 100 MGD North Coast Superaqueduct for Greater San Juan (~1.1M+ residents), deploying $1.4B+ in FEMA FAAST federal recovery funds to rebuild plants, reservoirs, and catastrophic 65% non-revenue water loss. [source](https://www.acueductospr.com/)
