//! Deterministic unit tests for ordinary-curve safety gates, NIST P-256 guard, Kaarelson `m=6`
//! Pure-IC, Learn-Once Minimal Refutation-Cone replay, and Branch-1 PKM Buchberger certificates.

use super::*;

fn curve_from_target_j(p: u64, j_target: u64) -> (u64, u64) {
    let j = j_target % p;
    let denom = subm(1728 % p, j, p);
    let k = mulm(j, invm(denom, p), p);
    (mulm(3 % p, k, p), mulm(2 % p, k, p))
}

fn sample_non_fb_unsat_target(
    curve: &CurveFp,
    gen_g: AffinePt,
    tower: &PkmTower,
    seed: u64,
) -> AffinePt {
    let mut rng = SplitMix64::new(seed ^ curve.p);
    loop {
        let k = rng.range(50, curve.order_n - 10);
        let r = curve.mul(gen_g, k);
        if !r.infinity && r.y != 0 && tower.v_abscissae.binary_search(&r.x).is_err() {
            return r;
        }
    }
}

#[test]
fn rejects_j0_and_j1728_and_isogenous_curves() {
    let p = 786_433u64;
    // 1. Reject j == 0 (y^2 = x^3 + b)
    assert!(verify_ordinary_non_special_curve(p, 0, 7, None).is_err());
    // 2. Reject j == 1728 (y^2 = x^3 + a x)
    assert!(verify_ordinary_non_special_curve(p, 5, 0, None).is_err());
    // 3. Reject singular Delta == 0 (a = -3, b = 2 => 4(-27) + 27(4) = 0)
    assert!(verify_ordinary_non_special_curve(p, p - 3, 2, None).is_err());
    // 4. Reject 2-isogenous to j == 0 (Phi_2(j, 0) => j == 54_000 mod p)
    let (a_iso0, b_iso0) = curve_from_target_j(p, 54_000);
    assert!(verify_ordinary_non_special_curve(p, a_iso0, b_iso0, None).is_err());
    // 5. Reject 2-isogenous to j == 1728 (Phi_2(j, 1728) => j == 287_496 mod p)
    let (a_iso1728, b_iso1728) = curve_from_target_j(p, 287_496);
    assert!(verify_ordinary_non_special_curve(p, a_iso1728, b_iso1728, None).is_err());
    // 6. Reject oversized factor base |B| >= 0.45 * sqrt(n)
    let (curve, _) = CurveFp::find_a_minus_3_curve(p, 1).expect("ordinary curve");
    assert!(verify_ordinary_non_special_curve(p, curve.a, curve.b, Some(500)).is_err());
    // 7. Accept valid ordinary non-special curve with sub-sqrt factor base
    let cert = verify_ordinary_non_special_curve(p, curve.a, curve.b, Some(64))
        .expect("valid ordinary curve must pass");
    assert!(cert.delta_nonzero && cert.j_not_0_or_1728 && cert.prime_order);
}

#[test]
fn accepts_real_256bit_nist_p256_ordinary_guard() {
    let cert = verify_nist_p256_ordinary_guard().expect("NIST P-256 must pass ordinary guard");
    assert!(cert.delta_nonzero);
    assert!(cert.j_not_0_or_1728);
    assert!(cert.non_2_3_modpoly_isogenous_to_0_1728);
    assert!(cert.non_tate_fp_isogenous_to_0_1728);
    assert!(cert.non_supersingular);
    assert!(cert.non_anomalous);
    assert!(cert.embedding_deg_gt_64);
    assert!(cert.generator_on_curve_and_order_r256);

    let p256 = CurveP256::nist_p256_checked();
    let g2 = p256.add(p256.gen_g, p256.gen_g);
    let g3 = p256.add(g2, p256.gen_g);
    assert_eq!(p256.mul(p256.gen_g, U256::from_u64(3)), g3);
    assert!(p256.mul(p256.gen_g, U256::R).infinity);
}

