//! End-to-end integration test for the non-enumerative Zhang L[1/2] GPU + Rust
//! pipeline (`ecc2k130_l12_gpu_e2e` + `ecc2k130/build/ecdlp/ecdlp-e2e`).

use cryptanalysis_suite::cryptanalysis::ecc2k130_l12_gpu_e2e::{
    eval_section7_phases_via_ecdlp_e2e, run_zhang_gpu_e2e_verification, SeedManifestV1,
};

#[test]
fn siegel_lll_2d_hard_phase_rust_and_cuda_f64_and_dyadic_parity() {
    use cryptanalysis_suite::binary_ecc::f2m::F2mElement;
    use cryptanalysis_suite::cryptanalysis::ecc2k130_l12_exponents::RationalQuadratic;
    use cryptanalysis_suite::cryptanalysis::ecc2k130_l12_pack::{PackedAxis, PackedTerm};
    use cryptanalysis_suite::cryptanalysis::ecc2k130_l12_packphase::packed_term_to_phase;
    use cryptanalysis_suite::cryptanalysis::ecc2k130_l12_scalar_crt::digit_eval_mod;
    use cryptanalysis_suite::cryptanalysis::ecc2k130_l12_section7_bridge::{
        evaluate_phase_box_section7_certified, Section7BoxConfig,
    };
    use num_bigint::BigInt;
    use num_rational::BigRational;

    let r = |n: i64| BigRational::from_integer(BigInt::from(n));
    let quad = |c0: i64, lin: [i64; 2], q: [[i64; 2]; 2]| RationalQuadratic {
        c0: r(c0),
        linear: vec![r(lin[0]), r(lin[1])],
        q: vec![vec![r(q[0][0]), r(q[0][1])], vec![r(q[1][0]), r(q[1][1])]],
    };
    let term = PackedTerm {
        axes: vec![PackedAxis { low: -1, len: 3 }, PackedAxis { low: 0, len: 2 }],
        t_exp: quad(1, [0, 0], [[1, 1], [0, 0]]),
        g_exp: quad(1, [0, 0], [[0, 0]; 2]),
        u_exp: vec![],
        theta_exp: vec![],
        theta_pair_exp: vec![],
        lambda_exp: quad(0, [0, 1], [[0, 0]; 2]),
    };
    let bases = vec![
        F2mElement::from_bit_positions(&[1], 5),
        F2mElement::from_bit_positions(&[0, 2, 4], 5),
        F2mElement::from_bit_positions(&[1, 2, 3], 5),
    ];
    let ell = 29u64;
    let gen = 2u64;
    let digits: Vec<u64> = bases.iter().map(|b| digit_eval_mod(b, 5, 2, ell)).collect();
    let cfg = Section7BoxConfig {
        precision: 2,
        taylor_order: 20,
        pi_ratio_override: None,
        retention_bound_override: None,
    };

    // Test the previously-aliasing u=13 phase across naive, Rust Siegel-LLL,
    // CUDA ecdlp-e2e f64, and CUDA ecdlp-e2e 256-bit Q64.192 dyadic:
    let phase = packed_term_to_phase(&term, ell, gen, &digits, 13).unwrap();
    let naive = phase.naive_sum();
    let (s7_rust, _) = evaluate_phase_box_section7_certified(&phase, &cfg).unwrap();
    let bin = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../ecc2k130/build/ecdlp/ecdlp-e2e");
    let (v_f64, _) = eval_section7_phases_via_ecdlp_e2e(&[phase.clone()], &cfg, false, &bin).unwrap();
    let (v_dy, _) = eval_section7_phases_via_ecdlp_e2e(&[phase], &cfg, true, &bin).unwrap();

    let err_rust = (s7_rust.re - naive.0).hypot(s7_rust.im - naive.1);
    let err_f64 = (v_f64[0].0 - naive.0).hypot(v_f64[0].1 - naive.1);
    let err_dy = (v_dy[0].0 - naive.0).hypot(v_dy[0].1 - naive.1);
    let diff_f64_dy = (v_f64[0].0 - v_dy[0].0).hypot(v_f64[0].1 - v_dy[0].1);
    println!(
        "2D u=13 parity: naive=({:+.8},{:+.8}) err_rust={err_rust:.3e} err_f64={err_f64:.3e} err_dy={err_dy:.3e} |f64-dyadic|={diff_f64_dy:.3e}",
        naive.0, naive.1
    );
    assert!(err_rust < 1e-6, "Rust Siegel-LLL error {err_rust}");
    assert!(err_f64 < 1e-6, "ecdlp-e2e f64 error {err_f64}");
    assert!(err_dy < 1e-6, "ecdlp-e2e Q64.192 dyadic error {err_dy}");
    assert!(diff_f64_dy < 1e-12, "f64 vs Q64.192 dyadic drift {diff_f64_dy}");
}

#[test]
fn zhang_gpu_e2e_full_non_enumerative_pipeline_and_seed_replay() {
    let m1 = SeedManifestV1::frozen_default();
    let m2 = SeedManifestV1::frozen_default();
    assert_eq!(m1.schema, "isogeny-labs/experiment-seeds/v1");
    assert_eq!(
        m1.draw_u64("target_scalars", 0),
        m2.draw_u64("target_scalars", 0),
        "seed stream must be deterministic"
    );

    let rep = run_zhang_gpu_e2e_verification().expect("e2e verification run");

    assert!(rep.cuda_self_verify_ok);
    assert_eq!(rep.solved_cases.len(), 8);
    assert_eq!(rep.absent_controls_verified, 2);
    assert!(rep.section5_to_7_1d_f64_match);
    assert_eq!(rep.section5_to_7_2d_direct_hex, "0x5");
    assert_eq!(rep.section5_to_7_2d_f64_hex, "0x5");
    assert!(!rep.section5_to_7_2d_dyadic_hex.is_empty());
    assert!(rep.aa_replay_identical);
    assert!(rep.ecc2k130_stage_ok);
    assert!(!rep.batch_f64_stats.dyadic_used);
    assert!(rep.batch_dyadic_stats.dyadic_used);

    println!(
        "Zhang GPU e2e verified: mode={} (cuda_devices={}), solved={:?}, 2D_f64={} (queries={}, {:.2} ms), 2D_dyadic={} (queries={}, {:.2} ms), aa_replay={}",
        rep.provenance.execution_mode,
        rep.provenance.cuda_device_count,
        rep.solved_cases,
        rep.section5_to_7_2d_f64_hex,
        rep.batch_f64_stats.num_queries,
        rep.batch_f64_stats.kernel_or_host_ns as f64 / 1e6,
        rep.section5_to_7_2d_dyadic_hex,
        rep.batch_dyadic_stats.num_queries,
        rep.batch_dyadic_stats.kernel_or_host_ns as f64 / 1e6,
        rep.aa_replay_identical,
    );
}
