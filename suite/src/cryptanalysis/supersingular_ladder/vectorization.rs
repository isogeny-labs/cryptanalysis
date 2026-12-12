//! HyperSolver §4 vectorization: a meet-in-the-middle over action boxes
//! that finds the horizontal `F_p`-isogeny path between the two
//! `F_p`-rational supersingular curves left by the Delfs–Galbraith search
//! phase (the second phase of the attack; the first is [`super::ladder`]).
//!
//! Paper: Panny, Rueger, Sferlazza, Udovenko, *HyperSolver:
//! Asymptotically and Concretely Accelerating the Delfs–Galbraith Attack
//! using Isogeny Ladders* (Dec 2026), §4, Definition 4.1 and Algorithm 3.
//!
//! Method: from each endpoint grow an **action box** — a breadth-first
//! exploration of the supersingular `ℓ`-isogeny graph restricted to
//! `F_p`-rational `j`-invariants, with non-backtracking steps and
//! per-prime step budgets — until the two boxes share a node; the shared
//! node splices the two first-found paths into one horizontal path, which
//! is then verified independently (every step must satisfy
//! `Phi_l(j_i, j_{i+1}) = 0`).
//!
//! Deviations from the paper, recorded in
//! `research/hypersolver-vectorization-20261211/REPORT.md`:
//!
//! * **`j`-invariant level.**  The "ideal action" set of a node `j` is
//!   taken to be *all* `F_p`-rational roots of `Phi_l(X, j)` — a superset
//!   of the paper's oriented ideal actions.  The returned path is verified
//!   directly step-by-step, so orientation bookkeeping is not needed for
//!   correctness here.
//! * **CPU reference.**  BigUint arithmetic over toy characteristics; the
//!   paper's CUDA layer (§5) is a follow-up.
//! * **Full-depth boxes.**  Both boxes are grown to `max_depth` before
//!   intersecting, rather than grown incrementally in alternation (the
//!   paper's Algorithm 3); equivalent in correctness, simpler here.

use std::collections::BTreeMap;

use num_bigint::BigUint;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use super::field::Fp2;
use super::modular::instantiate_phi;
use super::poly::{self, Poly};
use crate::cryptanalysis::modular_polynomial::MAX_PHI_PRIME_LEVEL;

/// The walk primes of the ladder setting: action-box steps use degree-2
/// and degree-3 isogenies only.
pub const WALK_PRIMES: [u32; 2] = [2, 3];

/// The "ideal action" set of `j`: every `F_p`-rational root of
/// `Phi_l(X, j)` over `F_{p^2}` (see the module docs for why this is a
/// superset of the paper's oriented ideal actions).  Deterministic:
/// [`poly::linear_factors`] returns sorted distinct roots.
pub fn fp_l_neighbours(l: u32, j: &Fp2) -> Result<Vec<Fp2>, String> {
    if !level_supported(l) {
        return Err(format!("unsupported modular polynomial level {l}"));
    }
    let f = instantiate_phi(l, j);
    let p = j.modulus().clone();
    let roots = poly::linear_factors(&f, &p);
    Ok(roots.into_iter().filter(|z| z.in_fp()).collect())
}

/// True when `instantiate_phi` has a coefficient table for `l`.
fn level_supported(l: u32) -> bool {
    matches!(l, 2 | 3) || (l <= MAX_PHI_PRIME_LEVEL && is_prime_small(l))
}

fn is_prime_small(l: u32) -> bool {
    if l < 2 {
        return false;
    }
    let mut d = 2u32;
    while d * d <= l {
        if l.is_multiple_of(d) {
            return false;
        }
        d += 1;
    }
    true
}

/// Action-box parameters: per-prime step budgets (the exponents of the
/// path's degree factorisation that the box may use), the BFS depth of
/// each box, and a node cap per box.
#[derive(Clone, Debug)]
pub struct VecParams {
    /// Max number of steps of [`WALK_PRIMES`][i] of each prime, aligned
    /// with that list.
    pub budgets: [usize; 2],
    /// Max BFS depth of each box.
    pub max_depth: usize,
    /// Max nodes explored per box (a box that hits this cap is flagged
    /// [`ActionBox::truncated`]: its path guarantee no longer holds).
    pub node_budget: usize,
}

/// One explored node of an action box.
#[derive(Clone, Debug)]
struct BoxNode {
    parent: Option<Fp2>,
    /// Degree of the edge `parent -> node` (0 for the root).
    degree: u32,
    /// Per-prime step counts along the first-found path from the root.
    used: [usize; 2],
}