#[test]
fn kaarelson_m6_pure_ic_recovers_verified_dlog() {
    let (curve, gen_g) =
        CurveFp::find_a_minus_3_curve(1327, 1).expect("ordinary prime-order curve mod 1327");
    curve.assert_rules();
    let secret_x = 719u64 % curve.order_n;
    let target_q = curve.mul(gen_g, secret_x);
    let receipt = solve_kaarelson_m6_pure_ic(&curve, gen_g, target_q, 14, 0x2026_1209_CA60)
        .expect("Kaarelson m=6 Pure-IC solve");
    assert!(receipt.verified_xg_eq_q);
    assert_eq!(receipt.recovered_x, secret_x);
    assert_eq!(curve.mul(gen_g, receipt.recovered_x), target_q);
    assert!(receipt.signed_fb_over_sqrt_n < 0.45);
}

#[test]
fn learn_once_refutation_cone_zero_false_negatives_sat_unsat_parity() {
    let (curve, gen_g) =
        CurveFp::find_a_minus_3_curve(4159, 1).expect("ordinary P-256-congruence curve mod 4159");
    let towers = build_nested_dickson_t2_towers(&curve, 3).expect("nested T_2-Dickson towers");
    let tw2 = &towers[&2];
    let cfg = WF4Config::default();

    for form in [
        FormulationKind::DicksonT2RRPoleTowerExact,
        FormulationKind::DicksonT2BALRootSlopeQuad,
    ] {
        let param =
            build_parametric_for_tower_fp64(&curve, tw2, 3, form).expect("parametric system");
        let (planted_pts, random_pts) =
            sample_planted_and_random_targets(&curve, gen_g, tw2, 3, 24, 64, 0xE1C0_2026);
        assert!(planted_pts.len() >= 16);

        let mut learned_opt = None;
        let mut eval_start = 0usize;
        for pair_idx in 0..16usize {
            let p0 = random_pts[2 * pair_idx];
            let p1 = random_pts[2 * pair_idx + 1];
            if p0.x == p1.x {
                continue;
            }
            if let Ok(rt) = learn_raw_f4_trace_2pt(&param, p0.x, p0.y, p1.x, p1.y, &cfg) {
                learned_opt = Some(rt);
                eval_start = 2 * pair_idx + 2;
                break;
            }
        }
        let raw_tr = learned_opt.expect("2-point Stage-0 trace learn");
        let cone_slp = compile_minimal_refutation_cone(&raw_tr);
        assert!(cone_slp.stats.active_cone_rows <= cone_slp.stats.total_macaulay_rows);
        if form == FormulationKind::DicksonT2BALRootSlopeQuad {
            assert!(cone_slp.stats.active_cone_rows < cone_slp.stats.total_macaulay_rows);
        }
        let mut ws = ConeReplayWorkspace::for_slp(&cone_slp);

        // Zero false negatives on planted SAT targets
        for &sat_pt in &planted_pts {
            let (verdict, _) = replay_compiled_slp(&cone_slp, &mut ws, sat_pt.x, sat_pt.y);
            assert!(
                matches!(verdict, ReplayVerdict::NeedsFallback(_)),
                "false negative CertifiedUnsat on planted SAT point for {form:?}"
            );
        }

        // Exact soundness against cold F4 on random query targets
        let mut certified_unsat = 0usize;
        for &q_pt in &random_pts[eval_start..(eval_start + 32)] {
            let (verdict, _) = replay_compiled_slp(&cone_slp, &mut ws, q_pt.x, q_pt.y);
            let sys = instantiate_built_system_from_param(&param, &curve, tw2, q_pt).expect("sys");
            let cold = wf4_solve_gb(&sys.eqs, &sys.weights, sys.p, &cfg);
            if matches!(verdict, ReplayVerdict::CertifiedUnsat { .. }) {
                assert!(
                    cold.metrics.inconsistent,
                    "unsound CertifiedUnsat on decomposable target for {form:?}"
                );
                certified_unsat += 1;
            }
        }
        assert!(certified_unsat >= 20);
    }
}

