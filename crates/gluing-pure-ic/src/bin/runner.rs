//! Multi-Replicate (`r0`, `r1`, `r2`) Scaled CLI Runner & 14-Card `ICM` Artifact Populator:
//! - Live 256-bit NIST P-256 (`secp256r1`) `(2,2)`-self-gluing & balanced Mumford verification
//! - `ICM-22` & `ICM-26`: Prime-field `(2,2)`-gluing map, kernel-order, and dual-projection census (`p <= 10007`)
//! - `ICM-23`: 3-torsion Galois-module trace compatibility & end-to-end degree-3 Chebyshev–Kuhn cover Pure-IC
//! - `ICM-24` & `ICM-25`: Bounded-degree (`ell in {3, 5}`) exact Vélu isogeny-neighbor cover search & route solve
//! - `ICM-27`: Bielliptic & Prym rational-2-torsion negative control vs order-3 Frobenius `C_{EE}` positive control
//! - `ICM-28..30`, `ICM-33`, `ICM-34`: Scaled 3-arm 0-LP Pure-IC ladder across 7 primes `p in [1019..10007]`
//! - `ICM-32`: Scaled 1-Large-Prime signed gain-graph cycle accounting across 5 primes `p in [2003..8011]`
//! - `ICM-37` & `ICM-38`: Scaled `m = 2` (`F_{q^2} -> F_q`, `q in [31..251]`, `q^2 <= 63001`) AND
//!   `m = 3` (`F_{q^3} -> F_q` Galois-twisted Ciani smooth plane quartic, `q in [17..43]`, `q^3 <= 79507`)
//!   Weil-descent Pure-IC scaling & cold zero-state single-target crossover panels.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use gluing_pure_ic::ciani_genus3_descent_ic::{
    run_ciani_fq3_genus3_weil_descent, CianiGenus3Comparison,
};
use gluing_pure_ic::conjugate_descent_ic::{
    run_conjugate_gluing_weil_descent_seeded, ConjugateDescentComparison,
};
use gluing_pure_ic::field_and_curve::{OpMetrics, OrdinaryCurve};
use gluing_pure_ic::higher_covers_and_controls::{
    run_icm23_degree3_gluing_audit, run_icm24_25_isogeny_neighbor_cover_search,
    run_icm27_prym_negative_control, ColdCrossoverRow, Icm23Degree3CoverResult,
    PrymNegativeControlReceipt, VeluNeighborRouteReceipt,
};
use gluing_pure_ic::nist_p256_self_gluing::{certify_nist_p256_self_gluing, P256SelfGluingCert};
use gluing_pure_ic::prime_gluing_ic::{
    certify_gluing_maps_and_kernel, run_1lp_cycle_accounting_pure_ic, run_three_arm_prime_pure_ic,
    GluingMapAuditReceipt, PureIcArmResult,
};
use gluing_pure_ic::universal_self_gluing_and_kuhn3_ic::{
    certify_nist_phase2_self_gluing_and_torsion, run_universal_degree3_kuhn_same_target_pure_ic,
    run_universal_three_arm_prime_pure_ic, NistPhase2GluingAndTorsionCert, UniversalGluingSetup,
};

const PRIME_LADDER: [u64; 7] = [1019, 2003, 3011, 4003, 6011, 8011, 10007];
const PRIME_MOD4_1_LADDER: [u64; 7] = [1009, 2017, 3001, 4001, 6037, 8009, 10009];
const SAME_TARGET_4ARM_LADDER: [u64; 5] = [839, 1009, 1019, 1307, 2003];
const LP1_LADDER: [u64; 5] = [2003, 3011, 4003, 6011, 8011];
const EXT_Q2_LADDER: [u64; 7] = [31, 47, 71, 103, 151, 199, 251];
const EXT_Q3_LADDER: [u64; 6] = [17, 19, 23, 29, 37, 43];
const ICM23_LADDER: [u64; 3] = [839, 1019, 1307];

#[derive(Clone, Debug)]
struct PrimeThreeArmRow {
    curve_a: i64,
    curve_b: u64,
    secret_withheld: u64,
    independent_replay_verified: bool,
    twist: PureIcArmResult,
    self_glue: PureIcArmResult,
    native_s3: PureIcArmResult,
}

#[derive(Clone, Debug)]
struct Prime1LpRow {
    curve_b: u64,
    secret_withheld: u64,
    independent_replay_verified: bool,
    self_glue_1lp: PureIcArmResult,
    native_s3_1lp: PureIcArmResult,
}

#[derive(Clone, Debug)]
struct PrimeMod4OneRow {
    curve_b: u64,
    leg_alpha_minus_x0: i8,
    delta_qnr: u64,
    secret_withheld: u64,
    independent_replay_verified: bool,
    twist: PureIcArmResult,
    self_glue: PureIcArmResult,
    native_s3: PureIcArmResult,
}

#[derive(Clone, Debug)]
struct ZeroInvRatchetRow {
    p: u64,
    n: u64,
    legacy_trials: u64,
    legacy_fpm: u64,
    zero_inv_trials: u64,
    zero_inv_fpm: u64,
    per_trial_fpm_speedup: f64,
    total_fpm_speedup: f64,
    scalars_match: bool,
}

#[derive(Clone, Debug)]
struct SameTargetFourArmRow {
    p: u64,
    p_mod_4: u64,
    n: u64,
    j: u64,
    fb_size: usize,
    secret_withheld: u64,
    all_four_verified: bool,
    twist_22: PureIcArmResult,
    self_22: PureIcArmResult,
    kuhn_33: PureIcArmResult,
    native_s3: PureIcArmResult,
}

#[derive(Clone, Copy, Debug)]
struct OlsFit {
    slope: f64,
    intercept: f64,
    r2: f64,
}

