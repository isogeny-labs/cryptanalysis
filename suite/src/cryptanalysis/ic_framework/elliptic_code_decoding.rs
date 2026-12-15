//! # `elliptic-code-decoding`: can list decoding find k-point decompositions
//! more cheaply than enumeration?
//!
//! Pursuit of lead **LEAD-ICP-elliptic-code-list-decoding**
//! (`crypto-autoresearcher:knowledge/leads/ecdlp/ic-prime/LEAD-ICP-elliptic-code-list-decoding.yaml`,
//! reviewed 2026-11-04).  The lead asks whether Zhang–Liu
//! (*Solving ECDLP via List Decoding*, ePrint 2018/795, ProvSec 2019) find the
//! minimum-weight codewords of the elliptic (AG) code built on a factor base
//! — i.e. the k-subsets of the base decomposing the target — more cheaply than
//! plain enumeration of k-subsets.
//!
//! ## The construction
//!
//! Fix a short Weierstrass curve `E/F_p` with the point at infinity `O`, a
//! factor base `D = {P_1..P_B}` of distinct affine points, a target
//! `R ∈ E(F_p)` with `R ∉ D`, `−R ∉ D`, `y(R) ≠ 0`, and an integer `k ≥ 2`.
//! Put `A = (k−1)·O + R`.  By Riemann–Roch on the genus-1 curve,
//! `dim L(A) = k`, and every nonzero `f ∈ L(A)` has pole divisor of degree
//! `k`, hence at most `k` zeros on `E` counted with multiplicity.
//!
//! **The correspondence** (the subset-sum view of Cheng, arXiv cs/0507026,
//! one-point case; the lead card's statement): a function `f ∈ L(A)` has
//! exactly `k` distinct simple zeros on `D`, say at `S ⊆ D`, if and only if
//! `div(f) = S − R − (k−1)O` is principal, which holds if and only if the
//! group sum `⊕S = R`.  A codeword `c(f) = (f(P))_{P∈D}` of the evaluation
//! code therefore has weight `B − k` — minimum possible — exactly for the
//! decomposing subsets.  "Finding the minimum-weight codewords" *is* finding
//! the decompositions.
//!
//! **The basis used here** (derived, then checked numerically in
//! [`tests`]): writing `f = Q/(x − x_R)` with `Q` a polynomial in `x, y`,
//! `f ∈ L(A)` if and only if `Q` has pole order at most `k+1` at `O`,
//! `Q(−R) = 0`, and `Q` is regular elsewhere.  A basis of that space is
//!
//! ```text
//! L((k−1)O)  ∪  { (y + y_R)·h/(x − x_R) : h ∈ L((k−2)O) monomial basis }
//! ```
//!
//! where `L(mO)` is spanned by the monomials `x^i` (`2i ≤ m`) and `y·x^i`
//! (`2i+3 ≤ m`).  The two families are evaluated at every point of `D`, the
//! `(2k−3) × B` evaluation matrix is rank-reduced over `F_p`, and the result
//! is a `k × B` matrix whose rows are the evaluation vectors of a basis of
//! `L(A)`.  The rank is asserted to be `k` at construction (error
//! [`EcdError::LaDimensionMismatch`] otherwise).
//!
//! ## The three arms
//!
//! **Enumeration (arm E)** — the lead card's control: every k-subset of `D`
//! is enumerated once by depth-first search with an incremental group sum;
//! each extension is one [`Curve::add`] (one inversion via `pow(p−2)` plus
//! five visible field multiplications in the affine law); each leaf is one
//! comparison with `R`.  Counted work: `group_adds`, `field_inversions`,
//! `leaf_comparisons`, wall time.
//!
//! **Exact list decoding (arm L)** — the lead card's permitted fallback:
//! "exact list decoding by brute force at that size".  List-decoding the
//! zero received word at the radius that reaches minimum weight means
//! finding every codeword with at least `k` agreements with the zero word;
//! since every nonzero `f ∈ L(A)` has at most `k` zeros, that is exactly
//! "every minimum-weight codeword".  Every such codeword is one point of
//! the projective space `P(L(A))`, so the exact search enumerates the
//! canonical representatives (first nonzero coefficient `1`) — there are
//! `p^(k−1) + … + 1` of them — evaluates each through the precomputed
//! matrix, and keeps those whose zero set on `D` has exactly `k` distinct
//! points, verifying each by the group law.  Counted work: `field_muls` (the
//! evaluation combinations), `group_adds` (verification only), wall time;
//! the basis construction is charged separately as setup.
//!
//! **Agreement profile (arm T)** — the desk-check mechanism made numeric:
//! the agreement of a codeword with the zero word is its number of zeros on
//! `D`, at most `k` by the pole-degree argument.  The Guruswami–Sudan /
//! Johnson radius for a `[B, k]` code needs agreement about `sqrt(B·(k−1))`
//! to return anything useful (the lead card cites `sqrt(B·k)`; both are
//! computed), so decoding the zero word alone cannot reach minimum weight
//! whenever `B > k²/(k−1)`, and any received-word strategy must supply the
//! missing agreement itself — the "enumeration in disguise" prediction.
//! Arm T samples seeded random codewords and histograms the agreement, and
//! asserts the theorem-level bound `agreement ≤ k` (a violation would
//! falsify the construction, so the check can fail).
//!
//! ## Pre-registered cells (frozen before any run, 2026-12-13)
//!
//! Curve family `y² = x³ + 3x + 7` (non-singular at every prime below:
//! `4·27 + 27·49 = 1431 ≠ 0 mod {65537, 509, 251}`).  Factor-base rule:
//! `x = 1, 2, 3, …` in order; keep `(x, ±√(x³+3x+7))` while `B` points are
//! still missing.  Target rule: `R` is planted as the group sum of a seeded
//! random k-subset of `D` (so at least one relation exists and the set-
//! equality control cannot pass on an empty output); seeds are
//! `20261213 + 7919·k`, retried with `+1` until the preconditions
//! `R ∉ D, −R ∉ D, y(R) ≠ 0` hold; the final seed and retry count are
//! recorded.  Arm-T sample seed: `20261213 + 104729·k`, 4096 samples.
//!
//! | cell | p | B | k | arms | note |
//! |------|--:|--:|--:|------|------|
//! | S1.2 | 65537 | 256 | 2 | E, L, T | card size; L feasible (`p^(k−1) = 65537`) |
//! | S1.3 | 65537 | 256 | 3 | E, T | L censored: `p² ≈ 4.3e9` candidates |
//! | S1.4 | 65537 | 256 | 4 | E, T | |
//! | S1.5 | 65537 | 256 | 5 | E, T | long; run under `exp compute` |
//! | S1.6 | 65537 | 256 | 6 | T | E censored by wall budget (extrapolation from S1.5); S3 probes it |
//! | S2.k | 509 | 64 | 2,3,4 | E, L, T | paired cells; set equality must hold exactly |
//! | S3   | 509 | 96 | 6 | E, T | feasibility probe for the censored S1.6 |
//!
//! Deviations, declared up front: (i) arm L runs at the card size only for
//! `k = 2`, because exact brute force costs `p^(k−1)` candidates and the
//! paired comparison therefore moves to `p = 509` for `k = 3, 4`; the pair
//! stays within one cell (same curve, base, target, seeds).  (ii) `k = 6` at
//! the card size is censored for arm E by the wall budget, with the exact
//! command, the `S1.5` measurement it extrapolates from, and the `S3` probe
//! as the substitute evidence; the requirement stays open, not dropped.
//! (iii) The Zhang–Liu full text is behind a Cloudflare challenge on
//! `eprint.iacr.org` (abstract page reachable; PDF 403; ACM/Springer 403;
//! reader proxy needs auth).  What is used instead: the abstract, the search-
//! indexed excerpts of the PDF, the lab's `KN-LIT-643` record, the desk report
//! conclusions quoted on the lead card, and the authors' own 2019 talk quote
//! ("not efficient currently, and it is even not of square-root time").
//! The polynomial-time Guruswami–Sudan/Koetter–Vardy decoder itself is *not*
//! implemented; arm L is the card-permitted brute force, and arm T verifies
//! the radius behaviour the GS decoder would exhibit.  A fidelity check of
//! the implemented procedure against the full text remains owed.
//!
//! ## Verdict rule (frozen with the cells)
//!
//! Per the lead card's discriminator: if arm L finds exactly the same
//! relations as arm E (set equality) at work per relation not below
//! enumeration, the method is "enumeration in disguise" and the lead closes at
//! a cost-model statement with the scope of LEAD-ICP-generic-table-decomposition.
//! If arm L finds relations below enumeration cost at toy size, the next step
//! is a charged comparison against matched rho on a size ladder.
//!
//! ## Accounting notes
//!
//! Wall time is the arbiter; op counts are per-arm native currencies.  For a
//! common-currency ratio, arm E's group additions convert to
//! `5 + 2·(bitlen(p)−1)` field-multiplication equivalents each (five visible
//! multiplications in the affine law, one inversion via `pow(p−2)`); the
//! conversion is labelled derived wherever it is used.  Setup (basis
//! construction, evaluation matrix) is charged separately from both arms.
//! Relations found by either arm are verified by the group law before being
//! counted; planted decompositions are correctness controls, not yield
//! estimates.