#[test]
fn paired_cold_vs_cone_pure_ic_end_to_end_solve_parity() {
    let (curve, gen_g) =
        CurveFp::find_a_minus_3_curve(607, 1).expect("ordinary P-256-congruence curve mod 607");
    let towers = build_nested_dickson_t2_towers(&curve, 3).expect("nested T_2-Dickson towers");
    let secret_x = 265u64 % curve.order_n;
    let target_q = curve.mul(gen_g, secret_x);

    let (cold_pt, cone_pt) = solve_paired_cold_vs_cone_pure_ic(
        &curve,
        gen_g,
        target_q,
        &towers[&2],
        3,
        FormulationKind::DicksonT2RRPoleTowerExact,
        0x2026_1209_E1E4,
    )
    .expect("paired Cold vs Learn-Once Cone Pure-IC solve (PoleTower)");

    assert!(cold_pt.verified_xg_eq_q && cone_pt.verified_xg_eq_q);
    assert_eq!(cold_pt.recovered_x, secret_x);
    assert_eq!(cone_pt.recovered_x, secret_x);
    assert!(cone_pt.stage0_learn_ops > 0);
    assert!(cone_pt.active_cone_rows <= cone_pt.total_cone_rows);
    assert!(cone_pt.rel_cone_certified_unsat > 0);

    let (cold_bal, cone_bal) = solve_paired_cold_vs_cone_pure_ic(
        &curve,
        gen_g,
        target_q,
        &towers[&2],
        3,
        FormulationKind::DicksonT2BALRootSlopeQuad,
        0x2026_1209_E1E4,
    )
    .expect("paired Cold vs Learn-Once Cone Pure-IC solve (BALRootSlopeQuad)");

    assert!(cold_bal.verified_xg_eq_q && cone_bal.verified_xg_eq_q);
    assert_eq!(cold_bal.recovered_x, secret_x);
    assert_eq!(cone_bal.recovered_x, secret_x);
    assert!(cone_bal.active_cone_rows < cone_bal.total_cone_rows);
    assert!(cone_bal.rel_cone_certified_unsat > 0);
    assert!(cone_bal.total_cold_ops < cold_bal.total_cold_ops);
}

#[test]
fn early_abort_d_minus_1_dirac_delta_socle_zero_refutations() {
    let (curve, gen_g) =
        CurveFp::find_a_minus_3_curve(607, 1).expect("ordinary P-256-congruence curve mod 607");
    let towers = build_nested_dickson_t2_towers(&curve, 3).expect("nested T_2-Dickson towers");
    let report = audit_early_abort_degree_cdf(
        &curve,
        gen_g,
        &towers[&2],
        3,
        FormulationKind::DicksonT2RRPoleTowerExact,
        24,
        8,
        0xEA24_1209,
    )
    .expect("early-abort CDF audit");

    assert_eq!(report.unsat_confirmed, 24);
    assert_eq!(report.sat_confirmed, 8);
    assert_eq!(report.unsat_wdeg_hist.len(), 1);
    assert_eq!(report.early_abort_frac_d_minus_1, 0.0);
    assert_eq!(report.early_abort_frac_u_d_minus_1, 0.0);
}

