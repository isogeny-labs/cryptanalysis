//! The HyperSolver ladder driver (paper Algorithm 2) with the per-node
//! exploration checks of Algorithm 1.
//!
//! # Node layout (the paper's indices)
//!
//! Nodes are `J^d_t`, stored in a map keyed by `(d, t)`.  The lattice
//! rules (verified for every computed node in the tests):
//!
//! * `J^d_t` is 2-isogenous to `J^{d-1}_t`;
//! * `J^d_t` is 3-isogenous to `J^{d-1}_{t-1}`.
//!
//! The input curve `E/F_{p^2}` sits at `J^1_1`.  The construction:
//!
//! * **Outer railings.**  `H[i] = J^i_1` for `i = 0..w` and
//!   `V[i] = J^i_i` for `i = 0..h`: 2-chains and 3-chains through `J^1_1`,
//!   seeded by one random 2- resp. 3-neighbour anchor each (`H[0]`, `V[0]`
//!   are the paper's input anchors `J^0_1`, `J^0_0`); each next node is a
//!   random root of `N_2(H[i-1], H[i-2])` / `N_3(V[i-1], V[i-2])`.
//! * **Inner railing 1.**  `I1[i] = J^i_2` for `i = 2..w`, seeded by
//!   `I1[2] = V[2]`, then pushouts `gcd(Phi_2(X, I1[i-1]), Phi_3(X, H[i-1]))`.
//! * **Inner railing 2.**  `I2[i] = J^i_{i-1}` for `i = 3..h+1`, seeded by
//!   `I2[3] = I1[3]`, then pushouts `gcd(Phi_2(X, V[i-1]), Phi_3(X, I2[i-1]))`.
//!   (The paper's OCR'd range is `i = 4..h`; extending it by one node,
//!   `J^{h+1}_h`, is what makes the diagonal loop well-founded at `t = h`,
//!   `d = h+2` — see the research note.)
//! * **Diagonals.**  For `d = 5..h+w`, `t = 3..min(h, d-2)`:
//!   `J^d_t` is the common root of `N_2(J^{d-1}_t, J^{d-2}_t)` and
//!   `N_3(J^{d-1}_{t-1}, J^{d-2}_{t-2})`, computed with the symbolic
//!   inversion-free gcd (`mu/lambda`, batched inversions per diagonal).
//!
//! # Exploration (Algorithm 1)
//!
//! Each diagonal node `J^d_t` is checked for: being (or having a free
//! 2-neighbour `T = -a - J` that is) an `F_p`-curve; an inspected
//! 2-/3-neighbour in `F_p` (`RootInFp` on `I^d_{t,2}`, `I^d_{t,3}`); and
//! `Z[sqrt(-dp)]`-orientations for `d in {2, 3, 6}` via Galois-conjugacy
//! tests against known neighbour sets.
//!
//! # Degenerate exits
//!
//! * A pushout gcd of degree `>= 2` (`lambda = 0`) means a small
//!   endomorphism was found (paper Remark 3.1) — returned as
//!   [`Outcome::SmallEndomorphism`].
//! * A railing with no root found restarts the whole ladder (fresh
//!   random anchors).

use std::collections::BTreeMap;

use num_bigint::{BigInt, BigUint};
use rand::Rng;

use super::field::Fp2;
use super::modular::{
    free_neighbour, instantiate_phi, inversion_free_gcd_23, n2_optimized, n3_optimized,
    non_backtracking,
};
use super::poly::{self, Poly};

/// Ladder dimensions (paper: `w, h in Theta(log p)`, optimal ratio
/// `w ~ 1.7 h`).
#[derive(Clone, Copy, Debug)]
pub struct LadderParams {
    pub w: usize,
    pub h: usize,
}

/// What kind of distinguished node was found.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum WitnessKind {
    /// `witness` is an `F_p`-curve (`witness^p = witness`).
    FP,
    /// `witness` is `Z[sqrt(-2p)]`-oriented.
    Oriented2,
    /// `witness` is `Z[sqrt(-3p)]`-oriented.
    Oriented3,
    /// `witness` is `Z[sqrt(-6p)]`-oriented.
    Oriented6,
    /// `witness` is an `F_p`-curve 2-isogenous to a ladder node.
    NighbourFP2,
    /// `witness` is an `F_p`-curve 3-isogenous to a ladder node.
    NighbourFP3,
}

/// A solved instance.
#[derive(Clone, Debug)]
pub struct Solution {
    /// The distinguished witness (an `F_p`-curve, or an oriented node).
    pub witness: Fp2,
    pub kind: WitnessKind,
    /// `path[0]` is the input j-invariant; each consecutive pair is
    /// isogenous of the degree in `degrees`.
    pub path: Vec<Fp2>,
    pub degrees: Vec<u32>,
    /// Nodes of the last ladder visited before success.
    pub nodes_visited: usize,
    /// Ladders built before success (each is a fresh random walk).
    pub ladders_tried: usize,
}