use serde::Serialize;
use std::time::Instant;

use crate::cryptanalysis::coordinate_search::{Curve, Gf, Pt};
use crate::cryptanalysis::isd::SplitMix64;

/// Why a cell or construction was refused, by name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EcdError {
    /// `k < 2`: the correspondence needs at least two summands.
    DecompositionOrderTooSmall,
    /// `B ≤ k`: no k-subset can be proper.
    BaseTooSmallForDecomposition,
    /// The target is the point at infinity.
    TargetIsIdentity,
    /// `y(R) = 0`: the basis construction needs `y + y_R` non-vanishing at `−R`.
    TargetIsTwoTorsion,
    /// `R ∈ D`: the target is a base point.
    TargetOnBase,
    /// `−R ∈ D`: the evaluation denominator `x − x_R` would vanish on `D`.
    NegativeTargetOnBase,
    /// The curve is singular (`4a³ + 27b² ≡ 0`): not an elliptic curve.
    CurveSingular,
    /// The constructed span has a dimension other than `k`.
    LaDimensionMismatch { got: usize, want: usize },
    /// The planted vanishing system did not have a one-dimensional kernel.
    PlantedKernelNotOneDimensional,
    /// The factor-base rule exhausted the field before collecting `B` points.
    BaseExhausted,
}

