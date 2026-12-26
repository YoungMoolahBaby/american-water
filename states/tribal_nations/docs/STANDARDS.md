# Tribal Nations (Indian Country) drinking water: legal bar vs. health bar

Written by `cargo run -- report` from `data/standards.toml` and `data/cities/*.toml`. Do not edit by hand.

Passing every federal drinking water test does not mean water meets health-based goals. Federal limits (MCLs and action levels) balance health against cost and lab detection limits; health goals (EPA MCLGs and U.S. EPA Regions 1–10, Navajo Nation EPA & Indian Health Service (IHS) guidance values) are based on health alone.

**12 hazards tracked: 1 has no legal limit at all, 6 have a legal limit looser than the health bar.**

## Legal bar vs. health bar

| Contaminant | Legal bar (TRB city must meet) | Health bar | Gap |
|---|---|---|---|
| Lead | 15 ppb (EPA Action Level, 90th pct) | 0 ppb (EPA health goal (MCLG)) | **legal allows 15 ppb**, health goal is 0 |
| Copper | 1,300 ppb (EPA Action Level, 90th pct) | 1,300 ppb (EPA health goal (MCLG)) | same bar |
| PFOA (PFAS) | 4 ppt (EPA MCL, effective 2029) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFOS (PFAS) | 4 ppt (EPA MCL, effective 2029) | 0 ppt (EPA health goal (MCLG)) | **legal allows 4 ppt**, health goal is 0 |
| PFHxS (PFAS) | 10 ppt (EPA MCL, effective 2029) | 10 ppt (EPA health goal (MCLG)) | same bar |
| Arsenic | 10 ppb (EPA MCL) | 0 ppb (EPA health goal (MCLG)) | **legal allows 10 ppb**, health goal is 0 |
| Nitrate (as N) | 10 ppm (EPA MCL) | 10 ppm (EPA health goal (MCLG)) | same bar |
| Manganese | none (unregulated) | 300 ppb (EPA lifetime health advisory) | **no legal limit** |
| Combined Radium (226 + 228) | 5 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 5 pCi/L**, health goal is 0 |
| Gross Alpha Particle Activity | 15 pCi/L (EPA MCL) | 0 pCi/L (EPA health goal (MCLG)) | **legal allows 15 pCi/L**, health goal is 0 |
| Total Trihalomethanes (TTHM) | 80 ppb (EPA MCL (LRAA)) | No single group MCLG; individual THM compounds carry EPA MCLGs down to 0 ppb. | group limit (individual goals down to 0) |
| Haloacetic Acids (HAA5) | 60 ppb (EPA MCL (LRAA)) | No single group MCLG; dichloroacetic acid carries an EPA MCLG of 0 ppb. | group limit (individual goals down to 0) |

## Navajo Nation, Hopi, Pala, Warm Springs, Standing Rock, Mashantucket & Wind River vs. global best-in-class

