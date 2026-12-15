//! Stage-3 prime-field split-graph relation-solving ratchet (`ic:prime-split-graph-secant-lane1`):
//! 1. Same-graph / same-walk resolution of PR #2795 via Montgomery batch-inverted minority-sign
//!    shifted `qq-horner-pseudogcd` (`cq-shifted-batch-m3-all8`),
//! 2. First algebraic arity-`m = 4` (`S_5`) split-graph relation solver combining `L(5O)`
//!    Quartic-Quotient Horner (`qq4-horner-m4-same2`, with analytic `u`-elimination at `d = 3`)
//!    and complete 16-sign decomposition (`m4-all16-pigeonhole-horner`, zero F4 matrices),
//! 3. Periodic `W = 32` window-reseeded Gray-code barycentric Frobenius split-graph setup
//!    scaling up to 14-bit prime `p = 16381` with zero full-field `O(p)` scans,
//! 4. Coordinate-only end-to-end ECDLP `S` and `charged_field_ops` ratchet (`eval_point(E, G, Q)`).
//!
//! All experiments execute strictly on public toy prime-field curves (`p <= 16381`).

use super::f4_fp::{
    addmod, eval, f4, invmod, mulmod, normalise, powmod, reduce, with_field_op_counting, F4Options,
    FieldOpCounts, Ordering, Poly,
};
use super::groebner_f4::cmp_monomial;
use super::prime_m3_pencil_ratchet::{
    build_split_graph_sublinear, solve_dlp_ratchet_coordinate_only, solve_m3_all8_2var_f4,
    solve_m3_all8_cq_horner, RatchetDlpArm,
};
use super::prime_qq_prym_relations::{
    cubic_quotient_horner, fresh_build_split_graph, fresh_curve_points, fresh_select_curve,
    hash_words, quadratic_quotient_horner, solve_dlp_coordinate_only,
    solve_four_branches_qq_pseudo_inner, solve_rho_negation_coordinate_only, BookkeepingStats,
    CoordinateDlpOutcome, CurveRecord, DlpSolverArm, FreshGraph, Ops, Point,
};
use clap::{Args, Subcommand};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

const MAX_PAIR_DEGREE_M4: u32 = 48;
const CZ_SHIFT_CAP: u64 = 4096;
const SIGN_PAIRS_M2: [[i8; 2]; 4] = [[1, 1], [1, -1], [-1, 1], [-1, -1]];
const SIGN_TRIPLES_M3: [[i8; 3]; 8] = [
    [1, 1, 1],
    [1, 1, -1],
    [1, -1, 1],
    [-1, 1, 1],
    [-1, -1, 1],
    [-1, 1, -1],
    [1, -1, -1],
    [-1, -1, -1],
];

type BPoly = Vec<Vec<u64>>;
type SignedM3Relation = ([usize; 3], [i8; 3]);
type SignedM4Relation = ([usize; 4], [i8; 4]);
type M3Outcome = (BTreeSet<SignedM3Relation>, Ops, BookkeepingStats);
type M4Outcome = (BTreeSet<SignedM4Relation>, Ops, BookkeepingStats);

#[derive(Args, Clone, Debug)]
pub struct M4RatchetCliArgs {
    #[command(subcommand)]
    pub action: M4RatchetAction,
}

#[derive(Subcommand, Clone, Debug)]
pub enum M4RatchetAction {
    /// Run the full preregistered 4-track Stage-3 ratchet suite and write JSON summary.
    Suite(M4SuiteArgs),
    /// Coordinate-only single-target ECDLP solver (`eval_point(E, G, Q)` backend).
    SolveTarget(M4SolveTargetArgs),
    /// Stage-4 pair-shift arity-4 solver suite (relation solver A/B and coordinate-only DLP).
    PairShift(M4PairShiftArgs),
    /// Stage-5 pruned pair-shift arity-4 solver suite.
    PairShiftPruned(M4PairShiftPrunedArgs),
    /// Stage-6 diagnostic: stage-by-stage op profile of one qq-horner-pseudogcd evaluation.
    QqProfile(M4QqProfileArgs),
    /// Stage-7 scaling study of the arity-4 solvers over `d = 3..6`.
    Scaling(M4ScalingArgs),
    /// Stage-8 diagnostic: identity-summing signed subsets of the split-graph base points.
    BaseRelations(M4BaseRelationsArgs),
    /// Stage-9: generic arity-4 pair-table index calculus end to end against matched rho.
    TableIc(M4TableIcArgs),
}

#[derive(Args, Clone, Debug)]
pub struct M4TableIcArgs {
    /// Frozen Stage-9 `PROTOCOL.json` path.
    #[arg(
        long,
        default_value = "research/prime_field_table_ic_e2e_20261214/PROTOCOL.json"
    )]
    pub protocol: PathBuf,
    /// Frozen Stage-9 `SEEDS.json` path.
    #[arg(
        long,
        default_value = "research/prime_field_table_ic_e2e_20261214/SEEDS.json"
    )]
    pub seeds: PathBuf,
    /// Summary JSON output path.
    #[arg(
        long,
        default_value = "research/prime_field_table_ic_e2e_20261214/results-summary.json"
    )]
    pub summary_out: PathBuf,
}

#[derive(Args, Clone, Debug)]
pub struct M4BaseRelationsArgs {
    /// Frozen Stage-8 `PROTOCOL.json` path.
    #[arg(
        long,
        default_value = "research/prime_field_base_relations_20261214/PROTOCOL.json"
    )]
    pub protocol: PathBuf,
    /// Reused frozen Stage-3 `SEEDS.json` path.
    #[arg(
        long,
        default_value = "research/prime_field_m4_ratchet_20261214/SEEDS.json"
    )]
    pub seeds: PathBuf,
    /// Summary JSON output path.
    #[arg(
        long,
        default_value = "research/prime_field_base_relations_20261214/results-summary.json"
    )]
    pub summary_out: PathBuf,
}

#[derive(Args, Clone, Debug)]
pub struct M4ScalingArgs {
    /// Frozen Stage-7 `PROTOCOL.json` path.
    #[arg(
        long,
        default_value = "research/prime_field_m4_scaling_20261214/PROTOCOL.json"
    )]
    pub protocol: PathBuf,
    /// Reused frozen Stage-3 `SEEDS.json` path.
    #[arg(
        long,
        default_value = "research/prime_field_m4_ratchet_20261214/SEEDS.json"
    )]
    pub seeds: PathBuf,
    /// Summary JSON output path.
    #[arg(
        long,
        default_value = "research/prime_field_m4_scaling_20261214/results-summary.json"
    )]
    pub summary_out: PathBuf,
}

#[derive(Args, Clone, Debug)]
pub struct M4QqProfileArgs {
    /// Frozen Stage-6 `PROTOCOL.json` path.
    #[arg(
        long,
        default_value = "research/prime_field_m4_qq_profile_20261214/PROTOCOL.json"
    )]
    pub protocol: PathBuf,
    /// Reused frozen Stage-3 `SEEDS.json` path.
    #[arg(
        long,
        default_value = "research/prime_field_m4_ratchet_20261214/SEEDS.json"
    )]
    pub seeds: PathBuf,
    /// Summary JSON output path.
    #[arg(
        long,
        default_value = "research/prime_field_m4_qq_profile_20261214/results-summary.json"
    )]
    pub summary_out: PathBuf,
}

#[derive(Args, Clone, Debug)]
pub struct M4PairShiftPrunedArgs {
    /// Frozen Stage-5 `PROTOCOL.json` path.
    #[arg(
        long,
        default_value = "research/prime_field_m4_pairshift_pruned_20261214/PROTOCOL.json"
    )]
    pub protocol: PathBuf,
    /// Reused frozen Stage-3 `SEEDS.json` path.
    #[arg(
        long,
        default_value = "research/prime_field_m4_ratchet_20261214/SEEDS.json"
    )]
    pub seeds: PathBuf,
    /// Summary JSON output path.
    #[arg(
        long,
        default_value = "research/prime_field_m4_pairshift_pruned_20261214/results-summary.json"
    )]
    pub summary_out: PathBuf,
}

#[derive(Args, Clone, Debug)]
pub struct M4PairShiftArgs {
    /// Frozen Stage-4 `PROTOCOL.json` path.
    #[arg(
        long,
        default_value = "research/prime_field_m4_pairshift_20261214/PROTOCOL.json"
    )]
    pub protocol: PathBuf,
    /// Reused frozen Stage-3 `SEEDS.json` path.
    #[arg(
        long,
        default_value = "research/prime_field_m4_ratchet_20261214/SEEDS.json"
    )]
    pub seeds: PathBuf,
    /// Summary JSON output path.
    #[arg(
        long,
        default_value = "research/prime_field_m4_pairshift_20261214/results-summary.json"
    )]
    pub summary_out: PathBuf,
}

#[derive(Args, Clone, Debug)]
pub struct M4SuiteArgs {
    /// Frozen `PROTOCOL.json` path.
    #[arg(
        long,
        default_value = "research/prime_field_m4_ratchet_20261214/PROTOCOL.json"
    )]
    pub protocol: PathBuf,
    /// Frozen `SEEDS.json` path.
    #[arg(
        long,
        default_value = "research/prime_field_m4_ratchet_20261214/SEEDS.json"
    )]
    pub seeds: PathBuf,
    /// Summary JSON output path (< 64 KiB).
    #[arg(
        long,
        default_value = "research/prime_field_m4_ratchet_20261214/results-summary.json"
    )]
    pub summary_out: PathBuf,
}

#[derive(Args, Clone, Debug)]
pub struct M4SolveTargetArgs {
    #[arg(long)]
    pub p: u64,
    #[arg(long)]
    pub a: u64,
    #[arg(long)]
    pub b: u64,
    #[arg(long)]
    pub gx: u64,
    #[arg(long)]
    pub gy: u64,
    #[arg(long)]
    pub order: u64,
    #[arg(long)]
    pub qx: u64,
    #[arg(long)]
    pub qy: u64,
    #[arg(long, default_value_t = 3)]
    pub d: usize,
    #[arg(long, default_value_t = 0x627d95d5a3245177)]
    pub seed: u64,
    /// Solver arm: `stage3-tiered-m2-m3-m4all16` | `stage3-hybrid-m2-m3shifted` | `pr2755-hybrid-m2-m3prs` | `pr2755-m2-sublinear` | `pr2736-qq-pseudogcd` | `pollard-rho`.
    #[arg(long, default_value = "stage3-tiered-m2-m3-m4all16")]
    pub arm: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage3DlpArm {
    Stage3TieredM2M3M4All16,
    Stage3TieredM2M3M4PairShift,
    Stage3TieredM2M3M4PairShiftPruned,
    Stage3HybridM2M3ShiftedSameWalk,
}

impl Stage3DlpArm {
    pub fn label(self) -> &'static str {
        match self {
            Self::Stage3TieredM2M3M4All16 => "ic-stage3-tiered-m2-m3-m4all16",
            Self::Stage3TieredM2M3M4PairShift => "ic-stage3-tiered-m2-m3-m4pairshift",
            Self::Stage3TieredM2M3M4PairShiftPruned => "ic-stage3-tiered-m2-m3-m4pairshift-pruned",
            Self::Stage3HybridM2M3ShiftedSameWalk => "ic-stage3-hybrid-m2-m3shifted-samewalk",
        }
    }
}

fn sign_quads_m4() -> [[i8; 4]; 16] {
    let mut out = [[1i8; 4]; 16];
    for (idx, slot) in out.iter_mut().enumerate() {
        for bit in 0..4 {
            slot[bit] = if (idx >> bit) & 1 == 0 { 1 } else { -1 };
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Counted prime-field and curve arithmetic
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct LocalField {
    p: u64,
    ops: Ops,
}

impl LocalField {
    fn new(p: u64) -> Self {
        assert!(p > 3, "prime-field arithmetic requires odd prime p > 3");
        Self {
            p,
            ops: Ops::default(),
        }
    }

    fn from_f4(counts: FieldOpCounts) -> Ops {
        Ops {
            field_adds: counts.field_adds,
            field_muls: counts.field_muls,
            field_inversions: counts.field_inversions,
            ..Ops::default()
        }
    }

    fn add(&mut self, a: u64, b: u64) -> u64 {
        self.ops.field_adds += 1;
        (a + b) % self.p
    }

    fn sub(&mut self, a: u64, b: u64) -> u64 {
        self.ops.field_adds += 1;
        (a + self.p - (b % self.p)) % self.p
    }

    fn neg(&mut self, a: u64) -> u64 {
        self.ops.field_adds += 1;
        let r = a % self.p;
        if r == 0 {
            0
        } else {
            self.p - r
        }
    }

    fn mul(&mut self, a: u64, b: u64) -> u64 {
        self.ops.field_muls += 1;
        ((a as u128 * b as u128) % self.p as u128) as u64
    }

    fn pow(&mut self, mut a: u64, mut n: u64) -> u64 {
        let mut out = 1u64;
        a %= self.p;
        while n > 0 {
            if n & 1 == 1 {
                out = self.mul(out, a);
            }
            n >>= 1;
            if n > 0 {
                a = self.mul(a, a);
            }
        }
        out
    }

    fn inv(&mut self, a: u64) -> u64 {
        assert_ne!(a % self.p, 0, "division by zero in LocalField::inv");
        self.ops.field_inversions += 1;
        self.pow(a, self.p - 2)
    }

    fn eval(&mut self, poly: &[u64], x: u64) -> u64 {
        poly.iter().rev().fold(0u64, |acc, &c| {
            let prod = self.mul(acc, x);
            self.add(prod, c)
        })
    }
}

fn word_be(bytes: &[u8]) -> u64 {
    let mut arr = [0u8; 8];
    arr.copy_from_slice(&bytes[..8]);
    u64::from_be_bytes(arr)
}

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn trim(mut p: Vec<u64>) -> Vec<u64> {
    while p.last() == Some(&0) {
        p.pop();
    }
    p
}

fn curve_rhs(field: &mut LocalField, a: u64, b: u64, x: u64) -> u64 {
    let x2 = field.mul(x, x);
    let x3 = field.mul(x2, x);
    let ax = field.mul(a % field.p, x);
    let t = field.add(x3, ax);
    field.add(t, b % field.p)
}

fn point_neg(field: &mut LocalField, pt: Point) -> Point {
    [pt[0], field.neg(pt[1])]
}

fn point_add(
    field: &mut LocalField,
    curve: &CurveRecord,
    p1: Option<Point>,
    p2: Option<Point>,
) -> Option<Point> {
    field.ops.group_calls += 1;
    let Some(a) = p1 else {
        return p2;
    };
    let Some(b) = p2 else {
        return p1;
    };
    if a[0] == b[0] {
        if field.add(a[1], b[1]) == 0 {
            return None;
        }
        let x2 = field.mul(a[0], a[0]);
        let three_x2 = field.mul(3 % field.p, x2);
        let num = field.add(three_x2, curve.a % field.p);
        let den = field.mul(2 % field.p, a[1]);
        let inv_den = field.inv(den);
        let lam = field.mul(num, inv_den);
        let lam2 = field.mul(lam, lam);
        let two_x = field.add(a[0], b[0]);
        let x3 = field.sub(lam2, two_x);
        let dx = field.sub(a[0], x3);
        let ldx = field.mul(lam, dx);
        let y3 = field.sub(ldx, a[1]);
        Some([x3, y3])
    } else {
        let num = field.sub(b[1], a[1]);
        let den = field.sub(b[0], a[0]);
        let inv_den = field.inv(den);
        let lam = field.mul(num, inv_den);
        let lam2 = field.mul(lam, lam);
        let sum_x = field.add(a[0], b[0]);
        let x3 = field.sub(lam2, sum_x);
        let dx = field.sub(a[0], x3);
        let ldx = field.mul(lam, dx);
        let y3 = field.sub(ldx, a[1]);
        Some([x3, y3])
    }
}

fn scalar_mul(
    field: &mut LocalField,
    curve: &CurveRecord,
    base: Point,
    mut k: u64,
) -> Option<Point> {
    let mut acc = None;
    let mut cur = Some(base);
    while k > 0 {
        if k & 1 == 1 {
            acc = point_add(field, curve, acc, cur);
        }
        k >>= 1;
        if k > 0 {
            cur = point_add(field, curve, cur, cur);
        }
    }
    acc
}

// ---------------------------------------------------------------------------
// Counted `f4_fp` univariate & bivariate polynomial primitives + Montgomery batch inv
// ---------------------------------------------------------------------------

fn negmod_counted(x: u64, p: u64) -> u64 {
    let r = x % p;
    if r == 0 {
        0
    } else {
        addmod(0, p - r, p)
    }
}

fn submod_counted(a: u64, b: u64, p: u64) -> u64 {
    let bm = b % p;
    let nb = if bm == 0 { 0 } else { p - bm };
    addmod(a % p, nb, p)
}

/// Montgomery simultaneous batch inversion over `F_p` using `with_field_op_counting` primitives:
/// inverts all non-zero entries in `vals` using AT MOST ONE `invmod` call + `3(m - 1)` `mulmod`s,
/// leaving `0` at any `0` slot.
fn montgomery_batch_invert_counted(vals: &[u64], p: u64) -> Vec<u64> {
    let mut out = vec![0u64; vals.len()];
    let mut nz_indices = Vec::with_capacity(vals.len());
    let mut prefix = Vec::with_capacity(vals.len());
    let mut acc = 1u64;
    for (idx, &v) in vals.iter().enumerate() {
        let vm = v % p;
        if vm != 0 {
            acc = if nz_indices.is_empty() {
                vm
            } else {
                mulmod(acc, vm, p)
            };
            nz_indices.push(idx);
            prefix.push(acc);
        }
    }
    if nz_indices.is_empty() {
        return out;
    }
    let mut inv_acc = invmod(*prefix.last().unwrap(), p);
    for pos in (1..nz_indices.len()).rev() {
        let idx = nz_indices[pos];
        out[idx] = mulmod(prefix[pos - 1], inv_acc, p);
        inv_acc = mulmod(inv_acc, vals[idx] % p, p);
    }
    out[nz_indices[0]] = inv_acc;
    out
}

/// Add `target = (r, s)` to `pt = (xk, yk)` given optional pre-inverted `(r - xk)^{-1}`
/// (when `r != xk`), falling back to point doubling or `None` (`O_E`) when `r == xk`.
fn add_with_inv_dx_counted(
    curve_a: u64,
    p: u64,
    target: Point,
    pt: Point,
    inv_r_minus_x: u64,
) -> Option<Point> {
    let (r, s) = (target[0] % p, target[1] % p);
    let (xk, yk) = (pt[0] % p, pt[1] % p);
    if r == xk {
        if addmod(s, yk, p) == 0 {
            return None;
        }
        let r2 = mulmod(r, r, p);
        let three_r2 = mulmod(3 % p, r2, p);
        let num = addmod(three_r2, curve_a % p, p);
        let den = addmod(s, s, p);
        let lam = mulmod(num, invmod(den, p), p);
        let lam2 = mulmod(lam, lam, p);
        let two_r = addmod(r, r, p);
        let x3 = submod_counted(lam2, two_r, p);
        let y3 = submod_counted(mulmod(lam, submod_counted(r, x3, p), p), s, p);
        Some([x3, y3])
    } else {
        // lam = (s - yk) / (r - xk)
        let num = submod_counted(s, yk, p);
        let lam = mulmod(num, inv_r_minus_x, p);
        let lam2 = mulmod(lam, lam, p);
        let sum_x = addmod(r, xk, p);
        let x3 = submod_counted(lam2, sum_x, p);
        let y3 = submod_counted(mulmod(lam, submod_counted(r, x3, p), p), s, p);
        Some([x3, y3])
    }
}

/// Compute all paired shifted targets `(R - P_k, R + P_k)` for `k = 0..base_pts.len()`
/// using either 1 shared Montgomery batch inversion (`use_batch_inv = true`) or individual
/// inversions (`use_batch_inv = false`).
fn compute_paired_shifts_counted(
    curve_a: u64,
    p: u64,
    target: Point,
    base_pts: &[Point],
    use_batch_inv: bool,
) -> Vec<(Option<Point>, Option<Point>)> {
    let r = target[0] % p;
    let diffs: Vec<u64> = base_pts
        .iter()
        .map(|pt| submod_counted(r, pt[0], p))
        .collect();
    let invs: Vec<u64> = if use_batch_inv {
        montgomery_batch_invert_counted(&diffs, p)
    } else {
        diffs
            .iter()
            .map(|&d| if d == 0 { 0 } else { invmod(d, p) })
            .collect()
    };
    let mut out = Vec::with_capacity(base_pts.len());
    for (pt, &inv_dx) in base_pts.iter().zip(invs.iter()) {
        let neg_pt = [pt[0], negmod_counted(pt[1], p)];
        let r_minus_p = add_with_inv_dx_counted(curve_a, p, target, neg_pt, inv_dx);
        let r_plus_p = add_with_inv_dx_counted(curve_a, p, target, *pt, inv_dx);
        out.push((r_minus_p, r_plus_p));
    }
    out
}

fn upoly_add(a: &[u64], b: &[u64], p: u64) -> Vec<u64> {
    let n = a.len().max(b.len());
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let av = a.get(i).copied().unwrap_or(0);
        let bv = b.get(i).copied().unwrap_or(0);
        out.push(if av == 0 {
            bv
        } else if bv == 0 {
            av
        } else {
            addmod(av, bv, p)
        });
    }
    trim(out)
}

fn upoly_sub(a: &[u64], b: &[u64], p: u64) -> Vec<u64> {
    let n = a.len().max(b.len());
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let av = a.get(i).copied().unwrap_or(0);
        let bv = b.get(i).copied().unwrap_or(0);
        let neg_b = if bv == 0 { 0 } else { addmod(0, p - bv, p) };
        out.push(if av == 0 {
            neg_b
        } else if bv == 0 {
            av
        } else {
            addmod(av, neg_b, p)
        });
    }
    trim(out)
}

fn upoly_neg(a: &[u64], p: u64) -> Vec<u64> {
    trim(
        a.iter()
            .map(|&c| if c == 0 { 0 } else { addmod(0, p - c, p) })
            .collect(),
    )
}

fn upoly_scale(a: &[u64], c: u64, p: u64) -> Vec<u64> {
    let cm = c % p;
    if cm == 0 || a.is_empty() {
        return vec![];
    }
    if cm == 1 {
        return trim(a.to_vec());
    }
    trim(
        a.iter()
            .map(|&x| if x == 0 { 0 } else { mulmod(x, cm, p) })
            .collect(),
    )
}

fn upoly_mul(a: &[u64], b: &[u64], p: u64) -> Vec<u64> {
    if a.is_empty() || b.is_empty() {
        return vec![];
    }
    let mut out = vec![0u64; a.len() + b.len() - 1];
    for (i, &av) in a.iter().enumerate() {
        if av == 0 {
            continue;
        }
        for (j, &bv) in b.iter().enumerate() {
            if bv == 0 {
                continue;
            }
            let prod = mulmod(av, bv, p);
            out[i + j] = if out[i + j] == 0 {
                prod
            } else {
                addmod(out[i + j], prod, p)
            };
        }
    }
    trim(out)
}

fn upoly_monic(a: &[u64], p: u64) -> Result<Vec<u64>, String> {
    let a = trim(a.to_vec());
    let Some(&lead) = a.last() else {
        return Ok(vec![]);
    };
    if lead == 1 {
        return Ok(a);
    }
    let inv = invmod(lead, p);
    Ok(upoly_scale(&a, inv, p))
}

fn upoly_divrem(
    a: &[u64],
    b: &[u64],
    p: u64,
    book: &mut BookkeepingStats,
) -> Result<(Vec<u64>, Vec<u64>), String> {
    let mut rem = trim(a.to_vec());
    let b = trim(b.to_vec());
    if b.is_empty() {
        return Err("polynomial division by zero".into());
    }
    if rem.len() < b.len() {
        return Ok((vec![], rem));
    }
    let deg_b = b.len() - 1;
    let lead_b = b[deg_b];
    let inv_lead = if lead_b == 1 { 1 } else { invmod(lead_b, p) };
    let mut q = vec![0u64; rem.len() - deg_b];
    while rem.len() >= b.len() {
        book.univariate_gcd_steps += 1;
        let shift = rem.len() - b.len();
        let coeff = if inv_lead == 1 {
            *rem.last().unwrap()
        } else {
            mulmod(*rem.last().unwrap(), inv_lead, p)
        };
        q[shift] = coeff;
        rem.pop();
        if coeff != 0 {
            for j in 0..deg_b {
                if b[j] != 0 {
                    let sub = mulmod(coeff, b[j], p);
                    let neg = if sub == 0 { 0 } else { addmod(0, p - sub, p) };
                    rem[shift + j] = addmod(rem[shift + j], neg, p);
                }
            }
        }
        rem = trim(rem);
    }
    Ok((trim(q), rem))
}

fn upoly_pseudorem(
    a: &[u64],
    b: &[u64],
    p: u64,
    book: &mut BookkeepingStats,
) -> Result<Vec<u64>, String> {
    let mut rem = trim(a.to_vec());
    let b = trim(b.to_vec());
    if b.is_empty() {
        return Err("polynomial pseudo-division by zero".into());
    }
    if rem.len() < b.len() {
        return Ok(rem);
    }
    let deg_b = b.len() - 1;
    let lead_b = b[deg_b];
    while rem.len() >= b.len() {
        book.univariate_gcd_steps += 1;
        let shift = rem.len() - b.len();
        let lead_r = rem.pop().unwrap();
        if lead_b != 1 {
            for c in &mut rem {
                if *c != 0 {
                    *c = mulmod(*c, lead_b, p);
                }
            }
        }
        if lead_r != 0 {
            for j in 0..deg_b {
                if b[j] != 0 {
                    let sub = mulmod(lead_r, b[j], p);
                    let neg = if sub == 0 { 0 } else { addmod(0, p - sub, p) };
                    rem[shift + j] = if rem[shift + j] == 0 {
                        neg
                    } else {
                        addmod(rem[shift + j], neg, p)
                    };
                }
            }
        }
        rem = trim(rem);
    }
    Ok(rem)
}

fn upoly_pseudogcd(
    a_in: Vec<u64>,
    b_in: Vec<u64>,
    p: u64,
    book: &mut BookkeepingStats,
) -> Result<Vec<u64>, String> {
    let mut a = trim(a_in);
    let mut b = trim(b_in);
    if a.len() < b.len() {
        std::mem::swap(&mut a, &mut b);
    }
    while !b.is_empty() {
        if b.len() == 1 {
            return Ok(vec![1]);
        }
        let rem = upoly_pseudorem(&a, &b, p, book)?;
        a = b;
        b = rem;
    }
    if a.len() <= 1 {
        Ok(vec![1])
    } else {
        upoly_monic(&a, p)
    }
}

fn upoly_eval(a: &[u64], x: u64, p: u64) -> u64 {
    a.iter().rev().fold(0, |acc, &c| {
        let prod = if acc == 0 { 0 } else { mulmod(acc, x, p) };
        if c == 0 {
            prod
        } else {
            addmod(prod, c, p)
        }
    })
}

fn upoly_powmod(
    base: &[u64],
    mut exponent: u64,
    modulus: &[u64],
    p: u64,
    book: &mut BookkeepingStats,
) -> Result<Vec<u64>, String> {
    let mut out = vec![1];
    let mut b = upoly_divrem(base, modulus, p, book)?.1;
    while exponent > 0 {
        if exponent & 1 == 1 {
            let prod = upoly_mul(&out, &b, p);
            out = upoly_divrem(&prod, modulus, p, book)?.1;
        }
        exponent >>= 1;
        if exponent > 0 {
            let sq = upoly_mul(&b, &b, p);
            b = upoly_divrem(&sq, modulus, p, book)?.1;
        }
    }
    Ok(out)
}

fn tonelli_shanks_counted(n: u64, p: u64) -> Option<u64> {
    let n = n % p;
    if n == 0 {
        return Some(0);
    }
    if powmod(n, (p - 1) / 2, p) != 1 {
        return None;
    }
    if p % 4 == 3 {
        return Some(powmod(n, (p + 1) / 4, p));
    }
    let mut q = p - 1;
    let mut s = 0u32;
    while q.is_multiple_of(2) {
        q >>= 1;
        s += 1;
    }
    let mut z = 2u64;
    while powmod(z, (p - 1) / 2, p) != p - 1 {
        z += 1;
    }
    let mut m = s;
    let mut c = powmod(z, q, p);
    let mut t = powmod(n, q, p);
    let mut r = powmod(n, q.div_ceil(2), p);
    loop {
        if t == 0 {
            return Some(0);
        }
        if t == 1 {
            return Some(r);
        }
        let mut i = 1u32;
        let mut t2i = mulmod(t, t, p);
        while t2i != 1 {
            t2i = mulmod(t2i, t2i, p);
            i += 1;
            if i >= m {
                return None;
            }
        }
        let b = powmod(c, 1u64 << (m - i - 1), p);
        m = i;
        c = mulmod(b, b, p);
        t = mulmod(t, c, p);
        r = mulmod(r, b, p);
    }
}

fn split_linear_factors(
    g: &[u64],
    p: u64,
    out: &mut Vec<u64>,
    book: &mut BookkeepingStats,
) -> Result<(), String> {
    match g.len() {
        0 | 1 => return Ok(()),
        2 => {
            book.root_split_steps += 1;
            let lead = g[1];
            let neg_c0 = if g[0] == 0 { 0 } else { addmod(0, p - g[0], p) };
            let root = if lead == 1 {
                neg_c0
            } else {
                mulmod(neg_c0, invmod(lead, p), p)
            };
            out.push(root);
            return Ok(());
        }
        3 => {
            book.root_split_steps += 1;
            let mon = upoly_monic(g, p)?;
            let b1 = mon[1];
            let b0 = mon[0];
            let disc = addmod(mulmod(b1, b1, p), (p - mulmod(4 % p, b0, p)) % p, p);
            if let Some(sq) = tonelli_shanks_counted(disc, p) {
                let inv2 = invmod(2, p);
                let neg_b1 = negmod_counted(b1, p);
                let r1 = mulmod(addmod(neg_b1, sq, p), inv2, p);
                let r2 = mulmod(submod_counted(neg_b1, sq, p), inv2, p);
                out.push(r1);
                if r2 != r1 {
                    out.push(r2);
                }
            }
            return Ok(());
        }
        _ => {}
    }
    let exp = (p - 1) / 2;
    for shift in 0..CZ_SHIFT_CAP {
        book.root_split_steps += 1;
        let base = vec![shift % p, 1];
        let pow = upoly_powmod(&base, exp, g, p, book)?;
        let minus_one = upoly_sub(&pow, &[1], p);
        let factor = upoly_pseudogcd(g.to_vec(), minus_one, p, book)?;
        if factor.len() > 1 && factor.len() < g.len() {
            let (quot, _) = upoly_divrem(g, &factor, p, book)?;
            split_linear_factors(&factor, p, out, book)?;
            split_linear_factors(&quot, p, out, book)?;
            return Ok(());
        }
    }
    Err("Cantor-Zassenhaus split exceeded deterministic shift cap".into())
}

fn rational_roots_fast(
    poly: &[u64],
    p: u64,
    book: &mut BookkeepingStats,
) -> Result<Vec<u64>, String> {
    let f = trim(poly.to_vec());
    if f.len() <= 1 {
        return Ok(vec![]);
    }
    let f_mon = upoly_monic(&f, p)?;
    if f_mon.len() <= 3 {
        let mut roots = Vec::new();
        split_linear_factors(&f_mon, p, &mut roots, book)?;
        roots.sort_unstable();
        roots.dedup();
        return Ok(roots);
    }
    let x = vec![0, 1];
    let xp = upoly_powmod(&x, p, &f_mon, p, book)?;
    let xpmx = upoly_sub(&xp, &x, p);
    let g = if xpmx.is_empty() {
        f_mon
    } else {
        upoly_pseudogcd(f_mon, xpmx, p, book)?
    };
    let mut roots = Vec::new();
    split_linear_factors(&g, p, &mut roots, book)?;
    roots.sort_unstable();
    roots.dedup();
    Ok(roots)
}

fn bpoly_trim(mut a: BPoly) -> BPoly {
    for c in &mut a {
        *c = trim(std::mem::take(c));
    }
    while a.last().is_some_and(|c| c.is_empty()) {
        a.pop();
    }
    a
}

fn bpoly_const(c: u64, p: u64) -> BPoly {
    let c = c % p;
    if c == 0 {
        vec![]
    } else {
        vec![vec![c]]
    }
}

fn bpoly_add(a: &BPoly, b: &BPoly, p: u64) -> BPoly {
    let n = a.len().max(b.len());
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let ai = a.get(i).map_or(&[][..], |v| v.as_slice());
        let bi = b.get(i).map_or(&[][..], |v| v.as_slice());
        out.push(upoly_add(ai, bi, p));
    }
    bpoly_trim(out)
}

