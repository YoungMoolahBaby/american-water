# West Virginia: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in West Virginia paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 1 core regional hub(s) covering ~209,283 hub residents with **+22 MGD** combined average-day firm headroom ($221M–$260M anchor capital, **$1,056–1,242/person**), paired with **2** priority regionalization corridor case studies ($237.8M–$281M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| WV American Water — Kanawha Valley Elk River Treatment Plant | 15 | 28 / 38 MGD | 50 / 50 MGD | **22 MGD** | $221M–$260M ($1,056/person) |

## Standalone vs. regional engineering comparisons

### Kanawha & Southern WV Distressed PSDs: Standalone Micro-Plants vs. Regional Backbone Integration (2025)

- **Corridor:** Kanawha Valley & Southern Coalfield Corridor · **Cities:** Charleston (Kanawha Valley), Huntington
- **Standalone path:** Patch isolated small Public Service Districts (PSDs) with standalone grants & emergency repairs ($221M–$260M)
- **Tracked standalone projects in `data/fixes.toml`:** $221M–$260M
- **Regional path:** Consolidate distressed PSDs onto upgraded Kanawha/Huntington river hubs with backup intakes (cost not publicly released yet)
- **Outcome:** Incremental PSC-supervised receiverships and acquisitions (e.g., Armstrong PSD & Montgomery Heights in Sept 2025)
- **Why:** West Virginia has 440+ community water systems—many small mountain PSDs losing 30%–50% of treated water through steep, aging mains without the rate base to fund certified operators or capital reserves. Piecemeal acquisitions fix individual failures after collapse rather than co-designing regional pressure zones and secondary source redundancy.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize secondary Kanawha River raw-water backup intake + high-head booster corridors to distressed neighboring PSDs against standalone micro-plant rehabilitation under steep-terrain surge and winter main-break holdouts.
- [source](https://www.amwater.com/wvaw/)

### Mid-Ohio Valley PFAS Corridor (Parkersburg & Wheeling): Individual Wellhead GAC vs. Regional Pooling (2026)

- **Corridor:** Mid-Ohio Valley (Wood & Ohio Counties) · **Cities:** Parkersburg, Wheeling
- **Standalone path:** Parkersburg standalone post-filter GAC plant ($16.8M–$21.0M) + separate rural PSD PFAS retrofits ($16.8M–$21M)
- **Tracked standalone projects in `data/fixes.toml`:** $16.8M–$21M
- **Regional path:** Shared Mid-Ohio Valley PFAS GAC treatment, media regeneration & bulk interconnection (cost not publicly released yet)
- **Outcome:** Parkersburg moving ahead with standalone GAC design on WVDEP DWSRF priority list ahead of 2029 EPA MCL
- **Why:** Parkersburg's alluvial wellfield sits directly downstream of the legacy Washington Works C8/PFOA fluoropolymer corridor (29.1 ppt average, 46.5 ppt peak PFOA in EPA UCMR 5). While Parkersburg has the 34k-resident base to finance a $16.8M–$21.0M GAC plant with Emerging Contaminants grants, smaller neighboring Wood County PSDs face punishing per-household O&M costs for standalone carbon changeouts.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: compare standalone wellhead GAC contactors vs. regional bulk export and pooled carbon reactivation across Ohio River alluvial plumes under +30% influent PFOA spike and empty-bed contact time (EBCT) holdouts.
- [source](https://dep.wv.gov/WWE/Programs/SRF/Pages/default.aspx)

## Hub notes and sources

**WV American Water — Kanawha Valley Elk River Treatment Plant** (`wvaw_kanawha_valley`)
  - Source water: Elk River (surface water)
  - West Virginia's largest drinking-water hub (50 MGD Elk River plant serving ~209,000 residents across Charleston and Kanawha Valley communities, including the Sept 2025 absorption of distressed Armstrong PSD and Montgomery Heights). Single-intake Elk River vulnerability (exposed in the 2014 MCHM spill) makes secondary Kanawha River backup capacity and regional interconnect hardening the central L4 engineering priority. [source](https://www.amwater.com/wvaw/)