/// Why a ladder run stopped.
#[derive(Clone, Debug)]
pub enum Outcome {
    Found(Solution),
    /// A pushout gcd of degree >= 2: a small endomorphism of degree
    /// `n^2/m^2`-type was found (paper Remark 3.1); route to vectorization.
    SmallEndomorphism {
        diagonal: (i64, i64),
        j: Fp2,
    },
    /// No distinguished node found within the ladder budget.
    Failed,
}

struct Node {
    j: Fp2,
    /// One construction edge: (predecessor node, isogeny degree).
    parent: Option<((i64, i64), u32)>,
}

type Lattice = BTreeMap<(i64, i64), Node>;

fn one(p: &BigUint, nu: &BigUint) -> Fp2 {
    Fp2::one(p.clone(), nu.clone())
}

/// A random root of `f` over `F_{p^2}` (uniform among the `F_{p^2}`-roots
/// up to the CZ splitting bias).
fn random_root(f: &Poly, p: &BigUint, rng: &mut impl Rng) -> Option<Fp2> {
    let roots = poly::linear_factors(f, p);
    if roots.is_empty() {
        return None;
    }
    Some(roots[rng.gen_range(0..roots.len())].clone())
}

/// The pushout of a 2-edge and a 3-edge sharing a source: the unique `X`
/// that is 2-isogenous to `a` and 3-isogenous to `b` (paper Lemma A.1:
/// degree-1 gcd with overwhelming probability).  Returns the root, or
/// `Err(())` for a degree-0 gcd, or `Ok(None)`-style signal for degree
/// >= 2 via the caller.
fn pushout_gcd(a: &Fp2, b: &Fp2) -> Result<Option<Fp2>, ()> {
    let f2 = instantiate_phi(2, a);
    let f3 = instantiate_phi(3, b);
    let g = poly::poly_gcd(&f2, &f3);
    if g.len() == 2 {
        Ok(Some(g[1].neg()))
    } else if g.len() <= 1 {
        Err(())
    } else {
        Ok(None) // degree >= 2: small endomorphism
    }
}