impl std::fmt::Display for EcdError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EcdError::DecompositionOrderTooSmall => write!(f, "decomposition order k < 2"),
            EcdError::BaseTooSmallForDecomposition => write!(f, "factor base too small for k"),
            EcdError::TargetIsIdentity => write!(f, "target is the point at infinity"),
            EcdError::TargetIsTwoTorsion => write!(f, "target is 2-torsion (y = 0)"),
            EcdError::TargetOnBase => write!(f, "target is a factor-base point"),
            EcdError::NegativeTargetOnBase => write!(f, "minus the target is a factor-base point"),
            EcdError::CurveSingular => write!(f, "singular curve"),
            EcdError::LaDimensionMismatch { got, want } => {
                write!(f, "L(A) construction has dimension {got}, expected {want}")
            }
            EcdError::PlantedKernelNotOneDimensional => {
                write!(f, "planted vanishing system kernel is not one-dimensional")
            }
            EcdError::BaseExhausted => write!(f, "factor-base rule exhausted the field"),
        }
    }
}

/// One-time setup cost of a construction, charged apart from the arms.
#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct SetupWork {
    pub wall_ms: f64,
    pub field_muls: u64,
    pub field_inversions: u64,
}

/// Per-arm measured work.  `candidates` is `C(B,k)` leaves for arm E and the
/// projective-representative count for arm L; `group_adds` for arm E are the
/// DFS extensions and for arm L the relation verifications only.
#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct ArmWork {
    pub wall_ms: f64,
    pub candidates: u64,
    pub group_adds: u64,
    pub field_inversions: u64,
    pub field_muls: u64,
    pub leaf_comparisons: u64,
    pub relation_verifications: u64,
}

/// A verified k-subset relation: indices into the factor base.
pub type Relation = Vec<usize>;

/// Arm E outcome: plain enumeration of every k-subset with incremental sums.
#[derive(Clone, Debug, Serialize)]
pub struct EnumerateOutcome {
    pub work: ArmWork,
    pub relations: Vec<Relation>,
    /// Leaves whose sum was compared with the target and rejected.
    pub rejected: u64,
}

/// Arm L outcome: exact list decoding of the zero word by brute force over
/// `P(L(A))`.
#[derive(Clone, Debug, Serialize)]
pub struct ListDecodeOutcome {
    pub work: ArmWork,
    pub relations: Vec<Relation>,
    /// Minimum-weight codewords whose zero set did not verify against the
    /// target by the group law (should stay 0 when the correspondence holds).
    pub unverified: u64,
}