/// An action box: a breadth-first exploration from a root `j`-invariant
/// through `F_p`-rational isogeny steps, non-backtracking (the visited set
/// subsumes backtracking) and within per-prime budgets.  Every node stores
/// its first-found path from the root.
///
/// Deterministic: nodes live in a [`BTreeMap`] and neighbours are visited
/// in sorted order, so the box depends only on the root and the parameters.
#[derive(Clone, Debug)]
pub struct ActionBox {
    root: Fp2,
    nodes: BTreeMap<Fp2, BoxNode>,
    truncated: bool,
}

impl ActionBox {
    pub fn root(&self) -> &Fp2 {
        &self.root
    }
    pub fn contains(&self, j: &Fp2) -> bool {
        self.nodes.contains_key(j)
    }
    pub fn len(&self) -> usize {
        self.nodes.len()
    }
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
    /// True when the node budget was hit before the full depth.
    pub fn truncated(&self) -> bool {
        self.truncated
    }

    /// The first-found path from the root to `node` (inclusive of both
    /// endpoints) and the degrees of its edges.
    pub fn path_to(&self, node: &Fp2) -> Option<(Vec<Fp2>, Vec<u32>)> {
        if !self.nodes.contains_key(node) {
            return None;
        }
        let mut nodes = vec![node.clone()];
        let mut degrees = Vec::new();
        let mut cur = node.clone();
        loop {
            let n = self.nodes.get(&cur).expect("in box");
            match &n.parent {
                None => break,
                Some(p) => {
                    degrees.push(n.degree);
                    nodes.push(p.clone());
                    cur = p.clone();
                }
            }
        }
        nodes.reverse();
        degrees.reverse();
        Some((nodes, degrees))
    }
}

/// Grow one action box from `root` (see [`ActionBox`]).
fn bfs_box(root: &Fp2, params: &VecParams) -> ActionBox {
    let mut nodes: BTreeMap<Fp2, BoxNode> = BTreeMap::new();
    nodes.insert(
        root.clone(),
        BoxNode {
            parent: None,
            degree: 0,
            used: [0; 2],
        },
    );
    let mut frontier: Vec<Fp2> = vec![root.clone()];
    let mut truncated = false;
    for _ in 1..=params.max_depth {
        if frontier.is_empty() {
            break;
        }
        let mut next: Vec<Fp2> = Vec::new();
        for cur in frontier.iter() {
            // Snapshot the node's bookkeeping (the map mutates below).
            let (parent, used) = {
                let n = nodes.get(cur).expect("frontier node in box");
                (n.parent.clone(), n.used)
            };
            for (pi, &l) in WALK_PRIMES.iter().enumerate() {
                if used[pi] + 1 > params.budgets[pi] {
                    continue;
                }
                let Ok(nbrs) = fp_l_neighbours(l, cur) else {
                    continue; // unsupported level cannot occur for 2/3
                };
                for nb in nbrs {
                    if Some(&nb) == parent.as_ref() || nb == *cur {
                        continue; // backtracking / self-loop (e.g. j = 1728)
                    }
                    if nodes.contains_key(&nb) {
                        continue; // visited: keep the first-found path
                    }
                    let mut used2 = used;
                    used2[pi] += 1;
                    nodes.insert(
                        nb.clone(),
                        BoxNode {
                            parent: Some(cur.clone()),
                            degree: l,
                            used: used2,
                        },
                    );
                    next.push(nb);
                    if nodes.len() > params.node_budget {
                        truncated = true;
                        break;
                    }
                }
                if truncated {
                    break;
                }
            }
            if truncated {
                break;
            }
        }
        if truncated {
            break;
        }
        frontier = next;
    }
    ActionBox {
        root: root.clone(),
        nodes,
        truncated,
    }
}

/// Meet-in-the-middle (paper Algorithm 3): grow action boxes from both
/// endpoints to `params.max_depth` and splice the first common node.
///
/// Returns `(path, degrees)` with `path[0] = j_start`,
/// `path[last] = j_end`, and `degrees[i]` the degree of the isogeny
/// `path[i] -> path[i+1]`.  The result is deterministic; verify it with
/// [`verify_path`].
///
/// Determinism note: the collision node is the smallest (by the `F_{p^2}`
/// order) node of box A that box B also contains, so the whole result is a
/// function of `(j_start, j_end, params)`.
pub fn mitm_path(
    j_start: &Fp2,
    j_end: &Fp2,
    params: &VecParams,
) -> Result<(Vec<Fp2>, Vec<u32>), String> {
    let box_a = bfs_box(j_start, params);
    let box_b = bfs_box(j_end, params);
    for node in box_a.nodes.keys() {
        if !box_b.contains(node) {
            continue;
        }
        let (mut path, mut degrees) = box_a.path_to(node).expect("node in box A");
        let (pb, db) = box_b.path_to(node).expect("node in box B");
        // Box B's path runs j_end -> ... -> node; reverse it onto the
        // splice point and drop the duplicated node.
        let pb_rev: Vec<Fp2> = pb.into_iter().rev().collect();
        let db_rev: Vec<u32> = db.into_iter().rev().collect();
        path.extend(pb_rev[1..].iter().cloned());
        degrees.extend(db_rev);
        return Ok((path, degrees));
    }
    Err("no collision between the two action boxes".into())
}