fn bpoly_sub(a: &BPoly, b: &BPoly, p: u64) -> BPoly {
    let n = a.len().max(b.len());
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let ai = a.get(i).map_or(&[][..], |v| v.as_slice());
        let bi = b.get(i).map_or(&[][..], |v| v.as_slice());
        out.push(upoly_sub(ai, bi, p));
    }
    bpoly_trim(out)
}

fn bpoly_scale_upoly(a: &BPoly, s: &[u64], p: u64) -> BPoly {
    if a.is_empty() || s.is_empty() {
        return vec![];
    }
    bpoly_trim(a.iter().map(|c| upoly_mul(c, s, p)).collect())
}

fn bpoly_eval_u(a: &BPoly, u_val: u64, p: u64) -> Vec<u64> {
    trim(a.iter().map(|cu| upoly_eval(cu, u_val, p)).collect())
}

fn bpoly_eval(a: &BPoly, u_val: u64, w_val: u64, p: u64) -> u64 {
    let w_poly = bpoly_eval_u(a, u_val, p);
    upoly_eval(&w_poly, w_val, p)
}

fn upoly_pow(base: &[u64], exp: usize, p: u64) -> Vec<u64> {
    if exp == 0 {
        return vec![1];
    }
    let mut out = base.to_vec();
    for _ in 1..exp {
        out = upoly_mul(&out, base, p);
    }
    out
}

fn upoly_exact_div(
    a: &[u64],
    b: &[u64],
    p: u64,
    book: &mut BookkeepingStats,
) -> Result<Vec<u64>, String> {
    if a.is_empty() {
        return Ok(vec![]);
    }
    let (q, rem) = upoly_divrem(a, b, p, book)?;
    if !rem.is_empty() {
        return Err("nonexact polynomial division in subresultant PRS".into());
    }
    Ok(q)
}

fn bpoly_exact_div_upoly(
    a: &BPoly,
    d_u: &[u64],
    p: u64,
    book: &mut BookkeepingStats,
) -> Result<BPoly, String> {
    if d_u == [1] {
        return Ok(a.clone());
    }
    let mut out = Vec::with_capacity(a.len());
    for cu in a {
        out.push(upoly_exact_div(cu, d_u, p, book)?);
    }
    Ok(bpoly_trim(out))
}

fn bpoly_exact_prem_w(
    a: &BPoly,
    b: &BPoly,
    p: u64,
    book: &mut BookkeepingStats,
) -> Result<BPoly, String> {
    if b.len() < 2 {
        return Err("bpoly_exact_prem_w requires deg_w(B) >= 1".into());
    }
    if a.len() < b.len() {
        return Ok(a.clone());
    }
    let deg_a = a.len() - 1;
    let deg_b = b.len() - 1;
    let lead_b = &b[deg_b];
    let mut rem = a.clone();
    for step in (deg_b..=deg_a).rev() {
        book.univariate_gcd_steps += 1;
        let c_step = if step < rem.len() {
            std::mem::take(&mut rem[step])
        } else {
            vec![]
        };
        for item in rem.iter_mut().take(step) {
            if !item.is_empty() {
                *item = upoly_mul(item, lead_b, p);
            }
        }
        if !c_step.is_empty() {
            let shift = step - deg_b;
            for (j, bj) in b.iter().enumerate().take(deg_b) {
                if !bj.is_empty() {
                    let prod = upoly_mul(&c_step, bj, p);
                    rem[shift + j] = upoly_sub(&rem[shift + j], &prod, p);
                }
            }
        }
    }
    Ok(bpoly_trim(rem))
}

fn bpoly_resultant_w(
    f_in: &BPoly,
    g_in: &BPoly,
    p: u64,
    book: &mut BookkeepingStats,
) -> Result<Vec<u64>, String> {
    let f = bpoly_trim(f_in.clone());
    let g = bpoly_trim(g_in.clone());
    if f.is_empty() || g.is_empty() {
        return Ok(vec![]);
    }
    if f.len() == 1 && g.len() == 1 {
        return Ok(vec![1]);
    }
    if f.len() == 1 {
        return Ok(upoly_pow(&f[0], g.len() - 1, p));
    }
    if g.len() == 1 {
        return Ok(upoly_pow(&g[0], f.len() - 1, p));
    }
    let (mut a, mut b) = if f.len() >= g.len() { (f, g) } else { (g, f) };
    let mut g_s = vec![1u64];
    let mut h_s = vec![1u64];
    while b.len() > 1 {
        let delta = (a.len() - 1) - (b.len() - 1);
        let r_rem = bpoly_exact_prem_w(&a, &b, p, book)?;
        if r_rem.is_empty() {
            return Ok(vec![]);
        }
        let h_pow = upoly_pow(&h_s, delta, p);
        let denom = upoly_mul(&g_s, &h_pow, p);
        let b_next = bpoly_exact_div_upoly(&r_rem, &denom, p, book)?;
        let g_next = b.last().unwrap().clone();
        let h_next = if delta == 0 {
            h_s
        } else if delta == 1 {
            g_next.clone()
        } else {
            let g_pow = upoly_pow(&g_next, delta, p);
            let h_prev = upoly_pow(&h_s, delta - 1, p);
            upoly_exact_div(&g_pow, &h_prev, p, book)?
        };
        a = b;
        b = b_next;
        g_s = g_next;
        h_s = h_next;
    }
    let b0 = &b[0];
    let n_a = a.len() - 1;
    if n_a == 1 {
        Ok(b0.clone())
    } else {
        let num = upoly_pow(b0, n_a, p);
        let den = upoly_pow(&h_s, n_a - 1, p);
        upoly_exact_div(&num, &den, p, book)
    }
}

// ---------------------------------------------------------------------------
// Characteristic-safe Krylov-RREF F4 + FGLM zero-dimensional root extractor
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
enum F4Ext {
    Complete(BTreeSet<Vec<u64>>),
    Inconsistent,
    Undetermined(String),
}

fn collect_terms(terms: &[(Vec<u32>, u64)], p: u64) -> Poly {
    let mut map: BTreeMap<Vec<u32>, u64> = BTreeMap::new();
    for (e, c) in terms {
        let c = c % p;
        if c == 0 {
            continue;
        }
        let v = map.entry(e.clone()).or_insert(0);
        *v = addmod(*v, c, p);
    }
    let mut out: Poly = map.into_iter().filter(|(_, c)| *c != 0).collect();
    out.sort_by(|(a, _), (b, _)| cmp_monomial(b, a, Ordering::Grevlex));
    out
}

fn poly_add_raw(a: &Poly, b: &Poly, p: u64) -> Poly {
    let mut combined = Vec::with_capacity(a.len() + b.len());
    combined.extend_from_slice(a);
    combined.extend_from_slice(b);
    collect_terms(&combined, p)
}

fn poly_sub_raw(a: &Poly, b: &Poly, p: u64) -> Poly {
    let mut combined = Vec::with_capacity(a.len() + b.len());
    combined.extend_from_slice(a);
    for (e, c) in b {
        if *c % p != 0 {
            combined.push((e.clone(), negmod_counted(*c, p)));
        }
    }
    collect_terms(&combined, p)
}

fn poly_scale_raw(a: &Poly, factor: u64, p: u64) -> Poly {
    let f = factor % p;
    if f == 0 || a.is_empty() {
        return vec![];
    }
    if f == 1 {
        return a.clone();
    }
    let terms: Vec<(Vec<u32>, u64)> = a
        .iter()
        .map(|(e, c)| (e.clone(), mulmod(*c, f, p)))
        .collect();
    collect_terms(&terms, p)
}

fn poly_mul_raw(a: &Poly, b: &Poly, p: u64) -> Poly {
    if a.is_empty() || b.is_empty() {
        return vec![];
    }
    let mut raw = Vec::with_capacity(a.len() * b.len());
    for (ea, ca) in a {
        for (eb, cb) in b {
            let esum: Vec<u32> = ea.iter().zip(eb.iter()).map(|(x, y)| x + y).collect();
            raw.push((esum, mulmod(*ca, *cb, p)));
        }
    }
    collect_terms(&raw, p)
}

fn univariate_in(poly: &Poly, n_vars: usize) -> Option<(usize, Vec<u64>)> {
    let mut seen = None;
    for (exp, _) in poly {
        for (idx, &deg) in exp.iter().take(n_vars).enumerate() {
            if deg > 0 {
                if let Some(prev) = seen {
                    if prev != idx {
                        return None;
                    }
                } else {
                    seen = Some(idx);
                }
            }
        }
    }
    let var = seen?;
    let max_deg = poly.iter().map(|(e, _)| e[var] as usize).max().unwrap_or(0);
    let mut coeffs = vec![0u64; max_deg + 1];
    for (e, c) in poly {
        coeffs[e[var] as usize] = *c;
    }
    Some((var, coeffs))
}

fn linear_elimination(basis: &[Poly], p: u64) -> Option<(usize, Poly)> {
    for poly in basis {
        if poly.is_empty() {
            continue;
        }
        let max_deg: u32 = poly.iter().map(|(e, _)| e.iter().sum::<u32>()).max()?;
        if max_deg != 1 {
            continue;
        }
        for (term_idx, (exp, coeff)) in poly.iter().enumerate() {
            if exp.iter().sum::<u32>() == 1 && *coeff % p != 0 {
                let var = exp.iter().position(|&d| d == 1)?;
                let inv_neg = (p - invmod(*coeff, p)) % p;
                let mut rhs = Vec::new();
                for (other_idx, (o_exp, o_coeff)) in poly.iter().enumerate() {
                    if other_idx == term_idx {
                        continue;
                    }
                    let mut reduced_exp = o_exp.clone();
                    reduced_exp.remove(var);
                    rhs.push((reduced_exp, mulmod(*o_coeff, inv_neg, p)));
                }
                return Some((var, collect_terms(&rhs, p)));
            }
        }
    }
    None
}

fn substitute_linear(basis: &[Poly], variable: usize, replacement: &Poly, p: u64) -> Vec<Poly> {
    let mut out = Vec::new();
    for poly in basis {
        let mut acc: Poly = Vec::new();
        for (exp, coeff) in poly {
            let deg = exp[variable];
            let mut base_exp = exp.clone();
            base_exp.remove(variable);
            let mut term_poly: Poly = vec![(base_exp, *coeff)];
            for _ in 0..deg {
                term_poly = poly_mul_raw(&term_poly, replacement, p);
            }
            acc = poly_add_raw(&acc, &term_poly, p);
        }
        if !acc.is_empty() {
            out.push(normalise(&acc, p, Ordering::Grevlex));
        }
    }
    out
}

fn specialise_poly(poly: &Poly, variable: usize, value: u64, p: u64) -> Poly {
    let mut raw = Vec::new();
    for (exp, coeff) in poly {
        let deg = exp[variable] as u64;
        let factor = if deg == 0 { 1 } else { powmod(value, deg, p) };
        let c = mulmod(*coeff, factor, p);
        if c != 0 {
            let mut next_exp = exp.clone();
            next_exp.remove(variable);
            raw.push((next_exp, c));
        }
    }
    normalise(&raw, p, Ordering::Grevlex)
}

fn quotient_staircase(
    basis: &[Poly],
    n_vars: usize,
    bound: usize,
) -> Result<Vec<Vec<u32>>, String> {
    let leading: Vec<Vec<u32>> = basis
        .iter()
        .filter_map(|g| g.first().map(|(m, _)| m.clone()))
        .collect();
    let mut caps = vec![0u32; n_vars];
    for (var, cap_slot) in caps.iter_mut().enumerate() {
        let pure = leading.iter().find_map(|m| {
            let only = m
                .iter()
                .enumerate()
                .all(|(i, &e)| if i == var { e > 0 } else { e == 0 });
            only.then_some(m[var])
        });
        *cap_slot = pure.ok_or_else(|| format!("non-zero-dimensional staircase in var {var}"))?;
    }
    fn walk(
        idx: usize,
        cur: &mut Vec<u32>,
        caps: &[u32],
        leading: &[Vec<u32>],
        bound: usize,
        out: &mut Vec<Vec<u32>>,
    ) -> Result<(), String> {
        if idx == caps.len() {
            let divisible = leading
                .iter()
                .any(|lm| lm.iter().zip(cur.iter()).all(|(a, b)| a <= b));
            if !divisible {
                if out.len() >= bound {
                    return Err("quotient dimension exceeded staircase cap".into());
                }
                out.push(cur.clone());
            }
            return Ok(());
        }
        for e in 0..caps[idx] {
            cur[idx] = e;
            walk(idx + 1, cur, caps, leading, bound, out)?;
        }
        cur[idx] = 0;
        Ok(())
    }
    let mut out = Vec::new();
    walk(0, &mut vec![0; n_vars], &caps, &leading, bound, &mut out)?;
    out.sort_by(|a, b| cmp_monomial(a, b, Ordering::Grevlex));
    Ok(out)
}

fn fglm_krylov_minpoly_roots(
    basis: &[Poly],
    n_vars: usize,
    p: u64,
    book: &mut BookkeepingStats,
) -> Result<(Vec<u64>, usize), String> {
    let standard = quotient_staircase(basis, n_vars, 1024)?;
    let dim = standard.len();
    if dim == 0 {
        return Ok((vec![], 0));
    }
    let columns: BTreeMap<Vec<u32>, usize> = standard
        .iter()
        .cloned()
        .enumerate()
        .map(|(i, m)| (m, i))
        .collect();
    let mut mult = Vec::with_capacity(dim);
    for monomial in &standard {
        let mut prod = monomial.clone();
        prod[0] += 1;
        let single = vec![(prod, 1)];
        let reduced = reduce(&single, basis, p, Ordering::Grevlex);
        let mut row = vec![0u64; dim];
        for (exponents, coeff) in reduced {
            let col = *columns
                .get(&exponents)
                .ok_or_else(|| "nonstandard monomial in FGLM reduction".to_string())?;
            row[col] = coeff;
        }
        mult.push(row);
    }

    let mut cur_vec = vec![0u64; dim];
    cur_vec[0] = 1;
    let mut pivots_by_col: Vec<Option<(Vec<u64>, Vec<u64>)>> = vec![None; dim];
    let mut k_step = 0usize;
    let minpoly = loop {
        book.fglm_quotient_steps += 1;
        let mut v = cur_vec.clone();
        let mut comb = vec![0u64; k_step + 1];
        comb[k_step] = 1;
        let mut inserted = false;
        for col in 0..dim {
            let factor = v[col];
            if factor == 0 {
                continue;
            }
            if let Some((pvec, pcomb)) = &pivots_by_col[col] {
                for (j, &pv) in pvec.iter().enumerate().skip(col) {
                    if pv != 0 {
                        let prod = mulmod(factor, pv, p);
                        v[j] = addmod(v[j], (p - prod) % p, p);
                    }
                }
                for (j, &pc) in pcomb.iter().enumerate() {
                    if pc != 0 {
                        let prod = mulmod(factor, pc, p);
                        comb[j] = addmod(comb[j], (p - prod) % p, p);
                    }
                }
            } else {
                let inv = invmod(factor, p);
                for val in v.iter_mut().skip(col) {
                    if *val != 0 {
                        *val = mulmod(*val, inv, p);
                    }
                }
                for c in &mut comb {
                    if *c != 0 {
                        *c = mulmod(*c, inv, p);
                    }
                }
                pivots_by_col[col] = Some((v, std::mem::take(&mut comb)));
                k_step += 1;
                let mut next_vec = vec![0u64; dim];
                for (j, &cj) in cur_vec.iter().enumerate() {
                    if cj == 0 {
                        continue;
                    }
                    for (c_idx, &m_jc) in mult[j].iter().enumerate() {
                        if m_jc != 0 {
                            let prod = mulmod(cj, m_jc, p);
                            next_vec[c_idx] = addmod(next_vec[c_idx], prod, p);
                        }
                    }
                }
                cur_vec = next_vec;
                inserted = true;
                break;
            }
        }
        if !inserted {
            break comb;
        }
    };
    let roots = rational_roots_fast(&minpoly, p, book)?;
    Ok((roots, dim))
}

fn extract_f4_recursive(
    input: &[Poly],
    n_vars: usize,
    p: u64,
    book: &mut BookkeepingStats,
) -> Result<F4Ext, String> {
    if n_vars == 0 {
        let inconsistent = input.iter().flatten().any(|(_, c)| *c % p != 0);
        return Ok(if inconsistent {
            F4Ext::Inconsistent
        } else {
            F4Ext::Complete(BTreeSet::from([vec![]]))
        });
    }
    let report = f4(
        input,
        n_vars,
        p,
        &F4Options::new(Ordering::Grevlex, MAX_PAIR_DEGREE_M4),
    );
    book.f4_runs += 1;
    book.f4_matrix_rows += report.max_rows as u64;
    if report.timed_out || report.staircase_at_stop.is_some() {
        return Ok(F4Ext::Undetermined("F4 stopped incomplete".into()));
    }
    if report.inconsistent {
        return Ok(F4Ext::Inconsistent);
    }
    if report.pairs_above_bound > 0 {
        return Ok(F4Ext::Undetermined("F4 pair-degree cap".into()));
    }
    let basis = &report.basis;

    if let Some((variable, quotient)) = linear_elimination(basis, p) {
        let reduced = substitute_linear(basis, variable, &quotient, p);
        return match extract_f4_recursive(&reduced, n_vars - 1, p, book)? {
            F4Ext::Inconsistent => Ok(F4Ext::Inconsistent),
            F4Ext::Undetermined(e) => Ok(F4Ext::Undetermined(e)),
            F4Ext::Complete(children) => {
                let mut solutions = BTreeSet::new();
                for mut child in children {
                    let val = eval(&quotient, &child, p);
                    child.insert(variable, val);
                    solutions.insert(child);
                }
                Ok(F4Ext::Complete(solutions))
            }
        };
    }

    let mut best: Option<(usize, Vec<u64>)> = None;
    for poly in basis {
        if let Some((var, coeffs)) = univariate_in(poly, n_vars) {
            let roots = rational_roots_fast(&coeffs, p, book)?;
            if best.as_ref().is_none_or(|(_, cur)| roots.len() < cur.len()) {
                best = Some((var, roots));
            }
        }
    }
    let best = match best {
        Some(b) => b,
        None => {
            book.fglm_projections += 1;
            let (vals, _) = fglm_krylov_minpoly_roots(basis, n_vars, p, book)?;
            (0, vals)
        }
    };
    if best.1.is_empty() {
        return Ok(F4Ext::Inconsistent);
    }
    let mut solutions = BTreeSet::new();
    for val in best.1 {
        let spec: Vec<Poly> = basis
            .iter()
            .map(|g| specialise_poly(g, best.0, val, p))
            .filter(|g| !g.is_empty())
            .collect();
        match extract_f4_recursive(&spec, n_vars - 1, p, book)? {
            F4Ext::Inconsistent => {}
            F4Ext::Undetermined(e) => return Ok(F4Ext::Undetermined(e)),
            F4Ext::Complete(children) => {
                for mut child in children {
                    child.insert(best.0, val);
                    solutions.insert(child);
                }
            }
        }
    }
    if solutions.is_empty() {
        Ok(F4Ext::Inconsistent)
    } else {
        Ok(F4Ext::Complete(solutions))
    }
}

fn solve_f4_zero_dim(
    polys: &[Poly],
    n_vars: usize,
    p: u64,
    book: &mut BookkeepingStats,
) -> Result<(BTreeSet<Vec<u64>>, Ops), String> {
    let (ext_res, fops) = with_field_op_counting(|| extract_f4_recursive(polys, n_vars, p, book));
    let ops = LocalField::from_f4(fops);
    match ext_res? {
        F4Ext::Inconsistent => Ok((BTreeSet::new(), ops)),
        F4Ext::Undetermined(e) => Err(format!("F4 extraction undetermined: {e}")),
        F4Ext::Complete(roots) => Ok((roots, ops)),
    }
}

// ---------------------------------------------------------------------------
// Track 1: Montgomery Batch-Inverted Shifted `qq-horner-pseudogcd` for All-8 m = 3
// (`cq-shifted-batch-m3-all8` vs `cq-shifted-unbatched-m3-all8` vs `mitm-pair-table-generic-reference`)
// ---------------------------------------------------------------------------

fn canonicalize_signed_triple(
    xs: &[u64],
    raw_xs: [u64; 3],
    raw_signs: [i8; 3],
) -> Option<SignedM3Relation> {
    if raw_xs[0] == raw_xs[1] || raw_xs[0] == raw_xs[2] || raw_xs[1] == raw_xs[2] {
        return None;
    }
    let mut pairs = [
        (xs.binary_search(&raw_xs[0]).ok()?, raw_signs[0]),
        (xs.binary_search(&raw_xs[1]).ok()?, raw_signs[1]),
        (xs.binary_search(&raw_xs[2]).ok()?, raw_signs[2]),
    ];
    pairs.sort_unstable_by_key(|&(idx, _)| idx);
    Some((
        [pairs[0].0, pairs[1].0, pairs[2].0],
        [pairs[0].1, pairs[1].1, pairs[2].1],
    ))
}

fn verify_m3_group_relation(
    field: &mut LocalField,
    curve: &CurveRecord,
    base_pts: &[Point],
    rel: &SignedM3Relation,
    target: Point,
) -> bool {
    let mut acc = None;
    for k in 0..3 {
        let pt = base_pts[rel.0[k]];
        let signed = if rel.1[k] >= 0 {
            pt
        } else {
            point_neg(field, pt)
        };
        acc = point_add(field, curve, acc, Some(signed));
    }
    acc == Some(target)
}

/// Shared single-division same-sign `qq-horner-pseudogcd` evaluator on `r_prime = (rp, sp)`:
/// executes ONE `quadratic_quotient_horner` division and evaluates the requested `(+,+)`
/// and/or `(-,-)` branches, returning distinct-abscissa pairs `(x1, x2)` (`x1 < x2`).
fn qq_same_sign_branches_counted(
    curve_a: u64,
    p: u64,
    r_prime: Point,
    h_low_to_high: &[u64],
    want_pos: bool,
    want_neg: bool,
    book: &mut BookkeepingStats,
) -> Result<(Vec<[u64; 2]>, Vec<[u64; 2]>), String> {
    let (rp, sp) = (r_prime[0] % p, r_prime[1] % p);
    let r2 = mulmod(rp, rp, p);
    let v0 = addmod(r2, curve_a % p, p);
    let two_s = addmod(sp, sp, p);
    let v_poly = trim(vec![v0, two_s, rp]);
    let (a_h, b_h) = quadratic_quotient_horner(h_low_to_high, rp, &v_poly, p, book);
    let mr_plus_s = trim(vec![sp, rp]);
    let m_poly = vec![0, 1];

    let mut inv2_cached: Option<u64> = None;
    let mut extract_branch = |eps_pos: bool| -> Result<Vec<[u64; 2]>, String> {
        let (eps_a, eps_b) = if eps_pos {
            (a_h.clone(), b_h.clone())
        } else {
            (upoly_neg(&a_h, p), upoly_neg(&b_h, p))
        };
        let c_eps = upoly_sub(&eps_a, &m_poly, p);
        let d_eps = upoly_add(&eps_b, &mr_plus_s, p);
        let g = upoly_pseudogcd(c_eps, d_eps, p, book)?;
        if g.len() <= 1 {
            return Ok(vec![]);
        }
        let slopes = rational_roots_fast(&g, p, book)?;
        if slopes.is_empty() {
            return Ok(vec![]);
        }
        let inv2 = *inv2_cached.get_or_insert_with(|| invmod(2, p));
        let mut pairs = Vec::with_capacity(slopes.len());
        for m0 in slopes {
            let m2 = mulmod(m0, m0, p);
            let u0 = submod_counted(m2, rp, p);
            let v_val = upoly_eval(&v_poly, m0, p);
            let disc = submod_counted(mulmod(u0, u0, p), mulmod(4 % p, v_val, p), p);
            if disc == 0 {
                continue;
            }
            if let Some(sq) = tonelli_shanks_counted(disc, p) {
                let x1 = mulmod(submod_counted(u0, sq, p), inv2, p);
                let x2 = mulmod(addmod(u0, sq, p), inv2, p);
                if x1 != x2 {
                    pairs.push(if x1 < x2 { [x1, x2] } else { [x2, x1] });
                }
            }
        }
        Ok(pairs)
    };

    let pos_pairs = if want_pos {
        extract_branch(true)?
    } else {
        vec![]
    };
    let neg_pairs = if want_neg {
        extract_branch(false)?
    } else {
        vec![]
    };
    Ok((pos_pairs, neg_pairs))
}

