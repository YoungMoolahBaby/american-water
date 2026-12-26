# Delaware Regional Water Blueprint (2026–2036)

Written by `cargo run -- report` from `data/blueprint.toml` and 2 verified CortenForge model snapshot(s). Do not edit by hand.

Priority #23 national triage action plan: eliminating America's #2 worst PFAS exposure (77.1% of tested Delawareans — 724,041 residents across 14 of 36 systems), pooling New Castle County creek/wellfield GAC+IX so PSC investor-owned ratepayers aren't crushed, consolidating Kent/Sussex shallow nitrate & Dover 100 ppb manganese systems, and retiring 9,431 lead/GRR lines.

> **Honest scope note:** Every hydraulic, water-quality, and lifecycle cost figure below is anchored to our two verified CortenForge models (18/18 Goodhart Gate checks passing across 519,076 residents — 49% of Delaware) and 2025/2026 EPA UCMR 5 / SDWIS / DE DHSS disclosures. Because investor-owned utilities (Artesian, Veolia) serve over half of Delawareans, durable affordability requires enforcing polluter-pays/AFFF cost recovery alongside PSC rate-base guardrails and WIAC grants.

## Coupled Delaware CortenForge L4 Model Summary

Across **2 verified Goodhart-gated CortenForge model(s)** (**18/18 checks passing**, covering **519,076 residents**): certified regionalized designs total **$529.7M** capex vs. **$695.0M** standalone/patchwork baseline.

| Model | Residents | Baseline Capex | Certified Capex | Certified 20-yr NPV | Goodhart Gate | Key Outcome |
|---|---:|---:|---:|---:|---|---|
| Central & Southern Delaware Hubs (Dover & Coastal Plain): Nitrate, Mn & Rural Consolidation | 39,491 | $185.0M | **$140.3M** | $302.7M | **PASS (9/9)** | Saves $44.7M capex & $93.0M 20-yr NPV vs. standalone plants while cutting Dover/Coastal Mn & Nitrate 100.0 -> 15.28 ppb & holding 55-hr backup ($11.02/mo) |
| Northern New Castle County Grid (Artesian, Wilmington, Veolia & Newark): 77% PFAS & Mn | 479,585 | $510.0M | **$389.4M** | $671.6M | **PASS (9/9)** | Saves $120.6M capex & $185.0M 20-yr NPV vs. siloed micro-districts while cutting PFOA/PFNA 25.3 -> 1.15 ppt & Artesian Manganese 78.0 -> 23.79 ppb ($9.80/mo) |

## Sequenced 10-Year Action Plan

### 01. Deploy 18.7-Min Pooled New Castle GAC+IX, Mn Biofiltration & 48-In Drought Loops (Years 1–5 · Newark 25.3 ppt, Veolia 24.4 ppt, Artesian 23.1 ppt PFOA & 78 ppb Mn)

*Save $120.6M capex & $185.0M NPV while cutting PFOA 25.3 -> 1.15 ppt & Mn 78 -> 23.8 ppb ($9.80/mo)*

