//! HyperSolver demo: solve the supersingular subgraph-search phase with a
//! (2,3)-isogeny ladder and verify the answer independently.
//!
//! Implements the ideas of Panny, Rueger, Sferlazza, Udovenko, *HyperSolver:
//! Asymptotically and Concretely Accelerating the Delfs–Galbraith Attack
//! using Isogeny Ladders* (Dec 2026): instead of a linear random walk in the
//! supersingular ℓ-isogeny graph, the search explores a two-dimensional
//! (2,3)-isogeny ladder whose nodes are pushouts, visiting each node with a
//! constant number of `F_p` ring operations.
//!
//! This demo runs on a toy characteristic (BigUint arithmetic; the paper's
//! 250+ bit GPU layer is a separate follow-up).  It:
//!
//! 1. picks a supersingular prime `p` and a non-trivial supersingular
//!    j-invariant `jE / F_{p^2}` (jE ∉ F_p);
//! 2. runs the ladder solver;
//! 3. reports the witness kind, path length and node count;
//! 4. verifies the solution independently (modular-polynomial path checks,
//!    point count for F_p witnesses, `Phi_l(j, j^p) = 0` for oriented ones).
//!
//! Run with:
//! ```sh
//! cargo run --release --example hypersolver_demo
//! ```

use cryptanalysis_suite::cryptanalysis::supersingular_ladder::{
    field::{find_nonresidue, Fp2},
    ladder::{hypersolver, verify_solution, LadderParams, Outcome},
    modular::instantiate_phi,
    poly,
};
use num_bigint::BigUint;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

/// Walk `steps` random 2-isogenies from a collision-point j-invariant to a
/// generic supersingular j-invariant.
fn walk_supersingular(
    p: &BigUint,
    nu: &BigUint,
    start: u64,
    steps: usize,
    rng: &mut StdRng,
) -> Fp2 {
    let mut j = Fp2::from_u64(p.clone(), nu.clone(), start, 0);
    for _ in 0..steps {
        let f = instantiate_phi(2, &j);
        let roots = poly::linear_factors(&f, p);
        j = roots[rng.gen_range(0..roots.len())].clone();
    }
    j
}

fn main() {
    // Toy characteristic: p = 1000003 = 3 mod 4 (j = 1728 supersingular).
    let p = BigUint::from(1000003u64);
    let nu = find_nonresidue(&p);
    let mut rng = StdRng::seed_from_u64(20261210);

    // A non-trivial input: walk away from the collision point j = 1728
    // until jE ∉ F_p.
    let mut j_e = walk_supersingular(&p, &nu, 1728, 3, &mut rng);
    let mut guard = 0;
    while j_e.in_fp() && guard < 200 {
        guard += 1;
        j_e = walk_supersingular(&p, &nu, 1728, 1, &mut rng);
        let f = instantiate_phi(2, &j_e);
        let roots = poly::linear_factors(&f, &p);
        j_e = roots[rng.gen_range(0..roots.len())].clone();
    }
    assert!(!j_e.in_fp(), "input must be non-trivial");

    println!("HyperSolver demo");
    println!("  p = {} ({} bits)", p, p.bits());
    println!("  input jE ∉ F_p (non-trivial supersingular instance)");

    let params = LadderParams { w: 8, h: 5 };
    println!("  ladder w = {}, h = {}", params.w, params.h);

    match hypersolver(&j_e, &params, &mut rng, 5) {
        Outcome::Found(sol) => {
            println!("  SOLVED in {} ladder(s)", sol.ladders_tried);
            println!("  witness kind: {:?}", sol.kind);
            println!("  path length: {} isogeny steps", sol.degrees.len());
            println!("  degrees: {:?}", sol.degrees);
            println!("  nodes visited (last ladder): {}", sol.nodes_visited);
            match verify_solution(&sol) {
                Ok(()) => println!(
                    "  VERIFIED: every path step is a genuine isogeny; \
                                 witness is an F_p-curve (point count p+1) or \
                                 Z[√−dp]-oriented (Phi_l(j, j^p) = 0)"
                ),
                Err(e) => {
                    eprintln!("  VERIFICATION FAILED: {e}");
                    std::process::exit(1);
                }
            }
        }
        Outcome::SmallEndomorphism { diagonal, j } => {
            println!(
                "  small endomorphism found at diagonal ({diagonal:?}) — \
                     a valid exit (paper Remark 3.1); route to vectorization"
            );
            let _ = j;
        }
        Outcome::Failed => {
            println!(
                "  no distinguished node in the ladder budget (retry with \
                     more ladders or a larger ladder)"
            );
        }
    }
}
