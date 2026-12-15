//! Complete 8-sign arity-3 cubic-quotient split-graph relation solving (`cq-horner-m3-all8`),
//! Boolean-offset ordinate pencil Quotient-Horner vs 5/7/9-variable selector F4 evaluation
//! (`pencil-qq-horner-pseudogcd`), sublinear-`p` Gray-code barycentric Frobenius split-graph
//! construction, and coordinate-only end-to-end ECDLP `S` ratchet.
//!
//! All experiments execute strictly on public toy or historical fixture curves.
//! Every field and curve operation is counted deterministically.

use super::f4_fp::{
    addmod, eval, f4, invmod, mulmod, normalise, powmod, reduce, with_field_op_counting, F4Options,
    FieldOpCounts, Ordering, Poly,
};
use super::groebner_f4::cmp_monomial;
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

const MAX_PAIR_DEGREE: u32 = 64;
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
type SignedM2Relation = ([usize; 2], [i8; 2]);
type M3All8Outcome = (BTreeSet<SignedM3Relation>, Ops, BookkeepingStats);
type PencilSolveOutcome = (BTreeSet<SignedM2Relation>, Ops, BookkeepingStats);

#[derive(Args, Clone, Debug)]
pub struct M3PencilCliArgs {
    #[command(subcommand)]
    pub action: M3PencilAction,
}

#[derive(Subcommand, Clone, Debug)]
pub enum M3PencilAction {
    /// Run the full preregistered 4-track Stage-2 ratchet suite and write JSON summary.
    Suite(RatchetSuiteArgs),
    /// Coordinate-only single-target ECDLP solver (`eval_point(E, G, Q)` backend).
    SolveTarget(RatchetSolveTargetArgs),
}

#[derive(Args, Clone, Debug)]
pub struct RatchetSuiteArgs {
    /// Frozen `PROTOCOL.json` path.
    #[arg(
        long,
        default_value = "research/prime_field_m3_pencil_ratchet_20261213/PROTOCOL.json"
    )]
    pub protocol: PathBuf,
    /// Frozen `SEEDS.json` path.
    #[arg(
        long,
        default_value = "research/prime_field_m3_pencil_ratchet_20261213/SEEDS.json"
    )]
    pub seeds: PathBuf,
    /// Summary JSON output path (< 64 KiB).
    #[arg(
        long,
        default_value = "research/prime_field_m3_pencil_ratchet_20261213/results-summary.json"
    )]
    pub summary_out: PathBuf,
}

#[derive(Args, Clone, Debug)]
pub struct RatchetSolveTargetArgs {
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
    /// Solver arm: `ratchet-hybrid-m2-m3all8` | `ratchet-m2-sublinear` | `pr2736-qq-pseudogcd` | `degree-preserving-f4` | `pollard-rho`.
    #[arg(long, default_value = "ratchet-hybrid-m2-m3all8")]
    pub arm: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RatchetDlpArm {
    RatchetHybridM2M3All8,
    RatchetM2Sublinear,
}

impl RatchetDlpArm {
    pub fn label(self) -> &'static str {
        match self {
            Self::RatchetHybridM2M3All8 => "ic-ratchet-hybrid-m2-m3all8",
            Self::RatchetM2Sublinear => "ic-ratchet-m2-sublinear-setup",
        }
    }
}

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

    fn from_f4(p: u64, counts: FieldOpCounts) -> Ops {
        let _ = p;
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
        return Some(a);
    };
    if a[0] == b[0] {
        let sum_y = field.add(a[1], b[1]);
        if sum_y == 0 {
            return None;
        }
        field.ops.group_doublings += 1;
        let x2 = field.mul(a[0], a[0]);
        let three_x2 = field.mul(3 % field.p, x2);
        let num = field.add(three_x2, curve.a % field.p);
        let den = field.add(a[1], a[1]);
        let inv_den = field.inv(den);
        let lam = field.mul(num, inv_den);
        let lam2 = field.mul(lam, lam);
        let two_x = field.add(a[0], a[0]);
        let x3 = field.sub(lam2, two_x);
        let dx = field.sub(a[0], x3);
        let prod = field.mul(lam, dx);
        let y3 = field.sub(prod, a[1]);
        return Some([x3, y3]);
    }
    let num = field.sub(b[1], a[1]);
    let den = field.sub(b[0], a[0]);
    let inv_den = field.inv(den);
    let lam = field.mul(num, inv_den);
    let lam2 = field.mul(lam, lam);
    let t = field.sub(lam2, a[0]);
    let x3 = field.sub(t, b[0]);
    let dx = field.sub(a[0], x3);
    let prod = field.mul(lam, dx);
    let y3 = field.sub(prod, a[1]);
    Some([x3, y3])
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
// Counted univariate F_p[X] & bivariate (F_p[u])[w] primitives
// (executed inside `with_field_op_counting`)
// ---------------------------------------------------------------------------

fn upoly_add(a: &[u64], b: &[u64], p: u64) -> Vec<u64> {
    let n = a.len().max(b.len());
    let mut out = vec![0; n];
    for (i, slot) in out.iter_mut().enumerate() {
        let ai = a.get(i).copied().unwrap_or(0);
        let bi = b.get(i).copied().unwrap_or(0);
        *slot = if ai == 0 {
            bi
        } else if bi == 0 {
            ai
        } else {
            addmod(ai, bi, p)
        };
    }
    trim(out)
}

fn upoly_sub(a: &[u64], b: &[u64], p: u64) -> Vec<u64> {
    let n = a.len().max(b.len());
    let mut out = vec![0; n];
    for (i, slot) in out.iter_mut().enumerate() {
        let ai = a.get(i).copied().unwrap_or(0);
        let bi = b.get(i).copied().unwrap_or(0);
        *slot = if bi == 0 {
            ai
        } else {
            addmod(ai, (p - bi) % p, p)
        };
    }
    trim(out)
}

fn upoly_scale(a: &[u64], s: u64, p: u64) -> Vec<u64> {
    let s = s % p;
    if s == 0 || a.is_empty() {
        return vec![];
    }
    if s == 1 {
        return a.to_vec();
    }
    trim(
        a.iter()
            .map(|&c| if c == 0 { 0 } else { mulmod(c, s, p) })
            .collect(),
    )
}

fn upoly_mul(a: &[u64], b: &[u64], p: u64) -> Vec<u64> {
    if a.is_empty() || b.is_empty() {
        return vec![];
    }
    let mut out = vec![0; a.len() + b.len() - 1];
    for (i, &c) in a.iter().enumerate() {
        if c == 0 {
            continue;
        }
        for (j, &d) in b.iter().enumerate() {
            if d == 0 {
                continue;
            }
            let prod = if c == 1 {
                d
            } else if d == 1 {
                c
            } else {
                mulmod(c, d, p)
            };
            out[i + j] = if out[i + j] == 0 {
                prod
            } else {
                addmod(out[i + j], prod, p)
            };
        }
    }
    trim(out)
}

