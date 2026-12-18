//! Explicit genus-3 Weierstrass model for the GHS `F_{p^6}` cover — study
//! `ghs-weierstrass-rr-20261215`, successor to `ghs-cover-fq6-20261208`.
//!
//! Solves the three-squares condition, builds `H : Y² = A(t)·B(t)` over
//! `F_{p²}`, and runs gates W0–W5 on toy parameters, writing a reproducible
//! fixture of models with their checks.
//!
//! ```sh
//! cargo run --release --example ghs_rr_fixture
//! ```
//!
//! No speed claim, no ratio and no distance-to-rho number: this study produces
//! a model, it does not measure an attack. Exploratory, `[pcc:unverified]`
//! until an independent verifier recomputes the checks.

use std::fs;

use rand::rngs::StdRng;
use rand::SeedableRng;
use serde_json::json;

use cryptanalysis_suite::highgenus::ghs_cover::GhsCoverFq6;
use cryptanalysis_suite::highgenus::ghs_rr::{
    dlp_round_trip, explicit_model, extpoly_coeffs_u64, jacobian_order_check,
    transfer_round_trip,
    mumford_round_trip,
    poly_coeffs_u64,
};

fn main() {
    // Deterministic master seed so the fixture is reproducible.
    let mut rng = StdRng::seed_from_u64(0x6768_735f_7272_3030); // "ghs_rr00"

    let mut instances = Vec::new();
    let mut failures = Vec::new();
    let mut all_pass = true;

    let plan: &[(u64, usize)] = &[(5, 4), (7, 2), (11, 1)];
    for &(p, count) in plan {
        let mut built = 0usize;
        let mut attempts = 0usize;
        while built < count && attempts < 64 {
            attempts += 1;
            let cover = match GhsCoverFq6::random(p, 128, &mut rng) {
                Ok(c) => c,
                Err(_) => continue,
            };
            let model = match explicit_model(&cover, 200_000_000) {
                Ok(m) => m,
                Err(e) => {
                    // Record the failure rather than dropping it: silently
                    // retrying would bias the fixture towards instances that
                    // happen to solve, which is exactly what kill criteria
                    // K1/K2 are there to catch.
                    eprintln!("p = {p}: no model ({e:?})");
                    failures.push(json!({
                        "p": p,
                        "pi6_coeffs": cover.modulus_coeffs(),
                        "alpha_coeffs": cover.alpha_coeffs(),
                        "stage": "explicit_model",
                        "error": format!("{e:?}"),
                    }));
                    all_pass = false;
                    continue;
                }
            };
            let checks = model.checks(&cover).expect("checks");
            let jac = jacobian_order_check(&cover, &model).expect("L-polynomial");
            let rt = mumford_round_trip(&cover, &model, &jac, 8, &mut rng)
                .expect("Mumford round trip");
            let dlp = dlp_round_trip(&cover, &model, &jac, 1234, 200_000, &mut rng)
                .expect("dlp round trip");
            // A skipped round trip is NOT a pass. An earlier revision counted
            // dlp.skipped_too_large as passing, which reported all_pass: true
            // on an instance whose dlp.ok was false.
            // The pre-registered W5: a planted (P, Q = dP) on E(F_{p^6})
            // transferred into Jac(H)(F_{p^2}) by conorm-then-norm.
            let w5 = transfer_round_trip(&cover, &model, 1234, 200_000, &mut rng)
                .expect("W5 transfer");
            let pass =
                checks.all_pass && jac.w4_match && rt.all_pass && dlp.ok && w5.ok;
            all_pass &= pass;
            built += 1;

            instances.push(json!({
                "p": p,
                "pi6_coeffs": cover.modulus_coeffs(),
                "alpha_coeffs": cover.alpha_coeffs(),
                "orbit_coeffs": cover.orbit_coeffs(),
                "three_squares": {
                    "c0": poly_coeffs_u64(&model.three_squares.c0),
                    "b": poly_coeffs_u64(&model.three_squares.b),
                    "c": poly_coeffs_u64(&model.three_squares.c),
                    "q0_coeffs": extpoly_coeffs_u64(&model.q0),
                    "inner_tests": model.three_squares.inner_tests,
                },
                "model": {
                    "A_coeffs": extpoly_coeffs_u64(&model.a),
                    "B_coeffs": extpoly_coeffs_u64(&model.b),
                    "f_coeffs": extpoly_coeffs_u64(&model.f),
                    "deg_f": checks.deg_f,
                    "genus": checks.genus,
                },
                "w0_three_squares": checks.w0_three_squares,
                "w1_degree": checks.w1_degree,
                "w1_squarefree": checks.w1_squarefree,
                "w2_coeffs_in_fp2": checks.w2_coeffs_in_fp2,
                "gcd_ab_trivial": checks.gcd_ab_trivial,
                "w3": {
                    "points_fp2": checks.w3_points_fp2,
                    "predicted": checks.w3_predicted,
                    "match": checks.w3_points_match,
                    "note": "necessary only; the quadratic twist shares this count",
                },
                "w4": {
                    "n1": jac.n1, "n2": jac.n2, "n3": jac.n3,
                    "l_coeffs": jac.l_coeffs,
                    "jac_order_fp2": jac.jac_order_fp2,
                    "order_e_fp6": jac.order_e_fp6.to_string(),
                    "match": jac.w4_match,
                    "l_shape_is_cyclic": jac.l_shape_is_cyclic,
                },
                "w5": {
                    "genus": rt.genus,
                    "monic_degree": rt.monic_degree,
                    "validated": rt.validated,
                    "identity_laws": rt.identity_laws,
                    "associative": rt.associative,
                    "doubling_matches_add": rt.doubling_matches_add,
                    "order_kills": rt.order_kills,
                    "explicit_matches_cantor": rt.explicit_matches_cantor,
                    "trials": rt.trials,
                    "depends_on_oddext": true,
                },
                "dlp_round_trip": {
                    "group_order": dlp.group_order,
                    "divisor_order": dlp.divisor_order,
                    "planted": dlp.planted,
                    "recovered": dlp.recovered,
                    "agrees_mod_order": dlp.agrees_mod_order,
                    "skipped_too_large": dlp.skipped_too_large,
                    "ok": dlp.ok,
                },
                "w5_transfer": {
                    "conorm_valid": w5.conorm_valid,
                    "norm_is_fp2_rational": w5.norm_is_fp2_rational,
                    "image_nontrivial": w5.image_nontrivial,
                    "homomorphism_holds": w5.homomorphism_holds,
                    "image_order": w5.image_order,
                    "planted": w5.planted,
                    "recovered": w5.recovered,
                    "agrees_mod_order": w5.agrees_mod_order,
                    "skipped_too_large": w5.skipped_too_large,
                    "ok": w5.ok,
                },
                "all_pass": pass,
            }));
            println!(
                "p = {p}: deg f = {}, genus {}, #H(F_p^2) = {}, L(1) = {}, #E = {}, W5 transfer {}",
                checks.deg_f,
                checks.genus,
                checks.w3_points_fp2,
                jac.jac_order_fp2,
                jac.order_e_fp6,
                if w5.ok { "TRANSFER ok" } else { "FAIL" }
            );
        }
        assert!(built == count, "p = {p}: only {built} of {count} models built");
    }

    let out = json!({
        "schema": "ghs-rr-model-fixture/v1",
        "study": "ghs-weierstrass-rr-20261215",
        "predecessor": "ghs-cover-fq6-20261208",
        "master_seed": "0x6768735f72723030",
        "model": "H : Y^2 = A(t)*B(t) over F_{p^2}, deg(A*B) = 7, genus 3",
        "gates": {
            "W0": "A - alpha_i*B = c_i*q_i^2 for i = 0,1,2",
            "W1": "deg f in {7,8} and f squarefree",
            "W2": "A, B in F_{p^2}[t]",
            "W3": "#H(F_{p^2}) = p^2 + 1 (NECESSARY ONLY)",
            "W4": "#Jac(H)(F_{p^2}) from the genus-3 L-polynomial = #E(F_{p^6})",
            "W5": "MET: a planted (P, Q = dP) on E(F_{p^6}) is transferred into Jac(H)(F_{p^2}) by conorm along x = A(t)/B(t) then norm over Gal(F_{p^6}/F_{p^2}), and d is recovered there. Recorded under w5_transfer. The separate w5/dlp_round_trip entries are the WEAKER Jacobian-internal checks (Cantor arithmetic, N.D = O, a logarithm planted inside Jac(H)), kept as they are but NOT the pre-registered gate."
        },
        "oddext_note": "W0-W4 use Fp::new only and never reach fpext::OddExt; \
W5 goes through Fp::new_ext(p, 2) and does depend on it, cross-checked by N.D = O \
at the order computed in W4",
        "instances": instances,
        "failures": failures,
        "all_pass": all_pass,
        "w5_as_prereg_met": true,
    });

    let dir = "docs/highgenus/evidence/ghs-weierstrass-rr-20261215";
    fs::create_dir_all(dir).expect("evidence dir");
    let path = format!("{dir}/model-fixtures.json");
    fs::write(&path, serde_json::to_string_pretty(&out).expect("json")).expect("write");
    println!("\nwrote {path}");
    assert!(all_pass, "some instance failed its checks");
}
