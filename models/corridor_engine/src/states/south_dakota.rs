//! Priority #51 South Dakota L4 corridor specifications (`models/corridor_engine`).

#![forbid(unsafe_code)]

use cortenforge::sim::codesign::OptError;

use crate::archetypes::{CorridorSpec, 
    MetroRedundancyLslrSpec, PfasAopHubSpec,
};
use crate::CorridorOutput;

pub fn specs() -> Vec<CorridorSpec> {
    let lewis_clark = MetroRedundancyLslrSpec {
        state_id: "south_dakota",
        model_id: "sd_lewis_clark_tri_state",
        case_study: "lewis_clark_tri_state_wholesale_model",
        title: "Lewis & Clark Tri-State Wholesale Spine (Sioux Falls & Brookings): 8 ppb Lead & 81 ppb TTHM",
        subtitle: "Co-optimizing Lewis & Clark Missouri River wholesale expansion, Brookings's 8.0 ppb lead & 81.0 ppb TTHM violation cure, and 5,031 statewide lead-line removals across 239,839 residents.",
        population: 239_839,
        households: 102_000.0,
        raw_lead_ppb: 8.0,
        outage_demand_mgd: 36.0,
        base_backup_mgd: 21.0,
        trunk_miles: 20.0,
        awwa_pipes_in: [30.0, 36.0, 42.0, 48.0, 54.0],
        grant_share: 0.78,
        grant_label: "78% USBR Lewis & Clark Federal (80% Cost-Share) + SD DANR BIL LSLR",
        baseline_capex_m: 525.0,
        baseline_om_m: 22.0,
        existing_om_offset_m: 10.0,
        backup_base_capex_m: 82.0,
        backup_slope_capex_m: 2.1,
        lslr_base_capex_m: 105.0,
        lslr_accel_capex_m: 18.0,
        occt_leak_capex_m: 46.0,
        bill_cap_usd: 13.50,
        min_capex_savings_m: 45.0,
        min_npv_savings_m: 130.0,
        siloed_label: "Shallow Big Sioux Drought Wells, Brookings 81 ppb TTHM / 8 ppb Lead & 5k Lines",
        siloed_metric_note: "Brookings 8.0 ppb Lead / 81 ppb TTHM Vio · 5,031 SD Lead Lines",
        siloed_summary: "Leaves growing Eastern SD cities constrained by shallow glacial aquifers instead of Missouri wholesale.",
        naive_label: "Naive Slow-LSLR Proxy (Caught by Big Sioux Drought & Excavation Lead Holdouts)",
        naive_summary: "Leaves Brookings above Dutch 5 ppb lead & 80 ppb TTHM ceilings and slows Lewis & Clark Phase II.",
        gated_prefix: "Goodhart-Gated Lewis & Clark Missouri Wholesale & LSLR Spine",
        assumptions_note: "Anchored to Sioux Falls (216k; 3.0 ppb lead), Brookings (23k; 8.0 ppb lead / 81.0 ppb TTHM SDWIS vio), Lewis & Clark 20-member tri-state Missouri River system, 5,031 SD lead lines, and 62% USBR/DANR share.",
        lead_note: "Pooled full block LSLR cuts Brookings's 8.0 ppb lead >4x cleanly below Dutch 5.0 ppb.",
        outage_label: "Unseen -28% Big Sioux River Drought & Main-Break Wholesale Coverage",
        outage_note: "Expanded 60-MGD Lewis & Clark Missouri River wholesale sustains >=100% Eastern SD supply.",
        occt_label: "Brookings 81 ppb TTHM Cure, OCCT & Tri-State Wholesale Readiness",
        occt_note: "Pairs Missouri River blending with GAC/DBP control and full 5,031-line statewide LSLR.",
    };

    let west_river = PfasAopHubSpec {
        state_id: "south_dakota",
        model_id: "sd_west_river_black_hills",
        case_study: "west_river_black_hills_and_dakota_rural_hubs",
        title: "Black Hills & Northern SD Hubs (Rapid City, Rapid Valley & Aberdeen): Ellsworth PFAS & Turbidity",
        subtitle: "Co-optimizing pooled GAC+IX for Rapid Valley's Ellsworth AFB PFAS plume (5.7 ppt PFOS / 5.8 ppt PFHxS), Rapid City 6.0 ppb lead, and Aberdeen's turbidity violation across 111,406 residents.",
        population: 111_406,
        households: 49_000.0,
        raw_primary_pfas_ppt: 5.8,
        primary_pfas_name: "Ellsworth PFOS/PFHxS",
        raw_secondary_val: 6.0,
        secondary_name: "Rapid City Tap Lead",
        secondary_unit: "ppb",
        secondary_bar: 1.60,
        secondary_holdout_bar: 2.60,
        blending_flow_mgd: 16.0,
        trunk_miles: 16.0,
        awwa_pipes_in: [24.0, 30.0, 36.0, 42.0, 48.0],
        grant_share: 0.80,
        grant_label: "80% DoD Ellsworth AFFF + USBR Western Dakota + SD DANR BIL",
        baseline_capex_m: 315.0,
        baseline_om_m: 23.0,
        existing_om_offset_m: 15.0,
        gac_base_capex_m: 42.0,
        gac_slope_capex_m: 2.0,
        aop_base_capex_m: 28.0,
        aop_slope_capex_m: 2.2,
        cure_capex_m: 34.0,
        bill_cap_usd: 15.50,
        min_capex_savings_m: 40.0,
        min_npv_savings_m: 80.0,
        siloed_label: "Ellsworth AFB PFAS Plume, Madison Aquifer Drawdown & 14 Failing Rural SD CWS",
        siloed_metric_note: "Rapid Valley 5.7 ppt PFOS · Rapid City 6 ppb Lead · Aberdeen Vio · 14 SD Vios",
        siloed_summary: "Leaves Black Hills & Northern SD towns fighting AFFF plumes, turbidity, and aquifer drawdown alone.",
        naive_label: "Naive Thin-Bed Proxy (Caught by +50% Ellsworth PFOS & +40% Lead/Turbidity Holdouts)",
        naive_summary: "Allows Ellsworth AFFF breakthrough and skips Aberdeen turbidity & 14 failing rural CWS cures.",
        gated_prefix: "Goodhart-Gated Black Hills PFAS & Western Dakota Pipeline Hub",
        assumptions_note: "Anchored to Rapid City (72k; 6.0 ppb lead / 5.6 ppt PFHxS), Aberdeen (28k; 1 turbidity SDWIS vio), Rapid Valley (11k; 5.7 ppt PFOS / 5.8 ppt PFHxS Ellsworth AFB corridor), 14 failing SD CWS, and 68% DoD/USBR/DANR share.",
        primary_note: "Pooled GAC+IX holds Rapid Valley & Rapid City Ellsworth PFAS >3x below EPA's 4.0 ppt MCL.",
        secondary_note: "Rapid City LSLR + Aberdeen clarification holds lead & turbidity cleanly under health bars.",
        cure_label: "14 Failing SD CWS / 4 Serious Violators & Western Dakota Missouri Pipeline Readiness",
        cure_note: "Pairs DoD-funded Ellsworth remediation with Western Dakota Regional Water System Missouri supply.",
        holdout_pfas_label: "Unseen +50% Ellsworth AFB Aquifer PFAS Plume Surge (8.7 ppt Raw)",
        holdout_sec_label: "Unseen +40% Street-Work Lead Disturbance Spike (8.4 ppb Raw)",
    };

    vec![
        CorridorSpec::MetroRedundancyLslr(Box::new(lewis_clark)),
        CorridorSpec::PfasAopHub(Box::new(west_river)),
    ]
}

pub fn run() -> Result<Vec<CorridorOutput>, OptError> {
    specs().iter().map(CorridorSpec::run).collect()
}