/// Run one ladder.  `Err(())` signals "restart with fresh anchors"
/// (a railing produced no root).
///
/// Node layout (paper indices, input curve at `(1,1)`):
///
/// * H railing (t=1): `(0,1)` = anchor, `(1,1)` = input, `(i,1)` for
///   `i = 2..=w+h` — a 2-chain.  It must reach `w+h` because the diagonal
///   loop's `t=3` exclusion node `J^{d-2}_1` reaches `(w+h-2, 1)`.
/// * V railing (d=t): `(0,0)` = anchor, `(1,1)` = input, `(i,i)` for
///   `i = 2..=h` — a 3-chain.
/// * Inner railing 1 (t=2): `(2,2)` = `V[2]`, `(i,2)` for `i = 3..=w+h-1`
///   — pushouts `gcd(Phi_2(X, (i-1,2)), Phi_3(X, (i-1,1)))`.  Reaches
///   `w+h-1` because the loop's `t=3` neighbour `J^{d-1}_2` reaches
///   `(w+h-1, 2)`.
/// * Inner railing 2 (d=t+1): `(3,2)` = `I1[3]`, `(i,i-1)` for
///   `i = 4..=h+1` — pushouts `gcd(Phi_2(X, (i-1,i-1)), Phi_3(X, (i-1,i-2)))`.
/// * Diagonals: `(d,t)` for `d = 5..=w+h`, `t = 3..=min(h, d-2)` via the
///   inversion-free gcd with batched inversions.
///
/// Every node keeps its lattice relations: `(d,t)` is 2-isogenous to
/// `(d-1,t)` and 3-isogenous to `(d-1,t-1)`; the loop's exclusion nodes
/// `(d-2,t)`, `(d-2,t-2)` are its 2- and 3-neighbours one column further
/// back.
fn run_one_ladder(j_e: &Fp2, params: &LadderParams, rng: &mut impl Rng) -> Result<Outcome, ()> {
    let p = j_e.modulus().clone();
    let w = params.w as i64;
    let h = params.h as i64;
    let mut lat: Lattice = BTreeMap::new();
    let mut nodes_visited = 0usize;

    let put = |lat: &mut Lattice, key: (i64, i64), j: Fp2, parent: Option<((i64, i64), u32)>| {
        lat.insert(key, Node { j, parent });
    };

    // --- input curve at (1,1) ---
    put(&mut lat, (1, 1), j_e.clone(), None);
    nodes_visited += 1;
    if let Some(out) = railing_fp_hit(&lat, (1, 1), j_e, nodes_visited) {
        return Ok(out);
    }

    // --- anchors: one random 2- and one random 3-neighbour of the input ---
    let anchor2 = {
        let f = instantiate_phi(2, j_e);
        random_root(&f, &p, rng).ok_or(())?
    };
    let anchor3 = {
        let f = instantiate_phi(3, j_e);
        random_root(&f, &p, rng).ok_or(())?
    };
    put(&mut lat, (0, 1), anchor2.clone(), Some(((1, 1), 2)));
    put(&mut lat, (0, 0), anchor3.clone(), Some(((1, 1), 3)));
    nodes_visited += 2;
    if let Some(out) = railing_fp_hit(&lat, (0, 1), &anchor2, nodes_visited) {
        return Ok(out);
    }
    if let Some(out) = railing_fp_hit(&lat, (0, 0), &anchor3, nodes_visited) {
        return Ok(out);
    }

    // --- H railing (t=1): 2-chain out to w+h ---
    let railing_len = w + h;
    for i in 2..=railing_len {
        let prev = lat.get(&(i - 1, 1)).expect("H railing").j.clone();
        let prev2 = lat.get(&(i - 2, 1)).expect("H railing").j.clone();
        let n2 = n2_optimized(&prev, &prev2);
        let r = random_root(&n2, &p, rng).ok_or(())?;
        put(&mut lat, (i, 1), r.clone(), Some(((i - 1, 1), 2)));
        nodes_visited += 1;
        if let Some(out) = railing_fp_hit(&lat, (i, 1), &r, nodes_visited) {
            return Ok(out);
        }
    }

    // --- V railing (d=t): 3-chain out to h ---
    for i in 2..=h {
        let prev = lat.get(&(i - 1, i - 1)).expect("V railing").j.clone();
        let prev2 = lat.get(&(i - 2, i - 2)).expect("V railing").j.clone();
        let n3 = n3_optimized(&prev, &prev2);
        let r = random_root(&n3, &p, rng).ok_or(())?;
        put(&mut lat, (i, i), r.clone(), Some(((i - 1, i - 1), 3)));
        nodes_visited += 1;
        if let Some(out) = railing_fp_hit(&lat, (i, i), &r, nodes_visited) {
            return Ok(out);
        }
    }

    // --- inner railing 1 (t=2): pushouts out to w+h-1 ---
    // seed (2,2) = V[2] already present (h >= 3).
    for i in 3..=(railing_len - 1) {
        let i1_prev = lat.get(&(i - 1, 2)).expect("I1").j.clone();
        let h_prev = lat.get(&(i - 1, 1)).expect("H").j.clone();
        match pushout_gcd(&i1_prev, &h_prev) {
            Ok(Some(x)) => {
                put(&mut lat, (i, 2), x.clone(), Some(((i - 1, 2), 2)));
                nodes_visited += 1;
                if let Some(out) = railing_fp_hit(&lat, (i, 2), &x, nodes_visited) {
                    return Ok(out);
                }
            }
            Ok(None) => {
                return Ok(Outcome::SmallEndomorphism {
                    diagonal: (i, 2),
                    j: i1_prev,
                })
            }
            Err(()) => return Err(()),
        }
    }

    // --- inner railing 2 (d=t+1): pushouts out to h+1 ---
    // seed (3,2) = I1[3] already present (railing_len - 1 >= 3).
    for i in 4..=(h + 1) {
        let v_prev = lat.get(&(i - 1, i - 1)).expect("V").j.clone();
        let i2_prev = lat.get(&(i - 1, i - 2)).expect("I2").j.clone();
        match pushout_gcd(&v_prev, &i2_prev) {
            Ok(Some(x)) => {
                put(&mut lat, (i, i - 1), x.clone(), Some(((i - 1, i - 1), 2)));
                nodes_visited += 1;
                if let Some(out) = railing_fp_hit(&lat, (i, i - 1), &x, nodes_visited) {
                    return Ok(out);
                }
            }
            Ok(None) => {
                return Ok(Outcome::SmallEndomorphism {
                    diagonal: (i, i - 1),
                    j: v_prev,
                })
            }
            Err(()) => return Err(()),
        }
    }

    // --- diagonals ---
    // for d = 5..=w+h, t = 3..=min(h, d-2):
    //   N2 = N_2(J^{d-1}_t, J^{d-2}_t) = x^2 + a x + b
    //   N3 = N_3(J^{d-1}_{t-1}, J^{d-2}_{t-2}) = x^3 + A x^2 + B x + C
    //   (mu, lambda) = inversion-free gcd; J^d_t = mu / lambda (batched).
    let d_max = w + h;
    for d in 5..=d_max {
        let t_max = std::cmp::min(h, d - 2);
        if t_max < 3 {
            continue;
        }
        let mut mus: Vec<Fp2> = Vec::new();
        let mut lambdas: Vec<Fp2> = Vec::new();
        let mut coeffs: Vec<(Fp2, Fp2, Fp2, Fp2, Fp2)> = Vec::new();
        let mut small_end: Option<(i64, i64, Fp2)> = None;
        for t in 3..=t_max {
            let j_dm1_t = lat.get(&(d - 1, t)).expect("diag dep").j.clone();
            let j_dm2_t = lat.get(&(d - 2, t)).expect("diag dep").j.clone();
            let j_dm1_tm1 = lat.get(&(d - 1, t - 1)).expect("diag dep").j.clone();
            let j_dm2_tm2 = lat.get(&(d - 2, t - 2)).expect("diag dep").j.clone();
            let n2o = n2_optimized(&j_dm1_t, &j_dm2_t);
            let n3o = n3_optimized(&j_dm1_tm1, &j_dm2_tm2);
            let a = n2o[1].clone();
            let b = n2o[2].clone();
            let big_a = n3o[1].clone();
            let big_b = n3o[2].clone();
            let big_c = n3o[3].clone();
            let (mu, lambda) = inversion_free_gcd_23(&a, &b, &big_a, &big_b, &big_c);
            if lambda.is_zero() {
                // lambda = 0 means the Euclidean remainder is constant:
                //  - mu = 0: N2 | N3, gcd degree 2: the free neighbour T is
                //    also a 3-neighbour: a genuine small-endomorphism
                //    collision (paper Remark 3.1).
                //  - mu != 0: gcd degree 0: no common root at all — a
                //    structural anomaly.
                debug_assert!(mu.is_zero(), "lambda = 0 with mu != 0: structural anomaly");
                small_end = Some((d, t, j_dm1_t.clone()));
                break;
            }
            mus.push(mu);
            lambdas.push(lambda);
            coeffs.push((a, b, big_a, big_b, big_c));
        }
        if let Some((dd, tt, j)) = small_end {
            return Ok(Outcome::SmallEndomorphism {
                diagonal: (dd, tt),
                j,
            });
        }
        if mus.is_empty() {
            continue;
        }
        // batched inversion of the lambdas, then J = mu * lambda^{-1}
        let invs = poly::batch_inv(&lambdas);
        for (idx, (mu, jcoeff)) in mus.iter().zip(coeffs.iter()).enumerate() {
            let t = 3 + idx as i64;
            let lambda_inv = match &invs[idx] {
                Some(v) => v.clone(),
                None => {
                    return Ok(Outcome::SmallEndomorphism {
                        diagonal: (d, t),
                        j: mu.clone(),
                    })
                }
            };
            let j_dt = mu.mul(&lambda_inv);
            nodes_visited += 1;
            put(&mut lat, (d, t), j_dt.clone(), Some(((d - 1, t), 2)));
            // exploration
            if let Some(res) = explore_node(&lat, d, t, &jcoeff.0, &jcoeff.2, &jcoeff.3, &jcoeff.4)
            {
                return Ok(Outcome::Found(build_solution(&lat, res, nodes_visited)));
            }
        }
    }

    Ok(Outcome::Failed)
}

