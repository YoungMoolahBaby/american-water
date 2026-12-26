# Minnesota water: governance, funding and structural seams

Written by `cargo run -- report` from `data/governance.toml`, `data/scorecard.toml`, `data/standards.toml`, `data/cities/*.toml` and `data/fixes.toml`. Do not edit by hand.

Layer 3 showed that smaller Minnesota groundwater cities pay **$1,747–$4,840/person** for single-hazard treatment plants while St. Paul's regional plant runs **$556/person**. This page maps who legally owns each piece of the system, where the capital money actually comes from, and where water problems fall between agencies.

**10 Minnesota bodies/actor groups mapped (vs. Israel, Singapore, Netherlands, and Denmark), 9 funding streams tracked, 7 structural seams identified.**

## Capital funding reality check

Three accounting rules keep this table honest:
1. **Pipes and plants stay separate from watershed money.** Minnesota's EPA-surveyed infrastructure need ($16.9B over 20 years) is strictly municipal pipes, treatment plants, and sewers; Legacy Clean Water Fund watershed spending is listed separately so it never hides the pipe-and-plant shortfall.
2. **Grants stay separate from loans.** Low-interest PFA loans save interest, but local water bills still repay 100% of the principal.
3. **One-time pots stay separate from recurring capacity.** Finite money (the 3M settlement, federal IIJA lead-line and emerging-contaminant grants) helps today's projects but cannot be counted as permanent annual funding.

| Bucket | Amount | Counts against $16.9B pipe/plant need? | Who actually pays |
|---|---|---|---|
| **EPA 20-year pipe & plant need (annualized)** | **$845M/yr** ($16.9B / 20 yrs) | **Baseline need** | Utilities, state, federal |
| Recurring state infrastructure grants (WIF + PSIG) | $50M–$100M/yr | Yes — directly lowers local bills | State bonding & Legacy appropriation |
| Recurring low-interest loans (DWSRF + CWSRF sustainable capacity) | $248M/yr | Financing only — **repaid by water bills** | Local utility ratepayers (lower interest) |
| **Remaining annual capital burden after recurring grants** | **$745M–$795M/yr** | **Carried by local bills, municipal debt, or one-time aid** | Local ratepayers (only $248M/yr fits in sustainable PFA loans) |
| *Separate:* Recurring watershed & source protection (Clean Water Fund) | $152M/yr | **No** — lakes, farms, monitoring & source protection | State Legacy 3/8% sales tax |
| *Separate:* Finite one-time infrastructure pots (LSLR, 3M settlement, IIJA EC) | $1,287M–$1,412M total | **Temporary** — expires or restricted by geography | State GF/bonds, federal IIJA, 3M settlement |

## Who owns what: Minnesota vs. Israel, Singapore, Netherlands, and Denmark

