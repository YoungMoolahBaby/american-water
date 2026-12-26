# New Jersey: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in New Jersey paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~294,274 hub residents with **+78 MGD** combined average-day firm headroom ($120M–$195M anchor capital, **$408–663/person**), paired with **2** priority regionalization corridor case studies ($190M–$370M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Newark Pequannock & NJDWSC Wanaque Regional Supply System | 15 | 95 / 135 MGD | 173 / 200 MGD | **78 MGD** | $120M–$195M ($408/person) |

## Standalone vs. regional engineering comparisons

### Trenton Water Works (TWW): Municipal Isolation vs. Multi-Township Mercer County Regional Authority (2025)

- **Corridor:** Mercer County (Trenton, Ewing, Hamilton, Hopewell & Lawrence) · **Cities:** Trenton (Trenton Water Works)
- **Standalone path:** Retain Trenton city-run utility under NJDEP Administrative Order ($70M–$175M LSLR + plant backlog) ($70M–$175M)
- **Tracked standalone projects in `data/fixes.toml`:** $70M–$175M
- **Regional path:** Five-municipality regional public water authority pooling Mercer County capital & governance (cost not publicly released yet)
- **Outcome:** Active NJDEP vs. City of Trenton governance standoff over regional authority formation
- **Why:** Trenton Water Works (~30 MGD Delaware River plant serving 217k people—more than half outside Trenton in four suburban townships) has operated under a 2022 NJDEP Unilateral Administrative Order with 81–82 ppb TTHM MCL violations, 6.0 ppb tap lead, and a late-2024 sample-falsification fine. Surrounding townships demand regional board representation before backing capital bonds, while city leaders resist losing municipal asset control.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: evaluate dead-end distribution looping, storage-tank mixing, and regional rate-harmonization scenarios for a 5-municipality Mercer County authority under summer TTHM formation and 2031 NJ lead-line deadline constraints.
- [source](https://www.nj.gov/dep/)

### Northern NJ Passaic/Hackensack PFAS Corridor: Per-Utility GAC vs. Wanaque Blending & Shared Treatment (2026)

- **Corridor:** Passaic, Essex & Bergen Counties · **Cities:** Newark, Passaic Valley (Paterson / Clifton), Hackensack / Bergen (Veolia NJ)
- **Standalone path:** Separate utility-by-utility PFAS GAC retrofits across Passaic River & local intakes ($120M–$195M)
- **Tracked standalone projects in `data/fixes.toml`:** $120M–$195M
- **Regional path:** Coordinated Wanaque upland blending + shared Little Falls (120 MGD) PFAS polishing (cost not publicly released yet)
- **Outcome:** Utilities preparing separate compliance plans ahead of EPA's 2029 4 ppt PFOA/PFOS MCLs
- **Why:** PVWC's urban Passaic River supply hits 9.9 ppt average (11.5 ppt peak) PFOA and 6.9 ppt PFOS—nearly 3x EPA's 4.0 ppt 2029 federal MCL—while already purchasing ~35 MGD wholesale from NJDWSC's Wanaque system alongside 42 MGD from its 120-MGD Little Falls plant. Newark also exceeds EPA's 4.0 ppt PFOA cap (4.8 ppt avg). Pooling GAC sizing and seasonal Wanaque blending can cut duplicate peak-capacity capital across bordering northern NJ networks.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize seasonal Wanaque/Passaic River blending ratios and shared GAC contactor capacity across PVWC and Newark under drought-yield reduction and 4.0 ppt PFOA/PFOS (2.0 ppt Danish stretch) Goodhart holdouts.
- [source](https://www.pvwc.com/)

## Hub notes and sources

**Newark Pequannock & NJDWSC Wanaque Regional Supply System** (`njdwsc_wanaque_newark`)
  - Source water: Pequannock Watershed & Wanaque Reservoir (upland surface water)
  - NJDWSC's Wanaque Reservoir system provides a 173 MGD safe yield supplying Newark, Passaic Valley Water Commission (PVWC), and northern NJ wholesale partners—forming the cleanest upland surface-water backbone in the state alongside Newark's Pequannock watershed and its benchmark 23,000-line lead replacement ($120M–$195M). [source](https://www.njdwsc.com/)
