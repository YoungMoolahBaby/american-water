# Pennsylvania: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in Pennsylvania paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 2 core regional hub(s) covering ~2,120,000 hub residents with **+338 MGD** combined average-day firm headroom ($600M–$650M anchor capital, **$283–307/person**), paired with **2** priority regionalization corridor case studies ($600M–$650M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Philadelphia Water Department — Baxter, Queen Lane & Belmont Plants | 2 | 235 / 320 MGD | 546 / 546 MGD | **311 MGD** | $500M ($313/person) |
| Pittsburgh Water (PWSA) — Aspinwall Allegheny River Treatment Plant | 6 | 73 / 95 MGD | 100 / 117 MGD | **27 MGD** | $100M–$150M ($192/person) |

## Standalone vs. regional engineering comparisons

### Southeastern PA Corridor (Philadelphia & Suburban Montgomery/Bucks/Chester): Suburban PFAS Micro-Wells vs. River Backbones (2025)

- **Corridor:** Delaware & Schuylkill River Basins (Philadelphia & Collar Counties) · **Cities:** Philadelphia, SE PA Suburbs (Aqua PA Main)
- **Standalone path:** Treat dozens of contaminated suburban AFFF/industrial PFAS wellfields individually while Philadelphia tackles $500M urban LSLR/main backlog ($500M)
- **Tracked standalone projects in `data/fixes.toml`:** $500M
- **Regional path:** Leverage Philadelphia's 300+ MGD surplus river capacity & Aqua PA's multi-county surface/GAC network for regional PFAS displacement (cost not publicly released yet)
- **Outcome:** Aqua PA rolling out multi-site PFAS GAC/IX across suburban wells; PWD using EPA WIFIA/PENNVEST funds for LSLR and clearwell/main renewal
- **Why:** Southeastern Pennsylvania hosts some of the nation's highest legacy military/industrial PFAS detections (Willow Grove/Warminster/Horsham) right next to Philadelphia's massive 546 MGD Delaware/Schuylkill river hub. Municipal Act 12 privatization battles and separate borough authorities split the region's rate base instead of co-optimizing surplus river filtration and shared GAC regeneration.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: compare wholesale surface-water transfers from Philadelphia's 300+ MGD spare capacity against standalone suburban PFAS GAC/IX plants under Delaware River salt-front drought and PA/EPA 4.0 ppt PFAS holdouts.
- [source](https://water.phila.gov/lead/)

### Western PA Three Rivers Corridor (Pittsburgh PWSA, PA American & Erie): Fragmented Borough Systems vs. Regional Public Hub (2025)

- **Corridor:** Allegheny County & Northwest PA (Pittsburgh & Erie) · **Cities:** Pittsburgh (PWSA), Greater Pittsburgh (PA American), Erie
- **Standalone path:** Dozens of shrinking industrial river-valley municipal water authorities with 30%–50% leaks & aging lead lines ($100M–$150M PWSA anchor) ($100M–$150M)
- **Tracked standalone projects in `data/fixes.toml`:** $100M–$150M
- **Regional path:** Consolidate distressed Allegheny-valley systems onto modernized PWSA Aspinwall clearwell/plant & Erie Lake Erie surplus capacity (cost not publicly released yet)
- **Outcome:** PWSA rebuilding clearwell/pumping and leading national LSLR execution while private acquisitions absorb smaller distressed boroughs
- **Why:** Pennsylvania has over 1,900 community water systems—many legacy steel/coal boroughs with shrinking populations, steep hillside pressure zones, and unaffordable per-customer debt. PWSA's turnaround (orthophosphate optimization + 11,000+ free lead line replacements) shows public regional capacity can work when backed by PENNVEST/IIJA forgiveness, whereas fragmented boroughs remain vulnerable to high-priced investor-owned rollups.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: model regionalized Allegheny-valley pressure-zone interconnects and pooled LSLR/clearwell redundancy across PWSA and bordering river boroughs under winter freeze-thaw main-break holdouts.
- [source](https://www.pgh2o.com/)

## Hub notes and sources

**Philadelphia Water Department — Baxter, Queen Lane & Belmont Plants** (`pwd_philadelphia_rivers`)
  - Source water: Delaware River (Baxter) & Schuylkill River (Queen Lane, Belmont)
  - Pennsylvania's largest drinking-water hub (546 MGD rated across three river plants serving ~1.6M residents with >300 MGD average headroom), executing a $500M WIFIA/IIJA-backed lead service line and water-main modernization package. [source](https://water.phila.gov/lead/)

**Pittsburgh Water (PWSA) — Aspinwall Allegheny River Treatment Plant** (`pwsa_pittsburgh_aspinwall`)
  - Source water: Allegheny River (surface water)
  - Western Pennsylvania's core public river plant (~70–76 MGD average, >100 MGD peak capacity) undergoing a century-old 44-Mgal clearwell bypass/modernization alongside Pittsburgh's landmark $100M–$150M Community Lead Response Program (11,000+ lead lines replaced). [source](https://www.pgh2o.com/)
