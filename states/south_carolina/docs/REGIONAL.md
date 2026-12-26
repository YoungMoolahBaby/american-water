# South Carolina: regionalization vs. standalone plants

Written by `cargo run -- report` from `data/regional.toml`, `data/fixes.toml` and `data/cities/*.toml`. Do not edit by hand.

Core regional drinking-water hubs in South Carolina paired with real corridor consolidation and standalone-vs.-regional case studies—framing candidate L4 Goodhart-gated physical models in CortenForge.

**Regional snapshot:** 2 core regional hub(s) covering ~704,828 hub residents with **+144.4 MGD** combined average-day firm headroom ($405M–$537M anchor capital, **$575–762/person**), paired with **2** priority regionalization corridor case studies ($405M–$537M tracked corridor project capital).

## Core regional surface-water hubs

| Hub | Communities | Avg / peak demand | Firm / max capacity | Avg headroom | Anchor plant cost |
|---|---|---|---|---|---|
| Charleston Water System — Hanahan Water Treatment Plant | 10 | 64 / 92 MGD | 115.4 / 115.4 MGD | **51.4 MGD** | $130M–$172M ($466/person) |
| Greenville Water — Adkins (90 MGD Lake Keowee) & Stovall (75 MGD Table Rock/Saluda) Plants | 8 | 72 / 115 MGD | 165 / 165 MGD | **93 MGD** | $275M–$365M ($645/person) |

## Standalone vs. regional engineering comparisons

### SC Lowcountry & Coastal Corridor (Charleston, Beaufort-Jasper & Grand Strand): Coastal Salinity/PFAS vs. Regional River Hubs (2025)

- **Corridor:** Lowcountry & Pee Dee Coast (Charleston, Beaufort, Jasper & Horry Counties) · **Cities:** Charleston, Beaufort / Hilton Head (BJWSA), Myrtle Beach / Grand Strand (GSWSA)
- **Standalone path:** Small coastal island systems pumping saltwater-intruded Floridan wells & facing high TOC/DBP and industrial PFAS ($130M–$172M Charleston anchor) ($130M–$172M)
- **Tracked standalone projects in `data/fixes.toml`:** $130M–$172M
- **Regional path:** Consolidate coastal towns onto Charleston Hanahan (115.4 MGD), Beaufort-Jasper Savannah River & Grand Strand regional surface hubs with shared PFAS GAC (cost not publicly released yet)
- **Outcome:** Charleston, Beaufort-Jasper & Grand Strand Water & Sewer Authority already anchor regional coastal wholesale while adding PFAS upgrades
- **Why:** South Carolina's booming coast suffers from rapid Floridan Aquifer drawdown, saltwater intrusion, dark swamp-river organic carbon (high TTHM/HAA5 precursor risk), and upstream industrial PFAS detections. Regional authorities like Charleston Water, BJWSA, and GSWSA prove wholesale surface-water pipelines beat isolated barrier-island wells—and now need pooled GAC/IX retrofits ahead of 2029 EPA PFAS limits.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: co-optimize Lowcountry river-blending ratios (Edisto vs. Bushy Park), GAC/IX PFAS polishing, and hurricane backup transmission loops under coastal surge and high-TOC DBP holdouts.
- [source](https://www.charlestonwater.com/)

### Upstate & Midlands Corridor (Greenville 165 MGD & Columbia 150 MGD): Distressed Small Rural Towns vs. Regional Wholesale Spines (2025)

- **Corridor:** Upstate Blue Ridge (Greenville) & Midlands (Columbia / Richland-Lexington) · **Cities:** Greenville, Columbia
- **Standalone path:** Small Piedmont/Midlands textile-mill towns operating failing legacy pipes & high-TTHM/PFAS plants ($275M–$365M Greenville anchor) ($275M–$365M)
- **Tracked standalone projects in `data/fixes.toml`:** $275M–$365M
- **Regional path:** Use SC Infrastructure Investment Program (SCIIP) & SRF grants to interconnect distressed small towns onto Greenville (165 MGD) & Columbia (150 MGD) hubs (cost not publicly released yet)
- **Outcome:** Greenville Water replacing legacy galvanized lines & expanding Adkins main; SC RIA directing ARPA/SCIIP funds to regional consolidations
- **Why:** South Carolina's Rural Infrastructure Authority (RIA) has identified dozens of small legacy mill and rural systems with 40%+ water loss, chronic DBP violations, and unaffordable PFAS compliance costs—sitting within 10–25 miles of Greenville's pristine 165 MGD mountain reservoirs or Columbia's 150 MGD Lake Murray/Canal system. Grant-funded regionalization pipelines eliminate recurring small-system boil-water advisories permanently.
- **Next engineering question (CortenForge):** Candidate L4 CortenForge model: optimize Upstate/Midlands wholesale transmission extensions from Greenville Adkins and Columbia Lake Murray to small high-loss Piedmont towns against standalone micro-plant rehabilitation.
- [source](https://www.greenvillewater.com/)

## Hub notes and sources

**Charleston Water System — Hanahan Water Treatment Plant** (`charleston_hanahan_wtp`)
  - Source water: Bushy Park Reservoir (Cooper River) & Edisto River (blended surface water)
  - South Carolina's largest drinking-water plant (115.4 MGD permitted), supplying retail and wholesale water across the booming Charleston tri-county region while advancing a $130M–$172M modernization and PFAS compliance capital program. [source](https://www.charlestonwater.com/)

**Greenville Water — Adkins (90 MGD Lake Keowee) & Stovall (75 MGD Table Rock/Saluda) Plants** (`greenville_adkins_stovall_hub`)
  - Source water: Protected Blue Ridge upland reservoirs (Table Rock, North Saluda & Lake Keowee)
  - Upstate South Carolina's 165 MGD clean-watershed backbone (protected Table Rock/Saluda + 150 MGD permitted Lake Keowee withdrawal), pairing $275M–$365M in legacy galvanized-pipe replacement and transmission expansion with ample regional wholesale headroom. [source](https://www.greenvillewater.com/)