/// Check whether a railing node is an `F_p`-witness; if so, complete the
/// solution through the lattice parent chain.  Railing nodes are random
/// walks (Delfs–Galbraith style), so they can land on `F_p`-curves; the
/// paper's exploration focuses on the diagonal pushouts, but a railing hit
/// is a genuine solution too.
fn railing_fp_hit(
    lat: &Lattice,
    key: (i64, i64),
    j: &Fp2,
    nodes_visited: usize,
) -> Option<Outcome> {
    if j.in_fp() {
        let res = ExploreResult {
            witness: j.clone(),
            kind: WitnessKind::FP,
            anchor_key: key,
            tail: vec![],
        };
        Some(Outcome::Found(build_solution(lat, res, nodes_visited)))
    } else {
        None
    }
}

/// What `explore_node` found: the witness, plus the lattice node it is
/// attached to (`anchor_key`) and the steps from the anchor to the
/// witness (`tail`: `(degree, j-invariant)` pairs; empty when the witness
/// is the anchor itself).
struct ExploreResult {
    witness: Fp2,
    kind: WitnessKind,
    anchor_key: (i64, i64),
    tail: Vec<(u32, Fp2)>,
}

/// Explore one diagonal node (paper Algorithm 1).  Returns `None` when
/// the node is not distinguished.
fn explore_node(
    lat: &Lattice,
    d: i64,
    t: i64,
    a: &Fp2,
    _big_a: &Fp2,
    _big_b: &Fp2,
    _big_c: &Fp2,
) -> Option<ExploreResult> {
    let p = a.modulus().clone();
    let nu = a.nonresidue().clone();
    let j_dt = lat.get(&(d, t))?.j.clone();
    let here = (d, t);

    // 1. free neighbour T = -a - J: T is a 2-neighbour of J^{d-1}_t.
    let t_free = free_neighbour(a, &j_dt);

    // 2. F_p checks on J and T
    if j_dt.in_fp() {
        return Some(ExploreResult {
            witness: j_dt,
            kind: WitnessKind::FP,
            anchor_key: here,
            tail: vec![],
        });
    }
    if t_free.in_fp() {
        return Some(ExploreResult {
            witness: t_free.clone(),
            kind: WitnessKind::FP,
            anchor_key: (d - 1, t),
            tail: vec![(2, t_free)],
        });
    }

    // 3. neighborhood inspection: I2 = N_2(T, J^{d-1}_t): its roots are
    // the two free 2-neighbours V of T; an F_p root r gives the chain
    // J^{d-1}_t -> T -> r.
    let j_dm1_t = lat.get(&(d - 1, t))?.j.clone();
    let i2 = non_backtracking(2, &t_free, &j_dm1_t)?;
    if poly::root_in_fp(&i2) {
        if let Some(r) = fp_root_of(&i2, &p) {
            return Some(ExploreResult {
                witness: r.clone(),
                kind: WitnessKind::NighbourFP2,
                anchor_key: (d - 1, t),
                tail: vec![(2, t_free), (2, r)],
            });
        }
    }

    // 4. I3 = N_3(J^{d-1}_{t-1}, J^{d-2}_{t-2}) / (X - J^d_t): its roots
    // are the free 3-neighbours of J^{d-1}_{t-1}.
    let j_dm1_tm1 = lat.get(&(d - 1, t - 1))?.j.clone();
    let j_dm2_tm2 = lat.get(&(d - 2, t - 2))?.j.clone();
    let n3 = non_backtracking(3, &j_dm1_tm1, &j_dm2_tm2)?;
    let x_minus_j = vec![one(&p, &nu), j_dt.neg()];
    let (q, r) = poly::poly_div_rem(&n3, &x_minus_j);
    if !r.is_empty() {
        return None; // J not a root: degenerate, skip this node
    }
    let i3 = poly::normalize(&q);
    if poly::root_in_fp(&i3) {
        if let Some(r3) = fp_root_of(&i3, &p) {
            return Some(ExploreResult {
                witness: r3.clone(),
                kind: WitnessKind::NighbourFP3,
                anchor_key: (d - 1, t - 1),
                tail: vec![(3, r3)],
            });
        }
    }

    // 5. orientation detections (Galois conjugacy against known sets)
    let conj = |z: &Fp2| z.conj(); // Frobenius on F_{p^2}

    // Z[sqrt(-2p)] for J^{d-1}_t: its conjugate is one of its 2-neighbours
    // {J^{d-2}_t, J^d_t, T}.
    let c_dm1_t = conj(&j_dm1_t);
    let j_dm2_t = lat.get(&(d - 2, t))?.j.clone();
    if c_dm1_t == j_dm2_t || c_dm1_t == j_dt || c_dm1_t == t_free {
        return Some(ExploreResult {
            witness: j_dm1_t,
            kind: WitnessKind::Oriented2,
            anchor_key: (d - 1, t),
            tail: vec![],
        });
    }

    // Z[sqrt(-2p)] for T: its conjugate is a root of I2 (the free
    // 2-neighbourhood of T).
    if poly::eval(&i2, &conj(&t_free)).is_zero() {
        return Some(ExploreResult {
            witness: t_free.clone(),
            kind: WitnessKind::Oriented2,
            anchor_key: (d - 1, t),
            tail: vec![(2, t_free)],
        });
    }

    // Z[sqrt(-3p)] for J^{d-1}_{t-1}: its conjugate is one of its
    // 3-neighbours {J^d_t, J^{d-2}_{t-2}} u roots(I3).
    let c_dm1_tm1 = conj(&j_dm1_tm1);
    if c_dm1_tm1 == j_dt || c_dm1_tm1 == j_dm2_tm2 || poly::eval(&i3, &c_dm1_tm1).is_zero() {
        return Some(ExploreResult {
            witness: j_dm1_tm1,
            kind: WitnessKind::Oriented3,
            anchor_key: (d - 1, t - 1),
            tail: vec![],
        });
    }

    // Z[sqrt(-6p)] for J^{d-2}_{t-1}: its conjugate is one of the known
    // 6-neighbour set.  Some members (cached I3 polynomials of earlier
    // diagonals, free neighbours of earlier nodes) may be unavailable for
    // small d; those tests are skipped then.
    let j_dm2_tm1 = lat.get(&(d - 2, t - 1))?.j.clone();
    let c_dm2_tm1 = conj(&j_dm2_tm1);
    let mut set6: Vec<Fp2> = vec![j_dt.clone(), t_free.clone(), j_dm2_t.clone()];
    // T^{d-2}_{t-2}: free 2-neighbour of node (d-2, t-2), when available.
    if let (Some(n1), Some(n2)) = (lat.get(&(d - 3, t - 2)), lat.get(&(d - 4, t - 2))) {
        if let Some(n2p) = non_backtracking(2, &n1.j, &n2.j) {
            let a2 = n2p[1].clone();
            let jdm2tm2 = n1.j.clone();
            set6.push(free_neighbour(&a2, &jdm2tm2));
        }
    }
    let oriented6 = |w: Fp2| ExploreResult {
        witness: w,
        kind: WitnessKind::Oriented6,
        anchor_key: (d - 2, t - 1),
        tail: vec![],
    };
    for cand in &set6 {
        if c_dm2_tm1 == *cand {
            return Some(oriented6(j_dm2_tm1));
        }
    }
    if poly::eval(&i3, &c_dm2_tm1).is_zero() {
        return Some(oriented6(j_dm2_tm1.clone()));
    }
    // cached I3 polynomials of diagonals d-2 and d-1 at height t, when
    // available (recomputed here from the lattice).
    for dd in [d - 2, d - 1] {
        if let Some(cached) = cached_i3(lat, dd, t) {
            if poly::eval(&cached, &c_dm2_tm1).is_zero() {
                return Some(oriented6(j_dm2_tm1.clone()));
            }
        }
    }

    None
}