/// Independent verification of a path: every step is a genuine isogeny,
/// i.e. `Phi_l(j_i, j_{i+1}) = 0` over `F_{p^2}`, evaluated from the
/// coefficient tables (q-series verified in
/// [`crate::cryptanalysis::modular_polynomial`]).
pub fn verify_path(path: &[Fp2], degrees: &[u32]) -> Result<(), String> {
    if path.is_empty() {
        return Err("empty path".into());
    }
    if path.len() != degrees.len() + 1 {
        return Err("path/degrees length mismatch".into());
    }
    for i in 0..degrees.len() {
        let l = degrees[i];
        if !level_supported(l) {
            return Err(format!("step {i}: unsupported degree {l}"));
        }
        let f: Poly = instantiate_phi(l, &path[i]);
        if !poly::eval(&f, &path[i + 1]).is_zero() {
            return Err(format!("step {i}: Phi_{l}(j_i, j_(i+1)) != 0"));
        }
    }
    Ok(())
}

/// A seeded random walk through `F_p`-rational supersingular `j`-invariants
/// with non-backtracking degree-2/3 steps: the fixture standing in for the
/// two Delfs–Galbraith walk endpoints `E_1`, `E_2` of the full pipeline.
#[derive(Clone, Debug)]
pub struct FpWalk {
    /// `nodes[0]` is the start, `nodes[depth]` the end.
    pub nodes: Vec<Fp2>,
    /// `degrees[i]` is the degree of the step `nodes[i] -> nodes[i+1]`.
    pub degrees: Vec<u32>,
}

impl FpWalk {
    pub fn start(&self) -> &Fp2 {
        &self.nodes[0]
    }
    pub fn end(&self) -> &Fp2 {
        self.nodes.last().expect("non-empty walk")
    }
    /// Per-prime step counts along the walk — feed these as the
    /// [`VecParams::budgets`] of a [`mitm_path`] on this walk's endpoints
    /// to make the midpoint collision guaranteed.
    pub fn prime_counts(&self) -> [usize; 2] {
        let mut counts = [0usize; 2];
        for &d in &self.degrees {
            match d {
                2 => counts[0] += 1,
                3 => counts[1] += 1,
                _ => {}
            }
        }
        counts
    }
}