- **Capital:** $389.4M certified New Castle County interconnect grid ($812/person) · **Savings / Impact:** Saves $120.6M capex & $185.0M 20-yr NPV vs. solo creek/AFFF plants; cures Artesian vio ($9.80/mo)
- **What the Goodhart-gated model proves:** CortenForge (models/corridor_engine/de_new_castle_pfas_grid, 9/9 checks) proves letting Artesian, Veolia, Wilmington, and Newark treat separate creek intakes and New Castle Airport AFFF wellfields alone locks in $510.0M capex ($857M NPV) — while thin-bed proxies spike to 5.5 ppt PFOA and 73.8 ppb manganese under surge. Certifying 18.7-min pooled GAC+IX (25.3 -> 1.15 ppt PFOA/PFNA), 8.5-min greensand/oxidation biofiltration (78.0 -> 23.8 ppb Mn), a 48-in AWWA blending loop, and 94% Artesian/drought readiness passes 9/9 checks at $9.80/mo.
- **Concrete next action:** Artesian, Veolia Delaware, Wilmington, Newark, DNREC, and WIAC pool GAC reactivation contracts, BIL Emerging Contaminants awards, and 3M/DuPont/AFFF settlement recoveries under DE PSC ratepayer-credit orders.
- **Delaware statutory / board lever:** DE WIAC BIL Emerging Contaminants Grants + DE PSC Settlement-Credit Guardrails + DNREC AFFF/Superfund Recovery.
- **Cities anchored:** Artesian Water (New Castle County), Wilmington, Veolia Water Delaware (New Castle County), Newark, DE
- **Structural seams closed:** 77.1% of tested Delawareans (724k across 14 of 36 systems) exceed EPA's 4 ppt PFAS MCLs; Investor-owned utilities serve over half of Delawareans, shifting PFAS capital bills onto PSC water rates
- **CortenForge model:** `de_new_castle_pfas_grid` · [primary source](https://dnrec.delaware.gov/water/)

### 02. Build Centralized Kent/Sussex Nitrate & Mn Hubs, 55-Hr Storm Storage & Park Tie-Ins (Years 1–6 · Dover 100 ppb Mn + SDWIS Vio, Dover AFB AFFF & Rural Delmarva Wells)

*Save $44.7M capex & $93.0M NPV while cutting Dover Mn 100 -> 15.3 ppb & linking mobile-home parks ($11.02/mo)*

- **Capital:** $140.3M certified Kent & Sussex regional consolidation hub ($3,552/anchor person) · **Savings / Impact:** Saves $44.7M capex & $93.0M 20-yr NPV vs. solo rural wells; holds 55-hr nor'easter autonomy ($11.02/mo)
- **What the Goodhart-gated model proves:** CortenForge (models/corridor_engine/de_kent_sussex_nitrate_pfas, 9/9 checks) proves leaving Delmarva towns and mobile-home communities on shallow Columbia Aquifer wells locks in $185.0M capex ($396M NPV) — while low-storage proxies spike to 56.7 ppb manganese/nitrate and leave only 6 hrs outage storage. Certifying 13.0-min centralized biofiltration/IX (100 -> 15.3 ppb), 55-hr coastal storm storage, a 24-in AWWA trunk, and 95% Dover/rural compliance cure passes 9/9 checks at $11.02/mo.
- **Concrete next action:** Dover, DE DHSS, WIAC, and DOD align 62% disadvantaged SRF forgiveness and Dover AFB AFFF funds to cure Dover's manganese/SDWIS citations and hook up adjacent rural Kent/Sussex mobile-home parks.
- **Delaware statutory / board lever:** DE WIAC Disadvantaged Community Grants + DOD Dover AFB AFFF CERCLA Funding + Sussex/Kent Tie-In Bonuses.
- **Cities anchored:** Dover
- **Structural seams closed:** 77.1% of tested Delawareans (724k across 14 of 36 systems) exceed EPA's 4 ppt PFAS MCLs; 181,640 Delawareans (17.1%) rely on unregulated private wells alongside 303 L/day home water use
- **CortenForge model:** `de_kent_sussex_nitrate_pfas` · [primary source](https://www.dhss.delaware.gov/dph/hsp/odw.html)

### 03. Mandate 100% PFAS Settlement Ratepayer Crediting at DE PSC & Treat All 14 Utilities (Years 2–5 · Protect 724,041 PFAS-Exposed Delawareans (77.1% Tested — #2 Worst in U.S.))

*Keep investor-owned PFAS upgrades affordable while hitting EPA's 4 ppt MCLs by April 2029*

- **Capital:** 10 remaining UCMR 5 PFAS utilities + DNREC manufacturer & DOD AFFF cost recovery · **Savings / Impact:** Offsets IOU rate-base markups with polluter settlements across 77.1% of tested Delaware
- **What the Goodhart-gated model proves:** Delaware has the #2 worst PFAS exposure rate in the U.S. (77.1% tested across 14 of 36 systems), and because investor-owned utilities serve over half the state, uncredited PFAS capex translates directly into permanent PSC rate hikes.
- **Concrete next action:** DE PSC mandates 100% pass-through crediting of PFAS litigation/settlement and BIL grant proceeds against utility rate base while DHSS/WIAC complete GAC/IX across all 14 UCMR 5 systems by 2029.
- **Delaware statutory / board lever:** DE PSC PFAS Settlement Rate-Base Offset Orders + DE Attorney General / DNREC Cost Recovery + WIAC BIL EC.
- **Cities anchored:** Artesian Water (New Castle County), Veolia Water Delaware (New Castle County), Newark, DE, Wilmington
- **Structural seams closed:** Investor-owned utilities serve over half of Delawareans, shifting PFAS capital bills onto PSC water rates; 77.1% of tested Delawareans (724k across 14 of 36 systems) exceed EPA's 4 ppt PFAS MCLs
- **CortenForge model:** `de_new_castle_pfas_grid` · [primary source](https://depsc.delaware.gov/)

### 04. Pair Delaware Clean Water Trust Grants with Mandatory Full Curb-to-Tap LSLR (Years 2–8 · Clear 9,431 Lead/GRR Lines (8.9/1k) & Sustain Clean Water Trust Post-FY26)

*Retire 9,431 buried lead/GRR lines by 2037 & restore 96.2% impaired Delaware waterways*

- **Capital:** Permanent DE Clean Water Trust appropriations + 9,431-line full LSLR across Wilmington/IOUs · **Savings / Impact:** Prevents post-FY26 cliff against $3.1B backlog & removes legacy lead despite 0 SDWIS violations
- **What the Goodhart-gated model proves:** Delaware's 0 SDWIS health violations mask 9,431 buried lead/GRR lines (8.9/1k), 96.2% impaired waters (EPA ATTAINS), and a $3.1B 20-year capital need.
- **Concrete next action:** Sustain annual Delaware Clean Water Trust appropriations beyond expiring FY26 IIJA funds and require full private-side replacement at utility/grant expense across Wilmington and PSC-regulated territories.
- **Delaware statutory / board lever:** Delaware Clean Water Trust Fund + EPA 2037 LCRI Full-Replacement Mandate + DE PSC LSLR Tariffs.
- **Cities anchored:** Wilmington, Dover, Newark, DE
- **Structural seams closed:** 9,431 projected lead/GRR service lines (8.9 per 1,000) and $3.1B backlog persist despite 0 SDWIS violations
- **CortenForge model:** `de_new_castle_pfas_grid` · [primary source](https://dnrec.delaware.gov/water/)

### 05. Mandate Home-Sale Private-Well Nitrate/PFAS Testing & Annual AWWA M36 Leak Audits (Years 5–10 · Shield 181,640 Private-Well Delawareans (17.1%) & Publish Leak Audits)

*Protect 1 in 6 Delawareans on shallow Delmarva wells & cut 303 L/day home use*

- **Capital:** Delmarva private-well transfer testing + Sussex/Kent RO vouchers + DRBC AWWA M36 audits · **Savings / Impact:** Closes the SDWA blind spot for 181,640 private-well residents & tracks leaks vs. Dutch 6.5% bar
- **What the Goodhart-gated model proves:** 181,640 Delawareans (17.1%) rely on shallow private wells over high-nitrate poultry/row-crop and AFFF plumes, while statewide domestic water use averages 303 L/day (3.1x Denmark).
- **Concrete next action:** Require certified nitrate, PFAS, and manganese testing at rural Delaware property transfers with DNREC/DHSS RO vouchers, and extend DRBC-style validated AWWA M36 water-loss reporting statewide.
- **Delaware statutory / board lever:** Delaware Private-Well Transfer Testing Act + DNREC Nitrate/PFAS RO Vouchers + Statewide AWWA M36 Audits.
- **Cities anchored:** Dover, Artesian Water (New Castle County)
- **Structural seams closed:** 181,640 Delawareans (17.1%) rely on unregulated private wells alongside 303 L/day home water use
- **CortenForge model:** `de_kent_sussex_nitrate_pfas` · [primary source](https://www.dhss.delaware.gov/dph/hsp/odw.html)