#[test]
fn branch1_raw_pkm_buchberger_certifies_4_2_and_3_3() {
    let p = 786_433u64;
    let (curve, _) = CurveFp::find_a_minus_3_curve(p, 1).expect("Kummer prime curve");
    let cfg = F4Config::default();

    for (m, t, expected_d) in [(4usize, 2usize, 6u32), (3usize, 3usize, 6u32)] {
        let tower = PkmTower::find_good_kummer(&curve, t, 0xB1_2026).expect("build Kummer tower");
        let (target, pts) =
            sample_planted_pkm_tuple(&curve, &tower, m, 0x5A7_2026).expect("planted tuple");
        let sys = build_pkm_system(
            &curve,
            &tower,
            PresentationKind::RawChain,
            ControlKind::Tower,
            m,
            target,
            Some(&pts),
            0x4E55_4C4C,
        )
        .expect("build PKM system");

        let res = f4_solve_grevlex(&sys.eqs, sys.n_vars, p, &cfg);
        assert!(!res.metrics.timed_out && !res.metrics.capped && !res.metrics.inconsistent);
        assert_eq!(res.metrics.solving_degree_max, expected_d);

        let cert = certify_groebner_basis(
            &sys.eqs,
            &res.basis,
            sys.n_vars,
            p,
            CertPruneMode::FirstCriterionOnly,
        );
        assert!(cert.buchberger_certified);
        assert_eq!(cert.spoly_nonzero_remainders, 0);
        assert_eq!(cert.pairs_chain_skipped, 0);

        let (_qdim, sols, _) = extract_fp_solutions_from_gb(&res.basis, sys.n_vars, p);
        assert!(
            sols.iter()
                .any(|s| { verify_and_lift_pkm_solution(&curve, &tower, m, target, s).is_some() }),
            "failed to lift algebraic GB witness on ({m}, {t})"
        );
    }
}

#[test]
fn branch1_pkm_5_2_finite_fiber_tower_below_null() {
    let p = 786_433u64;
    let (curve, gen_g) = CurveFp::find_a_minus_3_curve(p, 1).expect("Kummer prime curve");
    let tower = PkmTower::find_good_kummer(&curve, 2, 0x52_2026).expect("Kummer t=2 tower");
    let target = sample_non_fb_unsat_target(&curve, gen_g, &tower, 0x52_9999);
    let cfg = F4Config::default();

    let sys_tower = build_pkm_system(
        &curve,
        &tower,
        PresentationKind::RawChain,
        ControlKind::Tower,
        5,
        target,
        None,
        0x4E55_5201,
    )
    .expect("build (5,2) tower");
    let res_tower = f4_solve_grevlex(&sys_tower.eqs, sys_tower.n_vars, p, &cfg);
    assert!(!res_tower.metrics.timed_out && !res_tower.metrics.capped);
    let cert_tower = certify_groebner_basis(
        &sys_tower.eqs,
        &res_tower.basis,
        sys_tower.n_vars,
        p,
        CertPruneMode::FirstCriterionOnly,
    );
    assert!(cert_tower.buchberger_certified);
    assert_eq!(res_tower.metrics.solving_degree_max, 6);

    let sys_null = build_pkm_system(
        &curve,
        &tower,
        PresentationKind::RawChain,
        ControlKind::Null,
        5,
        target,
        None,
        0x4E55_5201,
    )
    .expect("build (5,2) null");
    let res_null = f4_solve_grevlex(&sys_null.eqs, sys_null.n_vars, p, &cfg);
    assert!(!res_null.metrics.timed_out && !res_null.metrics.capped);
    let cert_null = certify_groebner_basis(
        &sys_null.eqs,
        &res_null.basis,
        sys_null.n_vars,
        p,
        CertPruneMode::FirstCriterionOnly,
    );
    assert!(cert_null.buchberger_certified);
    assert_eq!(res_null.metrics.solving_degree_max, 7);
    assert!(res_tower.metrics.solving_degree_max < res_null.metrics.solving_degree_max);
}