/// Arm T outcome: agreement of codewords with the zero received word.
#[derive(Clone, Debug, Serialize)]
pub struct AgreementProfile {
    pub samples: u64,
    pub field_muls: u64,
    /// `histogram[a]` = number of sampled codewords with agreement `a`.
    pub histogram: Vec<u64>,
    pub max_agreement: usize,
    /// Samples violating the theorem-level bound `agreement ≤ k` (must stay 0).
    pub bound_violations: u64,
    /// Guruswami–Sudan/Johnson-style radius the desk check quotes, both forms.
    pub gs_radius_card_form: u64,
    pub gs_radius_sqrt_bk_minus_1: u64,
}

/// The evaluation basis of `L(A)` as a `k × B` matrix over `F_p`, plus the
/// setup work charged to build it.
#[derive(Clone, Debug)]
pub struct LaCode {
    eval: Vec<Vec<u64>>,
    setup: SetupWork,
}

impl LaCode {
    /// Build the evaluation basis of `L(A)`, `A = (k−1)O + R`, over the base
    /// `D`.  Refuses, by name: a singular curve, `k < 2`, `B ≤ k`, and the
    /// target preconditions `R ≠ O`, `y(R) ≠ 0`, `R ∉ D`, `−R ∉ D`.
    pub fn new(
        curve: &Curve,
        f: &Gf,
        base: &[Pt],
        target: Pt,
        k: usize,
    ) -> Result<Self, EcdError> {
        let t = Instant::now();
        let mut muls = 0u64;
        let mut invs = 0u64;
        if k < 2 {
            return Err(EcdError::DecompositionOrderTooSmall);
        }
        if base.len() <= k {
            return Err(EcdError::BaseTooSmallForDecomposition);
        }
        if target == Pt::Inf {
            return Err(EcdError::TargetIsIdentity);
        }
        let (x_r, y_r) = match target {
            Pt::Aff(x, y) => (x, y),
            Pt::Inf => return Err(EcdError::TargetIsIdentity),
        };
        if y_r == 0 {
            return Err(EcdError::TargetIsTwoTorsion);
        }
        let neg_r = curve.neg(target);
        // Short Weierstrass: a1 = a2 = a3 = a4 = 0, a6 = b.  Singular iff
        // 4a³ + 27b² ≡ 0.
        let a = curve.a4;
        let b = curve.a6;
        let a3 = f.mul(f.mul(a, a), a);
        let b2 = f.mul(b, b);
        let four = f.add(f.add(1, 1), f.add(1, 1));
        let twenty_seven = {
            let mut s = 0;
            for _ in 0..27 {
                s = f.add(s, 1);
            }
            s
        };
        let disc = f.add(f.mul(four, a3), f.mul(twenty_seven, b2));
        if disc == 0 {
            return Err(EcdError::CurveSingular);
        }
        for &p in base {
            if p == target {
                return Err(EcdError::TargetOnBase);
            }
            if p == neg_r {
                return Err(EcdError::NegativeTargetOnBase);
            }
        }
        let mut rows: Vec<Vec<u64>> = Vec::new();
        // Family 1: monomials of L((k−1)O), poles only at O.
        for (px, has_y) in monomials_l(k - 1) {
            let mut row = Vec::with_capacity(base.len());
            for &p in base {
                let (x, y) = affine_coords(p);
                let mut v = 1u64;
                for _ in 0..px {
                    v = f.mul(v, x);
                    muls += 1;
                }
                if has_y {
                    v = f.mul(v, y);
                    muls += 1;
                }
                row.push(v);
            }
            rows.push(row);
        }
        // Family 2: (y + y_R)·h/(x − x_R) for h a monomial of L((k−2)O).
        for (hx, has_y) in monomials_l(k - 2) {
            let mut row = Vec::with_capacity(base.len());
            for &p in base {
                let (x, y) = affine_coords(p);
                let num = f.add(y, y_r);
                if num == 0 {
                    row.push(0);
                    continue;
                }
                let den = f.sub(x, x_r);
                let mut hv = 1u64;
                for _ in 0..hx {
                    hv = f.mul(hv, x);
                    muls += 1;
                }
                if has_y {
                    hv = f.mul(hv, y);
                    muls += 1;
                }
                row.push(f.div(f.mul(num, hv), den));
                muls += 2;
                invs += 1;
            }
            rows.push(row);
        }
        let basis = rank_reduce_over_fp(f, &rows, base.len());
        muls += 2 * rows.len() as u64 * base.len() as u64; // elimination, charged
        if basis.len() != k {
            return Err(EcdError::LaDimensionMismatch {
                got: basis.len(),
                want: k,
            });
        }
        Ok(Self {
            eval: basis,
            setup: SetupWork {
                wall_ms: t.elapsed().as_secs_f64() * 1e3,
                field_muls: muls,
                field_inversions: invs,
            },
        })
    }

