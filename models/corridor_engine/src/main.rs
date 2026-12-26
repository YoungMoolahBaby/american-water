use std::fmt::Write as _;
use std::path::Path;

use american_water_corridor_engine::{
    bespoke::{self, bespoke_corridors},
    render_toml,
    states::{run_all_corridors, run_state_corridors},
};

type PresetRow = (String, [f64; 4], [f64; 4], f64, f64);

fn write_sandbox_presets(root: &Path) {
    let mut rows: Vec<PresetRow> = Vec::with_capacity(102);

    // 1. All 72 archetype + coupled corridors from live CortenForge runs
    let outputs = run_all_corridors().expect("run all corridors for presets");
    for o in &outputs {
        rows.push((
            o.model_id.clone(),
            o.certified_params,
            o.naive_params,
            o.baseline_capex_m,
            o.baseline_npv_m,
        ));
    }

    // 2. All 30 bespoke Priority #1-#15 corridors from live CortenForge runs
    macro_rules! push_snap {
        ($id:expr, $run:expr, $bc:ident, $bn:ident, |$d:ident| [$p0:expr, $p1:expr, $p2:expr, $p3:expr]) => {{
            let snap = $run.expect(concat!($id, " preset run"));
            let $d = snap.gated.design;
            let cert = [$p0, $p1, $p2, $p3];
            let $d = snap.naive.design;
            let naive = [$p0, $p1, $p2, $p3];
            rows.push(($id.to_string(), cert, naive, snap.$bc, snap.$bn));
        }};
    }

    push_snap!("ak_anchorage_arctic", bespoke::ak_anchorage_arctic::run_anchorage_arctic_co_design(&Default::default()), baseline_capex_m, baseline_npv_m, |d| [d.ship_creek_backup_mgd, d.pfas_ix_gac_ebct_min, d.urban_ami_meter_frac * 100.0, d.arctic_modular_pool_frac * 100.0]);
    push_snap!("ak_fairbanks_pfas", bespoke::ak_fairbanks_pfas::run_fairbanks_pfas_co_design(&Default::default()), baseline_capex_m, baseline_npv_m, |d| [d.trunk_diam_in, d.insulation_r_val, d.central_gac_ix_ebct_min, d.recirc_flow_mgd]);
    push_snap!("co_north_front_pikes_peak", bespoke::co_north_front_pikes_peak::run_north_front_pikes_peak_co_design(&Default::default()), baseline_capex_m, baseline_npv_m, |d| [d.pfas_gac_ebct_min, d.dpr_storage_mgd, d.trunk_diam_in, d.wildfire_lslr_lvl * 100.0]);
    push_snap!("co_wise_front_range", bespoke::co_wise_front_range::run_wise_front_range_co_design(&Default::default()), baseline_capex_m, baseline_npv_m, |d| [d.wise_reuse_mgd, d.trunk_diam_in, d.lslr_years, d.xeriscape_ami_lvl * 100.0]);
    push_snap!("ct_fairfield_swrp", bespoke::ct_fairfield_swrp::run_fairfield_swrp_co_design(&Default::default()), standalone_capex_m, standalone_npv_m, |d| [d.swrp_transfer_mgd, d.pooled_gac_ebct_min, d.swrp_diam_in, d.coastal_conservation_lvl * 100.0]);
    push_snap!("ct_north_central_wucc", bespoke::ct_north_central_wucc::run_north_central_wucc_co_design(&Default::default()), standalone_capex_m, standalone_npv_m, |d| [d.mdc_wheel_mgd, d.core_gac_ebct_min, d.wucc_diam_in, d.micro_system_absorb_frac * 100.0]);
    push_snap!("fl_atlantic_coastal_ro", bespoke::fl_atlantic_coastal_ro::run_atlantic_coastal_ro_co_design(&Default::default()), baseline_capex_m, baseline_npv_m, |d| [d.brackish_ro_frac * 100.0, d.gac_ebct_min, d.trunk_diam_in, d.hurricane_reuse_lvl * 100.0]);
    push_snap!("fl_tampa_central_cfwi", bespoke::fl_tampa_central_cfwi::run_tampa_central_cfwi_co_design(&Default::default()), baseline_capex_m, baseline_npv_m, |d| [d.alt_supply_mgd, d.ozone_gac_ebct_min, d.trunk_diam_in, d.reclaimed_reservoir_lvl * 100.0]);
    push_snap!("in_central_citizens", bespoke::in_central_citizens::run_central_citizens_co_design(&Default::default()), baseline_capex_m, baseline_npv_m, |d| [d.suburban_wholesale_mgd, d.wholesale_trunk_diam_in, d.lslr_block_pace * 100.0, d.reservoir_ami_lvl * 100.0]);
    push_snap!("in_northern_great_lakes", bespoke::in_northern_great_lakes::run_northern_great_lakes_co_design(&Default::default()), baseline_capex_m, baseline_npv_m, |d| [d.wholesale_diam_in, d.south_bend_ix_ebct_min, d.northern_lslr_pace * 100.0, d.compact_return_dma_lvl * 100.0]);

    {
        let p = bespoke::la_new_orleans::NewOrleansParams::default();
        let g = bespoke::la_new_orleans::optimize_gated_commercial(&p).expect("la_new_orleans gated");
        let n = bespoke::la_new_orleans::optimize_naive(&p).expect("la_new_orleans naive");
        let b_npv = g.checks.last().map(|c| c.threshold).unwrap_or(1100.0);
        rows.push((
            "la_new_orleans".into(),
            [g.design.dma_leak_coverage * 100.0, g.design.gac_ebct_min, g.design.interconnect_diam_in, g.design.backup_power_mw],
            [n.design.dma_leak_coverage * 100.0, n.design.gac_ebct_min, n.design.interconnect_diam_in, n.design.backup_power_mw],
            p.siloed_high_leak_capex_m,
            b_npv,
        ));
    }
    {
        let p = bespoke::la_parish_dbp::ParishDbpParams::default();
        let g = bespoke::la_parish_dbp::optimize_gated_commercial(&p).expect("la_parish_dbp gated");
        let n = bespoke::la_parish_dbp::optimize_naive(&p).expect("la_parish_dbp naive");
        let b_npv = g.checks.last().map(|c| c.threshold).unwrap_or(500.0);
        rows.push((
            "la_parish_dbp".into(),
            [g.design.precursor_gac_ebct_min, g.design.trunk_diameter_in, g.design.chloramine_mix_lvl * 100.0, 0.0],
            [n.design.precursor_gac_ebct_min, n.design.trunk_diameter_in, n.design.chloramine_mix_lvl * 100.0, 0.0],
            312.0,
            b_npv,
        ));
    }

    push_snap!("nh_seacoast_pfas", bespoke::nh_seacoast_pfas::run_seacoast_pfas_co_design(&Default::default()), baseline_capex_m, baseline_npv_m, |d| [d.dual_ix_gac_ebct_min, d.interconnect_mgd, d.interconnect_diam_in, d.coastal_rest_lvl * 100.0]);
    push_snap!("nh_southern_snhrwp", bespoke::nh_southern_snhrwp::run_southern_snhrwp_co_design(&Default::default()), baseline_capex_m, baseline_npv_m, |d| [d.snhrwp_phase2_mgd, d.trunk_diam_in, d.gac_ebct_min, d.collector_ami_lvl * 100.0]);
    push_snap!("nj_passaic_pfas", bespoke::nj_passaic_pfas::run_passaic_pfas_co_design(&Default::default()), standalone_capex_m, standalone_npv_m, |d| [d.wanaque_blend_mgd, d.shared_gac_ebct_min, d.interconnect_diam_in, d.regional_regen_share * 100.0]);
    push_snap!("nj_trenton_mercer", bespoke::nj_trenton_mercer::run_trenton_mercer_co_design(&Default::default()), siloed_capex_m, siloed_npv_m, |d| [d.gac_ebct_min, d.loop_diam_in, d.storage_cover_scada * 100.0, d.lslr_pace_frac * 100.0]);
    push_snap!("nm_middle_rio_grande", bespoke::nm_middle_rio_grande::run_middle_rio_grande_co_design(&Default::default()), baseline_capex_m, baseline_npv_m, |d| [d.reuse_asr_mgd, d.intertie_diam_in, d.arsenic_ebct_min, d.xeriscape_gwr_lvl * 100.0]);
    push_snap!("nm_southern_mdwca_brackish", bespoke::nm_southern_mdwca_brackish::run_southern_mdwca_brackish_co_design(&Default::default()), baseline_capex_m, baseline_npv_m, |d| [d.pfas_gac_ebct_min, d.ro_recovery_frac * 100.0, d.trunk_diam_in, d.gwr_circuit_lvl * 100.0]);
    push_snap!("oh_central_sw_corridors", bespoke::oh_central_sw_corridors::run_central_sw_corridors_co_design(&Default::default()), baseline_capex_m, baseline_npv_m, |d| [d.home_road_mgd, d.gac_ix_ebct_min, d.wholesale_diam_in, d.reservoir_ami_lvl * 100.0]);
    push_snap!("oh_lake_erie_corridor", bespoke::oh_lake_erie_corridor::run_lake_erie_corridor_co_design(&Default::default()), baseline_capex_m, baseline_npv_m, |d| [d.ozone_bac_ebct_min, d.lslr_block_pace * 100.0, d.interconnect_diam_in, d.hab_telemetry_lvl * 100.0]);
    push_snap!("pa_se_delaware_pfas", bespoke::pa_se_delaware_pfas::run_se_delaware_pfas_co_design(&Default::default()), baseline_capex_m, baseline_npv_m, |d| [d.gac_ix_ebct_min, d.wholesale_export_mgd, d.trunk_diam_in, d.salt_lslr_lvl * 100.0]);
    push_snap!("pa_western_three_rivers", bespoke::pa_western_three_rivers::run_western_three_rivers_co_design(&Default::default()), baseline_capex_m, baseline_npv_m, |d| [d.clearwell_mg, d.trunk_diam_in, d.dma_prv_lvl * 100.0, d.lslr_occt_pace * 100.0]);
    push_snap!("ri_island_northern", bespoke::ri_island_northern::run_island_northern_co_design(&Default::default()), baseline_capex_m, baseline_npv_m, |d| [d.bac_gac_ebct_min, d.interconnect_diam_in, d.mainland_backup_mgd, d.tank_mix_lslr_lvl * 100.0]);
    push_snap!("ri_scituate_lslr", bespoke::ri_scituate_lslr::run_scituate_lslr_co_design(&Default::default()), baseline_capex_m, baseline_npv_m, |d| [d.lslr_block_pace * 100.0, d.scituate_kent_shift_mgd, d.kent_tiein_diam_in, d.cct_stability_lvl * 100.0]);
    push_snap!("wi_inland_pfas_fox_valley", bespoke::wi_inland_pfas_fox_valley::run_inland_pfas_fox_valley_co_design(&Default::default()), baseline_capex_m, baseline_npv_m, |d| [d.ix_gac_ebct_min, d.collector_diam_in, d.french_island_occt_lvl * 100.0, d.central_regen_share * 100.0]);
    push_snap!("wi_milwaukee_great_lakes", bespoke::wi_milwaukee_great_lakes::run_milwaukee_great_lakes_co_design(&Default::default()), baseline_capex_m, baseline_npv_m, |d| [d.regional_wholesale_mgd, d.trunk_diam_in, d.lslr_block_pace * 100.0, d.compact_return_ami * 100.0]);

    {
        let p = bespoke::wv_kanawha::KanawhaParams::default();
        let g = bespoke::wv_kanawha::optimize_gated_commercial(&p).expect("wv_kanawha gated");
        let n = bespoke::wv_kanawha::optimize_naive(&p).expect("wv_kanawha naive");
        let b_npv = g.checks.last().map(|c| c.threshold).unwrap_or(500.0);
        rows.push((
            "wv_kanawha".into(),
            [g.design.backup_intake_mgd, g.design.trunk_diameter_in, g.design.dma_prv_coverage * 100.0, g.design.tthm_control_level * 100.0],
            [n.design.backup_intake_mgd, n.design.trunk_diameter_in, n.design.dma_prv_coverage * 100.0, n.design.tthm_control_level * 100.0],
            p.patchwork_baseline_capex_m,
            b_npv,
        ));
    }
    {
        let p = bespoke::wv_ohio_pfas::OhioPfasParams::default();
        let g = bespoke::wv_ohio_pfas::optimize_gated_commercial(&p).expect("wv_ohio_pfas gated");
        let n = bespoke::wv_ohio_pfas::optimize_naive(&p).expect("wv_ohio_pfas naive");
        let b_npv = g.checks.last().map(|c| c.threshold).unwrap_or(200.0);
        rows.push((
            "wv_ohio_pfas".into(),
            [g.design.peak_ebct_min, g.design.regen_months, g.design.export_pipe_in, 0.0],
            [n.design.peak_ebct_min, n.design.regen_months, n.design.export_pipe_in, 0.0],
            148.0,
            b_npv,
        ));
    }

    push_snap!("wy_central_basin_jpa", bespoke::wy_central_basin_jpa::run_central_basin_jpa_co_design(&Default::default()), baseline_capex_m, baseline_npv_m, |d| [d.jpa_trunk_diam_in, d.riverton_ix_gac_ebct_min, d.jpa_operator_scada_frac * 100.0, d.basin_cons_reuse_frac * 100.0]);
    push_snap!("wy_cheyenne_i80", bespoke::wy_cheyenne_i80::run_cheyenne_i80_co_design(&Default::default()), baseline_capex_m, baseline_npv_m, |d| [d.trunk_diam_in, d.arid_conservation_lvl * 100.0, d.lslr_accel_pace * 100.0, d.drought_buffer_mg]);

    let mut out = String::new();
    let _ = writeln!(out, "//! Auto-generated verified Certified & Naive slider presets for all 102 non-MN corridors.");
    let _ = writeln!(out, "//! Regenerate with: `cargo run -p american-water-corridor-engine -- --write-presets`");
    let _ = writeln!(out);
    let _ = writeln!(out, "#![forbid(unsafe_code)]");
    let _ = writeln!(out);
    let _ = writeln!(out, "#[derive(Debug, Clone, Copy)]");
    let _ = writeln!(out, "pub struct CorridorPreset {{");
    let _ = writeln!(out, "    pub model_id: &'static str,");
    let _ = writeln!(out, "    pub certified: [f64; 4],");
    let _ = writeln!(out, "    pub naive: [f64; 4],");
    let _ = writeln!(out, "    pub baseline_capex_m: f64,");
    let _ = writeln!(out, "    pub baseline_npv_m: f64,");
    let _ = writeln!(out, "}}");
    let _ = writeln!(out);
    let _ = writeln!(out, "pub const PRESETS: &[CorridorPreset] = &[");
    for (id, cert, naive, bc, bn) in &rows {
        let _ = writeln!(
            out,
            "    CorridorPreset {{ model_id: {:?}, certified: [{:.3}, {:.3}, {:.3}, {:.3}], naive: [{:.3}, {:.3}, {:.3}, {:.3}], baseline_capex_m: {:.2}, baseline_npv_m: {:.2} }},",
            id, cert[0], cert[1], cert[2], cert[3], naive[0], naive[1], naive[2], naive[3], bc, bn
        );
    }
    let _ = writeln!(out, "];");
    let _ = writeln!(out);
    let _ = writeln!(out, "pub fn lookup(model_id: &str) -> CorridorPreset {{");
    let _ = writeln!(out, "    PRESETS.iter().copied().find(|p| p.model_id == model_id).unwrap_or_else(|| panic!(\"missing preset for {{model_id}}\"))");
    let _ = writeln!(out, "}}");

    let dest = root.join("models/corridor_engine/src/sandbox_presets.rs");
    std::fs::write(&dest, out).expect("write sandbox_presets.rs");
    println!("wrote {} ({} presets)", dest.display(), rows.len());
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let write_toml = args.iter().any(|a| a == "--write-toml");
    let write_presets = args.iter().any(|a| a == "--write-presets");
    let state_filter = args
        .windows(2)
        .find(|w| w[0] == "--state")
        .map(|w| w[1].as_str());

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    if write_presets {
        write_sandbox_presets(&root);
        return;
    }

    // Handle Priority #1-#15 bespoke state models when requested (or when exporting all).
    let bespoke_all = bespoke_corridors();
    let bespoke_hits: Vec<_> = match state_filter {
        Some(st) => bespoke_all.into_iter().filter(|(s, _, _)| *s == st).collect(),
        None => bespoke_all,
    };
    for (st_id, model_id, render_fn) in &bespoke_hits {
        let toml = render_fn().unwrap_or_else(|e| panic!("{model_id} failed: {e}"));
        if write_toml {
            let dest = root
                .join("states")
                .join(st_id)
                .join("data")
                .join("models")
                .join(format!("{model_id}.toml"));
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent).expect("create models dir");
            }
            std::fs::write(&dest, &toml).expect("write bespoke TOML");
            println!("wrote {} (bespoke)", dest.display());
        } else {
            println!("{toml}");
        }
    }
    if state_filter.is_some() && !bespoke_hits.is_empty() {
        return;
    }

    let outputs = match state_filter {
        Some(st) => run_state_corridors(st).expect("run state corridors"),
        None => run_all_corridors().expect("run all corridors"),
    };

    for out in &outputs {
        let toml = render_toml(out);
        if write_toml {
            let dest = root
                .join("states")
                .join(&out.state_id)
                .join("data")
                .join("models")
                .join(format!("{}.toml", out.model_id));
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent).expect("create models dir");
            }
            std::fs::write(&dest, &toml).expect("write corridor TOML");
            println!(
                "wrote {} ({}/{} checks, capex ${:.2}M, NPV ${:.2}M)",
                dest.display(),
                out.passed_count(),
                out.checks.len(),
                out.certified_capex_m,
                out.certified_npv_m
            );
        } else {
            println!("{toml}");
        }
    }
}
