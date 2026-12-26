# Oklahoma: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Oklahoma paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~644,000 hub residents with **+105 MGD** combined average-day firm headroom ($700M–$800M anchor capital, **$1,087–1,242/person**), paired with **2** priority regionalization corridor case studies ($700M–$800M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Oklahoma City Water Utilities Trust — Draper, Hefner & Dual 100-Mile Atoka Pipeline System | 18 | 105 / 175 MGD | 210 / 250 MGD | **105 MGD** | $700M–$800M ($1,087/person) |

## Standalone vs. regional engineering comparisons

### Central Oklahoma Drought Backbone (OKC Second Atoka Pipeline & Norman): Garber-Wellington Arsenic/Chromium vs. Regional Surface Water (2025)

- **Corridor:** Oklahoma, Cleveland & Canadian Counties (OKC Metro & Norman) · **Cities:** Oklahoma City, Norman
- **Standalone path:** Suburban cities relying on over-pumped Garber-Wellington wells (natural arsenic/hexavalent chromium) & single 1960s Atoka pipe ($700M–$800M) ($700M–$800M)
- **Tracked standalone projects in `data/fixes.toml`:** $700M–$800M
- **Regional path:** Pair OKC's Second 100-Mile Atoka Pipeline (~90 MGD raw-water redundancy) with Lake Thunderbird/Norman indirect potable reuse & regional wholesale (cost not publicly released yet)
- **Outcome:** OKC constructing Second Atoka Pipeline under historic Chickasaw/Choctaw water settlement; Norman evaluating reuse + regional surface options
- **Why:** Central Oklahoma receives half the rainfall of southeastern Oklahoma and sits over the Garber-Wellington Aquifer, where heavy suburban pumping mobilizes natural arsenic and chromium-6. OKC's historic 2016 settlement with the Chickasaw and Choctaw Nations unlocked the Second Atoka Pipeline—proving inter-basin regional agreements beat unilateral groundwater depletion.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize OKC's dual Atoka pipeline pumping schedules, Draper/Hefner ozone/GAC upgrades, and Norman Lake Thunderbird potable reuse under multi-year Southern Plains drought holdouts.
- [source](https://www.okc.gov/departments/utilities)

### Northeast Oklahoma (Tulsa, Broken Arrow, Stillwater) & Rural Water Districts: Chronic DBP Violations vs. Regional Surface Hubs (2025)

- **Corridor:** Tulsa Metro (Spavinaw/Oologah), Payne County (Stillwater) & Rural Oklahoma · **Cities:** Tulsa, Broken Arrow, Stillwater
- **Standalone path:** Hundreds of tiny rural Oklahoma towns & rural water districts failing EPA TTHM/HAA5 disinfection-byproduct MCLs on warm shallow lakes
- **Regional path:** Extend regional wholesale water from Tulsa (Spavinaw/Mohawk/A.B. Jewell) & upgrade shared ozone/GAC DBP precursor removal across regional hubs (cost not publicly released yet)
- **Outcome:** Tulsa wholesales across metro suburbs; Oklahoma DEQ using IIJA/OWRB grants to consolidate chronic-DBP small systems
- **Why:** Warm, shallow prairie reservoirs across Oklahoma produce heavy natural organic carbon, causing dozens of small rural water systems to fail EPA's TTHM and HAA5 Stage 2 DBP limits every summer. Small towns cannot operate ozone or GAC precursor barriers on thin rate bases; consolidating rural districts onto major metro hubs (Tulsa, OKC, Broken Arrow) cuts chronic DBP exposure permanently.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: compare regional wholesale distribution tie-ins from Tulsa/OKC against standalone small-town GAC/chloramine DBP retrofits under 95F summer reservoir TOC and TTHM/HAA5 holdouts.
- [source](https://www.okc.gov/departments/utilities)

## Hub notes and sources

**Oklahoma City Water Utilities Trust — Draper, Hefner & Dual 100-Mile Atoka Pipeline System** (`okc_atoka_draper_hefner_hub`)
  - Source water: Lake Atoka / McGee Creek (100-mi SE OK pipelines), Lake Stanley Draper, Lake Hefner & Canton Lake
  - Central Oklahoma's flagship 210+ MGD wholesale backbone (Hefner 75–100 MGD + Draper/Overholser serving ~644k retail + 17 suburban wholesale partners), adding the $700M–$800M Second 100-Mile Atoka Pipeline to double southeastern raw-water reliability. [source](https://www.okc.gov/departments/utilities)