    /// The `k × B` evaluation matrix: row `j`, column `i` is basis function
    /// `j` evaluated at base point `i`.
    pub fn eval_matrix(&self) -> &[Vec<u64>] {
        &self.eval
    }

    pub fn setup_work(&self) -> SetupWork {
        self.setup
    }

    /// Evaluate the codeword `Σ_j c_j b_j` at every base point; returns the
    /// evaluation vector and charges the field multiplications performed.
    fn codeword(&self, f: &Gf, c: &[u64], muls: &mut u64) -> Vec<u64> {
        let k = self.eval.len();
        let b = self.eval[0].len();
        let mut out = Vec::with_capacity(b);
        for i in 0..b {
            let mut acc = 0u64;
            for j in 0..k {
                if c[j] != 0 {
                    acc = f.add(acc, f.mul(c[j], self.eval[j][i]));
                    *muls += 1;
                }
            }
            out.push(acc);
        }
        out
    }
}

/// Monomials of `L(mO)` on a short Weierstrass curve: `(pow_x, has_y)` for
/// `x^i` with `2i ≤ m` and `y·x^i` with `2i+3 ≤ m`.
fn monomials_l(m: usize) -> Vec<(u64, bool)> {
    let mut out = Vec::new();
    let mut i = 0u64;
    while 2 * i <= m as u64 {
        out.push((i, false));
        i += 1;
    }
    let mut i = 0u64;
    while 2 * i + 3 <= m as u64 {
        out.push((i, true));
        i += 1;
    }
    out
}

fn affine_coords(p: Pt) -> (u64, u64) {
    match p {
        Pt::Inf => (0, 0), // base points are affine by construction; callers ensure this
        Pt::Aff(x, y) => (x, y),
    }
}

/// Row-echelon reduction of the given rows over `F_p`, returning the
/// independent (normalized) rows.
fn rank_reduce_over_fp(f: &Gf, rows: &[Vec<u64>], width: usize) -> Vec<Vec<u64>> {
    let mut basis: Vec<Vec<u64>> = Vec::new();
    let mut pivots: Vec<usize> = Vec::new();
    for row in rows {
        let mut r = row.clone();
        for (bi, &pivot) in pivots.iter().enumerate() {
            let pv = r[pivot];
            if pv != 0 {
                let coef = f.div(pv, basis[bi][pivot]);
                for j in 0..width {
                    r[j] = f.sub(r[j], f.mul(coef, basis[bi][j]));
                }
            }
        }
        if let Some(j) = (0..width).find(|&j| r[j] != 0) {
            let norm = f.inv(r[j]);
            for v in r.iter_mut() {
                *v = f.mul(*v, norm);
            }
            basis.push(r);
            pivots.push(j);
        }
    }
    basis
}

/// Arm E: enumerate every k-subset of the base once, with an incremental
/// group sum; a leaf is a relation exactly when the sum equals the target.
pub fn enumerate_relations(
    curve: &Curve,
    base: &[Pt],
    target: Pt,
    k: usize,
) -> EnumerateOutcome {
    let t = Instant::now();
    let mut work = ArmWork::default();
    let mut relations: Vec<Relation> = Vec::new();
    let mut rejected = 0u64;
    let mut chosen: Vec<usize> = Vec::with_capacity(k + 1);
    EnumState::run(curve, base, target, k, Pt::Inf, 0, &mut chosen, &mut work, &mut relations, &mut rejected);
    EnumerateOutcome {
        work: ArmWork {
            wall_ms: t.elapsed().as_secs_f64() * 1e3,
            ..work
        },
        relations,
        rejected,
    }
}

/// Recursive DFS driver for arm E (kept separate so the borrow checker stays
/// simple; the state is threaded explicitly).
struct EnumState;

impl EnumState {
    #[allow(clippy::too_many_arguments)]
    fn run(
        curve: &Curve,
        base: &[Pt],
        target: Pt,
        k: usize,
        sum: Pt,
        start: usize,
        chosen: &mut Vec<usize>,
        work: &mut ArmWork,
        relations: &mut Vec<Relation>,
        rejected: &mut u64,
    ) {
        if chosen.len() == k {
            work.leaf_comparisons += 1;
            if sum == target {
                relations.push(chosen.clone());
            } else {
                *rejected += 1;
            }
            return;
        }
        for j in start..base.len() {
            let next = curve.add(sum, base[j]);
            work.group_adds += 1;
            work.field_inversions += 1; // the affine law inverts once per addition
            chosen.push(j);
            EnumState::run(
                curve, base, target, k, next, j + 1, chosen, work, relations, rejected,
            );
            chosen.pop();
        }
    }
}