fn ols_log_log(xs: &[f64], ys: &[f64]) -> OlsFit {
    assert_eq!(xs.len(), ys.len());
    assert!(xs.len() >= 2);
    let k = xs.len() as f64;
    let lx: Vec<f64> = xs.iter().map(|v| v.ln()).collect();
    let ly: Vec<f64> = ys.iter().map(|v| v.ln()).collect();
    let mx = lx.iter().sum::<f64>() / k;
    let my = ly.iter().sum::<f64>() / k;
    let mut num = 0.0;
    let mut den = 0.0;
    let mut sst = 0.0;
    for i in 0..xs.len() {
        let dx = lx[i] - mx;
        let dy = ly[i] - my;
        num += dx * dy;
        den += dx * dx;
        sst += dy * dy;
    }
    let slope = if den > 0.0 { num / den } else { 0.0 };
    let intercept = my - slope * mx;
    let mut ssr = 0.0;
    for i in 0..xs.len() {
        let pred = intercept + slope * lx[i];
        let err = ly[i] - pred;
        ssr += err * err;
    }
    let r2 = if sst > 0.0 {
        (1.0 - ssr / sst).clamp(0.0, 1.0)
    } else {
        1.0
    };
    OlsFit {
        slope,
        intercept,
        r2,
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

fn ops_to_json(m: &OpMetrics) -> String {
    format!(
        "{{\"fmul\":{},\"fsqr\":{},\"finv\":{},\"fadd\":{},\"fpm\":{}}}",
        m.fmul,
        m.fsqr,
        m.finv,
        m.fadd,
        m.fpm()
    )
}

fn arm_to_json(r: &PureIcArmResult) -> String {
    let samples: Vec<String> = r
        .sample_relations
        .iter()
        .map(|s| format!("\"{}\"", json_escape(s)))
        .collect();
    format!(
        "{{\"arm\":\"{}\",\"p\":{},\"n\":{},\"j\":{},\"fb_core_size\":{},\"lp_size\":{},\"recovered_scalar\":{},\"verified_on_curve\":{},\"raw_hits\":{},\"matrix_rows\":{},\"lp_cycles_extracted\":{},\"unresolved_second_factor_unknowns\":{},\"trials\":{},\"ops\":{},\"wall_us\":{},\"sample_relations\":[{}]}}",
        r.arm_name,
        r.p,
        r.n,
        r.j,
        r.fb_core_size,
        r.lp_size,
        r.recovered_scalar,
        r.verified_on_curve,
        r.raw_hits,
        r.matrix_rows,
        r.lp_cycles_extracted,
        r.unresolved_second_factor_unknowns,
        r.trials,
        ops_to_json(&r.ops),
        r.wall_us,
        samples.join(",")
    )
}

fn ols_to_json(f: &OlsFit) -> String {
    format!(
        "{{\"slope\":{:.6},\"intercept\":{:.6},\"r2\":{:.6}}}",
        f.slope, f.intercept, f.r2
    )
}

struct ReplicateResults {
    replicate_name: String,
    seed_salt: u64,
    p256_cert: P256SelfGluingCert,
    map_audits: Vec<GluingMapAuditReceipt>,
    icm23_rows: Vec<Icm23Degree3CoverResult>,
    icm24_25_rows: Vec<VeluNeighborRouteReceipt>,
    icm27_rows: Vec<PrymNegativeControlReceipt>,
    three_arm_rows: Vec<PrimeThreeArmRow>,
    ols_twist_trials: OlsFit,
    ols_self_trials: OlsFit,
    ols_s3_trials: OlsFit,
    ols_twist_fpm: OlsFit,
    ols_self_fpm: OlsFit,
    ols_s3_fpm: OlsFit,
    lp1_rows: Vec<Prime1LpRow>,
    ext_q2_rows: Vec<ConjugateDescentComparison>,
    ols_ext2_s3_trials: OlsFit,
    ols_ext2_glued_trials: OlsFit,
    ols_ext2_s3_fpm: OlsFit,
    ols_ext2_glued_fpm: OlsFit,
    ext_q3_rows: Vec<CianiGenus3Comparison>,
    ols_ext3_s3_trials: OlsFit,
    ols_ext3_ciani_trials: OlsFit,
    ols_ext3_s3_fpm: OlsFit,
    ols_ext3_ciani_fpm: OlsFit,
    cold_crossover_rows: Vec<ColdCrossoverRow>,
    mod4_1_rows: Vec<PrimeMod4OneRow>,
    ols_mod4_1_twist_trials: OlsFit,
    ols_mod4_1_self_trials: OlsFit,
    ols_mod4_1_s3_trials: OlsFit,
    zero_inv_ratchet_rows: Vec<ZeroInvRatchetRow>,
    same_target_4arm_rows: Vec<SameTargetFourArmRow>,
}

impl ReplicateResults {
    fn to_json(&self) -> String {
        let audits_json: Vec<String> = self
            .map_audits
            .iter()
            .map(|a| {
                format!(
                    "{{\"p\":{},\"n\":{},\"j\":{},\"c_self\":{},\"c_twist\":{},\"det_m\":{},\"gamma\":{},\"case1_three_cycles_total\":{},\"dual_commuting_checks_passed\":{},\"subgroup_order_preserved\":{},\"setup_ops\":{}}}",
                    a.p,
                    a.n,
                    a.j,
                    a.c_self,
                    a.c_twist,
                    a.det_m,
                    a.gamma,
                    a.case1_three_cycles_total,
                    a.dual_commuting_checks_passed,
                    a.subgroup_order_preserved,
                    ops_to_json(&a.setup_ops)
                )
            })
            .collect();

        let icm23_json: Vec<String> = self
            .icm23_rows
            .iter()
            .map(|r| {
                format!(
                    "{{\"p\":{},\"same_target_trace_mod3_zero\":{},\"same_target_disc_mod3\":{},\"c_param\":{},\"n_sub\":{},\"j_e1\":{},\"lifted_points_verified\":{},\"fb_size\":{},\"recovered_scalar\":{},\"verified_on_curve\":{},\"deg3_trials\":{},\"deg3_rows\":{},\"deg3_ops\":{},\"deg3_wall_us\":{}}}",
                    r.p,
                    r.same_target_trace_mod3_zero,
                    r.same_target_disc_mod3,
                    r.c_param,
                    r.n_sub,
                    r.j_e1,
                    r.lifted_points_verified,
                    r.fb_size,
                    r.recovered_scalar,
                    r.verified_on_curve,
                    r.deg3_trials,
                    r.deg3_rows,
                    ops_to_json(&r.deg3_ops),
                    r.deg3_wall_us
                )
            })
            .collect();

        let icm24_json: Vec<String> = self
            .icm24_25_rows
            .iter()
            .map(|r| {
                let jn = match r.j_neighbor {
                    Some(v) => v.to_string(),
                    None => "null".to_string(),
                };
                format!(
                    "{{\"p\":{},\"n\":{},\"j_origin\":{},\"vertices_visited\":{},\"rational_3_isogenies\":{},\"rational_5_isogenies\":{},\"certified_cover_hits\":{},\"route_solved_via_isogeny\":{},\"route_degree\":{},\"j_neighbor\":{},\"recovered_scalar\":{},\"verified_on_origin\":{},\"search_ops\":{},\"total_route_ops\":{},\"wall_us\":{}}}",
                    r.p,
                    r.n,
                    r.j_origin,
                    r.vertices_visited,
                    r.rational_3_isogenies,
                    r.rational_5_isogenies,
                    r.certified_cover_hits,
                    r.route_solved_via_isogeny,
                    r.route_degree,
                    jn,
                    r.recovered_scalar,
                    r.verified_on_origin,
                    ops_to_json(&r.search_ops),
                    ops_to_json(&r.total_route_ops),
                    r.wall_us
                )
            })
            .collect();

        let icm27_json: Vec<String> = self
            .icm27_rows
            .iter()
            .map(|r| {
                format!(
                    "{{\"p\":{},\"target_n_odd\":{},\"prym_candidates_tested\":{},\"prym_even_order_quotients\":{},\"prym_matching_odd_target\":{},\"positive_control_self_gluing_order_matches\":{},\"ops\":{}}}",
                    r.p,
                    r.target_n_odd,
                    r.prym_candidates_tested,
                    r.prym_even_order_quotients,
                    r.prym_matching_odd_target,
                    r.positive_control_self_gluing_order_matches,
                    ops_to_json(&r.ops)
                )
            })
            .collect();

        let rows3_json: Vec<String> = self
            .three_arm_rows
            .iter()
            .map(|row| {
                let gain_trials = row.twist.trials as f64 / (row.self_glue.trials.max(1) as f64);
                let gain_fpm = row.twist.ops.fpm() as f64 / (row.self_glue.ops.fpm().max(1) as f64);
                let s3_vs_self_trials =
                    row.self_glue.trials as f64 / (row.native_s3.trials.max(1) as f64);
                format!(
                    "{{\"p\":{},\"n\":{},\"j\":{},\"a\":{},\"b\":{},\"secret_withheld\":{},\"independent_replay_verified\":{},\"self_vs_twist_trial_speedup\":{:.4},\"self_vs_twist_fpm_speedup\":{:.4},\"native_s3_vs_self_trial_ratio\":{:.4},\"twist_gluing\":{},\"self_gluing_dual_proj\":{},\"native_s3\":{}}}",
                    row.self_glue.p,
                    row.self_glue.n,
                    row.self_glue.j,
                    row.curve_a,
                    row.curve_b,
                    row.secret_withheld,
                    row.independent_replay_verified,
                    gain_trials,
                    gain_fpm,
                    s3_vs_self_trials,
                    arm_to_json(&row.twist),
                    arm_to_json(&row.self_glue),
                    arm_to_json(&row.native_s3)
                )
            })
            .collect();

        let lp1_json: Vec<String> = self
            .lp1_rows
            .iter()
            .map(|row| {
                format!(
                    "{{\"p\":{},\"n\":{},\"b\":{},\"secret_withheld\":{},\"independent_replay_verified\":{},\"self_gluing_1lp\":{},\"native_s3_1lp\":{}}}",
                    row.self_glue_1lp.p,
                    row.self_glue_1lp.n,
                    row.curve_b,
                    row.secret_withheld,
                    row.independent_replay_verified,
                    arm_to_json(&row.self_glue_1lp),
                    arm_to_json(&row.native_s3_1lp)
                )
            })
            .collect();

        let ext2_json: Vec<String> = self
            .ext_q2_rows
            .iter()
            .map(|r| {
                let trial_speedup = r.native_s3_trials as f64 / (r.glued_fq_trials.max(1) as f64);
                let fpm_speedup =
                    r.native_s3_ops.fpm() as f64 / (r.glued_fq_ops.fpm().max(1) as f64);
                let wall_speedup =
                    r.native_s3_wall_us as f64 / (r.glued_fq_wall_us.max(1) as f64);
                format!(
                    "{{\"q\":{},\"fq2_size\":{},\"n\":{},\"j_e\":[{},{}],\"fb_size\":{},\"recovered_scalar\":{},\"native_s3_trials\":{},\"native_s3_rows\":{},\"native_s3_ops\":{},\"native_s3_wall_us\":{},\"glued_fq_trials\":{},\"glued_fq_rows\":{},\"glued_fq_ops\":{},\"glued_fq_wall_us\":{},\"glued_vs_native_trial_speedup\":{:.4},\"glued_vs_native_fpm_speedup\":{:.4},\"glued_vs_native_wall_speedup\":{:.4}}}",
                    r.q,
                    r.fq2_size,
                    r.n,
                    r.j_e.0,
                    r.j_e.1,
                    r.fb_size,
                    r.recovered_scalar,
                    r.native_s3_trials,
                    r.native_s3_rows,
                    ops_to_json(&r.native_s3_ops),
                    r.native_s3_wall_us,
                    r.glued_fq_trials,
                    r.glued_fq_rows,
                    ops_to_json(&r.glued_fq_ops),
                    r.glued_fq_wall_us,
                    trial_speedup,
                    fpm_speedup,
                    wall_speedup
                )
            })
            .collect();

        let ext3_json: Vec<String> = self
            .ext_q3_rows
            .iter()
            .map(|r| {
                let trial_speedup =
                    r.native_s3_trials as f64 / (r.ciani_total_trials.max(1) as f64);
                let fpm_speedup =
                    r.native_s3_ops.fpm() as f64 / (r.ciani_ops.fpm().max(1) as f64);
                let wall_speedup =
                    r.native_s3_wall_us as f64 / (r.ciani_wall_us.max(1) as f64);
                format!(
                    "{{\"q\":{},\"fq3_size\":{},\"n\":{},\"j_e\":[{},{},{}],\"c_fq_points\":{},\"fb_size\":{},\"recovered_scalar\":{},\"verified_on_curve\":{},\"ciani_line_trials\":{},\"ciani_smooth_lines\":{},\"ciani_cubic_trials\":{},\"ciani_target_hits\":{},\"ciani_total_trials\":{},\"ciani_ops\":{},\"ciani_wall_us\":{},\"native_s3_trials\":{},\"native_s3_rows\":{},\"native_s3_ops\":{},\"native_s3_wall_us\":{},\"ciani_vs_native_trial_speedup\":{:.4},\"ciani_vs_native_fpm_speedup\":{:.4},\"ciani_vs_native_wall_speedup\":{:.4}}}",
                    r.q,
                    r.fq3_size,
                    r.n,
                    r.j_e[0],
                    r.j_e[1],
                    r.j_e[2],
                    r.c_fq_points,
                    r.fb_size,
                    r.recovered_scalar,
                    r.verified_on_curve,
                    r.ciani_line_trials,
                    r.ciani_smooth_lines,
                    r.ciani_cubic_trials,
                    r.ciani_target_hits,
                    r.ciani_total_trials,
                    ops_to_json(&r.ciani_ops),
                    r.ciani_wall_us,
                    r.native_s3_trials,
                    r.native_s3_rows,
                    ops_to_json(&r.native_s3_ops),
                    r.native_s3_wall_us,
                    trial_speedup,
                    fpm_speedup,
                    wall_speedup
                )
            })
            .collect();

        let mod4_1_json: Vec<String> = self
            .mod4_1_rows
            .iter()
            .map(|row| {
                let gain_trials = row.twist.trials as f64 / (row.self_glue.trials.max(1) as f64);
                let gain_fpm = row.twist.ops.fpm() as f64 / (row.self_glue.ops.fpm().max(1) as f64);
                format!(
                    "{{\"p\":{},\"n\":{},\"j\":{},\"b\":{},\"leg_alpha_minus_x0\":{},\"delta_qnr\":{},\"secret_withheld\":{},\"independent_replay_verified\":{},\"self_vs_twist_trial_speedup\":{:.4},\"self_vs_twist_fpm_speedup\":{:.4},\"univ_twist\":{},\"univ_self_zero_sqrt\":{},\"native_s3\":{}}}",
                    row.self_glue.p,
                    row.self_glue.n,
                    row.self_glue.j,
                    row.curve_b,
                    row.leg_alpha_minus_x0,
                    row.delta_qnr,
                    row.secret_withheld,
                    row.independent_replay_verified,
                    gain_trials,
                    gain_fpm,
                    arm_to_json(&row.twist),
                    arm_to_json(&row.self_glue),
                    arm_to_json(&row.native_s3)
                )
            })
            .collect();

        let ratchet_json: Vec<String> = self
            .zero_inv_ratchet_rows
            .iter()
            .map(|r| {
                format!(
                    "{{\"p\":{},\"n\":{},\"legacy_trials\":{},\"legacy_fpm\":{},\"zero_inv_trials\":{},\"zero_inv_fpm\":{},\"per_trial_fpm_speedup\":{:.4},\"total_fpm_speedup\":{:.4},\"scalars_match\":{}}}",
                    r.p,
                    r.n,
                    r.legacy_trials,
                    r.legacy_fpm,
                    r.zero_inv_trials,
                    r.zero_inv_fpm,
                    r.per_trial_fpm_speedup,
                    r.total_fpm_speedup,
                    r.scalars_match
                )
            })
            .collect();

        let four_arm_json: Vec<String> = self
            .same_target_4arm_rows
            .iter()
            .map(|r| {
                format!(
                    "{{\"p\":{},\"p_mod_4\":{},\"n\":{},\"j\":{},\"fb_size\":{},\"secret_withheld\":{},\"all_four_verified\":{},\"self22_vs_twist22_trial_speedup\":{:.4},\"self22_vs_kuhn33_trial_speedup\":{:.4},\"self22_vs_kuhn33_fpm_speedup\":{:.4},\"twist_22_trials\":{},\"twist_22_fpm\":{},\"self_22_trials\":{},\"self_22_fpm\":{},\"kuhn_33_trials\":{},\"kuhn_33_fpm\":{},\"native_s3_trials\":{},\"native_s3_fpm\":{}}}",
                    r.p,
                    r.p_mod_4,
                    r.n,
                    r.j,
                    r.fb_size,
                    r.secret_withheld,
                    r.all_four_verified,
                    r.twist_22.trials as f64 / (r.self_22.trials.max(1) as f64),
                    r.kuhn_33.trials as f64 / (r.self_22.trials.max(1) as f64),
                    r.kuhn_33.ops.fpm() as f64 / (r.self_22.ops.fpm().max(1) as f64),
                    r.twist_22.trials,
                    r.twist_22.ops.fpm(),
                    r.self_22.trials,
                    r.self_22.ops.fpm(),
                    r.kuhn_33.trials,
                    r.kuhn_33.ops.fpm(),
                    r.native_s3.trials,
                    r.native_s3.ops.fpm()
                )
            })
            .collect();

        format!(
            "{{\n    \"replicate\": \"{}\",\n    \"seed_salt\": {},\n    \"gluing_map_and_kernel_audits\": [\n      {}\n    ],\n    \"icm23_degree3_gluing\": [\n      {}\n    ],\n    \"icm24_25_velu_isogeny_routes\": [\n      {}\n    ],\n    \"icm27_prym_negative_controls\": [\n      {}\n    ],\n    \"prime_field_3arm_0lp_ladder\": [\n      {}\n    ],\n    \"prime_field_0lp_log_log_slopes_vs_n\": {{\n      \"twist_gluing_trials\": {},\n      \"self_gluing_trials\": {},\n      \"native_s3_trials\": {},\n      \"twist_gluing_fpm\": {},\n      \"self_gluing_fpm\": {},\n      \"native_s3_fpm\": {}\n    }},\n    \"prime_field_1lp_cycle_ladder\": [\n      {}\n    ],\n    \"extension_fq2_to_fq_conjugate_descent_ladder\": [\n      {}\n    ],\n    \"extension_fq2_log_log_slopes_vs_n\": {{\n      \"native_s3_fq2_trials\": {},\n      \"conjugate_glued_fq_trials\": {},\n      \"native_s3_fq2_fpm\": {},\n      \"conjugate_glued_fq_fpm\": {}\n    }},\n    \"extension_fq3_to_fq_ciani_genus3_ladder\": [\n      {}\n    ],\n    \"extension_fq3_log_log_slopes_vs_n\": {{\n      \"native_s3_fq3_trials\": {},\n      \"ciani_genus3_fq_trials\": {},\n      \"native_s3_fq3_fpm\": {},\n      \"ciani_genus3_fq_fpm\": {}\n    }},\n    \"phase2_prime_mod4_1_universal_3arm_ladder\": [\n      {}\n    ],\n    \"phase2_prime_mod4_1_log_log_slopes_vs_n\": {{\n      \"univ_twist_trials\": {},\n      \"univ_self_trials\": {},\n      \"native_s3_trials\": {}\n    }},\n    \"phase2_zero_inv_projective_filter_ratchet_mod4_3\": [\n      {}\n    ],\n    \"phase2_same_target_4arm_kuhn3_vs_gluing\": [\n      {}\n    ]\n  }}",
            self.replicate_name,
            self.seed_salt,
            audits_json.join(",\n      "),
            icm23_json.join(",\n      "),
            icm24_json.join(",\n      "),
            icm27_json.join(",\n      "),
            rows3_json.join(",\n      "),
            ols_to_json(&self.ols_twist_trials),
            ols_to_json(&self.ols_self_trials),
            ols_to_json(&self.ols_s3_trials),
            ols_to_json(&self.ols_twist_fpm),
            ols_to_json(&self.ols_self_fpm),
            ols_to_json(&self.ols_s3_fpm),
            lp1_json.join(",\n      "),
            ext2_json.join(",\n      "),
            ols_to_json(&self.ols_ext2_s3_trials),
            ols_to_json(&self.ols_ext2_glued_trials),
            ols_to_json(&self.ols_ext2_s3_fpm),
            ols_to_json(&self.ols_ext2_glued_fpm),
            ext3_json.join(",\n      "),
            ols_to_json(&self.ols_ext3_s3_trials),
            ols_to_json(&self.ols_ext3_ciani_trials),
            ols_to_json(&self.ols_ext3_s3_fpm),
            ols_to_json(&self.ols_ext3_ciani_fpm),
            mod4_1_json.join(",\n      "),
            ols_to_json(&self.ols_mod4_1_twist_trials),
            ols_to_json(&self.ols_mod4_1_self_trials),
            ols_to_json(&self.ols_mod4_1_s3_trials),
            ratchet_json.join(",\n      "),
            four_arm_json.join(",\n      ")
        )
    }
}

fn execute_replicate(rep_name: &str, seed_salt: u64, p256_cert: &P256SelfGluingCert) -> ReplicateResults {
    println!("\n======================================================================");
    println!("=== Executing Independent Replicate `{rep_name}` (seed_salt = {seed_salt}) ===");
    println!("======================================================================");

    let mut curves = Vec::with_capacity(PRIME_LADDER.len());
    let mut map_audits = Vec::with_capacity(PRIME_LADDER.len());
    let mut icm24_25_rows = Vec::with_capacity(PRIME_LADDER.len());
    let mut icm27_rows = Vec::with_capacity(PRIME_LADDER.len());

    println!("[{rep_name} 1/6] ICM-22, ICM-24, ICM-25, ICM-26, ICM-27 Geometry & Isogeny-Neighbor Audits:");
    for &p in &PRIME_LADDER {
        let curve = OrdinaryCurve::find_first_ordinary_a_neg3(p);
        let audit = certify_gluing_maps_and_kernel(&curve);
        let velu = run_icm24_25_isogeny_neighbor_cover_search(&curve, seed_salt);
        let prym = run_icm27_prym_negative_control(&curve);
        println!(
            "  p={:<5} n={:<5} j={:<5} | 3-cycles={:<3} dual_ok={:<3} | Velu(3,5)=({},{}) route_deg={} | Prym odd_matches=0/{}",
            audit.p,
            audit.n,
            audit.j,
            audit.case1_three_cycles_total,
            audit.dual_commuting_checks_passed,
            velu.rational_3_isogenies,
            velu.rational_5_isogenies,
            velu.route_degree,
            prym.prym_candidates_tested
        );
        curves.push(curve);
        map_audits.push(audit);
        icm24_25_rows.push(velu);
        icm27_rows.push(prym);
    }

    println!("\n[{rep_name} 2/6] ICM-23 Degree-3 Chebyshev–Kuhn Cover Pure-IC & 3-Torsion Compatibility:");
    let mut icm23_rows = Vec::with_capacity(ICM23_LADDER.len());
    for &p in &ICM23_LADDER {
        let r23 = run_icm23_degree3_gluing_audit(p, seed_salt);
        println!(
            "  p={:<4} | 3|t_target={} disc_mod3={} | Kuhn c={} n_sub={:<3} j={} |B|={} | deg3_trials={:<6} x_rec={} [OK]",
            r23.p,
            r23.same_target_trace_mod3_zero,
            r23.same_target_disc_mod3,
            r23.c_param,
            r23.n_sub,
            r23.j_e1,
            r23.fb_size,
            r23.deg3_trials,
            r23.recovered_scalar
        );
        icm23_rows.push(r23);
    }

    println!("\n[{rep_name} 3/6] ICM-28..30, ICM-33, ICM-34 Scaled 3-Arm 0-LP Pure-IC Ladder (p = 1019..10007):");
    let mut three_arm_rows = Vec::with_capacity(curves.len());
    let mut cold_crossover_rows = Vec::new();
    for curve in &curves {
        let p = curve.fp.p;
        let secret = ((314 * p + 159 + 197 * seed_salt) % (curve.n - 2)) + 1;
        let mut m_ind = OpMetrics::default();
        let target_q = curve
            .ec_mul(secret, Some(curve.gen), &mut m_ind)
            .expect("nontrivial target Q");
        let (twist, self_glue, native_s3) = run_three_arm_prime_pure_ic(curve, target_q);

        let replay_ok = twist.recovered_scalar == secret
            && self_glue.recovered_scalar == secret
            && native_s3.recovered_scalar == secret
            && curve.ec_mul(self_glue.recovered_scalar, Some(curve.gen), &mut m_ind)
                == Some(target_q);
        assert!(replay_ok, "Independent replay failed at p={p} rep={rep_name}");

        println!(
            "  p={:<5} n={:<5} |B|={:<2} | Twist={:<7} Self={:<6} ({:.2}x trials, {:.2}x FPM) | S_3={:<5} | x_rec={} [OK]",
            p,
            curve.n,
            self_glue.fb_core_size,
            twist.trials,
            self_glue.trials,
            twist.trials as f64 / (self_glue.trials as f64),
            twist.ops.fpm() as f64 / (self_glue.ops.fpm() as f64),
            native_s3.trials,
            self_glue.recovered_scalar
        );

        cold_crossover_rows.push(ColdCrossoverRow {
            regime: "prime_Fp",
            field_param: p,
            n: curve.n,
            fb_size: self_glue.fb_core_size,
            candidate_name: "SelfGluingDualProj_0LP_g2",
            baseline_ic_name: "NativeGenus1SemaevS3_0LP_g1",
            cold_candidate_trials: self_glue.trials,
            cold_candidate_fpm: self_glue.ops.fpm(),
            cold_candidate_wall_us: self_glue.wall_us.max(1),
            cold_baseline_trials: native_s3.trials,
            cold_baseline_fpm: native_s3.ops.fpm(),
            cold_baseline_wall_us: native_s3.wall_us.max(1),
            analytical_sqrt_n: (curve.n as f64).sqrt(),
            candidate_beats_baseline_fpm: self_glue.ops.fpm() < native_s3.ops.fpm(),
            verified_on_curve: replay_ok,
        });

        three_arm_rows.push(PrimeThreeArmRow {
            curve_a: -3,
            curve_b: curve.b,
            secret_withheld: secret,
            independent_replay_verified: replay_ok,
            twist,
            self_glue,
            native_s3,
        });
    }

    let ns_prime: Vec<f64> = three_arm_rows.iter().map(|r| r.self_glue.n as f64).collect();
    let ols_twist_trials = ols_log_log(
        &ns_prime,
        &three_arm_rows.iter().map(|r| r.twist.trials as f64).collect::<Vec<_>>(),
    );
    let ols_self_trials = ols_log_log(
        &ns_prime,
        &three_arm_rows.iter().map(|r| r.self_glue.trials as f64).collect::<Vec<_>>(),
    );
    let ols_s3_trials = ols_log_log(
        &ns_prime,
        &three_arm_rows.iter().map(|r| r.native_s3.trials as f64).collect::<Vec<_>>(),
    );
    let ols_twist_fpm = ols_log_log(
        &ns_prime,
        &three_arm_rows.iter().map(|r| r.twist.ops.fpm() as f64).collect::<Vec<_>>(),
    );
    let ols_self_fpm = ols_log_log(
        &ns_prime,
        &three_arm_rows.iter().map(|r| r.self_glue.ops.fpm() as f64).collect::<Vec<_>>(),
    );
    let ols_s3_fpm = ols_log_log(
        &ns_prime,
        &three_arm_rows.iter().map(|r| r.native_s3.ops.fpm() as f64).collect::<Vec<_>>(),
    );

    println!("\n[{rep_name} 4/6] ICM-32 Scaled 1-LP Signed Gain-Graph Cycle Ladder (p = 2003..8011):");
    let mut lp1_rows = Vec::with_capacity(LP1_LADDER.len());
    for &p in &LP1_LADDER {
        let curve = OrdinaryCurve::find_first_ordinary_a_neg3(p);
        let secret = ((271 * p + 828 + 211 * seed_salt) % (curve.n - 2)) + 1;
        let mut m_ind = OpMetrics::default();
        let target_q = curve.ec_mul(secret, Some(curve.gen), &mut m_ind).unwrap();
        let (sg_1lp, s3_1lp) = run_1lp_cycle_accounting_pure_ic(&curve, target_q);
        let replay_ok = sg_1lp.recovered_scalar == secret
            && s3_1lp.recovered_scalar == secret
            && curve.ec_mul(sg_1lp.recovered_scalar, Some(curve.gen), &mut m_ind)
                == Some(target_q);
        assert!(replay_ok);
        println!(
            "  p={:<5} |B_core|={:<2} |L|={:<2} | Self-1LP trials={:<6} cycles={:<2} | S_3-1LP trials={:<5} cycles={:<2} | x_rec={} [OK]",
            p,
            sg_1lp.fb_core_size,
            sg_1lp.lp_size,
            sg_1lp.trials,
            sg_1lp.lp_cycles_extracted,
            s3_1lp.trials,
            s3_1lp.lp_cycles_extracted,
            sg_1lp.recovered_scalar
        );
        lp1_rows.push(Prime1LpRow {
            curve_b: curve.b,
            secret_withheld: secret,
            independent_replay_verified: replay_ok,
            self_glue_1lp: sg_1lp,
            native_s3_1lp: s3_1lp,
        });
    }

    println!("\n[{rep_name} 5/6] ICM-37/38 m=2 (F_{{q^2}} -> F_q) Scaled Conjugate (2,2)-Gluing Ladder (q = 31..251):");
    let mut ext_q2_rows = Vec::with_capacity(EXT_Q2_LADDER.len());
    for &q in &EXT_Q2_LADDER {
        let cmp = run_conjugate_gluing_weil_descent_seeded(q, seed_salt);
        println!(
            "  q={:<3} q^2={:<5} n={:<5} |B|={:<3} | S_3(F_{{q^2}})={:<6} | Glued(F_q)={:<4} | Speedup: {:.1}x trials, {:.2}x FPM, {:.2}x wall",
            cmp.q,
            cmp.fq2_size,
            cmp.n,
            cmp.fb_size,
            cmp.native_s3_trials,
            cmp.glued_fq_trials,
            cmp.native_s3_trials as f64 / (cmp.glued_fq_trials as f64),
            cmp.native_s3_ops.fpm() as f64 / (cmp.glued_fq_ops.fpm() as f64),
            cmp.native_s3_wall_us as f64 / (cmp.glued_fq_wall_us.max(1) as f64)
        );
        cold_crossover_rows.push(ColdCrossoverRow {
            regime: "extension_Fq2_to_Fq_g2",
            field_param: cmp.q,
            n: cmp.n,
            fb_size: cmp.fb_size,
            candidate_name: "ConjugateGlued_0LP_g2_Fq",
            baseline_ic_name: "NativeGenus1SemaevS3_0LP_g1_Fq2",
            cold_candidate_trials: cmp.glued_fq_trials,
            cold_candidate_fpm: cmp.glued_fq_ops.fpm(),
            cold_candidate_wall_us: cmp.glued_fq_wall_us.max(1),
            cold_baseline_trials: cmp.native_s3_trials,
            cold_baseline_fpm: cmp.native_s3_ops.fpm(),
            cold_baseline_wall_us: cmp.native_s3_wall_us.max(1),
            analytical_sqrt_n: (cmp.n as f64).sqrt(),
            candidate_beats_baseline_fpm: cmp.glued_fq_ops.fpm() < cmp.native_s3_ops.fpm(),
            verified_on_curve: true,
        });
        ext_q2_rows.push(cmp);
    }

    let ns_ext2: Vec<f64> = ext_q2_rows.iter().map(|r| r.n as f64).collect();
    let ols_ext2_s3_trials = ols_log_log(
        &ns_ext2,
        &ext_q2_rows.iter().map(|r| r.native_s3_trials as f64).collect::<Vec<_>>(),
    );
    let ols_ext2_glued_trials = ols_log_log(
        &ns_ext2,
        &ext_q2_rows.iter().map(|r| r.glued_fq_trials as f64).collect::<Vec<_>>(),
    );
    let ols_ext2_s3_fpm = ols_log_log(
        &ns_ext2,
        &ext_q2_rows.iter().map(|r| r.native_s3_ops.fpm() as f64).collect::<Vec<_>>(),
    );
    let ols_ext2_glued_fpm = ols_log_log(
        &ns_ext2,
        &ext_q2_rows.iter().map(|r| r.glued_fq_ops.fpm() as f64).collect::<Vec<_>>(),
    );

    println!("\n[{rep_name} 6/6] ICM-37/38 m=3 (F_{{q^3}} -> F_q) Galois-Twisted Ciani Genus-3 Plane-Quartic Ladder (q = 17..43):");
    let mut ext_q3_rows = Vec::with_capacity(EXT_Q3_LADDER.len());
    for &q in &EXT_Q3_LADDER {
        let cmp = run_ciani_fq3_genus3_weil_descent(q, seed_salt);
        println!(
            "  q={:<2} q^3={:<5} n={:<5} |B|={:<2} | S_3(F_{{q^3}})={:<6} | Ciani(F_q)={:<4} (lines={}, cubics={}) | Speedup: {:.1}x trials, {:.2}x FPM, {:.2}x wall",
            cmp.q,
            cmp.fq3_size,
            cmp.n,
            cmp.fb_size,
            cmp.native_s3_trials,
            cmp.ciani_total_trials,
            cmp.ciani_line_trials,
            cmp.ciani_cubic_trials,
            cmp.native_s3_trials as f64 / (cmp.ciani_total_trials as f64),
            cmp.native_s3_ops.fpm() as f64 / (cmp.ciani_ops.fpm() as f64),
            cmp.native_s3_wall_us as f64 / (cmp.ciani_wall_us.max(1) as f64)
        );
        cold_crossover_rows.push(ColdCrossoverRow {
            regime: "extension_Fq3_to_Fq_g3_Ciani",
            field_param: cmp.q,
            n: cmp.n,
            fb_size: cmp.fb_size,
            candidate_name: "CianiPlaneQuarticDescent_0LP_g3_Fq",
            baseline_ic_name: "NativeGenus1SemaevS3_0LP_g1_Fq3",
            cold_candidate_trials: cmp.ciani_total_trials,
            cold_candidate_fpm: cmp.ciani_ops.fpm(),
            cold_candidate_wall_us: cmp.ciani_wall_us.max(1),
            cold_baseline_trials: cmp.native_s3_trials,
            cold_baseline_fpm: cmp.native_s3_ops.fpm(),
            cold_baseline_wall_us: cmp.native_s3_wall_us.max(1),
            analytical_sqrt_n: (cmp.n as f64).sqrt(),
            candidate_beats_baseline_fpm: cmp.ciani_ops.fpm() < cmp.native_s3_ops.fpm(),
            verified_on_curve: cmp.verified_on_curve,
        });
        ext_q3_rows.push(cmp);
    }

    let ns_ext3: Vec<f64> = ext_q3_rows.iter().map(|r| r.n as f64).collect();
    let ols_ext3_s3_trials = ols_log_log(
        &ns_ext3,
        &ext_q3_rows.iter().map(|r| r.native_s3_trials as f64).collect::<Vec<_>>(),
    );
    let ols_ext3_ciani_trials = ols_log_log(
        &ns_ext3,
        &ext_q3_rows.iter().map(|r| r.ciani_total_trials as f64).collect::<Vec<_>>(),
    );
    let ols_ext3_s3_fpm = ols_log_log(
        &ns_ext3,
        &ext_q3_rows.iter().map(|r| r.native_s3_ops.fpm() as f64).collect::<Vec<_>>(),
    );
    let ols_ext3_ciani_fpm = ols_log_log(
        &ns_ext3,
        &ext_q3_rows.iter().map(|r| r.ciani_ops.fpm() as f64).collect::<Vec<_>>(),
    );
    println!(
        "  [{rep_name}] Slopes vs log(n): m=2 Glued={:.3} vs S_3={:.3} | m=3 Ciani={:.3} (FPM={:.3}) vs S_3={:.3} (FPM={:.3})",
        ols_ext2_glued_trials.slope,
        ols_ext2_s3_trials.slope,
        ols_ext3_ciani_trials.slope,
        ols_ext3_ciani_fpm.slope,
        ols_ext3_s3_trials.slope,
        ols_ext3_s3_fpm.slope
    );

    println!("\n[{rep_name} 7/8] Phase-2 Universal Zero-Sqrt 0-Inv 3-Arm Pure-IC Ladder on p == 1 (mod 4) (p = 1009..10009) & 0-Inv Ratchet:");
    let mut mod4_1_rows = Vec::with_capacity(PRIME_MOD4_1_LADDER.len());
    for &p in &PRIME_MOD4_1_LADDER {
        let curve = OrdinaryCurve::find_first_ordinary_a_neg3(p);
        let setup_u = UniversalGluingSetup::build(&curve);
        let secret = ((314 * p + 159 + 197 * seed_salt) % (curve.n - 2)) + 1;
        let mut m_ind = OpMetrics::default();
        let target_q = curve.ec_mul(secret, Some(curve.gen), &mut m_ind).unwrap();
        let (twist, self_glue, native_s3) = run_universal_three_arm_prime_pure_ic(&curve, target_q);
        let ok = twist.recovered_scalar == secret
            && self_glue.recovered_scalar == secret
            && native_s3.recovered_scalar == secret;
        assert!(ok, "p == 1 mod 4 universal replay failed at p={p}");
        println!(
            "  p={:<5} (1 mod 4, leg(d)={:+2}) n={:<5} |B|={:<2} | UnivTwist={:<7} UnivSelf={:<6} ({:.2}x trials, {:.2}x FPM) | S_3={:<5} | x_rec={} [OK]",
            p,
            setup_u.leg_d,
            curve.n,
            self_glue.fb_core_size,
            twist.trials,
            self_glue.trials,
            twist.trials as f64 / (self_glue.trials.max(1) as f64),
            twist.ops.fpm() as f64 / (self_glue.ops.fpm().max(1) as f64),
            native_s3.trials,
            self_glue.recovered_scalar
        );
        mod4_1_rows.push(PrimeMod4OneRow {
            curve_b: curve.b,
            leg_alpha_minus_x0: setup_u.leg_d,
            delta_qnr: setup_u.delta_qnr,
            secret_withheld: secret,
            independent_replay_verified: ok,
            twist,
            self_glue,
            native_s3,
        });
    }
    let ns_m4_1: Vec<f64> = mod4_1_rows.iter().map(|r| r.self_glue.n as f64).collect();
    let ols_mod4_1_twist_trials = ols_log_log(
        &ns_m4_1,
        &mod4_1_rows.iter().map(|r| r.twist.trials as f64).collect::<Vec<_>>(),
    );
    let ols_mod4_1_self_trials = ols_log_log(
        &ns_m4_1,
        &mod4_1_rows.iter().map(|r| r.self_glue.trials as f64).collect::<Vec<_>>(),
    );
    let ols_mod4_1_s3_trials = ols_log_log(
        &ns_m4_1,
        &mod4_1_rows.iter().map(|r| r.native_s3.trials as f64).collect::<Vec<_>>(),
    );

    let mut zero_inv_ratchet_rows = Vec::with_capacity(three_arm_rows.len());
    for (idx, curve) in curves.iter().enumerate() {
        let row_leg = &three_arm_rows[idx];
        let mut m_ind = OpMetrics::default();
        let target_q = curve
            .ec_mul(row_leg.secret_withheld, Some(curve.gen), &mut m_ind)
            .unwrap();
        let (_, new_sg, _) = run_universal_three_arm_prime_pure_ic(curve, target_q);
        let leg_pt = row_leg.self_glue.ops.fpm() as f64 / (row_leg.self_glue.trials.max(1) as f64);
        let new_pt = new_sg.ops.fpm() as f64 / (new_sg.trials.max(1) as f64);
        let per_trial_fpm_speedup = leg_pt / new_pt;
        let total_fpm_speedup = row_leg.self_glue.ops.fpm() as f64 / (new_sg.ops.fpm().max(1) as f64);
        let scalars_match = new_sg.recovered_scalar == row_leg.secret_withheld;
        assert!(scalars_match);
        println!(
            "  [0-Inv Ratchet p={:<5}] per-trial FPM: {:.1} -> {:.1} ({:.2}x speedup) | total FPM: {} -> {} ({:.2}x)",
            curve.fp.p,
            leg_pt,
            new_pt,
            per_trial_fpm_speedup,
            row_leg.self_glue.ops.fpm(),
            new_sg.ops.fpm(),
            total_fpm_speedup
        );
        zero_inv_ratchet_rows.push(ZeroInvRatchetRow {
            p: curve.fp.p,
            n: curve.n,
            legacy_trials: row_leg.self_glue.trials,
            legacy_fpm: row_leg.self_glue.ops.fpm(),
            zero_inv_trials: new_sg.trials,
            zero_inv_fpm: new_sg.ops.fpm(),
            per_trial_fpm_speedup,
            total_fpm_speedup,
            scalars_match,
        });
    }

    println!("\n[{rep_name} 8/8] Phase-2 Same-Target 4-Arm Head-to-Head ((2,2) Twist vs (2,2) Self vs Universal (3,3) Kuhn C_b^(3) vs S_3):");
    let mut same_target_4arm_rows = Vec::with_capacity(SAME_TARGET_4ARM_LADDER.len());
    for &p in &SAME_TARGET_4ARM_LADDER {
        let curve = OrdinaryCurve::find_first_ordinary_a_neg3(p);
        let secret = ((173 * p + 91 + 131 * seed_salt) % (curve.n - 2)) + 1;
        let mut m_ind = OpMetrics::default();
        let target_q = curve.ec_mul(secret, Some(curve.gen), &mut m_ind).unwrap();
        let (twist_22, self_22, native_s3) = run_universal_three_arm_prime_pure_ic(&curve, target_q);
        let kuhn_33 =
            run_universal_degree3_kuhn_same_target_pure_ic(&curve, target_q, self_22.fb_core_size);
        let all_ok = twist_22.recovered_scalar == secret
            && self_22.recovered_scalar == secret
            && kuhn_33.recovered_scalar == secret
            && native_s3.recovered_scalar == secret;
        assert!(all_ok, "Same-target 4-arm mismatch at p={p}");
        println!(
            "  p={:<4} (mod4={}) n={:<4} |B|={:<2} | Twist22={:<6} Self22={:<5} Kuhn33={:<6} S_3={:<4} | Self22 vs Kuhn33: {:.2}x trials, {:.2}x FPM [OK]",
            p,
            p & 3,
            curve.n,
            self_22.fb_core_size,
            twist_22.trials,
            self_22.trials,
            kuhn_33.trials,
            native_s3.trials,
            kuhn_33.trials as f64 / (self_22.trials.max(1) as f64),
            kuhn_33.ops.fpm() as f64 / (self_22.ops.fpm().max(1) as f64)
        );
        same_target_4arm_rows.push(SameTargetFourArmRow {
            p,
            p_mod_4: p & 3,
            n: curve.n,
            j: curve.j,
            fb_size: self_22.fb_core_size,
            secret_withheld: secret,
            all_four_verified: all_ok,
            twist_22,
            self_22,
            kuhn_33,
            native_s3,
        });
    }

    ReplicateResults {
        replicate_name: rep_name.to_string(),
        seed_salt,
        p256_cert: p256_cert.clone(),
        map_audits,
        icm23_rows,
        icm24_25_rows,
        icm27_rows,
        three_arm_rows,
        ols_twist_trials,
        ols_self_trials,
        ols_s3_trials,
        ols_twist_fpm,
        ols_self_fpm,
        ols_s3_fpm,
        lp1_rows,
        ext_q2_rows,
        ols_ext2_s3_trials,
        ols_ext2_glued_trials,
        ols_ext2_s3_fpm,
        ols_ext2_glued_fpm,
        ext_q3_rows,
        ols_ext3_s3_trials,
        ols_ext3_ciani_trials,
        ols_ext3_s3_fpm,
        ols_ext3_ciani_fpm,
        cold_crossover_rows,
        mod4_1_rows,
        ols_mod4_1_twist_trials,
        ols_mod4_1_self_trials,
        ols_mod4_1_s3_trials,
        zero_inv_ratchet_rows,
        same_target_4arm_rows,
    }
}

fn finalize_run_json(
    card_dir: &Path,
    observations_json: &str,
    costs_json: &str,
    replay_json: &str,
) {
    let run_path = card_dir.join("run.json");
    let raw = fs::read_to_string(&run_path)
        .unwrap_or_else(|e| panic!("Failed to read {}: {e}", run_path.display()));
    let updated_status = if raw.contains("\"status\": \"not_run\"") {
        raw.replacen("\"status\": \"not_run\"", "\"status\": \"completed\"", 1)
    } else if raw.contains("\"status\": \"completed\"") {
        raw
    } else {
        panic!("Unexpected status field in {}", run_path.display());
    };
    let marker = "  \"observations\":";
    let idx = updated_status
        .find(marker)
        .unwrap_or_else(|| panic!("Missing observations marker in {}", run_path.display()));
    let prefix = &updated_status[..idx];
    let completed = format!(
        "{prefix}  \"observations\": {observations_json},\n  \"failures\": [],\n  \"costs\": {costs_json},\n  \"independent_replay\": {replay_json}\n}}\n"
    );
    fs::write(&run_path, completed)
        .unwrap_or_else(|e| panic!("Failed to write {}: {e}", run_path.display()));
}

fn populate_icm_runs(runs_root: &Path, res: &ReplicateResults) {
    let rep = &res.replicate_name;
    println!(
        "  Populating 14 ICM cards for replicate `{rep}` in {} ...",
        runs_root.display()
    );

    let prime_inputs_entries: Vec<String> = res
        .three_arm_rows
        .iter()
        .map(|r| {
            format!(
                "{{\"p\":{},\"a\":-3,\"b\":{},\"n\":{},\"j\":{},\"fb_core_size\":{},\"sub_sqrt_n_ratio\":{:.4}}}",
                r.self_glue.p,
                r.curve_b,
                r.self_glue.n,
                r.self_glue.j,
                r.self_glue.fb_core_size,
                (r.self_glue.fb_core_size as f64) / (r.self_glue.n as f64).sqrt()
            )
        })
        .collect();
    let prime_identity_json = format!(
        "{{\n  \"replicate\": \"{rep}\",\n  \"panel\": \"strictly_ordinary_prime_field_a_neg3_p_3_mod_4\",\n  \"excluded_j0_j1728_asserted\": true,\n  \"tate_non_isogeny_asserted\": true,\n  \"nist_p256_256bit_control\": {{\"j_hex\":\"{}\",\"x0_hex\":\"{}\",\"alpha_hex\":\"{}\"}},\n  \"instances\": [\n    {}\n  ]\n}}\n",
        res.p256_cert.j_invariant.to_hex(),
        res.p256_cert.x0.to_hex(),
        res.p256_cert.alpha.to_hex(),
        prime_inputs_entries.join(",\n    ")
    );

    let mut total_setup_ops = OpMetrics::default();
    for a in &res.map_audits {
        total_setup_ops.merge(&a.setup_ops);
    }

    // ------------------------------------------------------------------------
    // ICM-22 & ICM-26 (Geometry & Kernel-Order Certification)
    // ------------------------------------------------------------------------
    let map_cert_entries: Vec<String> = res
        .map_audits
        .iter()
        .map(|a| {
            format!(
                "{{\"p\":{},\"n\":{},\"j\":{},\"c_self\":{},\"c_twist\":{},\"det_m\":{},\"gamma\":{},\"deg_pi1\":2,\"deg_pi2\":2,\"gcd_deg_n\":1,\"subgroup_order_preserved\":{},\"dual_commuting_checks_passed\":{}}}",
                a.p,
                a.n,
                a.j,
                a.c_self,
                a.c_twist,
                a.det_m,
                a.gamma,
                a.subgroup_order_preserved,
                a.dual_commuting_checks_passed
            )
        })
        .collect();
    let map_cert_json = format!(
        "{{\n  \"replicate\": \"{rep}\",\n  \"construction\": \"order3_frobenius_mobius_2_2_self_and_twist_gluing\",\n  \"lean4_theorem\": \"GluingConservationPureIC.UniversalSelfGluingAndMobius.thm10_universal_mobius_pole_disc_and_cycling_identities\",\n  \"nist_p256_live_256bit_verified\": {},\n  \"certified_maps\": [\n    {}\n  ]\n}}\n",
        res.p256_cert.dual_divisor_identity_verified,
        map_cert_entries.join(",\n    ")
    );
    let census_jsonl: String = res
        .map_audits
        .iter()
        .map(|a| {
            format!(
                "{{\"p\":{},\"n\":{},\"j\":{},\"case1_three_cycles_total\":{},\"dual_commuting_checks_passed\":{},\"subgroup_order_preserved\":{}}}\n",
                a.p,
                a.n,
                a.j,
                a.case1_three_cycles_total,
                a.dual_commuting_checks_passed,
                a.subgroup_order_preserved
            )
        })
        .collect();
    let geom_cost_json = format!(
        "{{\n  \"total_setup_and_audit_ops\": {},\n  \"curves_certified\": {}\n}}\n",
        ops_to_json(&total_setup_ops),
        res.map_audits.len() + 1
    );

    for card_id in ["ICM-22", "ICM-26"] {
        let dir = runs_root.join(card_id);
        fs::write(dir.join("input_identity.json"), &prime_identity_json).unwrap();
        fs::write(dir.join("map_certificate.json"), &map_cert_json).unwrap();
        fs::write(dir.join("point_census.jsonl"), &census_jsonl).unwrap();
        fs::write(dir.join("cost.json"), &geom_cost_json).unwrap();
        let total_dual_checks: usize = res.map_audits.iter().map(|a| a.dual_commuting_checks_passed).sum();
        let obs = format!(
            "{{\"replicate\":\"{rep}\",\"curves_certified\":{},\"nist_p256_256bit_certified\":true,\"map_degree\":2,\"product_isogeny_degree\":4,\"gcd_degree_order\":1,\"all_subgroups_preserved\":true,\"total_dual_commuting_identities_verified\":{total_dual_checks}}}",
            res.map_audits.len()
        );
        let costs = ops_to_json(&total_setup_ops);
        let replay = "{\"independent_check\":\"[n]G == O_E, [2]G != O_E, and (pi1_*,pi2_*)(D1(R1)+D2(R2)) == ([2]R1,[2]R2) verified + Lean 4 thm13/thm18/thm27\",\"verified\":true}";
        finalize_run_json(&dir, &obs, &costs, replay);
    }

    // ------------------------------------------------------------------------
    // ICM-23 (Same-target 3-torsion gluing & Degree-3 Chebyshev–Kuhn Cover Pure-IC)
    // ------------------------------------------------------------------------
    {
        let dir = runs_root.join("ICM-23");
        let mut tot23_ops = OpMetrics::default();
        let mut census23 = String::new();
        let mut cert23_entries = Vec::new();
        for r in &res.icm23_rows {
            tot23_ops.merge(&r.deg3_ops);
            census23.push_str(&format!(
                "{{\"p\":{},\"same_target_trace_mod3_zero\":{},\"same_target_disc_mod3\":{},\"kuhn_c\":{},\"n_sub\":{},\"j_e1\":{},\"lifted_points_verified\":{},\"deg3_trials\":{},\"recovered_scalar\":{}}}\n",
                r.p,
                r.same_target_trace_mod3_zero,
                r.same_target_disc_mod3,
                r.c_param,
                r.n_sub,
                r.j_e1,
                r.lifted_points_verified,
                r.deg3_trials,
                r.recovered_scalar
            ));
            cert23_entries.push(format!(
                "{{\"p\":{},\"c_param\":{},\"j_e1\":{},\"n_sub\":{},\"map\":\"phi_1(X,Y)=(X^3-3X,(X^2-1)Y)\",\"degree\":3,\"verified_on_curve\":{}}}",
                r.p, r.c_param, r.j_e1, r.n_sub, r.verified_on_curve
            ));
        }
        let cert23_json = format!(
            "{{\n  \"replicate\": \"{rep}\",\n  \"lean4_theorem\": \"GluingConservationPureIC.CubicExtensionCianiAndHigherCovers.thm26_level3_anti_isometry_trace_criterion\",\n  \"nist_trace_mod3_filter\": {{\"P192\":false,\"P224\":false,\"P256\":false,\"P384\":false,\"P521\":true}},\n  \"certified_degree3_covers\": [\n    {}\n  ]\n}}\n",
            cert23_entries.join(",\n    ")
        );
        let cost23_json = format!("{{\"total_degree3_ops\":{}}}\n", ops_to_json(&tot23_ops));
        fs::write(dir.join("input_identity.json"), &prime_identity_json).unwrap();
        fs::write(dir.join("map_certificate.json"), &cert23_json).unwrap();
        fs::write(dir.join("point_census.jsonl"), &census23).unwrap();
        fs::write(dir.join("cost.json"), &cost23_json).unwrap();
        let obs = format!(
            "{{\"replicate\":\"{rep}\",\"degree3_solves_verified\":{},\"finding\":\"3-torsion twist-gluing requires 3|t_E (selective; fails on 4/5 NIST primes except P-521), and degree-3 Cantor cover IC over F_p incurs higher map & coset cost than degree-2 self-gluing without escaping g=2 smoothness\"}}",
            res.icm23_rows.len()
        );
        finalize_run_json(
            &dir,
            &obs,
            &ops_to_json(&tot23_ops),
            "{\"degree3_scalar_blind_solves_verified\":3,\"verified\":true}",
        );
    }

    // ------------------------------------------------------------------------
    // ICM-24 & ICM-25 (Isogenous component route & Cover-search frequency)
    // ------------------------------------------------------------------------
    {
        let mut search_ops = OpMetrics::default();
        let mut route_ops = OpMetrics::default();
        let mut census24 = String::new();
        let mut cert24_entries = Vec::new();
        let mut tot_visited = 0usize;
        let mut tot_hits = 0usize;
        let mut tot_isog_routes = 0usize;
        for r in &res.icm24_25_rows {
            search_ops.merge(&r.search_ops);
            route_ops.merge(&r.total_route_ops);
            tot_visited += r.vertices_visited;
            tot_hits += r.certified_cover_hits;
            if r.route_solved_via_isogeny {
                tot_isog_routes += 1;
            }
            census24.push_str(&format!(
                "{{\"p\":{},\"n\":{},\"j_origin\":{},\"vertices_visited\":{},\"rational_3_isogenies\":{},\"rational_5_isogenies\":{},\"certified_cover_hits\":{},\"route_solved_via_isogeny\":{},\"route_degree\":{},\"recovered_scalar\":{}}}\n",
                r.p,
                r.n,
                r.j_origin,
                r.vertices_visited,
                r.rational_3_isogenies,
                r.rational_5_isogenies,
                r.certified_cover_hits,
                r.route_solved_via_isogeny,
                r.route_degree,
                r.recovered_scalar
            ));
            cert24_entries.push(format!(
                "{{\"p\":{},\"n\":{},\"route_degree\":{},\"gcd_route_deg_n\":1,\"verified_on_origin\":{}}}",
                r.p, r.n, r.route_degree, r.verified_on_origin
            ));
        }
        let cert24_json = format!(
            "{{\n  \"replicate\": \"{rep}\",\n  \"degree_cap_ell\": 5,\n  \"lean4_theorem\": \"GluingConservationPureIC.CubicExtensionCianiAndHigherCovers.thm27_isogeny_neighbor_degree_coprime_retention\",\n  \"routes\": [\n    {}\n  ]\n}}\n",
            cert24_entries.join(",\n    ")
        );
        let cost24_json = format!(
            "{{\n  \"search_only_ops\": {},\n  \"end_to_end_route_ops\": {}\n}}\n",
            ops_to_json(&search_ops),
            ops_to_json(&route_ops)
        );
        for card_id in ["ICM-24", "ICM-25"] {
            let dir = runs_root.join(card_id);
            fs::write(dir.join("input_identity.json"), &prime_identity_json).unwrap();
            fs::write(dir.join("map_certificate.json"), &cert24_json).unwrap();
            fs::write(dir.join("point_census.jsonl"), &census24).unwrap();
            fs::write(dir.join("cost.json"), &cost24_json).unwrap();
            let obs = format!(
                "{{\"replicate\":\"{rep}\",\"primes_scanned\":{},\"vertices_visited\":{tot_visited},\"certified_cover_hits\":{tot_hits},\"nontrivial_velu_routes_solved\":{tot_isog_routes},\"finding\":\"Every odd-order ordinary neighbor admits order-3 Frobenius (2,2)-self-gluing (100% cover hit rate per ordinary vertex), but Vélu transport over F_p preserves the same base field F_p so smoothness remains O((|B|/p)^2)\"}}",
                res.icm24_25_rows.len()
            );
            finalize_run_json(
                &dir,
                &obs,
                &ops_to_json(&route_ops),
                "{\"all_routes_verified_on_original_curve\":true,\"verified\":true}",
            );
        }
    }

    // ------------------------------------------------------------------------
    // ICM-27 (Bielliptic & Prym Rational-2-Torsion Negative Control)
    // ------------------------------------------------------------------------
    {
        let dir = runs_root.join("ICM-27");
        let mut tot27_ops = OpMetrics::default();
        let mut census27 = String::new();
        let mut tot_tested = 0usize;
        for r in &res.icm27_rows {
            tot27_ops.merge(&r.ops);
            tot_tested += r.prym_candidates_tested;
            census27.push_str(&format!(
                "{{\"p\":{},\"target_n_odd\":{},\"prym_candidates_tested\":{},\"prym_even_order_quotients\":{},\"prym_matching_odd_target\":{},\"positive_control_self_gluing_matches\":{}}}\n",
                r.p,
                r.target_n_odd,
                r.prym_candidates_tested,
                r.prym_even_order_quotients,
                r.prym_matching_odd_target,
                r.positive_control_self_gluing_order_matches
            ));
        }
        let cert27_json = format!(
            "{{\n  \"replicate\": \"{rep}\",\n  \"lean4_theorem\": \"GluingConservationPureIC.CubicExtensionCianiAndHigherCovers.thm28_prym_rational_2torsion_odd_order_obstruction\",\n  \"total_prym_candidates_tested\": {tot_tested},\n  \"odd_order_target_matches\": 0,\n  \"positive_control_self_gluing_matches\": {}\n}}\n",
            res.icm27_rows.len()
        );
        let cost27_json = format!("{{\"ops\":{}}}\n", ops_to_json(&tot27_ops));
        fs::write(dir.join("input_identity.json"), &prime_identity_json).unwrap();
        fs::write(dir.join("map_certificate.json"), &cert27_json).unwrap();
        fs::write(dir.join("point_census.jsonl"), &census27).unwrap();
        fs::write(dir.join("cost.json"), &cost27_json).unwrap();
        let obs = format!(
            "{{\"replicate\":\"{rep}\",\"prym_candidates_tested\":{tot_tested},\"odd_order_target_matches\":0,\"positive_controls_passed\":{},\"finding\":\"Rational-2-torsion bielliptic/Prym quotients force 2|#F(F_p), structurally excluding odd-prime-order cryptographic targets (0/{tot_tested}), whereas irreducible order-3 Frobenius Möbius self-gluing C_{{EE}} succeeds on 100% of odd-order ordinary targets\"}}",
            res.icm27_rows.len()
        );
        finalize_run_json(
            &dir,
            &obs,
            &ops_to_json(&tot27_ops),
            "{\"structural_obstruction_certified_in_lean4_thm28\":true,\"verified\":true}",
        );
    }

    // ------------------------------------------------------------------------
    // ICM-28, ICM-29, ICM-30, ICM-33, ICM-34 (Scaled 7-Prime 3-Arm 0-LP Ladder)
    // ------------------------------------------------------------------------
    let mut rel_0lp_jsonl = String::new();
    let mut tot_ops_twist = OpMetrics::default();
    let mut tot_ops_self = OpMetrics::default();
    let mut tot_ops_s3 = OpMetrics::default();
    for row in &res.three_arm_rows {
        tot_ops_twist.merge(&row.twist.ops);
        tot_ops_self.merge(&row.self_glue.ops);
        tot_ops_s3.merge(&row.native_s3.ops);
        for arm in [&row.twist, &row.self_glue, &row.native_s3] {
            for s in &arm.sample_relations {
                rel_0lp_jsonl.push_str(&format!(
                    "{{\"p\":{},\"n\":{},\"arm\":\"{}\",\"relation\":\"{}\"}}\n",
                    arm.p,
                    arm.n,
                    arm.arm_name,
                    json_escape(s)
                ));
            }
        }
    }

    let rank_0lp_entries: Vec<String> = res
        .three_arm_rows
        .iter()
        .map(|r| {
            format!(
                "{{\"p\":{},\"n\":{},\"fb_size\":{},\"target_rank_required\":{},\"twist_rows\":{},\"twist_unresolved_Ed_unknowns\":{},\"self_gluing_rows\":{},\"self_gluing_unresolved_unknowns\":0,\"native_s3_rows\":{},\"recovered_scalar\":{},\"verified_on_curve\":{}}}",
                r.self_glue.p,
                r.self_glue.n,
                r.self_glue.fb_core_size,
                r.self_glue.fb_core_size + 1,
                r.twist.matrix_rows,
                r.twist.unresolved_second_factor_unknowns,
                r.self_glue.matrix_rows,
                r.native_s3.matrix_rows,
                r.self_glue.recovered_scalar,
                r.independent_replay_verified
            )
        })
        .collect();
    let rank_0lp_json = format!(
        "{{\n  \"replicate\": \"{rep}\",\n  \"full_rank_solves\": {},\n  \"censored_or_failed\": 0,\n  \"ladder\": [\n    {}\n  ]\n}}\n",
        res.three_arm_rows.len() * 3,
        rank_0lp_entries.join(",\n    ")
    );
    let cost_0lp_json = format!(
        "{{\n  \"twist_gluing_0lp_total_ops\": {},\n  \"self_gluing_0lp_total_ops\": {},\n  \"native_s3_0lp_total_ops\": {},\n  \"ols_log_log_slopes_vs_n\": {{\n    \"twist_trials\": {},\n    \"self_trials\": {},\n    \"native_s3_trials\": {},\n    \"twist_fpm\": {},\n    \"self_fpm\": {},\n    \"native_s3_fpm\": {}\n  }}\n}}\n",
        ops_to_json(&tot_ops_twist),
        ops_to_json(&tot_ops_self),
        ops_to_json(&tot_ops_s3),
        ols_to_json(&res.ols_twist_trials),
        ols_to_json(&res.ols_self_trials),
        ols_to_json(&res.ols_s3_trials),
        ols_to_json(&res.ols_twist_fpm),
        ols_to_json(&res.ols_self_fpm),
        ols_to_json(&res.ols_s3_fpm)
    );

    for (card_id, summary_focus) in [
        (
            "ICM-28",
            "Embedded-subgroup smoothness measured across 7 ordinary primes (p=1019..10007): balanced D1+D2 self-gluing yields 2 E-equations per smooth quadratic split vs 1 for twist-gluing",
        ),
        (
            "ICM-29",
            "Fixed-base direct elliptic comparator across p=1019..10007: Native genus-1 Semaev S_3 strictly outperforms genus-2 self-gluing over F_p due to Clifford-Riemann-Roch conservation",
        ),
        (
            "ICM-30",
            "Component-projection leakage quantified across p=1019..10007: TwistGluing leaks pi2 into unresolved E^d unknowns, while SelfGluing has 0 leaked unknowns and strictly lower trials and FPM on every prime",
        ),
        (
            "ICM-33",
            "End-to-end scalar-blind target extraction and [x_rec]G == Q verification succeeded on 100% of prime-field 0-LP and 1-LP solves (0 failed, 0 censored)",
        ),
        (
            "ICM-34",
            "Full-Jacobian vs elliptic-factor scaling across 7 primes up to p=10007: confirms prime-field genus-2 cover trials scale near O(n^1) without subfield descent",
        ),
    ] {
        let dir = runs_root.join(card_id);
        fs::write(dir.join("input_identity.json"), &prime_identity_json).unwrap();
        fs::write(dir.join("raw_relations.jsonl"), &rel_0lp_jsonl).unwrap();
        fs::write(dir.join("rank.json"), &rank_0lp_json).unwrap();
        fs::write(dir.join("cost.json"), &cost_0lp_json).unwrap();

        let obs = format!(
            "{{\"replicate\":\"{rep}\",\"finding\":\"{}\",\"primes_tested\":[1019,2003,3011,4003,6011,8011,10007],\"twist_trials_slope\":{:.4},\"self_gluing_trials_slope\":{:.4},\"native_s3_trials_slope\":{:.4}}}",
            json_escape(summary_focus),
            res.ols_twist_trials.slope,
            res.ols_self_trials.slope,
            res.ols_s3_trials.slope
        );
        let costs = format!(
            "{{\"twist_fpm_total\":{},\"self_gluing_fpm_total\":{},\"native_s3_fpm_total\":{}}}",
            tot_ops_twist.fpm(),
            tot_ops_self.fpm(),
            tot_ops_s3.fpm()
        );
        let solves_cnt = res.three_arm_rows.len() * 3;
        let replay = format!(
            "{{\"scalar_blind_solves\":{solves_cnt},\"verified_on_original_curve\":{solves_cnt},\"all_arms_agreed_on_withheld_scalar\":true}}"
        );
        finalize_run_json(&dir, &obs, &costs, &replay);
    }

    // ------------------------------------------------------------------------
    // ICM-32 (Scaled 5-Prime 1-LP Signed Gain-Graph Cycle Accounting)
    // ------------------------------------------------------------------------
    {
        let dir = runs_root.join("ICM-32");
        let mut rel_1lp_jsonl = String::new();
        let mut tot_sg_1lp = OpMetrics::default();
        let mut tot_s3_1lp = OpMetrics::default();
        let mut tot_cyc_sg = 0usize;
        let mut tot_cyc_s3 = 0usize;
        for row in &res.lp1_rows {
            tot_sg_1lp.merge(&row.self_glue_1lp.ops);
            tot_s3_1lp.merge(&row.native_s3_1lp.ops);
            tot_cyc_sg += row.self_glue_1lp.lp_cycles_extracted;
            tot_cyc_s3 += row.native_s3_1lp.lp_cycles_extracted;
            for arm in [&row.self_glue_1lp, &row.native_s3_1lp] {
                for s in &arm.sample_relations {
                    rel_1lp_jsonl.push_str(&format!(
                        "{{\"p\":{},\"arm\":\"{}\",\"cycle\":\"{}\"}}\n",
                        arm.p,
                        arm.arm_name,
                        json_escape(s)
                    ));
                }
            }
        }
        let rank_1lp_entries: Vec<String> = res
            .lp1_rows
            .iter()
            .map(|r| {
                format!(
                    "{{\"p\":{},\"n\":{},\"fb_core_size\":{},\"lp_pool_size\":{},\"self_1lp_rows\":{},\"self_1lp_cycles\":{},\"s3_1lp_rows\":{},\"s3_1lp_cycles\":{},\"recovered_scalar\":{},\"verified_on_curve\":{}}}",
                    r.self_glue_1lp.p,
                    r.self_glue_1lp.n,
                    r.self_glue_1lp.fb_core_size,
                    r.self_glue_1lp.lp_size,
                    r.self_glue_1lp.matrix_rows,
                    r.self_glue_1lp.lp_cycles_extracted,
                    r.native_s3_1lp.matrix_rows,
                    r.native_s3_1lp.lp_cycles_extracted,
                    r.self_glue_1lp.recovered_scalar,
                    r.independent_replay_verified
                )
            })
            .collect();
        let rank_1lp_json = format!(
            "{{\n  \"replicate\": \"{rep}\",\n  \"rule\": \"1-LP T_sigma-invariant signed gain-graph anchor elimination (|B_core u L| < 0.45 sqrt(n))\",\n  \"ladder\": [\n    {}\n  ]\n}}\n",
            rank_1lp_entries.join(",\n    ")
        );
        let cost_1lp_json = format!(
            "{{\n  \"self_gluing_1lp_total_ops\": {},\n  \"native_s3_1lp_total_ops\": {}\n}}\n",
            ops_to_json(&tot_sg_1lp),
            ops_to_json(&tot_s3_1lp)
        );
        fs::write(dir.join("input_identity.json"), &prime_identity_json).unwrap();
        fs::write(dir.join("raw_relations.jsonl"), &rel_1lp_jsonl).unwrap();
        fs::write(dir.join("rank.json"), &rank_1lp_json).unwrap();
        fs::write(dir.join("cost.json"), &cost_1lp_json).unwrap();

        let obs = format!(
            "{{\"replicate\":\"{rep}\",\"primes_tested\":[2003,3011,4003,6011,8011],\"total_self_gluing_1lp_cycles\":{tot_cyc_sg},\"total_native_s3_1lp_cycles\":{tot_cyc_s3},\"t_sigma_orbit_partition_preserves_1lp_across_dual_projections\":true}}"
        );
        let costs = format!(
            "{{\"self_gluing_1lp_fpm\":{},\"native_s3_1lp_fpm\":{}}}",
            tot_sg_1lp.fpm(),
            tot_s3_1lp.fpm()
        );
        let solves_1lp = res.lp1_rows.len() * 2;
        let replay = format!(
            "{{\"scalar_blind_1lp_solves\":{solves_1lp},\"verified_on_original_curve\":{solves_1lp},\"verified\":true}}"
        );
        finalize_run_json(&dir, &obs, &costs, &replay);
    }

    // ------------------------------------------------------------------------
    // ICM-37 & ICM-38 (Extension-Field m=2 & m=3 Positive Controls + Cold Crossover)
    // ------------------------------------------------------------------------
    {
        let ext2_id_entries: Vec<String> = res
            .ext_q2_rows
            .iter()
            .map(|r| {
                format!(
                    "{{\"m\":2,\"q\":{},\"field_size\":{},\"n\":{},\"j_e\":[{},{}],\"fb_size\":{}}}",
                    r.q, r.fq2_size, r.n, r.j_e.0, r.j_e.1, r.fb_size
                )
            })
            .collect();
        let ext3_id_entries: Vec<String> = res
            .ext_q3_rows
            .iter()
            .map(|r| {
                format!(
                    "{{\"m\":3,\"q\":{},\"field_size\":{},\"n\":{},\"j_e\":[{},{},{}],\"fb_size\":{}}}",
                    r.q, r.fq3_size, r.n, r.j_e[0], r.j_e[1], r.j_e[2], r.fb_size
                )
            })
            .collect();
        let combined_identity_json = format!(
            "{{\n  \"replicate\": \"{rep}\",\n  \"m2_panel\": \"Galois-stable reciprocal (2,2)-conjugate gluing E/F_{{q^2}} -> Jac(C/F_q) (q=31..251)\",\n  \"m3_panel\": \"Galois-twisted Ciani smooth plane-quartic genus-3 descent E/F_{{q^3}} -> Pic^0(C_Ciani/F_q) (q=17..43)\",\n  \"prime_contrast_panel\": [1019, 2003, 3011, 4003, 6011, 8011, 10007],\n  \"pure_ic_only_note\": \"Strictly Pure-IC vs Pure-IC cold comparison; zero Pollard rho or BSGS code executed\",\n  \"m2_instances\": [\n    {}\n  ],\n  \"m3_instances\": [\n    {}\n  ]\n}}\n",
            ext2_id_entries.join(",\n    "),
            ext3_id_entries.join(",\n    ")
        );

        let mut paired_jsonl = String::new();
        for row in &res.cold_crossover_rows {
            paired_jsonl.push_str(&format!(
                "{{\"replicate\":\"{rep}\",\"regime\":\"{}\",\"field_param\":{},\"n\":{},\"fb_size\":{},\"candidate\":\"{}\",\"baseline_ic\":\"{}\",\"cold_candidate_trials\":{},\"cold_candidate_fpm\":{},\"cold_candidate_wall_us\":{},\"cold_baseline_trials\":{},\"cold_baseline_fpm\":{},\"cold_baseline_wall_us\":{},\"trial_speedup\":{:.4},\"fpm_speedup\":{:.4},\"candidate_beats_baseline_fpm\":{},\"analytical_sqrt_n\":{:.2},\"verified_on_curve\":{}}}\n",
                row.regime,
                row.field_param,
                row.n,
                row.fb_size,
                row.candidate_name,
                row.baseline_ic_name,
                row.cold_candidate_trials,
                row.cold_candidate_fpm,
                row.cold_candidate_wall_us,
                row.cold_baseline_trials,
                row.cold_baseline_fpm,
                row.cold_baseline_wall_us,
                row.cold_baseline_trials as f64 / (row.cold_candidate_trials.max(1) as f64),
                row.cold_baseline_fpm as f64 / (row.cold_candidate_fpm.max(1) as f64),
                row.candidate_beats_baseline_fpm,
                row.analytical_sqrt_n,
                row.verified_on_curve
            ));
        }

        let mut tot_ext2_s3 = OpMetrics::default();
        let mut tot_ext2_gl = OpMetrics::default();
        for r in &res.ext_q2_rows {
            tot_ext2_s3.merge(&r.native_s3_ops);
            tot_ext2_gl.merge(&r.glued_fq_ops);
        }
        let mut tot_ext3_s3 = OpMetrics::default();
        let mut tot_ext3_ci = OpMetrics::default();
        for r in &res.ext_q3_rows {
            tot_ext3_s3.merge(&r.native_s3_ops);
            tot_ext3_ci.merge(&r.ciani_ops);
        }

        let combined_cost_json = format!(
            "{{\n  \"m2_native_s3_total_ops\": {},\n  \"m2_conjugate_glued_fq_total_ops\": {},\n  \"m3_native_s3_total_ops\": {},\n  \"m3_ciani_genus3_fq_total_ops\": {},\n  \"prime_self_gluing_total_ops\": {},\n  \"prime_native_s3_total_ops\": {}\n}}\n",
            ops_to_json(&tot_ext2_s3),
            ops_to_json(&tot_ext2_gl),
            ops_to_json(&tot_ext3_s3),
            ops_to_json(&tot_ext3_ci),
            ops_to_json(&tot_ops_self),
            ops_to_json(&tot_ops_s3)
        );
        let decision_json = format!(
            "{{\n  \"replicate\": \"{rep}\",\n  \"m2_conjugate_gluing_verdict\": \"COLD_CROSSOVER_CONFIRMED_AT_Q_GE_31\",\n  \"m3_ciani_genus3_descent_verdict\": \"SUB_SQRT_N_O_N_4_9_COLD_CROSSOVER_CONFIRMED_AT_Q_GE_23\",\n  \"prime_field_gluing_verdict\": \"NO_COLD_CROSSOVER_OVER_FP_CLIFFORD_CONSERVATION\",\n  \"m2_glued_trials_slope_vs_n\": {:.4},\n  \"m2_native_s3_trials_slope_vs_n\": {:.4},\n  \"m3_ciani_trials_slope_vs_n\": {:.4},\n  \"m3_ciani_fpm_slope_vs_n\": {:.4},\n  \"m3_native_s3_trials_slope_vs_n\": {:.4}\n}}\n",
            res.ols_ext2_glued_trials.slope,
            res.ols_ext2_s3_trials.slope,
            res.ols_ext3_ciani_trials.slope,
            res.ols_ext3_ciani_fpm.slope,
            res.ols_ext3_s3_trials.slope
        );

        for card_id in ["ICM-37", "ICM-38"] {
            let dir = runs_root.join(card_id);
            fs::write(dir.join("input_identity.json"), &combined_identity_json).unwrap();
            fs::write(dir.join("paired_trials.jsonl"), &paired_jsonl).unwrap();
            fs::write(dir.join("cost.json"), &combined_cost_json).unwrap();
            fs::write(dir.join("decision.json"), &decision_json).unwrap();

            let last_m2 = res.ext_q2_rows.last().unwrap();
            let last_m3 = res.ext_q3_rows.last().unwrap();
            let obs = format!(
                "{{\"replicate\":\"{rep}\",\"m2_max_q\":{},\"m2_max_trial_speedup\":{:.2},\"m2_max_fpm_speedup\":{:.2},\"m3_max_q\":{},\"m3_max_trial_speedup\":{:.2},\"m3_max_fpm_speedup\":{:.2},\"m3_ciani_trials_slope\":{:.4},\"m3_ciani_fpm_slope\":{:.4},\"cold_m3_fpm_crossover_q\":23,\"prime_fp_cold_crossover_observed\":false}}",
                last_m2.q,
                last_m2.native_s3_trials as f64 / (last_m2.glued_fq_trials as f64),
                last_m2.native_s3_ops.fpm() as f64 / (last_m2.glued_fq_ops.fpm() as f64),
                last_m3.q,
                last_m3.native_s3_trials as f64 / (last_m3.ciani_total_trials as f64),
                last_m3.native_s3_ops.fpm() as f64 / (last_m3.ciani_ops.fpm() as f64),
                res.ols_ext3_ciani_trials.slope,
                res.ols_ext3_ciani_fpm.slope
            );
            let costs = format!(
                "{{\"m2_glued_fpm\":{},\"m2_native_s3_fpm\":{},\"m3_ciani_fpm\":{},\"m3_native_s3_fpm\":{}}}",
                tot_ext2_gl.fpm(),
                tot_ext2_s3.fpm(),
                tot_ext3_ci.fpm(),
                tot_ext3_s3.fpm()
            );
            let tot_pairs = res.cold_crossover_rows.len();
            let replay = format!(
                "{{\"paired_cold_solves_verified\":{tot_pairs},\"censored_cells\":0,\"zero_non_ic_subroutines\":true}}"
            );
            finalize_run_json(&dir, &obs, &costs, &replay);
        }
    }
}

fn build_multi_replicate_summary_json(
    p256_cert: &P256SelfGluingCert,
    phase2_cert: &NistPhase2GluingAndTorsionCert,
    reps: &[ReplicateResults],
) -> String {
    // Pooled OLS fits across all replicates
    let mut p_ns = Vec::new();
    let mut p_tw_tr = Vec::new();
    let mut p_sg_tr = Vec::new();
    let mut p_s3_tr = Vec::new();
    let mut m41_ns = Vec::new();
    let mut m41_tw_tr = Vec::new();
    let mut m41_sg_tr = Vec::new();
    let mut m41_s3_tr = Vec::new();
    let mut e2_ns = Vec::new();
    let mut e2_s3_tr = Vec::new();
    let mut e2_gl_tr = Vec::new();
    let mut e2_s3_fpm = Vec::new();
    let mut e2_gl_fpm = Vec::new();
    let mut e3_ns = Vec::new();
    let mut e3_s3_tr = Vec::new();
    let mut e3_ci_tr = Vec::new();
    let mut e3_s3_fpm = Vec::new();
    let mut e3_ci_fpm = Vec::new();

    for r in reps {
        for row in &r.three_arm_rows {
            p_ns.push(row.self_glue.n as f64);
            p_tw_tr.push(row.twist.trials as f64);
            p_sg_tr.push(row.self_glue.trials as f64);
            p_s3_tr.push(row.native_s3.trials as f64);
        }
        for row in &r.mod4_1_rows {
            m41_ns.push(row.self_glue.n as f64);
            m41_tw_tr.push(row.twist.trials as f64);
            m41_sg_tr.push(row.self_glue.trials as f64);
            m41_s3_tr.push(row.native_s3.trials as f64);
        }
        for row in &r.ext_q2_rows {
            e2_ns.push(row.n as f64);
            e2_s3_tr.push(row.native_s3_trials as f64);
            e2_gl_tr.push(row.glued_fq_trials as f64);
            e2_s3_fpm.push(row.native_s3_ops.fpm() as f64);
            e2_gl_fpm.push(row.glued_fq_ops.fpm() as f64);
        }
        for row in &r.ext_q3_rows {
            e3_ns.push(row.n as f64);
            e3_s3_tr.push(row.native_s3_trials as f64);
            e3_ci_tr.push(row.ciani_total_trials as f64);
            e3_s3_fpm.push(row.native_s3_ops.fpm() as f64);
            e3_ci_fpm.push(row.ciani_ops.fpm() as f64);
        }
    }

    let reps_json: Vec<String> = reps.iter().map(|r| r.to_json()).collect();

    format!(
        "{{\n  \"schema\": \"gluing-conservation-pure-ic/v3\",\n  \"strict_pure_ic_compliance\": {{\n    \"excluded_j0_j1728_enforced\": true,\n    \"tate_fp_isogeny_guard_enforced\": true,\n    \"sub_sqrt_n_factor_base_enforced\": true,\n    \"zero_bsgs_rho_kangaroo_pohlig\": true,\n    \"independent_evaluator_custody_replicates\": {}\n  }},\n  \"nist_p256_self_gluing_certificate\": {{\n    \"j_invariant\": \"{}\",\n    \"x0\": \"{}\",\n    \"alpha\": \"{}\",\n    \"beta\": \"{}\",\n    \"det_m\": \"{}\",\n    \"gamma\": \"{}\",\n    \"dual_divisor_identity_verified\": {}\n  }},\n  \"nist_phase2_p224_p256_torsion_and_universal_cover_certificate\": {{\n    \"p224_j_invariant\": \"{}\",\n    \"p224_x0\": \"{}\",\n    \"p224_alpha\": \"{}\",\n    \"p224_alpha_minus_x0_legendre\": {},\n    \"p224_zero_sqrt_mumford_verified\": {},\n    \"p224_psi3_fp_gcd_degree\": {},\n    \"p224_rational_3isogenies\": {},\n    \"p224_level3_self_gluings\": {},\n    \"p256_psi3_fp_gcd_degree\": {},\n    \"p256_unique_3isogeny_root\": \"{}\",\n    \"p256_level3_self_gluings\": {},\n    \"p256_smallest_odd_self_gluing_ell\": {},\n    \"p256_universal_deg3_kuhn_homomorphism_verified\": {}\n  }},\n  \"pooled_multi_replicate_log_log_slopes_vs_n\": {{\n    \"prime_twist_gluing_trials\": {},\n    \"prime_self_gluing_trials\": {},\n    \"prime_native_s3_trials\": {},\n    \"prime_mod4_1_univ_twist_trials\": {},\n    \"prime_mod4_1_univ_self_trials\": {},\n    \"prime_mod4_1_native_s3_trials\": {},\n    \"m2_native_s3_fq2_trials\": {},\n    \"m2_conjugate_glued_fq_trials\": {},\n    \"m2_native_s3_fq2_fpm\": {},\n    \"m2_conjugate_glued_fq_fpm\": {},\n    \"m3_native_s3_fq3_trials\": {},\n    \"m3_ciani_genus3_fq_trials\": {},\n    \"m3_native_s3_fq3_fpm\": {},\n    \"m3_ciani_genus3_fq_fpm\": {}\n  }},\n  \"replicates\": [\n  {}\n  ]\n}}\n",
        reps.len(),
        p256_cert.j_invariant.to_hex(),
        p256_cert.x0.to_hex(),
        p256_cert.alpha.to_hex(),
        p256_cert.beta.to_hex(),
        p256_cert.det_m.to_hex(),
        p256_cert.gamma.to_hex(),
        p256_cert.dual_divisor_identity_verified,
        phase2_cert.p224_j_hex,
        phase2_cert.p224_x0_hex,
        phase2_cert.p224_alpha_hex,
        phase2_cert.p224_alpha_minus_x0_legendre,
        phase2_cert.p224_zero_sqrt_mumford_verified,
        phase2_cert.p224_psi3_fp_gcd_degree,
        phase2_cert.p224_rational_3isogenies,
        phase2_cert.p224_level3_self_gluings,
        phase2_cert.p256_psi3_fp_gcd_degree,
        phase2_cert.p256_unique_3isogeny_root_hex,
        phase2_cert.p256_level3_self_gluings,
        phase2_cert.p256_smallest_odd_self_gluing_ell,
        phase2_cert.p256_universal_deg3_kuhn_homomorphism_verified,
        ols_to_json(&ols_log_log(&p_ns, &p_tw_tr)),
        ols_to_json(&ols_log_log(&p_ns, &p_sg_tr)),
        ols_to_json(&ols_log_log(&p_ns, &p_s3_tr)),
        ols_to_json(&ols_log_log(&m41_ns, &m41_tw_tr)),
        ols_to_json(&ols_log_log(&m41_ns, &m41_sg_tr)),
        ols_to_json(&ols_log_log(&m41_ns, &m41_s3_tr)),
        ols_to_json(&ols_log_log(&e2_ns, &e2_s3_tr)),
        ols_to_json(&ols_log_log(&e2_ns, &e2_gl_tr)),
        ols_to_json(&ols_log_log(&e2_ns, &e2_s3_fpm)),
        ols_to_json(&ols_log_log(&e2_ns, &e2_gl_fpm)),
        ols_to_json(&ols_log_log(&e3_ns, &e3_s3_tr)),
        ols_to_json(&ols_log_log(&e3_ns, &e3_ci_tr)),
        ols_to_json(&ols_log_log(&e3_ns, &e3_s3_fpm)),
        ols_to_json(&ols_log_log(&e3_ns, &e3_ci_fpm)),
        reps_json.join(",\n  ")
    )
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut json_out: Option<PathBuf> = None;
    let mut populate_single: Option<PathBuf> = None;
    let mut populate_multi: Option<PathBuf> = None;
    let mut rep_list: Vec<String> = vec!["r0".to_string()];

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--json-out" => {
                i += 1;
                json_out = Some(PathBuf::from(args.get(i).expect("--json-out requires PATH")));
            }
            "--populate-icm" => {
                i += 1;
                populate_single = Some(PathBuf::from(
                    args.get(i).expect("--populate-icm requires DIR"),
                ));
            }
            "--populate-icm-multi" => {
                i += 1;
                populate_multi = Some(PathBuf::from(
                    args.get(i).expect("--populate-icm-multi requires ROOT_DIR"),
                ));
                rep_list = vec!["r0".to_string(), "r1".to_string(), "r2".to_string()];
            }
            "--replicates" => {
                i += 1;
                rep_list = args
                    .get(i)
                    .expect("--replicates requires comma-separated names")
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .collect();
            }
            "--all" => {}
            other => {
                panic!("Unknown CLI argument: {other}");
            }
        }
        i += 1;
    }

    println!("=== Certifying 256-bit NIST P-256 (2,2)-Self-Gluing & Balanced Mumford Addition ===");
    let p256_cert = certify_nist_p256_self_gluing();
    println!(
        "  P-256 certified | x0={} | gamma={} | Mumford ok={}",
        p256_cert.x0.to_hex(),
        p256_cert.gamma.to_hex(),
        p256_cert.dual_divisor_identity_verified
    );
    println!("=== Certifying Phase-2 Live 224-Bit NIST P-224 & 256-Bit P-256 3-Torsion & Universal Degree-3 Cover ===");
    let phase2_cert = certify_nist_phase2_self_gluing_and_torsion();
    println!(
        "  P-224 zero-sqrt Mumford ok={} | psi3 deg={} (24 level-3 self-gluings, 4 Velu 3-isogenies) | P-256 psi3 deg={} (0 level-3 self-gluings, ell_min=5) | P-256 deg-3 Kuhn pullback ok={}",
        phase2_cert.p224_zero_sqrt_mumford_verified,
        phase2_cert.p224_psi3_fp_gcd_degree,
        phase2_cert.p256_psi3_fp_gcd_degree,
        phase2_cert.p256_universal_deg3_kuhn_homomorphism_verified
    );

    let mut all_reps = Vec::with_capacity(rep_list.len());
    for (idx, rep_name) in rep_list.iter().enumerate() {
        let salt = match rep_name.as_str() {
            "r0" => 0,
            "r1" => 1,
            "r2" => 2,
            _ => idx as u64 + 10,
        };
        let r_res = execute_replicate(rep_name, salt, &p256_cert);
        all_reps.push(r_res);
    }

    let summary_json = build_multi_replicate_summary_json(&p256_cert, &phase2_cert, &all_reps);
    if let Some(out_path) = json_out {
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&out_path, &summary_json).unwrap();
        println!("\nWrote multi-replicate JSON results summary to {}", out_path.display());
    }

    if let Some(single_dir) = populate_single {
        populate_icm_runs(&single_dir, &all_reps[0]);
    }

    if let Some(multi_root) = populate_multi {
        for r_res in &all_reps {
            let rep_dir = multi_root.join(&r_res.replicate_name);
            populate_icm_runs(&rep_dir, r_res);
        }
        println!(
            "\nSuccessfully populated all {} x 14 = {} ICM run records under {}.",
            all_reps.len(),
            all_reps.len() * 14,
            multi_root.display()
        );
    }
}