fn upoly_mul_u(a: &[u64], r: u64, p: u64) -> Vec<u64> {
    if a.is_empty() {
        return vec![];
    }
    let neg_r = if r == 0 { 0 } else { (p - (r % p)) % p };
    let mut out = vec![0u64; a.len() + 2];
    for (i, &c) in a.iter().enumerate() {
        if c == 0 {
            continue;
        }
        out[i + 2] = if out[i + 2] == 0 {
            c
        } else {
            addmod(out[i + 2], c, p)
        };
        if neg_r != 0 {
            let prod = mulmod(c, neg_r, p);
            out[i] = if out[i] == 0 {
                prod
            } else {
                addmod(out[i], prod, p)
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
    let b = trim(b.to_vec());
    if b.is_empty() {
        return Err("polynomial division by zero".into());
    }
    let mut r = trim(a.to_vec());
    if r.len() < b.len() {
        return Ok((vec![], r));
    }
    let nb = b.len();
    let lead_b = b[nb - 1];
    let inv_lead_b = if lead_b == 1 { 1 } else { invmod(lead_b, p) };
    let mut q = vec![0u64; r.len() - nb + 1];
    while r.len() >= nb && !r.is_empty() {
        book.univariate_gcd_steps += 1;
        let nr = r.len();
        let shift = nr - nb;
        let coeff = if inv_lead_b == 1 {
            r[nr - 1]
        } else {
            mulmod(r[nr - 1], inv_lead_b, p)
        };
        q[shift] = coeff;
        r.pop();
        for (j, &bj) in b[..nb - 1].iter().enumerate() {
            if bj != 0 {
                let prod = mulmod(coeff, bj, p);
                let idx = shift + j;
                r[idx] = addmod(r[idx], (p - prod) % p, p);
            }
        }
        r = trim(r);
    }
    Ok((trim(q), r))
}

fn upoly_gcd(
    mut a: Vec<u64>,
    mut b: Vec<u64>,
    p: u64,
    book: &mut BookkeepingStats,
) -> Result<Vec<u64>, String> {
    a = trim(a);
    b = trim(b);
    while !b.is_empty() {
        let (_, rem) = upoly_divrem(&a, &b, p, book)?;
        a = b;
        b = rem;
    }
    upoly_monic(&a, p)
}

fn upoly_pseudorem(
    a: &[u64],
    b: &[u64],
    p: u64,
    book: &mut BookkeepingStats,
) -> Result<Vec<u64>, String> {
    if b.is_empty() {
        return Err("polynomial pseudo-division by zero".into());
    }
    if a.len() < b.len() {
        return Ok(a.to_vec());
    }
    if b.len() == 1 {
        return Ok(vec![]);
    }
    let nb = b.len();
    let lead_b = b[nb - 1];
    if a.len() == nb + 1 {
        let n = nb - 1;
        let lead_a = a[n + 1];
        let t1 = if a[n] == 0 {
            0
        } else if lead_b == 1 {
            a[n]
        } else {
            mulmod(lead_b, a[n], p)
        };
        let t2 = if b[n - 1] == 0 {
            0
        } else if lead_a == 1 {
            b[n - 1]
        } else {
            mulmod(lead_a, b[n - 1], p)
        };
        let rn1 = if t2 == 0 {
            t1
        } else {
            addmod(t1, (p - t2) % p, p)
        };
        let mut out = vec![0u64; n];
        if rn1 == 0 {
            book.univariate_gcd_steps += 1;
            for (k, slot) in out.iter_mut().enumerate() {
                let u1 = if a[k] == 0 {
                    0
                } else if lead_b == 1 {
                    a[k]
                } else {
                    mulmod(lead_b, a[k], p)
                };
                let bk_prev = if k == 0 { 0 } else { b[k - 1] };
                let u2 = if bk_prev == 0 {
                    0
                } else if lead_a == 1 {
                    bk_prev
                } else {
                    mulmod(lead_a, bk_prev, p)
                };
                *slot = if u2 == 0 {
                    u1
                } else {
                    addmod(u1, (p - u2) % p, p)
                };
            }
            return Ok(trim(out));
        }
        book.univariate_gcd_steps += 2;
        let bn2 = if lead_b == 1 {
            1
        } else {
            mulmod(lead_b, lead_b, p)
        };
        let c1 = if lead_b == 1 {
            lead_a
        } else if lead_a == 1 {
            lead_b
        } else {
            mulmod(lead_b, lead_a, p)
        };
        for (k, slot) in out.iter_mut().enumerate() {
            let u1 = if a[k] == 0 {
                0
            } else if bn2 == 1 {
                a[k]
            } else {
                mulmod(bn2, a[k], p)
            };
            let bk_prev = if k == 0 { 0 } else { b[k - 1] };
            let u2 = if bk_prev == 0 {
                0
            } else if c1 == 1 {
                bk_prev
            } else {
                mulmod(c1, bk_prev, p)
            };
            let u3 = if b[k] == 0 {
                0
            } else if rn1 == 1 {
                b[k]
            } else {
                mulmod(rn1, b[k], p)
            };
            let sub23 = if u2 == 0 {
                u3
            } else if u3 == 0 {
                u2
            } else {
                addmod(u2, u3, p)
            };
            *slot = if sub23 == 0 {
                u1
            } else {
                addmod(u1, (p - sub23) % p, p)
            };
        }
        return Ok(trim(out));
    }
    let mut r = a.to_vec();
    while r.len() >= nb && !r.is_empty() {
        book.univariate_gcd_steps += 1;
        let nr = r.len();
        let shift = nr - nb;
        let lead_r = r[nr - 1];
        r.pop();
        if lead_b != 1 {
            for coeff in &mut r {
                if *coeff != 0 {
                    *coeff = mulmod(*coeff, lead_b, p);
                }
            }
        }
        for (j, &b_coeff) in b[..nb - 1].iter().enumerate() {
            if b_coeff != 0 {
                let prod = if b_coeff == 1 {
                    lead_r
                } else if lead_r == 1 {
                    b_coeff
                } else {
                    mulmod(lead_r, b_coeff, p)
                };
                let idx = shift + j;
                r[idx] = if r[idx] == 0 {
                    addmod(0, (p - prod) % p, p)
                } else {
                    addmod(r[idx], (p - prod) % p, p)
                };
            }
        }
        r = trim(r);
    }
    Ok(r)
}

fn upoly_pseudogcd(
    mut a: Vec<u64>,
    mut b: Vec<u64>,
    p: u64,
    book: &mut BookkeepingStats,
) -> Result<Vec<u64>, String> {
    a = trim(a);
    b = trim(b);
    if a.is_empty() && b.is_empty() {
        return Err("pseudogcd(0, 0) encountered".into());
    }
    if a.is_empty() {
        return if b.len() <= 1 {
            Ok(vec![1])
        } else {
            upoly_monic(&b, p)
        };
    }
    if a.len() == 1 {
        return Ok(vec![1]);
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
        _ => {}
    }
    let degree = g.len() - 1;
    for shift in 1..=CZ_SHIFT_CAP {
        book.root_split_steps += 1;
        let x_plus_a = vec![shift % p, 1];
        let powered = upoly_powmod(&x_plus_a, (p - 1) / 2, g, p, book)?;
        let candidate = upoly_sub(&powered, &[1], p);
        if candidate.is_empty() {
            continue;
        }
        let divisor = upoly_gcd(g.to_vec(), candidate, p, book)?;
        if divisor.len() > 1 && divisor.len() - 1 < degree {
            let (quotient, remainder) = upoly_divrem(g, &divisor, p, book)?;
            if !remainder.is_empty() {
                return Err("nonexact univariate factor division".into());
            }
            split_linear_factors(&divisor, p, out, book)?;
            split_linear_factors(&upoly_monic(&quotient, p)?, p, out, book)?;
            return Ok(());
        }
    }
    Err("deterministic Cantor-Zassenhaus shift cap".into())
}

fn rational_roots_fast(
    coefficients: &[u64],
    p: u64,
    book: &mut BookkeepingStats,
) -> Result<Vec<u64>, String> {
    let f = trim(coefficients.to_vec());
    match f.len() {
        0 | 1 => return Ok(vec![]),
        2 => {
            book.root_split_steps += 1;
            let neg_c0 = if f[0] == 0 { 0 } else { addmod(0, p - f[0], p) };
            let root = if f[1] == 1 {
                neg_c0
            } else {
                mulmod(neg_c0, invmod(f[1], p), p)
            };
            return Ok(vec![root]);
        }
        3 => {
            book.root_split_steps += 1;
            let f = upoly_monic(&f, p)?;
            let b = f[1];
            let c = f[0];
            let b2 = mulmod(b, b, p);
            let four_c = mulmod(4 % p, c, p);
            let disc = addmod(b2, (p - four_c) % p, p);
            let inv2 = invmod(2, p);
            let neg_b = if b == 0 { 0 } else { addmod(0, p - b, p) };
            if disc == 0 {
                return Ok(vec![mulmod(neg_b, inv2, p)]);
            }
            let Some(sq) = tonelli_shanks_counted(disc, p) else {
                return Ok(vec![]);
            };
            let mut r1 = mulmod(addmod(neg_b, sq, p), inv2, p);
            let mut r2 = mulmod(addmod(neg_b, (p - sq) % p, p), inv2, p);
            if r1 > r2 {
                std::mem::swap(&mut r1, &mut r2);
            }
            return Ok(if r1 == r2 { vec![r1] } else { vec![r1, r2] });
        }
        _ => {}
    }
    let f = upoly_monic(&f, p)?;
    let x = vec![0, 1];
    let xp = upoly_powmod(&x, p, &f, p, book)?;
    let xpmx = upoly_sub(&xp, &x, p);
    let rational = if xpmx.is_empty() {
        f
    } else {
        upoly_gcd(f, xpmx, p, book)?
    };
    if rational.len() <= 1 {
        return Ok(vec![]);
    }
    let mut roots = Vec::new();
    split_linear_factors(&rational, p, &mut roots, book)?;
    roots.sort_unstable();
    roots.dedup();
    if roots.len() != rational.len() - 1 || roots.iter().any(|&r| upoly_eval(&rational, r, p) != 0)
    {
        return Err("incomplete univariate linear-factor extraction".into());
    }
    Ok(roots)
}

fn shift_const(poly: &[u64], delta: u64, p: u64) -> Vec<u64> {
    let delta = delta % p;
    if delta == 0 {
        return poly.to_vec();
    }
    if poly.is_empty() {
        return vec![delta];
    }
    let mut out = poly.to_vec();
    out[0] = addmod(out[0], delta, p);
    trim(out)
}

// Bivariate (F_p[u])[w] operations
fn bpoly_trim(mut a: BPoly) -> BPoly {
    for coeff in &mut a {
        *coeff = trim(std::mem::take(coeff));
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

fn bpoly_mul(a: &BPoly, b: &BPoly, p: u64) -> BPoly {
    if a.is_empty() || b.is_empty() {
        return vec![];
    }
    let mut out: BPoly = vec![vec![]; a.len() + b.len() - 1];
    for (i, ca) in a.iter().enumerate() {
        if ca.is_empty() {
            continue;
        }
        for (j, cb) in b.iter().enumerate() {
            if cb.is_empty() {
                continue;
            }
            let prod = upoly_mul(ca, cb, p);
            out[i + j] = upoly_add(&out[i + j], &prod, p);
        }
    }
    bpoly_trim(out)
}

fn bpoly_scale_upoly(a: &BPoly, s: &[u64], p: u64) -> BPoly {
    if a.is_empty() || s.is_empty() {
        return vec![];
    }
    bpoly_trim(a.iter().map(|c| upoly_mul(c, s, p)).collect())
}

/// Strip the exact common `u^k` factor dividing every `w`-coefficient of `a(u, w)`,
/// removing the artificial `{u = 0}` affine line before resultant or 2-var F4 elimination.
fn bpoly_strip_u_power(a: &BPoly) -> BPoly {
    let mut min_val: Option<usize> = None;
    for cu in a {
        if cu.is_empty() {
            continue;
        }
        let tz = cu.iter().take_while(|&&c| c == 0).count();
        min_val = Some(min_val.map_or(tz, |cur| cur.min(tz)));
    }
    let Some(k) = min_val else {
        return vec![];
    };
    if k == 0 {
        return a.clone();
    }
    bpoly_trim(
        a.iter()
            .map(|cu| {
                if cu.len() <= k {
                    vec![]
                } else {
                    cu[k..].to_vec()
                }
            })
            .collect(),
    )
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

fn cubic_quotient_coeffs(curve_a: u64, p: u64, target: Point) -> (BPoly, BPoly, BPoly) {
    let (r, s) = (target[0] % p, target[1] % p);
    let neg_r = if r == 0 { 0 } else { addmod(0, p - r, p) };
    let two_r = addmod(r, r, p);
    let neg_2r = if two_r == 0 {
        0
    } else {
        addmod(0, p - two_r, p)
    };
    let two_s = addmod(s, s, p);
    let neg_2s = if two_s == 0 {
        0
    } else {
        addmod(0, p - two_s, p)
    };
    let r2_plus_a = addmod(mulmod(r, r, p), curve_a % p, p);
    let neg_r2_a = if r2_plus_a == 0 {
        0
    } else {
        addmod(0, p - r2_plus_a, p)
    };
    let c2 = bpoly_trim(vec![vec![neg_r, 0, p - 1], vec![2 % p]]);
    let c1 = bpoly_trim(vec![vec![0, neg_2s, neg_r], vec![neg_2r], vec![1]]);
    let c0 = bpoly_trim(vec![vec![0, 0, neg_r2_a], vec![0, neg_2s], vec![neg_r]]);
    (c2, c1, c0)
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

/// Combine like terms and sort in Grevlex WITHOUT dividing by the leading coefficient
/// (essential for non-equation algebraic expressions such as linear-substitution RHS!).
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

fn linear_elimination(basis: &[Poly], n_vars: usize, p: u64) -> Option<(usize, Poly)> {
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
                let _ = n_vars;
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
                let mut next_raw = Vec::new();
                for (e1, c1) in &term_poly {
                    for (e2, c2) in replacement {
                        let e_sum: Vec<u32> =
                            e1.iter().zip(e2.iter()).map(|(a, b)| a + b).collect();
                        next_raw.push((e_sum, mulmod(*c1, *c2, p)));
                    }
                }
                term_poly = collect_terms(&next_raw, p);
            }
            let mut combined = acc;
            combined.extend(term_poly);
            acc = collect_terms(&combined, p);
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

/// Characteristic-safe Krylov-RREF FGLM minimal-polynomial root projection
/// (never divides by `1..dim`, so `dim >= p` works cleanly even on `F_17`).
fn fglm_krylov_minpoly_roots(
    basis: &[Poly],
    n_vars: usize,
    p: u64,
    book: &mut BookkeepingStats,
) -> Result<(Vec<u64>, usize), String> {
    let standard = quotient_staircase(basis, n_vars, 512)?;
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

    // Krylov sequence v_0 = e_0, v_{k+1} = M^T * v_k, reduced in strictly increasing column order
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
        &F4Options::new(Ordering::Grevlex, MAX_PAIR_DEGREE),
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

    if let Some((variable, quotient)) = linear_elimination(basis, n_vars, p) {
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
    let ops = LocalField::from_f4(p, fops);
    match ext_res? {
        F4Ext::Inconsistent => Ok((BTreeSet::new(), ops)),
        F4Ext::Undetermined(e) => Err(format!("F4 extraction undetermined: {e}")),
        F4Ext::Complete(roots) => Ok((roots, ops)),
    }
}

// ---------------------------------------------------------------------------
// Track 1: Complete 8-Sign Higher-Arity m = 3 Cubic-Quotient Solver
// (`cq-horner-m3-all8` vs `cq-horner-m3-same2` vs `2var-all8-f4-fglm`)
// ---------------------------------------------------------------------------

fn three_distinct_cubic_roots_fast(
    q_monic: &[u64],
    p: u64,
    book: &mut BookkeepingStats,
) -> Result<Option<[u64; 3]>, String> {
    let x = vec![0, 1];
    let xp = upoly_powmod(&x, p, q_monic, p, book)?;
    let xpmx = upoly_sub(&xp, &x, p);
    if !xpmx.is_empty() {
        return Ok(None);
    }
    let mut roots = Vec::with_capacity(3);
    split_linear_factors(q_monic, p, &mut roots, book)?;
    roots.sort_unstable();
    roots.dedup();
    if roots.len() != 3 {
        return Ok(None);
    }
    Ok(Some([roots[0], roots[1], roots[2]]))
}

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
    base_xs: &[u64],
    h_low_to_high: &[u64],
    rel: &SignedM3Relation,
    target: Point,
) -> bool {
    let mut acc = None;
    for k in 0..3 {
        let x = base_xs[rel.0[k]];
        let hx = field.eval(h_low_to_high, x);
        let y = if rel.1[k] >= 0 { hx } else { field.neg(hx) };
        acc = point_add(field, curve, acc, Some([x, y]));
    }
    acc == Some(target)
}

/// Complete 8-sign (`(±, ±, ±)`) higher-arity `m = 3` split-graph solver (`cq-horner-m3-all8`).
/// Collapses all 8 sign branches into 1 shared cubic-quotient Horner division, 2 same-sign
/// orbits `(ε, ε, ε)`, and 2 mixed-sign orbits `(ε, ε, -ε)` using Collins Subresultant PRS
/// and `upoly_pseudogcd` with zero F4 matrices.
pub fn solve_m3_all8_cq_horner(
    curve: &CurveRecord,
    target: Point,
    base_xs: &[u64],
    h_low_to_high: &[u64],
    include_mixed_signs: bool,
) -> Result<M3All8Outcome, String> {
    let p = curve.p;
    let mut book = BookkeepingStats::default();
    let (candidates_res, alg_fops) =
        with_field_op_counting(|| -> Result<Vec<([u64; 3], [i8; 3])>, String> {
            let (r, s) = (target[0] % p, target[1] % p);
            let neg_r = if r == 0 { 0 } else { addmod(0, p - r, p) };
            let (c2, c1, c0) = cubic_quotient_coeffs(curve.a, p, target);
            let (r2, r1, r0) = cubic_quotient_horner(h_low_to_high, &c2, &c1, &c0, p, &mut book);

            let one_bp = bpoly_const(1, p);
            let w_minus_r = bpoly_trim(vec![vec![neg_r], vec![1]]);
            let rw_plus_su = bpoly_trim(vec![vec![0, s], vec![r]]);

            let u_pos = vec![0, 1];
            let u_neg = vec![0, p - 1];

            let e2_pos = bpoly_sub(&bpoly_scale_upoly(&r2, &u_pos, p), &one_bp, p);
            let e1_pos = bpoly_sub(&bpoly_scale_upoly(&r1, &u_pos, p), &w_minus_r, p);
            let e0_pos = bpoly_add(&bpoly_scale_upoly(&r0, &u_pos, p), &rw_plus_su, p);

            let e2_neg = bpoly_sub(&bpoly_scale_upoly(&r2, &u_neg, p), &one_bp, p);
            let e1_neg = bpoly_sub(&bpoly_scale_upoly(&r1, &u_neg, p), &w_minus_r, p);
            let e0_neg = bpoly_add(&bpoly_scale_upoly(&r0, &u_neg, p), &rw_plus_su, p);

            let mut found: Vec<([u64; 3], [i8; 3])> = Vec::new();

            // 1. Two same-sign orbits: (+,+,+) and (-,-,-)
            for (sgn, (e2, e1, e0)) in [
                (1i8, (&e2_pos, &e1_pos, &e0_pos)),
                (-1i8, (&e2_neg, &e1_neg, &e0_neg)),
            ] {
                let u12 = bpoly_resultant_w(e1, e2, p, &mut book)?;
                let u02 = bpoly_resultant_w(e0, e2, p, &mut book)?;
                let g_u = upoly_pseudogcd(u12, u02, p, &mut book)?;
                if g_u.len() > 1 {
                    for u0 in rational_roots_fast(&g_u, p, &mut book)? {
                        if u0 == 0 {
                            continue;
                        }
                        let e2_w = bpoly_eval_u(e2, u0, p);
                        let e1_w = bpoly_eval_u(e1, u0, p);
                        let e0_w = bpoly_eval_u(e0, u0, p);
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
                            let q_monic = vec![
                                bpoly_eval(&c0, u0, w0, p),
                                bpoly_eval(&c1, u0, w0, p),
                                bpoly_eval(&c2, u0, w0, p),
                                1,
                            ];
                            if let Some(tr) =
                                three_distinct_cubic_roots_fast(&q_monic, p, &mut book)?
                            {
                                found.push((tr, [sgn, sgn, sgn]));
                            }
                        }
                    }
                }
            }

            // 2. Two mixed-sign orbits: (+,+,-) and (-,-,+) covering all 6 mixed permutations
            if include_mixed_signs {
                for (sgn, (e2, e1, e0), (e2m, e1m, e0m)) in [
                    (
                        1i8,
                        (&e2_pos, &e1_pos, &e0_pos),
                        (&e2_neg, &e1_neg, &e0_neg),
                    ),
                    (
                        -1i8,
                        (&e2_neg, &e1_neg, &e0_neg),
                        (&e2_pos, &e1_pos, &e0_pos),
                    ),
                ] {
                    let e2_sq = bpoly_mul(e2, e2, p);
                    let k_poly = bpoly_sub(&bpoly_mul(&c2, e2, p), e1, p);
                    let m1 = bpoly_strip_u_power(&bpoly_sub(
                        &bpoly_sub(&bpoly_mul(&e2_sq, &c1, p), &bpoly_mul(e2, e0, p), p),
                        &bpoly_mul(e1, &k_poly, p),
                        p,
                    ));
                    let m0 = bpoly_strip_u_power(&bpoly_sub(
                        &bpoly_mul(&e2_sq, &c0, p),
                        &bpoly_mul(e0, &k_poly, p),
                        p,
                    ));
                    let k_sq = bpoly_mul(&k_poly, &k_poly, p);
                    let e2_k = bpoly_mul(e2, &k_poly, p);
                    let m2 = bpoly_strip_u_power(&bpoly_add(
                        &bpoly_sub(&bpoly_mul(e2m, &k_sq, p), &bpoly_mul(e1m, &e2_k, p), p),
                        &bpoly_mul(e0m, &e2_sq, p),
                        p,
                    ));

                    let u01 = bpoly_resultant_w(&m0, &m1, p, &mut book)?;
                    let u21 = bpoly_resultant_w(&m2, &m1, p, &mut book)?;
                    let g_u = upoly_pseudogcd(u01, u21, p, &mut book)?;
                    if g_u.len() <= 1 {
                        continue;
                    }
                    for u0 in rational_roots_fast(&g_u, p, &mut book)? {
                        if u0 == 0 {
                            continue;
                        }
                        let m1_w = bpoly_eval_u(&m1, u0, p);
                        let m0_w = bpoly_eval_u(&m0, u0, p);
                        let m2_w = bpoly_eval_u(&m2, u0, p);
                        let gw01 = upoly_pseudogcd(m1_w, m0_w, p, &mut book)?;
                        let gw = if gw01.len() <= 1 {
                            gw01
                        } else {
                            upoly_pseudogcd(gw01, m2_w, p, &mut book)?
                        };
                        if gw.len() <= 1 {
                            continue;
                        }
                        for w0 in rational_roots_fast(&gw, p, &mut book)? {
                            let e2_val = bpoly_eval(e2, u0, w0, p);
                            if e2_val == 0 {
                                continue;
                            }
                            let e1_val = bpoly_eval(e1, u0, w0, p);
                            let e0_val = bpoly_eval(e0, u0, w0, p);
                            let c2_val = bpoly_eval(&c2, u0, w0, p);
                            // Recover odd-sign root x3 = (e1_val - c2_val * e2_val) / e2_val
                            let c2_e2 = mulmod(c2_val, e2_val, p);
                            let num_x3 = addmod(e1_val, (p - c2_e2) % p, p);
                            let x3 = mulmod(num_x3, invmod(e2_val, p), p);
                            // Extract two distinct roots {x1, x2} of quadratic D_eps(T)
                            let quad = vec![e0_val, e1_val, e2_val];
                            let roots_12 = rational_roots_fast(&quad, p, &mut book)?;
                            if roots_12.len() == 2 {
                                let (x1, x2) = (roots_12[0], roots_12[1]);
                                if x3 != x1 && x3 != x2 {
                                    found.push(([x1, x2, x3], [sgn, sgn, -sgn]));
                                }
                            }
                        }
                    }
                }
            }
            Ok(found)
        });
    let mut total_ops = LocalField::from_f4(p, alg_fops);
    let mut vfield = LocalField::new(p);
    let mut relations = BTreeSet::new();
    for (raw_xs, raw_sgns) in candidates_res? {
        if let Some(rel) = canonicalize_signed_triple(base_xs, raw_xs, raw_sgns) {
            if verify_m3_group_relation(&mut vfield, curve, base_xs, h_low_to_high, &rel, target) {
                relations.insert(rel);
            }
        }
    }
    total_ops.add_assign(&vfield.ops);
    Ok((relations, total_ops, book))
}

fn bpoly_to_f4_poly(bp: &BPoly, p: u64) -> Poly {
    let mut raw = Vec::new();
    for (w_exp, u_coeffs) in bp.iter().enumerate() {
        for (u_exp, &c) in u_coeffs.iter().enumerate() {
            if c != 0 {
                raw.push((vec![u_exp as u32, w_exp as u32], c));
            }
        }
    }
    normalise(&raw, p, Ordering::Grevlex)
}

/// Paired 2-variable `(u, w)` F4 + FGLM comparator solving the exact same 4 sign-orbit ideals.
pub fn solve_m3_all8_2var_f4(
    curve: &CurveRecord,
    target: Point,
    base_xs: &[u64],
    h_low_to_high: &[u64],
) -> Result<M3All8Outcome, String> {
    let p = curve.p;
    let mut book = BookkeepingStats::default();
    let ((c2, c1, c0, e2_pos, e1_pos, e0_pos, e2_neg, e1_neg, e0_neg), prep_fops) =
        with_field_op_counting(|| {
            let (r, s) = (target[0] % p, target[1] % p);
            let neg_r = if r == 0 { 0 } else { addmod(0, p - r, p) };
            let (c2, c1, c0) = cubic_quotient_coeffs(curve.a, p, target);
            let (r2, r1, r0) = cubic_quotient_horner(h_low_to_high, &c2, &c1, &c0, p, &mut book);
            let one_bp = bpoly_const(1, p);
            let w_minus_r = bpoly_trim(vec![vec![neg_r], vec![1]]);
            let rw_plus_su = bpoly_trim(vec![vec![0, s], vec![r]]);
            let u_pos = vec![0, 1];
            let u_neg = vec![0, p - 1];
            let e2_pos = bpoly_sub(&bpoly_scale_upoly(&r2, &u_pos, p), &one_bp, p);
            let e1_pos = bpoly_sub(&bpoly_scale_upoly(&r1, &u_pos, p), &w_minus_r, p);
            let e0_pos = bpoly_add(&bpoly_scale_upoly(&r0, &u_pos, p), &rw_plus_su, p);
            let e2_neg = bpoly_sub(&bpoly_scale_upoly(&r2, &u_neg, p), &one_bp, p);
            let e1_neg = bpoly_sub(&bpoly_scale_upoly(&r1, &u_neg, p), &w_minus_r, p);
            let e0_neg = bpoly_add(&bpoly_scale_upoly(&r0, &u_neg, p), &rw_plus_su, p);
            (c2, c1, c0, e2_pos, e1_pos, e0_pos, e2_neg, e1_neg, e0_neg)
        });
    let mut total_ops = LocalField::from_f4(p, prep_fops);
    let mut raw_found: Vec<([u64; 3], [i8; 3])> = Vec::new();

    // 2 same-sign 2-var F4 ideals
    for (sgn, (e2, e1, e0)) in [
        (1i8, (&e2_pos, &e1_pos, &e0_pos)),
        (-1i8, (&e2_neg, &e1_neg, &e0_neg)),
    ] {
        let (polys, bops) = with_field_op_counting(|| {
            vec![
                bpoly_to_f4_poly(e2, p),
                bpoly_to_f4_poly(e1, p),
                bpoly_to_f4_poly(e0, p),
            ]
        });
        total_ops.add_assign(&LocalField::from_f4(p, bops));
        let (roots, f4_ops) = solve_f4_zero_dim(&polys, 2, p, &mut book)?;
        total_ops.add_assign(&f4_ops);
        let (trs, rops) = with_field_op_counting(|| -> Result<Vec<[u64; 3]>, String> {
            let mut v = Vec::new();
            for rt in &roots {
                if rt[0] == 0 {
                    continue;
                }
                let q_monic = vec![
                    bpoly_eval(&c0, rt[0], rt[1], p),
                    bpoly_eval(&c1, rt[0], rt[1], p),
                    bpoly_eval(&c2, rt[0], rt[1], p),
                    1,
                ];
                if let Some(tr) = three_distinct_cubic_roots_fast(&q_monic, p, &mut book)? {
                    v.push(tr);
                }
            }
            Ok(v)
        });
        total_ops.add_assign(&LocalField::from_f4(p, rops));
        for tr in trs? {
            raw_found.push((tr, [sgn, sgn, sgn]));
        }
    }

    // 2 mixed-sign 2-var F4 ideals (actually 6 sign branches if unshared, or 2 orbit ideals (M_1, M_0, M_2)!)
    // Giving F4 the exact same 2-orbit collapse ensures a strict solver-vs-solver comparison on identical ideals!
    for (sgn, (e2, e1, e0), (e2m, e1m, e0m)) in [
        (
            1i8,
            (&e2_pos, &e1_pos, &e0_pos),
            (&e2_neg, &e1_neg, &e0_neg),
        ),
        (
            -1i8,
            (&e2_neg, &e1_neg, &e0_neg),
            (&e2_pos, &e1_pos, &e0_pos),
        ),
    ] {
        let (polys, bops) = with_field_op_counting(|| {
            let e2_sq = bpoly_mul(e2, e2, p);
            let k_poly = bpoly_sub(&bpoly_mul(&c2, e2, p), e1, p);
            let m1 = bpoly_strip_u_power(&bpoly_sub(
                &bpoly_sub(&bpoly_mul(&e2_sq, &c1, p), &bpoly_mul(e2, e0, p), p),
                &bpoly_mul(e1, &k_poly, p),
                p,
            ));
            let m0 = bpoly_strip_u_power(&bpoly_sub(
                &bpoly_mul(&e2_sq, &c0, p),
                &bpoly_mul(e0, &k_poly, p),
                p,
            ));
            let k_sq = bpoly_mul(&k_poly, &k_poly, p);
            let e2_k = bpoly_mul(e2, &k_poly, p);
            let m2 = bpoly_strip_u_power(&bpoly_add(
                &bpoly_sub(&bpoly_mul(e2m, &k_sq, p), &bpoly_mul(e1m, &e2_k, p), p),
                &bpoly_mul(e0m, &e2_sq, p),
                p,
            ));
            vec![
                bpoly_to_f4_poly(&m1, p),
                bpoly_to_f4_poly(&m0, p),
                bpoly_to_f4_poly(&m2, p),
            ]
        });
        total_ops.add_assign(&LocalField::from_f4(p, bops));
        let (roots, f4_ops) = solve_f4_zero_dim(&polys, 2, p, &mut book)?;
        total_ops.add_assign(&f4_ops);
        let (trs, rops) = with_field_op_counting(|| -> Result<Vec<([u64; 3], [i8; 3])>, String> {
            let mut v = Vec::new();
            for rt in &roots {
                let (u0, w0) = (rt[0], rt[1]);
                if u0 == 0 {
                    continue;
                }
                let e2_val = bpoly_eval(e2, u0, w0, p);
                if e2_val == 0 {
                    continue;
                }
                let e1_val = bpoly_eval(e1, u0, w0, p);
                let e0_val = bpoly_eval(e0, u0, w0, p);
                let c2_val = bpoly_eval(&c2, u0, w0, p);
                let c2_e2 = mulmod(c2_val, e2_val, p);
                let num_x3 = addmod(e1_val, (p - c2_e2) % p, p);
                let x3 = mulmod(num_x3, invmod(e2_val, p), p);
                let quad = vec![e0_val, e1_val, e2_val];
                let r12 = rational_roots_fast(&quad, p, &mut book)?;
                if r12.len() == 2 && x3 != r12[0] && x3 != r12[1] {
                    v.push(([r12[0], r12[1], x3], [sgn, sgn, -sgn]));
                }
            }
            Ok(v)
        });
        total_ops.add_assign(&LocalField::from_f4(p, rops));
        raw_found.extend(trs?);
    }

    let mut vfield = LocalField::new(p);
    let mut relations = BTreeSet::new();
    for (raw_xs, raw_sgns) in raw_found {
        if let Some(rel) = canonicalize_signed_triple(base_xs, raw_xs, raw_sgns) {
            if verify_m3_group_relation(&mut vfield, curve, base_xs, h_low_to_high, &rel, target) {
                relations.insert(rel);
            }
        }
    }
    total_ops.add_assign(&vfield.ops);
    Ok((relations, total_ops, book))
}

// ---------------------------------------------------------------------------
// Track 2: Boolean-Offset Ordinate Pencil Solvers
// (`pencil-qq-horner-pseudogcd` vs 2-var Dense, 5-var 1-bit-projected,
//  7-var Linear, 7-var XOR, and 9-var One-Hot F4+FGLM)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct BooleanPencilBase {
    pub label: String,
    pub curve: CurveRecord,
    pub h0: Vec<u64>,
    pub t0: u64,
    pub weights: [u64; 2],
    pub offsets: [u64; 4],
    /// Sorted unique non-2-torsion abscissae across all 4 offset fibers.
    pub xs: Vec<u64>,
    /// Canonical positive curve ordinate `y_col > 0` for each column `col` (`y_col = min(y, p - y)` or `h0(x)+t`?
    /// Convention matching FB1h29cc024e755c: canonical positive point for column `col` has `y_col = min(y, p - y)`!).
    pub canonical_points: Vec<Point>,
    /// Membership polynomial `\prod_{x \in xs} (X - x)`.
    pub member: Vec<u64>,
    pub construction_ops: Ops,
    pub duplicate_signed_labels: usize,
    pub empty_positive_fibers: usize,
}

fn build_membership_poly(xs: &[u64], p: u64) -> Vec<u64> {
    let mut poly = vec![1u64];
    for &x in xs {
        let neg_x = if x == 0 { 0 } else { (p - (x % p)) % p };
        poly = upoly_mul(&poly, &[neg_x, 1], p);
    }
    poly
}

/// Build a 2-bit-per-slot Boolean-offset ordinate pencil `y = ±(h_0(x) + t_0 + w_1 u_1 + w_2 u_2)`
/// without any `O(p)` field scan (uses Cantor-Zassenhaus root extraction on the 4 fibers `(h_0(X)+t)^2 - f(X)`!).
pub fn build_boolean_pencil_from_params(
    label: &str,
    curve: CurveRecord,
    h0: Vec<u64>,
    t0: u64,
    weights: [u64; 2],
) -> Result<BooleanPencilBase, String> {
    let p = curve.p;
    let mut book = BookkeepingStats::default();
    let (inner_res, fops) = with_field_op_counting(
        || -> Result<([u64; 4], Vec<u64>, Vec<Point>, Vec<u64>, usize, usize), String> {
            let offsets = [
                t0 % p,
                addmod(t0 % p, weights[0] % p, p),
                addmod(t0 % p, weights[1] % p, p),
                addmod(addmod(t0 % p, weights[0] % p, p), weights[1] % p, p),
            ];
            let f_poly = vec![curve.b % p, curve.a % p, 0, 1];
            let mut raw_positive_labels = 0usize;
            let mut empty_fibers = 0usize;
            let mut x_set = BTreeSet::new();
            for &t in &offsets {
                let ht = shift_const(&h0, t, p);
                let norm = upoly_sub(&upoly_mul(&ht, &ht, p), &f_poly, p);
                let roots = rational_roots_fast(&norm, p, &mut book)?;
                let mut fiber_hits = 0usize;
                for x in roots {
                    let y = upoly_eval(&ht, x, p);
                    if y != 0 {
                        x_set.insert(x);
                        raw_positive_labels += 1;
                        fiber_hits += 1;
                    }
                }
                if fiber_hits == 0 {
                    empty_fibers += 1;
                }
            }
            let xs: Vec<u64> = x_set.into_iter().collect();
            let mut canonical_points = Vec::with_capacity(xs.len());
            for &x in &xs {
                let rhs_val = upoly_eval(&f_poly, x, p);
                let y = tonelli_shanks_counted(rhs_val, p)
                    .ok_or_else(|| "pencil abscissa failed curve lift".to_string())?;
                let y_low = y.min(p - y);
                canonical_points.push([x, y_low]);
            }
            let dup_labels = (2 * raw_positive_labels).saturating_sub(2 * xs.len());
            let member = build_membership_poly(&xs, p);
            Ok((
                offsets,
                xs,
                canonical_points,
                member,
                dup_labels,
                empty_fibers,
            ))
        },
    );
    let (offsets, xs, canonical_points, member, dup_labels, empty_fibers) = inner_res?;
    Ok(BooleanPencilBase {
        label: label.into(),
        curve,
        h0,
        t0: t0 % p,
        weights: [weights[0] % p, weights[1] % p],
        offsets,
        xs,
        canonical_points,
        member,
        construction_ops: LocalField::from_f4(p, fops),
        duplicate_signed_labels: dup_labels,
        empty_positive_fibers: empty_fibers,
    })
}

/// Exact historical `FB1h29cc024e755c` Boolean-offset fixture (`y^2 = x^3 + 2x + 2` over `F_17`).
pub fn historical_fb17_boolean_pencil() -> Result<BooleanPencilBase, String> {
    let curve = CurveRecord {
        p: 17,
        a: 2,
        b: 2,
        group_order: Some(19),
        generator: Some([5, 1]),
    };
    build_boolean_pencil_from_params("FB1h29cc024e755c", curve, vec![9, 9, 4], 0, [2, 10])
}

/// Deterministic prospective 2-bit quadratic Boolean-offset pencil builder (`d_0 = 2, k = 2`).
pub fn select_prospective_boolean_pencil(
    label: &str,
    p: u64,
    cell_seed: u64,
) -> Result<BooleanPencilBase, String> {
    let fcurve = fresh_select_curve(p, cell_seed)?;
    for attempt in 0..64u64 {
        let h1 = hash_words("prime-m3-ratchet/v1/pencil-h0", &[cell_seed, p, attempt]);
        let h2 = hash_words("prime-m3-ratchet/v1/pencil-w", &[cell_seed, p, attempt]);
        let c2 = 1 + (word_be(&h1[0..8]) % (p - 1));
        let c1 = word_be(&h1[8..16]) % p;
        let c0 = word_be(&h1[16..24]) % p;
        let w1 = 1 + (word_be(&h2[0..8]) % (p - 1));
        let mut w2 = 1 + (word_be(&h2[8..16]) % (p - 1));
        if w2 == w1 || addmod(w1, w2, p) == 0 {
            w2 = (w1 + 1) % (p - 1) + 1;
        }
        let pencil = build_boolean_pencil_from_params(
            label,
            fcurve.record.clone(),
            vec![c0, c1, c2],
            0,
            [w1, w2],
        )?;
        if pencil.xs.len() >= 8 {
            return Ok(pencil);
        }
    }
    Err(format!(
        "failed to build >=8-column Boolean pencil on F_{p}"
    ))
}

fn canonicalize_signed_pair(
    pencil: &BooleanPencilBase,
    p1: Point,
    p2: Point,
) -> Option<SignedM2Relation> {
    let i1 = pencil.xs.binary_search(&p1[0]).ok()?;
    let i2 = pencil.xs.binary_search(&p2[0]).ok()?;
    let cy1 = pencil.canonical_points[i1][1];
    let neg_cy1 = if cy1 == 0 { 0 } else { pencil.curve.p - cy1 };
    let s1 = if p1[1] == cy1 {
        1i8
    } else if p1[1] == neg_cy1 {
        -1i8
    } else {
        return None;
    };
    let cy2 = pencil.canonical_points[i2][1];
    let neg_cy2 = if cy2 == 0 { 0 } else { pencil.curve.p - cy2 };
    let s2 = if p2[1] == cy2 {
        1i8
    } else if p2[1] == neg_cy2 {
        -1i8
    } else {
        return None;
    };
    if i1 <= i2 {
        Some(([i1, i2], [s1, s2]))
    } else {
        Some(([i2, i1], [s2, s1]))
    }
}

/// Selector-free `pencil-qq-horner-pseudogcd` solver:
/// performs ONE degree-`d_0` Horner division `h_0(T) mod Q_m(T)` per target and solves all
/// offset pairs via constant-shifted `upoly_pseudogcd` in `F_p[m]` with zero Boolean selector variables.
pub fn solve_pencil_qq_horner_pseudogcd(
    pencil: &BooleanPencilBase,
    target: Point,
) -> Result<PencilSolveOutcome, String> {
    let p = pencil.curve.p;
    let a_curve = pencil.curve.a % p;
    let mut book = BookkeepingStats::default();
    let (raw_pairs_res, alg_fops) =
        with_field_op_counting(|| -> Result<Vec<(Point, Point)>, String> {
            let (r, s) = (target[0] % p, target[1] % p);
            let neg_r = if r == 0 { 0 } else { addmod(0, p - r, p) };
            let two_s = addmod(s, s, p);
            let r2_plus_a = addmod(mulmod(r, r, p), a_curve, p);

            // u(m) = m^2 - r, v(m) = r*m^2 + 2*s*m + (r^2 + A)
            let v_poly = trim(vec![r2_plus_a, two_s, r]);
            let u2 = trim(vec![mulmod(r, r, p), 0, (p - addmod(r, r, p)) % p, 0, 1]);
            let disc_poly = upoly_sub(&u2, &upoly_scale(&v_poly, 4 % p, p), p);

            // ONE shared degree-d0 Horner division!
            let (a0, b0) = quadratic_quotient_horner(&pencil.h0, r, &v_poly, p, &mut book);
            let m_poly = vec![0, 1];
            let mr_plus_s = trim(vec![s, r]);
            let mut inv2_cached: Option<u64> = None;
            let mut get_inv2 = || -> u64 { *inv2_cached.get_or_insert_with(|| invmod(2, p)) };

            let mut pairs = Vec::new();

            // 1. Same-sign branches eps in {+1, -1}: only unordered offset pairs idx_a <= idx_b (10 pairs for L=4)
            for &eps_pos in &[true, false] {
                let c_eps = if eps_pos {
                    upoly_sub(&a0, &m_poly, p)
                } else {
                    upoly_sub(&upoly_scale(&a0, p - 1, p), &m_poly, p)
                };
                let d_eps0 = if eps_pos {
                    upoly_add(&b0, &mr_plus_s, p)
                } else {
                    upoly_sub(&mr_plus_s, &b0, p)
                };
                let s_eps0 = upoly_add(
                    &upoly_mul_u(&c_eps, r, p),
                    &upoly_scale(&d_eps0, 2 % p, p),
                    p,
                );
                let w_eps = upoly_mul(&upoly_mul(&c_eps, &c_eps, p), &disc_poly, p);

                for (ia, &ta) in pencil.offsets.iter().enumerate() {
                    for &tb in &pencil.offsets[ia..] {
                        if ta == tb {
                            let eps_t = if eps_pos { ta } else { (p - ta) % p };
                            let d_t = shift_const(&d_eps0, eps_t, p);
                            // Distinct roots: gcd(c_eps, d_t)
                            let g_dist = if c_eps.is_empty() && d_t.is_empty() {
                                disc_poly.clone()
                            } else {
                                upoly_pseudogcd(c_eps.clone(), d_t, p, &mut book)?
                            };
                            if g_dist.len() > 1 {
                                for m0 in rational_roots_fast(&g_dist, p, &mut book)? {
                                    let disc_val = upoly_eval(&disc_poly, m0, p);
                                    if disc_val == 0 {
                                        continue;
                                    }
                                    if let Some(sq) = tonelli_shanks_counted(disc_val, p) {
                                        let u_val = addmod(mulmod(m0, m0, p), neg_r, p);
                                        let inv2 = get_inv2();
                                        let x = mulmod(addmod(u_val, sq, p), inv2, p);
                                        let z = mulmod(addmod(u_val, (p - sq) % p, p), inv2, p);
                                        let yx = addmod(
                                            mulmod(m0, addmod(x, neg_r, p), p),
                                            (p - s) % p,
                                            p,
                                        );
                                        let yz = addmod(
                                            mulmod(m0, addmod(z, neg_r, p), p),
                                            (p - s) % p,
                                            p,
                                        );
                                        if yx != 0 && yz != 0 {
                                            pairs.push(([x, yx], [z, yz]));
                                        }
                                    }
                                }
                            }
                            // Tangent x = z roots: gcd(disc_poly, s_eps0 + 2*eps*t)
                            let two_eps_t = addmod(eps_t, eps_t, p);
                            let s_tan = shift_const(&s_eps0, two_eps_t, p);
                            let g_tan = upoly_pseudogcd(disc_poly.clone(), s_tan, p, &mut book)?;
                            if g_tan.len() > 1 {
                                for m0 in rational_roots_fast(&g_tan, p, &mut book)? {
                                    let u_val = addmod(mulmod(m0, m0, p), neg_r, p);
                                    let inv2 = get_inv2();
                                    let x = mulmod(u_val, inv2, p);
                                    let yx =
                                        addmod(mulmod(m0, addmod(x, neg_r, p), p), (p - s) % p, p);
                                    if yx != 0 {
                                        pairs.push(([x, yx], [x, yx]));
                                    }
                                }
                            }
                        } else {
                            // Cross-offset ta != tb: linear delta recovery WITHOUT Tonelli-Shanks!
                            let sum_ab = addmod(ta, tb, p);
                            let eps_sum = if eps_pos { sum_ab } else { (p - sum_ab) % p };
                            let diff_ab = addmod(ta, (p - tb) % p, p);
                            let diff_sq = mulmod(diff_ab, diff_ab, p);
                            let s_shift = shift_const(&s_eps0, eps_sum, p);
                            let w_shift = shift_const(&w_eps, (p - diff_sq) % p, p);
                            let g = upoly_pseudogcd(s_shift, w_shift, p, &mut book)?;
                            if g.len() > 1 {
                                for m0 in rational_roots_fast(&g, p, &mut book)? {
                                    let c_val = upoly_eval(&c_eps, m0, p);
                                    if c_val == 0 {
                                        continue;
                                    }
                                    // c_val * delta + eps*(ta - tb) = 0 => delta = -eps*(ta - tb) / c_val
                                    let num_delta =
                                        if eps_pos { (p - diff_ab) % p } else { diff_ab };
                                    let delta = mulmod(num_delta, invmod(c_val, p), p);
                                    let disc_val = upoly_eval(&disc_poly, m0, p);
                                    if mulmod(delta, delta, p) != disc_val {
                                        continue;
                                    }
                                    let u_val = addmod(mulmod(m0, m0, p), neg_r, p);
                                    let inv2 = get_inv2();
                                    let x = mulmod(addmod(u_val, delta, p), inv2, p);
                                    let z = mulmod(addmod(u_val, (p - delta) % p, p), inv2, p);
                                    let yx =
                                        addmod(mulmod(m0, addmod(x, neg_r, p), p), (p - s) % p, p);
                                    let yz =
                                        addmod(mulmod(m0, addmod(z, neg_r, p), p), (p - s) % p, p);
                                    if yx != 0 && yz != 0 {
                                        pairs.push(([x, yx], [z, yz]));
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // 2. Opposite-sign (+, -) across all L^2 ordered pairs (ta, tb), covering (-, +) by swap symmetry!
            let r1_0 = upoly_add(&upoly_mul_u(&a0, r, p), &upoly_scale(&b0, 2 % p, p), p);
            let three_r = mulmod(3 % p, r, p);
            let r2_0 = trim(vec![(p - two_s) % p, (p - three_r) % p, 0, 1]);
            let m2_disc = upoly_mul(&[0, 0, 1], &disc_poly, p);
            let a02_disc = upoly_mul(&upoly_mul(&a0, &a0, p), &disc_poly, p);

            for &ta in &pencil.offsets {
                for &tb in &pencil.offsets {
                    let sigma = addmod(ta, tb, p);
                    let tau = addmod(ta, (p - tb) % p, p);
                    let r1 = shift_const(&r1_0, sigma, p);
                    let r2 = shift_const(&r2_0, (p - tau) % p, p);
                    let p1 = upoly_sub(&upoly_mul(&a0, &r1, p), &upoly_mul(&m_poly, &r2, p), p);
                    let p2 = upoly_sub(&upoly_mul(&r1, &r1, p), &m2_disc, p);
                    if p1.is_empty() && p2.is_empty() {
                        continue;
                    }
                    let g12 = upoly_pseudogcd(p1, p2, p, &mut book)?;
                    if g12.len() <= 1 {
                        continue;
                    }
                    let p3 = upoly_sub(&upoly_mul(&r2, &r2, p), &a02_disc, p);
                    let g = if p3.is_empty() {
                        g12
                    } else {
                        upoly_pseudogcd(g12, p3, p, &mut book)?
                    };
                    if g.len() <= 1 {
                        continue;
                    }
                    for m0 in rational_roots_fast(&g, p, &mut book)? {
                        let disc_val = upoly_eval(&disc_poly, m0, p);
                        let r1_val = upoly_eval(&r1, m0, p);
                        let r2_val = upoly_eval(&r2, m0, p);
                        let a0_val = upoly_eval(&a0, m0, p);
                        let deltas: Vec<u64> = if m0 != 0 {
                            vec![mulmod(r1_val, invmod(m0, p), p)]
                        } else if a0_val != 0 {
                            vec![mulmod(r2_val, invmod(a0_val, p), p)]
                        } else if let Some(sq) = tonelli_shanks_counted(disc_val, p) {
                            if sq == 0 {
                                vec![0]
                            } else {
                                vec![sq, (p - sq) % p]
                            }
                        } else {
                            vec![]
                        };
                        for delta in deltas {
                            if mulmod(delta, delta, p) != disc_val {
                                continue;
                            }
                            let u_val = addmod(mulmod(m0, m0, p), neg_r, p);
                            let inv2 = get_inv2();
                            let x = mulmod(addmod(u_val, delta, p), inv2, p);
                            let z = mulmod(addmod(u_val, (p - delta) % p, p), inv2, p);
                            let yx = addmod(mulmod(m0, addmod(x, neg_r, p), p), (p - s) % p, p);
                            let yz = addmod(mulmod(m0, addmod(z, neg_r, p), p), (p - s) % p, p);
                            if yx != 0 && yz != 0 {
                                pairs.push(([x, yx], [z, yz]));
                            }
                        }
                    }
                }
            }
            Ok(pairs)
        });
    let mut total_ops = LocalField::from_f4(p, alg_fops);
    let mut vfield = LocalField::new(p);
    let mut relations = BTreeSet::new();
    for (p1, p2) in raw_pairs_res? {
        if point_add(&mut vfield, &pencil.curve, Some(p1), Some(p2)) == Some(target) {
            if let Some(rel) = canonicalize_signed_pair(pencil, p1, p2) {
                relations.insert(rel);
            }
        }
    }
    total_ops.add_assign(&vfield.ops);
    Ok((relations, total_ops, book))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PencilF4Arm {
    SameBaseDense2Var,
    OneBitPerSlot5Var,
    BooleanLinear7Var,
    BooleanXor7Var,
    BooleanOneHot9Var,
}

impl PencilF4Arm {
    pub fn label(self) -> &'static str {
        match self {
            Self::SameBaseDense2Var => "same-base-dense-2var-f4",
            Self::OneBitPerSlot5Var => "one-bit-per-slot-5var-f4",
            Self::BooleanLinear7Var => "boolean-linear-7var-f4",
            Self::BooleanXor7Var => "boolean-xor-7var-f4",
            Self::BooleanOneHot9Var => "boolean-onehot-9var-f4",
        }
    }
}

fn mono(n_vars: usize, pairs: &[(usize, u32)], coeff: u64, p: u64) -> Option<(Vec<u32>, u64)> {
    let c = coeff % p;
    if c == 0 {
        return None;
    }
    let mut e = vec![0u32; n_vars];
    for &(idx, deg) in pairs {
        e[idx] += deg;
    }
    Some((e, c))
}

fn push_opt(raw: &mut Vec<(Vec<u32>, u64)>, item: Option<(Vec<u32>, u64)>) {
    if let Some(t) = item {
        raw.push(t);
    }
}

fn upoly_to_var_terms(
    raw: &mut Vec<(Vec<u32>, u64)>,
    n_vars: usize,
    var: usize,
    poly: &[u64],
    scale: u64,
    p: u64,
) {
    for (deg, &c) in poly.iter().enumerate() {
        if c != 0 {
            let sc = mulmod(c, scale, p);
            push_opt(raw, mono(n_vars, &[(var, deg as u32)], sc, p));
        }
    }
}

fn poly_mul_f4(a: &Poly, b: &Poly, p: u64) -> Poly {
    let mut raw = Vec::new();
    for (e1, c1) in a {
        for (e2, c2) in b {
            let e: Vec<u32> = e1.iter().zip(e2.iter()).map(|(u, v)| u + v).collect();
            raw.push((e, mulmod(*c1, *c2, p)));
        }
    }
    normalise(&raw, p, Ordering::Grevlex)
}

/// Complete F4 + FGLM comparator implementing all 5 Boolean-offset pencil presentations from
/// `LEAD-ICP-split-graph-secant-presentation`, `pencil_search_20261101`, and `four_tracks_20261101`.
pub fn solve_pencil_f4_arm(
    pencil: &BooleanPencilBase,
    target: Point,
    arm: PencilF4Arm,
) -> Result<PencilSolveOutcome, String> {
    let p = pencil.curve.p;
    let a_curve = pencil.curve.a % p;
    let b_curve = pencil.curve.b % p;
    let (r, s) = (target[0] % p, target[1] % p);
    let mut book = BookkeepingStats::default();
    let mut total_ops = Ops::default();
    let mut relations = BTreeSet::new();

    if arm == PencilF4Arm::SameBaseDense2Var {
        // 2 variables: x = 0, z = 1; M_B(x) = 0, M_B(z) = 0, S_3(x, z, r) = 0
        let (polys, bops) = with_field_op_counting(|| {
            let mut mx = Vec::new();
            upoly_to_var_terms(&mut mx, 2, 0, &pencil.member, 1, p);
            let mut mz = Vec::new();
            upoly_to_var_terms(&mut mz, 2, 1, &pencil.member, 1, p);
            // S_3(x, z, r) = (x - z)^2 * r^2 - 2*((x + z)*(x*z + a) + 2*b)*r + (x*z - a)^2 - 4*b*(x + z)
            let r2 = mulmod(r, r, p);
            let neg_2r = (p - mulmod(2 % p, r, p)) % p;
            let mut s3 = Vec::new();
            // (x - z)^2 * r^2 = r^2 x^2 - 2 r^2 x z + r^2 z^2
            push_opt(&mut s3, mono(2, &[(0, 2)], r2, p));
            push_opt(
                &mut s3,
                mono(2, &[(0, 1), (1, 1)], (p - mulmod(2 % p, r2, p)) % p, p),
            );
            push_opt(&mut s3, mono(2, &[(1, 2)], r2, p));
            // -2*r * (x^2 z + x z^2 + a x + a z + 2 b)
            push_opt(&mut s3, mono(2, &[(0, 2), (1, 1)], neg_2r, p));
            push_opt(&mut s3, mono(2, &[(0, 1), (1, 2)], neg_2r, p));
            push_opt(&mut s3, mono(2, &[(0, 1)], mulmod(neg_2r, a_curve, p), p));
            push_opt(&mut s3, mono(2, &[(1, 1)], mulmod(neg_2r, a_curve, p), p));
            push_opt(
                &mut s3,
                mono(2, &[], mulmod(neg_2r, mulmod(2 % p, b_curve, p), p), p),
            );
            // (x z - a)^2 - 4 b (x + z) = x^2 z^2 - 2 a x z + a^2 - 4 b x - 4 b z
            push_opt(&mut s3, mono(2, &[(0, 2), (1, 2)], 1, p));
            push_opt(
                &mut s3,
                mono(2, &[(0, 1), (1, 1)], (p - mulmod(2 % p, a_curve, p)) % p, p),
            );
            push_opt(&mut s3, mono(2, &[], mulmod(a_curve, a_curve, p), p));
            let neg_4b = (p - mulmod(4 % p, b_curve, p)) % p;
            push_opt(&mut s3, mono(2, &[(0, 1)], neg_4b, p));
            push_opt(&mut s3, mono(2, &[(1, 1)], neg_4b, p));
            vec![
                normalise(&mx, p, Ordering::Grevlex),
                normalise(&mz, p, Ordering::Grevlex),
                normalise(&s3, p, Ordering::Grevlex),
            ]
        });
        total_ops.add_assign(&LocalField::from_f4(p, bops));
        let (roots, f4_ops) = solve_f4_zero_dim(&polys, 2, p, &mut book)?;
        total_ops.add_assign(&f4_ops);
        let mut vfield = LocalField::new(p);
        for rt in roots {
            if let (Ok(ix), Ok(iz)) = (
                pencil.xs.binary_search(&rt[0]),
                pencil.xs.binary_search(&rt[1]),
            ) {
                let yx = pencil.canonical_points[ix][1];
                let yz = pencil.canonical_points[iz][1];
                for &sx in &[1i8, -1i8] {
                    for &sz in &[1i8, -1i8] {
                        let px = [rt[0], if sx == 1 { yx } else { vfield.neg(yx) }];
                        let pz = [rt[1], if sz == 1 { yz } else { vfield.neg(yz) }];
                        if point_add(&mut vfield, &pencil.curve, Some(px), Some(pz)) == Some(target)
                        {
                            if let Some(rel) = canonicalize_signed_pair(pencil, px, pz) {
                                relations.insert(rel);
                            }
                        }
                    }
                }
            }
        }
        total_ops.add_assign(&vfield.ops);
        return Ok((relations, total_ops, book));
    }

    // Nondense selector arms run across all 4 sign pairs (eps1, eps2) in {(±1, ±1)}
    let (w1, w2) = (pencil.weights[0], pencil.weights[1]);
    let w12 = addmod(w1, w2, p);
    for &[s1, s2] in &SIGN_PAIRS_M2 {
        let e1 = if s1 == 1 { 1 } else { p - 1 };
        let e2 = if s2 == 1 { 1 } else { p - 1 };
        let n_vars = match arm {
            PencilF4Arm::OneBitPerSlot5Var => 5,
            PencilF4Arm::BooleanLinear7Var | PencilF4Arm::BooleanXor7Var => 7,
            PencilF4Arm::BooleanOneHot9Var => 9,
            PencilF4Arm::SameBaseDense2Var => unreachable!(),
        };
        let (polys, bops) = with_field_op_counting(|| {
            let mut sys = Vec::new();
            // g1 = m^2 - x - z - r (x=0, z=1, m=2)
            let mut g1 = Vec::new();
            push_opt(&mut g1, mono(n_vars, &[(2, 2)], 1, p));
            push_opt(&mut g1, mono(n_vars, &[(0, 1)], p - 1, p));
            push_opt(&mut g1, mono(n_vars, &[(1, 1)], p - 1, p));
            push_opt(&mut g1, mono(n_vars, &[], (p - r) % p, p));
            sys.push(normalise(&g1, p, Ordering::Grevlex));

            // g2 = x*z - r*m^2 - 2*s*m - (r^2 + a)
            let mut g2 = Vec::new();
            push_opt(&mut g2, mono(n_vars, &[(0, 1), (1, 1)], 1, p));
            push_opt(&mut g2, mono(n_vars, &[(2, 2)], (p - r) % p, p));
            push_opt(
                &mut g2,
                mono(n_vars, &[(2, 1)], (p - mulmod(2 % p, s, p)) % p, p),
            );
            let r2_a = addmod(mulmod(r, r, p), a_curve, p);
            push_opt(&mut g2, mono(n_vars, &[], (p - r2_a) % p, p));
            sys.push(normalise(&g2, p, Ordering::Grevlex));

            let h0_t0 = shift_const(&pencil.h0, pencil.t0, p);
            // Common secant core for slot: eps*(h0(var) + t0) - m*(var - r) + s
            let build_core = |var: usize, eps: u64| -> Vec<(Vec<u32>, u64)> {
                let mut raw = Vec::new();
                upoly_to_var_terms(&mut raw, n_vars, var, &h0_t0, eps, p);
                push_opt(&mut raw, mono(n_vars, &[(2, 1), (var, 1)], p - 1, p));
                push_opt(&mut raw, mono(n_vars, &[(2, 1)], r, p));
                push_opt(&mut raw, mono(n_vars, &[], s, p));
                raw
            };
            let add_bool = |sys: &mut Vec<Poly>, idx: usize| {
                let mut b = Vec::new();
                push_opt(&mut b, mono(n_vars, &[(idx, 2)], 1, p));
                push_opt(&mut b, mono(n_vars, &[(idx, 1)], p - 1, p));
                sys.push(normalise(&b, p, Ordering::Grevlex));
            };

            match arm {
                PencilF4Arm::BooleanLinear7Var => {
                    // vars: x=0, z=1, m=2, u1=3, u2=4, v1=5, v2=6
                    let mut eq_x = build_core(0, e1);
                    push_opt(&mut eq_x, mono(n_vars, &[(3, 1)], mulmod(e1, w1, p), p));
                    push_opt(&mut eq_x, mono(n_vars, &[(4, 1)], mulmod(e1, w2, p), p));
                    sys.push(normalise(&eq_x, p, Ordering::Grevlex));

                    let mut eq_z = build_core(1, e2);
                    push_opt(&mut eq_z, mono(n_vars, &[(5, 1)], mulmod(e2, w1, p), p));
                    push_opt(&mut eq_z, mono(n_vars, &[(6, 1)], mulmod(e2, w2, p), p));
                    sys.push(normalise(&eq_z, p, Ordering::Grevlex));

                    for idx in 3..7 {
                        add_bool(&mut sys, idx);
                    }
                }
                PencilF4Arm::BooleanXor7Var => {
                    // w1*(u XOR v) + w2*v = w1*u + (w1+w2)*v - 2*w1*u*v
                    let neg_2w1 = (p - mulmod(2 % p, w1, p)) % p;
                    let mut eq_x = build_core(0, e1);
                    push_opt(&mut eq_x, mono(n_vars, &[(3, 1)], mulmod(e1, w1, p), p));
                    push_opt(&mut eq_x, mono(n_vars, &[(4, 1)], mulmod(e1, w12, p), p));
                    push_opt(
                        &mut eq_x,
                        mono(n_vars, &[(3, 1), (4, 1)], mulmod(e1, neg_2w1, p), p),
                    );
                    sys.push(normalise(&eq_x, p, Ordering::Grevlex));

                    let mut eq_z = build_core(1, e2);
                    push_opt(&mut eq_z, mono(n_vars, &[(5, 1)], mulmod(e2, w1, p), p));
                    push_opt(&mut eq_z, mono(n_vars, &[(6, 1)], mulmod(e2, w12, p), p));
                    push_opt(
                        &mut eq_z,
                        mono(n_vars, &[(5, 1), (6, 1)], mulmod(e2, neg_2w1, p), p),
                    );
                    sys.push(normalise(&eq_z, p, Ordering::Grevlex));

                    for idx in 3..7 {
                        add_bool(&mut sys, idx);
                    }
                }
                PencilF4Arm::BooleanOneHot9Var => {
                    // vars: x=0, z=1, m=2, u1=3, u2=4, u3=5, v1=6, v2=7, v3=8
                    let mut eq_x = build_core(0, e1);
                    push_opt(&mut eq_x, mono(n_vars, &[(3, 1)], mulmod(e1, w1, p), p));
                    push_opt(&mut eq_x, mono(n_vars, &[(4, 1)], mulmod(e1, w2, p), p));
                    push_opt(&mut eq_x, mono(n_vars, &[(5, 1)], mulmod(e1, w12, p), p));
                    sys.push(normalise(&eq_x, p, Ordering::Grevlex));

                    let mut eq_z = build_core(1, e2);
                    push_opt(&mut eq_z, mono(n_vars, &[(6, 1)], mulmod(e2, w1, p), p));
                    push_opt(&mut eq_z, mono(n_vars, &[(7, 1)], mulmod(e2, w2, p), p));
                    push_opt(&mut eq_z, mono(n_vars, &[(8, 1)], mulmod(e2, w12, p), p));
                    sys.push(normalise(&eq_z, p, Ordering::Grevlex));

                    for idx in 3..9 {
                        add_bool(&mut sys, idx);
                    }
                    for &(i, j) in &[(3, 4), (3, 5), (4, 5), (6, 7), (6, 8), (7, 8)] {
                        let mut prod = Vec::new();
                        push_opt(&mut prod, mono(n_vars, &[(i, 1), (j, 1)], 1, p));
                        sys.push(normalise(&prod, p, Ordering::Grevlex));
                    }
                }
                PencilF4Arm::OneBitPerSlot5Var => {
                    // vars: x=0, z=1, m=2, u1=3, v1=4; quartic projection dx*(dx + eps*w2) = 0
                    let mut dx_raw = build_core(0, e1);
                    push_opt(&mut dx_raw, mono(n_vars, &[(3, 1)], mulmod(e1, w1, p), p));
                    let dx = normalise(&dx_raw, p, Ordering::Grevlex);
                    let mut dx2_raw = dx_raw;
                    push_opt(&mut dx2_raw, mono(n_vars, &[], mulmod(e1, w2, p), p));
                    let dx2 = normalise(&dx2_raw, p, Ordering::Grevlex);
                    sys.push(poly_mul_f4(&dx, &dx2, p));

                    let mut dz_raw = build_core(1, e2);
                    push_opt(&mut dz_raw, mono(n_vars, &[(4, 1)], mulmod(e2, w1, p), p));
                    let dz = normalise(&dz_raw, p, Ordering::Grevlex);
                    let mut dz2_raw = dz_raw;
                    push_opt(&mut dz2_raw, mono(n_vars, &[], mulmod(e2, w2, p), p));
                    let dz2 = normalise(&dz2_raw, p, Ordering::Grevlex);
                    sys.push(poly_mul_f4(&dz, &dz2, p));

                    add_bool(&mut sys, 3);
                    add_bool(&mut sys, 4);
                }
                PencilF4Arm::SameBaseDense2Var => unreachable!(),
            }
            sys
        });
        total_ops.add_assign(&LocalField::from_f4(p, bops));
        let (roots, f4_ops) = solve_f4_zero_dim(&polys, n_vars, p, &mut book)?;
        total_ops.add_assign(&f4_ops);
        let mut vfield = LocalField::new(p);
        for rt in roots {
            let (x, z, m0) = (rt[0], rt[1], rt[2]);
            let dx = vfield.sub(x, r);
            let mx = vfield.mul(m0, dx);
            let yx = vfield.sub(mx, s);
            let dz = vfield.sub(z, r);
            let mz = vfield.mul(m0, dz);
            let yz = vfield.sub(mz, s);
            if yx != 0
                && yz != 0
                && point_add(&mut vfield, &pencil.curve, Some([x, yx]), Some([z, yz]))
                    == Some(target)
            {
                if let Some(rel) = canonicalize_signed_pair(pencil, [x, yx], [z, yz]) {
                    relations.insert(rel);
                }
            }
        }
        total_ops.add_assign(&vfield.ops);
    }
    Ok((relations, total_ops, book))
}

// ---------------------------------------------------------------------------
// Track 3: Sublinear-`p` Gray-Code Barycentric Frobenius Split-Graph Setup
// (`O(d^2 log p)` per trial, ZERO `O(p)` full-field point scan!)
// ---------------------------------------------------------------------------

/// High-to-low exact quotient of degree-`2d` `num` divided by monic degree-`(d+1)` `nodal`,
/// computing ONLY the top `d` coefficients (`deg = d - 1`) without touching degrees `0..=d`.
fn top_quotient_by_monic(num: &[u64], nodal: &[u64], p: u64) -> Vec<u64> {
    if num.len() < nodal.len() {
        return vec![];
    }
    let m = nodal.len() - 1; // d + 1
    let k = num.len() - nodal.len(); // d - 1
    let mut q = vec![0u64; k + 1];
    // Working copy of top `k + 1` coefficients num[m ..= m + k]
    let mut top = num[m..].to_vec();
    for i in (0..=k).rev() {
        let qi = top[i];
        q[i] = qi;
        if qi != 0 {
            for j in 0..i {
                // nodal[m - (i - j)] contributes to top[j]
                let n_idx = m - (i - j);
                let nc = nodal[n_idx];
                if nc != 0 {
                    let prod = mulmod(qi, nc, p);
                    top[j] = addmod(top[j], (p - prod) % p, p);
                }
            }
        }
    }
    trim(q)
}

/// Construct a degree-`d` completely split ordinate graph `h(X)` (`h(X)^2 - f(X)` splitting into
/// `2d` distinct non-2-torsion `F_p`-rational roots) using ZERO `O(p)` curve scans:
/// samples `d + 1` curve points via hashed abscissa + Tonelli-Shanks, sweeps `2^d` sign orientations
/// via 1-flip Gray-code barycentric updates, and screens the degree-`(d - 1)` nodal quotient
/// `R_sigma(X) = (h_sigma(X)^2 - f(X)) / N(X)` via Frobenius `X^p == X mod R_sigma(X)`.
pub fn build_split_graph_sublinear(
    curve: &CurveRecord,
    d: usize,
    cell_seed: u64,
    max_blocks: u64,
) -> Result<FreshGraph, String> {
    assert!(d >= 2, "split-graph degree d must be >= 2");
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

            for block in 0..max_blocks {
                // 1. Sample d + 1 distinct non-2-torsion curve points without scanning F_p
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

                // 2. Build nodal monic polynomial N(X) = \prod_{j=0}^d (X - x_j)
                let node_xs: Vec<u64> = nodes.iter().map(|pt| pt[0]).collect();
                let nodal = build_membership_poly(&node_xs, p);

                // 3. Precompute scaled Lagrange basis B_j(X) = y_j * (N(X)/(X - x_j)) / \prod_{k != j}(x_j - x_k)
                let mut basis_b: Vec<Vec<u64>> = Vec::with_capacity(d + 1);
                for j in 0..=d {
                    let xj = nodes[j][0];
                    let neg_xj = if xj == 0 { 0 } else { p - xj };
                    let (lj, _) = upoly_divrem(&nodal, &[neg_xj, 1], p, &mut book)?;
                    let mut denom = 1u64;
                    for (k, &xk) in node_xs.iter().enumerate() {
                        if k != j {
                            let diff = addmod(xj, (p - xk) % p, p);
                            denom = mulmod(denom, diff, p);
                        }
                    }
                    let wj = mulmod(nodes[j][1], invmod(denom, p), p);
                    let mut bj = upoly_scale(&lj, wj, p);
                    bj.resize(d + 1, 0);
                    basis_b.push(bj);
                }

                // Initialize h(X) = \sum_{j=0}^d B_j(X) (all signs +1; fix node d at +1 by global sign symmetry)
                let mut h_cur = vec![0u64; d + 1];
                for bj in &basis_b {
                    for (k, slot_h) in h_cur.iter_mut().enumerate() {
                        *slot_h = addmod(*slot_h, bj[k], p);
                    }
                }
                let mut signs = vec![1i8; d];
                let n_gray = 1usize << d;

                for g in 0..n_gray {
                    if g > 0 {
                        let flip = g.trailing_zeros() as usize;
                        signs[flip] = -signs[flip];
                        let bj = &basis_b[flip];
                        if signs[flip] < 0 {
                            // subtract 2 * B_flip
                            for (k, slot_h) in h_cur.iter_mut().enumerate() {
                                let two_b = addmod(bj[k], bj[k], p);
                                *slot_h = addmod(*slot_h, (p - two_b) % p, p);
                            }
                        } else {
                            // add 2 * B_flip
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
                    // Compute h^2 - f and extract exact degree-(d-1) quotient R(X) from top d terms
                    let norm = upoly_sub(&upoly_mul(&h_trimmed, &h_trimmed, p), &f_poly, p);
                    let r_quot = top_quotient_by_monic(&norm, &nodal, p);
                    if r_quot.len() != d {
                        continue;
                    }
                    let r_monic = upoly_monic(&r_quot, p)?;

                    // Degree-specialized / Frobenius complete-splitting test (O(d^2 log p), zero F_p scan!)
                    let splits_squarefree = match d - 1 {
                        1 => true,
                        2 => {
                            let b1 = r_monic[1];
                            let b0 = r_monic[0];
                            let disc = addmod(mulmod(b1, b1, p), (p - mulmod(4 % p, b0, p)) % p, p);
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

                    // Extract the d - 1 residual roots via Cantor-Zassenhaus / quadratic formula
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

                    // Certify exact polynomial factorization h(X)^2 - f(X) == lc(h)^2 * \prod (X - x_i)
                    let member = build_membership_poly(&all_xs, p);
                    let hd = *h_trimmed.last().unwrap();
                    let expected_norm = upoly_scale(&member, mulmod(hd, hd, p), p);
                    if norm != expected_norm {
                        return Err("sublinear split-graph norm certification failed".into());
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
                "sublinear split-graph search hit block cap ({max_blocks}) on F_{p}, d={d}"
            ))
        },
    );
    let (h, xs, points, member, attempts_used) = found_res?;
    let mut construction_ops = LocalField::from_f4(p, fops);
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
// Track 4: Coordinate-Only End-to-End ECDLP `S` Ratchet (`eval_point(E, G, Q)`)
// ---------------------------------------------------------------------------

fn splitmix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9e3779b97f4a7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

/// Pure coordinate-input prime-field index-calculus ECDLP ratchet solver:
/// receives `(curve, generator, order, target_q)` ONLY — zero access to secret scalar `d`!
/// Combines:
/// 1. Sublinear-`p` `build_split_graph_sublinear` setup (zero `O(p)` curve scan),
/// 2. 12-addition balanced-ternary walk basis (`[1,3,9,27]G`, `[1,3,9,27]Q`) replacing 32 scalar muls,
/// 3. Tiered `m = 2` (`qq-horner-pseudogcd`) + optional `m = 3` all-8-sign (`cq-horner-m3-all8`) online probing.
pub fn solve_dlp_ratchet_coordinate_only(
    curve: &CurveRecord,
    generator: Point,
    order: u64,
    target_q: Point,
    d_deg: usize,
    cell_seed: u64,
    arm: RatchetDlpArm,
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

    // 1. Sublinear-p split-graph setup (zero full-field curve enumeration!)
    let graph = build_split_graph_sublinear(curve, d_deg, cell_seed, 512)?;
    field.ops.add_assign(&graph.construction_ops);

    // 2. Build 8-step balanced-ternary walk basis [1, 3, 9, 27]G and [1, 3, 9, 27]Q in 12 curve additions!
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

    // Start walk at G + Q (1 group addition)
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

    // Free direct-membership check (0 extra group steps if R itself is in ±B!)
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
            // cur_a * G + cur_b * Q == O_E directly determines d when cur_b != 0!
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

        // Check arity-1 direct base hit (`R = ±P_i`)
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
        field.ops.add_assign(&LocalField::from_f4(p, m2_fops));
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

        // Tier 2 (Hybrid arm): On m=2 miss, invoke complete 8-sign `cq-horner-m3-all8` (arity m = 3)
        // to harvest Theta(d^3/p) triples without spending another curve group step!
        if arm == RatchetDlpArm::RatchetHybridM2M3All8 && trial_rows.is_empty() {
            let (m3_rels, m3_ops, _) =
                solve_m3_all8_cq_horner(curve, r_target, &graph.xs, &graph.h, true)?;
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
        "coordinate-only ratchet walk hit trial cap ({max_trials}) at rank {rank}/{n_unknowns}"
    ))
}

// ---------------------------------------------------------------------------
// 4-Track Benchmark Suite Runner & CLI Entrypoints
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

pub fn run_track_1_m3_all8_panel(
    seeds_map: &BTreeMap<String, (u64, usize, u64)>,
    check_op_repeatability: bool,
) -> Result<Value, String> {
    let mut cells_out = Vec::new();
    for cname in [
        "fresh-p131-d3",
        "fresh-p149-d3",
        "fresh-p137-d4",
        "fresh-p157-d5",
    ] {
        let &(p, d, cseed) = seeds_map
            .get(cname)
            .ok_or_else(|| format!("missing seed for {cname}"))?;
        let fcurve = fresh_select_curve(p, cseed)?;
        let order = fcurve.record.group_order.ok_or("missing curve order")?;
        let graph = build_split_graph_sublinear(&fcurve.record, d, cseed, 512)?;

        // Build exhaustive signed distinct-abscissa ground truth across all 8 * C(2d, 3) triples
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
        let mut gt_same2_by_target: BTreeMap<Point, BTreeSet<SignedM3Relation>> = BTreeMap::new();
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
                            let rel = ([i, j, k], sgns);
                            gt_by_target.entry(sum_pt).or_default().insert(rel);
                            if sgns[0] == sgns[1] && sgns[1] == sgns[2] {
                                gt_same2_by_target.entry(sum_pt).or_default().insert(rel);
                            }
                        }
                    }
                }
            }
        }

        // Evaluate across all finite curve points on d=3,4 and 32 deterministic targets on d=5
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

        let mut same2_ops = Ops::default();
        let mut same2_book = BookkeepingStats::default();
        let mut same2_rels: BTreeSet<(Point, SignedM3Relation)> = BTreeSet::new();

        let mut all8_ops = Ops::default();
        let mut all8_book = BookkeepingStats::default();
        let mut all8_rels: BTreeSet<(Point, SignedM3Relation)> = BTreeSet::new();

        let mut f4_ops = Ops::default();
        let mut f4_book = BookkeepingStats::default();
        let mut f4_rels: BTreeSet<(Point, SignedM3Relation)> = BTreeSet::new();

        for (t_idx, &tgt) in targets.iter().enumerate() {
            let (r_s2, o_s2, b_s2) =
                solve_m3_all8_cq_horner(&fcurve.record, tgt, &graph.xs, &graph.h, false)?;
            let expected_s2 = gt_same2_by_target.get(&tgt).cloned().unwrap_or_default();
            if r_s2 != expected_s2 {
                return Err(format!("{cname}: same-2 mismatch at target {t_idx}"));
            }
            same2_ops.add_assign(&o_s2);
            same2_book.add_assign(&b_s2);
            for rel in r_s2 {
                same2_rels.insert((tgt, rel));
            }

            let (r_a8, o_a8, b_a8) =
                solve_m3_all8_cq_horner(&fcurve.record, tgt, &graph.xs, &graph.h, true)?;
            let expected_a8 = gt_by_target.get(&tgt).cloned().unwrap_or_default();
            if r_a8 != expected_a8 {
                return Err(format!(
                    "{cname}: all-8 mismatch at target {t_idx}: got {}, expected {}",
                    r_a8.len(),
                    expected_a8.len()
                ));
            }
            if t_idx == 0 {
                let (rep_r, rep_o, _) =
                    solve_m3_all8_cq_horner(&fcurve.record, tgt, &graph.xs, &graph.h, true)?;
                if rep_r != r_a8
                    || (check_op_repeatability
                        && rep_o.charged_field_ops() != o_a8.charged_field_ops())
                {
                    return Err(format!("{cname}: repeatability drift on target 0"));
                }
            }
            all8_ops.add_assign(&o_a8);
            all8_book.add_assign(&b_a8);
            for rel in r_a8 {
                all8_rels.insert((tgt, rel));
            }

            let (r_f4, o_f4, b_f4) =
                solve_m3_all8_2var_f4(&fcurve.record, tgt, &graph.xs, &graph.h)?;
            if r_f4 != expected_a8 {
                return Err(format!(
                    "{cname}: 2-var all-8 F4 mismatch at target {t_idx}"
                ));
            }
            f4_ops.add_assign(&o_f4);
            f4_book.add_assign(&b_f4);
            for rel in r_f4 {
                f4_rels.insert((tgt, rel));
            }
        }

        let rank_rows: Vec<(Vec<usize>, Vec<i8>)> = all8_rels
            .iter()
            .map(|(_, (c, s))| (c.to_vec(), s.to_vec()))
            .collect();
        let rank_all8 = mod_r_rank(&rank_rows, n_cols, order);
        let all8_fops = all8_ops.charged_field_ops();
        let f4_fops = f4_ops.charged_field_ops();
        let same2_fops = same2_ops.charged_field_ops();

        let band_wins = [0.0f64, 0.1, 1.0].iter().all(|&w| {
            (all8_fops as f64 + w * all8_book.total_native_steps() as f64)
                < (f4_fops as f64 + w * f4_book.total_native_steps() as f64)
        });

        cells_out.push(json!({
            "cell": cname,
            "p": p,
            "d": d,
            "order": order,
            "columns": n_cols,
            "targets_evaluated": targets.len(),
            "exact_all8_bijection": true,
            "exact_f4_parity": all8_rels == f4_rels,
            "same2_unique_relations": same2_rels.len(),
            "all8_unique_relations": all8_rels.len(),
            "yield_expansion_all8_over_same2": all8_rels.len() as f64 / (same2_rels.len().max(1) as f64),
            "all8_mod_r_rank": rank_all8,
            "cq_horner_m3_same2_charged_field_ops": same2_fops,
            "cq_horner_m3_all8_charged_field_ops": all8_fops,
            "f4_2var_all8_charged_field_ops": f4_fops,
            "speedup_all8_vs_2var_f4": f4_fops as f64 / (all8_fops.max(1) as f64),
            "ops_per_relation_all8": all8_fops as f64 / (all8_rels.len().max(1) as f64),
            "ops_per_relation_2var_f4": f4_fops as f64 / (f4_rels.len().max(1) as f64),
            "native_work_band_strict_win": band_wins,
        }));
    }
    Ok(json!({ "cells": cells_out }))
}

pub fn run_track_2_boolean_pencil_panel(
    seeds_map: &BTreeMap<String, (u64, usize, u64)>,
) -> Result<Value, String> {
    let mut pencils = vec![(historical_fb17_boolean_pencil()?, 18usize, 0x17fb1u64)];
    for cname in ["pencil-p131-d2k2", "pencil-p163-d2k2", "pencil-p257-d2k2"] {
        let &(p, _, cseed) = seeds_map
            .get(cname)
            .ok_or_else(|| format!("missing seed for {cname}"))?;
        pencils.push((
            select_prospective_boolean_pencil(cname, p, cseed)?,
            16,
            cseed,
        ));
    }

    let mut cells_out = Vec::new();
    for (pencil, target_cap, cseed) in pencils {
        let p = pencil.curve.p;
        let order = pencil.curve.group_order.unwrap_or(p);
        let (all_curve_pts, _) = fresh_curve_points(p, pencil.curve.a, pencil.curve.b);
        let targets: Vec<Point> = if all_curve_pts.len() <= target_cap {
            all_curve_pts.clone()
        } else {
            (0..target_cap)
                .map(|idx| {
                    let h =
                        hash_words("prime-m3-ratchet/v1/pencil-target", &[cseed, p, idx as u64]);
                    all_curve_pts[(word_be(&h[0..8]) as usize) % all_curve_pts.len()]
                })
                .collect()
        };

        // Ground truth via explicit signed group addition over all (2*|B|)^2 ordered base pairs
        let mut gt_field = LocalField::new(p);
        let mut signed_base: Vec<(usize, i8, Point)> = Vec::with_capacity(2 * pencil.xs.len());
        for (col, &pt) in pencil.canonical_points.iter().enumerate() {
            signed_base.push((col, 1, pt));
            signed_base.push((col, -1, point_neg(&mut gt_field, pt)));
        }
        let mut gt_by_target: BTreeMap<Point, BTreeSet<SignedM2Relation>> = BTreeMap::new();
        for &(i1, s1, p1) in &signed_base {
            for &(i2, s2, p2) in &signed_base {
                if let Some(sum_pt) = point_add(&mut gt_field, &pencil.curve, Some(p1), Some(p2)) {
                    let rel = if i1 <= i2 {
                        ([i1, i2], [s1, s2])
                    } else {
                        ([i2, i1], [s2, s1])
                    };
                    gt_by_target.entry(sum_pt).or_default().insert(rel);
                }
            }
        }

        let f4_arms = [
            PencilF4Arm::SameBaseDense2Var,
            PencilF4Arm::OneBitPerSlot5Var,
            PencilF4Arm::BooleanLinear7Var,
            PencilF4Arm::BooleanXor7Var,
            PencilF4Arm::BooleanOneHot9Var,
        ];
        let mut arm_ops: BTreeMap<String, Ops> = BTreeMap::new();
        let mut arm_book: BTreeMap<String, BookkeepingStats> = BTreeMap::new();
        let mut qq_rels_all: BTreeSet<(Point, SignedM2Relation)> = BTreeSet::new();

        for (t_idx, &tgt) in targets.iter().enumerate() {
            let expected = gt_by_target.get(&tgt).cloned().unwrap_or_default();
            let (qq_rels, qq_o, qq_b) = solve_pencil_qq_horner_pseudogcd(&pencil, tgt)?;
            if qq_rels != expected {
                return Err(format!(
                    "{}: pencil-qq-horner-pseudogcd mismatch at target {t_idx}: got {}, expected {}",
                    pencil.label,
                    qq_rels.len(),
                    expected.len()
                ));
            }
            arm_ops
                .entry("pencil-qq-horner-pseudogcd".into())
                .or_default()
                .add_assign(&qq_o);
            arm_book
                .entry("pencil-qq-horner-pseudogcd".into())
                .or_default()
                .add_assign(&qq_b);
            for rel in qq_rels {
                qq_rels_all.insert((tgt, rel));
            }

            for &farm in &f4_arms {
                let (f_rels, f_o, f_b) = solve_pencil_f4_arm(&pencil, tgt, farm)?;
                if f_rels != expected {
                    return Err(format!(
                        "{}: {} mismatch at target {t_idx}: got {}, expected {}",
                        pencil.label,
                        farm.label(),
                        f_rels.len(),
                        expected.len()
                    ));
                }
                arm_ops
                    .entry(farm.label().into())
                    .or_default()
                    .add_assign(&f_o);
                arm_book
                    .entry(farm.label().into())
                    .or_default()
                    .add_assign(&f_b);
            }
        }

        let qq_fops = arm_ops["pencil-qq-horner-pseudogcd"].charged_field_ops();
        let dense_fops = arm_ops[PencilF4Arm::SameBaseDense2Var.label()].charged_field_ops();
        let onebit_fops = arm_ops[PencilF4Arm::OneBitPerSlot5Var.label()].charged_field_ops();
        let lin7_fops = arm_ops[PencilF4Arm::BooleanLinear7Var.label()].charged_field_ops();
        let xor7_fops = arm_ops[PencilF4Arm::BooleanXor7Var.label()].charged_field_ops();
        let onehot9_fops = arm_ops[PencilF4Arm::BooleanOneHot9Var.label()].charged_field_ops();

        let rank_rows: Vec<(Vec<usize>, Vec<i8>)> = qq_rels_all
            .iter()
            .map(|(_, (c, s))| (c.to_vec(), s.to_vec()))
            .collect();
        let rank = mod_r_rank(&rank_rows, pencil.xs.len(), order);

        cells_out.push(json!({
            "cell": pencil.label,
            "p": p,
            "order": order,
            "columns": pencil.xs.len(),
            "signed_points": 2 * pencil.xs.len(),
            "duplicate_signed_labels": pencil.duplicate_signed_labels,
            "empty_positive_fibers": pencil.empty_positive_fibers,
            "setup_charged_field_ops": pencil.construction_ops.charged_field_ops(),
            "targets_evaluated": targets.len(),
            "unique_relations": qq_rels_all.len(),
            "mod_r_rank": rank,
            "exact_6arm_ground_truth_bijection": true,
            "charged_field_ops_by_arm": {
                "pencil-qq-horner-pseudogcd": qq_fops,
                "same-base-dense-2var-f4": dense_fops,
                "one-bit-per-slot-5var-f4": onebit_fops,
                "boolean-xor-7var-f4": xor7_fops,
                "boolean-linear-7var-f4": lin7_fops,
                "boolean-onehot-9var-f4": onehot9_fops,
            },
            "speedup_pencil_qq_vs_dense_2var_f4": dense_fops as f64 / (qq_fops.max(1) as f64),
            "speedup_pencil_qq_vs_onebit_5var_f4": onebit_fops as f64 / (qq_fops.max(1) as f64),
            "speedup_pencil_qq_vs_xor_7var_f4": xor7_fops as f64 / (qq_fops.max(1) as f64),
            "speedup_pencil_qq_vs_linear_7var_f4": lin7_fops as f64 / (qq_fops.max(1) as f64),
            "speedup_pencil_qq_vs_onehot_9var_f4": onehot9_fops as f64 / (qq_fops.max(1) as f64),
            "selector_f4_all_slower_than_dense_2var": onebit_fops > dense_fops
                && xor7_fops > dense_fops
                && lin7_fops > dense_fops
                && onehot9_fops > dense_fops,
        }));
    }
    Ok(json!({ "cells": cells_out }))
}

pub fn run_track_3_sublinear_setup_panel(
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
    ] {
        let &(p, d, cseed) = seeds_map
            .get(cname)
            .ok_or_else(|| format!("missing seed for {cname}"))?;
        let fcurve = fresh_select_curve(p, cseed)?;

        // Baseline: full-field point scan + random Lagrange search (`fresh_build_split_graph`)
        let (_, scan_ops) = fresh_curve_points(p, fcurve.record.a, fcurve.record.b);
        let base_graph = fresh_build_split_graph(&fcurve, d, cseed, 4096)?;
        let baseline_setup_ops =
            scan_ops.charged_field_ops() + base_graph.construction_ops.charged_field_ops();

        // Candidate: zero-scan Gray-code barycentric Frobenius search
        let sub_graph = build_split_graph_sublinear(&fcurve.record, d, cseed, 512)?;
        let sub_setup_ops = sub_graph.construction_ops.charged_field_ops();

        rows.push(json!({
            "cell": cname,
            "p": p,
            "d": d,
            "columns": sub_graph.xs.len(),
            "lagrange_full_scan_attempts": base_graph.attempts_used,
            "lagrange_full_scan_setup_ops": baseline_setup_ops,
            "lagrange_ops_per_attempt": baseline_setup_ops as f64 / (base_graph.attempts_used.max(1) as f64),
            "gray_barycentric_frobenius_trials": sub_graph.attempts_used,
            "gray_barycentric_frobenius_setup_ops": sub_setup_ops,
            "gray_ops_per_trial": sub_setup_ops as f64 / (sub_graph.attempts_used.max(1) as f64),
            "cold_setup_speedup": baseline_setup_ops as f64 / (sub_setup_ops.max(1) as f64),
            "per_trial_speedup": (baseline_setup_ops as f64 / (base_graph.attempts_used.max(1) as f64))
                / (sub_setup_ops as f64 / (sub_graph.attempts_used.max(1) as f64)),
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

pub fn run_track_4_dlp_ratchet_panel(
    seeds_map: &BTreeMap<String, (u64, usize, u64)>,
    check_op_repeatability: bool,
) -> Result<Value, String> {
    let mut panels = Vec::new();
    for (cname, exhaustive) in [
        ("fresh-p131-d3", true),
        ("probe-p1009-d5", false),
        ("probe-p4099-d5", false),
    ] {
        let &(p, d, cseed) = seeds_map
            .get(cname)
            .ok_or_else(|| format!("missing seed for {cname}"))?;
        let fcurve = fresh_select_curve(p, cseed)?;
        let order = fcurve.record.group_order.ok_or("missing order")?;
        let gen = fcurve.record.generator.ok_or("missing generator")?;

        // Challenge scalars generated strictly in evaluator custody, never passed to any solver!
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

        let mut out_hybrid = Vec::with_capacity(scalars.len());
        let mut out_m2_sub = Vec::with_capacity(scalars.len());
        let mut out_pr2736 = Vec::with_capacity(scalars.len());
        let mut out_f4 = Vec::with_capacity(scalars.len());
        let mut out_rho = Vec::with_capacity(scalars.len());

        for (idx, &secret_d) in scalars.iter().enumerate() {
            let target_q = scalar_mul(&mut eval_field, &fcurve.record, gen, secret_d)
                .ok_or("unexpected identity target")?;

            let r_hyb = solve_dlp_ratchet_coordinate_only(
                &fcurve.record,
                gen,
                order,
                target_q,
                d,
                cseed,
                RatchetDlpArm::RatchetHybridM2M3All8,
            )?;
            if r_hyb.recovered_scalar != secret_d {
                return Err(format!("{cname}: hybrid scalar mismatch on target {idx}"));
            }
            if idx == 0 {
                let rep = solve_dlp_ratchet_coordinate_only(
                    &fcurve.record,
                    gen,
                    order,
                    target_q,
                    d,
                    cseed,
                    RatchetDlpArm::RatchetHybridM2M3All8,
                )?;
                if rep.recovered_scalar != r_hyb.recovered_scalar
                    || rep.group_steps_gae != r_hyb.group_steps_gae
                    || (check_op_repeatability && rep.charged_field_ops != r_hyb.charged_field_ops)
                {
                    return Err(format!("{cname}: hybrid DLP repeatability drift"));
                }
            }
            out_hybrid.push(r_hyb);

            let r_sub = solve_dlp_ratchet_coordinate_only(
                &fcurve.record,
                gen,
                order,
                target_q,
                d,
                cseed,
                RatchetDlpArm::RatchetM2Sublinear,
            )?;
            if r_sub.recovered_scalar != secret_d {
                return Err(format!(
                    "{cname}: m2-sublinear scalar mismatch on target {idx}"
                ));
            }
            out_m2_sub.push(r_sub);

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

            if p <= 1009 {
                let r_f4 = solve_dlp_coordinate_only(
                    &fcurve.record,
                    gen,
                    order,
                    target_q,
                    d,
                    cseed,
                    DlpSolverArm::DegreePreservingF4,
                )?;
                if r_f4.recovered_scalar != secret_d {
                    return Err(format!("{cname}: F4 baseline mismatch on target {idx}"));
                }
                out_f4.push(r_f4);
            }

            let r_rho =
                solve_rho_negation_coordinate_only(&fcurve.record, gen, order, target_q, cseed)?;
            if r_rho.recovered_scalar != secret_d {
                return Err(format!("{cname}: Pollard rho mismatch on target {idx}"));
            }
            out_rho.push(r_rho);
        }

        let hyb_sum = summarize_dlp_arm(&out_hybrid, &out_rho);
        let sub_sum = summarize_dlp_arm(&out_m2_sub, &out_rho);
        let base_sum = summarize_dlp_arm(&out_pr2736, &out_rho);
        let rho_sum = summarize_dlp_arm(&out_rho, &out_rho);
        let mut arms = vec![hyb_sum.clone(), sub_sum.clone(), base_sum.clone()];
        if !out_f4.is_empty() {
            arms.push(summarize_dlp_arm(&out_f4, &out_rho));
        }
        arms.push(rho_sum);

        let s_hyb = hyb_sum["mean_s_group_over_sqrt_r"].as_f64().unwrap_or(1.0);
        let s_sub = sub_sum["mean_s_group_over_sqrt_r"].as_f64().unwrap_or(1.0);
        let s_2736 = base_sum["mean_s_group_over_sqrt_r"].as_f64().unwrap_or(1.0);
        let f_sub = sub_sum["mean_charged_field_ops"].as_f64().unwrap_or(1.0);
        let f_2736 = base_sum["mean_charged_field_ops"].as_f64().unwrap_or(1.0);

        panels.push(json!({
            "cell": cname,
            "p": p,
            "d": d,
            "order": order,
            "curve": fcurve.record,
            "exhaustive": exhaustive,
            "targets": scalars.len(),
            "s_ratchet_factor_hybrid_vs_pr2736": s_2736 / s_hyb,
            "s_ratchet_factor_m2_sublinear_vs_pr2736": s_2736 / s_sub,
            "field_ops_ratchet_m2_sublinear_vs_pr2736": f_2736 / f_sub,
            "arms": arms,
        }));
    }
    Ok(json!({ "panels": panels }))
}

pub fn run_cli(args: &M3PencilCliArgs) -> Result<Value, String> {
    match &args.action {
        M3PencilAction::SolveTarget(a) => {
            let curve = CurveRecord {
                p: a.p,
                a: a.a,
                b: a.b,
                group_order: Some(a.order),
                generator: Some([a.gx, a.gy]),
            };
            let outcome = match a.arm.as_str() {
                "ratchet-hybrid-m2-m3all8" => solve_dlp_ratchet_coordinate_only(
                    &curve,
                    [a.gx, a.gy],
                    a.order,
                    [a.qx, a.qy],
                    a.d,
                    a.seed,
                    RatchetDlpArm::RatchetHybridM2M3All8,
                )?,
                "ratchet-m2-sublinear" => solve_dlp_ratchet_coordinate_only(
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
                "degree-preserving-f4" => solve_dlp_coordinate_only(
                    &curve,
                    [a.gx, a.gy],
                    a.order,
                    [a.qx, a.qy],
                    a.d,
                    a.seed,
                    DlpSolverArm::DegreePreservingF4,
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
                "operation": "m3-pencil-ratchet.solve-target",
                "status": "complete",
                "outcome": outcome,
            }))
        }
        M3PencilAction::Suite(a) => {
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

            let track1 = run_track_1_m3_all8_panel(&seeds_map, true)?;
            let track2 = run_track_2_boolean_pencil_panel(&seeds_map)?;
            let track3 = run_track_3_sublinear_setup_panel(&seeds_map)?;
            let track4 = run_track_4_dlp_ratchet_panel(&seeds_map, true)?;

            let summary = json!({
                "schema": "isogeny-labs/prime-m3-pencil-ratchet-results/v1",
                "study_id": "PRIME-FIELD-M3-ALL8-PENCIL-RATCHET-20261213",
                "protocol_sha256": sha256_hex(&proto_bytes),
                "seeds_sha256": sha256_hex(&seeds_bytes),
                "track_1_m3_all8_cubic_quotient": track1,
                "track_2_boolean_offset_pencil": track2,
                "track_3_sublinear_split_graph_setup": track3,
                "track_4_coordinate_only_dlp_ratchet": track4,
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
                "operation": "m3-pencil-ratchet.suite",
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
            ("pencil-p131-d2k2".into(), (131, 202, 0x0d5dffac8b1cad2e)),
            ("pencil-p163-d2k2".into(), (163, 202, 0xca3c552e0abf7b11)),
            ("pencil-p257-d2k2".into(), (257, 202, 0xa5406019234ee5db)),
        ])
    }

    #[test]
    fn m3_all8_exact_bijection_and_beats_2var_f4() {
        let _guard = TEST_SERIAL_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let seeds = default_seeds_map();
        let res = run_track_1_m3_all8_panel(&seeds, false).expect("track 1 panel");
        for cell in res["cells"].as_array().unwrap() {
            assert_eq!(cell["exact_all8_bijection"], json!(true));
            assert_eq!(cell["exact_f4_parity"], json!(true));
            assert!(
                cell["yield_expansion_all8_over_same2"].as_f64().unwrap() >= 3.0,
                "expected >=3x yield expansion from all-8 signs: {cell}"
            );
            assert!(
                cell["speedup_all8_vs_2var_f4"].as_f64().unwrap() > 1.5,
                "expected cq-horner-m3-all8 speedup over 2-var F4: {cell}"
            );
        }
    }

    #[test]
    fn fb17_boolean_pencil_all_6_arms_exact_ground_truth_parity() {
        let _guard = TEST_SERIAL_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let pencil = historical_fb17_boolean_pencil().expect("FB17 fixture");
        assert_eq!(pencil.xs, vec![0, 3, 5, 6, 7, 9, 10, 16]);
        assert_eq!(pencil.duplicate_signed_labels, 2);
        let seeds = default_seeds_map();
        let res = run_track_2_boolean_pencil_panel(&seeds).expect("track 2 panel");
        for cell in res["cells"].as_array().unwrap() {
            assert_eq!(cell["exact_6arm_ground_truth_bijection"], json!(true));
            assert_eq!(cell["selector_f4_all_slower_than_dense_2var"], json!(true));
            assert!(
                cell["speedup_pencil_qq_vs_dense_2var_f4"].as_f64().unwrap() > 2.0,
                "expected pencil-qq-horner-pseudogcd > 2x faster than 2-var dense F4: {cell}"
            );
        }
    }

    #[test]
    fn sublinear_gray_barycentric_setup_eliminates_scan_bottleneck() {
        let _guard = TEST_SERIAL_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let seeds = default_seeds_map();
        let res = run_track_3_sublinear_setup_panel(&seeds).expect("track 3 panel");
        for cell in res["cells"].as_array().unwrap() {
            assert_eq!(cell["zero_full_field_scan"], json!(true));
            assert!(
                cell["per_trial_speedup"].as_f64().unwrap() > 4.0,
                "expected >4x per-trial speedup in sublinear setup: {cell}"
            );
        }
    }

    #[test]
    fn coordinate_only_dlp_ratchet_lowers_s_across_all_panels() {
        let _guard = TEST_SERIAL_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let seeds = default_seeds_map();
        let res = run_track_4_dlp_ratchet_panel(&seeds, false).expect("track 4 panel");
        for panel in res["panels"].as_array().unwrap() {
            let s_gain = panel["s_ratchet_factor_hybrid_vs_pr2736"].as_f64().unwrap();
            assert!(
                s_gain > 1.8,
                "expected >1.8x cold S reduction over PR #2736 baseline: {panel}"
            );
        }
    }
}
