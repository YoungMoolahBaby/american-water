//! Consolidated Priority #1-#15 bespoke CortenForge state models (30 corridors).
//! Preserves every state-specific coupled physics model byte-for-byte with zero drift.

pub mod ak_anchorage_arctic;
pub mod ak_fairbanks_pfas;
pub mod co_north_front_pikes_peak;
pub mod co_wise_front_range;
pub mod ct_fairfield_swrp;
pub mod ct_north_central_wucc;
pub mod fl_atlantic_coastal_ro;
pub mod fl_tampa_central_cfwi;
pub mod in_central_citizens;
pub mod in_northern_great_lakes;
pub mod la_new_orleans;
pub mod la_parish_dbp;
pub mod nh_seacoast_pfas;
pub mod nh_southern_snhrwp;
pub mod nj_passaic_pfas;
pub mod nj_trenton_mercer;
pub mod nm_middle_rio_grande;
pub mod nm_southern_mdwca_brackish;
pub mod oh_central_sw_corridors;
pub mod oh_lake_erie_corridor;
pub mod pa_se_delaware_pfas;
pub mod pa_western_three_rivers;
pub mod ri_island_northern;
pub mod ri_scituate_lslr;
pub mod wi_inland_pfas_fox_valley;
pub mod wi_milwaukee_great_lakes;
pub mod wv_kanawha;
pub mod wv_ohio_pfas;
pub mod wy_central_basin_jpa;
pub mod wy_cheyenne_i80;

pub type BespokeRenderer = fn() -> Result<String, String>;