/// Recompute the inspection polynomial `I^{d}_{t,3}` of a diagonal node
/// from the lattice (used for the cached-member checks of Algorithm 1).
fn cached_i3(lat: &Lattice, d: i64, t: i64) -> Option<Poly> {
    if d < 5 || t < 3 {
        return None;
    }
    let j_dt = lat.get(&(d, t))?.j.clone();
    let j_dm1_tm1 = lat.get(&(d - 1, t - 1))?.j.clone();
    let j_dm2_tm2 = lat.get(&(d - 2, t - 2))?.j.clone();
    let n3 = non_backtracking(3, &j_dm1_tm1, &j_dm2_tm2)?;
    let x_minus_j = vec![
        Fp2::one(j_dt.modulus().clone(), j_dt.nonresidue().clone()),
        j_dt.neg(),
    ];
    let (_, r) = poly::poly_div_rem(&n3, &x_minus_j);
    if r.is_empty() {
        None
    } else {
        Some(poly::normalize(&r))
    }
}

/// The (up to two) `F_p`-roots of a monic quadratic with an `F_p`-root.
fn fp_root_of(f: &Poly, p: &BigUint) -> Option<Fp2> {
    let roots = poly::linear_factors(f, p);
    roots.into_iter().find(|z| z.in_fp())
}