/// Arm L: exact list decoding of the zero received word at the radius that
/// reaches minimum weight, by exhaustive search over the canonical
/// representatives of `P(L(A))`.  Every candidate codeword with exactly `k`
/// distinct zeros on the base is kept and verified by the group law.
pub fn list_decode_zero_word(
    la: &LaCode,
    curve: &Curve,
    base: &[Pt],
    target: Pt,
    k: usize,
) -> ListDecodeOutcome {
    let t = Instant::now();
    let f = &curve.f;
    let p = f.p;
    let mut work = ArmWork::default();
    let mut muls = 0u64;
    let mut relations: Vec<Relation> = Vec::new();
    let mut unverified = 0u64;
    let mut c = vec![0u64; k];
    let mut candidates = 0u64;
    // Canonical representatives: first nonzero coefficient equals 1.
    for first in 0..k {
        for v in c.iter_mut() {
            *v = 0;
        }
        c[first] = 1;
        list_odometer(f, k, first + 1, p, &mut c, &mut |c: &[u64]| {
            candidates += 1;
            let evals = la.codeword(f, c, &mut muls);
            let zeros: Vec<usize> = (0..base.len())
                .filter(|&i| evals[i] == 0)
                .collect();
            work.leaf_comparisons += base.len() as u64;
            if zeros.len() == k {
                work.relation_verifications += 1;
                let mut s = Pt::Inf;
                for &i in &zeros {
                    s = curve.add(s, base[i]);
                    work.group_adds += 1;
                    work.field_inversions += 1;
                }
                if s == target {
                    relations.push(zeros);
                } else {
                    unverified += 1;
                }
            }
        });
    }
    ListDecodeOutcome {
        work: ArmWork {
            wall_ms: t.elapsed().as_secs_f64() * 1e3,
            candidates,
            field_muls: muls,
            ..work
        },
        relations,
        unverified,
    }
}

/// Odometer over the free coordinates `pos..k` of a canonical representative
/// whose first nonzero coefficient is at `first` and equals 1.
fn list_odometer(
    _f: &Gf,
    k: usize,
    pos: usize,
    p: u64,
    c: &mut [u64],
    emit: &mut dyn FnMut(&[u64]),
) {
    if pos == k {
        emit(c);
        return;
    }
    for v in 0..p {
        c[pos] = v;
        list_odometer(_f, k, pos + 1, p, c, emit);
    }
    c[pos] = 0;
}

/// Arm T: histogram the agreement (number of zeros on the base) of seeded
/// random codewords with the zero received word, and check the theorem-level
/// bound `agreement ≤ k`.
pub fn agreement_profile(
    la: &LaCode,
    f: &Gf,
    base: &[Pt],
    k: usize,
    samples: u64,
    seed: u64,
) -> AgreementProfile {
    let mut rng = SplitMix64::new(seed);
    let mut hist = vec![0u64; k + 1];
    let mut muls = 0u64;
    let mut max_agreement = 0usize;
    let mut violations = 0u64;
    for _ in 0..samples {
        let c: Vec<u64> = (0..k).map(|_| rng.next_below(f.p as usize) as u64).collect();
        if c.iter().all(|&v| v == 0) {
            continue;
        }
        let evals = la.codeword(f, &c, &mut muls);
        let agreement = evals.iter().filter(|&&v| v == 0).count();
        if agreement > k {
            violations += 1;
        }
        max_agreement = max_agreement.max(agreement);
        hist[agreement.min(k)] += 1;
    }
    let b = base.len() as u64;
    AgreementProfile {
        samples,
        field_muls: muls,
        histogram: hist,
        max_agreement,
        bound_violations: violations,
        gs_radius_card_form: isqrt(b.saturating_mul(k as u64)),
        gs_radius_sqrt_bk_minus_1: isqrt(b.saturating_mul(k as u64 - 1)),
    }
}

fn isqrt(n: u64) -> u64 {
    let mut r = 0u64;
    while (r + 1) * (r + 1) <= n {
        r += 1;
    }
    r
}

