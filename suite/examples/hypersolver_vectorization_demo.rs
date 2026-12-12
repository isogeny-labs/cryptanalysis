//! HyperSolver §4 vectorization demo: a meet-in-the-middle over action
//! boxes that finds the horizontal `F_p`-isogeny path between the two
//! `F_p`-rational supersingular curves left by the Delfs–Galbraith search
//! phase (the second phase of the attack; the first is the ladder demo).
//!
//! Implements the ideas of Panny, Rueger, Sferlazza, Udovenko, *HyperSolver:
//! Asymptotically and Concretely Accelerating the Delfs–Galbraith Attack
//! using Isogeny Ladders* (Dec 2026), §4, Definition 4.1 / Algorithm 3: from
//! each endpoint grow an action box — a breadth-first exploration of the
//! supersingular (2,3)-isogeny graph through `F_p`-rational steps, with
//! per-prime step budgets — until the two boxes share a node; the shared
//! node splices the two first-found paths into one horizontal path.
//!
//! This demo runs on a toy characteristic (BigUint arithmetic; the paper's
//! 250+ bit GPU layer is a separate follow-up).  It:
//!
//! 1. picks a supersingular prime `p = 999983` (`11 mod 12`, so
//!    `j = 1728` is supersingular and the `F_p`-rational (2,3)-graph is
//!    rich);
//! 2. builds a seeded random `F_p`-rational walk as the fixture standing
//!    in for the two Delfs–Galbraith endpoints;
//! 3. runs the meet-in-the-middle with budgets equal to the walk's
//!    per-prime step counts and box depth half the walk (the midpoint
//!    collision is then guaranteed);
//! 4. verifies the spliced path independently (every step must satisfy
//!    `Phi_l(j_i, j_(i+1)) = 0`).
//!
//! Run with:
//! ```sh
//! cargo run --release --example hypersolver_vectorization_demo
//! ```

use cryptanalysis_suite::cryptanalysis::supersingular_ladder::{
    field::find_nonresidue,
    vectorization::{fp_l_neighbours, mitm_path, random_fp_walk, verify_path, VecParams},
};
use num_bigint::BigUint;

fn main() {
    // Toy characteristic: p = 999983 = 11 mod 12.  p = 3 mod 4, so
    // j = 1728 is supersingular and every isogeny neighbour of the walk
    // stays supersingular; p = 2 mod 3 keeps the F_p-rational (2,3)-graph
    // well connected at 1728.
    let p = BigUint::from(999983u64);
    let nu = find_nonresidue(&p);

    println!("HyperSolver vectorization demo (paper §4, Algorithm 3)");
    println!("  p = {} ({} bits, p = 11 mod 12)", p, p.bits());

    // Fixture: a seeded random F_p-rational walk standing in for the two
    // Delfs–Galbraith walk endpoints E_1, E_2 of the full pipeline.
    let depth = 8;
    let walk = random_fp_walk(&p, &nu, depth, 20261211).expect("fixture walk");
    println!(
        "  fixture walk: {} steps, degrees {:?}, endpoints F_p-rational: {}",
        depth,
        walk.degrees,
        walk.start().in_fp() && walk.end().in_fp()
    );

    // Action-box parameters: budgets = the walk's per-prime step counts
    // (so the walk itself is a valid exploration of both boxes), box depth
    // = half the walk (the midpoint collision is then guaranteed), and a
    // generous node cap.
    let params = VecParams {
        budgets: walk.prime_counts(),
        max_depth: depth.div_ceil(2),
        node_budget: 100_000,
    };
    println!(
        "  action boxes: budgets {:?}, depth {}, node budget {}",
        params.budgets, params.max_depth, params.node_budget
    );

    // The action sets at the start node: the F_p-rational roots of
    // Phi_2(X, j) and Phi_3(X, j) (the j-invariant-level superset of the
    // paper's oriented ideal actions).
    let nbrs2 = fp_l_neighbours(2, walk.start()).expect("level 2 supported");
    let nbrs3 = fp_l_neighbours(3, walk.start()).expect("level 3 supported");
    println!(
        "  action sets at the start node: {} F_p-rational 2-neighbours, {} F_p-rational 3-neighbours",
        nbrs2.len(),
        nbrs3.len()
    );

    match mitm_path(walk.start(), walk.end(), &params) {
        Ok((path, degrees)) => {
            println!(
                "  MITM found a horizontal path of {} isogeny steps from j_start to j_end",
                degrees.len()
            );
            println!("  degrees: {:?}", degrees);
            match verify_path(&path, &degrees) {
                Ok(()) => println!(
                    "  VERIFIED: every step is a genuine isogeny \
                     (Phi_l(j_i, j_(i+1)) = 0 over F_{{p^2}})"
                ),
                Err(e) => {
                    eprintln!("  VERIFICATION FAILED: {e}");
                    std::process::exit(1);
                }
            }
        }
        Err(e) => {
            eprintln!("  MITM failed: {e}");
            std::process::exit(1);
        }
    }
}
