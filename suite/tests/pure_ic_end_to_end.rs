//! End-to-end Pure Index Calculus integration, ordinary-curve safety gate, and cold benchmark suite.
//!
//! Verifies strict ordinary non-special curve admission (`Delta != 0`, `j != 0, 1728`, non-2/3/Tate
//! `F_p`-isogenous to `j in {0, 1728}`, non-supersingular, non-anomalous, high MOV embedding degree,
//! sub-`sqrt(n)` factor base) and end-to-end `[x]G == Q` discrete-logarithm recovery across:
//! 1. Kaarelson fixed-`m = 6` Vieta + degree-28 Riemann-Roch Pure-IC (`solve_kaarelson_m6_pure_ic`)
//! 2. Paired Cold Weighted-F4 vs. Learn-Once Minimal Refutation-Cone Pure-IC (`solve_paired_cold_vs_cone_pure_ic`)
//! 3. Gebauer-Möller sparse F4 over `F_p` (`f4_fp::f4`) on 6-variable quadrics & Kummer-PKM systems
//! 4. Rational-discriminant Semaev-`S_3` Pure-IC (`ec_index_calculus_pure_ic` & `solve_scaled_instance_pure_ic`)
//! 5. Singleton-eliminated Sparse Wiedemann & Markowitz `StructuredGauss` modulo prime order `n`

use std::time::Instant;

use cryptanalysis_suite::cryptanalysis::ec_index_calculus::{
    ec_index_calculus_dlp, ec_index_calculus_pure_ic,
};
use cryptanalysis_suite::cryptanalysis::ec_index_calculus_curves::{
    solve_scaled_instance_pure_ic, CurveKind, PrimeIcOptions,
};
use cryptanalysis_suite::cryptanalysis::f4_fp::{self, F4Options, Ordering};
use cryptanalysis_suite::cryptanalysis::ic_boundary::RelationSolver;
use cryptanalysis_suite::cryptanalysis::ic_curve_safety::{
    verify_nist_p256_ordinary_guard, verify_ordinary_curve_params,
};
use cryptanalysis_suite::cryptanalysis::ic_framework::linalg::StructuredGauss;
use cryptanalysis_suite::cryptanalysis::p256_cuberoot_refutation_cone_ic::{
    addm, build_nested_dickson_t2_towers, build_pkm_system, mulm, sample_planted_pkm_tuple,
    solve_kaarelson_m6_pure_ic, solve_paired_cold_vs_cone_pure_ic, sparse_wiedemann_solve_mod_n,
    verify_ordinary_non_special_curve, ControlKind, CurveFp, FormulationKind, PkmTower,
    PresentationKind, SplitMix64,
};
use cryptanalysis_suite::cryptanalysis::prime_orbit_index_calculus::{
    generate_instance, ScaledShape,
};
use cryptanalysis_suite::ecc::curve::CurveParams;
use num_bigint::BigUint;

#[test]
fn ordinary_curve_and_pure_ic_guardrails_reject_special_curves() {
    // 1. Real 256-bit NIST P-256 passes both 256-bit and CurveParams ordinary gates.
    let p256_cert = verify_nist_p256_ordinary_guard().expect("NIST P-256 256-bit guard");
    assert!(p256_cert.delta_nonzero && p256_cert.j_not_0_or_1728);
    let p256_params = CurveParams::p256();
    let p256_cp_cert =
        verify_ordinary_curve_params(&p256_params, Some(1024)).expect("NIST P-256 CurveParams");
    assert!(
        p256_cp_cert.delta_nonzero
            && p256_cp_cert.j_not_0_or_1728
            && p256_cp_cert.non_2_3_modpoly_isogenous_to_0_1728
            && p256_cp_cert.non_tate_fp_isogenous_to_0_1728
            && p256_cp_cert.fb_sub_sqrt_ok
    );

    // 2. j = 0 curve (y^2 = x^3 + 7 over F_1327) is rejected by Pure-IC entrypoints.
    let j0_curve = CurveParams {
        name: "forbidden-j0",
        p: BigUint::from(1327u64),
        a: BigUint::from(0u64),
        b: BigUint::from(7u64),
        gx: BigUint::from(1u64),
        gy: BigUint::from(1u64),
        n: BigUint::from(1291u64),
        h: 1,
    };
    assert!(verify_ordinary_curve_params(&j0_curve, None).is_err());
    let g_dummy = j0_curve.generator();
    assert!(ec_index_calculus_pure_ic(&j0_curve, &g_dummy, &g_dummy, 6, 4, 100, 1).is_err());
    assert!(ec_index_calculus_dlp(&j0_curve, &g_dummy, &g_dummy, 6, 4, 100).is_none());

    // 3. j = 1728 curve (y^2 = x^3 - x over F_1327) is rejected.
    let j1728_curve = CurveParams {
        name: "forbidden-j1728",
        p: BigUint::from(1327u64),
        a: BigUint::from(1326u64),
        b: BigUint::from(0u64),
        gx: BigUint::from(1u64),
        gy: BigUint::from(0u64),
        n: BigUint::from(661u64),
        h: 2,
    };
    assert!(verify_ordinary_curve_params(&j1728_curve, None).is_err());

    // 4. Tate F_p-isogenous curve to j = 0 (p = 727, N = 733 => 4p - t^2 = 3 * 31^2) is rejected.
    assert!(verify_ordinary_non_special_curve(727, 7, 12, None).is_err());

    // 5. Pure-IC scaled solver succeeds on an ordinary scaled generic curve (zero Pollard rho / BSGS).
    let inst = generate_instance(ScaledShape::of_kind(CurveKind::Generic), 12, None, 3)
        .expect("scaled ordinary generic curve")
        .scaled();
    let opts = PrimeIcOptions {
        factor_base: 8,
        extra_relations: 8,
        max_trials_per_relation: 30_000,
        attempts: 3,
        ..PrimeIcOptions::default()
    };
    let report = solve_scaled_instance_pure_ic(&inst, &opts).expect("Pure-IC scaled solve");
    assert!(report.ic.verified);
    assert_eq!(report.ic.recovered.as_ref(), Some(&inst.known_log));
}