/// Planted-direction control: given a subset that sums to the target, find
/// (up to scale) the function in `L(A)` vanishing on it, and return its zero
/// set on the whole base.  The kernel of the vanishing system must be
/// one-dimensional; otherwise [`EcdError::PlantedKernelNotOneDimensional`].
pub fn planted_codeword(
    la: &LaCode,
    f: &Gf,
    base: &[Pt],
    subset: &[usize],
) -> Result<(Vec<u64>, Vec<usize>), EcdError> {
    let k = la.eval_matrix().len();
    if subset.len() != k {
        return Err(EcdError::BaseTooSmallForDecomposition);
    }
    // M[r][j] = basis j evaluated at subset point r; solve M c = 0.
    let m: Vec<Vec<u64>> = subset
        .iter()
        .map(|&i| (0..k).map(|j| la.eval_matrix()[j][i]).collect())
        .collect();
    let mut pivots: Vec<usize> = Vec::new();
    let mut aug = m.clone();
    let mut r = 0usize;
    for col in 0..k {
        let mut sel = None;
        for rr in r..k {
            if aug[rr][col] != 0 {
                sel = Some(rr);
                break;
            }
        }
        let Some(sel) = sel else { continue };
        aug.swap(r, sel);
        let norm = f.inv(aug[r][col]);
        for v in aug[r].iter_mut() {
            *v = f.mul(*v, norm);
        }
        for rr in 0..k {
            if rr != r && aug[rr][col] != 0 {
                let coef = aug[rr][col];
                for j in 0..k {
                    aug[rr][j] = f.sub(aug[rr][j], f.mul(coef, aug[r][j]));
                }
            }
        }
        pivots.push(col);
        r += 1;
    }
    if k - pivots.len() != 1 {
        return Err(EcdError::PlantedKernelNotOneDimensional);
    }
    let free = (0..k).find(|c| !pivots.contains(c)).expect("a free column exists");
    let mut cv = vec![0u64; k];
    cv[free] = 1;
    for (ri, &col) in pivots.iter().enumerate() {
        cv[col] = f.neg(aug[ri][free]);
    }
    let mut muls = 0u64;
    let evals = la.codeword(f, &cv, &mut muls);
    let zeros: Vec<usize> = (0..base.len())
        .filter(|&i| evals[i] == 0)
        .collect();
    Ok((cv, zeros))
}

/// One measured cell, fully recorded for the PR evidence.
#[derive(Clone, Debug, Serialize)]
pub struct CellRecord {
    pub name: String,
    pub p: u64,
    pub a: u64,
    pub b: u64,
    pub base_size: usize,
    pub k: usize,
    pub target_seed: u64,
    pub target_reseeds: u64,
    pub target: (u64, u64),
    pub curve_order: u64,
    pub setup: SetupWork,
    pub enumerate: Option<EnumerateOutcome>,
    pub list_decode: Option<ListDecodeOutcome>,
    pub agreement: AgreementProfile,
    pub relation_sets_equal: Option<bool>,
    pub expected_yield_heuristic: String,
}

/// The frozen cell list of the pre-registration (see module docs).  Cell
/// names are stable; arms are `None` where censored, with the censoring
/// recorded in the report, never silently dropped.
pub fn preregistered_cells() -> Vec<(&'static str, u64, usize, usize, bool, bool)> {
    // (name, p, B, k, run_enum, run_list)
    vec![
        ("S1.2", 65537, 256, 2, true, true),
        ("S1.3", 65537, 256, 3, true, false),
        ("S1.4", 65537, 256, 4, true, false),
        ("S1.5", 65537, 256, 5, true, false),
        ("S1.6", 65537, 256, 6, false, false),
        ("S2.2", 509, 64, 2, true, true),
        ("S2.3", 509, 64, 3, true, true),
        ("S2.4", 509, 64, 4, true, true),
        ("S3.6", 509, 96, 6, true, false),
    ]
}

const CURVE_A: u64 = 3;
const CURVE_B: u64 = 7;
const TARGET_SEED_BASE: u64 = 20261213;
const TARGET_SEED_STRIDE: u64 = 7919;
const ARM_T_SAMPLES: u64 = 4096;
const ARM_T_SEED_BASE: u64 = 20261213;
const ARM_T_SEED_STRIDE: u64 = 104729;