#[test]
fn bal_rootslope_drops_degree_on_4_2() {
    let p = 786_433u64;
    let (curve, _) = CurveFp::find_a_minus_3_curve(p, 1).expect("Kummer prime curve");
    let tower = PkmTower::find_good_kummer(&curve, 2, 0x42_2026).expect("Kummer t=2 tower");
    let (target, pts) =
        sample_planted_pkm_tuple(&curve, &tower, 4, 0x42_5A70).expect("planted (4,2) tuple");
    let cfg = F4Config::default();

    let sys_raw = build_pkm_system(
        &curve,
        &tower,
        PresentationKind::RawChain,
        ControlKind::Tower,
        4,
        target,
        Some(&pts),
        0,
    )
    .expect("raw (4,2)");
    let res_raw = f4_solve_grevlex(&sys_raw.eqs, sys_raw.n_vars, p, &cfg);
    let cert_raw = certify_groebner_basis(
        &sys_raw.eqs,
        &res_raw.basis,
        sys_raw.n_vars,
        p,
        CertPruneMode::FirstCriterionOnly,
    );
    assert!(cert_raw.buchberger_certified);
    assert_eq!(res_raw.metrics.solving_degree_max, 6);

    let sys_bal = build_pkm_system(
        &curve,
        &tower,
        PresentationKind::BalRootSlopeQuad,
        ControlKind::Tower,
        4,
        target,
        Some(&pts),
        0,
    )
    .expect("bal (4,2)");
    let res_bal = f4_solve_grevlex(&sys_bal.eqs, sys_bal.n_vars, p, &cfg);
    let cert_bal = certify_groebner_basis(
        &sys_bal.eqs,
        &res_bal.basis,
        sys_bal.n_vars,
        p,
        CertPruneMode::FirstCriterionOnly,
    );
    assert!(cert_bal.buchberger_certified);
    assert_eq!(res_bal.metrics.solving_degree_max, 5);
    assert!(res_bal.metrics.solving_degree_max < res_raw.metrics.solving_degree_max);
    assert!(res_bal.metrics.field_ops < res_raw.metrics.field_ops);
}

#[test]
fn deployed_prime_dickson_t2_matches_kummer_staircase() {
    let p_k = 786_433u64;
    let p_d = 788_479u64;
    let (curve_k, _) = CurveFp::find_a_minus_3_curve(p_k, 1).expect("Kummer curve");
    let (curve_d, _) = CurveFp::find_a_minus_3_curve(p_d, 1).expect("DicksonT2 curve");
    let dickson_map =
        PkmTower::build_nested_dickson_t2(&curve_d, 3).expect("nested DicksonT2 towers");
    let cfg = F4Config::default();

    for (m, t, expected_d) in [
        (2usize, 2usize, 4u32),
        (2usize, 3usize, 4u32),
        (3usize, 2usize, 5u32),
        (3usize, 3usize, 6u32),
        (4usize, 2usize, 6u32),
    ] {
        let tw_k = PkmTower::find_good_kummer(&curve_k, t, 0xE3_2026).expect("Kummer tower");
        let (tgt_k, pts_k) =
            sample_planted_pkm_tuple(&curve_k, &tw_k, m, 0xE3_1111).expect("Kummer tuple");
        let sys_k = build_pkm_system(
            &curve_k,
            &tw_k,
            PresentationKind::RawChain,
            ControlKind::Tower,
            m,
            tgt_k,
            Some(&pts_k),
            0,
        )
        .expect("Kummer sys");
        let res_k = f4_solve_grevlex(&sys_k.eqs, sys_k.n_vars, p_k, &cfg);
        let cert_k = certify_groebner_basis(
            &sys_k.eqs,
            &res_k.basis,
            sys_k.n_vars,
            p_k,
            CertPruneMode::FirstCriterionOnly,
        );
        assert!(cert_k.buchberger_certified);

        let tw_d = &dickson_map[&t];
        let (tgt_d, pts_d) =
            sample_planted_pkm_tuple(&curve_d, tw_d, m, 0xE3_2222).expect("Dickson tuple");
        let sys_d = build_pkm_system(
            &curve_d,
            tw_d,
            PresentationKind::RawChain,
            ControlKind::Tower,
            m,
            tgt_d,
            Some(&pts_d),
            0,
        )
        .expect("Dickson sys");
        let res_d = f4_solve_grevlex(&sys_d.eqs, sys_d.n_vars, p_d, &cfg);
        let cert_d = certify_groebner_basis(
            &sys_d.eqs,
            &res_d.basis,
            sys_d.n_vars,
            p_d,
            CertPruneMode::FirstCriterionOnly,
        );
        assert!(cert_d.buchberger_certified);

        assert_eq!(res_k.metrics.solving_degree_max, expected_d);
        assert_eq!(
            res_d.metrics.solving_degree_max,
            res_k.metrics.solving_degree_max
        );
    }
}