| Dimension | Navajo Nation (Window Rock) now | Metro worst | Global best-in-class | Why it matters |
|---|---|---|---|---|
| 16.4% of Tribal CWS (123/748) with 3-yr health violations & 86 Serious Violators — Hopi 60.8 ppb arsenic, Pala 12.5 ppm nitrate, Warm Springs 14 ppb lead | Navajo Window Rock (84.4 ppb TTHM MCL), Hopi Polacca (16 straight quarters >10 ppb arsenic, peaking 60.8 ppb; 22 vio), Pala North (12.5 ppm nitrate MCL), Warm Springs (14.0 ppb lead, 9 vio) & Standing Rock (6.27 ppb lead) | 123 of 748 active Tribal CWS (184,060 residents) with 3-year health violations & 86 EPA Serious Violators (11.5%) — plus $4.07B in separate EPA 7th DWINSA drinking-water needs and unpiped IHS home backlogs | **99.83% tap compliance, 5 ppb legal lead cap & 100% piped coverage** (Netherlands) | Decades of underfunded federal trust obligations, split EPA/IHS/BIA/USDA grants that fund capital without O&M, and natural Southwest arsenic/uranium leave Tribal systems far behind state peers. [source](https://echodata.epa.gov/echo/sdw_rest_services.get_systems?output=JSON&p_ico=Y&p_systyp=CWS&p_act=Y) |
| 51,854 Tribal residents (7.8% of tested) over 2024 EPA PFAS MCLs — Fort Washakie (9.3 ppt PFOA), Mashantucket (7.4 ppt) & Pala (6.1 ppt) | Mashantucket Pequot (22.2k): 7.4 ppt PFOA; Pala North (14.3k): 6.1 ppt PFOA; Fort Washakie / Wind River (2.6k): 9.3 ppt PFOA; Navajo Shiprock & Window Rock: ND regulated PFAS | 6 of 115 UCMR 5 tested Tribal systems (51,854 residents) exceed 2024 federal PFAS MCLs — including Rincon Northern, CA (8.9 ppt PFOS / 5.6 ppt PFOA) and Fort Washakie, WY (9.3 ppt PFOA) | **2 ppt sum-of-4-PFAS legal cap across public groundwater systems** (Denmark) | Small Tribal utilities facing EPA's 2029 PFAS limits often lack the local ratepayer base to finance GAC/ion-exchange plants and ongoing media replacement without permanent federal O&M support. [source](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip) |

## City comparison matrix

`FAILS LEGAL` = exceeds federal MCL (including pending 2029 PFAS limits). `fails health` = passes legal limit, fails health goal. `unreg > health` = no legal limit, above health guidance. `peak > health` = average passes, peak sample exceeds health guidance. `legal (group)` = meets group limit where some compounds have goal 0. `ok` = passes both. `—` = not detected/reported.

| Contaminant | Wind River Reservation — Fort Washakie (WY) | Hopi Tribe — Polacca (AZ) | Mashantucket Pequot Tribal Nation (CT) | Navajo Nation — Shiprock / Farmington Rural (NTUA) | Navajo Nation — Window Rock / Fort Defiance (NTUA) | Pala Band of Mission Indians — Pala North (CA) | Standing Rock Sioux Tribe — Standing Rock RWS (ND/SD) | Warm Springs Reservation — Warm Springs WTP (OR) |
|---|---|---|---|---|---|---|---|---|
| Lead | **fails health** | **fails health** | **fails health** | **fails health** | **fails health** | **fails health** | **fails health** | **fails health** |
| Copper | — | — | — | — | — | — | — | — |
| PFOA (PFAS) | **FAILS LEGAL** | — | **FAILS LEGAL** | — | — | **FAILS LEGAL** | — | — |
| PFOS (PFAS) | — | — | — | — | — | — | — | — |
| PFHxS (PFAS) | — | — | — | — | — | — | — | — |
| Arsenic | — | **FAILS LEGAL** | — | — | — | — | — | — |
| Nitrate (as N) | — | — | — | — | — | **FAILS LEGAL** | — | — |
| Manganese | — | — | — | — | — | — | — | — |
| Combined Radium (226 + 228) | — | — | — | — | — | — | — | — |
| Gross Alpha Particle Activity | — | — | — | — | — | — | — | — |
| Total Trihalomethanes (TTHM) | — | — | — | — | **FAILS LEGAL** | — | — | — |
| Haloacetic Acids (HAA5) | — | — | — | — | — | — | — | — |

## Wind River Reservation — Fort Washakie (WY) (Eastern Shoshone & Northern Arapaho — Fort Washakie Water System, 2025)

PWSID `085690003` · ~2,620 people · Surface water (South Fork Little Wind River, EPA Region 8 direct SDWA primacy). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Serves 2,620 residents on the Wind River Reservation in Wyoming. EPA SDWIS records 0 health violations since 2020 and 4.0 ppb 90th-percentile tap lead (2025, rising from 2.0 ppb in 2022), while EPA UCMR 5 through Dec 2024 hit 9.3 ppt PFOA (2.3x EPA's 4 ppt MCL — the highest PFOA peak among all UCMR 5 tested Tribal systems nationwide).

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 4 ppb (range 2–4), 90th percentile (EPA SDWIS LCR, period ending 2025-12-31; low = 2022) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 9.3 ppt, EPA UCMR 5 peak entry-point sample (through Dec 2024) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.004 mg/L (4.0 ppb) 90th-percentile tap lead in EPA SDWIS (rising from 2.0 ppb in 2019 and 2022); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap, though above EPA's 0 ppb health goal.
- **PFOA (PFAS)**: 9.3 ppt PFOA peak in EPA UCMR 5 — 2.3x EPA's 4 ppt MCL (effective 2029) and 4.7x Denmark's 2 ppt cap.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Dec 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through Dec 2024.

## Hopi Tribe — Polacca (AZ) (Hopi Utilities Corporation — Polacca Water System, 2026)

PWSID `090400106` · ~3,890 people · Purchased groundwater (N-Aquifer wells, EPA Region 9 direct SDWA primacy). [Water quality report](https://data.epa.gov/efservice/VIOLATION/PWSID/090400106/IS_HEALTH_BASED_IND/Y/JSON)

Serves 3,890 residents at First Mesa on the Hopi Reservation in northern Arizona. Tap lead is 1.0 ppb (2025) and UCMR 5 PFAS was non-detect through Apr 2025, yet EPA SDWIS records 22 health-based violations since 2020 (EPA Serious Violator) — including 16 consecutive quarters exceeding EPA's 10 ppb Arsenic MCL (17.0–18.3 ppb, spiking to 60.8 ppb in Q1 2022), plus RTCR, LCRR, and 4 Groundwater Rule violations in Jun 2026.

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1 ppb (range 0.9–1), 90th percentile (EPA SDWIS LCR, period ending 2025-12-31; low = 2022) | 15 ppb | 0 ppb | **passes legal, fails health** |
| Arsenic | 18 ppb (range 17–60.8), Running Annual Average (EPA SDWIS Arsenic MCL violations, 16 consecutive quarters 2020–2023; peak = Q1 2022) | 10 ppb | 0 ppb | **fails legal limit** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2026-06-05** (Groundwater Rule (Rule 140) · Groundwater Treatment / Deficiency): Four EPA SDWIS health-based Groundwater Rule Treatment Technique violations (code 45) recorded in Jun 2026 (part of 22 health violations since 2020; EPA Serious Violator). [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/090400106/IS_HEALTH_BASED_IND/Y/JSON)
- **2024-10-17** (LCRR (Rule 351) · Lead and Copper Rule Revisions): EPA SDWIS health-based Lead and Copper Rule Revisions Treatment Technique violation (code 2E) recorded in Oct 2024. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/090400106/IS_HEALTH_BASED_IND/Y/JSON)
- **2023-10-01** (Arsenic Rule (Rule 332) · Arsenic): EPA SDWIS health-based Arsenic MCL exceedance at 18.0 ppb RAA (16th consecutive quarterly arsenic violation since Jan 2020, peaking at 60.8 ppb in Jan 2022). [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/090400106/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0.001 mg/L (1.0 ppb) 90th-percentile tap lead in EPA SDWIS.
- **Arsenic**: 0.018 mg/L (18.0 ppb) in Q4 2023 after 16 consecutive quarters over EPA's 10 ppb Arsenic MCL (peaking at 60.8 ppb in Q1 2022 — 6.1x the federal cancer-risk limit).
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Apr 2025.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Apr 2025.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through Apr 2025.

## Mashantucket Pequot Tribal Nation (CT) (Mashantucket Pequot Water System, 2025)

PWSID `010106001` · ~22,171 people · Groundwater under the direct influence of surface water (EPA Region 1 direct SDWA primacy). [Water quality report](https://www.epa.gov/system/files/other-files/2023-08/ucmr5-occurrence-data.zip)

Largest Tribal PFAS-exceeding public water system in the United States (22.2k residents and daily community population in southeastern Connecticut — 43% of all Tribal UCMR 5 PFAS exceedance population). Tap lead fell to 1.0 ppb (2025, down from 3.9 ppb in 2022) with 0 SDWIS health violations since 2020, but EPA UCMR 5 hit 7.4 ppt PFOA (1.85x EPA's 4 ppt MCL) through May 2024.

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1 ppb (range 1–3.9), 90th percentile (EPA SDWIS LCR, period ending 2025-12-31; high = 2022) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | 7.4 ppt, EPA UCMR 5 peak entry-point sample (through May 2024) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.001 mg/L (1.0 ppb) 90th-percentile tap lead in EPA SDWIS (down from 3.9 ppb in 2022).
- **PFOA (PFAS)**: 7.4 ppt PFOA peak in EPA UCMR 5 — 1.85x EPA's 4 ppt MCL (effective 2029) and 3.7x Denmark's 2 ppt cap.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through May 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through May 2024.

## Navajo Nation — Shiprock / Farmington Rural (NTUA) (Navajo Tribal Utility Authority (NTUA), 2025)

PWSID `NN3500245` · ~15,233 people · Purchased surface water (San Juan River / Navajo Nation EPA SDWA primacy). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/NN3500245/JSON)

Largest single piped NTUA community water system on the Navajo Nation (15.2k residents across Shiprock and Beclabito). Piped taps are clean across primary federal checks — 2.5 ppb lead (2025), non-detect regulated PFAS through Nov 2024, and 0 SDWIS health violations since 2020 — highlighting that the Navajo Nation's deepest crisis ($668M DWINSA backlog) is connecting thousands of surrounding unpiped water-hauling homes.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 2.5 ppb (range 2–2.5), 90th percentile (EPA SDWIS LCR, period ending 2025-12-31; low = 2022) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### City notes
- **Lead**: 0.0025 mg/L (2.5 ppb) 90th-percentile tap lead in EPA SDWIS (up slightly from 2.0 ppb in 2019 and 2022); meets EPA's 15 ppb Action Level and Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Nov 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Nov 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through Nov 2024.

## Navajo Nation — Window Rock / Fort Defiance (NTUA) (Navajo Tribal Utility Authority (NTUA), 2025)

PWSID `NN0403000` · ~12,869 people · Groundwater (Navajo Nation aquifers under Navajo Nation EPA SDWA primacy). [Water quality report](https://data.epa.gov/efservice/VIOLATION/PWSID/NN0403000/IS_HEALTH_BASED_IND/Y/JSON)

Navajo Nation capital corridor (12.9k piped residents under Navajo Nation EPA — the sole Tribe in the U.S. with SDWA primacy). Tap lead is 1.6 ppb (2025) and UCMR 5 PFAS was non-detect through Aug 2025, yet EPA SDWIS logged an Oct 2024 Stage 2 DBPR TTHM MCL exceedance (84.4 ppb vs. 80 ppb legal limit) and a Feb 2025 RTCR health violation.

**Summary:** 1 legal failure, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1.6 ppb (range 1.6–2), 90th percentile (EPA SDWIS LCR, period ending 2025-12-31; high = 2022) | 15 ppb | 0 ppb | **passes legal, fails health** |
| Total Trihalomethanes (TTHM) | 84.4 ppb, Locational Running Annual Average (EPA SDWIS Stage 2 DBPR MCL violation, Oct 2024) | 80 ppb | group (down to 0) | **fails legal limit** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2025-02-01** (RTCR (Rule 111) · Total Coliform / Assessment): EPA SDWIS health-based Revised Total Coliform Rule Treatment Technique violation (code 2A) recorded in Feb 2025. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/NN0403000/IS_HEALTH_BASED_IND/Y/JSON)
- **2024-10-01** (Stage 2 DBPR (Rule 220) · Total Trihalomethanes (TTHM)): EPA SDWIS health-based Stage 2 DBPR MCL exceedance at 84.4 ppb LRAA (above EPA's 80 ppb legal limit) recorded in Oct 2024. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/NN0403000/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0.0016 mg/L (1.6 ppb) 90th-percentile tap lead in EPA SDWIS (down from 2.0 ppb in 2022).
- **Total Trihalomethanes (TTHM)**: 0.0844 mg/L (84.4 ppb) TTHM LRAA in Oct 2024 — fails EPA's 80 ppb legal limit.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Aug 2025.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Aug 2025.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through Aug 2025.

## Pala Band of Mission Indians — Pala North (CA) (Pala Band of Mission Indians Utility Department, 2026)

PWSID `090605153` · ~14,280 people · Groundwater (San Luis Rey River Valley wells, EPA Region 9 direct SDWA primacy). [Water quality report](https://data.epa.gov/efservice/VIOLATION/PWSID/090605153/IS_HEALTH_BASED_IND/Y/JSON)

Serves 14.3k residents and community users in northern San Diego County, California. Tap lead fell to 1.0 ppb (2025, down from 5.0 ppb in 2022), yet the system fails multiple federal bars simultaneously: 12.5 ppm Nitrate MCL exceedance in Jul 2025 (acute infant risk above EPA's 10 ppm MCL), 6.1 ppt PFOA in UCMR 5 (>EPA's 4 ppt MCL), and 4 Groundwater Rule TT violations in Mar 2026 (EPA Serious Violator).

**Summary:** 2 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 1 ppb (range 1–5), 90th percentile (EPA SDWIS LCR, period ending 2025-12-31; high = 2022) | 15 ppb | 0 ppb | **passes legal, fails health** |
| Nitrate (as N) | 12.5 ppm, Single-sample acute MCL violation (EPA SDWIS, Jul 2025) | 10 ppm | 10 ppm | **fails legal limit** |
| PFOA (PFAS) | 6.1 ppt, EPA UCMR 5 peak entry-point sample (through Aug 2024) | 4 ppt | 0 ppt | **fails legal limit** |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2026-03-17** (Groundwater Rule (Rule 140) · Groundwater Treatment / Deficiency): Four EPA SDWIS health-based Groundwater Rule Treatment Technique violations (code 45) recorded in Mar 2026 (EPA Serious Violator). [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/090605153/IS_HEALTH_BASED_IND/Y/JSON)
- **2025-07-01** (Nitrate Rule (Rule 331) · Nitrate (as N)): EPA SDWIS health-based acute Nitrate MCL exceedance at 12.5 ppm (above EPA's 10 ppm infant health limit) recorded in Jul 2025. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/090605153/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0.001 mg/L (1.0 ppb) 90th-percentile tap lead in EPA SDWIS (down from 5.0 ppb in 2022).
- **Nitrate (as N)**: 12.5 mg/L (12.5 ppm) nitrate recorded in Jul 2025 — fails EPA's 10 ppm acute infant health MCL and MCLG.
- **PFOA (PFAS)**: 6.1 ppt PFOA peak in EPA UCMR 5 — 1.5x EPA's 4 ppt MCL (effective 2029) and 3.1x Denmark's 2 ppt cap.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Aug 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through Aug 2024.

## Standing Rock Sioux Tribe — Standing Rock RWS (ND/SD) (Standing Rock Rural Water System, 2025)

PWSID `084690510` · ~6,839 people · Surface water (Missouri River / Lake Oahe intake, EPA Region 8 direct SDWA primacy). [Water quality report](https://data.epa.gov/efservice/LCR_SAMPLE_RESULT/PWSID/084690510/JSON)

Regional Tribal rural water system serving 6,839 residents across the Standing Rock Reservation in North and South Dakota. EPA UCMR 5 through Oct 2024 recorded non-detect regulated PFAS, yet 90th-percentile tap lead jumped to 6.27 ppb in 2025 (up from 1.0 ppb in 2022 — exceeding the Netherlands' 5 ppb cap) alongside an Oct 2024 SDWIS LT2ESWTR health violation.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 6.27 ppb (range 1–6.27), 90th percentile (EPA SDWIS LCR, period ending 2025-12-31; low = 2022) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2024-10-19** (LT2ESWTR (Rule 123) · Surface Water Cryptosporidium / Filtration): EPA SDWIS health-based Long Term 2 Enhanced Surface Water Treatment Rule Treatment Technique violation (code 45) recorded in Oct 2024. [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/084690510/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0.00627 mg/L (6.27 ppb) 90th-percentile tap lead in EPA SDWIS (jumping from 1.0 ppb in 2022 and 1.67 ppb in 2019); passes EPA's 15 ppb Action Level but fails the Netherlands' 5 ppb statutory cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Oct 2024.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Oct 2024.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through Oct 2024.

## Warm Springs Reservation — Warm Springs WTP (OR) (Confederated Tribes of Warm Springs Water Treatment Plant, 2025)

PWSID `104101247` · ~3,800 people · Surface water (Deschutes River / Shitike Creek, EPA Region 10 direct SDWA primacy). [Water quality report](https://data.epa.gov/efservice/VIOLATION/PWSID/104101247/IS_HEALTH_BASED_IND/Y/JSON)

Serves 3,800 residents on the Warm Springs Reservation in central Oregon, which suffered repeated boil-water emergencies from aging treatment and distribution pipes. EPA SDWIS records 14.0 ppb 90th-percentile tap lead (2021 — over EPA's 2027 10 ppb Action Level and 2.8x Netherlands' 5 ppb cap) and 9 health-based LT2ESWTR Treatment Technique violations through Jul 2025 (EPA Serious Violator); UCMR 5 PFAS was non-detect through Oct 2025.

**Summary:** 0 legal failures, 1 passes legal but fails the health bar, 0 unregulated or peak spikes above health guidance.

| Contaminant | City tap result | Legal bar | Health bar | Verdict |
|---|---|---|---|---|
| Lead | 14 ppb (range 0–14), 90th percentile (latest EPA SDWIS LCR, period ending 2021-12-31; low = 2019) | 15 ppb | 0 ppb | **passes legal, fails health** |
| PFOA (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFOS (PFAS) | not detected | 4 ppt | 0 ppt | not detected |
| PFHxS (PFAS) | not detected | 10 ppt | 10 ppt | not detected |

### Documented EPA SDWIS health-based violations (2020–2026)
- **2025-07-08** (LT2ESWTR (Rule 123) · Surface Water Cryptosporidium / Filtration): Nine EPA SDWIS health-based Long Term 2 Enhanced Surface Water Treatment Rule Treatment Technique violations (code 45) logged in Jul 2025 (EPA Serious Violator). [EPA SDWIS](https://data.epa.gov/efservice/VIOLATION/PWSID/104101247/IS_HEALTH_BASED_IND/Y/JSON)

### City notes
- **Lead**: 0.014 mg/L (14.0 ppb) 90th-percentile tap lead in EPA SDWIS (2021) — sits just below EPA's current 15 ppb bar, fails EPA's 2027 10 ppb Action Level, and is 2.8x the Netherlands' 5 ppb cap.
- **PFOA (PFAS)**: Not detected at UCMR 5 reporting limits through Oct 2025.
- **PFOS (PFAS)**: Not detected at UCMR 5 reporting limits through Oct 2025.
- **PFHxS (PFAS)**: Not detected at UCMR 5 reporting limits through Oct 2025.

## Standards notes and sources

**Lead** (`lead`)
  - Federal rules only trigger action when more than 10% of sampled homes exceed 15 ppb (dropping to 10 ppb in November 2027), even though EPA states there is no safe level of lead.
  - Legal (EPA Action Level, 90th pct): 15 ppb. EPA's Lead and Copper Rule Improvements lower the action level to 10 ppb in November 2027. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 0 ppb. No known safe blood lead level. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Copper** (`copper`)
  - EPA sets both the action level and health goal at 1,300 ppb (1.3 ppm) based on short-term gastrointestinal risk.
  - Legal (EPA Action Level, 90th pct): 1,300 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 1,300 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFOA (PFAS)** (`pfoa`)
  - EPA's health goal is 0 ppt, while the federal legal limit was set at 4 ppt (effective 2029). Enforced directly by EPA Regions 1–10 and Navajo Nation EPA.
  - Legal (EPA MCL, effective 2029): 4 ppt. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFOS (PFAS)** (`pfos`)
  - EPA's health goal is 0 ppt, while the enforceable federal limit is 4 ppt (effective 2029).
  - Legal (EPA MCL, effective 2029): 4 ppt. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 0 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**PFHxS (PFAS)** (`pfhxs`)
  - EPA finalized a 10 ppt MCL and MCLG in 2024 (reconsideration announced May 2025).
  - Legal (EPA MCL, effective 2029): 10 ppt. [source](https://www.epa.gov/newsreleases/epa-announces-it-will-keep-maximum-contaminant-levels-pfoa-pfos)
  - Health (EPA health goal (MCLG)): 10 ppt. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Arsenic** (`arsenic`)
  - EPA's health goal is 0 ppb (cancer risk), but the federal legal limit is 10 ppb — a bar repeatedly exceeded for years on Hopi and Southwest reservation aquifers.
  - Legal (EPA MCL): 10 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 0 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Nitrate (as N)** (`nitrate`)
  - Federal legal limit and health goal are both 10 ppm to prevent infant methemoglobinemia (blue baby syndrome).
  - Legal (EPA MCL): 10 ppm. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 10 ppm. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Manganese** (`manganese`)
  - There is no enforceable federal health limit for manganese; EPA sets only an unenforceable 50 ppb Secondary MCL for taste and staining and a 300 ppb lifetime health advisory.
  - Legal: no enforceable federal or state drinking water limit.
  - Health (EPA lifetime health advisory): 300 ppb. Many state health agencies advise 100 ppb for bottle-fed infants. [source](https://www.epa.gov/sdwa/drinking-water-health-advisories-has)

**Combined Radium (226 + 228)** (`radium`)
  - EPA's health goal for radioactive radium is 0 pCi/L, while the legal limit allows up to 5 pCi/L.
  - Legal (EPA MCL): 5 pCi/L. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 0 pCi/L. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Gross Alpha Particle Activity** (`gross_alpha`)
  - EPA's health goal is 0 pCi/L (cancer risk), while the legal limit is 15 pCi/L.
  - Legal (EPA MCL): 15 pCi/L. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health (EPA health goal (MCLG)): 0 pCi/L. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)

**Total Trihalomethanes (TTHM)** (`tthm`)
  - Regulated as a four-compound disinfection byproduct group at 80 ppb even though individual compounds carry an EPA health goal of 0 ppb.
  - Legal (EPA MCL (LRAA)): 80 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health: No single group MCLG; individual THM compounds carry EPA MCLGs down to 0 ppb.

**Haloacetic Acids (HAA5)** (`haa5`)
  - Regulated as a five-compound disinfection byproduct group at 60 ppb even though dichloroacetic acid has an EPA health goal of 0 ppb.
  - Legal (EPA MCL (LRAA)): 60 ppb. [source](https://www.epa.gov/ground-water-and-drinking-water/national-primary-drinking-water-regulations)
  - Health: No single group MCLG; dichloroacetic acid carries an EPA MCLG of 0 ppb.
