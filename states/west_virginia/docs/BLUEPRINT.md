# West Virginia Regional Water Blueprint (2026–2036)

Written by `cargo run -- report` from `data/blueprint.toml` and 2 verified CortenForge model snapshot(s). Do not edit by hand.

Priority #1 national triage action plan: ending single-intake Kanawha Valley spill risk, 40%+ mountain PSD leakage, 101 ppb TTHM spikes, and 46.5 ppt Ohio River C8/PFOA plumes through Goodhart-gated regional consolidation.

> **Honest scope note:** Every hydraulic, water-quality, and lifecycle cost figure below is anchored to our two verified CortenForge models (19/19 Goodhart Gate checks passing) and 2025/2026 EPA/WVAWC/PUB disclosures. West Virginia's $15.7B 20-year EPA backlog ($785M/yr, $8,889/resident) far exceeds recurring state IJDC and federal SRF base grants; executing Pillars 1–5 requires pairing WVPSC single-tariff consolidation with sustained federal/state principal forgiveness so rural coalfield bills stay affordable.

## Coupled West Virginia CortenForge L4 Model Summary

Across **2 verified Goodhart-gated CortenForge model(s)** (**19/19 checks passing**, covering **277,534 residents**): certified regionalized designs total **$228.5M** capex vs. **$260.8M** standalone/patchwork baseline.

| Model | Residents | Baseline Capex | Certified Capex | Certified 20-yr NPV | Goodhart Gate | Key Outcome |
|---|---:|---:|---:|---:|---|---|
| Kanawha Valley Secondary Intake & Steep-Terrain Mountain PSD Consolidation | 228,483 | $221.0M | **$196.8M** | $239.4M | **PASS (10/10)** | Saves $24.2M capex vs. $221M patchwork while passing 10/10 spill & freeze checks |
| Mid-Ohio Valley C8/PFOA Corridor: Pooled Parkersburg GAC Hub vs. 5 Standalone Plants | 49,051 | $39.8M | **$31.8M** | $45.2M | **PASS (9/9)** | Saves $8.0M capex & $33.3M 20-yr NPV vs. 5 standalone GAC plants |

## Sequenced 10-Year Action Plan

### 01. Pair WVPSC Senate Bill 739 Distressed PSD Consolidation with Single-Tariff District Pricing (Years 1–2 · Immediate Governance Unlock)

*Eliminate the $36+/mo solo rural PSD rate cliff before pouring concrete*