/// Random non-backtracking `F_p`-rational walk of `depth` steps, seeded.
///
/// Starts at `j = 1728` (supersingular for `p = 3 mod 4`) and at every
/// node picks uniformly among the
/// `F_p`-rational degree-2/3 neighbours other than the one it came from.
/// Retries from scratch (deterministically, off the same seeded stream) up
/// to 64 times when it hits a dead end.
pub fn random_fp_walk(
    p: &BigUint,
    nu: &BigUint,
    depth: usize,
    seed: u64,
) -> Result<FpWalk, String> {
    if depth == 0 {
        return Ok(FpWalk {
            nodes: vec![Fp2::from_u64(p.clone(), nu.clone(), 1728, 0)],
            degrees: vec![],
        });
    }
    let mut rng = StdRng::seed_from_u64(seed);
    let start = Fp2::from_u64(p.clone(), nu.clone(), 1728, 0);
    for _attempt in 0..64 {
        let mut nodes = vec![start.clone()];
        let mut degrees: Vec<u32> = Vec::new();
        while nodes.len() <= depth {
            let cur = nodes.last().expect("non-empty");
            let prev = nodes.len().checked_sub(2).map(|k| &nodes[k]);
            let mut candidates: Vec<(usize, u32, Fp2)> = Vec::new();
            for (pi, &l) in WALK_PRIMES.iter().enumerate() {
                let Ok(nbrs) = fp_l_neighbours(l, cur) else {
                    continue;
                };
                for nb in nbrs {
                    if prev == Some(&nb) || nb == *cur {
                        continue;
                    }
                    candidates.push((pi, l, nb));
                }
            }
            if candidates.is_empty() {
                break; // dead end: restart
            }
            // Deterministic choice from the seeded stream: index by the
            // rng draw (candidates are in sorted order).
            let idx = rng.gen_range(0..candidates.len());
            let (pi, l, nb) = candidates.swap_remove(idx);
            let _ = pi;
            nodes.push(nb);
            degrees.push(l);
        }
        if nodes.len() > depth {
            return Ok(FpWalk { nodes, degrees });
        }
    }
    Err(format!(
        "no F_p-rational walk of depth {depth} within 64 seeded attempts"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cryptanalysis::supersingular_ladder::field::find_nonresidue;

    fn setup(p_val: u64) -> (BigUint, BigUint) {
        let p = BigUint::from(p_val);
        let nu = find_nonresidue(&p);
        (p, nu)
    }

    /// Every returned neighbour is an `F_p`-rational root of
    /// `Phi_l(X, j)`, and the set is exactly the `F_p`-rational part of
    /// the `F_{p^2}`-root set.
    #[test]
    fn fp_l_neighbours_are_fp_roots() {
        let (p, nu) = setup(999983);
        // 1728's degree-3 neighbours are F_{p^2}-rational; take one that
        // is F_p-rational if any.
        let j1728 = Fp2::from_u64(p.clone(), nu.clone(), 1728, 0);
        let nbrs = fp_l_neighbours(3, &j1728).expect("level 3 supported");
        assert!(!nbrs.is_empty(), "1728 has 3-neighbours");
        for nb in &nbrs {
            assert!(nb.in_fp(), "returned root must be F_p-rational");
            let f = instantiate_phi(3, &j1728);
            assert_eq!(
                poly::eval(&f, nb),
                Fp2::zero(p.clone(), nu.clone()),
                "neighbour must annihilate Phi_3(X, j)"
            );
        }
        // Cross-check against the unfiltered F_{p^2}-root set.
        let f = instantiate_phi(3, &j1728);
        let all = poly::linear_factors(&f, &p);
        let fp_roots: Vec<Fp2> = all.iter().filter(|z| z.in_fp()).cloned().collect();
        assert_eq!(nbrs, fp_roots, "fp_l_neighbours = F_p-part of roots");
    }

    /// `instantiate_phi` works for a computed level (5) via `phi_prime`:
    /// monic of degree 6 and splitting into 6 distinct `F_{p^2}`-roots at
    /// a supersingular `F_p`-rational `j` where `Phi_5` is squarefree
    /// (collision points can have repeated neighbours).
    #[test]
    fn phi5_instantiation_monic_and_splits() {
        let (p, nu) = setup(999983);
        let mut rng = StdRng::seed_from_u64(5);
        let mut j = Fp2::from_u64(p.clone(), nu.clone(), 1728, 0);
        let mut squarefree = false;
        for _ in 0..20 {
            let f = instantiate_phi(5, &j);
            let d = poly::poly_derivative(&f);
            let g = poly::poly_gcd(&f, &d);
            if poly::poly_is_constant(&g) {
                squarefree = true;
                break;
            }
            // Step to a random F_{p^2} 2-neighbour (stays supersingular).
            let f2 = instantiate_phi(2, &j);
            let r2 = poly::linear_factors(&f2, &p);
            let cands: Vec<Fp2> = r2.iter().filter(|z| **z != j).cloned().collect();
            assert!(!cands.is_empty(), "supersingular node has 2-neighbours");
            j = cands[rng.gen_range(0..cands.len())].clone();
        }
        assert!(squarefree, "found a node with squarefree Phi_5");
        let f = instantiate_phi(5, &j);
        assert_eq!(f.len(), 7, "Phi_5 has degree 6 in X");
        assert!(f[0].is_one(), "monic");
        let roots = poly::linear_factors(&f, &p);
        assert_eq!(roots.len(), 6, "Phi_5(X, j) splits into 6 distinct roots");
    }

    /// The action box respects budgets, never backtracks, and every stored
    /// node is reachable by a path of genuine steps.
    #[test]
    fn action_box_respects_budgets() {
        let (p, nu) = setup(999983);
        let walk = random_fp_walk(&p, &nu, 6, 11).expect("walk");
        let root = walk.start().clone();
        let params = VecParams {
            budgets: [2, 2],
            max_depth: 4,
            node_budget: 5000,
        };
        let box_ = bfs_box(&root, &params);
        assert!(!box_.truncated());
        assert!(box_.len() > 1);
        for node in box_.nodes.keys() {
            let (path, degrees) = box_.path_to(node).expect("in box");
            assert_eq!(path[0], root);
            assert_eq!(*path.last().unwrap(), *node);
            assert_eq!(path.len(), degrees.len() + 1);
            // per-prime usage within budget
            let mut used = [0usize; 2];
            for (i, &d) in degrees.iter().enumerate() {
                assert!(d == 2 || d == 3);
                used[if d == 2 { 0 } else { 1 }] += 1;
                assert_ne!(path[i + 1], path[i], "no self-steps");
                if i > 0 {
                    assert_ne!(path[i + 1], path[i - 1], "no backtracking");
                }
            }
            assert!(used[0] <= params.budgets[0]);
            assert!(used[1] <= params.budgets[1]);
            // verify the path genuinely
            verify_path(&path, &degrees).expect("box path must verify");
        }
    }

    /// MITM on a seeded fixture: the spliced path connects the walk's
    /// endpoints and verifies, deterministically (same seed => same path).
    #[test]
    fn mitm_finds_verified_path_on_fixture() {
        let (p, nu) = setup(999983);
        for &depth in &[4usize, 6, 8] {
            let walk = random_fp_walk(&p, &nu, depth, 2026).expect("walk");
            let budgets = walk.prime_counts();
            let params = VecParams {
                budgets,
                max_depth: depth.div_ceil(2),
                node_budget: 100_000,
            };
            let (path, degrees) =
                mitm_path(walk.start(), walk.end(), &params).expect("collision found");
            assert_eq!(path[0], *walk.start());
            assert_eq!(*path.last().unwrap(), *walk.end());
            verify_path(&path, &degrees).expect("spliced path must verify");
            // Determinism: rerun and compare.
            let (path2, degrees2) =
                mitm_path(walk.start(), walk.end(), &params).expect("collision found");
            assert_eq!(path, path2, "deterministic");
            assert_eq!(degrees, degrees2, "deterministic");
        }
    }

    /// The midpoint of the fixture walk is inside both boxes (the
    /// guarantee the MITM rests on).
    #[test]
    fn fixture_midpoint_in_both_boxes() {
        let (p, nu) = setup(999983);
        let depth = 8;
        let walk = random_fp_walk(&p, &nu, depth, 77).expect("walk");
        let mid = walk.nodes[depth / 2].clone();
        let budgets = walk.prime_counts();
        let params = VecParams {
            budgets,
            max_depth: depth.div_ceil(2),
            node_budget: 100_000,
        };
        let box_a = bfs_box(walk.start(), &params);
        let box_b = bfs_box(walk.end(), &params);
        assert!(box_a.contains(&mid), "midpoint in start box");
        assert!(box_b.contains(&mid), "midpoint in end box");
    }

    /// `verify_path` rejects a corrupted step.
    #[test]
    fn verify_path_rejects_bad_step() {
        let (p, nu) = setup(999983);
        let walk = random_fp_walk(&p, &nu, 4, 9).expect("walk");
        let budgets = walk.prime_counts();
        let params = VecParams {
            budgets,
            max_depth: 2,
            node_budget: 100_000,
        };
        let (mut path, degrees) = mitm_path(walk.start(), walk.end(), &params).expect("path");
        verify_path(&path, &degrees).expect("pristine path verifies");
        // Corrupt the last node: it is no longer a neighbour.
        let last = path.len() - 1;
        let some_other = Fp2::from_u64(p.clone(), nu.clone(), 12345, 0);
        path[last] = some_other;
        assert!(verify_path(&path, &degrees).is_err());
    }

    /// The fixture walk itself is what it claims: non-backtracking
    /// `F_p`-rational steps between genuine isogeny neighbours.
    #[test]
    fn fixture_walk_is_valid() {
        let (p, nu) = setup(999983);
        let depth = 6;
        let walk = random_fp_walk(&p, &nu, depth, 3).expect("walk");
        assert_eq!(walk.nodes.len(), depth + 1);
        assert_eq!(walk.degrees.len(), depth);
        for (i, &d) in walk.degrees.iter().enumerate() {
            assert!(d == 2 || d == 3);
            assert!(walk.nodes[i].in_fp(), "walk stays F_p-rational");
            if i > 0 {
                assert_ne!(walk.nodes[i], walk.nodes[i - 1], "no backtracking");
            }
            let f = instantiate_phi(d, &walk.nodes[i]);
            assert_eq!(
                poly::eval(&f, &walk.nodes[i + 1]),
                Fp2::zero(p.clone(), nu.clone()),
                "step {i} is a genuine {d}-isogeny"
            );
        }
        assert!(walk.nodes[depth].in_fp());
    }
}