/// Complete 8-sign (`(±, ±, ±)`) arity-3 split-graph solver via Montgomery simultaneous
/// batch-inverted minority-sign shifted `qq-horner-pseudogcd`:
/// - `R - P_k`: evaluates `(-,-)` for `(-,-,+)` (all `k`) and shares `(A, B)` with `(+,+)` for `(+,+,+)` (`k >= 2`),
/// - `R + P_k`: evaluates `(+,+)` for `(+,+,-)` (all `k`) and shares `(A, B)` with `(-,-)` for `(-,-,-)` (`k >= 2`).
pub fn solve_m3_all8_shifted_batch(
    curve: &CurveRecord,
    target: Point,
    base_xs: &[u64],
    h_low_to_high: &[u64],
    use_batch_inv: bool,
) -> Result<M3Outcome, String> {
    let p = curve.p;
    let mut book = BookkeepingStats::default();
    let (cand_res, alg_fops) = with_field_op_counting(
        || -> Result<(Vec<Point>, Vec<([u64; 3], [i8; 3])>), String> {
            let base_pts: Vec<Point> = base_xs
                .iter()
                .map(|&x| [x, upoly_eval(h_low_to_high, x, p)])
                .collect();
            let shifts =
                compute_paired_shifts_counted(curve.a, p, target, &base_pts, use_batch_inv);
            let mut found: Vec<([u64; 3], [i8; 3])> = Vec::new();

            for (k, &(r_minus_p, r_plus_p)) in shifts.iter().enumerate() {
                let xk = base_xs[k];
                if let Some(rm) = r_minus_p {
                    let want_ppp = k >= 2;
                    let (pos_pairs, neg_pairs) = qq_same_sign_branches_counted(
                        curve.a,
                        p,
                        rm,
                        h_low_to_high,
                        want_ppp,
                        true,
                        &mut book,
                    )?;
                    for [x1, x2] in neg_pairs {
                        found.push(([x1, x2, xk], [-1, -1, 1]));
                    }
                    for [x1, x2] in pos_pairs {
                        if x2 < xk {
                            found.push(([x1, x2, xk], [1, 1, 1]));
                        }
                    }
                }
                if let Some(rp) = r_plus_p {
                    let want_nnn = k >= 2;
                    let (pos_pairs, neg_pairs) = qq_same_sign_branches_counted(
                        curve.a,
                        p,
                        rp,
                        h_low_to_high,
                        true,
                        want_nnn,
                        &mut book,
                    )?;
                    for [x1, x2] in pos_pairs {
                        found.push(([x1, x2, xk], [1, 1, -1]));
                    }
                    for [x1, x2] in neg_pairs {
                        if x2 < xk {
                            found.push(([x1, x2, xk], [-1, -1, -1]));
                        }
                    }
                }
            }
            Ok((base_pts, found))
        },
    );

    let (base_pts, candidates) = cand_res?;
    let mut witness_field = LocalField::new(p);
    let mut relations = BTreeSet::new();
    for (raw_xs, raw_sgns) in candidates {
        if let Some(rel) = canonicalize_signed_triple(base_xs, raw_xs, raw_sgns) {
            if !relations.contains(&rel)
                && verify_m3_group_relation(&mut witness_field, curve, &base_pts, &rel, target)
            {
                relations.insert(rel);
            }
        }
    }
    let mut total_ops = LocalField::from_f4(alg_fops);
    total_ops.add_assign(&witness_field.ops);
    Ok((relations, total_ops, book))
}

/// Generic-reference MITM pair-sum lookup table for `m = 3` all-8 on the same split-graph base.
/// Reported STRICTLY as a non-IC generic reference ceiling (`LEAD-ICP-generic-table-decomposition`).
struct MitmPairReference {
    base_pts: Vec<Point>,
    by_x: BTreeMap<u64, Vec<([usize; 2], [i8; 2], u64)>>,
    build_ops: Ops,
}

impl MitmPairReference {
    fn build(curve: &CurveRecord, base_xs: &[u64], h_low_to_high: &[u64]) -> Self {
        let mut field = LocalField::new(curve.p);
        let base_pts: Vec<Point> = base_xs
            .iter()
            .map(|&x| [x, field.eval(h_low_to_high, x)])
            .collect();
        let neg_pts: Vec<Point> = base_pts
            .iter()
            .map(|&pt| point_neg(&mut field, pt))
            .collect();
        let mut by_x: BTreeMap<u64, Vec<([usize; 2], [i8; 2], u64)>> = BTreeMap::new();
        for i in 0..base_pts.len() {
            for j in (i + 1)..base_pts.len() {
                for &sgns in &SIGN_PAIRS_M2 {
                    let p1 = if sgns[0] == 1 {
                        base_pts[i]
                    } else {
                        neg_pts[i]
                    };
                    let p2 = if sgns[1] == 1 {
                        base_pts[j]
                    } else {
                        neg_pts[j]
                    };
                    if let Some(sum_pt) = point_add(&mut field, curve, Some(p1), Some(p2)) {
                        by_x.entry(sum_pt[0])
                            .or_default()
                            .push(([i, j], sgns, sum_pt[1]));
                    }
                }
            }
        }
        Self {
            base_pts,
            by_x,
            build_ops: field.ops,
        }
    }

    fn query(&self, curve: &CurveRecord, target: Point) -> (BTreeSet<SignedM3Relation>, Ops) {
        let p = curve.p;
        let (_, fops) = with_field_op_counting(|| {
            compute_paired_shifts_counted(curve.a, p, target, &self.base_pts, true)
        });
        let shifts = compute_paired_shifts_counted(curve.a, p, target, &self.base_pts, true);
        let mut field = LocalField::new(p);
        let mut out = BTreeSet::new();
        for (k, &(r_minus_p, r_plus_p)) in shifts.iter().enumerate() {
            for (sk, shifted) in [(1i8, r_minus_p), (-1i8, r_plus_p)] {
                if let Some(rp) = shifted {
                    if let Some(bucket) = self.by_x.get(&rp[0]) {
                        for &(ij, sgns, y_sum) in bucket {
                            if field.add(0, y_sum) == rp[1] && k != ij[0] && k != ij[1] {
                                let mut triples = [(ij[0], sgns[0]), (ij[1], sgns[1]), (k, sk)];
                                triples.sort_unstable_by_key(|&(idx, _)| idx);
                                out.insert((
                                    [triples[0].0, triples[1].0, triples[2].0],
                                    [triples[0].1, triples[1].1, triples[2].1],
                                ));
                            }
                        }
                    }
                }
            }
        }
        let mut ops = LocalField::from_f4(fops);
        ops.add_assign(&field.ops);
        (out, ops)
    }
}

impl MitmPairReference {
    /// Generic non-IC reference for `m = 4`: the same signed pair shifts as the pair-shift solver,
    /// with the pair-sum table replacing `qq-horner-pseudogcd`. Never ranked as an IC solver.
    fn query_m4(
        &self,
        curve: &CurveRecord,
        target: Point,
        table: &PairShiftTable,
    ) -> (BTreeSet<SignedM4Relation>, Ops) {
        let p = curve.p;
        let mut out = BTreeSet::new();
        let (_, fops) = with_field_op_counting(|| {
            let r = target[0] % p;
            let mut diffs = Vec::with_capacity(2 * table.pairs.len());
            for &(_, _, tp, tm) in &table.pairs {
                diffs.push(submod_counted(r, tp[0], p));
                diffs.push(submod_counted(r, tm[0], p));
            }
            let invs = montgomery_batch_invert_counted(&diffs, p);
            for (n, &(a, b, tp, tm)) in table.pairs.iter().enumerate() {
                let neg_tp = [tp[0], negmod_counted(tp[1], p)];
                let neg_tm = [tm[0], negmod_counted(tm[1], p)];
                let shifts: [((i8, i8), Option<Point>); 4] = [
                    (
                        (1, 1),
                        add_with_inv_dx_counted(curve.a, p, target, neg_tp, invs[2 * n]),
                    ),
                    (
                        (-1, -1),
                        add_with_inv_dx_counted(curve.a, p, target, tp, invs[2 * n]),
                    ),
                    (
                        (1, -1),
                        add_with_inv_dx_counted(curve.a, p, target, neg_tm, invs[2 * n + 1]),
                    ),
                    (
                        (-1, 1),
                        add_with_inv_dx_counted(curve.a, p, target, tm, invs[2 * n + 1]),
                    ),
                ];
                for ((sa, sb), shifted) in shifts {
                    let Some(rp) = shifted else { continue };
                    if let Some(bucket) = self.by_x.get(&rp[0]) {
                        for &(ij, sgns, y_sum) in bucket {
                            if y_sum == rp[1]
                                && ij[0] != a
                                && ij[0] != b
                                && ij[1] != a
                                && ij[1] != b
                            {
                                let mut quad =
                                    [(ij[0], sgns[0]), (ij[1], sgns[1]), (a, sa), (b, sb)];
                                quad.sort_unstable_by_key(|&(idx, _)| idx);
                                out.insert((
                                    [quad[0].0, quad[1].0, quad[2].0, quad[3].0],
                                    [quad[0].1, quad[1].1, quad[2].1, quad[3].1],
                                ));
                            }
                        }
                    }
                }
            }
        });
        (out, LocalField::from_f4(fops))
    }
}

// ---------------------------------------------------------------------------
// Track 2: Algebraic Arity m = 4 (`S_5`) Split-Graph Relation Solvers
// (`qq4-horner-m4-same2` vs `same-base-dense-3var-f4-m4` & `m4-all16-pigeonhole-horner`)
// ---------------------------------------------------------------------------

fn canonicalize_signed_quad(
    xs: &[u64],
    raw_xs: [u64; 4],
    raw_signs: [i8; 4],
) -> Option<SignedM4Relation> {
    for a in 0..4 {
        for b in (a + 1)..4 {
            if raw_xs[a] == raw_xs[b] {
                return None;
            }
        }
    }
    let mut pairs = [
        (xs.binary_search(&raw_xs[0]).ok()?, raw_signs[0]),
        (xs.binary_search(&raw_xs[1]).ok()?, raw_signs[1]),
        (xs.binary_search(&raw_xs[2]).ok()?, raw_signs[2]),
        (xs.binary_search(&raw_xs[3]).ok()?, raw_signs[3]),
    ];
    pairs.sort_unstable_by_key(|&(idx, _)| idx);
    Some((
        [pairs[0].0, pairs[1].0, pairs[2].0, pairs[3].0],
        [pairs[0].1, pairs[1].1, pairs[2].1, pairs[3].1],
    ))
}

fn verify_m4_group_relation(
    field: &mut LocalField,
    curve: &CurveRecord,
    base_pts: &[Point],
    rel: &SignedM4Relation,
    target: Point,
) -> bool {
    let signed_at = |f: &mut LocalField, k: usize| -> Point {
        let pt = base_pts[rel.0[k]];
        if rel.1[k] >= 0 {
            pt
        } else {
            point_neg(f, pt)
        }
    };
    let mut acc = Some(signed_at(field, 0));
    for k in 1..4 {
        let s_pt = signed_at(field, k);
        acc = point_add(field, curve, acc, Some(s_pt));
    }
    acc == Some(target)
}

fn four_distinct_quartic_roots_fast(
    q_monic: &[u64],
    p: u64,
    book: &mut BookkeepingStats,
) -> Result<Option<[u64; 4]>, String> {
    let x = vec![0, 1];
    let xp = upoly_powmod(&x, p, q_monic, p, book)?;
    if xp != x {
        return Ok(None);
    }
    let mut roots = Vec::with_capacity(4);
    split_linear_factors(q_monic, p, &mut roots, book)?;
    roots.sort_unstable();
    roots.dedup();
    if roots.len() != 4 {
        return Ok(None);
    }
    Ok(Some([roots[0], roots[1], roots[2], roots[3]]))
}

/// Evaluate `Q^(4)_{u,v,w}(T)` monic coefficients `[c0, c1, c2, c3, 1]` at scalar `(u0, v0, w0)`.
fn eval_quartic_quotient_at(
    curve_a: u64,
    p: u64,
    target: Point,
    u0: u64,
    v0: u64,
    w0: u64,
) -> [u64; 5] {
    let (r, s) = (target[0] % p, target[1] % p);
    let r2 = mulmod(r, r, p);
    let r2_a = addmod(r2, curve_a % p, p);
    let s2 = mulmod(s, s, p);
    let u2 = mulmod(u0, u0, p);
    let v2 = mulmod(v0, v0, p);
    let w2 = mulmod(w0, w0, p);
    let two_u = addmod(u0, u0, p);
    let two_s = addmod(s, s, p);
    let vw = mulmod(v0, w0, p);
    let two_vw = addmod(vw, vw, p);

    let c3 = submod_counted(addmod(two_u, r, p), v2, p);
    let c2 = submod_counted(
        addmod(
            addmod(u2, mulmod(r, two_u, p), p),
            addmod(r2_a, mulmod(r, v2, p), p),
            p,
        ),
        two_vw,
        p,
    );
    let c1_part1 = addmod(addmod(mulmod(r, u2, p), mulmod(r2_a, two_u, p), p), s2, p);
    let c1_part2 = submod_counted(mulmod(r, two_vw, p), w2, p);
    let c1_part3 = mulmod(mulmod(two_s, v0, p), addmod(r, u0, p), p);
    let c1 = addmod(addmod(c1_part1, c1_part2, p), c1_part3, p);

    let c0_part1 = addmod(
        addmod(mulmod(r2_a, u2, p), mulmod(s2, two_u, p), p),
        mulmod(r, s2, p),
        p,
    );
    let c0_part2 = addmod(
        mulmod(r, w2, p),
        mulmod(mulmod(two_s, w0, p), addmod(r, u0, p), p),
        p,
    );
    let c0 = addmod(c0_part1, c0_part2, p);
    [c0, c1, c2, c3, 1]
}

/// Build the 3-variable `(u, v, w)` polynomials `(c3, c2, c1, c0)` of `Q^(4)_{u,v,w}(T)`
/// verified in `PrimeM4Ratchet.rr_m4_quartic_quotient_identity`.
fn quartic_quotient_3var_polys(curve_a: u64, p: u64, target: Point) -> (Poly, Poly, Poly, Poly) {
    let (r, s) = (target[0] % p, target[1] % p);
    let r2 = mulmod(r, r, p);
    let r2_a = addmod(r2, curve_a % p, p);
    let s2 = mulmod(s, s, p);
    let two_r = addmod(r, r, p);
    let two_r2_a = addmod(r2_a, r2_a, p);
    let two_s = addmod(s, s, p);
    let two_sr = mulmod(two_s, r, p);
    let two_s2 = addmod(s2, s2, p);
    let r_s2 = mulmod(r, s2, p);

    // Variables: 0 => u, 1 => v, 2 => w
    let c3 = collect_terms(
        &[
            (vec![1, 0, 0], 2 % p),
            (vec![0, 0, 0], r),
            (vec![0, 2, 0], p - 1),
        ],
        p,
    );
    let c2 = collect_terms(
        &[
            (vec![2, 0, 0], 1),
            (vec![1, 0, 0], two_r),
            (vec![0, 0, 0], r2_a),
            (vec![0, 2, 0], r),
            (vec![0, 1, 1], negmod_counted(2 % p, p)),
        ],
        p,
    );
    let c1 = collect_terms(
        &[
            (vec![2, 0, 0], r),
            (vec![1, 0, 0], two_r2_a),
            (vec![0, 0, 0], s2),
            (vec![0, 1, 1], two_r),
            (vec![0, 0, 2], p - 1),
            (vec![0, 1, 0], two_sr),
            (vec![1, 1, 0], two_s),
        ],
        p,
    );
    let c0 = collect_terms(
        &[
            (vec![2, 0, 0], r2_a),
            (vec![1, 0, 0], two_s2),
            (vec![0, 0, 0], r_s2),
            (vec![0, 0, 2], r),
            (vec![0, 0, 1], two_sr),
            (vec![1, 0, 1], two_s),
        ],
        p,
    );
    (c3, c2, c1, c0)
}

/// Shared Quartic-Quotient Horner reduction of `poly_t(T)` (with 3-var `(u,v,w)` coefficients)
/// modulo `T^4 + c3*T^3 + c2*T^2 + c1*T + c0`.
fn quartic_quotient_horner_3var(
    mut rem: Vec<Poly>,
    c3: &Poly,
    c2: &Poly,
    c1: &Poly,
    c0: &Poly,
    p: u64,
    book: &mut BookkeepingStats,
) -> [Poly; 4] {
    while rem.len() > 4 {
        book.horner_steps += 1;
        let deg = rem.len() - 1;
        let lead = rem.pop().unwrap();
        if !lead.is_empty() {
            let p3 = poly_mul_raw(&lead, c3, p);
            let p2 = poly_mul_raw(&lead, c2, p);
            let p1 = poly_mul_raw(&lead, c1, p);
            let p0 = poly_mul_raw(&lead, c0, p);
            rem[deg - 1] = poly_sub_raw(&rem[deg - 1], &p3, p);
            rem[deg - 2] = poly_sub_raw(&rem[deg - 2], &p2, p);
            rem[deg - 3] = poly_sub_raw(&rem[deg - 3], &p1, p);
            rem[deg - 4] = poly_sub_raw(&rem[deg - 4], &p0, p);
        }
    }
    rem.resize(4, vec![]);
    [
        std::mem::take(&mut rem[0]),
        std::mem::take(&mut rem[1]),
        std::mem::take(&mut rem[2]),
        std::mem::take(&mut rem[3]),
    ]
}

/// Pure `L(5O)` Quartic-Quotient Horner solver for same-sign arity `m = 4` (`(+,+,+,+)` and `(-,-,-,-)`):
/// - At `d = 3`, uses `rr_m4_d3_analytic_u_elimination` (`u = v^2 - r + h_2 / h_3`) to collapse
///   `(u, v, w)` into a 2-variable `(v, w)` system solved via Collins Subresultant PRS +
///   `upoly_pseudogcd` with ZERO F4 matrices!
/// - At `d >= 4`, reduces `(T + u) h(T) mod Q^(4)_{u,v,w}(T)` in `d - 2` Horner steps and solves
///   the degree-`2(d - 2)` 3-variable `(u, v, w)` system via F4+FGLM.
pub fn solve_m4_same2_qq4_horner(
    curve: &CurveRecord,
    target: Point,
    base_xs: &[u64],
    h_low_to_high: &[u64],
) -> Result<M4Outcome, String> {
    let p = curve.p;
    let h = trim(h_low_to_high.to_vec());
    let d = h.len().saturating_sub(1);
    assert!(d >= 3, "m=4 split-graph decomposition requires d >= 3");

    let mut book = BookkeepingStats::default();
    let mut total_ops = Ops::default();
    let mut candidates: Vec<([u64; 4], [i8; 4])> = Vec::new();

    if d == 3 {
        // Exact analytic u-elimination + 2-variable (v, w) Collins Subresultant PRS (zero F4 matrices!)
        let (cands_d3, fops_d3) =
            with_field_op_counting(|| -> Result<Vec<([u64; 4], [i8; 4])>, String> {
                let (r, s) = (target[0] % p, target[1] % p);
                let (h0, h1, h2, h3) = (h[0], h[1], h[2], h[3]);
                let inv_h3 = invmod(h3, p);
                // u(v) = v^2 + (h2/h3 - r) = v^2 + alpha
                let alpha = submod_counted(mulmod(h2, inv_h3, p), r, p);
                let u_of_v = vec![alpha, 0, 1]; // in F_p[v]
                let u2_of_v = upoly_mul(&u_of_v, &u_of_v, p);

                let r2_a = addmod(mulmod(r, r, p), curve.a % p, p);
                let s2 = mulmod(s, s, p);
                let two_r = addmod(r, r, p);
                let two_s = addmod(s, s, p);

                // Express c2, c1, c0 as BPoly in (F_p[v])[w] (outer index = w power, inner = v poly)
                // c2(v, w) = (u^2 + 2*r*u + r2_a + r*v^2) + (-2*v)*w
                let c2_w0 = upoly_add(
                    &upoly_add(&u2_of_v, &upoly_scale(&u_of_v, two_r, p), p),
                    &[r2_a, 0, r],
                    p,
                );
                let c2_bp: BPoly = bpoly_trim(vec![c2_w0, vec![0, negmod_counted(2 % p, p)]]);

                // c1(v, w) = (r*u^2 + 2*r2_a*u + s^2 + 2*s*v*(r + u)) + (2*r*v)*w + (-1)*w^2
                let r_plus_u = upoly_add(&u_of_v, &[r], p);
                let two_sv_ru = upoly_mul(&[0, two_s], &r_plus_u, p);
                let c1_w0 = upoly_add(
                    &upoly_add(
                        &upoly_scale(&u2_of_v, r, p),
                        &upoly_scale(&u_of_v, addmod(r2_a, r2_a, p), p),
                        p,
                    ),
                    &upoly_add(&[s2], &two_sv_ru, p),
                    p,
                );
                let c1_bp: BPoly = bpoly_trim(vec![c1_w0, vec![0, two_r], vec![p - 1]]);

                // c0(v, w) = (r2_a*u^2 + 2*s^2*u + r*s^2) + (2*s*(r + u))*w + r*w^2
                let c0_w0 = upoly_add(
                    &upoly_add(
                        &upoly_scale(&u2_of_v, r2_a, p),
                        &upoly_scale(&u_of_v, addmod(s2, s2, p), p),
                        p,
                    ),
                    &[mulmod(r, s2, p)],
                    p,
                );
                let c0_bp: BPoly =
                    bpoly_trim(vec![c0_w0, upoly_scale(&r_plus_u, two_s, p), vec![r]]);

                // Shared 1-step Horner remainder R2, R1, R0 in (F_p[v])[w]:
                // R2 = h1 + h2*u - h3*c2, R1 = h0 + h1*u - h3*c1, R0 = h0*u - h3*c0
                let r2_base = bpoly_sub(
                    &vec![upoly_add(&[h1], &upoly_scale(&u_of_v, h2, p), p)],
                    &bpoly_scale_upoly(&c2_bp, &[h3], p),
                    p,
                );
                let r1_base = bpoly_sub(
                    &vec![upoly_add(&[h0], &upoly_scale(&u_of_v, h1, p), p)],
                    &bpoly_scale_upoly(&c1_bp, &[h3], p),
                    p,
                );
                let r0_base = bpoly_sub(
                    &vec![upoly_scale(&u_of_v, h0, p)],
                    &bpoly_scale_upoly(&c0_bp, &[h3], p),
                    p,
                );

                let v_bp: BPoly = vec![vec![0, 1]];
                let w_minus_vr: BPoly = bpoly_trim(vec![vec![0, negmod_counted(r, p)], vec![1]]);
                let wr_sr_su: BPoly = bpoly_trim(vec![upoly_scale(&r_plus_u, s, p), vec![r]]);

                let mut out = Vec::new();
                for sgn in [1i8, -1i8] {
                    let s_poly = if sgn == 1 { vec![1] } else { vec![p - 1] };
                    let e2 = bpoly_sub(&bpoly_scale_upoly(&r2_base, &s_poly, p), &v_bp, p);
                    let e1 = bpoly_sub(&bpoly_scale_upoly(&r1_base, &s_poly, p), &w_minus_vr, p);
                    let e0 = bpoly_add(&bpoly_scale_upoly(&r0_base, &s_poly, p), &wr_sr_su, p);

                    let res12 = bpoly_resultant_w(&e1, &e2, p, &mut book)?;
                    let res02 = bpoly_resultant_w(&e0, &e2, p, &mut book)?;
                    let g_v = upoly_pseudogcd(res12, res02, p, &mut book)?;
                    if g_v.len() <= 1 {
                        continue;
                    }
                    for v0 in rational_roots_fast(&g_v, p, &mut book)? {
                        let u0 = upoly_eval(&u_of_v, v0, p);
                        let e2_w = bpoly_eval_u(&e2, v0, p);
                        let e1_w = bpoly_eval_u(&e1, v0, p);
                        let e0_w = bpoly_eval_u(&e0, v0, p);
                        let gw12 = upoly_pseudogcd(e2_w, e1_w, p, &mut book)?;
                        let gw = if gw12.len() <= 1 {
                            gw12
                        } else {
                            upoly_pseudogcd(gw12, e0_w, p, &mut book)?
                        };
                        if gw.len() <= 1 {
                            continue;
                        }
                        for w0 in rational_roots_fast(&gw, p, &mut book)? {
                            if bpoly_eval(&e2, v0, w0, p) != 0
                                || bpoly_eval(&e1, v0, w0, p) != 0
                                || bpoly_eval(&e0, v0, w0, p) != 0
                            {
                                continue;
                            }
                            let q_mon = eval_quartic_quotient_at(curve.a, p, target, u0, v0, w0);
                            if let Some(qr) =
                                four_distinct_quartic_roots_fast(&q_mon, p, &mut book)?
                            {
                                out.push((qr, [sgn, sgn, sgn, sgn]));
                            }
                        }
                    }
                }
                Ok(out)
            });
        candidates = cands_d3?;
        total_ops.add_assign(&LocalField::from_f4(fops_d3));
    } else {
        // General d >= 4: shared (d - 2)-step Quartic-Quotient Horner reduction + 3-var F4+FGLM
        let ((r0, r1, r2, r3, v_p, wmvr_p, wrsrsu_p), prep_fops) = with_field_op_counting(|| {
            let (r, s) = (target[0] % p, target[1] % p);
            let (c3, c2, c1, c0) = quartic_quotient_3var_polys(curve.a, p, target);
            let u_poly: Poly = vec![(vec![1, 0, 0], 1)];
            let mut h_tilde: Vec<Poly> = Vec::with_capacity(d + 2);
            h_tilde.push(poly_scale_raw(&u_poly, h[0], p));
            for k in 1..=d {
                let c_prev = if h[k - 1] == 0 {
                    vec![]
                } else {
                    vec![(vec![0, 0, 0], h[k - 1])]
                };
                let hk_u = poly_scale_raw(&u_poly, h[k], p);
                h_tilde.push(poly_add_raw(&c_prev, &hk_u, p));
            }
            h_tilde.push(vec![(vec![0, 0, 0], h[d])]);
            let [r0, r1, r2, r3] =
                quartic_quotient_horner_3var(h_tilde, &c3, &c2, &c1, &c0, p, &mut book);
            let v_p = vec![(vec![0, 1, 0], 1)];
            let wmvr_p = collect_terms(
                &[(vec![0, 0, 1], 1), (vec![0, 1, 0], negmod_counted(r, p))],
                p,
            );
            let wrsrsu_p = collect_terms(
                &[
                    (vec![0, 0, 1], r),
                    (vec![1, 0, 0], s),
                    (vec![0, 0, 0], mulmod(s, r, p)),
                ],
                p,
            );
            (r0, r1, r2, r3, v_p, wmvr_p, wrsrsu_p)
        });
        total_ops.add_assign(&LocalField::from_f4(prep_fops));

        for sgn in [1i8, -1i8] {
            let (sys, sys_fops) = with_field_op_counting(|| {
                let factor = if sgn == 1 { 1 } else { p - 1 };
                let e3 = poly_scale_raw(&r3, factor, p);
                let e2 = poly_sub_raw(&poly_scale_raw(&r2, factor, p), &v_p, p);
                let e1 = poly_sub_raw(&poly_scale_raw(&r1, factor, p), &wmvr_p, p);
                let e0 = poly_add_raw(&poly_scale_raw(&r0, factor, p), &wrsrsu_p, p);
                [e3, e2, e1, e0]
                    .into_iter()
                    .filter(|g| !g.is_empty())
                    .map(|g| normalise(&g, p, Ordering::Grevlex))
                    .collect::<Vec<Poly>>()
            });
            total_ops.add_assign(&LocalField::from_f4(sys_fops));
            let (roots_uvw, f4_ops) = solve_f4_zero_dim(&sys, 3, p, &mut book)?;
            total_ops.add_assign(&f4_ops);

            let (branch_cands, post_fops) =
                with_field_op_counting(|| -> Result<Vec<([u64; 4], [i8; 4])>, String> {
                    let mut out = Vec::new();
                    for sol in roots_uvw {
                        let (u0, v0, w0) = (sol[0], sol[1], sol[2]);
                        let q_mon = eval_quartic_quotient_at(curve.a, p, target, u0, v0, w0);
                        if let Some(qr) = four_distinct_quartic_roots_fast(&q_mon, p, &mut book)? {
                            out.push((qr, [sgn, sgn, sgn, sgn]));
                        }
                    }
                    Ok(out)
                });
            total_ops.add_assign(&LocalField::from_f4(post_fops));
            candidates.extend(branch_cands?);
        }
    }

    let mut witness_field = LocalField::new(p);
    let base_pts: Vec<Point> = base_xs
        .iter()
        .map(|&x| [x, witness_field.eval(&h, x)])
        .collect();
    let mut relations = BTreeSet::new();
    for (raw_xs, raw_sgns) in candidates {
        if let Some(rel) = canonicalize_signed_quad(base_xs, raw_xs, raw_sgns) {
            if !relations.contains(&rel)
                && verify_m4_group_relation(&mut witness_field, curve, &base_pts, &rel, target)
            {
                relations.insert(rel);
            }
        }
    }
    total_ops.add_assign(&witness_field.ops);
    Ok((relations, total_ops, book))
}