/// The deterministic factor-base rule: `x = 1, 2, …`; keep `(x, ±√(x³+3x+7))`
/// until `B` points are collected.
pub fn factor_base(f: &Gf, b: usize) -> Result<Vec<Pt>, EcdError> {
    let mut pts = Vec::with_capacity(b);
    let mut x = 1u64;
    while pts.len() < b && x < f.p {
        let v = f.add(f.add(f.mul(f.mul(x, x), x), f.mul(CURVE_A, x)), CURVE_B);
        if let Some(s) = f.sqrt(v) {
            pts.push(Pt::Aff(x, s));
            if pts.len() < b {
                pts.push(Pt::Aff(x, f.neg(s)));
            }
        }
        x += 1;
    }
    if pts.len() < b {
        return Err(EcdError::BaseExhausted);
    }
    Ok(pts)
}

/// Plant the target for a cell: the group sum of a seeded random k-subset of
/// the base, retried until the preconditions hold.  Returns the target, the
/// final seed, and the retry count.
pub fn plant_target(curve: &Curve, base: &[Pt], k: usize, seed: u64) -> (Pt, u64, u64) {
    let mut s = seed;
    loop {
        let mut rng = SplitMix64::new(s);
        let idx = rng.sample_k_subset(base.len(), k);
        let mut sum = Pt::Inf;
        for &i in &idx {
            sum = curve.add(sum, base[i]);
        }
        if let Pt::Aff(_, y) = sum {
            if y != 0 && !base.contains(&sum) && !base.contains(&curve.neg(sum)) {
                return (sum, s, s - seed);
            }
        }
        s += 1;
    }
}

/// Measure one pre-registered cell end to end.
pub fn measure_cell(
    name: &str,
    p: u64,
    base_size: usize,
    k: usize,
    run_enum: bool,
    run_list: bool,
) -> CellRecord {
    let f = Gf::prime(p);
    let curve = Curve::short_weierstrass(f.clone(), CURVE_A, CURVE_B, name);
    let base = factor_base(&f, base_size).expect("factor base rule");
    let target_seed = TARGET_SEED_BASE + TARGET_SEED_STRIDE * k as u64;
    let (target, final_seed, reseeds) = plant_target(&curve, &base, k, target_seed);
    let (tx, ty) = match target {
        Pt::Aff(x, y) => (x, y),
        Pt::Inf => (0, 0),
    };
    let curve_order = curve.order();
    let la = LaCode::new(&curve, &f, &base, target, k).expect("L(A) construction");
    let setup = la.setup_work();

    let enumerate = run_enum.then(|| enumerate_relations(&curve, &base, target, k));
    let list_decode = run_list.then(|| list_decode_zero_word(&la, &curve, &base, target, k));
    let agreement = agreement_profile(
        &la,
        &f,
        &base,
        k,
        ARM_T_SAMPLES,
        ARM_T_SEED_BASE + ARM_T_SEED_STRIDE * k as u64,
    );
    let relation_sets_equal = match (&enumerate, &list_decode) {
        (Some(e), Some(l)) => {
            let mut a: Vec<Vec<usize>> = e.relations.clone();
            let mut b: Vec<Vec<usize>> = l.relations.clone();
            a.sort_unstable();
            b.sort_unstable();
            Some(a == b)
        }
        _ => None,
    };
    let subsets = binomial(base_size as u64, k as u64);
    CellRecord {
        name: name.to_string(),
        p,
        a: CURVE_A,
        b: CURVE_B,
        base_size,
        k,
        target_seed: final_seed,
        target_reseeds: reseeds,
        target: (tx, ty),
        curve_order,
        setup,
        enumerate,
        list_decode,
        agreement,
        relation_sets_equal,
        expected_yield_heuristic: format!(
            "C({},{}) / #E = {} / {} ≈ {:.2} (heuristic; planted target adds ≥ 1)",
            base_size,
            k,
            subsets,
            curve_order,
            subsets as f64 / curve_order as f64
        ),
    }
}

fn binomial(n: u64, k: u64) -> u64 {
    if k > n {
        return 0;
    }
    let mut r = 1u64;
    for i in 0..k {
        r = r.saturating_mul(n - i) / (i + 1);
    }
    r
}

/// Run every pre-registered cell.  The heavy arm-E cells (S1.4, S1.5) are
/// long; the driver is written so a cell can be run on its own.
pub fn run_preregistered_cells() -> Vec<CellRecord> {
    preregistered_cells()
        .into_iter()
        .map(|(name, p, b, k, re, rl)| measure_cell(name, p, b, k, re, rl))
        .collect()
}

#[cfg(test)]
#[path = "elliptic_code_decoding_tests.rs"]
mod tests;