#[test]
fn pure_ic_cold_end_to_end_suite() {
    println!("=== PURE-IC COLD END-TO-END SUITE ===");

    // 1. Kaarelson m=6 Vieta + Riemann-Roch Pure-IC across ordinary a=-3 curves (j != 0, 1728)
    let mut kaarelson_total_ms = 0.0;
    for &(p, x_bound, secret_raw, seed) in &[
        (1327u64, 14u64, 719u64, 0x2026_1209_CA60u64),
        (2017u64, 16u64, 1103u64, 0x2026_1210_CA61u64),
        (3307u64, 18u64, 2111u64, 0x2026_1210_CA62u64),
    ] {
        let (curve, gen_g) = CurveFp::find_a_minus_3_curve(p, 1).expect("ordinary curve");
        curve.assert_rules();
        assert!(curve.cert.delta_nonzero && curve.cert.j_not_0_or_1728);
        let secret_x = secret_raw % curve.order_n;
        let target_q = curve.mul(gen_g, secret_x);
        let t0 = Instant::now();
        let rec = solve_kaarelson_m6_pure_ic(&curve, gen_g, target_q, x_bound, seed)
            .expect("Kaarelson m=6 Pure-IC solve");
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        assert!(rec.verified_xg_eq_q);
        assert_eq!(rec.recovered_x, secret_x);
        kaarelson_total_ms += ms;
        println!(
            "[W1 Kaarelson m=6] p={p} j={} n={} |B|={} 2|B|/sqrt(n)={:.3} queries={} subres={} wall_ms={:.3}",
            curve.j_invariant, curve.order_n, rec.fb_size, rec.signed_fb_over_sqrt_n,
            rec.oracle_queries, rec.subresultant_checks, ms
        );
    }
    println!("[W1 Kaarelson m=6 TOTAL] wall_ms={kaarelson_total_ms:.3}");

    // 2. Dickson-T2 Cold F4 vs Learn-Once Minimal Refutation-Cone Pure-IC
    let mut dickson_cold_ms = 0.0;
    let mut dickson_cone_ms = 0.0;
    for &(p, secret_raw, seed) in &[
        (607u64, 265u64, 0x2026_1209_E1E4u64),
        (1231u64, 577u64, 0x2026_1210_D1C2u64),
    ] {
        let (curve, gen_g) = CurveFp::find_a_minus_3_curve(p, 1).expect("ordinary Dickson curve");
        curve.assert_rules();
        assert!(curve.cert.delta_nonzero && curve.cert.j_not_0_or_1728);
        let towers = build_nested_dickson_t2_towers(&curve, 2).expect("towers");
        let secret_x = secret_raw % curve.order_n;
        let target_q = curve.mul(gen_g, secret_x);
        let (cold, cone) = solve_paired_cold_vs_cone_pure_ic(
            &curve,
            gen_g,
            target_q,
            &towers[&2],
            3,
            FormulationKind::DicksonT2BALRootSlopeQuad,
            seed,
        )
        .expect("Dickson paired Pure-IC");
        assert!(cold.verified_xg_eq_q && cone.verified_xg_eq_q);
        assert_eq!(cold.recovered_x, secret_x);
        assert_eq!(cone.recovered_x, secret_x);
        dickson_cold_ms += cold.total_cold_ms;
        dickson_cone_ms += cone.total_cold_ms;
        println!(
            "[W2 Dickson m=3,t=2] p={p} j={} n={} cold_ms={:.3} (ops={}) cone_ms={:.3} (ops={}, stage0={})",
            curve.j_invariant, curve.order_n, cold.total_cold_ms, cold.total_cold_ops,
            cone.total_cold_ms, cone.total_cold_ops, cone.stage0_learn_ops
        );
    }
    println!("[W2 Dickson TOTAL] cold_ms={dickson_cold_ms:.3} cone_ms={dickson_cone_ms:.3}");

    // 3. f4_fp::f4 on 6-var quadrics + real ordinary-curve PKM Semaev (3,2), (3,3), (4,2) systems
    {
        let p_q = 65_521u64;
        let n_v = 6usize;
        let mut seed = 0x0bad_c0de_1234_5678u64;
        let mut rnd = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % p_q
        };
        let mut monos: Vec<Vec<u32>> = Vec::new();
        for m in 0u32..(3u32.pow(n_v as u32)) {
            let e: Vec<u32> = (0..n_v).map(|i| (m / 3u32.pow(i as u32)) % 3).collect();
            if e.iter().sum::<u32>() <= 2 {
                monos.push(e);
            }
        }
        let sys6: Vec<f4_fp::Poly> = (0..n_v)
            .map(|_| monos.iter().map(|m| (m.clone(), rnd())).collect())
            .collect();
        let t0 = Instant::now();
        let r6 = f4_fp::f4(&sys6, n_v, p_q, &F4Options::new(Ordering::Grevlex, 20));
        let q6_ms = t0.elapsed().as_secs_f64() * 1e3;
        assert!(!r6.inconsistent && !r6.timed_out);
        println!(
            "[W3a f4_fp 6-quadrics] wall_ms={q6_ms:.3} steps={} max_rows={} max_cols={} basis={}",
            r6.steps,
            r6.max_rows,
            r6.max_cols,
            r6.basis.len()
        );

        let p_pkm = 786_433u64;
        let (curve_pkm, _) = CurveFp::find_a_minus_3_curve(p_pkm, 1).expect("ordinary PKM curve");
        curve_pkm.assert_rules();
        let mut pkm_f4_total_ms = 0.0;
        for &(m, t) in &[(3usize, 2usize), (3usize, 3usize), (4usize, 2usize)] {
            let tower = PkmTower::find_good_kummer(&curve_pkm, t, 0x42_2026).expect("tower");
            let (target, pts) =
                sample_planted_pkm_tuple(&curve_pkm, &tower, m, 0x42_5A70).expect("tuple");
            let built = build_pkm_system(
                &curve_pkm,
                &tower,
                PresentationKind::BalRootSlopeQuad,
                ControlKind::Tower,
                m,
                target,
                Some(&pts),
                0,
            )
            .expect("pkm sys");
            let f4_polys: Vec<f4_fp::Poly> = built
                .eqs
                .iter()
                .map(|mp| {
                    mp.terms
                        .iter()
                        .map(|(exps, &c)| (exps.iter().map(|&e| e as u32).collect(), c))
                        .collect()
                })
                .collect();
            let t0 = Instant::now();
            let rep = f4_fp::f4(
                &f4_polys,
                built.n_vars,
                p_pkm,
                &F4Options::new(Ordering::Grevlex, 12),
            );
            let ms = t0.elapsed().as_secs_f64() * 1e3;
            assert!(!rep.inconsistent && !rep.timed_out);
            pkm_f4_total_ms += ms;
            println!(
                "[W3b f4_fp PKM ({m},{t}) BAL] wall_ms={ms:.3} d_max={} steps={} max_rows={} max_cols={} basis={}",
                rep.solving_degree_max, rep.steps, rep.max_rows, rep.max_cols, rep.basis.len()
            );
        }
        println!("[W3 f4_fp PKM TOTAL] wall_ms={pkm_f4_total_ms:.3}");
    }

    // 4a. Reference Semaev S3 Pure-IC on ordinary prime-order curve (j != 0, 1728)
    {
        let p_s3 = 2017u64;
        let (c_fp, g_fp) = CurveFp::find_a_minus_3_curve(p_s3, 1).expect("ordinary p=2017");
        c_fp.assert_rules();
        let fb_sz = 9usize; // 2 * 9 = 18 < 0.45 * sqrt(n) ~ 20.1
        verify_ordinary_non_special_curve(p_s3, c_fp.a, c_fp.b, Some(2 * fb_sz))
            .expect("sub-sqrt guard");
        let cp = CurveParams {
            name: "ordinary-2017-a-minus-3",
            p: BigUint::from(c_fp.p),
            a: BigUint::from(c_fp.a),
            b: BigUint::from(c_fp.b),
            gx: BigUint::from(g_fp.x),
            gy: BigUint::from(g_fp.y),
            n: BigUint::from(c_fp.order_n),
            h: 1,
        };
        let g_pt = cp.generator();
        let a_fe = cp.a_fe();
        let mut s3_ms = 0.0;
        for &secret in &[317u64, 941u64, 1553u64] {
            let x_big = BigUint::from(secret % c_fp.order_n);
            let q_pt = g_pt.scalar_mul(&x_big, &a_fe);
            let t0 = Instant::now();
            let rec = ec_index_calculus_dlp(&cp, &g_pt, &q_pt, fb_sz, 8, 40_000)
                .expect("Semaev S3 Pure-IC must recover log");
            s3_ms += t0.elapsed().as_secs_f64() * 1e3;
            assert_eq!(g_pt.scalar_mul(&rec, &a_fe), q_pt);
            assert_eq!(rec, x_big);
        }
        println!("[W4a Semaev S3 Pure-IC 3-solves p=2017] wall_ms={s3_ms:.3}");
    }

    // 4b. Sparse Wiedemann mod n (b_cols=320) & StructuredGauss (cols=360)
    {
        let n_mod = 1_046_999u64;
        let b_cols = 320usize;
        let n_rows = 336usize;
        let mut rng = SplitMix64::new(0x571E_DEAA_2026);
        let secret_y: Vec<u64> = (0..b_cols).map(|_| rng.range(1, n_mod)).collect();
        let mut rows: Vec<Vec<(usize, u64)>> = Vec::with_capacity(n_rows);
        let mut rhs: Vec<u64> = Vec::with_capacity(n_rows);
        for r in 0..b_cols {
            let w = if r < 48 { 1 } else { 6 };
            let mut entries = vec![(r, rng.range(1, n_mod))];
            while entries.len() < w {
                let c = rng.uniform(b_cols as u64) as usize;
                if !entries.iter().any(|&(ec, _)| ec == c) {
                    entries.push((c, rng.range(1, n_mod)));
                }
            }
            entries.sort_unstable_by_key(|&(c, _)| c);
            let mut b_val = 0u64;
            for &(c, v) in &entries {
                b_val = addm(b_val, mulm(v, secret_y[c], n_mod), n_mod);
            }
            rows.push(entries);
            rhs.push(b_val);
        }
        for _ in b_cols..n_rows {
            let mut entries = Vec::with_capacity(6);
            while entries.len() < 6 {
                let c = rng.uniform(b_cols as u64) as usize;
                if !entries.iter().any(|&(ec, _)| ec == c) {
                    entries.push((c, rng.range(1, n_mod)));
                }
            }
            entries.sort_unstable_by_key(|&(c, _)| c);
            let mut b_val = 0u64;
            for &(c, v) in &entries {
                b_val = addm(b_val, mulm(v, secret_y[c], n_mod), n_mod);
            }
            rows.push(entries);
            rhs.push(b_val);
        }
        let t0 = Instant::now();
        let (sol, krylov, restarts, ops) =
            sparse_wiedemann_solve_mod_n(&rows, &rhs, b_cols, n_mod, 0x1234_5678)
                .expect("Wiedemann solve");
        let wied_ms = t0.elapsed().as_secs_f64() * 1e3;
        assert_eq!(sol, secret_y);
        println!(
            "[W4b Sparse Wiedemann 336x320] wall_ms={wied_ms:.3} krylov={krylov} restarts={restarts} ops={ops}"
        );

        let sg_cols = 360usize;
        let sg_secret: Vec<u64> = (0..sg_cols).map(|_| rng.range(1, n_mod)).collect();
        let mut sg_dense_rows: Vec<(Vec<u64>, u64)> = Vec::with_capacity(sg_cols + 20);
        for r in 0..(sg_cols + 20) {
            let mut d = vec![0u64; sg_cols];
            d[r % sg_cols] = rng.range(1, n_mod);
            for _ in 0..3 {
                let c = rng.uniform(sg_cols as u64) as usize;
                d[c] = rng.range(1, n_mod);
            }
            d[sg_cols - 1] = rng.range(1, n_mod);
            let mut rv = 0u64;
            for c in 0..sg_cols {
                if d[c] != 0 {
                    rv = addm(rv, mulm(d[c], sg_secret[c], n_mod), n_mod);
                }
            }
            sg_dense_rows.push((d, rv));
        }
        let t0 = Instant::now();
        let mut sg = StructuredGauss::new(sg_cols, n_mod);
        for (d, rv) in sg_dense_rows {
            let _ = sg.add_row(d, rv);
        }
        let sg_ms = t0.elapsed().as_secs_f64() * 1e3;
        assert_eq!(sg.pinned(sg_cols - 1), Some(sg_secret[sg_cols - 1]));
        println!(
            "[W4c StructuredGauss 380x360] wall_ms={sg_ms:.3} row_ops={} peak_nnz={}",
            sg.row_ops, sg.peak_nonzeros
        );
    }
}