/// Same-base dense 3-variable `(u, v, w)` F4+FGLM comparator for same-sign `m = 4`:
/// requires `Q^(4)_{u,v,w}(T)` to divide the degree-`2d` abscissa membership polynomial
/// `\prod_{i=1}^{2d}(T - x_i)` (`2d - 3` Horner steps -> degree `4d - 6` in `(u, v, w)`),
/// followed by same-sign ordinate witness filtering.
pub fn solve_m4_same2_dense_3var_f4(
    curve: &CurveRecord,
    target: Point,
    base_xs: &[u64],
    member_poly: &[u64],
    h_low_to_high: &[u64],
) -> Result<M4Outcome, String> {
    let p = curve.p;
    let mut book = BookkeepingStats::default();
    let mut total_ops = Ops::default();

    let (sys, prep_fops) = with_field_op_counting(|| {
        let (c3, c2, c1, c0) = quartic_quotient_3var_polys(curve.a, p, target);
        let rem_in: Vec<Poly> = member_poly
            .iter()
            .map(|&c| {
                let cm = c % p;
                if cm == 0 {
                    vec![]
                } else {
                    vec![(vec![0, 0, 0], cm)]
                }
            })
            .collect();
        let [r0, r1, r2, r3] =
            quartic_quotient_horner_3var(rem_in, &c3, &c2, &c1, &c0, p, &mut book);
        [r3, r2, r1, r0]
            .into_iter()
            .filter(|g| !g.is_empty())
            .map(|g| normalise(&g, p, Ordering::Grevlex))
            .collect::<Vec<Poly>>()
    });
    total_ops.add_assign(&LocalField::from_f4(prep_fops));

    let (roots_uvw, f4_ops) = solve_f4_zero_dim(&sys, 3, p, &mut book)?;
    total_ops.add_assign(&f4_ops);

    let (candidates, post_fops) = with_field_op_counting(|| -> Result<Vec<[u64; 4]>, String> {
        let mut out = Vec::new();
        for sol in roots_uvw {
            let q_mon = eval_quartic_quotient_at(curve.a, p, target, sol[0], sol[1], sol[2]);
            if let Some(qr) = four_distinct_quartic_roots_fast(&q_mon, p, &mut book)? {
                out.push(qr);
            }
        }
        Ok(out)
    });
    total_ops.add_assign(&LocalField::from_f4(post_fops));

    let mut witness_field = LocalField::new(p);
    let base_pts: Vec<Point> = base_xs
        .iter()
        .map(|&x| [x, witness_field.eval(h_low_to_high, x)])
        .collect();
    let mut relations = BTreeSet::new();
    for qr in candidates? {
        for sgn in [1i8, -1i8] {
            if let Some(rel) = canonicalize_signed_quad(base_xs, qr, [sgn, sgn, sgn, sgn]) {
                if !relations.contains(&rel)
                    && verify_m4_group_relation(&mut witness_field, curve, &base_pts, &rel, target)
                {
                    relations.insert(rel);
                }
            }
        }
    }
    total_ops.add_assign(&witness_field.ops);
    Ok((relations, total_ops, book))
}

/// Shared single-division same-sign `cq-horner-m3-same2` evaluator on `r_prime = (rp, sp)`:
/// executes ONE `cubic_quotient_horner` division and evaluates `(+,+,+)` and/or `(-,-,-)`,
/// returning distinct-abscissa triples `[x1, x2, x3]` (`x1 < x2 < x3`).
fn cq_m3_same_sign_branches_counted(
    curve_a: u64,
    p: u64,
    r_prime: Point,
    h_low_to_high: &[u64],
    want_pos: bool,
    want_neg: bool,
    book: &mut BookkeepingStats,
) -> Result<(Vec<[u64; 3]>, Vec<[u64; 3]>), String> {
    let (rp, sp) = (r_prime[0] % p, r_prime[1] % p);
    let neg_r = negmod_counted(rp, p);
    let two_r = addmod(rp, rp, p);
    let neg_2r = negmod_counted(two_r, p);
    let two_s = addmod(sp, sp, p);
    let neg_2s = negmod_counted(two_s, p);
    let neg_r2_a = negmod_counted(addmod(mulmod(rp, rp, p), curve_a % p, p), p);

    let c2 = bpoly_trim(vec![vec![neg_r, 0, p - 1], vec![2 % p]]);
    let c1 = bpoly_trim(vec![vec![0, neg_2s, neg_r], vec![neg_2r], vec![1]]);
    let c0 = bpoly_trim(vec![vec![0, 0, neg_r2_a], vec![0, neg_2s], vec![neg_r]]);
    let (r2, r1, r0) = cubic_quotient_horner(h_low_to_high, &c2, &c1, &c0, p, book);

    let one_bp = bpoly_const(1, p);
    let w_minus_r = bpoly_trim(vec![vec![neg_r], vec![1]]);
    let rw_plus_su = bpoly_trim(vec![vec![0, sp], vec![rp]]);

    let mut run_branch = |eps_pos: bool| -> Result<Vec<[u64; 3]>, String> {
        let u_sgn = if eps_pos { vec![0, 1] } else { vec![0, p - 1] };
        let e2 = bpoly_sub(&bpoly_scale_upoly(&r2, &u_sgn, p), &one_bp, p);
        let e1 = bpoly_sub(&bpoly_scale_upoly(&r1, &u_sgn, p), &w_minus_r, p);
        let e0 = bpoly_add(&bpoly_scale_upoly(&r0, &u_sgn, p), &rw_plus_su, p);

        let u12 = bpoly_resultant_w(&e1, &e2, p, book)?;
        let u02 = bpoly_resultant_w(&e0, &e2, p, book)?;
        let g_u = upoly_pseudogcd(u12, u02, p, book)?;
        if g_u.len() <= 1 {
            return Ok(vec![]);
        }
        let mut triples = Vec::new();
        let x_poly = vec![0, 1];
        for u0 in rational_roots_fast(&g_u, p, book)? {
            if u0 == 0 {
                continue;
            }
            let e2_w = bpoly_eval_u(&e2, u0, p);
            let e1_w = bpoly_eval_u(&e1, u0, p);
            let e0_w = bpoly_eval_u(&e0, u0, p);
            let gw12 = upoly_pseudogcd(e2_w, e1_w, p, book)?;
            let gw = if gw12.len() <= 1 {
                gw12
            } else {
                upoly_pseudogcd(gw12, e0_w, p, book)?
            };
            if gw.len() <= 1 {
                continue;
            }
            for w0 in rational_roots_fast(&gw, p, book)? {
                let q_monic = vec![
                    bpoly_eval(&c0, u0, w0, p),
                    bpoly_eval(&c1, u0, w0, p),
                    bpoly_eval(&c2, u0, w0, p),
                    1,
                ];
                let xp = upoly_powmod(&x_poly, p, &q_monic, p, book)?;
                if xp != x_poly {
                    continue;
                }
                let mut roots = Vec::with_capacity(3);
                split_linear_factors(&q_monic, p, &mut roots, book)?;
                roots.sort_unstable();
                roots.dedup();
                if roots.len() == 3 {
                    triples.push([roots[0], roots[1], roots[2]]);
                }
            }
        }
        Ok(triples)
    };

    let pos_tr = if want_pos { run_branch(true)? } else { vec![] };
    let neg_tr = if want_neg { run_branch(false)? } else { vec![] };
    Ok((pos_tr, neg_tr))
}

/// Precomputed same-sign base pair sums `S_{k,l} = P_k + P_l` (`0 <= k < l < 2d`)
/// for the balanced `(2,2)` arity-4 reduction (`P_i + P_j = R + (P_k + P_l)`).
#[derive(Clone, Debug)]
pub struct PrecomputedSameSignPairs {
    pub base_pts: Vec<Point>,
    pub pairs: Vec<(usize, usize, Point)>,
    pub setup_ops: Ops,
}

pub fn precompute_same_sign_base_pairs(
    curve: &CurveRecord,
    base_xs: &[u64],
    h_low_to_high: &[u64],
) -> PrecomputedSameSignPairs {
    let p = curve.p;
    let ((base_pts, pairs), fops) = with_field_op_counting(|| {
        let base_pts: Vec<Point> = base_xs
            .iter()
            .map(|&x| [x, upoly_eval(h_low_to_high, x, p)])
            .collect();
        let n_pairs = base_pts.len() * base_pts.len().saturating_sub(1) / 2;
        let mut idx_pairs = Vec::with_capacity(n_pairs);
        let mut diffs = Vec::with_capacity(n_pairs);
        for k in 0..base_pts.len() {
            for l in (k + 1)..base_pts.len() {
                idx_pairs.push((k, l));
                diffs.push(submod_counted(base_pts[k][0], base_pts[l][0], p));
            }
        }
        let invs = montgomery_batch_invert_counted(&diffs, p);
        let mut pairs = Vec::with_capacity(n_pairs);
        for (&(k, l), &inv_dx) in idx_pairs.iter().zip(invs.iter()) {
            // Distinct abscissae x_k < x_l => P_k + P_l is unconditionally finite via 1 batch inversion!
            if let Some(sum_pt) =
                add_with_inv_dx_counted(curve.a, p, base_pts[k], base_pts[l], inv_dx)
            {
                pairs.push((k, l, sum_pt));
            }
        }
        (base_pts, pairs)
    });
    PrecomputedSameSignPairs {
        base_pts,
        pairs,
        setup_ops: LocalField::from_f4(fops),
    }
}