| Jurisdiction | Body | Role | Legally owns | Cannot do / seam |
|---|---|---|---|---|
| Minnesota | Minnesota Department of Health (MDH) | regulator | Enforces federal Safe Drinking Water Act rules for 6,582 public water systems, ranks drinking-water projects on the Project Priority List (PPL), licenses well drillers, and sets non-binding Health-Based Values (HBVs) for contaminants like manganese and PFAS. | Cannot enforce its own stricter health guidance (such as 100 ppb manganese or 0.24 ppt PFOA) without federal or statutory MCLs, cannot force private well owners to re-test after drilling, and does not build or finance treatment plants. |
| Minnesota | Minnesota Pollution Control Agency (MPCA) | regulator | Monitors surface and groundwater quality, compiles the Impaired Waters List (3,998 impaired waters in 2026), permits wastewater and stormwater discharges, ranks Clean Water PPL projects, and co-manages the 3M PFAS settlement with DNR. | Does not regulate public drinking water taps or farm fertilizer practices directly, and lacks direct authority over municipal road-salt application rates or home water softeners. |
| Minnesota | Minnesota Department of Natural Resources (DNR) | regulator | Issues groundwater and surface-water appropriation permits (over 10,000 gal/day or 1M gal/yr), tracks municipal water loss and conservation plans, manages lake/stream levels, and co-manages the 3M PFAS settlement. | Does not enforce drinking-water quality standards or finance municipal water plants; about a third of large utilities still report questionable water-loss figures. |
| Minnesota | Minnesota Department of Agriculture (MDA) | regulator | Regulates agricultural fertilizers and pesticides, implements the Groundwater Protection Rule for nitrogen fertilizer, and runs voluntary private-well nitrate testing in agricultural townships. | Does not treat drinking water or regulate municipal utilities; nitrate reductions from farm practices can take years to decades to reach deep wells. |
| Minnesota | Board of Water and Soil Resources (BWSR) | planner | Administers the largest share of Legacy Clean Water Fund watershed grants ($139.3M in FY2026–27) through 88 soil and water conservation districts and watershed districts for nonpoint runoff, buffers, and soil health. | Does not regulate public utilities, enforce Safe Drinking Water Act rules, or fund municipal drinking-water treatment plants or lead pipe replacement. |
| Minnesota | Environmental Quality Board (EQB) | planner | Publishes the five-year State Water Plan and coordinates policy across the water agencies. | Has no regulatory enforcement power, no utility operations, and no capital funding authority to make agencies or cities execute the plan. |
| Minnesota | Metropolitan Council (Environmental Services) | operator | Operates regional wastewater interceptors and treatment plants for the seven-county Twin Cities metro and conducts regional water-supply planning. | Does not own, operate, or wholesale drinking-water treatment plants or pipes—each metro suburb still builds and finances its own drinking-water system independently. |
| Minnesota | Minnesota Public Facilities Authority (PFA) | funder | Manages $2.5B in revolving fund assets (DWSRF, CWSRF), issues AAA revenue bonds, and awards state WIF, PSIG, LSLR, and Emerging Contaminants grants on a board of six agency commissioners (DEED, MPCA, MDH, MDA, MnDOT, MMB). | Cannot initiate projects, mandate regional sharing, or fund projects that have not first cleared MDH or MPCA priority lists and municipal credit reviews; sustainable SRF lending ($248M/yr) is far below $2.04B in 2026 IUP requests. |
| Minnesota | Minnesota Local Public Water Systems (965 community systems) | operator | 729 cities/towns plus 236 other community systems drill wells, run treatment plants, maintain distribution pipes, set local water rates, and carry municipal debt for capital projects. | Small and mid-size utilities lack economies of scale ($1,747–$4,840/person for new plants vs. $556/person in St. Paul), cannot control upstream farm/road-salt pollution, and struggle with dedicated cybersecurity and engineering staff. |
| Minnesota | Private Well Owners (~1.2 million Minnesotans) | owner | Each homeowner owns, tests, maintains, and pays to treat their own well (about 21% of the state population). | Not covered by the Safe Drinking Water Act or municipal capital grants; after initial well construction, no agency requires ongoing testing for nitrate, arsenic, manganese, or PFAS. |
| Israel | Israel Water Authority | regulator | Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national water tariffs that recover full infrastructure cost across 56 municipal water corporations. | Still faces local municipal distribution-loss variation and relies on coastal Mediterranean desalination access that landlocked Minnesota does not have. |
| Israel | Mekorot (Israel National Water Company) | operator | National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipes supplying local corporations. | Operates bulk supply rather than local household service lines, though its unified grid prevents small towns from each building isolated treatment plants. |
| Singapore | PUB, Singapore's National Water Agency | operator | Single national statutory board (since 2001) running the entire water loop—catchments, drinking-water treatment, 100% piped distribution, used-water collection, NEWater reuse, desalination, drainage, and unified tariffs. | Operates in a dense island city-state with sea outfall for brine and no agricultural watershed politics, so its reuse/desalination mix does not copy straight onto Minnesota. |
| Netherlands | 10 Dutch Public Regional Drinking Water Companies (Vewin) | operator | Ten publicly owned regional monopolies (consolidated from >200 utilities since 1950) supplying 18.05 million residents through 121,565 km of chlorine-free pipes, funding €899M/yr in capital investment from full-cost water tariffs (~€2.17/m³). | Do not directly regulate upstream farm fertilizer, pesticide, or industrial PFAS discharges—so Dutch utilities still depend on national and EU source-protection enforcement to avoid escalating treatment costs. |
| Netherlands | Human Environment and Transport Inspectorate (ILT, Netherlands) | regulator | National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% of statutory measurements met in 2025), supply security, and asset resilience across all 10 regional utilities. | Cannot directly remediate private indoor lead plumbing inside older buildings or unilaterally restrict upstream transboundary river pollution entering from outside the Netherlands. |
| Denmark | Danish Waterworks & National Groundwater Framework (DANVA / GEUS) | operator | Decentralized municipal and cooperative waterworks supplying ~99% minimally treated groundwater, paired with national GEUS aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax (6.85% average loss). | Heavy reliance on untreated groundwater makes Danish utilities acutely vulnerable to legacy agricultural pesticides and nitrate, forcing stricter land-use protection zones around wellfields. |

## Funding streams