- **Capital:** $0 capex (WVPSC & IJDC policy unlock) · **Savings / Impact:** Drops rural consolidation bill shock from $36+/mo solo down to $9.65/mo district-wide
- **What the Goodhart-gated model proves:** CortenForge (models/wv_kanawha) proves that even with a 45% IJDC/DWSRF grant, forcing 8,000 rural mountain PSD households to amortize an 18.5-mile rocky consolidation trunk and DMA leak rebuild alone triggers a $36+/month bill cliff. Spreading net consolidation capital across WVPSC's 92,000-household Kanawha district single-tariff rate base holds household impact to $9.65/month while permanently ending chronic PSD insolvency.
- **Concrete next action:** WVPSC issues a standardized Senate Bill 739 regional consolidation template tying automatic IJDC 45%–75% principal-forgiveness priority points to repeat EPA Serious Violator PSDs (152 statewide) that merge into capable regional hubs under single-tariff rate spreading.
- **West Virginia statutory / board lever:** WVPSC Senate Bill 739 distressed-utility order authority + IJDC/WDA grant-ranking criteria (no new federal statute required).
- **Cities anchored:** Charleston (Kanawha Valley), Huntington
- **Structural seams closed:** 103 failing utilities and 152 EPA Serious Violators across shrinking rural PSDs; High surface-water disinfection byproduct peaks and mountain distribution water loss
- **CortenForge model:** `wv_kanawha` · [primary source](https://www.psc.state.wv.us/)

### 02. Build Secondary Kanawha River Backup Intake, 30-in Mountain Trunk & Steep-Terrain DMA Leak Control (Years 1–5 · Kanawha Valley Backbone)

*End 2014-style Elk River single-intake collapse, 42% PSD leaks & 101 ppb outer TTHM spikes*

- **Capital:** $196.8M certified regional backbone ($861/person) · **Savings / Impact:** Saves $24.2M capex vs. $221M single-intake patchwork; passes 10/10 spill, freeze & TOC holdouts
- **What the Goodhart-gated model proves:** A naive proxy optimizer skips the Kanawha backup intake and DMA leak repair (failing the 2014-style Elk River spill outage, winter ridge pressure, and +25% TOC TTHM holdouts). CortenForge's Goodhart-gated 30-in AWWA C151 design pairs a 31.2 MGD Kanawha backup intake (35.2 MGD spill autonomy), 89% steep-terrain DMA/PRV coverage (cutting PSD loss from 42% to 14.4%, meeting WVPSC 150CSR7), and 77% tank-mixing/TOC control (cutting outer TTHM from 101.2 to 54.0 ppb nominal / 67.5 ppb under +25% summer TOC).
- **Concrete next action:** Execute dual-stage booster and 31.2 MGD Kanawha River backup intake design at WVAWC Kanawha Valley, pair 18.5 miles of Class 350 mountain consolidation trunk for adjacent distressed PSDs, and install DMA pressure-reducing valves and outer-zone tank mixers at Sissonville and Pocatalico.
- **West Virginia statutory / board lever:** WVAWC capital plan + WVPSC Certificate of Convenience & Necessity + IJDC/DWTRF disadvantaged-community grant match.
- **Cities anchored:** Charleston (Kanawha Valley)
- **Structural seams closed:** 103 failing utilities and 152 EPA Serious Violators across shrinking rural PSDs; High surface-water disinfection byproduct peaks and mountain distribution water loss
- **CortenForge model:** `wv_kanawha` · [primary source](https://www.amwater.com/wvaw/)

### 03. Scale Parkersburg's GAC Plant into a Regional Wood County PFAS Hub with Pooled Carbon Reactivation (Years 1–4 · Mid-Ohio C8/PFOA Deadline (Before 2029))

*Cut 46.5 ppt peak C8/PFOA to 1.05 ppt while rescuing 4 small rural PSDs from unaffordable solo plants*

- **Capital:** $31.8M regional GAC hub + 18-in export ($648/person) · **Savings / Impact:** Saves $8.0M capex & $33.3M 20-yr NPV vs. 5 standalone GAC plants ($4.04/mo O&M vs. $11.65/mo)
- **What the Goodhart-gated model proves:** CortenForge (models/wv_ohio_pfas, 9/9 checks) shows a naive thin-bed GAC optimizer (12.2-min EBCT, 13.2-mo changeouts) breaks EPA's 4.0 ppt limit during unseen 60.5 ppt alluvial scour spikes and 60-day carbon delivery delays. Upsizing Parkersburg's $16.8M–$21.0M GAC plant to a 13.4-min EBCT lead-lag hub with an 18-in AWWA bulk export trunk and 7.9-mo pooled reactivation holds finished PFOA to 1.05 ppt nominal (2.18 ppt under unseen 60.5 ppt scour) and cuts rural O&M to $4.04/household/month.
- **Concrete next action:** Expand Parkersburg Utility Board's active WVDEP DWSRF GAC design to serve 4 neighboring Wood County alluvial PSDs via an 18-in bulk export main and joint bituminous-GAC reactivation contract, backed by IIJA Emerging Contaminants grants and PFAS chemical-maker settlement recoveries.
- **West Virginia statutory / board lever:** Parkersburg Utility Board + Wood County PSD wholesale agreements + WVDEP DWTRF Emerging Contaminants 100% principal forgiveness.
- **Cities anchored:** Parkersburg, Wheeling
- **Structural seams closed:** Legacy Ohio River industrial PFOA (C8) & PFAS exceed federal limits with no state MCL
- **CortenForge model:** `wv_ohio_pfas` · [primary source](https://dep.wv.gov/WWE/Programs/SRF/Pages/default.aspx)

### 04. Enforce WVDEP Industrial PFAS Pretreatment & Replicate GAC Precursor Polishing at Huntington & Wheeling (Years 2–6 · River Corridor Enforcement & TTHM Compliance)

*Stop shifting upstream chemical and organic loads onto downstream municipal water bills*

- **Capital:** Targeted GAC/TOC retrofits + NPDES pretreatment · **Savings / Impact:** Cuts Huntington's 73.0 ppb LRAA / 103.1 ppb TTHM peak & 4.3 ppt PFOA peak before 2029 MCL
- **What the Goodhart-gated model proves:** Our Parkersburg carbon-kinetics model shows that every +30% spike in upstream Ohio River fluorochemical or organic-carbon loading shortens GAC bed life and raises household O&M across every downstream city. Controlling industrial PFAS discharges at NPDES outfalls and pooling carbon reactivation across Parkersburg, Huntington, and Wheeling lowers lifelong treatment cost.
- **Concrete next action:** WVDEP incorporates binding industrial PFAS monitoring and pretreatment limits into Ohio and Kanawha River NPDES renewals while BPH/OEHS prioritizes GAC precursor/PFAS upgrades for Huntington (103.1 ppb TTHM peak, 4.3 ppt PFOA peak) and Wheeling ahead of April 2029.
- **West Virginia statutory / board lever:** WVDEP Clean Water Act NPDES permitting authority + West Virginia PFAS Action Plan statutory update.
- **Cities anchored:** Huntington, Wheeling, Morgantown
- **Structural seams closed:** Legacy Ohio River industrial PFOA (C8) & PFAS exceed federal limits with no state MCL; High surface-water disinfection byproduct peaks and mountain distribution water loss
- **CortenForge model:** `wv_ohio_pfas` · [primary source](https://dep.wv.gov/WWE/Pages/default.aspx)

### 05. Launch Free Coalfield Private-Well Testing, Certified POU Filter Vouchers & Permanent IJDC Capital Fund (Years 5–10 · Closing the 391,591 Private-Well Blind Spot)

*Protect the 22.2% of West Virginians outside the Safe Drinking Water Act*

- **Capital:** $15M–$25M/yr testing, POU vouchers & match reserve · **Savings / Impact:** Extends immediate health-bar protection to 391,591 rural well residents where mountain pipes cannot reach
- **What the Goodhart-gated model proves:** Our Kanawha mountain-trunk hydraulics prove that beyond ~18–20 miles of rocky ridge trenching, piping ultra-dispersed hollows becomes prohibitively expensive per household. For the 391,591 West Virginians on private domestic wells exposed to coal-mine drainage, brine, arsenic, and bacteria, free county testing clinics paired with low-income NSF-58 RO / NSF-53 carbon filter vouchers deliver immediate, verifiable tap safety.
- **Concrete next action:** WV Legislature dedicates a recurring slice of severance-tax / IJDC funds to (1) free annual BPH/OEHS private-well water quality testing in rural counties, (2) income-qualified NSF-58/53 point-of-use filter vouchers, and (3) permanent 20% state SRF match so West Virginia never forfeits federal drinking-water allotments.
- **West Virginia statutory / board lever:** West Virginia Legislature recurring IJDC / Public Health appropriation + point-of-sale private-well testing disclosure.
- **Cities anchored:** Morgantown, Charleston (Kanawha Valley), Parkersburg
- **Structural seams closed:** 391,591 West Virginians (22.2%) drink from unregulated private domestic wells; 103 failing utilities and 152 EPA Serious Violators across shrinking rural PSDs
- **CortenForge model:** `regional` · [primary source](https://www.wvinfrastructure.com/)