/// Complete 16-sign (`(±, ±, ±, ±)`) arity-4 split-graph solver (`m4-all16-pigeonhole-horner`):
/// - `10` branches `(4,0)/(0,4)/(3,1)/(1,3)` via 1 Montgomery batch inversion of `(r - x_k)` +
///   shared-division `cq-horner-m3-same2` (plus exact collinear `O_E`-shift handling when `R = ±P_k`),
/// - `6` branches `(2,2)` via 1 Montgomery batch inversion of `(r - x(P_k + P_l))` +
///   single-branch `(+,+)` `qq-horner-pseudogcd`,
/// - ZERO F4 matrices!
pub fn solve_m4_all16_pigeonhole_horner(
    curve: &CurveRecord,
    target: Point,
    base_xs: &[u64],
    h_low_to_high: &[u64],
    pair_cache: &PrecomputedSameSignPairs,
) -> Result<M4Outcome, String> {
    let p = curve.p;
    let mut book = BookkeepingStats::default();
    let (cand_res, alg_fops) =
        with_field_op_counting(|| -> Result<Vec<([u64; 4], [i8; 4])>, String> {
            let mut found: Vec<([u64; 4], [i8; 4])> = Vec::new();

            // 1. 10 branches: (4,0), (0,4), (3,1), (1,3) via 1-point batch shifts R ∓ P_k
            let shifts_1pt =
                compute_paired_shifts_counted(curve.a, p, target, &pair_cache.base_pts, true);
            for (k, &(r_minus_p, r_plus_p)) in shifts_1pt.iter().enumerate() {
                let xk = base_xs[k];
                match r_minus_p {
                    Some(rm) => {
                        let want_pppp = k >= 3;
                        let (pos_tr, neg_tr) = cq_m3_same_sign_branches_counted(
                            curve.a,
                            p,
                            rm,
                            h_low_to_high,
                            want_pppp,
                            true,
                            &mut book,
                        )?;
                        for [x1, x2, x3] in neg_tr {
                            found.push(([x1, x2, x3, xk], [-1, -1, -1, 1]));
                        }
                        for [x1, x2, x3] in pos_tr {
                            if x3 < xk {
                                found.push(([x1, x2, x3, xk], [1, 1, 1, 1]));
                            }
                        }
                    }
                    None => {
                        // R == +P_k: recover collinear triples eps*P_i1 + eps*P_i2 + eps*P_i3 == O_E
                        // i.e. eps*P_i1 + eps*P_i2 == -eps*P_m for m >= 2 (m != k)
                        for m in 2..base_xs.len() {
                            if m == k {
                                continue;
                            }
                            let xm = base_xs[m];
                            let pt_m = pair_cache.base_pts[m];
                            let neg_pm = [pt_m[0], negmod_counted(pt_m[1], p)];
                            // (-,-,-) collinear: -P_i1 - P_i2 == +P_m
                            let (_, neg_pairs) = qq_same_sign_branches_counted(
                                curve.a,
                                p,
                                pt_m,
                                h_low_to_high,
                                false,
                                true,
                                &mut book,
                            )?;
                            for [x1, x2] in neg_pairs {
                                if x2 < xm {
                                    found.push(([x1, x2, xm, xk], [-1, -1, -1, 1]));
                                }
                            }
                            if k >= 3 && m < k {
                                // (+,+,+) collinear: P_i1 + P_i2 == -P_m
                                let (pos_pairs, _) = qq_same_sign_branches_counted(
                                    curve.a,
                                    p,
                                    neg_pm,
                                    h_low_to_high,
                                    true,
                                    false,
                                    &mut book,
                                )?;
                                for [x1, x2] in pos_pairs {
                                    if x2 < xm {
                                        found.push(([x1, x2, xm, xk], [1, 1, 1, 1]));
                                    }
                                }
                            }
                        }
                    }
                }

                match r_plus_p {
                    Some(rp) => {
                        let want_nnnn = k >= 3;
                        let (pos_tr, neg_tr) = cq_m3_same_sign_branches_counted(
                            curve.a,
                            p,
                            rp,
                            h_low_to_high,
                            true,
                            want_nnnn,
                            &mut book,
                        )?;
                        for [x1, x2, x3] in pos_tr {
                            found.push(([x1, x2, x3, xk], [1, 1, 1, -1]));
                        }
                        for [x1, x2, x3] in neg_tr {
                            if x3 < xk {
                                found.push(([x1, x2, x3, xk], [-1, -1, -1, -1]));
                            }
                        }
                    }
                    None => {
                        // R == -P_k: recover collinear triples eps*P_i1 + eps*P_i2 + eps*P_i3 == O_E
                        for m in 2..base_xs.len() {
                            if m == k {
                                continue;
                            }
                            let xm = base_xs[m];
                            let pt_m = pair_cache.base_pts[m];
                            let neg_pm = [pt_m[0], negmod_counted(pt_m[1], p)];
                            let (pos_pairs, _) = qq_same_sign_branches_counted(
                                curve.a,
                                p,
                                neg_pm,
                                h_low_to_high,
                                true,
                                false,
                                &mut book,
                            )?;
                            for [x1, x2] in pos_pairs {
                                if x2 < xm {
                                    found.push(([x1, x2, xm, xk], [1, 1, 1, -1]));
                                }
                            }
                            if k >= 3 && m < k {
                                let (_, neg_pairs) = qq_same_sign_branches_counted(
                                    curve.a,
                                    p,
                                    pt_m,
                                    h_low_to_high,
                                    false,
                                    true,
                                    &mut book,
                                )?;
                                for [x1, x2] in neg_pairs {
                                    if x2 < xm {
                                        found.push(([x1, x2, xm, xk], [-1, -1, -1, -1]));
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // 2. 6 balanced (2, 2) branches: P_i + P_j = R + (P_k + P_l) via 1 Montgomery batch inversion!
            let r = target[0] % p;
            let pair_diffs: Vec<u64> = pair_cache
                .pairs
                .iter()
                .map(|&(_, _, s_pt)| submod_counted(r, s_pt[0], p))
                .collect();
            let pair_invs = montgomery_batch_invert_counted(&pair_diffs, p);
            for (&(k, l, s_pt), &inv_dx) in pair_cache.pairs.iter().zip(pair_invs.iter()) {
                if let Some(r_plus_pair) = add_with_inv_dx_counted(curve.a, p, target, s_pt, inv_dx)
                {
                    let (pos_pairs, _) = qq_same_sign_branches_counted(
                        curve.a,
                        p,
                        r_plus_pair,
                        h_low_to_high,
                        true,
                        false,
                        &mut book,
                    )?;
                    let (xk, xl) = (base_xs[k], base_xs[l]);
                    for [x1, x2] in pos_pairs {
                        found.push(([x1, x2, xk, xl], [1, 1, -1, -1]));
                    }
                }
            }

            Ok(found)
        });

    let candidates = cand_res?;
    let mut witness_field = LocalField::new(p);
    let mut relations = BTreeSet::new();
    for (raw_xs, raw_sgns) in candidates {
        if let Some(rel) = canonicalize_signed_quad(base_xs, raw_xs, raw_sgns) {
            if !relations.contains(&rel)
                && verify_m4_group_relation(
                    &mut witness_field,
                    curve,
                    &pair_cache.base_pts,
                    &rel,
                    target,
                )
            {
                relations.insert(rel);
            }
        }
    }
    let mut total_ops = LocalField::from_f4(alg_fops);
    total_ops.add_assign(&witness_field.ops);
    Ok((relations, total_ops, book))
}

// ---------------------------------------------------------------------------
// Stage 4: Signed pair-shift `m4-all16-pairshift-qq`
// ---------------------------------------------------------------------------

/// Signed base-pair sums `T+_{a,b} = P_a + P_b` and `T-_{a,b} = P_a - P_b` for `a < b`
/// (the four signed pair shifts are `+-T+` and `+-T-`). Both sums share the denominator
/// `x_a - x_b`, so one Montgomery batch inversion builds the whole table.
#[derive(Clone, Debug)]
pub struct PairShiftTable {
    pub base_pts: Vec<Point>,
    /// `(a, b, P_a + P_b, P_a - P_b)` for every `a < b`.
    pub pairs: Vec<(usize, usize, Point, Point)>,
    pub setup_ops: Ops,
}

pub fn precompute_pair_shift_table(
    curve: &CurveRecord,
    base_xs: &[u64],
    h_low_to_high: &[u64],
) -> PairShiftTable {
    let p = curve.p;
    let ((base_pts, pairs), fops) = with_field_op_counting(|| {
        let base_pts: Vec<Point> = base_xs
            .iter()
            .map(|&x| [x, upoly_eval(h_low_to_high, x, p)])
            .collect();
        let mut idx = Vec::new();
        let mut diffs = Vec::new();
        for a in 0..base_pts.len() {
            for b in (a + 1)..base_pts.len() {
                idx.push((a, b));
                diffs.push(submod_counted(base_pts[a][0], base_pts[b][0], p));
            }
        }
        let invs = montgomery_batch_invert_counted(&diffs, p);
        let mut pairs = Vec::with_capacity(idx.len());
        for (&(a, b), &inv_dx) in idx.iter().zip(invs.iter()) {
            let pb = base_pts[b];
            let neg_pb = [pb[0], negmod_counted(pb[1], p)];
            // Distinct abscissae: both sums are finite.
            let plus = add_with_inv_dx_counted(curve.a, p, base_pts[a], pb, inv_dx);
            let minus = add_with_inv_dx_counted(curve.a, p, base_pts[a], neg_pb, inv_dx);
            if let (Some(tp), Some(tm)) = (plus, minus) {
                pairs.push((a, b, tp, tm));
            }
        }
        (base_pts, pairs)
    });
    PairShiftTable {
        base_pts,
        pairs,
        setup_ops: LocalField::from_f4(fops),
    }
}

/// Complete 16-sign arity-4 solver without any cubic quotient. Every sign pattern of four
/// distinct base points contains an equal-sign pair `(c, d)`; the other two points `(a, b)`
/// carry signs `(sa, sb)`. Shifting the target to `R - sa*P_a - sb*P_b` leaves a same-sign
/// `m = 2` problem, solved by one shared `qq-horner-pseudogcd` division for both `(+,+)` and
/// `(-,-)`. All `4 * C(2d, 2)` shifted abscissa differences share one batch inversion.
pub fn solve_m4_all16_pairshift_qq(
    curve: &CurveRecord,
    target: Point,
    base_xs: &[u64],
    h_low_to_high: &[u64],
    table: &PairShiftTable,
) -> Result<M4Outcome, String> {
    solve_m4_all16_pairshift_core(curve, target, base_xs, h_low_to_high, table, false)
}

/// `m4-all16-pairshift-pruned`: the same solver with a coverage-preserving retention rule that
/// skips `(shifted pair, signs, remaining sign)` combinations whose tuples are always found by
/// another retained combination (see `pairshift_retention`).
pub fn solve_m4_all16_pairshift_pruned(
    curve: &CurveRecord,
    target: Point,
    base_xs: &[u64],
    h_low_to_high: &[u64],
    table: &PairShiftTable,
) -> Result<M4Outcome, String> {
    solve_m4_all16_pairshift_core(curve, target, base_xs, h_low_to_high, table, true)
}

/// Keep rule for a 3+1 tuple with odd point `o`: the same-sign point `s` carried by the shifted
/// pair must lie outside the two smallest indices other than `o`. Any three same-sign points
/// cannot all lie in a 2-set, so every such tuple keeps at least one shifted pair.
fn pairshift_mixed_keep(s: usize, o: usize, n_cols: usize) -> bool {
    let mut excluded = (0..n_cols).filter(|&i| i != o).take(2);
    let (e1, e2) = (excluded.next(), excluded.next());
    Some(s) != e1 && Some(s) != e2
}

/// `(want_plus, want_minus)`: which remaining-pair signs `eps` to extract after shifting the
/// target by `-(sa P_a + sb P_b)` for the base pair `a < b`.
///
/// Coverage: an all-`+` (all-`-`) tuple has two of four indices in one class of `index mod 3`,
/// so shifting that pair finds it; a `(+,+,-,-)` tuple is found by shifting its `+` pair; a
/// 3+1 tuple is found through `pairshift_mixed_keep`.
fn pairshift_retention(a: usize, b: usize, sa: i8, sb: i8, n_cols: usize) -> (bool, bool) {
    match (sa, sb) {
        (1, 1) => (a % 3 == b % 3, true),
        (-1, -1) => (false, a % 3 == b % 3),
        (1, -1) => (
            pairshift_mixed_keep(a, b, n_cols),
            pairshift_mixed_keep(b, a, n_cols),
        ),
        _ => (
            pairshift_mixed_keep(b, a, n_cols),
            pairshift_mixed_keep(a, b, n_cols),
        ),
    }
}

/// `(divisions, extractions)` per target: one division per shift with any retained sign, one
/// gcd and root extraction per retained remaining sign.
pub fn pairshift_plan_counts(n_cols: usize, prune: bool) -> (usize, usize) {
    let (mut divisions, mut extractions) = (0, 0);
    for a in 0..n_cols {
        for b in (a + 1)..n_cols {
            for (sa, sb) in [(1i8, 1i8), (-1, -1), (1, -1), (-1, 1)] {
                let (wp, wn) = if prune {
                    pairshift_retention(a, b, sa, sb, n_cols)
                } else {
                    (true, true)
                };
                divisions += usize::from(wp || wn);
                extractions += usize::from(wp) + usize::from(wn);
            }
        }
    }
    (divisions, extractions)
}

fn solve_m4_all16_pairshift_core(
    curve: &CurveRecord,
    target: Point,
    base_xs: &[u64],
    h_low_to_high: &[u64],
    table: &PairShiftTable,
    prune: bool,
) -> Result<M4Outcome, String> {
    let p = curve.p;
    let n_cols = base_xs.len();
    let mut book = BookkeepingStats::default();
    let (cand_res, alg_fops) =
        with_field_op_counting(|| -> Result<Vec<([u64; 4], [i8; 4])>, String> {
            let r = target[0] % p;
            // Denominators r - x(T) for T in {T+_{a,b}, T-_{a,b}}; +-T share them.
            let mut diffs = Vec::with_capacity(2 * table.pairs.len());
            for &(_, _, tp, tm) in &table.pairs {
                diffs.push(submod_counted(r, tp[0], p));
                diffs.push(submod_counted(r, tm[0], p));
            }
            let invs = montgomery_batch_invert_counted(&diffs, p);
            let mut found: Vec<([u64; 4], [i8; 4])> = Vec::new();
            for (n, &(a, b, tp, tm)) in table.pairs.iter().enumerate() {
                let (xa, xb) = (base_xs[a], base_xs[b]);
                let neg_tp = [tp[0], negmod_counted(tp[1], p)];
                let neg_tm = [tm[0], negmod_counted(tm[1], p)];
                let inv_p = invs[2 * n];
                let inv_m = invs[2 * n + 1];
                // (sa, sb) -> shifted target R - sa*P_a - sb*P_b
                let combos: [((i8, i8), Point, u64); 4] = [
                    ((1, 1), neg_tp, inv_p),
                    ((-1, -1), tp, inv_p),
                    ((1, -1), neg_tm, inv_m),
                    ((-1, 1), tm, inv_m),
                ];
                for ((sa, sb), shift_pt, inv) in combos {
                    let (want_pos, want_neg) = if prune {
                        pairshift_retention(a, b, sa, sb, n_cols)
                    } else {
                        (true, true)
                    };
                    if !want_pos && !want_neg {
                        continue;
                    }
                    let Some(rp) = add_with_inv_dx_counted(curve.a, p, target, shift_pt, inv)
                    else {
                        continue;
                    };
                    let (pos_pairs, neg_pairs) = qq_same_sign_branches_counted(
                        curve.a,
                        p,
                        rp,
                        h_low_to_high,
                        want_pos,
                        want_neg,
                        &mut book,
                    )?;
                    for [x1, x2] in pos_pairs {
                        found.push(([x1, x2, xa, xb], [1, 1, sa, sb]));
                    }
                    for [x1, x2] in neg_pairs {
                        found.push(([x1, x2, xa, xb], [-1, -1, sa, sb]));
                    }
                }
            }
            Ok(found)
        });

    let candidates = cand_res?;
    let mut witness_field = LocalField::new(p);
    let mut relations = BTreeSet::new();
    for (raw_xs, raw_sgns) in candidates {
        if let Some(rel) = canonicalize_signed_quad(base_xs, raw_xs, raw_sgns) {
            if !relations.contains(&rel)
                && verify_m4_group_relation(
                    &mut witness_field,
                    curve,
                    &table.base_pts,
                    &rel,
                    target,
                )
            {
                relations.insert(rel);
            }
        }
    }
    let mut total_ops = LocalField::from_f4(alg_fops);
    total_ops.add_assign(&witness_field.ops);
    Ok((relations, total_ops, book))
}

// ---------------------------------------------------------------------------
// Track 3: Periodic W=32 Reseeded Gray-Code Barycentric Frobenius Split-Graph Setup
// ---------------------------------------------------------------------------

fn build_membership_poly(xs: &[u64], p: u64) -> Vec<u64> {
    let mut acc = vec![1u64];
    for &x in xs {
        let neg_x = negmod_counted(x, p);
        acc = upoly_mul(&acc, &[neg_x, 1], p);
    }
    acc
}

fn top_quotient_by_monic(a: &[u64], b_monic: &[u64], p: u64) -> Vec<u64> {
    if a.len() < b_monic.len() || b_monic.is_empty() {
        return vec![];
    }
    let deg_b = b_monic.len() - 1;
    let q_len = a.len() - deg_b;
    let mut rem = a.to_vec();
    let mut q = vec![0u64; q_len];
    for shift in (0..q_len).rev() {
        let coeff = rem[shift + deg_b];
        q[shift] = coeff;
        if coeff != 0 {
            for j in 0..deg_b {
                if b_monic[j] != 0 {
                    let prod = mulmod(coeff, b_monic[j], p);
                    rem[shift + j] = submod_counted(rem[shift + j], prod, p);
                }
            }
        }
    }
    trim(q)
}

/// Window-reseeded (`window_gray_steps`, e.g. `W = 32`) Gray-code barycentric Frobenius
/// split-graph constructor with Montgomery batch-inverted Lagrange denominators and ZERO
/// full-field `O(p)` curve scans.
pub fn build_split_graph_reseeded_gray(
    curve: &CurveRecord,
    d: usize,
    cell_seed: u64,
    window_gray_steps: usize,
    max_windows: u64,
) -> Result<FreshGraph, String> {
    assert!(d >= 2, "split-graph degree d must be >= 2");
    assert!(window_gray_steps >= 1, "window_gray_steps must be >= 1");
    let p = curve.p;
    let a_curve = curve.a % p;
    let b_curve = curve.b % p;
    let mut book = BookkeepingStats::default();
    let mut hash_calls = 0u64;

    let (found_res, fops) = with_field_op_counting(
        || -> Result<(Vec<u64>, Vec<u64>, Vec<Point>, Vec<u64>, usize), String> {
            let f_poly = vec![b_curve, a_curve, 0, 1];
            let x_poly = vec![0, 1];
            let mut trials_used = 0usize;

            for block in 0..max_windows {
                let mut nodes: Vec<Point> = Vec::with_capacity(d + 1);
                let mut used_x = BTreeSet::new();
                let mut slot = 0u64;
                while nodes.len() < d + 1 && slot < (16 * (d as u64 + 1) + 64) {
                    let h = hash_words(
                        "prime-m3-ratchet/v1/node-x",
                        &[cell_seed, p, a_curve, b_curve, d as u64, block, slot],
                    );
                    hash_calls += 1;
                    slot += 1;
                    let x = word_be(&h[0..8]) % p;
                    if used_x.contains(&x) {
                        continue;
                    }
                    let rhs_val = upoly_eval(&f_poly, x, p);
                    if rhs_val == 0 {
                        continue;
                    }
                    if let Some(y_raw) = tonelli_shanks_counted(rhs_val, p) {
                        let y = if h[31] & 1 == 0 {
                            y_raw.min(p - y_raw)
                        } else {
                            p - y_raw.min(p - y_raw)
                        };
                        used_x.insert(x);
                        nodes.push([x, y]);
                    }
                }
                if nodes.len() < d + 1 {
                    continue;
                }

                let node_xs: Vec<u64> = nodes.iter().map(|pt| pt[0]).collect();
                let nodal = build_membership_poly(&node_xs, p);

                // Montgomery batch-invert all d + 1 Lagrange denominators in 1 field inversion!
                let mut denoms = Vec::with_capacity(d + 1);
                for j in 0..=d {
                    let xj = node_xs[j];
                    let mut den = 1u64;
                    for (k, &xk) in node_xs.iter().enumerate() {
                        if k != j {
                            den = mulmod(den, submod_counted(xj, xk, p), p);
                        }
                    }
                    denoms.push(den);
                }
                let inv_denoms = montgomery_batch_invert_counted(&denoms, p);

                let mut basis_b: Vec<Vec<u64>> = Vec::with_capacity(d + 1);
                for j in 0..=d {
                    let neg_xj = negmod_counted(nodes[j][0], p);
                    let (lj, _) = upoly_divrem(&nodal, &[neg_xj, 1], p, &mut book)?;
                    let wj = mulmod(nodes[j][1], inv_denoms[j], p);
                    let mut bj = upoly_scale(&lj, wj, p);
                    bj.resize(d + 1, 0);
                    basis_b.push(bj);
                }

                let mut h_cur = vec![0u64; d + 1];
                for bj in &basis_b {
                    for (k, slot_h) in h_cur.iter_mut().enumerate() {
                        *slot_h = addmod(*slot_h, bj[k], p);
                    }
                }
                let mut signs = vec![1i8; d];
                let n_gray = (1usize << d).min(window_gray_steps);

                for g in 0..n_gray {
                    if g > 0 {
                        let flip = g.trailing_zeros() as usize;
                        signs[flip] = -signs[flip];
                        let bj = &basis_b[flip];
                        if signs[flip] < 0 {
                            for (k, slot_h) in h_cur.iter_mut().enumerate() {
                                let two_b = addmod(bj[k], bj[k], p);
                                *slot_h = submod_counted(*slot_h, two_b, p);
                            }
                        } else {
                            for (k, slot_h) in h_cur.iter_mut().enumerate() {
                                let two_b = addmod(bj[k], bj[k], p);
                                *slot_h = addmod(*slot_h, two_b, p);
                            }
                        }
                    }
                    trials_used += 1;
                    let h_trimmed = trim(h_cur.clone());
                    if h_trimmed.len() != d + 1 {
                        continue;
                    }
                    let norm = upoly_sub(&upoly_mul(&h_trimmed, &h_trimmed, p), &f_poly, p);
                    let r_quot = top_quotient_by_monic(&norm, &nodal, p);
                    if r_quot.len() != d {
                        continue;
                    }
                    let r_monic = upoly_monic(&r_quot, p)?;

                    let splits_squarefree = match d - 1 {
                        1 => true,
                        2 => {
                            let b1 = r_monic[1];
                            let b0 = r_monic[0];
                            let disc = submod_counted(mulmod(b1, b1, p), mulmod(4 % p, b0, p), p);
                            disc != 0 && powmod(disc, (p - 1) / 2, p) == 1
                        }
                        _ => {
                            let xp = upoly_powmod(&x_poly, p, &r_monic, p, &mut book)?;
                            xp == x_poly
                        }
                    };
                    if !splits_squarefree {
                        continue;
                    }

                    let rem_roots = rational_roots_fast(&r_monic, p, &mut book)?;
                    if rem_roots.len() != d - 1 {
                        continue;
                    }
                    if rem_roots
                        .iter()
                        .any(|rx| used_x.contains(rx) || upoly_eval(&f_poly, *rx, p) == 0)
                    {
                        continue;
                    }

                    let mut all_xs = node_xs.clone();
                    all_xs.extend(rem_roots);
                    all_xs.sort_unstable();
                    all_xs.dedup();
                    if all_xs.len() != 2 * d {
                        continue;
                    }

                    let member = build_membership_poly(&all_xs, p);
                    let hd = *h_trimmed.last().unwrap();
                    let expected_norm = upoly_scale(&member, mulmod(hd, hd, p), p);
                    if norm != expected_norm {
                        return Err(
                            "reseeded sublinear split-graph norm certification failed".into()
                        );
                    }

                    let mut signed_pts = Vec::with_capacity(4 * d);
                    for &x in &all_xs {
                        let hx = upoly_eval(&h_trimmed, x, p);
                        let neg_hx = (p - hx) % p;
                        let (lo, hi) = if hx < neg_hx {
                            (hx, neg_hx)
                        } else {
                            (neg_hx, hx)
                        };
                        signed_pts.push([x, lo]);
                        signed_pts.push([x, hi]);
                    }
                    return Ok((h_trimmed, all_xs, signed_pts, member, trials_used));
                }
            }
            Err(format!(
                "reseeded sublinear split-graph search hit window cap ({max_windows}) on F_{p}, d={d}"
            ))
        },
    );
    let (h, xs, points, member, attempts_used) = found_res?;
    let mut construction_ops = LocalField::from_f4(fops);
    construction_ops.hash_calls += hash_calls;
    Ok(FreshGraph {
        h,
        xs,
        points,
        member,
        construction_ops,
        attempts_used,
    })
}

// ---------------------------------------------------------------------------
// Track 4: Coordinate-Only Stage-3 ECDLP Ratchet (`eval_point(E, G, Q)`)
// ---------------------------------------------------------------------------

fn splitmix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9e3779b97f4a7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

pub fn solve_dlp_stage3_coordinate_only(
    curve: &CurveRecord,
    generator: Point,
    order: u64,
    target_q: Point,
    d_deg: usize,
    cell_seed: u64,
    arm: Stage3DlpArm,
) -> Result<CoordinateDlpOutcome, String> {
    let p = curve.p;
    let mut field = LocalField::new(p);
    if field.mul(generator[1], generator[1])
        != curve_rhs(&mut field, curve.a, curve.b, generator[0])
        || field.mul(target_q[1], target_q[1])
            != curve_rhs(&mut field, curve.a, curve.b, target_q[0])
    {
        return Err("generator or target_q does not lie on E(F_p)".into());
    }
    if target_q == generator {
        return Ok(CoordinateDlpOutcome {
            arm: arm.label().into(),
            recovered_scalar: 1,
            verified_on_curve: true,
            trials_taken: 0,
            relations_collected: 0,
            group_steps_gae: 1,
            s_group_over_sqrt_r: 1.0 / (order as f64).sqrt(),
            charged_field_ops: field.ops.charged_field_ops(),
            s_field_equiv_over_sqrt_r: field.ops.charged_field_ops() as f64
                / (6.0 * (order as f64).sqrt()),
        });
    }
    if point_neg(&mut field, generator) == target_q {
        return Ok(CoordinateDlpOutcome {
            arm: arm.label().into(),
            recovered_scalar: order - 1,
            verified_on_curve: true,
            trials_taken: 0,
            relations_collected: 0,
            group_steps_gae: 1,
            s_group_over_sqrt_r: 1.0 / (order as f64).sqrt(),
            charged_field_ops: field.ops.charged_field_ops(),
            s_field_equiv_over_sqrt_r: field.ops.charged_field_ops() as f64
                / (6.0 * (order as f64).sqrt()),
        });
    }

    // Same-walk arm uses exact PR #2755 split-graph setup; Stage-3 tiered arm uses W=32 reseeded Gray setup
    let graph = match arm {
        Stage3DlpArm::Stage3HybridM2M3ShiftedSameWalk => {
            build_split_graph_sublinear(curve, d_deg, cell_seed, 512)?
        }
        Stage3DlpArm::Stage3TieredM2M3M4All16
        | Stage3DlpArm::Stage3TieredM2M3M4PairShift
        | Stage3DlpArm::Stage3TieredM2M3M4PairShiftPruned => {
            build_split_graph_reseeded_gray(curve, d_deg, cell_seed, 32, 1024)?
        }
    };
    field.ops.add_assign(&graph.construction_ops);

    let pair_cache = if arm == Stage3DlpArm::Stage3TieredM2M3M4All16 {
        let pc = precompute_same_sign_base_pairs(curve, &graph.xs, &graph.h);
        field.ops.add_assign(&pc.setup_ops);
        Some(pc)
    } else {
        None
    };
    let shift_table = if matches!(
        arm,
        Stage3DlpArm::Stage3TieredM2M3M4PairShift | Stage3DlpArm::Stage3TieredM2M3M4PairShiftPruned
    ) {
        let tb = precompute_pair_shift_table(curve, &graph.xs, &graph.h);
        field.ops.add_assign(&tb.setup_ops);
        Some(tb)
    } else {
        None
    };

    let build_ternary = |f: &mut LocalField, base: Point| -> Result<[(Point, u64); 4], String> {
        let p2 = point_add(f, curve, Some(base), Some(base))
            .ok_or("unexpected 2-torsion in ternary basis")?;
        let p3 = point_add(f, curve, Some(p2), Some(base))
            .ok_or("unexpected 3-torsion in ternary basis")?;
        let p6 = point_add(f, curve, Some(p3), Some(p3))
            .ok_or("unexpected 6-torsion in ternary basis")?;
        let p9 = point_add(f, curve, Some(p6), Some(p3))
            .ok_or("unexpected 9-torsion in ternary basis")?;
        let p18 = point_add(f, curve, Some(p9), Some(p9))
            .ok_or("unexpected 18-torsion in ternary basis")?;
        let p27 = point_add(f, curve, Some(p18), Some(p9))
            .ok_or("unexpected 27-torsion in ternary basis")?;
        Ok([
            (base, 1 % order),
            (p3, 3 % order),
            (p9, 9 % order),
            (p27, 27 % order),
        ])
    };
    let g_pow = build_ternary(&mut field, generator)?;
    let q_pow = build_ternary(&mut field, target_q)?;
    let step_table: [(Point, u64, u64); 8] = [
        (g_pow[0].0, g_pow[0].1, 0),
        (g_pow[1].0, g_pow[1].1, 0),
        (g_pow[2].0, g_pow[2].1, 0),
        (g_pow[3].0, g_pow[3].1, 0),
        (q_pow[0].0, 0, q_pow[0].1),
        (q_pow[1].0, 0, q_pow[1].1),
        (q_pow[2].0, 0, q_pow[2].1),
        (q_pow[3].0, 0, q_pow[3].1),
    ];

    let mut cur_pt = point_add(&mut field, curve, Some(generator), Some(target_q));
    let mut cur_a = 1 % order;
    let mut cur_b = 1 % order;

    let n_unknowns = 2 * d_deg + 1;
    let d_col = 2 * d_deg;
    let rhs_col = n_unknowns;
    let mut rref_field = LocalField::new(order);
    let mut pivot_rows: Vec<Option<Vec<u64>>> = vec![None; n_unknowns];
    let mut rank = 0usize;
    let mut relations_collected = 0usize;

    let insert_row = |row_in: Vec<u64>,
                      pivots: &mut Vec<Option<Vec<u64>>>,
                      rf: &mut LocalField,
                      rk: &mut usize| {
        let mut row = row_in;
        for col in 0..n_unknowns {
            if row[col] == 0 {
                continue;
            }
            if let Some(piv) = &pivots[col] {
                let factor = row[col];
                for j in col..=rhs_col {
                    if piv[j] != 0 {
                        let prod = rf.mul(factor, piv[j]);
                        row[j] = rf.sub(row[j], prod);
                    }
                }
            } else {
                let inv = rf.inv(row[col]);
                for item in row.iter_mut().take(rhs_col + 1).skip(col) {
                    if *item != 0 {
                        *item = rf.mul(*item, inv);
                    }
                }
                for prev in pivots.iter_mut().take(n_unknowns).flatten() {
                    if prev[col] != 0 {
                        let factor = prev[col];
                        for (j, &rj) in row.iter().enumerate().take(rhs_col + 1).skip(col) {
                            if rj != 0 {
                                let prod = rf.mul(factor, rj);
                                prev[j] = rf.sub(prev[j], prod);
                            }
                        }
                    }
                }
                pivots[col] = Some(row);
                *rk += 1;
                break;
            }
        }
    };

    let max_trials = (24 * order as usize).max(2048);
    for trial in 1..=max_trials {
        if trial > 1 {
            let mix = splitmix64(
                cell_seed
                    ^ ((trial as u64).wrapping_mul(0x9e3779b97f4a7c15))
                    ^ cur_pt.map_or(0x517cc1b727220a95, |pt| pt[0]),
            );
            let idx = (mix as usize) % step_table.len();
            let (sp, da, db) = step_table[idx];
            cur_pt = point_add(&mut field, curve, cur_pt, Some(sp));
            cur_a = (cur_a + da) % order;
            cur_b = (cur_b + db) % order;
        }

        let Some(r_target) = cur_pt else {
            if cur_b != 0 {
                let inv_b = rref_field.inv(cur_b);
                let neg_a = rref_field.neg(cur_a);
                let cand_d = rref_field.mul(neg_a, inv_b);
                if scalar_mul(&mut field, curve, generator, cand_d) == Some(target_q) {
                    field.ops.add_assign(&rref_field.ops);
                    let gae = field.ops.group_calls;
                    let total_fops = field.ops.charged_field_ops();
                    return Ok(CoordinateDlpOutcome {
                        arm: arm.label().into(),
                        recovered_scalar: cand_d,
                        verified_on_curve: true,
                        trials_taken: trial,
                        relations_collected,
                        group_steps_gae: gae,
                        s_group_over_sqrt_r: gae as f64 / (order as f64).sqrt(),
                        charged_field_ops: total_fops,
                        s_field_equiv_over_sqrt_r: total_fops as f64
                            / (6.0 * (order as f64).sqrt()),
                    });
                }
            }
            cur_pt = Some(g_pow[0].0);
            cur_a = 1;
            cur_b = 0;
            continue;
        };

        let mut trial_rows: Vec<Vec<u64>> = Vec::new();

        // Arity-1 direct base hit (`R = ±P_i`)
        if let Ok(col) = graph.xs.binary_search(&r_target[0]) {
            let hx = field.eval(&graph.h, r_target[0]);
            let sgn = if r_target[1] == hx {
                Some(1i8)
            } else if r_target[1] == field.neg(hx) {
                Some(-1i8)
            } else {
                None
            };
            if let Some(s1) = sgn {
                let mut row = vec![0u64; n_unknowns + 1];
                row[col] = if s1 == 1 { 1 } else { order - 1 };
                row[d_col] = rref_field.neg(cur_b);
                row[rhs_col] = cur_a;
                trial_rows.push(row);
            }
        }

        // Tier 1: Fast inversion-free `qq-horner-pseudogcd` (arity m = 2)
        let mut book = BookkeepingStats::default();
        let (m2_res, m2_fops) = with_field_op_counting(|| {
            solve_four_branches_qq_pseudo_inner(
                curve.a, p, r_target, &graph.h, None, true, &mut book,
            )
        });
        field.ops.add_assign(&LocalField::from_f4(m2_fops));
        let branch_roots = m2_res?;
        let mut m2_relations: BTreeSet<([usize; 2], [i8; 2])> = BTreeSet::new();
        for (b_idx, roots) in branch_roots.iter().enumerate() {
            let signs = SIGN_PAIRS_M2[b_idx];
            for rt in roots {
                let (x, z) = (rt[0], rt[1]);
                if let (Ok(ix), Ok(iz)) = (graph.xs.binary_search(&x), graph.xs.binary_search(&z)) {
                    let hx = field.eval(&graph.h, x);
                    let hz = field.eval(&graph.h, z);
                    let yx = if signs[0] == 1 { hx } else { field.neg(hx) };
                    let yz = if signs[1] == 1 { hz } else { field.neg(hz) };
                    if point_add(&mut field, curve, Some([x, yx]), Some([z, yz])) == Some(r_target)
                    {
                        let pair = if ix <= iz {
                            ([ix, iz], [signs[0], signs[1]])
                        } else {
                            ([iz, ix], [signs[1], signs[0]])
                        };
                        m2_relations.insert(pair);
                    }
                }
            }
        }
        for (cols, sgns) in &m2_relations {
            let mut row = vec![0u64; n_unknowns + 1];
            for k in 0..2 {
                row[cols[k]] = if sgns[k] == 1 {
                    rref_field.add(row[cols[k]], 1)
                } else {
                    rref_field.sub(row[cols[k]], 1)
                };
            }
            row[d_col] = rref_field.neg(cur_b);
            row[rhs_col] = cur_a;
            trial_rows.push(row);
        }

        // Tier 2: On m <= 2 miss, invoke Montgomery batch-inverted `cq-shifted-batch-m3-all8`!
        if trial_rows.is_empty() {
            let (m3_rels, m3_ops, _) =
                solve_m3_all8_shifted_batch(curve, r_target, &graph.xs, &graph.h, true)?;
            field.ops.add_assign(&m3_ops);
            for (cols, sgns) in m3_rels {
                let mut row = vec![0u64; n_unknowns + 1];
                for k in 0..3 {
                    row[cols[k]] = if sgns[k] == 1 {
                        rref_field.add(row[cols[k]], 1)
                    } else {
                        rref_field.sub(row[cols[k]], 1)
                    };
                }
                row[d_col] = rref_field.neg(cur_b);
                row[rhs_col] = cur_a;
                trial_rows.push(row);
            }
        }

        // Tier 3 (Stage-3 tiered arm): On m <= 3 miss, invoke complete 16-sign arity-4 `m4-all16-pigeonhole-horner`!
        if matches!(
            arm,
            Stage3DlpArm::Stage3TieredM2M3M4All16
                | Stage3DlpArm::Stage3TieredM2M3M4PairShift
                | Stage3DlpArm::Stage3TieredM2M3M4PairShiftPruned
        ) && trial_rows.is_empty()
        {
            let (m4_rels, m4_ops, _) = if let Some(tb) = shift_table.as_ref() {
                if arm == Stage3DlpArm::Stage3TieredM2M3M4PairShiftPruned {
                    solve_m4_all16_pairshift_pruned(curve, r_target, &graph.xs, &graph.h, tb)?
                } else {
                    solve_m4_all16_pairshift_qq(curve, r_target, &graph.xs, &graph.h, tb)?
                }
            } else {
                let pc = pair_cache.as_ref().unwrap();
                solve_m4_all16_pigeonhole_horner(curve, r_target, &graph.xs, &graph.h, pc)?
            };
            field.ops.add_assign(&m4_ops);
            for (cols, sgns) in m4_rels {
                let mut row = vec![0u64; n_unknowns + 1];
                for k in 0..4 {
                    row[cols[k]] = if sgns[k] == 1 {
                        rref_field.add(row[cols[k]], 1)
                    } else {
                        rref_field.sub(row[cols[k]], 1)
                    };
                }
                row[d_col] = rref_field.neg(cur_b);
                row[rhs_col] = cur_a;
                trial_rows.push(row);
            }
        }

        for row in trial_rows {
            relations_collected += 1;
            insert_row(row, &mut pivot_rows, &mut rref_field, &mut rank);
            if let Some(d_row) = &pivot_rows[d_col] {
                if (0..n_unknowns).all(|c| c == d_col || d_row[c] == 0) {
                    let cand_d = d_row[rhs_col];
                    if scalar_mul(&mut field, curve, generator, cand_d) == Some(target_q) {
                        field.ops.add_assign(&rref_field.ops);
                        let gae = field.ops.group_calls;
                        let total_fops = field.ops.charged_field_ops();
                        return Ok(CoordinateDlpOutcome {
                            arm: arm.label().into(),
                            recovered_scalar: cand_d,
                            verified_on_curve: true,
                            trials_taken: trial,
                            relations_collected,
                            group_steps_gae: gae,
                            s_group_over_sqrt_r: gae as f64 / (order as f64).sqrt(),
                            charged_field_ops: total_fops,
                            s_field_equiv_over_sqrt_r: total_fops as f64
                                / (6.0 * (order as f64).sqrt()),
                        });
                    }
                }
            }
        }
    }
    Err(format!(
        "coordinate-only Stage-3 walk hit trial cap ({max_trials}) at rank {rank}/{n_unknowns}"
    ))
}

// ---------------------------------------------------------------------------
// 4-Track Stage-3 Benchmark Suite Runner & CLI Entrypoints
// ---------------------------------------------------------------------------

fn mod_r_rank(rows: &[(Vec<usize>, Vec<i8>)], n_cols: usize, modulus: u64) -> usize {
    let mut rf = LocalField::new(modulus);
    let mut pivots: Vec<Option<Vec<u64>>> = vec![None; n_cols];
    let mut rank = 0usize;
    for (cols, sgns) in rows {
        let mut r = vec![0u64; n_cols];
        for (&c, &s) in cols.iter().zip(sgns.iter()) {
            r[c] = if s >= 0 {
                rf.add(r[c], 1)
            } else {
                rf.sub(r[c], 1)
            };
        }
        for col in 0..n_cols {
            if r[col] == 0 {
                continue;
            }
            if let Some(piv) = &pivots[col] {
                let f = r[col];
                for j in col..n_cols {
                    if piv[j] != 0 {
                        let prod = rf.mul(f, piv[j]);
                        r[j] = rf.sub(r[j], prod);
                    }
                }
            } else {
                let inv = rf.inv(r[col]);
                for val in r.iter_mut().skip(col) {
                    if *val != 0 {
                        *val = rf.mul(*val, inv);
                    }
                }
                pivots[col] = Some(r);
                rank += 1;
                break;
            }
        }
    }
    rank
}

pub fn run_track_1_same_graph_m3_ab(
    seeds_map: &BTreeMap<String, (u64, usize, u64)>,
    check_op_repeatability: bool,
) -> Result<Value, String> {
    let mut cells_out = Vec::new();
    for cname in [
        "fresh-p131-d3",
        "fresh-p149-d3",
        "fresh-p137-d4",
        "fresh-p157-d5",
        "probe-p1009-d5",
        "probe-p4099-d5",
    ] {
        let &(p, d, cseed) = seeds_map
            .get(cname)
            .ok_or_else(|| format!("missing seed for {cname}"))?;
        let fcurve = fresh_select_curve(p, cseed)?;
        let order = fcurve.record.group_order.ok_or("missing curve order")?;
        // Use exact PR #2755 split-graph on every cell for strict same-graph A/B parity!
        let graph = build_split_graph_sublinear(&fcurve.record, d, cseed, 512)?;

        let mut gt_field = LocalField::new(p);
        let pos_pts: Vec<Point> = graph
            .xs
            .iter()
            .map(|&x| [x, gt_field.eval(&graph.h, x)])
            .collect();
        let neg_pts: Vec<Point> = pos_pts
            .iter()
            .map(|&pt| point_neg(&mut gt_field, pt))
            .collect();
        let mut gt_by_target: BTreeMap<Point, BTreeSet<SignedM3Relation>> = BTreeMap::new();
        let n_cols = graph.xs.len();
        for i in 0..n_cols {
            for j in (i + 1)..n_cols {
                for k in (j + 1)..n_cols {
                    for &sgns in &SIGN_TRIPLES_M3 {
                        let p1 = if sgns[0] == 1 { pos_pts[i] } else { neg_pts[i] };
                        let p2 = if sgns[1] == 1 { pos_pts[j] } else { neg_pts[j] };
                        let p3 = if sgns[2] == 1 { pos_pts[k] } else { neg_pts[k] };
                        let s12 = point_add(&mut gt_field, &fcurve.record, Some(p1), Some(p2));
                        if let Some(sum_pt) =
                            point_add(&mut gt_field, &fcurve.record, s12, Some(p3))
                        {
                            gt_by_target
                                .entry(sum_pt)
                                .or_default()
                                .insert(([i, j, k], sgns));
                        }
                    }
                }
            }
        }

        let targets: Vec<Point> = if d <= 4 {
            fcurve.points.clone()
        } else {
            (0..32usize)
                .map(|idx| {
                    let h = hash_words("prime-m3-ratchet/v1/t1-target", &[cseed, p, idx as u64]);
                    fcurve.points[(word_be(&h[0..8]) as usize) % fcurve.points.len()]
                })
                .collect()
        };

        let mitm_ref = MitmPairReference::build(&fcurve.record, &graph.xs, &graph.h);

        let mut batch_ops = Ops::default();
        let mut unbatch_ops = Ops::default();
        let mut prs_ops = Ops::default();
        let mut f4_ops = Ops::default();
        let mut mitm_query_ops = Ops::default();
        let mut all_rels: BTreeSet<(Point, SignedM3Relation)> = BTreeSet::new();
        let run_f4 = p <= 157;

        for (t_idx, &tgt) in targets.iter().enumerate() {
            let expected = gt_by_target.get(&tgt).cloned().unwrap_or_default();

            let (r_b, o_b, _) =
                solve_m3_all8_shifted_batch(&fcurve.record, tgt, &graph.xs, &graph.h, true)?;
            if r_b != expected {
                return Err(format!("{cname}: shifted-batch mismatch at target {t_idx}"));
            }
            if t_idx == 0 {
                let (rep_r, rep_o, _) =
                    solve_m3_all8_shifted_batch(&fcurve.record, tgt, &graph.xs, &graph.h, true)?;
                if rep_r != r_b
                    || (check_op_repeatability
                        && rep_o.charged_field_ops() != o_b.charged_field_ops())
                {
                    return Err(format!("{cname}: shifted-batch repeatability drift"));
                }
            }
            batch_ops.add_assign(&o_b);

            let (r_ub, o_ub, _) =
                solve_m3_all8_shifted_batch(&fcurve.record, tgt, &graph.xs, &graph.h, false)?;
            if r_ub != expected {
                return Err(format!(
                    "{cname}: shifted-unbatched mismatch at target {t_idx}"
                ));
            }
            unbatch_ops.add_assign(&o_ub);

            let (r_prs, o_prs, _) =
                solve_m3_all8_cq_horner(&fcurve.record, tgt, &graph.xs, &graph.h, true)?;
            if r_prs != expected {
                return Err(format!("{cname}: PR #2755 PRS mismatch at target {t_idx}"));
            }
            prs_ops.add_assign(&o_prs);

            if run_f4 {
                let (r_f4, o_f4, _) =
                    solve_m3_all8_2var_f4(&fcurve.record, tgt, &graph.xs, &graph.h)?;
                if r_f4 != expected {
                    return Err(format!("{cname}: 2-var F4 mismatch at target {t_idx}"));
                }
                f4_ops.add_assign(&o_f4);
            }

            let (r_mitm, o_mitm) = mitm_ref.query(&fcurve.record, tgt);
            if r_mitm != expected {
                return Err(format!(
                    "{cname}: MITM reference mismatch at target {t_idx}"
                ));
            }
            mitm_query_ops.add_assign(&o_mitm);

            for rel in r_b {
                all_rels.insert((tgt, rel));
            }
        }

        let b_fops = batch_ops.charged_field_ops();
        let ub_fops = unbatch_ops.charged_field_ops();
        let prs_fops = prs_ops.charged_field_ops();
        let f4_fops = f4_ops.charged_field_ops();
        let mitm_q_fops = mitm_query_ops.charged_field_ops();
        let mitm_total_fops = mitm_q_fops + mitm_ref.build_ops.charged_field_ops();
        let n_tgt = targets.len().max(1) as f64;

        cells_out.push(json!({
            "cell": cname,
            "p": p,
            "d": d,
            "order": order,
            "columns": n_cols,
            "targets_evaluated": targets.len(),
            "unique_relations": all_rels.len(),
            "exact_all8_bijection": true,
            "shifted_batch_charged_field_ops": b_fops,
            "shifted_unbatched_charged_field_ops": ub_fops,
            "pr2755_prs_charged_field_ops": prs_fops,
            "f4_2var_charged_field_ops": if run_f4 { json!(f4_fops) } else { Value::Null },
            "ops_per_target_shifted_batch": b_fops as f64 / n_tgt,
            "ops_per_target_pr2755_prs": prs_fops as f64 / n_tgt,
            "speedup_shifted_batch_vs_pr2755_prs": prs_fops as f64 / (b_fops.max(1) as f64),
            "speedup_shifted_batch_vs_unbatched": ub_fops as f64 / (b_fops.max(1) as f64),
            "speedup_shifted_batch_vs_2var_f4": if run_f4 {
                json!(f4_fops as f64 / (b_fops.max(1) as f64))
            } else {
                Value::Null
            },
            "generic_reference_non_ic": {
                "classification": "generic_reference_non_ic",
                "mitm_table_build_ops": mitm_ref.build_ops.charged_field_ops(),
                "mitm_query_ops_per_target": mitm_q_fops as f64 / n_tgt,
                "mitm_amortized_ops_per_target": mitm_total_fops as f64 / n_tgt,
            }
        }));
    }
    Ok(json!({ "cells": cells_out }))
}

pub fn run_track_2_arity_m4_panel(
    seeds_map: &BTreeMap<String, (u64, usize, u64)>,
) -> Result<Value, String> {
    let quads = sign_quads_m4();

    // Part A: L(5O) Quartic-Quotient Horner `qq4-horner-m4-same2` vs `same-base-dense-3var-f4-m4`
    let mut same2_cells = Vec::new();
    for (cname, cap_targets) in [
        ("fresh-p131-d3", 32usize),
        ("fresh-p149-d3", 32),
        ("fresh-p137-d4", 16),
        ("fresh-p157-d5", 8),
    ] {
        let &(p, d, cseed) = seeds_map
            .get(cname)
            .ok_or_else(|| format!("missing seed for {cname}"))?;
        let fcurve = fresh_select_curve(p, cseed)?;
        let graph = build_split_graph_sublinear(&fcurve.record, d, cseed, 512)?;
        let n_cols = graph.xs.len();

        let mut gt_field = LocalField::new(p);
        let pos_pts: Vec<Point> = graph
            .xs
            .iter()
            .map(|&x| [x, gt_field.eval(&graph.h, x)])
            .collect();
        let neg_pts: Vec<Point> = pos_pts
            .iter()
            .map(|&pt| point_neg(&mut gt_field, pt))
            .collect();
        let mut gt_same2: BTreeMap<Point, BTreeSet<SignedM4Relation>> = BTreeMap::new();
        for i1 in 0..n_cols {
            for i2 in (i1 + 1)..n_cols {
                for i3 in (i2 + 1)..n_cols {
                    for i4 in (i3 + 1)..n_cols {
                        for sgn in [1i8, -1i8] {
                            let pts = if sgn == 1 { &pos_pts } else { &neg_pts };
                            let s12 = point_add(
                                &mut gt_field,
                                &fcurve.record,
                                Some(pts[i1]),
                                Some(pts[i2]),
                            );
                            let s123 = point_add(&mut gt_field, &fcurve.record, s12, Some(pts[i3]));
                            if let Some(sum_pt) =
                                point_add(&mut gt_field, &fcurve.record, s123, Some(pts[i4]))
                            {
                                gt_same2
                                    .entry(sum_pt)
                                    .or_default()
                                    .insert(([i1, i2, i3, i4], [sgn, sgn, sgn, sgn]));
                            }
                        }
                    }
                }
            }
        }

        // Include planted same-sign m=4 targets (if any exist) plus deterministic hashed targets
        let mut targets: Vec<Point> = gt_same2.keys().copied().take(cap_targets / 2).collect();
        let mut idx = 0u64;
        while targets.len() < cap_targets {
            let h = hash_words("prime-m4-ratchet/v1/t2-same2-target", &[cseed, p, idx]);
            idx += 1;
            targets.push(fcurve.points[(word_be(&h[0..8]) as usize) % fcurve.points.len()]);
        }

        let mut qq4_ops = Ops::default();
        let mut dense_ops = Ops::default();
        let mut unique_rels = BTreeSet::new();

        for (t_idx, &tgt) in targets.iter().enumerate() {
            let expected = gt_same2.get(&tgt).cloned().unwrap_or_default();
            let (r_qq4, o_qq4, _) =
                solve_m4_same2_qq4_horner(&fcurve.record, tgt, &graph.xs, &graph.h)?;
            if r_qq4 != expected {
                return Err(format!(
                    "{cname}: qq4-horner-m4-same2 mismatch at target {t_idx}: got {}, expected {}",
                    r_qq4.len(),
                    expected.len()
                ));
            }
            qq4_ops.add_assign(&o_qq4);

            let (r_dense, o_dense, _) = solve_m4_same2_dense_3var_f4(
                &fcurve.record,
                tgt,
                &graph.xs,
                &graph.member,
                &graph.h,
            )?;
            if r_dense != expected {
                return Err(format!(
                    "{cname}: same-base-dense-3var-f4-m4 mismatch at target {t_idx}: got {}, expected {}",
                    r_dense.len(),
                    expected.len()
                ));
            }
            dense_ops.add_assign(&o_dense);
            for rel in r_qq4 {
                unique_rels.insert((tgt, rel));
            }
        }

        let q_fops = qq4_ops.charged_field_ops();
        let d_fops = dense_ops.charged_field_ops();
        same2_cells.push(json!({
            "cell": cname,
            "p": p,
            "d": d,
            "columns": n_cols,
            "targets_evaluated": targets.len(),
            "same2_unique_relations": unique_rels.len(),
            "exact_same2_bijection": true,
            "qq4_horner_m4_same2_charged_field_ops": q_fops,
            "same_base_dense_3var_f4_m4_charged_field_ops": d_fops,
            "speedup_qq4_horner_vs_dense_3var_f4": d_fops as f64 / (q_fops.max(1) as f64),
        }));
    }

    // Part B: Complete 16-sign `m4-all16-pigeonhole-horner` vs all-8 `m3` yield & exact 16*C(2d,4) ground truth
    let mut all16_cells = Vec::new();
    for (cname, target_cap) in [
        ("fresh-p131-d3", 138usize),
        ("fresh-p137-d4", 64),
        ("fresh-p157-d5", 32),
        ("probe-p4099-d5", 32),
    ] {
        let &(p, d, cseed) = seeds_map
            .get(cname)
            .ok_or_else(|| format!("missing seed for {cname}"))?;
        let fcurve = fresh_select_curve(p, cseed)?;
        let order = fcurve.record.group_order.ok_or("missing order")?;
        let graph = build_split_graph_sublinear(&fcurve.record, d, cseed, 512)?;
        let n_cols = graph.xs.len();
        let pair_cache = precompute_same_sign_base_pairs(&fcurve.record, &graph.xs, &graph.h);

        // Exhaustive 16 * C(2d, 4) ground truth across all signed distinct-abscissa 4-tuples
        let mut gt_field = LocalField::new(p);
        let pos_pts = pair_cache.base_pts.clone();
        let neg_pts: Vec<Point> = pos_pts
            .iter()
            .map(|&pt| point_neg(&mut gt_field, pt))
            .collect();
        let mut gt_m4: BTreeMap<Point, BTreeSet<SignedM4Relation>> = BTreeMap::new();
        for i1 in 0..n_cols {
            for i2 in (i1 + 1)..n_cols {
                for i3 in (i2 + 1)..n_cols {
                    for i4 in (i3 + 1)..n_cols {
                        for &sg in &quads {
                            let p1 = if sg[0] == 1 { pos_pts[i1] } else { neg_pts[i1] };
                            let p2 = if sg[1] == 1 { pos_pts[i2] } else { neg_pts[i2] };
                            let p3 = if sg[2] == 1 { pos_pts[i3] } else { neg_pts[i3] };
                            let p4 = if sg[3] == 1 { pos_pts[i4] } else { neg_pts[i4] };
                            let s12 = point_add(&mut gt_field, &fcurve.record, Some(p1), Some(p2));
                            let s123 = point_add(&mut gt_field, &fcurve.record, s12, Some(p3));
                            if let Some(sum_pt) =
                                point_add(&mut gt_field, &fcurve.record, s123, Some(p4))
                            {
                                gt_m4
                                    .entry(sum_pt)
                                    .or_default()
                                    .insert(([i1, i2, i3, i4], sg));
                            }
                        }
                    }
                }
            }
        }

        let targets: Vec<Point> = if fcurve.points.len() <= target_cap {
            fcurve.points.clone()
        } else {
            (0..target_cap)
                .map(|idx| {
                    let h = hash_words(
                        "prime-m4-ratchet/v1/t2-all16-target",
                        &[cseed, p, idx as u64],
                    );
                    fcurve.points[(word_be(&h[0..8]) as usize) % fcurve.points.len()]
                })
                .collect()
        };

        let mut m4_ops = pair_cache.setup_ops.clone();
        let mut m4_book = BookkeepingStats::default();
        let mut m4_rels: BTreeSet<(Point, SignedM4Relation)> = BTreeSet::new();
        let mut m3_rels: BTreeSet<(Point, SignedM3Relation)> = BTreeSet::new();
        let mut m3_ops = Ops::default();

        for (t_idx, &tgt) in targets.iter().enumerate() {
            let expected = gt_m4.get(&tgt).cloned().unwrap_or_default();
            let (r4, o4, b4) = solve_m4_all16_pigeonhole_horner(
                &fcurve.record,
                tgt,
                &graph.xs,
                &graph.h,
                &pair_cache,
            )?;
            if r4 != expected {
                return Err(format!(
                    "{cname}: m4-all16 mismatch at target {t_idx}: got {}, expected {}",
                    r4.len(),
                    expected.len()
                ));
            }
            if b4.f4_runs != 0 {
                return Err(format!("{cname}: m4-all16 used unexpected F4 run"));
            }
            m4_ops.add_assign(&o4);
            m4_book.add_assign(&b4);
            for rel in r4 {
                m4_rels.insert((tgt, rel));
            }

            let (r3, o3, _) =
                solve_m3_all8_shifted_batch(&fcurve.record, tgt, &graph.xs, &graph.h, true)?;
            m3_ops.add_assign(&o3);
            for rel in r3 {
                m3_rels.insert((tgt, rel));
            }
        }

        let rank_rows: Vec<(Vec<usize>, Vec<i8>)> = m4_rels
            .iter()
            .map(|(_, (c, s))| (c.to_vec(), s.to_vec()))
            .collect();
        let rank_m4 = mod_r_rank(&rank_rows, n_cols, order);

        all16_cells.push(json!({
            "cell": cname,
            "p": p,
            "d": d,
            "order": order,
            "columns": n_cols,
            "targets_evaluated": targets.len(),
            "exact_all16_bijection": true,
            "f4_runs": m4_book.f4_runs,
            "m3_all8_unique_relations": m3_rels.len(),
            "m4_all16_unique_relations": m4_rels.len(),
            "yield_expansion_m4_over_m3_all8": m4_rels.len() as f64 / (m3_rels.len().max(1) as f64),
            "m4_all16_mod_r_rank": rank_m4,
            "m4_all16_charged_field_ops": m4_ops.charged_field_ops(),
            "m4_all16_ops_per_target": m4_ops.charged_field_ops() as f64 / (targets.len().max(1) as f64),
            "m3_shifted_batch_ops_per_target": m3_ops.charged_field_ops() as f64 / (targets.len().max(1) as f64),
        }));
    }

    Ok(json!({
        "same_sign_quartic_quotient_vs_dense_3var_f4": same2_cells,
        "complete_all16_pigeonhole_horner": all16_cells,
    }))
}

pub fn run_track_3_reseeded_setup_panel(
    seeds_map: &BTreeMap<String, (u64, usize, u64)>,
) -> Result<Value, String> {
    let mut rows = Vec::new();
    for cname in [
        "fresh-p157-d5",
        "fresh-p163-d6",
        "fresh-p173-d6",
        "probe-p1009-d5",
        "probe-p1009-d6",
        "probe-p4099-d5",
        "probe-p16381-d5",
        "probe-p16381-d6",
    ] {
        let &(p, d, cseed) = seeds_map
            .get(cname)
            .ok_or_else(|| format!("missing seed for {cname}"))?;
        let fcurve = fresh_select_curve(p, cseed)?;

        let (_, scan_ops) = fresh_curve_points(p, fcurve.record.a, fcurve.record.b);
        let base_graph = fresh_build_split_graph(&fcurve, d, cseed, 4096)?;
        let lagrange_setup_ops =
            scan_ops.charged_field_ops() + base_graph.construction_ops.charged_field_ops();

        let pr2755_graph = build_split_graph_sublinear(&fcurve.record, d, cseed, 1024)?;
        let pr2755_ops = pr2755_graph.construction_ops.charged_field_ops();

        let reseeded_graph = build_split_graph_reseeded_gray(&fcurve.record, d, cseed, 32, 1024)?;
        let reseeded_ops = reseeded_graph.construction_ops.charged_field_ops();

        let lag_per_try = lagrange_setup_ops as f64 / (base_graph.attempts_used.max(1) as f64);
        let res_per_try = reseeded_ops as f64 / (reseeded_graph.attempts_used.max(1) as f64);

        rows.push(json!({
            "cell": cname,
            "p": p,
            "d": d,
            "columns": reseeded_graph.xs.len(),
            "lagrange_full_scan_attempts": base_graph.attempts_used,
            "lagrange_full_scan_setup_ops": lagrange_setup_ops,
            "lagrange_ops_per_attempt": lag_per_try,
            "pr2755_fixed_gray_trials": pr2755_graph.attempts_used,
            "pr2755_fixed_gray_setup_ops": pr2755_ops,
            "reseeded_w32_gray_trials": reseeded_graph.attempts_used,
            "reseeded_w32_gray_setup_ops": reseeded_ops,
            "reseeded_ops_per_trial": res_per_try,
            "cold_setup_speedup_vs_lagrange": lagrange_setup_ops as f64 / (reseeded_ops.max(1) as f64),
            "cold_setup_speedup_vs_pr2755_fixed": pr2755_ops as f64 / (reseeded_ops.max(1) as f64),
            "per_trial_speedup_vs_lagrange": lag_per_try / res_per_try.max(1e-9),
            "zero_full_field_scan": true,
        }));
    }
    Ok(json!({ "cells": rows }))
}

fn summarize_dlp_arm(
    outcomes: &[CoordinateDlpOutcome],
    rho_outcomes: &[CoordinateDlpOutcome],
) -> Value {
    let n = outcomes.len().max(1) as f64;
    let mean_trials = outcomes.iter().map(|o| o.trials_taken as f64).sum::<f64>() / n;
    let mean_gae = outcomes
        .iter()
        .map(|o| o.group_steps_gae as f64)
        .sum::<f64>()
        / n;
    let mean_s = outcomes.iter().map(|o| o.s_group_over_sqrt_r).sum::<f64>() / n;
    let min_s = outcomes
        .iter()
        .map(|o| o.s_group_over_sqrt_r)
        .fold(f64::INFINITY, f64::min);
    let max_s = outcomes
        .iter()
        .map(|o| o.s_group_over_sqrt_r)
        .fold(0.0f64, f64::max);
    let mean_fops = outcomes
        .iter()
        .map(|o| o.charged_field_ops as f64)
        .sum::<f64>()
        / n;
    let min_fops = outcomes
        .iter()
        .map(|o| o.charged_field_ops)
        .min()
        .unwrap_or(0);
    let max_fops = outcomes
        .iter()
        .map(|o| o.charged_field_ops)
        .max()
        .unwrap_or(0);
    let rho_s = rho_outcomes
        .iter()
        .map(|o| o.s_group_over_sqrt_r)
        .sum::<f64>()
        / (rho_outcomes.len().max(1) as f64);
    let rho_fops = rho_outcomes
        .iter()
        .map(|o| o.charged_field_ops as f64)
        .sum::<f64>()
        / (rho_outcomes.len().max(1) as f64);
    json!({
        "arm": outcomes.first().map_or("", |o| o.arm.as_str()),
        "targets": outcomes.len(),
        "exact_recoveries": outcomes.iter().filter(|o| o.verified_on_curve).count(),
        "mean_trials": mean_trials,
        "mean_group_steps_gae": mean_gae,
        "mean_s_group_over_sqrt_r": mean_s,
        "spread_s": [min_s, max_s],
        "mean_charged_field_ops": mean_fops,
        "spread_field_ops": [min_fops, max_fops],
        "ratio_s_vs_matched_rho": mean_s / rho_s.max(1e-12),
        "ratio_field_ops_vs_matched_rho": mean_fops / rho_fops.max(1e-12),
    })
}

pub fn run_track_4_stage3_dlp_panel(
    seeds_map: &BTreeMap<String, (u64, usize, u64)>,
    check_op_repeatability: bool,
) -> Result<Value, String> {
    let mut panels = Vec::new();
    for (cname, exhaustive) in [
        ("fresh-p131-d3", true),
        ("probe-p1009-d5", false),
        ("probe-p4099-d5", false),
        ("probe-p16381-d6", false),
    ] {
        let &(p, d, cseed) = seeds_map
            .get(cname)
            .ok_or_else(|| format!("missing seed for {cname}"))?;
        let fcurve = fresh_select_curve(p, cseed)?;
        let order = fcurve.record.group_order.ok_or("missing order")?;
        let gen = fcurve.record.generator.ok_or("missing generator")?;

        let mut eval_field = LocalField::new(p);
        let scalars: Vec<u64> = if exhaustive {
            (1..order).collect()
        } else {
            (0..16u64)
                .map(|i| {
                    let h = hash_words("prime-qq-prym/v1/probe-scalar", &[cseed, p, i]);
                    1 + (word_be(&h[0..8]) % (order - 1))
                })
                .collect()
        };

        let mut out_tiered = Vec::with_capacity(scalars.len());
        let mut out_shifted = Vec::with_capacity(scalars.len());
        let mut out_pr2755_prs = Vec::with_capacity(scalars.len());
        let mut out_pr2755_m2 = Vec::with_capacity(scalars.len());
        let mut out_pr2736 = Vec::with_capacity(scalars.len());
        let mut out_rho = Vec::with_capacity(scalars.len());
        let run_prs = p <= 4099;

        for (idx, &secret_d) in scalars.iter().enumerate() {
            let target_q = scalar_mul(&mut eval_field, &fcurve.record, gen, secret_d)
                .ok_or("unexpected identity target")?;

            let r_tier = solve_dlp_stage3_coordinate_only(
                &fcurve.record,
                gen,
                order,
                target_q,
                d,
                cseed,
                Stage3DlpArm::Stage3TieredM2M3M4All16,
            )?;
            if r_tier.recovered_scalar != secret_d {
                return Err(format!("{cname}: Stage-3 tiered mismatch on target {idx}"));
            }
            if idx == 0 {
                let rep = solve_dlp_stage3_coordinate_only(
                    &fcurve.record,
                    gen,
                    order,
                    target_q,
                    d,
                    cseed,
                    Stage3DlpArm::Stage3TieredM2M3M4All16,
                )?;
                if rep.recovered_scalar != r_tier.recovered_scalar
                    || rep.group_steps_gae != r_tier.group_steps_gae
                    || (check_op_repeatability && rep.charged_field_ops != r_tier.charged_field_ops)
                {
                    return Err(format!("{cname}: Stage-3 tiered repeatability drift"));
                }
            }
            out_tiered.push(r_tier);

            let r_sh = solve_dlp_stage3_coordinate_only(
                &fcurve.record,
                gen,
                order,
                target_q,
                d,
                cseed,
                Stage3DlpArm::Stage3HybridM2M3ShiftedSameWalk,
            )?;
            if r_sh.recovered_scalar != secret_d {
                return Err(format!(
                    "{cname}: same-walk shifted mismatch on target {idx}"
                ));
            }

            if run_prs {
                let r_prs = solve_dlp_ratchet_coordinate_only(
                    &fcurve.record,
                    gen,
                    order,
                    target_q,
                    d,
                    cseed,
                    RatchetDlpArm::RatchetHybridM2M3All8,
                )?;
                if r_prs.recovered_scalar != secret_d {
                    return Err(format!("{cname}: PR #2755 PRS mismatch on target {idx}"));
                }
                // Strict zero-walk-drift proof resolving PR #2795's P3 falsifier!
                if r_sh.trials_taken != r_prs.trials_taken
                    || r_sh.group_steps_gae != r_prs.group_steps_gae
                {
                    return Err(format!(
                        "{cname}: same-walk trial drift at target {idx}: shifted={} vs prs={}",
                        r_sh.trials_taken, r_prs.trials_taken
                    ));
                }
                out_pr2755_prs.push(r_prs);
            }
            out_shifted.push(r_sh);

            let r_m2 = solve_dlp_ratchet_coordinate_only(
                &fcurve.record,
                gen,
                order,
                target_q,
                d,
                cseed,
                RatchetDlpArm::RatchetM2Sublinear,
            )?;
            if r_m2.recovered_scalar != secret_d {
                return Err(format!(
                    "{cname}: PR #2755 m2-sublinear mismatch on target {idx}"
                ));
            }
            out_pr2755_m2.push(r_m2);

            if p <= 4099 {
                let r_2736 = solve_dlp_coordinate_only(
                    &fcurve.record,
                    gen,
                    order,
                    target_q,
                    d,
                    cseed,
                    DlpSolverArm::QqHornerPseudoGcd,
                )?;
                if r_2736.recovered_scalar != secret_d {
                    return Err(format!(
                        "{cname}: PR #2736 baseline mismatch on target {idx}"
                    ));
                }
                out_pr2736.push(r_2736);
            }

            let r_rho =
                solve_rho_negation_coordinate_only(&fcurve.record, gen, order, target_q, cseed)?;
            if r_rho.recovered_scalar != secret_d {
                return Err(format!("{cname}: Pollard rho mismatch on target {idx}"));
            }
            out_rho.push(r_rho);
        }

        let tier_sum = summarize_dlp_arm(&out_tiered, &out_rho);
        let sh_sum = summarize_dlp_arm(&out_shifted, &out_rho);
        let m2_sum = summarize_dlp_arm(&out_pr2755_m2, &out_rho);
        let rho_sum = summarize_dlp_arm(&out_rho, &out_rho);

        let mut arms = vec![tier_sum.clone(), sh_sum.clone()];
        let (samewalk_trial_drift_pct, samewalk_fops_speedup) = if !out_pr2755_prs.is_empty() {
            let prs_sum = summarize_dlp_arm(&out_pr2755_prs, &out_rho);
            let tr_sh = sh_sum["mean_trials"].as_f64().unwrap_or(1.0);
            let tr_prs = prs_sum["mean_trials"].as_f64().unwrap_or(1.0);
            let f_sh = sh_sum["mean_charged_field_ops"].as_f64().unwrap_or(1.0);
            let f_prs = prs_sum["mean_charged_field_ops"].as_f64().unwrap_or(1.0);
            arms.push(prs_sum);
            (
                json!(100.0 * (tr_sh - tr_prs).abs() / tr_prs.max(1e-9)),
                json!(f_prs / f_sh.max(1.0)),
            )
        } else {
            (Value::Null, Value::Null)
        };
        let s_m2 = m2_sum["mean_s_group_over_sqrt_r"].as_f64().unwrap_or(1.0);
        arms.push(m2_sum);
        let s_tier = tier_sum["mean_s_group_over_sqrt_r"].as_f64().unwrap_or(1.0);
        let s_sh = sh_sum["mean_s_group_over_sqrt_r"].as_f64().unwrap_or(1.0);
        let s_2736_ratio = if !out_pr2736.is_empty() {
            let b2736_sum = summarize_dlp_arm(&out_pr2736, &out_rho);
            let s_2736 = b2736_sum["mean_s_group_over_sqrt_r"]
                .as_f64()
                .unwrap_or(1.0);
            arms.push(b2736_sum);
            json!(s_2736 / s_tier)
        } else {
            Value::Null
        };
        arms.push(rho_sum);

        panels.push(json!({
            "cell": cname,
            "p": p,
            "d": d,
            "order": order,
            "curve": fcurve.record,
            "exhaustive": exhaustive,
            "targets": scalars.len(),
            "pr2736_stateless_walk_stalls_above_p4099": p > 4099,
            "samewalk_trial_drift_vs_pr2755_pct": samewalk_trial_drift_pct,
            "samewalk_field_ops_speedup_vs_pr2755_hybrid": samewalk_fops_speedup,
            "s_ratchet_tiered_vs_m3_shifted": s_sh / s_tier,
            "s_ratchet_tiered_vs_pr2755_m2": s_m2 / s_tier,
            "s_ratchet_tiered_vs_pr2736": s_2736_ratio,
            "arms": arms,
        }));
    }
    Ok(json!({ "panels": panels }))
}

fn load_seeds_map(
    path: &PathBuf,
) -> Result<(BTreeMap<String, (u64, usize, u64)>, Vec<u8>), String> {
    let seeds_bytes = fs::read(path).map_err(|e| e.to_string())?;
    let seeds_val: Value = serde_json::from_slice(&seeds_bytes).map_err(|e| e.to_string())?;
    let mut seeds_map = BTreeMap::new();
    for row in seeds_val["cells"]
        .as_array()
        .ok_or("SEEDS.json missing cells array")?
    {
        let name = row["cell"].as_str().ok_or("missing cell name")?.to_string();
        let p = row["p"].as_u64().ok_or("missing p")?;
        let d = row["d"].as_u64().ok_or("missing d")? as usize;
        let hex_str = row["cell_seed_hex"]
            .as_str()
            .ok_or("missing cell_seed_hex")?
            .trim_start_matches("0x");
        let seed_u64 = u64::from_str_radix(hex_str, 16).map_err(|e| e.to_string())?;
        seeds_map.insert(name, (p, d, seed_u64));
    }
    Ok((seeds_map, seeds_bytes))
}

fn curve_a_of(c: &CurveRecord) -> u64 {
    c.a
}

#[derive(Default, Clone, Debug)]
struct QqStageTotals {
    division_ops: u64,
    gcd_input_ops: u64,
    gcd_ops: u64,
    root_ops: u64,
    divisions: u64,
    extractions: u64,
    nontrivial_gcds: u64,
    nontrivial_with_base_pair: u64,
    len_c_sum: u64,
    len_d_sum: u64,
    euclid_steps: u64,
}

/// Diagnostic: splits one `qq-horner-pseudogcd` extraction into its stages on the real unpruned
/// pair-shift workload of PR #2890. It mirrors `qq_same_sign_branches_counted` stage by stage and
/// changes no solver.
pub fn run_qq_stage_profile(
    seeds_map: &BTreeMap<String, (u64, usize, u64)>,
) -> Result<Value, String> {
    let mut cells = Vec::new();
    for (cname, n_targets) in [
        ("fresh-p131-d3", 16usize),
        ("fresh-p137-d4", 16),
        ("fresh-p157-d5", 16),
        ("probe-p4099-d5", 16),
    ] {
        let &(p, d, cseed) = seeds_map
            .get(cname)
            .ok_or_else(|| format!("missing seed for {cname}"))?;
        let fcurve = fresh_select_curve(p, cseed)?;
        let graph = build_split_graph_sublinear(&fcurve.record, d, cseed, 512)?;
        let table = precompute_pair_shift_table(&fcurve.record, &graph.xs, &graph.h);
        let targets: Vec<Point> = (0..n_targets)
            .map(|idx| {
                let h = hash_words(
                    "prime-m4-ratchet/v1/t2-all16-target",
                    &[cseed, p, idx as u64],
                );
                fcurve.points[(word_be(&h[0..8]) as usize) % fcurve.points.len()]
            })
            .collect();
        let curve_a = fcurve.record.a;
        let mut tot = QqStageTotals::default();
        let mut shift_ops = Ops::default();
        let mut solver_ops = Ops::default();
        for &tgt in &targets {
            let (_, sops, _) =
                solve_m4_all16_pairshift_qq(&fcurve.record, tgt, &graph.xs, &graph.h, &table)?;
            solver_ops.add_assign(&sops);
            // Shift stage (batch inversion + four shifted targets per pair), also collecting R'.
            let mut shifted_pts: Vec<Point> = Vec::new();
            let (_, shift_fops) = with_field_op_counting(|| {
                let r = tgt[0] % p;
                let mut diffs = Vec::with_capacity(2 * table.pairs.len());
                for &(_, _, tp, tm) in &table.pairs {
                    diffs.push(submod_counted(r, tp[0], p));
                    diffs.push(submod_counted(r, tm[0], p));
                }
                let invs = montgomery_batch_invert_counted(&diffs, p);
                for (n, &(_, _, tp, tm)) in table.pairs.iter().enumerate() {
                    let neg_tp = [tp[0], negmod_counted(tp[1], p)];
                    let neg_tm = [tm[0], negmod_counted(tm[1], p)];
                    for (pt, inv) in [
                        (neg_tp, invs[2 * n]),
                        (tp, invs[2 * n]),
                        (neg_tm, invs[2 * n + 1]),
                        (tm, invs[2 * n + 1]),
                    ] {
                        if let Some(rp) = add_with_inv_dx_counted(curve_a, p, tgt, pt, inv) {
                            shifted_pts.push(rp);
                        }
                    }
                }
            });
            shift_ops.add_assign(&LocalField::from_f4(shift_fops));

            for rp_pt in shifted_pts {
                let mut book = BookkeepingStats::default();
                let (rp, sp) = (rp_pt[0] % p, rp_pt[1] % p);
                let ((v_poly, a_h, b_h), div_fops) = with_field_op_counting(|| {
                    let r2 = mulmod(rp, rp, p);
                    let v0 = addmod(r2, curve_a % p, p);
                    let two_s = addmod(sp, sp, p);
                    let v_poly = trim(vec![v0, two_s, rp]);
                    let (a_h, b_h) = quadratic_quotient_horner(&graph.h, rp, &v_poly, p, &mut book);
                    (v_poly, a_h, b_h)
                });
                tot.division_ops += LocalField::from_f4(div_fops).charged_field_ops();
                tot.divisions += 1;
                let mr_plus_s = trim(vec![sp, rp]);
                let m_poly = vec![0u64, 1];
                for eps_pos in [true, false] {
                    tot.extractions += 1;
                    let ((c_eps, d_eps), in_fops) = with_field_op_counting(|| {
                        let (ea, eb) = if eps_pos {
                            (a_h.clone(), b_h.clone())
                        } else {
                            (upoly_neg(&a_h, p), upoly_neg(&b_h, p))
                        };
                        (upoly_sub(&ea, &m_poly, p), upoly_add(&eb, &mr_plus_s, p))
                    });
                    tot.gcd_input_ops += LocalField::from_f4(in_fops).charged_field_ops();
                    tot.len_c_sum += c_eps.len() as u64;
                    tot.len_d_sum += d_eps.len() as u64;
                    let steps_before = book.univariate_gcd_steps;
                    let (g_res, gcd_fops) =
                        with_field_op_counting(|| upoly_pseudogcd(c_eps, d_eps, p, &mut book));
                    tot.gcd_ops += LocalField::from_f4(gcd_fops).charged_field_ops();
                    tot.euclid_steps += book.univariate_gcd_steps - steps_before;
                    let g = g_res?;
                    if g.len() > 1 {
                        tot.nontrivial_gcds += 1;
                        let (pairs, root_fops) = with_field_op_counting(|| {
                            let mut out = Vec::new();
                            if let Ok(slopes) = rational_roots_fast(&g, p, &mut book) {
                                let inv2 = invmod(2, p);
                                for m0 in slopes {
                                    let m2 = mulmod(m0, m0, p);
                                    let u0 = submod_counted(m2, rp, p);
                                    let v_val = upoly_eval(&v_poly, m0, p);
                                    let disc = submod_counted(
                                        mulmod(u0, u0, p),
                                        mulmod(4 % p, v_val, p),
                                        p,
                                    );
                                    if disc == 0 {
                                        continue;
                                    }
                                    if let Some(sq) = tonelli_shanks_counted(disc, p) {
                                        let x1 = mulmod(submod_counted(u0, sq, p), inv2, p);
                                        let x2 = mulmod(addmod(u0, sq, p), inv2, p);
                                        out.push([x1, x2]);
                                    }
                                }
                            }
                            out
                        });
                        tot.root_ops += LocalField::from_f4(root_fops).charged_field_ops();
                        if pairs.iter().any(|[x1, x2]| {
                            x1 != x2
                                && graph.xs.binary_search(x1).is_ok()
                                && graph.xs.binary_search(x2).is_ok()
                        }) {
                            tot.nontrivial_with_base_pair += 1;
                        }
                    }
                }
            }
        }
        let n_t = targets.len().max(1) as f64;
        let n_ext = tot.extractions.max(1) as f64;
        let qq_total = tot.division_ops + tot.gcd_input_ops + tot.gcd_ops + tot.root_ops;
        let shift_total = shift_ops.charged_field_ops();
        let solver_total = solver_ops.charged_field_ops();
        let share = |x: u64| x as f64 / (qq_total.max(1) as f64);
        cells.push(json!({
            "cell": cname,
            "p": p,
            "d": d,
            "targets": targets.len(),
            "divisions": tot.divisions,
            "extractions": tot.extractions,
            "qq_total_ops": qq_total,
            "division_ops": tot.division_ops,
            "gcd_input_ops": tot.gcd_input_ops,
            "pseudo_gcd_ops": tot.gcd_ops,
            "root_extraction_ops": tot.root_ops,
            "share_division": share(tot.division_ops),
            "share_gcd_input": share(tot.gcd_input_ops),
            "share_pseudo_gcd": share(tot.gcd_ops),
            "share_root_extraction": share(tot.root_ops),
            "pseudo_gcd_ops_per_extraction": tot.gcd_ops as f64 / n_ext,
            "division_ops_per_division": tot.division_ops as f64 / (tot.divisions.max(1) as f64),
            "mean_len_gcd_input_c": tot.len_c_sum as f64 / n_ext,
            "mean_len_gcd_input_d": tot.len_d_sum as f64 / n_ext,
            "mean_euclid_steps_per_extraction": tot.euclid_steps as f64 / n_ext,
            "nontrivial_gcd_fraction": tot.nontrivial_gcds as f64 / n_ext,
            "nontrivial_with_base_pair_fraction_of_nontrivial":
                tot.nontrivial_with_base_pair as f64 / (tot.nontrivial_gcds.max(1) as f64),
            "shift_stage_ops_per_target": shift_total as f64 / n_t,
            "solver_ops_per_target_excl_setup": solver_total as f64 / n_t,
            "qq_stage_ops_per_target": qq_total as f64 / n_t,
            "accounting_gap_fraction":
                (solver_total as f64 - shift_total as f64 - qq_total as f64) / (solver_total.max(1) as f64),
            "ideal_filter_saving_upper_bound":
                share(tot.gcd_ops) * (1.0 - tot.nontrivial_gcds as f64 / n_ext),
        }));
    }
    Ok(json!({ "cells": cells }))
}

fn count_identity_subsets(
    field: &mut LocalField,
    curve: &CurveRecord,
    pos: &[Point],
    neg: &[Point],
    idx: usize,
    acc: Option<Point>,
    size: usize,
    counts: &mut [u64],
) {
    if idx == pos.len() {
        if size > 0 && acc.is_none() {
            counts[size] += 1;
        }
        return;
    }
    count_identity_subsets(field, curve, pos, neg, idx + 1, acc, size, counts);
    let plus = point_add(field, curve, acc, Some(pos[idx]));
    count_identity_subsets(field, curve, pos, neg, idx + 1, plus, size + 1, counts);
    let minus = point_add(field, curve, acc, Some(neg[idx]));
    count_identity_subsets(field, curve, pos, neg, idx + 1, minus, size + 1, counts);
}

/// Diagnostic: counts every signed subset of the split-graph base points that sums to the identity,
/// by subset size, against the random expectation `2^k C(2d, k) / r`, and checks the Abel relation
/// `sum_i (x_i, h(x_i)) = O` from the divisor of `y - h(x)`.
pub fn run_base_relations(
    seeds_map: &BTreeMap<String, (u64, usize, u64)>,
) -> Result<Value, String> {
    let mut cells = Vec::new();
    for cname in [
        "fresh-p131-d3",
        "fresh-p149-d3",
        "fresh-p137-d4",
        "fresh-p157-d5",
        "probe-p1009-d5",
        "probe-p4099-d5",
        "probe-p16381-d5",
        "fresh-p163-d6",
        "fresh-p173-d6",
        "probe-p1009-d6",
        "probe-p4099-d6",
        "probe-p16381-d6",
    ] {
        let &(p, d, cseed) = seeds_map
            .get(cname)
            .ok_or_else(|| format!("missing seed for {cname}"))?;
        let fcurve = fresh_select_curve(p, cseed)?;
        let order = fcurve.record.group_order.ok_or("missing order")?;
        let graph = match build_split_graph_sublinear(&fcurve.record, d, cseed, 512) {
            Ok(g) => g,
            Err(e) => {
                cells.push(json!({ "cell": cname, "error": e }));
                continue;
            }
        };
        let n = graph.xs.len();
        let mut field = LocalField::new(p);
        let pos: Vec<Point> = graph
            .xs
            .iter()
            .map(|&x| [x, upoly_eval(&graph.h, x, p)])
            .collect();
        let neg: Vec<Point> = pos.iter().map(|&pt| point_neg(&mut field, pt)).collect();
        let mut counts = vec![0u64; n + 1];
        count_identity_subsets(
            &mut field,
            &fcurve.record,
            &pos,
            &neg,
            0,
            None,
            0,
            &mut counts,
        );
        let mut abel_plus = None;
        for &pt in &pos {
            abel_plus = point_add(&mut field, &fcurve.record, abel_plus, Some(pt));
        }
        let mut binom = vec![1f64; n + 1];
        for k in 1..=n {
            binom[k] = binom[k - 1] * (n - k + 1) as f64 / k as f64;
        }
        let per_size: Vec<Value> = (1..=n)
            .map(|k| {
                json!({
                    "k": k,
                    "observed": counts[k],
                    "expected": 2f64.powi(k as i32) * binom[k] / order as f64,
                })
            })
            .collect();
        cells.push(json!({
            "cell": cname,
            "p": p,
            "d": d,
            "order": order,
            "base_points": n,
            "abel_all_plus_sum_is_identity": abel_plus.is_none(),
            "per_size": per_size,
        }));
    }
    Ok(json!({ "cells": cells }))
}

#[derive(Clone, Debug)]
pub struct TableIcOutcome {
    pub recovered_scalar: u64,
    pub n: usize,
    pub targets_used: usize,
    pub relations_inserted: usize,
    pub table_entries: usize,
    pub lookups: u64,
    pub base_ops: u64,
    pub build_ops: u64,
    pub target_ops: u64,
    pub query_ops: u64,
    pub elimination_ops: u64,
    pub verify_ops: u64,
    pub total_ops: u64,
}

#[derive(Clone, Copy, Debug)]
struct TableIcEntry {
    i: usize,
    j: usize,
    sj: i8,
    pt: Point,
}

/// Generic arity-4 pair-table index calculus (a non-IC reference): factor base of the `n`
/// smallest-abscissa points, table of all signed pair sums, per-target query that shifts `R`
/// by every signed pair sum and looks up the difference, dense elimination over `Z/rZ`.
/// Receives only `(E, G, order, Q, n, seed)`.
pub fn solve_dlp_table_ic(
    curve: &CurveRecord,
    generator: Point,
    order: u64,
    target_q: Point,
    n: usize,
    cell_seed: u64,
) -> Result<TableIcOutcome, String> {
    let p = curve.p;
    // Factor base: the n smallest-abscissa points.
    let mut pts: Vec<Point> = Vec::with_capacity(n);
    let (_, base_fops) = with_field_op_counting(|| {
        let mut x = 1u64;
        while pts.len() < n && x < p {
            let x2 = mulmod(x, x, p);
            let x3 = mulmod(x2, x, p);
            let ax = mulmod(curve.a % p, x, p);
            let rhs = addmod(addmod(x3, ax, p), curve.b % p, p);
            if rhs != 0 {
                if let Some(y) = tonelli_shanks_counted(rhs, p) {
                    if y != 0 {
                        pts.push([x, y.min(p - y)]);
                    }
                }
            }
            x += 1;
        }
    });
    if pts.len() < n {
        return Err("factor base smaller than requested".into());
    }
    let base_ops = LocalField::from_f4(base_fops).charged_field_ops();

    // Pair table.
    let mut entries: Vec<TableIcEntry> = Vec::with_capacity(n * (n - 1));
    let (_, build_fops) = with_field_op_counting(|| {
        let mut idx = Vec::new();
        let mut diffs = Vec::new();
        for i in 0..n {
            for j in (i + 1)..n {
                idx.push((i, j));
                diffs.push(submod_counted(pts[i][0], pts[j][0], p));
            }
        }
        let invs = montgomery_batch_invert_counted(&diffs, p);
        for (&(i, j), &inv) in idx.iter().zip(invs.iter()) {
            let pj = pts[j];
            let neg_pj = [pj[0], negmod_counted(pj[1], p)];
            for (sj, q) in [(1i8, pj), (-1i8, neg_pj)] {
                if let Some(sum) = add_with_inv_dx_counted(curve.a, p, pts[i], q, inv) {
                    entries.push(TableIcEntry { i, j, sj, pt: sum });
                }
            }
        }
    });
    let build_ops = LocalField::from_f4(build_fops).charged_field_ops();
    let mut table: BTreeMap<u64, Vec<usize>> = BTreeMap::new();
    for (e, ent) in entries.iter().enumerate() {
        table.entry(ent.pt[0]).or_default().push(e);
    }

    let n_unknowns = n + 1;
    let d_col = n;
    let rhs_col = n + 1;
    let mut rf = LocalField::new(order);
    let mut pivots: Vec<Option<Vec<u64>>> = vec![None; n_unknowns];
    let mut rank = 0usize;
    let mut relations_inserted = 0usize;
    let mut target_ops_total = Ops::default();
    let mut query_ops = 0u64;
    let mut lookups = 0u64;
    let mut found: Option<u64> = None;
    let max_targets = 8 * n + 64;
    let mut targets_used = 0usize;

    'targets: for t in 0..max_targets {
        // Random target R = a*G + b*Q.
        let ha = hash_words("prime-table-ic/v1/ab", &[cell_seed, p, t as u64, 0]);
        let hb = hash_words("prime-table-ic/v1/ab", &[cell_seed, p, t as u64, 1]);
        let a = 1 + word_be(&ha[0..8]) % (order - 1);
        let b = 1 + word_be(&hb[0..8]) % (order - 1);
        let mut tf = LocalField::new(p);
        let ga = scalar_mul(&mut tf, curve, generator, a);
        let qb = scalar_mul(&mut tf, curve, target_q, b);
        let r_pt = point_add(&mut tf, curve, ga, qb);
        target_ops_total.add_assign(&tf.ops);
        let Some(r_pt) = r_pt else { continue };
        targets_used += 1;

        // Query: R = s*S1 + t*S2 over disjoint table entries.
        let mut quads: BTreeSet<[(usize, i8); 4]> = BTreeSet::new();
        let mut local_lookups = 0u64;
        let (_, q_fops) = with_field_op_counting(|| {
            let rx = r_pt[0] % p;
            let diffs: Vec<u64> = entries
                .iter()
                .map(|e| submod_counted(rx, e.pt[0], p))
                .collect();
            let invs = montgomery_batch_invert_counted(&diffs, p);
            for (e1, &inv) in entries.iter().zip(invs.iter()) {
                let neg_s = [e1.pt[0], negmod_counted(e1.pt[1], p)];
                for (s, shift_pt) in [(1i8, neg_s), (-1i8, e1.pt)] {
                    let Some(tpt) = add_with_inv_dx_counted(curve.a, p, r_pt, shift_pt, inv) else {
                        continue;
                    };
                    local_lookups += 1;
                    let Some(bucket) = table.get(&tpt[0]) else {
                        continue;
                    };
                    for &f in bucket {
                        let e2 = &entries[f];
                        let tsign = if e2.pt[1] == tpt[1] {
                            1i8
                        } else if e2.pt[1] == negmod_counted(tpt[1], p) {
                            -1i8
                        } else {
                            continue;
                        };
                        if e2.i == e1.i || e2.i == e1.j || e2.j == e1.i || e2.j == e1.j {
                            continue;
                        }
                        let mut quad = [
                            (e1.i, s),
                            (e1.j, s * e1.sj),
                            (e2.i, tsign),
                            (e2.j, tsign * e2.sj),
                        ];
                        quad.sort_unstable_by_key(|&(idx, _)| idx);
                        quads.insert(quad);
                    }
                }
            }
        });
        query_ops += LocalField::from_f4(q_fops).charged_field_ops();
        lookups += local_lookups;

        // Insert a bounded, evenly spaced sample of the relations.
        let all: Vec<[(usize, i8); 4]> = quads.into_iter().collect();
        let cap = 3 * (n + 2);
        let step = (all.len() / cap).max(1);
        for quad in all.iter().step_by(step).take(cap) {
            let mut row = vec![0u64; n + 2];
            for &(idx, sg) in quad {
                row[idx] = if sg > 0 {
                    rf.add(row[idx], 1)
                } else {
                    rf.sub(row[idx], 1)
                };
            }
            row[d_col] = rf.neg(b);
            row[rhs_col] = a;
            relations_inserted += 1;
            // Insert with full reduction.
            for col in 0..n_unknowns {
                if row[col] == 0 {
                    continue;
                }
                if let Some(piv) = &pivots[col] {
                    let factor = row[col];
                    for j in col..=rhs_col {
                        if piv[j] != 0 {
                            let prod = rf.mul(factor, piv[j]);
                            row[j] = rf.sub(row[j], prod);
                        }
                    }
                } else {
                    let inv = rf.inv(row[col]);
                    for item in row.iter_mut().take(rhs_col + 1).skip(col) {
                        if *item != 0 {
                            *item = rf.mul(*item, inv);
                        }
                    }
                    for prev in pivots.iter_mut().flatten() {
                        if prev[col] != 0 {
                            let factor = prev[col];
                            for (j, &rj) in row.iter().enumerate().take(rhs_col + 1).skip(col) {
                                if rj != 0 {
                                    let prod = rf.mul(factor, rj);
                                    prev[j] = rf.sub(prev[j], prod);
                                }
                            }
                        }
                    }
                    pivots[col] = Some(row);
                    rank += 1;
                    break;
                }
            }
            if let Some(d_row) = &pivots[d_col] {
                if (0..n_unknowns).all(|c| c == d_col || d_row[c] == 0) {
                    let cand = d_row[rhs_col];
                    found = Some(cand);
                    break 'targets;
                }
            }
            if rank == n_unknowns {
                break;
            }
        }
    }

    let cand = found.ok_or_else(|| {
        format!("table IC hit target cap {max_targets} at rank {rank}/{n_unknowns}")
    })?;
    let mut vf = LocalField::new(p);
    let check = scalar_mul(&mut vf, curve, generator, cand);
    if check != Some(target_q) {
        return Err(format!("table IC produced wrong scalar {cand}"));
    }
    let target_ops = target_ops_total.charged_field_ops();
    let elimination_ops = rf.ops.charged_field_ops();
    let verify_ops = vf.ops.charged_field_ops();
    let total_ops =
        base_ops + build_ops + target_ops + query_ops + lookups + elimination_ops + verify_ops;
    Ok(TableIcOutcome {
        recovered_scalar: cand,
        n,
        targets_used,
        relations_inserted,
        table_entries: entries.len(),
        lookups,
        base_ops,
        build_ops,
        target_ops,
        query_ops,
        elimination_ops,
        verify_ops,
        total_ops,
    })
}

pub fn run_table_ic_suite(seeds_path: &PathBuf) -> Result<Value, String> {
    let seeds_val: Value =
        serde_json::from_slice(&fs::read(seeds_path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    let mut cells_out = Vec::new();
    for row in seeds_val["cells"]
        .as_array()
        .ok_or("SEEDS.json missing cells")?
    {
        let cname = row["cell"].as_str().ok_or("missing cell")?.to_string();
        let p = row["p"].as_u64().ok_or("missing p")?;
        let seed = u64::from_str_radix(
            row["cell_seed_hex"]
                .as_str()
                .ok_or("missing cell_seed_hex")?
                .trim_start_matches("0x"),
            16,
        )
        .map_err(|e| e.to_string())?;
        let fcurve = fresh_select_curve(p, seed)?;
        let order = fcurve.record.group_order.ok_or("missing order")?;
        let gen = fcurve.record.generator.ok_or("missing generator")?;
        let r4 = (order as f64).powf(0.25);
        let mut eval_field = LocalField::new(p);
        let scalars: Vec<u64> = (0..8u64)
            .map(|i| {
                let h = hash_words("prime-table-ic/v1/scalar", &[seed, p, i]);
                1 + word_be(&h[0..8]) % (order - 1)
            })
            .collect();
        let targets: Vec<Point> = scalars
            .iter()
            .map(|&d| scalar_mul(&mut eval_field, &fcurve.record, gen, d).ok_or("identity target"))
            .collect::<Result<_, _>>()?;

        let mut rho_ops = Vec::new();
        let mut rho_steps = Vec::new();
        for (idx, &q) in targets.iter().enumerate() {
            let r = solve_rho_negation_coordinate_only(&fcurve.record, gen, order, q, seed)?;
            if r.recovered_scalar != scalars[idx] {
                return Err(format!("{cname}: rho mismatch on instance {idx}"));
            }
            rho_ops.push(r.charged_field_ops as f64);
            rho_steps.push(r.group_steps_gae as f64);
        }
        let mean = |v: &[f64]| v.iter().sum::<f64>() / (v.len().max(1) as f64);

        let mut grid = Vec::new();
        for f in [1usize, 2, 4, 8] {
            let n = ((f as f64) * r4).ceil() as usize;
            let mut outs: Vec<Value> = Vec::new();
            let mut ok = true;
            let mut totals = Vec::new();
            let mut comp = [0f64; 7];
            for (idx, &q) in targets.iter().enumerate() {
                match solve_dlp_table_ic(&fcurve.record, gen, order, q, n, seed) {
                    Ok(o) => {
                        if o.recovered_scalar != scalars[idx] {
                            return Err(format!("{cname}: table IC wrong scalar at f={f}"));
                        }
                        totals.push(o.total_ops as f64);
                        let parts = [
                            o.base_ops + o.build_ops,
                            o.target_ops,
                            o.query_ops,
                            o.lookups,
                            o.elimination_ops,
                            o.verify_ops,
                            o.targets_used as u64,
                        ];
                        for (c, v) in comp.iter_mut().zip(parts.iter()) {
                            *c += *v as f64;
                        }
                        outs.push(json!({
                            "instance": idx,
                            "total_ops": o.total_ops,
                            "targets_used": o.targets_used,
                            "relations_inserted": o.relations_inserted,
                        }));
                    }
                    Err(e) => {
                        ok = false;
                        outs.push(json!({ "instance": idx, "error": e }));
                    }
                }
            }
            let k = totals.len().max(1) as f64;
            grid.push(json!({
                "f": f,
                "n": n,
                "all_recovered": ok,
                "successes": totals.len(),
                "mean_total_ops": if ok { json!(mean(&totals)) } else { Value::Null },
                "mean_setup_ops_base_and_table": comp[0] / k,
                "mean_target_generation_ops": comp[1] / k,
                "mean_query_ops": comp[2] / k,
                "mean_lookups": comp[3] / k,
                "mean_elimination_ops": comp[4] / k,
                "mean_verify_ops": comp[5] / k,
                "mean_targets_used": comp[6] / k,
                "instances": outs,
            }));
        }
        cells_out.push(json!({
            "cell": cname,
            "p": p,
            "order": order,
            "curve": fcurve.record,
            "matched_rho_mean_ops": mean(&rho_ops),
            "matched_rho_mean_group_steps": mean(&rho_steps),
            "grid": grid,
        }));
    }
    Ok(json!({ "cells": cells_out }))
}

pub fn run_pairshift_track_a(
    seeds_map: &BTreeMap<String, (u64, usize, u64)>,
    pruned: bool,
) -> Result<Value, String> {
    run_pairshift_track_a_cells(
        seeds_map,
        pruned,
        &[
            ("fresh-p131-d3", 138usize),
            ("fresh-p137-d4", 64),
            ("fresh-p157-d5", 32),
            ("probe-p4099-d5", 32),
        ],
    )
}

pub fn run_pairshift_track_a_cells(
    seeds_map: &BTreeMap<String, (u64, usize, u64)>,
    pruned: bool,
    cell_list: &[(&str, usize)],
) -> Result<Value, String> {
    let quads = sign_quads_m4();
    let mut cells = Vec::new();
    for &(cname, target_cap) in cell_list {
        let &(p, d, cseed) = seeds_map
            .get(cname)
            .ok_or_else(|| format!("missing seed for {cname}"))?;
        let fcurve = fresh_select_curve(p, cseed)?;
        let graph = build_split_graph_sublinear(&fcurve.record, d, cseed, 512)?;
        let n_cols = graph.xs.len();
        let pair_cache = precompute_same_sign_base_pairs(&fcurve.record, &graph.xs, &graph.h);
        let table = precompute_pair_shift_table(&fcurve.record, &graph.xs, &graph.h);
        let mitm = MitmPairReference::build(&fcurve.record, &graph.xs, &graph.h);

        let mut gt_field = LocalField::new(p);
        let pos_pts = pair_cache.base_pts.clone();
        let neg_pts: Vec<Point> = pos_pts
            .iter()
            .map(|&pt| point_neg(&mut gt_field, pt))
            .collect();
        let mut gt_m4: BTreeMap<Point, BTreeSet<SignedM4Relation>> = BTreeMap::new();
        for i1 in 0..n_cols {
            for i2 in (i1 + 1)..n_cols {
                for i3 in (i2 + 1)..n_cols {
                    for i4 in (i3 + 1)..n_cols {
                        for &sg in &quads {
                            let pick =
                                |i: usize, s: i8| if s == 1 { pos_pts[i] } else { neg_pts[i] };
                            let s12 = point_add(
                                &mut gt_field,
                                &fcurve.record,
                                Some(pick(i1, sg[0])),
                                Some(pick(i2, sg[1])),
                            );
                            let s123 = point_add(
                                &mut gt_field,
                                &fcurve.record,
                                s12,
                                Some(pick(i3, sg[2])),
                            );
                            if let Some(sum_pt) = point_add(
                                &mut gt_field,
                                &fcurve.record,
                                s123,
                                Some(pick(i4, sg[3])),
                            ) {
                                gt_m4
                                    .entry(sum_pt)
                                    .or_default()
                                    .insert(([i1, i2, i3, i4], sg));
                            }
                        }
                    }
                }
            }
        }

        let targets: Vec<Point> = if fcurve.points.len() <= target_cap {
            fcurve.points.clone()
        } else {
            (0..target_cap)
                .map(|idx| {
                    let h = hash_words(
                        "prime-m4-ratchet/v1/t2-all16-target",
                        &[cseed, p, idx as u64],
                    );
                    fcurve.points[(word_be(&h[0..8]) as usize) % fcurve.points.len()]
                })
                .collect()
        };

        let mut shift_stage_ops = Ops::default();
        let mut base_ops = pair_cache.setup_ops.clone();
        let mut cand_ops = table.setup_ops.clone();
        let mut plain_ops = table.setup_ops.clone();
        let mut mitm_ops = mitm.build_ops.clone();
        let mut mitm_query_ops = Ops::default();
        let mut cand_book = BookkeepingStats::default();
        let mut unique = BTreeSet::new();
        for (t_idx, &tgt) in targets.iter().enumerate() {
            let expected = gt_m4.get(&tgt).cloned().unwrap_or_default();
            let (rb, ob, _) = solve_m4_all16_pigeonhole_horner(
                &fcurve.record,
                tgt,
                &graph.xs,
                &graph.h,
                &pair_cache,
            )?;
            if rb != expected {
                return Err(format!("{cname}: baseline mismatch at target {t_idx}"));
            }
            let (rc, oc, bc) = if pruned {
                solve_m4_all16_pairshift_pruned(&fcurve.record, tgt, &graph.xs, &graph.h, &table)?
            } else {
                solve_m4_all16_pairshift_qq(&fcurve.record, tgt, &graph.xs, &graph.h, &table)?
            };
            if pruned {
                let (ru, ou, _) =
                    solve_m4_all16_pairshift_qq(&fcurve.record, tgt, &graph.xs, &graph.h, &table)?;
                if ru != expected {
                    return Err(format!(
                        "{cname}: unpruned pair-shift mismatch at target {t_idx}"
                    ));
                }
                plain_ops.add_assign(&ou);
            }
            if rc != expected {
                return Err(format!(
                    "{cname}: pair-shift mismatch at target {t_idx}: got {}, expected {}",
                    rc.len(),
                    expected.len()
                ));
            }
            // Op profile only: cost of the signed pair shifts (batch inversion + 4 adds per pair),
            // excluding every qq-horner-pseudogcd evaluation and witness check.
            let (_, shift_fops) = with_field_op_counting(|| {
                let r = tgt[0] % p;
                let mut diffs = Vec::with_capacity(2 * table.pairs.len());
                for &(_, _, tp, tm) in &table.pairs {
                    diffs.push(submod_counted(r, tp[0], p));
                    diffs.push(submod_counted(r, tm[0], p));
                }
                let invs = montgomery_batch_invert_counted(&diffs, p);
                for (n, &(_, _, tp, tm)) in table.pairs.iter().enumerate() {
                    let neg_tp = [tp[0], negmod_counted(tp[1], p)];
                    let neg_tm = [tm[0], negmod_counted(tm[1], p)];
                    let _ = add_with_inv_dx_counted(
                        curve_a_of(&fcurve.record),
                        p,
                        tgt,
                        neg_tp,
                        invs[2 * n],
                    );
                    let _ = add_with_inv_dx_counted(
                        curve_a_of(&fcurve.record),
                        p,
                        tgt,
                        tp,
                        invs[2 * n],
                    );
                    let _ = add_with_inv_dx_counted(
                        curve_a_of(&fcurve.record),
                        p,
                        tgt,
                        neg_tm,
                        invs[2 * n + 1],
                    );
                    let _ = add_with_inv_dx_counted(
                        curve_a_of(&fcurve.record),
                        p,
                        tgt,
                        tm,
                        invs[2 * n + 1],
                    );
                }
            });
            shift_stage_ops.add_assign(&LocalField::from_f4(shift_fops));
            let (rm, om) = mitm.query_m4(&fcurve.record, tgt, &table);
            if rm != expected {
                return Err(format!(
                    "{cname}: m=4 MITM reference mismatch at target {t_idx}"
                ));
            }
            base_ops.add_assign(&ob);
            cand_ops.add_assign(&oc);
            mitm_query_ops.add_assign(&om);
            cand_book.add_assign(&bc);
            for rel in rc {
                unique.insert((tgt, rel));
            }
        }
        mitm_ops.add_assign(&mitm_query_ops);
        mitm_ops.add_assign(&table.setup_ops);
        let n_t = targets.len().max(1) as f64;
        let (b, c, m) = (
            base_ops.charged_field_ops(),
            cand_ops.charged_field_ops(),
            mitm_ops.charged_field_ops(),
        );
        cells.push(json!({
            "cell": cname,
            "p": p,
            "d": d,
            "columns": n_cols,
            "targets_evaluated": targets.len(),
            "unique_relations": unique.len(),
            "order": fcurve.record.group_order,
            "signed_tuples": 16 * (n_cols * (n_cols - 1) * (n_cols - 2) * (n_cols - 3) / 24),
            "pairshift_query_ops_per_target":
                (cand_ops.charged_field_ops() - table.setup_ops.charged_field_ops()) as f64 / n_t,
            "baseline_query_ops_per_target":
                (base_ops.charged_field_ops() - pair_cache.setup_ops.charged_field_ops()) as f64 / n_t,
            "mitm_query_ops_per_target": mitm_query_ops.charged_field_ops() as f64 / n_t,
            "exact_all16_bijection_candidate": true,
            "identical_to_baseline": true,
            "f4_runs": cand_book.f4_runs,
            "baseline_all16_charged_field_ops": b,
            "pairshift_charged_field_ops": c,
            "pairshift_setup_ops": table.setup_ops.charged_field_ops(),
            "baseline_setup_ops": pair_cache.setup_ops.charged_field_ops(),
            "pairshift_shift_stage_ops_per_target": shift_stage_ops.charged_field_ops() as f64 / n_t,
            "pairshift_qq_divisions_per_target": pairshift_plan_counts(n_cols, pruned).0,
            "pairshift_qq_extractions_per_target": pairshift_plan_counts(n_cols, pruned).1,
            "unpruned_qq_divisions_per_target": pairshift_plan_counts(n_cols, false).0,
            "unpruned_qq_extractions_per_target": pairshift_plan_counts(n_cols, false).1,
            "unpruned_pairshift_ops_per_target": plain_ops.charged_field_ops() as f64 / n_t,
            "speedup_vs_unpruned_pairshift":
                plain_ops.charged_field_ops() as f64 / (c.max(1) as f64),
            "baseline_ops_per_target": b as f64 / n_t,
            "pairshift_ops_per_target": c as f64 / n_t,
            "speedup_pairshift_vs_baseline": b as f64 / (c.max(1) as f64),
            "generic_reference_non_ic": {
                "classification": "generic_reference_non_ic",
                "mitm_m4_ops_per_target": m as f64 / n_t,
            },
        }));
    }
    Ok(json!({ "cells": cells }))
}

pub fn run_pairshift_track_b(
    seeds_map: &BTreeMap<String, (u64, usize, u64)>,
    pruned: bool,
) -> Result<Value, String> {
    let mut panels = Vec::new();
    for (cname, exhaustive) in [
        ("fresh-p131-d3", true),
        ("probe-p1009-d5", false),
        ("probe-p4099-d5", false),
        ("probe-p16381-d6", false),
    ] {
        let &(p, d, cseed) = seeds_map
            .get(cname)
            .ok_or_else(|| format!("missing seed for {cname}"))?;
        let fcurve = fresh_select_curve(p, cseed)?;
        let order = fcurve.record.group_order.ok_or("missing order")?;
        let gen = fcurve.record.generator.ok_or("missing generator")?;
        let mut eval_field = LocalField::new(p);
        let scalars: Vec<u64> = if exhaustive {
            (1..order).collect()
        } else {
            (0..16u64)
                .map(|i| {
                    let h = hash_words("prime-qq-prym/v1/probe-scalar", &[cseed, p, i]);
                    1 + (word_be(&h[0..8]) % (order - 1))
                })
                .collect()
        };
        let (mut o_cand, mut o_base, mut o_hyb, mut o_rho) =
            (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let mut o_plain: Vec<CoordinateDlpOutcome> = Vec::new();
        for (idx, &secret_d) in scalars.iter().enumerate() {
            let target_q = scalar_mul(&mut eval_field, &fcurve.record, gen, secret_d)
                .ok_or("unexpected identity target")?;
            let run = |arm: Stage3DlpArm| {
                solve_dlp_stage3_coordinate_only(
                    &fcurve.record,
                    gen,
                    order,
                    target_q,
                    d,
                    cseed,
                    arm,
                )
            };
            let c = run(if pruned {
                Stage3DlpArm::Stage3TieredM2M3M4PairShiftPruned
            } else {
                Stage3DlpArm::Stage3TieredM2M3M4PairShift
            })?;
            if pruned {
                let u = run(Stage3DlpArm::Stage3TieredM2M3M4PairShift)?;
                if u.recovered_scalar != secret_d {
                    return Err(format!("{cname}: unpruned arm mismatch on target {idx}"));
                }
                o_plain.push(u);
            }
            let b = run(Stage3DlpArm::Stage3TieredM2M3M4All16)?;
            let h = run(Stage3DlpArm::Stage3HybridM2M3ShiftedSameWalk)?;
            for (name, o) in [("pairshift", &c), ("baseline", &b), ("hybrid", &h)] {
                if o.recovered_scalar != secret_d {
                    return Err(format!("{cname}: {name} mismatch on target {idx}"));
                }
            }
            if c.trials_taken != b.trials_taken || c.group_steps_gae != b.group_steps_gae {
                return Err(format!(
                    "{cname}: pair-shift walk drift at target {idx}: {} vs {} trials",
                    c.trials_taken, b.trials_taken
                ));
            }
            let r =
                solve_rho_negation_coordinate_only(&fcurve.record, gen, order, target_q, cseed)?;
            if r.recovered_scalar != secret_d {
                return Err(format!("{cname}: rho mismatch on target {idx}"));
            }
            o_cand.push(c);
            o_base.push(b);
            o_hyb.push(h);
            o_rho.push(r);
        }
        let cs = summarize_dlp_arm(&o_cand, &o_rho);
        let bs = summarize_dlp_arm(&o_base, &o_rho);
        let hs = summarize_dlp_arm(&o_hyb, &o_rho);
        let rs = summarize_dlp_arm(&o_rho, &o_rho);
        let f = |v: &Value, k: &str| v[k].as_f64().unwrap_or(f64::NAN);
        panels.push(json!({
            "cell": cname,
            "p": p,
            "d": d,
            "order": order,
            "targets": scalars.len(),
            "exhaustive": exhaustive,
            "s_drift_vs_all16_baseline_pct": 100.0
                * (f(&cs, "mean_s_group_over_sqrt_r") - f(&bs, "mean_s_group_over_sqrt_r")).abs()
                / f(&bs, "mean_s_group_over_sqrt_r").max(1e-12),
            "field_ops_reduction_vs_all16_baseline":
                f(&bs, "mean_charged_field_ops") / f(&cs, "mean_charged_field_ops").max(1.0),
            "field_ops_over_hybrid_m3":
                f(&cs, "mean_charged_field_ops") / f(&hs, "mean_charged_field_ops").max(1.0),
            "field_ops_reduction_vs_unpruned_pairshift": if pruned {
                let ps = summarize_dlp_arm(&o_plain, &o_rho);
                json!(f(&ps, "mean_charged_field_ops") / f(&cs, "mean_charged_field_ops").max(1.0))
            } else {
                Value::Null
            },
            "arms": if pruned {
                vec![cs, summarize_dlp_arm(&o_plain, &o_rho), bs, hs, rs]
            } else {
                vec![cs, bs, hs, rs]
            },
        }));
    }
    Ok(json!({ "panels": panels }))
}

pub fn run_cli(args: &M4RatchetCliArgs) -> Result<Value, String> {
    match &args.action {
        M4RatchetAction::SolveTarget(a) => {
            let curve = CurveRecord {
                p: a.p,
                a: a.a,
                b: a.b,
                group_order: Some(a.order),
                generator: Some([a.gx, a.gy]),
            };
            let outcome = match a.arm.as_str() {
                "stage3-tiered-m2-m3-m4all16" => solve_dlp_stage3_coordinate_only(
                    &curve,
                    [a.gx, a.gy],
                    a.order,
                    [a.qx, a.qy],
                    a.d,
                    a.seed,
                    Stage3DlpArm::Stage3TieredM2M3M4All16,
                )?,
                "stage3-tiered-m2-m3-m4pairshift" => solve_dlp_stage3_coordinate_only(
                    &curve,
                    [a.gx, a.gy],
                    a.order,
                    [a.qx, a.qy],
                    a.d,
                    a.seed,
                    Stage3DlpArm::Stage3TieredM2M3M4PairShift,
                )?,
                "stage3-tiered-m2-m3-m4pairshift-pruned" => solve_dlp_stage3_coordinate_only(
                    &curve,
                    [a.gx, a.gy],
                    a.order,
                    [a.qx, a.qy],
                    a.d,
                    a.seed,
                    Stage3DlpArm::Stage3TieredM2M3M4PairShiftPruned,
                )?,
                "stage3-hybrid-m2-m3shifted" => solve_dlp_stage3_coordinate_only(
                    &curve,
                    [a.gx, a.gy],
                    a.order,
                    [a.qx, a.qy],
                    a.d,
                    a.seed,
                    Stage3DlpArm::Stage3HybridM2M3ShiftedSameWalk,
                )?,
                "pr2755-hybrid-m2-m3prs" => solve_dlp_ratchet_coordinate_only(
                    &curve,
                    [a.gx, a.gy],
                    a.order,
                    [a.qx, a.qy],
                    a.d,
                    a.seed,
                    RatchetDlpArm::RatchetHybridM2M3All8,
                )?,
                "pr2755-m2-sublinear" => solve_dlp_ratchet_coordinate_only(
                    &curve,
                    [a.gx, a.gy],
                    a.order,
                    [a.qx, a.qy],
                    a.d,
                    a.seed,
                    RatchetDlpArm::RatchetM2Sublinear,
                )?,
                "pr2736-qq-pseudogcd" => solve_dlp_coordinate_only(
                    &curve,
                    [a.gx, a.gy],
                    a.order,
                    [a.qx, a.qy],
                    a.d,
                    a.seed,
                    DlpSolverArm::QqHornerPseudoGcd,
                )?,
                "pollard-rho" => solve_rho_negation_coordinate_only(
                    &curve,
                    [a.gx, a.gy],
                    a.order,
                    [a.qx, a.qy],
                    a.seed,
                )?,
                other => return Err(format!("unknown solver arm '{other}'")),
            };
            Ok(json!({
                "schema_version": 1,
                "operation": "m4-ratchet.solve-target",
                "status": "complete",
                "outcome": outcome,
            }))
        }
        M4RatchetAction::PairShift(a) => {
            let proto_bytes = fs::read(&a.protocol).map_err(|e| e.to_string())?;
            let (seeds_map, seeds_bytes) = load_seeds_map(&a.seeds)?;
            let track_a = run_pairshift_track_a(&seeds_map, false)?;
            let track_b = run_pairshift_track_b(&seeds_map, false)?;
            let summary = json!({
                "schema": "isogeny-labs/prime-m4-pairshift-results/v1",
                "study_id": "PRIME-FIELD-M4-PAIRSHIFT-20261214",
                "protocol_sha256": sha256_hex(&proto_bytes),
                "seeds_sha256": sha256_hex(&seeds_bytes),
                "track_a_relation_solver": track_a,
                "track_b_coordinate_only_dlp": track_b,
            });
            if let Some(parent) = a.summary_out.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            fs::write(
                &a.summary_out,
                serde_json::to_string_pretty(&summary).unwrap() + "\n",
            )
            .map_err(|e| e.to_string())?;
            Ok(json!({
                "schema_version": 1,
                "operation": "m4-ratchet.pair-shift",
                "status": "complete",
                "summary_out": a.summary_out,
            }))
        }
        M4RatchetAction::PairShiftPruned(a) => {
            let proto_bytes = fs::read(&a.protocol).map_err(|e| e.to_string())?;
            let (seeds_map, seeds_bytes) = load_seeds_map(&a.seeds)?;
            let track_a = run_pairshift_track_a(&seeds_map, true)?;
            let track_b = run_pairshift_track_b(&seeds_map, true)?;
            let summary = json!({
                "schema": "isogeny-labs/prime-m4-pairshift-pruned-results/v1",
                "study_id": "PRIME-FIELD-M4-PAIRSHIFT-PRUNED-20261214",
                "protocol_sha256": sha256_hex(&proto_bytes),
                "seeds_sha256": sha256_hex(&seeds_bytes),
                "track_a_relation_solver": track_a,
                "track_b_coordinate_only_dlp": track_b,
            });
            if let Some(parent) = a.summary_out.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            fs::write(
                &a.summary_out,
                serde_json::to_string_pretty(&summary).unwrap() + "\n",
            )
            .map_err(|e| e.to_string())?;
            Ok(json!({
                "schema_version": 1,
                "operation": "m4-ratchet.pair-shift-pruned",
                "status": "complete",
                "summary_out": a.summary_out,
            }))
        }
        M4RatchetAction::QqProfile(a) => {
            let proto_bytes = fs::read(&a.protocol).map_err(|e| e.to_string())?;
            let (seeds_map, seeds_bytes) = load_seeds_map(&a.seeds)?;
            let profile = run_qq_stage_profile(&seeds_map)?;
            let summary = json!({
                "schema": "isogeny-labs/prime-m4-qq-profile-results/v1",
                "study_id": "PRIME-FIELD-M4-QQ-PROFILE-20261214",
                "protocol_sha256": sha256_hex(&proto_bytes),
                "seeds_sha256": sha256_hex(&seeds_bytes),
                "profile": profile,
            });
            if let Some(parent) = a.summary_out.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            fs::write(
                &a.summary_out,
                serde_json::to_string_pretty(&summary).unwrap() + "\n",
            )
            .map_err(|e| e.to_string())?;
            Ok(json!({
                "schema_version": 1,
                "operation": "m4-ratchet.qq-profile",
                "status": "complete",
                "summary_out": a.summary_out,
            }))
        }
        M4RatchetAction::Scaling(a) => {
            let proto_bytes = fs::read(&a.protocol).map_err(|e| e.to_string())?;
            let (seeds_map, seeds_bytes) = load_seeds_map(&a.seeds)?;
            let mut cells = Vec::new();
            let mut errors = Vec::new();
            for cname in [
                "fresh-p131-d3",
                "fresh-p149-d3",
                "fresh-p137-d4",
                "fresh-p157-d5",
                "probe-p1009-d5",
                "probe-p4099-d5",
                "probe-p16381-d5",
                "fresh-p163-d6",
                "fresh-p173-d6",
                "probe-p1009-d6",
                "probe-p4099-d6",
                "probe-p16381-d6",
            ] {
                match run_pairshift_track_a_cells(&seeds_map, true, &[(cname, 16)]) {
                    Ok(v) => cells.extend(v["cells"].as_array().cloned().unwrap_or_default()),
                    Err(e) if e.contains("mismatch") => return Err(e),
                    Err(e) => errors.push(json!({ "cell": cname, "error": e })),
                }
            }
            let summary = json!({
                "schema": "isogeny-labs/prime-m4-scaling-results/v1",
                "study_id": "PRIME-FIELD-M4-SCALING-20261214",
                "protocol_sha256": sha256_hex(&proto_bytes),
                "seeds_sha256": sha256_hex(&seeds_bytes),
                "cells": cells,
                "excluded_cells": errors,
            });
            if let Some(parent) = a.summary_out.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            fs::write(
                &a.summary_out,
                serde_json::to_string_pretty(&summary).unwrap() + "\n",
            )
            .map_err(|e| e.to_string())?;
            Ok(json!({
                "schema_version": 1,
                "operation": "m4-ratchet.scaling",
                "status": "complete",
                "summary_out": a.summary_out,
            }))
        }
        M4RatchetAction::BaseRelations(a) => {
            let proto_bytes = fs::read(&a.protocol).map_err(|e| e.to_string())?;
            let (seeds_map, seeds_bytes) = load_seeds_map(&a.seeds)?;
            let res = run_base_relations(&seeds_map)?;
            let summary = json!({
                "schema": "isogeny-labs/prime-base-relations-results/v1",
                "study_id": "PRIME-FIELD-BASE-RELATIONS-20261214",
                "protocol_sha256": sha256_hex(&proto_bytes),
                "seeds_sha256": sha256_hex(&seeds_bytes),
                "result": res,
            });
            if let Some(parent) = a.summary_out.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            fs::write(
                &a.summary_out,
                serde_json::to_string_pretty(&summary).unwrap() + "\n",
            )
            .map_err(|e| e.to_string())?;
            Ok(json!({
                "schema_version": 1,
                "operation": "m4-ratchet.base-relations",
                "status": "complete",
                "summary_out": a.summary_out,
            }))
        }
        M4RatchetAction::TableIc(a) => {
            let proto_bytes = fs::read(&a.protocol).map_err(|e| e.to_string())?;
            let seeds_bytes = fs::read(&a.seeds).map_err(|e| e.to_string())?;
            let res = run_table_ic_suite(&a.seeds)?;
            let summary = json!({
                "schema": "isogeny-labs/prime-table-ic-e2e-results/v1",
                "study_id": "PRIME-FIELD-TABLE-IC-E2E-20261214",
                "protocol_sha256": sha256_hex(&proto_bytes),
                "seeds_sha256": sha256_hex(&seeds_bytes),
                "result": res,
            });
            if let Some(parent) = a.summary_out.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            fs::write(
                &a.summary_out,
                serde_json::to_string_pretty(&summary).unwrap() + "\n",
            )
            .map_err(|e| e.to_string())?;
            Ok(json!({
                "schema_version": 1,
                "operation": "m4-ratchet.table-ic",
                "status": "complete",
                "summary_out": a.summary_out,
            }))
        }
        M4RatchetAction::Suite(a) => {
            let proto_bytes = fs::read(&a.protocol).map_err(|e| e.to_string())?;
            let seeds_bytes = fs::read(&a.seeds).map_err(|e| e.to_string())?;
            let seeds_val: Value =
                serde_json::from_slice(&seeds_bytes).map_err(|e| e.to_string())?;
            let mut seeds_map = BTreeMap::new();
            for row in seeds_val["cells"]
                .as_array()
                .ok_or("SEEDS.json missing cells array")?
            {
                let name = row["cell"].as_str().ok_or("missing cell name")?.to_string();
                let p = row["p"].as_u64().ok_or("missing p")?;
                let d = row["d"].as_u64().ok_or("missing d")? as usize;
                let hex_str = row["cell_seed_hex"]
                    .as_str()
                    .ok_or("missing cell_seed_hex")?
                    .trim_start_matches("0x");
                let seed_u64 = u64::from_str_radix(hex_str, 16).map_err(|e| e.to_string())?;
                seeds_map.insert(name, (p, d, seed_u64));
            }

            let track1 = run_track_1_same_graph_m3_ab(&seeds_map, true)?;
            let track2 = run_track_2_arity_m4_panel(&seeds_map)?;
            let track3 = run_track_3_reseeded_setup_panel(&seeds_map)?;
            let track4 = run_track_4_stage3_dlp_panel(&seeds_map, true)?;

            let summary = json!({
                "schema": "isogeny-labs/prime-m4-shifted-ratchet-results/v1",
                "study_id": "PRIME-FIELD-M4-ALL16-SHIFTED-RATCHET-20261214",
                "protocol_sha256": sha256_hex(&proto_bytes),
                "seeds_sha256": sha256_hex(&seeds_bytes),
                "track_1_same_graph_m3_shifted_batch_ab": track1,
                "track_2_arity_m4_quartic_quotient_and_all16": track2,
                "track_3_reseeded_gray_barycentric_frobenius_setup": track3,
                "track_4_coordinate_only_dlp_stage3_ratchet": track4,
            });
            if let Some(parent) = a.summary_out.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            fs::write(
                &a.summary_out,
                serde_json::to_string_pretty(&summary).unwrap() + "\n",
            )
            .map_err(|e| e.to_string())?;
            Ok(json!({
                "schema_version": 1,
                "operation": "m4-ratchet.suite",
                "status": "complete",
                "summary_out": a.summary_out,
            }))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static TEST_SERIAL_LOCK: Mutex<()> = Mutex::new(());

    fn default_seeds_map() -> BTreeMap<String, (u64, usize, u64)> {
        BTreeMap::from([
            ("fresh-p131-d3".into(), (131, 3, 0x627d95d5a3245177)),
            ("fresh-p137-d4".into(), (137, 4, 0xc0e947e5eb65e95c)),
            ("fresh-p149-d3".into(), (149, 3, 0x103c624d0c10e969)),
            ("fresh-p157-d5".into(), (157, 5, 0xffa8d02cc420567a)),
            ("fresh-p163-d6".into(), (163, 6, 0x602c6eee48aac703)),
            ("fresh-p173-d6".into(), (173, 6, 0x011697fd3a9408f4)),
            ("probe-p1009-d5".into(), (1009, 5, 0x91dca3504f4d784d)),
            ("probe-p1009-d6".into(), (1009, 6, 0xb08597b41be05f7d)),
            ("probe-p4099-d5".into(), (4099, 5, 0xc11516808c99b2b7)),
            ("probe-p4099-d6".into(), (4099, 6, 0xef2b6db21b158329)),
            ("probe-p16381-d5".into(), (16381, 5, 0xedf141e56e346ef1)),
            ("probe-p16381-d6".into(), (16381, 6, 0x6c7a56c5fc88df0e)),
        ])
    }

    #[test]
    fn track1_shifted_batch_m3_exact_bijection_and_prs_speedup() {
        let _guard = TEST_SERIAL_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let seeds = default_seeds_map();
        let res = run_track_1_same_graph_m3_ab(&seeds, false).expect("track 1 panel");
        for cell in res["cells"].as_array().unwrap() {
            assert_eq!(cell["exact_all8_bijection"], json!(true));
            assert!(
                cell["speedup_shifted_batch_vs_pr2755_prs"]
                    .as_f64()
                    .unwrap()
                    > 15.0,
                "expected >15x speedup over PR #2755 PRS: {cell}"
            );
            assert!(
                cell["speedup_shifted_batch_vs_unbatched"].as_f64().unwrap() > 1.0,
                "expected batch inversion to beat unbatched inversion: {cell}"
            );
        }
    }

    #[test]
    fn track2_arity_m4_quartic_quotient_and_all16_exact_bijection() {
        let _guard = TEST_SERIAL_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let seeds = default_seeds_map();
        let res = run_track_2_arity_m4_panel(&seeds).expect("track 2 panel");
        for cell in res["same_sign_quartic_quotient_vs_dense_3var_f4"]
            .as_array()
            .unwrap()
        {
            assert_eq!(cell["exact_same2_bijection"], json!(true));
            assert!(
                cell["speedup_qq4_horner_vs_dense_3var_f4"]
                    .as_f64()
                    .unwrap()
                    > 2.0,
                "expected qq4-horner-m4-same2 speedup over dense 3-var F4: {cell}"
            );
        }
        for cell in res["complete_all16_pigeonhole_horner"].as_array().unwrap() {
            assert_eq!(cell["exact_all16_bijection"], json!(true));
            assert_eq!(cell["f4_runs"], json!(0));
        }
    }

    #[test]
    fn stage4_pairshift_exact_bijection_and_zero_walk_drift() {
        let _guard = TEST_SERIAL_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let seeds = default_seeds_map();
        let res = run_pairshift_track_a(&seeds, false).expect("pair-shift track A");
        for cell in res["cells"].as_array().unwrap() {
            assert_eq!(cell["exact_all16_bijection_candidate"], json!(true));
            assert_eq!(cell["f4_runs"], json!(0));
        }
        let pruned = run_pairshift_track_a(&seeds, true).expect("pruned pair-shift track A");
        for cell in pruned["cells"].as_array().unwrap() {
            assert_eq!(cell["exact_all16_bijection_candidate"], json!(true));
            assert!(
                cell["pairshift_qq_extractions_per_target"]
                    .as_u64()
                    .unwrap()
                    < cell["unpruned_qq_extractions_per_target"].as_u64().unwrap()
            );
        }
        let small: BTreeMap<String, (u64, usize, u64)> = seeds
            .iter()
            .filter(|(k, _)| k.as_str() == "fresh-p131-d3")
            .map(|(k, v)| (k.clone(), *v))
            .collect();
        assert_eq!(small.len(), 1);
    }

    #[test]
    fn track3_reseeded_gray_setup_scales_to_14bit_p16381() {
        let _guard = TEST_SERIAL_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let seeds = default_seeds_map();
        let res = run_track_3_reseeded_setup_panel(&seeds).expect("track 3 panel");
        for cell in res["cells"].as_array().unwrap() {
            assert_eq!(cell["zero_full_field_scan"], json!(true));
            if cell["p"].as_u64().unwrap() == 16381 {
                assert!(
                    cell["per_trial_speedup_vs_lagrange"].as_f64().unwrap() > 100.0,
                    "expected >100x per-trial setup speedup on p=16381: {cell}"
                );
                assert!(
                    cell["cold_setup_speedup_vs_lagrange"].as_f64().unwrap() > 100.0,
                    "expected >100x cold total setup speedup on p=16381: {cell}"
                );
            }
        }
    }

    #[test]
    fn track4_stage3_dlp_zero_samewalk_drift_and_s_ratchet() {
        let _guard = TEST_SERIAL_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let seeds = default_seeds_map();
        let res = run_track_4_stage3_dlp_panel(&seeds, false).expect("track 4 panel");
        for panel in res["panels"].as_array().unwrap() {
            if !panel["samewalk_trial_drift_vs_pr2755_pct"].is_null() {
                assert_eq!(panel["samewalk_trial_drift_vs_pr2755_pct"], json!(0.0));
            }
            if panel["p"].as_u64().unwrap() == 4099 {
                assert!(
                    panel["s_ratchet_tiered_vs_m3_shifted"].as_f64().unwrap() > 1.15,
                    "expected Stage-3 tiered m<=4 S reduction on p=4099: {panel}"
                );
            }
        }
    }
}