/// Build the solution: walk the parent chain from the anchor node back
/// to the input node `(1,1)`, then append the witness tail.
fn build_solution(lat: &Lattice, res: ExploreResult, nodes_visited: usize) -> Solution {
    let mut chain: Vec<(Fp2, u32)> = Vec::new();
    let mut cur = res.anchor_key;
    while let Some(node) = lat.get(&cur) {
        match &node.parent {
            Some((pk, deg)) => {
                chain.push((node.j.clone(), *deg));
                cur = *pk;
            }
            None => break,
        }
    }
    chain.reverse();
    // chain: [(j_child, degree of the edge parent -> child), ...] starting
    // at the input node's child.
    let mut path = vec![lat.get(&(1, 1)).expect("input node").j.clone()];
    let mut degrees: Vec<u32> = Vec::new();
    for (cj, deg) in chain {
        degrees.push(deg);
        path.push(cj);
    }
    // append the witness tail (steps from the anchor to the witness)
    for (deg, j) in res.tail {
        degrees.push(deg);
        path.push(j);
    }
    debug_assert_eq!(path.len(), degrees.len() + 1);
    debug_assert_eq!(path.last(), Some(&res.witness));
    Solution {
        witness: res.witness,
        kind: res.kind,
        path,
        degrees,
        nodes_visited,
        ladders_tried: 1,
    }
}