| Stream | Administrator | Scope | Mechanism | Scale | Eligible fixes | Key bottleneck |
|---|---|---|---|---|---|---|
| Drinking Water State Revolving Fund (DWSRF) | Minnesota Public Facilities Authority (PFA) | pipes & plants | revolving loan (repaid) | $64M/yr | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Surface-water plant upgrade with ozonation; Centralized Reverse Osmosis (RO) plant | Sustainable lending capacity is $64M/yr against $923M in 2026 regular IUP requests ($3.0B on the 5-year PPL). Loans save interest (e.g., South St. Paul's 2.3% rate) but ratepayers still repay 100% of principal. |
| Clean Water State Revolving Fund (CWSRF) | Minnesota Public Facilities Authority (PFA) | pipes & plants | revolving loan (repaid) | $184M/yr | Watershed & salt/fertilizer source protection | Sustainable lending capacity is $184M/yr against $888M in 2026 IUP requests ($4.3B on the 5-year PPL). Primarily finances municipal wastewater and stormwater systems via loans repaid on sewer bills. |
| State WIF & PSIG Infrastructure Grants | Minnesota Public Facilities Authority (PFA) | pipes & plants | grant / settlement | $50M–$100M/yr | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Surface-water plant upgrade with ozonation; Centralized Reverse Osmosis (RO) plant | Depends on biennial legislative bonding; WIF only triggers when household water bills exceed 1.2% of median household income (1.4% wastewater) and caps grants at $10M ($12M for PSIG). PFA reported $103M in unfunded WIF backlog in Feb 2025. |
| Lead Service Line Replacement Program (State + IIJA) | Minnesota Public Facilities Authority (PFA) | pipes & plants | grant / settlement | $527M total (FY2023–2026 committed ($243M state GF, $15M bonds, $269M IIJA) vs. $1.5B need) | Full lead service line replacement | Covers only about one-third of Minnesota's $1.5B estimated cost (~100,000 lines). In 2026 cities requested $376M and PFA had to cap the fundable IUP at $229M—leaving cities like Coon Rapids ($650k cap of $1.6M) and St. Paul ($250M short) waiting for more appropriations. |
| Emerging Contaminants Grants (IIJA + 2025 State Statute) | Minnesota Public Facilities Authority (PFA) | pipes & plants | grant / settlement | $40.4M–$65M total (IIJA FY2022–2026 federal EC grants ($40.4M in first 3 yrs) plus 2025 state cap ($5M/project)) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Oxidation and biological/gravity filtration; Centralized Reverse Osmosis (RO) plant | Tiny next to multi-well PFAS costs: Minnesota's 2025 Emerging Contaminants grant (MS 446A.082) caps state aid at 50% up to $5M minus federal EC funds, while single-city PFAS plants cost $69M (Hastings) to $300M–$400M (Woodbury). |
| 3M East Metro PFAS Settlement | Minnesota Pollution Control Agency (MPCA) | pipes & plants | grant / settlement | $720M–$820M total (2018 $850M settlement (~$720M net, >$820M with interest), East Metro only) | Granular Activated Carbon (GAC) plant; Anion exchange treatment; Centralized Reverse Osmosis (RO) plant; Watershed & salt/fertilizer source protection | Legally restricted to the East Metro 3M contamination area (e.g., Woodbury and Hastings). Communities elsewhere in Minnesota—and even nearby systems outside settlement priority—cannot use it for PFAS plants. |
| Clean Water Fund (Legacy Amendment) | Board of Water and Soil Resources (BWSR) | watershed & source | grant / settlement | $152M/yr | Watershed & salt/fertilizer source protection | Dedicated constitutional sales-tax revenue (~$303.9M in FY2026–27) split across seven agencies primarily for farm conservation, buffers, lakes, rivers, and monitoring—not municipal drinking-water treatment plants or distribution pipes. |
| Local Utility Water & Sewer Rates and Municipal Bonds | Minnesota Local Public Water Systems (965 community systems) | pipes & plants | local rates / out-of-pocket | residual (no statewide total) | Full lead service line replacement; Corrosion control treatment (orthophosphate / pH); Granular Activated Carbon (GAC) plant; Anion exchange treatment; Radium removal (HMO media or cation softening); Oxidation and biological/gravity filtration; Surface-water plant upgrade with ozonation; Centralized Reverse Osmosis (RO) plant; Watershed & salt/fertilizer source protection | Carries the overwhelming share of Minnesota's $845M/yr capital need plus all ongoing operations—and hits small cities hardest because costs split across far fewer ratepayers. |
| Resident Out-of-Pocket Filters & Private Well Upkeep | Private Well Owners (~1.2 million Minnesotans) | home / private well | local rates / out-of-pocket | residual (no statewide total) | Under-sink Reverse Osmosis (NSF/ANSI 58); Certified carbon filter (NSF/ANSI 53) | Cheapest immediate protection ($50–$800 upfront) for drinking/cooking water, but leaves renters and low-income households behind and fails when cartridges are not maintained. |

## Structural seams (where problems fall through)

### 965 utilities building single-hazard plants one city at a time

- **Bodies involved:** Minnesota Local Public Water Systems (965 community systems); Minnesota Public Facilities Authority (PFA); Metropolitan Council (Environmental Services); Minnesota Department of Health (MDH)
- **Visible right now in:** South St. Paul, Inver Grove Heights, Woodbury, Hastings, Cottage Grove, Stillwater, Oakdale, Lake Elmo, Apple Valley, Brooklyn Park, Lino Lakes, St. Paul
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), Manganese, Radium-226 & 228 (combined), Gross Alpha (radioactive)
- **Scorecard measures:** Separate public water systems; State and regional bodies that share responsibility for water; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** Every suburb builds its own wells and single-contaminant plant even when neighbors sit across the street. Per-person capital cost explodes from $556/person in St. Paul to $1,747–$4,840/person in Lino Lakes, Hastings, and Woodbury, while South St. Paul now has to weigh building a standalone PFAS plant against simply piping in treated water from St. Paul Regional Water Services.
- **Concrete Minnesota lever:** Fund regional wholesale interconnections and joint-powers water treatment plants through PFA priority-list bonus points and Met Council regional drinking-water authority (similar to how Met Council already regionalizes metro wastewater).
- **Global benchmark contrast:** Israel's Mekorot runs a unified national bulk water grid and Singapore's PUB runs one system for the entire country—neither expects a 20,000-person suburb to finance its own advanced treatment plant from scratch.
- [source](https://www.southstpaulmn.gov/895/PFAS)

### MDH health guidance with zero legal enforcement power

- **Bodies involved:** Minnesota Department of Health (MDH); Minnesota Local Public Water Systems (965 community systems)
- **Visible right now in:** Lino Lakes, Woodbury, St. Paul, Minneapolis, Coon Rapids
- **Hazards affected:** Manganese, Sodium, Anatoxin-a (algal toxin), PFOA (PFAS)
- **Scorecard measures:** People on public water with manganese above the infant guidance (100 µg/L); Public water systems meeting every federal health standard
- **What drops through the seam:** MDH publishes health limits (100 ppb infant manganese, 0.24 ppt PFOA, 0.1 ppb anatoxin-a) and EPA publishes 20 ppm low-sodium guidance, yet cities can exceed them while still reporting 100% legal compliance and zero violations—leaving 1 in 10 Minnesotans on public water above infant manganese guidance.
- **Concrete Minnesota lever:** Authorize MDH by statute to adopt enforceable Minnesota Maximum Contaminant Levels (starting with manganese above 100/300 ppb) paired with dedicated PFA grant eligibility so small cities are not hit with an unfunded mandate.
- **Global benchmark contrast:** PUB Singapore enforces strict WHO-aligned standards across every tap directly (100% compliance for 10 straight years), and Israel's single Ministry/Water Authority structure pairs health rules directly with national tariff funding.
- [source](https://www.health.state.mn.us/communities/environment/water/contaminants/manganese.html)

### 2033 lead-free goal colliding with capped state grants

- **Bodies involved:** Minnesota Public Facilities Authority (PFA); Minnesota Department of Health (MDH); Minnesota Local Public Water Systems (965 community systems)
- **Visible right now in:** St. Paul, Minneapolis, South St. Paul, Coon Rapids, Hastings, Inver Grove Heights, Stillwater, Oakdale, White Bear Lake
- **Hazards affected:** Lead
- **Scorecard measures:** Lead service lines still in the ground; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** Minnesota targets zero lead lines by 2033 ($1.5B total), but only $527M is committed so far. In 2026 cities asked for $376M and PFA had to cap awards at $229M (Coon Rapids capped at $650k of $1.6M; St. Paul needs $250M more; Inver Grove Heights still has 1,757 unknown lines). Meanwhile split public/private pipe ownership slows excavation unless owners sign access agreements.
- **Concrete Minnesota lever:** Enact multi-year predictable state LSLR funding (~$150M/yr through 2033) plus mandatory material verification at home sale and streamlined right-of-entry ordinances so cities replace full lines block-by-block.
- **Global benchmark contrast:** Israel and Singapore do not split street-to-meter pipe governance across 965 separate city ordinances or rely on one-off legislative bonding sessions to finish basic pipe replacement.
- [source](https://mn.gov/deed/assets/mpfa-2026-lead-service-line-replacement-report_tcm1045-768161.pdf)

### PFAS funding depends on zip code, not contamination

- **Bodies involved:** Minnesota Pollution Control Agency (MPCA); Minnesota Department of Natural Resources (DNR); Minnesota Public Facilities Authority (PFA); Minnesota Department of Health (MDH); Minnesota Local Public Water Systems (965 community systems)
- **Visible right now in:** Woodbury, Hastings, Cottage Grove, Oakdale, Lake Elmo, Stillwater, Brooklyn Park, Apple Valley, South St. Paul, St. Paul, Coon Rapids, Inver Grove Heights, White Bear Lake
- **Hazards affected:** PFOA (PFAS), PFOS (PFAS), PFHxS (PFAS)
- **Scorecard measures:** People served by water systems that tested above the federal PFAS limits; Drinking water and wastewater work needed over 20 years
- **What drops through the seam:** East Metro cities inside the 3M settlement area (Woodbury, Hastings) access hundreds of millions in settlement grants, while PFAS-affected systems elsewhere face a $5M state Emerging Contaminants grant cap and must either hike water bills or wait out federal 2029 deadline extensions.
- **Concrete Minnesota lever:** Create a statewide polluter-pays / PFAS remediation pool outside the 3M settlement boundary and raise the MS 446A.082 Emerging Contaminants grant cap above $5M for multi-well or regional PFAS plants.
- **Global benchmark contrast:** Israel's uniform national water tariff pools major treatment capital across all ratepayers nationwide instead of making a town's water bill depend on which company polluted its aquifer.
- [source](https://3msettlement.state.mn.us/)

### Upstream polluters regulated by one agency; downstream cities pay to treat

- **Bodies involved:** Minnesota Department of Agriculture (MDA); Minnesota Pollution Control Agency (MPCA); Board of Water and Soil Resources (BWSR); Minnesota Department of Health (MDH); Minnesota Local Public Water Systems (965 community systems)
- **Visible right now in:** Hastings, St. Paul, Minneapolis, Woodbury, Oakdale, Burnsville, Apple Valley, Brooklyn Park, Coon Rapids, Inver Grove Heights
- **Hazards affected:** Nitrate (as nitrogen), Sodium, Anatoxin-a (algal toxin)
- **Scorecard measures:** Assessed water bodies that fail at least one standard; Waters impaired by salt (chloride); Private wells above the nitrate limit (10 mg/L)
- **What drops through the seam:** Farm fertilizer runoff (MDA/BWSR), road salt and home water-softener brine (MPCA/local), and lake nutrient loading (MPCA/DNR) contaminate aquifers and rivers—while city water utilities (MDH) and ratepayers absorb millions in nitrate ion-exchange plants, ozonation upgrades, and rising sodium/chloride with no ocean outfall for RO brine.
- **Concrete Minnesota lever:** Tie Clean Water Fund watershed grants directly to drinking-water wellhead nitrate/chloride reduction targets, expand smart-salting liability reform and softener-efficiency rebates, and fund centralized lime softening where hard water (like IGH's 20–22 grains) drives household salt dumping.
- **Global benchmark contrast:** PUB Singapore controls both the catchment and the treatment plant under one roof; Minnesota's inland geography also means salty RO/IX brine cannot be piped to an ocean like in Israel and Singapore, making upstream salt and nitrate prevention even more essential.
- [source](https://www.eqb.state.mn.us/sites/eqb/files/appendix_a_0.pdf)

### 1.2 million Minnesotans on private wells with no required re-testing

- **Bodies involved:** Private Well Owners (~1.2 million Minnesotans); Minnesota Department of Health (MDH); Minnesota Department of Agriculture (MDA)
- **Hazards affected:** Nitrate (as nitrogen), Arsenic, Manganese, Radium-226 & 228 (combined)
- **Scorecard measures:** People drinking from a private well; Private wells above the nitrate limit (10 mg/L); New private wells above the arsenic limit (10 µg/L)
- **What drops through the seam:** About 21% of Minnesotans drink from private wells that fall completely outside the Safe Drinking Water Act. After a well is drilled, nobody is required to test it again—even though roughly 1 in 10 tested new wells fail arsenic and Southeast/Central Minnesota aquifers show widespread nitrate.
- **Concrete Minnesota lever:** Require certified water-quality testing (nitrate, arsenic, manganese, coliform, and local PFAS where flagged) at property transfer and offer income-tiered state rebates for certified NSF 58/53 point-of-use treatment or rural water hookups.
- **Global benchmark contrast:** Singapore serves 100% of residents on a single tested public network; Minnesota's rural geography means private wells will remain, so mandatory point-of-sale testing and subsidized home filtration are the realistic bridge.
- [source](https://www.health.mn.gov/communities/environment/water/cwf/wells.html)

### Hundreds of tiny utilities exposed on leaks and cybersecurity

- **Bodies involved:** Minnesota Local Public Water Systems (965 community systems); Minnesota Department of Natural Resources (DNR); Minnesota Department of Health (MDH); Minnesota Public Facilities Authority (PFA)
- **Visible right now in:** Coon Rapids, South St. Paul, Inver Grove Heights
- **Hazards affected:** Lead
- **Scorecard measures:** Water systems hit in the July 2026 cyberattack; Large utilities that keep water loss under 10%; Separate public water systems
- **What drops through the seam:** Thirty-six Minnesota water systems were hit in the July 2026 cyberattack (with attackers reaching cellular-connected pump controls), and 4 in 10 large utilities miss the state's 10% water-loss goal while a third submit unusable leak reports—because small city staffs handle water, streets, and parks at once.
- **Concrete Minnesota lever:** Fund shared regional circuit-rider engineering, OT cybersecurity hardening (air-gapping/zero-trust SCADA), and standardized AWWA water-loss audits through MDH/DNR/PFA technical-assistance set-asides rather than leaving 729 municipalities to defend SCADA networks alone.
- **Global benchmark contrast:** Israel consolidated municipal systems into 56 regulated water corporations (targeting 30) with national cyber and leak oversight; Singapore runs one national cyber-hardened SCADA network under PUB.
- [source](https://www.mprnews.org/story/2026/07/28/30-minnesota-municipal-water-systems-targeted-cyberattack)

## Notes and sources

**Minnesota Department of Health (MDH)** (`mdh`) — Minnesota
  - Owns: Enforces federal Safe Drinking Water Act rules for 6,582 public water systems, ranks drinking-water projects on the Project Priority List (PPL), licenses well drillers, and sets non-binding Health-Based Values (HBVs) for contaminants like manganese and PFAS.
  - Limit: Cannot enforce its own stricter health guidance (such as 100 ppb manganese or 0.24 ppt PFOA) without federal or statutory MCLs, cannot force private well owners to re-test after drilling, and does not build or finance treatment plants. [source](https://www2cdn.web.health.state.mn.us/communities/environment/water/docs/report2025.pdf)

**Minnesota Pollution Control Agency (MPCA)** (`mpca`) — Minnesota
  - Owns: Monitors surface and groundwater quality, compiles the Impaired Waters List (3,998 impaired waters in 2026), permits wastewater and stormwater discharges, ranks Clean Water PPL projects, and co-manages the 3M PFAS settlement with DNR.
  - Limit: Does not regulate public drinking water taps or farm fertilizer practices directly, and lacks direct authority over municipal road-salt application rates or home water softeners. [source](https://www.pca.state.mn.us/air-water-land-climate/minnesotas-impaired-waters-list)

**Minnesota Department of Natural Resources (DNR)** (`dnr`) — Minnesota
  - Owns: Issues groundwater and surface-water appropriation permits (over 10,000 gal/day or 1M gal/yr), tracks municipal water loss and conservation plans, manages lake/stream levels, and co-manages the 3M PFAS settlement.
  - Limit: Does not enforce drinking-water quality standards or finance municipal water plants; about a third of large utilities still report questionable water-loss figures. [source](https://files.dnr.state.mn.us/waters/watermgmt_section/water_conservation/statewide-report.pdf)

**Minnesota Department of Agriculture (MDA)** (`mda`) — Minnesota
  - Owns: Regulates agricultural fertilizers and pesticides, implements the Groundwater Protection Rule for nitrogen fertilizer, and runs voluntary private-well nitrate testing in agricultural townships.
  - Limit: Does not treat drinking water or regulate municipal utilities; nitrate reductions from farm practices can take years to decades to reach deep wells. [source](https://bwsr.state.mn.us/state-agencies)

**Board of Water and Soil Resources (BWSR)** (`bwsr`) — Minnesota
  - Owns: Administers the largest share of Legacy Clean Water Fund watershed grants ($139.3M in FY2026–27) through 88 soil and water conservation districts and watershed districts for nonpoint runoff, buffers, and soil health.
  - Limit: Does not regulate public utilities, enforce Safe Drinking Water Act rules, or fund municipal drinking-water treatment plants or lead pipe replacement. [source](https://bwsr.state.mn.us/state-agencies)

**Environmental Quality Board (EQB)** (`eqb`) — Minnesota
  - Owns: Publishes the five-year State Water Plan and coordinates policy across the water agencies.
  - Limit: Has no regulatory enforcement power, no utility operations, and no capital funding authority to make agencies or cities execute the plan. [source](https://www.eqb.state.mn.us/sites/eqb/files/appendix_a_0.pdf)

**Metropolitan Council (Environmental Services)** (`met_council`) — Minnesota
  - Owns: Operates regional wastewater interceptors and treatment plants for the seven-county Twin Cities metro and conducts regional water-supply planning.
  - Limit: Does not own, operate, or wholesale drinking-water treatment plants or pipes—each metro suburb still builds and finances its own drinking-water system independently. [source](https://bwsr.state.mn.us/state-agencies)

**Minnesota Public Facilities Authority (PFA)** (`mpfa`) — Minnesota
  - Owns: Manages $2.5B in revolving fund assets (DWSRF, CWSRF), issues AAA revenue bonds, and awards state WIF, PSIG, LSLR, and Emerging Contaminants grants on a board of six agency commissioners (DEED, MPCA, MDH, MDA, MnDOT, MMB).
  - Limit: Cannot initiate projects, mandate regional sharing, or fund projects that have not first cleared MDH or MPCA priority lists and municipal credit reviews; sustainable SRF lending ($248M/yr) is far below $2.04B in 2026 IUP requests. [source](https://mn.gov/deed/assets/pfa-annual-report_tcm1045-290187.pdf)

**Minnesota Local Public Water Systems (965 community systems)** (`local_utilities`) — Minnesota
  - Owns: 729 cities/towns plus 236 other community systems drill wells, run treatment plants, maintain distribution pipes, set local water rates, and carry municipal debt for capital projects.
  - Limit: Small and mid-size utilities lack economies of scale ($1,747–$4,840/person for new plants vs. $556/person in St. Paul), cannot control upstream farm/road-salt pollution, and struggle with dedicated cybersecurity and engineering staff. [source](https://www2cdn.web.health.state.mn.us/communities/environment/water/docs/report2025.pdf)

**Private Well Owners (~1.2 million Minnesotans)** (`private_well_owners`) — Minnesota
  - Owns: Each homeowner owns, tests, maintains, and pays to treat their own well (about 21% of the state population).
  - Limit: Not covered by the Safe Drinking Water Act or municipal capital grants; after initial well construction, no agency requires ongoing testing for nitrate, arsenic, manganese, or PFAS. [source](https://www.health.mn.gov/communities/environment/water/cwf/wells.html)

**Israel Water Authority** (`israel_water_authority`) — Israel
  - Owns: Single national statutory authority (since 2007) controlling water allocation, national master planning, quality/leak regulation, and uniform national water tariffs that recover full infrastructure cost across 56 municipal water corporations.
  - Limit: Still faces local municipal distribution-loss variation and relies on coastal Mediterranean desalination access that landlocked Minnesota does not have. [source](https://documents1.worldbank.org/curated/en/657531504204943236/pdf/Water-management-in-Israel-key-innovations-and-lessons-learned-for-water-scarce-countries.pdf)

**Mekorot (Israel National Water Company)** (`israel_mekorot`) — Israel
  - Owns: National bulk water operator running the National Water Carrier, major treatment plants, and regional transmission pipes supplying local corporations.
  - Limit: Operates bulk supply rather than local household service lines, though its unified grid prevents small towns from each building isolated treatment plants. [source](https://library.mevaker.gov.il/sites/DigitalLibrary/Documents/2024/2024.01-74A/EN/2024-74A-305-Water-Taagid-Taktzir-EN.pdf)

**PUB, Singapore's National Water Agency** (`singapore_pub`) — Singapore
  - Owns: Single national statutory board (since 2001) running the entire water loop—catchments, drinking-water treatment, 100% piped distribution, used-water collection, NEWater reuse, desalination, drainage, and unified tariffs.
  - Limit: Operates in a dense island city-state with sea outfall for brine and no agricultural watershed politics, so its reuse/desalination mix does not copy straight onto Minnesota. [source](https://www.pub.gov.sg/-/media/PUB/Publications/Report/PDF/PUBASR-202526-PDFA.pdf)

**10 Dutch Public Regional Drinking Water Companies (Vewin)** (`nl_drinking_water_companies`) — Netherlands
  - Owns: Ten publicly owned regional monopolies (consolidated from >200 utilities since 1950) supplying 18.05 million residents through 121,565 km of chlorine-free pipes, funding €899M/yr in capital investment from full-cost water tariffs (~€2.17/m³).
  - Limit: Do not directly regulate upstream farm fertilizer, pesticide, or industrial PFAS discharges—so Dutch utilities still depend on national and EU source-protection enforcement to avoid escalating treatment costs. [source](https://www.vewin.nl/app/uploads/2025/09/25274-VEW-Kerngegevens-drinkwater-2025-A6-NL-web.pdf)

**Human Environment and Transport Inspectorate (ILT, Netherlands)** (`nl_ilt`) — Netherlands
  - Owns: National statutory drinking-water inspectorate auditing compliance with the Dutch Drinking Water Decree (99.83% of statutory measurements met in 2025), supply security, and asset resilience across all 10 regional utilities.
  - Limit: Cannot directly remediate private indoor lead plumbing inside older buildings or unilaterally restrict upstream transboundary river pollution entering from outside the Netherlands. [source](https://www.ilent.nl/documenten/drinkwater/drinkwater/rapporten/drinkwaterkwaliteit-2025)

**Danish Waterworks & National Groundwater Framework (DANVA / GEUS)** (`dk_waterworks_framework`) — Denmark
  - Owns: Decentralized municipal and cooperative waterworks supplying ~99% minimally treated groundwater, paired with national GEUS aquifer mapping, universal volumetric pricing (97 L/person/day), and a >10% water-loss penalty tax (6.85% average loss).
  - Limit: Heavy reliance on untreated groundwater makes Danish utilities acutely vulnerable to legacy agricultural pesticides and nitrate, forcing stricter land-use protection zones around wellfields. [source](https://www.danva.dk/vandital)

**Drinking Water State Revolving Fund (DWSRF)** (`dwsrf_loans`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $64M/yr
  - FY2025 PFA Annual Report (p. 7–8) reports $64M/yr sustainable perpetual lending capacity, $923M in 2026 regular IUP requests (227 projects), and $3.0B across 879 PPL projects.
  - Bottleneck: Sustainable lending capacity is $64M/yr against $923M in 2026 regular IUP requests ($3.0B on the 5-year PPL). Loans save interest (e.g., South St. Paul's 2.3% rate) but ratepayers still repay 100% of principal. [source](https://mn.gov/deed/assets/pfa-annual-report_tcm1045-290187.pdf)

**Clean Water State Revolving Fund (CWSRF)** (`cwsrf_loans`)
  - pipes & plants · revolving loan (repaid) · recurring / yr · $184M/yr
  - FY2025 PFA Annual Report (p. 7–8) reports $184M/yr sustainable capacity; also allocates $96M cumulative to nonpoint source revolving loans.
  - Bottleneck: Sustainable lending capacity is $184M/yr against $888M in 2026 IUP requests ($4.3B on the 5-year PPL). Primarily finances municipal wastewater and stormwater systems via loans repaid on sewer bills. [source](https://mn.gov/deed/assets/pfa-annual-report_tcm1045-290187.pdf)

**State WIF & PSIG Infrastructure Grants** (`wif_psig_grants`)
  - pipes & plants · grant / settlement · recurring / yr · $50M–$100M/yr
  - Range reflects FY2017–2023 historical PFA annual grant levels (~$47M–$115M/yr) and FY2025 WIF ($42.5M) + PSIG ($47.7M) = $90.2M combined (excluding temporary federal IIJA LSLR and one-off legislative SPAP earmarks).
  - Bottleneck: Depends on biennial legislative bonding; WIF only triggers when household water bills exceed 1.2% of median household income (1.4% wastewater) and caps grants at $10M ($12M for PSIG). PFA reported $103M in unfunded WIF backlog in Feb 2025. [source](https://mn.gov/deed/assets/pfa-annual-report_tcm1045-290187.pdf)

**Lead Service Line Replacement Program (State + IIJA)** (`lslr_program`)
  - pipes & plants · grant / settlement · one-time / finite pot · $527M total (FY2023–2026 committed ($243M state GF, $15M bonds, $269M IIJA) vs. $1.5B need)
  - Combines federal IIJA principal forgiveness and 0% loans paid off by state grants so both public and private lead line portions are replaced at no direct cost to owners.
  - Bottleneck: Covers only about one-third of Minnesota's $1.5B estimated cost (~100,000 lines). In 2026 cities requested $376M and PFA had to cap the fundable IUP at $229M—leaving cities like Coon Rapids ($650k cap of $1.6M) and St. Paul ($250M short) waiting for more appropriations. [source](https://mn.gov/deed/assets/mpfa-2026-lead-service-line-replacement-report_tcm1045-768161.pdf)

**Emerging Contaminants Grants (IIJA + 2025 State Statute)** (`emerging_contaminants_grants`)
  - pipes & plants · grant / settlement · one-time / finite pot · $40.4M–$65M total (IIJA FY2022–2026 federal EC grants ($40.4M in first 3 yrs) plus 2025 state cap ($5M/project))
  - Low end sums exact IIJA Years 1–3 EC awards ($13.25M + $15.54M + $11.56M = $40.35M in PFA 2024 DWSRF Report p. 5); high end reflects full 5-year IIJA run rate plus initial state EC appropriations.
  - Bottleneck: Tiny next to multi-well PFAS costs: Minnesota's 2025 Emerging Contaminants grant (MS 446A.082) caps state aid at 50% up to $5M minus federal EC funds, while single-city PFAS plants cost $69M (Hastings) to $300M–$400M (Woodbury). [source](https://mn.gov/deed/assets/2024-drinking-water-annual-report_tcm1045-678041.pdf)

**3M East Metro PFAS Settlement** (`three_m_pfas_settlement`)
  - pipes & plants · grant / settlement · one-time / finite pot · $720M–$820M total (2018 $850M settlement (~$720M net, >$820M with interest), East Metro only)
  - Co-managed by MPCA and DNR under the Water Quality and Sustainability Account. Priority 1 is safe drinking water in East Metro communities.
  - Bottleneck: Legally restricted to the East Metro 3M contamination area (e.g., Woodbury and Hastings). Communities elsewhere in Minnesota—and even nearby systems outside settlement priority—cannot use it for PFAS plants. [source](https://3msettlement.state.mn.us/)

**Clean Water Fund (Legacy Amendment)** (`clean_water_fund`)
  - watershed & source · grant / settlement · recurring / yr · $152M/yr
  - FY2026–27 biennial appropriation ($303.93M = ~$152M/yr): BWSR $139.3M, MPCA $49.2M, MDA $33.6M, MDH $30.1M, DNR $28.8M, plus Met Council and PFA (PSIG/SCWW). Kept strictly separate from municipal pipe-and-plant capital totals.
  - Bottleneck: Dedicated constitutional sales-tax revenue (~$303.9M in FY2026–27) split across seven agencies primarily for farm conservation, buffers, lakes, rivers, and monitoring—not municipal drinking-water treatment plants or distribution pipes. [source](https://www.pca.state.mn.us/about-mpca/clean-water-fund)

**Local Utility Water & Sewer Rates and Municipal Bonds** (`local_water_rates`)
  - pipes & plants · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - No single statewide annual capital-spending total is published across Minnesota's 965 community systems, so no guessed dollar figure is entered here.
  - Bottleneck: Carries the overwhelming share of Minnesota's $845M/yr capital need plus all ongoing operations—and hits small cities hardest because costs split across far fewer ratepayers. [source](https://mn.gov/deed/assets/pfa-annual-report_tcm1045-290187.pdf)

**Resident Out-of-Pocket Filters & Private Well Upkeep** (`home_out_of_pocket`)
  - home / private well · local rates / out-of-pocket · recurring / yr · residual (no statewide total)
  - No statewide household spending total exists; left blank rather than guessed.
  - Bottleneck: Cheapest immediate protection ($50–$800 upfront) for drinking/cooking water, but leaves renters and low-income households behind and fails when cartridges are not maintained. [source](https://www.health.state.mn.us/communities/environment/hazardous/topics/pfashometreat.html)