/// All 30 bespoke Priority #1-#15 corridors: `(state_id, model_id, renderer)`.
pub fn bespoke_corridors() -> Vec<(&'static str, &'static str, BespokeRenderer)> {
    vec![
        ("alaska", "ak_anchorage_arctic", || ak_anchorage_arctic::run_anchorage_arctic_co_design(&ak_anchorage_arctic::AnchorageArcticParams::default()).map(|s| ak_anchorage_arctic::render_toml(&s)).map_err(|e| format!("{e:?}"))),
        ("alaska", "ak_fairbanks_pfas", || ak_fairbanks_pfas::run_fairbanks_pfas_co_design(&ak_fairbanks_pfas::FairbanksPfasParams::default()).map(|s| ak_fairbanks_pfas::render_toml(&s)).map_err(|e| format!("{e:?}"))),
        ("colorado", "co_north_front_pikes_peak", || co_north_front_pikes_peak::run_north_front_pikes_peak_co_design(&co_north_front_pikes_peak::NorthFrontPikesPeakParams::default()).map(|s| co_north_front_pikes_peak::render_toml(&s)).map_err(|e| format!("{e:?}"))),
        ("colorado", "co_wise_front_range", || co_wise_front_range::run_wise_front_range_co_design(&co_wise_front_range::WiseFrontRangeParams::default()).map(|s| co_wise_front_range::render_toml(&s)).map_err(|e| format!("{e:?}"))),
        ("connecticut", "ct_fairfield_swrp", || ct_fairfield_swrp::run_fairfield_swrp_co_design(&ct_fairfield_swrp::FairfieldSwrpParams::default()).map(|s| ct_fairfield_swrp::render_toml(&s)).map_err(|e| format!("{e:?}"))),
        ("connecticut", "ct_north_central_wucc", || ct_north_central_wucc::run_north_central_wucc_co_design(&ct_north_central_wucc::NorthCentralWuccParams::default()).map(|s| ct_north_central_wucc::render_toml(&s)).map_err(|e| format!("{e:?}"))),
        ("florida", "fl_atlantic_coastal_ro", || fl_atlantic_coastal_ro::run_atlantic_coastal_ro_co_design(&fl_atlantic_coastal_ro::AtlanticCoastalRoParams::default()).map(|s| fl_atlantic_coastal_ro::render_toml(&s)).map_err(|e| format!("{e:?}"))),
        ("florida", "fl_tampa_central_cfwi", || fl_tampa_central_cfwi::run_tampa_central_cfwi_co_design(&fl_tampa_central_cfwi::TampaCentralCfwiParams::default()).map(|s| fl_tampa_central_cfwi::render_toml(&s)).map_err(|e| format!("{e:?}"))),
        ("indiana", "in_central_citizens", || in_central_citizens::run_central_citizens_co_design(&in_central_citizens::CentralCitizensParams::default()).map(|s| in_central_citizens::render_toml(&s)).map_err(|e| format!("{e:?}"))),
        ("indiana", "in_northern_great_lakes", || in_northern_great_lakes::run_northern_great_lakes_co_design(&in_northern_great_lakes::NorthernGreatLakesParams::default()).map(|s| in_northern_great_lakes::render_toml(&s)).map_err(|e| format!("{e:?}"))),
        ("louisiana", "la_new_orleans", || la_new_orleans::render_la_new_orleans_toml().map_err(|e| format!("{e:?}"))),
        ("louisiana", "la_parish_dbp", || la_parish_dbp::render_la_parish_dbp_toml().map_err(|e| format!("{e:?}"))),
        ("new_hampshire", "nh_seacoast_pfas", || nh_seacoast_pfas::run_seacoast_pfas_co_design(&nh_seacoast_pfas::SeacoastPfasParams::default()).map(|s| nh_seacoast_pfas::render_toml(&s)).map_err(|e| format!("{e:?}"))),
        ("new_hampshire", "nh_southern_snhrwp", || nh_southern_snhrwp::run_southern_snhrwp_co_design(&nh_southern_snhrwp::SouthernSnhrwpParams::default()).map(|s| nh_southern_snhrwp::render_toml(&s)).map_err(|e| format!("{e:?}"))),
        ("new_jersey", "nj_passaic_pfas", || nj_passaic_pfas::run_passaic_pfas_co_design(&nj_passaic_pfas::PassaicPfasParams::default()).map(|s| nj_passaic_pfas::render_toml(&s)).map_err(|e| format!("{e:?}"))),
        ("new_jersey", "nj_trenton_mercer", || nj_trenton_mercer::run_trenton_mercer_co_design(&nj_trenton_mercer::TrentonMercerParams::default()).map(|s| nj_trenton_mercer::render_toml(&s)).map_err(|e| format!("{e:?}"))),
        ("new_mexico", "nm_middle_rio_grande", || nm_middle_rio_grande::run_middle_rio_grande_co_design(&nm_middle_rio_grande::MiddleRioGrandeParams::default()).map(|s| nm_middle_rio_grande::render_toml(&s)).map_err(|e| format!("{e:?}"))),
        ("new_mexico", "nm_southern_mdwca_brackish", || nm_southern_mdwca_brackish::run_southern_mdwca_brackish_co_design(&nm_southern_mdwca_brackish::SouthernMdwcaBrackishParams::default()).map(|s| nm_southern_mdwca_brackish::render_toml(&s)).map_err(|e| format!("{e:?}"))),
        ("ohio", "oh_central_sw_corridors", || oh_central_sw_corridors::run_central_sw_corridors_co_design(&oh_central_sw_corridors::CentralSwCorridorsParams::default()).map(|s| oh_central_sw_corridors::render_toml(&s)).map_err(|e| format!("{e:?}"))),
        ("ohio", "oh_lake_erie_corridor", || oh_lake_erie_corridor::run_lake_erie_corridor_co_design(&oh_lake_erie_corridor::LakeErieCorridorParams::default()).map(|s| oh_lake_erie_corridor::render_toml(&s)).map_err(|e| format!("{e:?}"))),
        ("pennsylvania", "pa_se_delaware_pfas", || pa_se_delaware_pfas::run_se_delaware_pfas_co_design(&pa_se_delaware_pfas::SeDelawarePfasParams::default()).map(|s| pa_se_delaware_pfas::render_toml(&s)).map_err(|e| format!("{e:?}"))),
        ("pennsylvania", "pa_western_three_rivers", || pa_western_three_rivers::run_western_three_rivers_co_design(&pa_western_three_rivers::WesternThreeRiversParams::default()).map(|s| pa_western_three_rivers::render_toml(&s)).map_err(|e| format!("{e:?}"))),
        ("rhode_island", "ri_island_northern", || ri_island_northern::run_island_northern_co_design(&ri_island_northern::IslandNorthernParams::default()).map(|s| ri_island_northern::render_toml(&s)).map_err(|e| format!("{e:?}"))),
        ("rhode_island", "ri_scituate_lslr", || ri_scituate_lslr::run_scituate_lslr_co_design(&ri_scituate_lslr::ScituateLslrParams::default()).map(|s| ri_scituate_lslr::render_toml(&s)).map_err(|e| format!("{e:?}"))),
        ("wisconsin", "wi_inland_pfas_fox_valley", || wi_inland_pfas_fox_valley::run_inland_pfas_fox_valley_co_design(&wi_inland_pfas_fox_valley::InlandPfasFoxValleyParams::default()).map(|s| wi_inland_pfas_fox_valley::render_toml(&s)).map_err(|e| format!("{e:?}"))),
        ("wisconsin", "wi_milwaukee_great_lakes", || wi_milwaukee_great_lakes::run_milwaukee_great_lakes_co_design(&wi_milwaukee_great_lakes::MilwaukeeGreatLakesParams::default()).map(|s| wi_milwaukee_great_lakes::render_toml(&s)).map_err(|e| format!("{e:?}"))),
        ("west_virginia", "wv_kanawha", || wv_kanawha::render_wv_kanawha_toml().map_err(|e| format!("{e:?}"))),
        ("west_virginia", "wv_ohio_pfas", || wv_ohio_pfas::render_wv_ohio_pfas_toml().map_err(|e| format!("{e:?}"))),
        ("wyoming", "wy_central_basin_jpa", || wy_central_basin_jpa::run_central_basin_jpa_co_design(&wy_central_basin_jpa::CentralBasinJpaParams::default()).map(|s| wy_central_basin_jpa::render_toml(&s)).map_err(|e| format!("{e:?}"))),
        ("wyoming", "wy_cheyenne_i80", || wy_cheyenne_i80::run_cheyenne_i80_co_design(&wy_cheyenne_i80::CheyenneI80Params::default()).map(|s| wy_cheyenne_i80::render_toml(&s)).map_err(|e| format!("{e:?}"))),
    ]
}