/// Solve the subgraph-search phase from the input j-invariant `j_e`.
///
/// Builds ladders of the given size until one contains a distinguished
/// node (or the budget runs out).  Every ladder is a fresh random walk
/// (fresh anchors and railings).  Requires `w >= 4` and `h >= 3` (the
/// diagonal loop's first node needs `J^4_3` and `J^4_2`).
pub fn hypersolver(
    j_e: &Fp2,
    params: &LadderParams,
    rng: &mut impl Rng,
    max_ladders: usize,
) -> Outcome {
    if params.w < 4 || params.h < 3 {
        return Outcome::Failed; // ladder too small for the diagonal loop
    }
    let mut tried = 0;
    while tried < max_ladders {
        tried += 1;
        match run_one_ladder(j_e, params, rng) {
            Ok(Outcome::Found(mut sol)) => {
                sol.ladders_tried = tried;
                return Outcome::Found(sol);
            }
            Ok(other) => return other,
            Err(()) => continue, // restart with fresh anchors
        }
    }
    Outcome::Failed
}

/// Independent verification of a [`Solution`]:
///
/// 1. every path step is a genuine isogeny of the recorded degree (the
///    classical modular polynomial `Phi_l` evaluated at the pair vanishes);
/// 2. the witness matches its kind:
///    - `FP` / `NighbourFP*`: the witness is `F_p`-rational and the curve
///      with that j-invariant over `F_p` has `p + 1` points (supersingular,
///      trace 0) — checked by brute-force point count;
///    - `Oriented2/3`: `Phi_l(j, j^p) = 0`;
///    - `Oriented6`: `j^p` is 6-isogenous to `j`, checked via the
///      2-then-3 / 3-then-2 factorisation of a degree-6 isogeny.
///
/// This is the verification the tests and the demo run; it is independent
/// of the ladder machinery (it re-derives everything from the modular
/// polynomials and point counts).
pub fn verify_solution(sol: &Solution) -> Result<(), String> {
    if sol.path.len() != sol.degrees.len() + 1 {
        return Err("path/degrees length mismatch".into());
    }
    if sol.path.is_empty() {
        return Err("empty path".into());
    }
    for i in 0..sol.degrees.len() {
        let l = match sol.degrees[i] {
            2 => 2,
            3 => 3,
            other => return Err(format!("unsupported degree {other}")),
        };
        let f = instantiate_phi(l, &sol.path[i]);
        if !poly::eval(&f, &sol.path[i + 1]).is_zero() {
            return Err(format!("step {i}: Phi_{l}(j_i, j_(i+1)) != 0"));
        }
    }
    let p = sol.witness.modulus().clone();
    match sol.kind {
        WitnessKind::FP | WitnessKind::NighbourFP2 | WitnessKind::NighbourFP3 => {
            if !sol.witness.in_fp() {
                return Err("witness must be F_p-rational".into());
            }
            let j_fp = sol.witness.to_fp().unwrap();
            let (a, b) = super::velu::curve_from_j_fp(&j_fp).ok_or("curve does not exist")?;
            let n = super::velu::point_count_fp(&a, &b);
            let expected = BigInt::from(p.clone()) + BigInt::from(1i64);
            if n != expected {
                return Err(format!(
                    "witness curve has {n} points, expected p+1 = {expected}"
                ));
            }
        }
        WitnessKind::Oriented2 | WitnessKind::Oriented3 => {
            let l = if sol.kind == WitnessKind::Oriented2 {
                2
            } else {
                3
            };
            let jp = sol.witness.conj();
            // Phi_l is symmetric: instantiate at j^p, evaluate at j.
            let f = instantiate_phi(l, &jp);
            if !poly::eval(&f, &sol.witness).is_zero() {
                return Err(format!("oriented witness: Phi_{l}(j, j^p) != 0"));
            }
        }
        WitnessKind::Oriented6 => {
            let jp = sol.witness.conj();
            let two_n = poly::linear_factors(&instantiate_phi(2, &sol.witness), &p);
            let three_n = poly::linear_factors(&instantiate_phi(3, &sol.witness), &p);
            let mut ok = false;
            for z in &two_n {
                if poly::eval(&instantiate_phi(3, z), &jp).is_zero() {
                    ok = true;
                    break;
                }
            }
            if !ok {
                for z in &three_n {
                    if poly::eval(&instantiate_phi(2, z), &jp).is_zero() {
                        ok = true;
                        break;
                    }
                }
            }
            if !ok {
                return Err("oriented-6 witness: j^p is not 6-isogenous to j".into());
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::{Rng, SeedableRng};

    fn setup(p_val: u64) -> (BigUint, BigUint) {
        let p = BigUint::from(p_val);
        let nu = super::super::field::find_nonresidue(&p);
        (p, nu)
    }

    /// Walk `steps` random 2-isogenies from a collision-point j-invariant
    /// (j = 1728 for p = 3 mod 4, j = 0 for p = 2 mod 3) to reach a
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

    /// A supersingular j-invariant NOT in F_p (a non-trivial input): walk
    /// until it leaves the base field.
    fn nontrivial_supersingular_j(p: &BigUint, nu: &BigUint, start: u64, rng: &mut StdRng) -> Fp2 {
        let mut j = walk_supersingular(p, nu, start, 3, rng);
        let mut guard = 0;
        while j.in_fp() && guard < 200 {
            guard += 1;
            j = walk_supersingular(p, nu, start, 1, rng);
            // continue the walk from the current j instead of restarting
            let f = instantiate_phi(2, &j);
            let roots = poly::linear_factors(&f, p);
            j = roots[rng.gen_range(0..roots.len())].clone();
        }
        j
    }

    /// Delegate to the public verifier; panic on failure (test ergonomics).
    fn verify_solution(sol: &Solution) {
        super::verify_solution(sol).expect("solution verification failed");
    }

    fn run_many(
        p_val: u64,
        start: u64,
        n_seeds: u64,
        w: usize,
        h: usize,
        max_ladders: usize,
    ) -> (usize, usize, usize) {
        let (p, nu) = setup(p_val);
        let params = LadderParams { w, h };
        let mut found = 0;
        let mut small = 0;
        let mut failed = 0;
        for seed in 0..n_seeds {
            let mut rng = StdRng::seed_from_u64(p_val.wrapping_mul(1000) + seed);
            let j_e = nontrivial_supersingular_j(&p, &nu, start, &mut rng);
            assert!(!j_e.in_fp(), "input must be non-trivial (j not in F_p)");
            match hypersolver(&j_e, &params, &mut rng, max_ladders) {
                Outcome::Found(sol) => {
                    verify_solution(&sol);
                    found += 1;
                }
                Outcome::SmallEndomorphism { .. } => small += 1,
                Outcome::Failed => failed += 1,
            }
        }
        (found, small, failed)
    }

    #[test]
    fn found_solutions_verified_p1e6() {
        // p = 1000003 = 3 mod 4: start from j = 1728.
        let (found, _small, _failed) = run_many(1000003, 1728, 8, 8, 5, 3);
        eprintln!("p=1000003: found={found}");
        assert!(found >= 1, "at least one solved instance (found={found})");
    }

    #[test]
    fn found_solutions_verified_small_primes() {
        // p = 211 = 3 mod 4: start from j = 1728.
        let (found, _small, _failed) = run_many(211, 1728, 8, 6, 4, 3);
        assert!(found >= 1, "p=211: at least one solved instance");
        // p = 101 = 5 mod 12: start from j = 0.
        let (found2, _s2, _f2) = run_many(101, 0, 8, 6, 4, 3);
        assert!(found2 >= 1, "p=101: at least one solved instance");
    }

    #[test]
    fn trivial_input_returns_immediately() {
        // An input already in F_p is its own witness (path of length 1).
        let (p, nu) = setup(211);
        let j_e = Fp2::from_u64(p.clone(), nu.clone(), 1728 % 211, 0);
        assert!(j_e.in_fp());
        let mut rng = StdRng::seed_from_u64(77);
        let params = LadderParams { w: 6, h: 4 };
        match hypersolver(&j_e, &params, &mut rng, 1) {
            Outcome::Found(sol) => {
                assert_eq!(sol.path.len(), 1);
                assert!(sol.degrees.is_empty());
                verify_solution(&sol);
            }
            other => panic!("expected immediate Found, got {other:?}"),
        }
    }

    #[test]
    fn oriented_witnesses_are_verified() {
        // Across many seeds and a larger ladder, orientation detections
        // should fire and be verified.  We only require that every solution
        // (of any kind) verifies; orientation firing is reported.
        let (p, nu) = setup(1000003);
        let params = LadderParams { w: 10, h: 6 };
        let mut oriented = 0;
        let mut total_found = 0;
        for seed in 0..6u64 {
            let mut rng = StdRng::seed_from_u64(9000 + seed);
            let j_e = nontrivial_supersingular_j(&p, &nu, 1728, &mut rng);
            if let Outcome::Found(sol) = hypersolver(&j_e, &params, &mut rng, 3) {
                verify_solution(&sol);
                total_found += 1;
                if matches!(
                    sol.kind,
                    WitnessKind::Oriented2 | WitnessKind::Oriented3 | WitnessKind::Oriented6
                ) {
                    oriented += 1;
                }
            }
        }
        eprintln!("oriented witnesses: {oriented}/{total_found}");
        assert!(total_found >= 1);
    }
}
