//! Degree-bounded F4 over a prime field `F_p` (`2 <= p < 2^64`) with Gebauer–Möller
//! critical-pair pruning, 64-bit variable-support bitmask filtering, and two-level
//! hierarchical-bitset sparse matrix reduction.
//!
//! ## What it is
//!
//! Faugère's F4 with the normal (degree-by-degree) selection strategy, Becker–Weispfenning /
//! Gebauer–Möller critical-pair pruning (`B`, `M`, `F` criteria), and a **degree bound** `D`:
//! critical pairs whose lcm has degree above `D` are never formed (`pairs_above_bound` counts
//! them), so the result is the degree-`D` truncation of the reduced Gröbner basis — exact
//! whenever the solving degree is at most `D`.
//!
//! Each step performs symbolic preprocessing with variable-support bitmask anchor buckets and
//! reduces pair rows against the echelon reducer block using a two-level 64-bit hierarchical
//! bitset sparse accumulator (`F4SparseAcc`), producing the exact reduced row echelon form
//! (`sparse_rref`) over free columns without materialising multi-gigabyte dense residual matrices.
//! Large steps (`n_rows * n_cols > PAR_WORK`) reduce pair rows in parallel across `rayon`
//! worker threads.
//!
//! When an explicitly scoped diagnostic region is active ([`with_field_op_counting`]), `f4`,
//! `reduce`, and `interreduce` route through the exact counted diagnostic path so pinned
//! split-graph operation ledgers replay byte-for-byte identically.
//!
//! Solving ([`solve`]) proceeds by degree-bounded F4 and recursive univariate factorisation
//! (closed-form linear elimination + Cantor–Zassenhaus over `F_p` for larger primes).

use std::cell::Cell;
use std::collections::{BTreeMap, HashSet};
use std::time::{Duration, Instant};

use num_bigint::BigUint;
use rayon::prelude::*;

use super::ec_index_calculus::find_roots_fp_cz;
use super::fx_hash::{FxMap, FxSet};
use super::groebner_f4::cmp_monomial;
pub use super::groebner_f4::Ordering;

pub mod split_domain_fiber;

/// A polynomial over `F_p`: `(exponent vector, coefficient)` terms with
/// non-zero coefficients, sorted with the leading term first.
pub type Poly = Vec<(Vec<u32>, u64)>;

/// Exact mathematical field-operation counts for one explicitly scoped computation.
///
/// Counting is intended for deterministic algorithmic diagnostics, not timing: the
/// atomics and the serialization lock deliberately make a counted region unsuitable
/// for a performance comparison. An inversion contributes one `field_inversions`
/// marker and its exponentiation multiplications are counted independently.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FieldOpCounts {
    pub field_adds: u64,
    pub field_muls: u64,
    pub field_inversions: u64,
}

thread_local! {
    static TL_OP_COUNTING: Cell<bool> = const { Cell::new(false) };
    static TL_OP_COUNTS: Cell<FieldOpCounts> = const {
        Cell::new(FieldOpCounts {
            field_adds: 0,
            field_muls: 0,
            field_inversions: 0,
        })
    };
}

#[inline(always)]
fn is_counting_ops() -> bool {
    TL_OP_COUNTING.with(Cell::get)
}

#[inline(always)]
fn note_adds(n: u64) {
    TL_OP_COUNTING.with(|active| {
        if active.get() {
            TL_OP_COUNTS.with(|c| {
                let mut cur = c.get();
                cur.field_adds += n;
                c.set(cur);
            });
        }
    });
}

#[inline(always)]
fn note_muls(n: u64) {
    TL_OP_COUNTING.with(|active| {
        if active.get() {
            TL_OP_COUNTS.with(|c| {
                let mut cur = c.get();
                cur.field_muls += n;
                c.set(cur);
            });
        }
    });
}

#[inline(always)]
fn note_inversions(n: u64) {
    TL_OP_COUNTING.with(|active| {
        if active.get() {
            TL_OP_COUNTS.with(|c| {
                let mut cur = c.get();
                cur.field_inversions += n;
                c.set(cur);
            });
        }
    });
}

#[inline(always)]
fn note_mul_adds(n: u64) {
    if n == 0 {
        return;
    }
    TL_OP_COUNTING.with(|active| {
        if active.get() {
            TL_OP_COUNTS.with(|c| {
                let mut cur = c.get();
                cur.field_muls += n;
                cur.field_adds += n;
                c.set(cur);
            });
        }
    });
}

/// Run one computation with exact thread-isolated field-operation accounting.
///
/// Using thread-local counters prevents concurrent `cargo test` threads from
/// polluting an active counted region while keeping exact deterministic counts.
pub fn with_field_op_counting<T>(f: impl FnOnce() -> T) -> (T, FieldOpCounts) {
    struct ResetGuard;
    impl Drop for ResetGuard {
        fn drop(&mut self) {
            TL_OP_COUNTING.with(|a| a.set(false));
        }
    }
    TL_OP_COUNTS.with(|c| c.set(FieldOpCounts::default()));
    TL_OP_COUNTING.with(|a| a.set(true));
    let _reset = ResetGuard;
    let value = f();
    let counts = TL_OP_COUNTS.with(Cell::get);
    (value, counts)
}

// ── Field arithmetic ───────────────────────────────────────────────

/// `(a + b) mod p` for residues `a, b < p`, without overflow for any `p < 2⁶⁴`.
#[inline(always)]
pub fn addmod(a: u64, b: u64, p: u64) -> u64 {
    note_adds(1);
    let (s, carry) = a.overflowing_add(b);
    if carry || s >= p {
        s.wrapping_sub(p)
    } else {
        s
    }
}

#[inline(always)]
pub fn mulmod(a: u64, b: u64, p: u64) -> u64 {
    note_muls(1);
    ((a as u128 * b as u128) % p as u128) as u64
}

pub fn invmod(a: u64, p: u64) -> u64 {
    // p prime, a != 0. The final-square omission matches the historical
    // split-graph ladder's Field::pow operation convention exactly.
    note_inversions(1);
    let mut r = 1u64;
    let mut base = a % p;
    let mut e = p - 2;
    while e > 0 {
        if e & 1 == 1 {
            r = mulmod(r, base, p);
        }
        e >>= 1;
        if e > 0 {
            base = mulmod(base, base, p);
        }
    }
    r
}

#[inline(always)]
fn addmod_fast(a: u64, b: u64, p: u64) -> u64 {
    let (s, carry) = a.overflowing_add(b);
    if carry || s >= p {
        s.wrapping_sub(p)
    } else {
        s
    }
}

#[inline(always)]
fn mulmod_fast(a: u64, b: u64, p: u64) -> u64 {
    ((a as u128 * b as u128) % p as u128) as u64
}

fn invmod_fast(a: u64, p: u64) -> u64 {
    let mut r = 1u64;
    let mut base = a % p;
    let mut e = p - 2;
    while e > 0 {
        if e & 1 == 1 {
            r = mulmod_fast(r, base, p);
        }
        e >>= 1;
        if e > 0 {
            base = mulmod_fast(base, base, p);
        }
    }
    r
}

/// Reduction modulo a fixed `p < 2³²` by Barrett's method; for `2³² ≤ p < 2⁶⁴` (`wide`),
/// falls back to exact `u128` modular multiply-add.
#[derive(Clone, Copy)]
struct Barrett {
    p: u64,
    m: u64,
    wide: bool,
}

impl Barrett {
    fn new(p: u64) -> Self {
        assert!(p >= 2, "f4_fp: the modulus must be at least 2; got p = {p}");
        Barrett {
            p,
            m: (u128::from(u64::MAX) + 1).div_euclid(u128::from(p)) as u64,
            wide: p >= 1 << 32,
        }
    }

    /// `(x + a·b) mod p` for residues `x, a, b` and any `p < 2⁶⁴`.
    #[inline(always)]
    fn muladd_wide(self, x: u64, a: u64, b: u64) -> u64 {
        ((u128::from(x) + u128::from(a) * u128::from(b)) % u128::from(self.p)) as u64
    }

    /// `(x + a·b) mod p` using Barrett when `!wide` and `u128` remainder when `wide`.
    #[inline(always)]
    fn muladd(self, x: u64, a: u64, b: u64) -> u64 {
        if self.wide {
            self.muladd_wide(x, a, b)
        } else {
            self.reduce(x + a * b)
        }
    }

    /// `(a · b) mod p`.
    #[inline(always)]
    fn mul(self, a: u64, b: u64) -> u64 {
        if self.wide {
            self.muladd_wide(0, a, b)
        } else {
            self.reduce(a * b)
        }
    }

    /// `x mod p` for any `x < 2⁶⁴`.
    #[inline(always)]
    fn reduce(self, x: u64) -> u64 {
        let q = ((u128::from(x) * u128::from(self.m)) >> 64) as u64;
        let r = x - q * self.p;
        if r >= self.p {
            r - self.p
        } else {
            r
        }
    }
}

// ── Polynomial & Monomial Helpers ──────────────────────────────────

#[inline(always)]
fn total_degree(m: &[u32]) -> u32 {
    m.iter().sum()
}

#[inline(always)]
fn supp_mask(m: &[u32]) -> u64 {
    let mut mask = 0u64;
    for (i, &e) in m.iter().enumerate() {
        if e != 0 {
            mask |= 1u64 << i.min(63);
        }
    }
    mask
}

#[inline(always)]
fn divides(a: &[u32], b: &[u32]) -> bool {
    a.iter().zip(b).all(|(x, y)| x <= y)
}

#[inline(always)]
fn divides_meta(a_supp: u64, a_deg: u32, a: &[u32], b_supp: u64, b_deg: u32, b: &[u32]) -> bool {
    (a_supp & !b_supp) == 0 && a_deg <= b_deg && divides(a, b)
}

#[inline(always)]
fn is_coprime(a_supp: u64, a: &[u32], b_supp: u64, b: &[u32], n_vars: usize) -> bool {
    if n_vars <= 64 {
        (a_supp & b_supp) == 0
    } else {
        (a_supp & b_supp) == 0 && a.iter().zip(b).all(|(&x, &y)| x == 0 || y == 0)
    }
}

#[inline]
fn mono_lcm(a: &[u32], b: &[u32]) -> (u64, u32, Vec<u32>) {
    let mut out = Vec::with_capacity(a.len());
    let mut supp = 0u64;
    let mut deg = 0u32;
    for (i, (&x, &y)) in a.iter().zip(b).enumerate() {
        let m = x.max(y);
        out.push(m);
        if m != 0 {
            supp |= 1u64 << i.min(63);
            deg += m;
        }
    }
    (supp, deg, out)
}

/// Normalise: merge duplicate monomials, drop zeros, sort leading-first,
/// make monic.
pub fn normalise(terms: &[(Vec<u32>, u64)], p: u64, ord: Ordering) -> Poly {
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
    out.sort_by(|(a, _), (b, _)| cmp_monomial(b, a, ord));
    if let Some((_, lc)) = out.first() {
        if *lc != 1 {
            let inv = invmod(*lc, p);
            for (_, c) in out.iter_mut() {
                *c = mulmod(*c, inv, p);
            }
        }
    }
    out
}

fn normalise_fast(terms: &[(Vec<u32>, u64)], p: u64, ord: Ordering) -> Poly {
    let mut map: BTreeMap<Vec<u32>, u64> = BTreeMap::new();
    for (e, c) in terms {
        let c = c % p;
        if c == 0 {
            continue;
        }
        let v = map.entry(e.clone()).or_insert(0);
        *v = addmod_fast(*v, c, p);
    }
    let mut out: Poly = map.into_iter().filter(|(_, c)| *c != 0).collect();
    out.sort_by(|(a, _), (b, _)| cmp_monomial(b, a, ord));
    if let Some((_, lc)) = out.first() {
        if *lc != 1 {
            let inv = invmod_fast(*lc, p);
            for (_, c) in out.iter_mut() {
                *c = mulmod_fast(*c, inv, p);
            }
        }
    }
    out
}

/// Render a polynomial with variable names.
pub fn render(f: &Poly, names: &[String], p: u64) -> String {
    if f.is_empty() {
        return "0".to_string();
    }
    f.iter()
        .map(|(e, c)| {
            let mono: Vec<String> = e
                .iter()
                .enumerate()
                .filter(|(_, &k)| k > 0)
                .map(|(i, &k)| {
                    if k == 1 {
                        names[i].clone()
                    } else {
                        format!("{}^{}", names[i], k)
                    }
                })
                .collect();
            let cs = if *c > p / 2 {
                format!("−{}", p - c)
            } else {
                c.to_string()
            };
            if mono.is_empty() {
                cs
            } else if *c == 1 {
                mono.join("·")
            } else {
                format!("{cs}·{}", mono.join("·"))
            }
        })
        .collect::<Vec<_>>()
        .join(" + ")
}

// ── Two-Level 64-Bit Hierarchical Bitset Sparse Accumulator ────────

struct F4SparseAcc {
    vals: Vec<u64>,
    l2: Vec<u64>,
    l1: Vec<u64>,
    active_l1_len: usize,
    dirty: bool,
}

impl F4SparseAcc {
    fn new() -> Self {
        Self {
            vals: Vec::new(),
            l2: Vec::new(),
            l1: Vec::new(),
            active_l1_len: 0,
            dirty: false,
        }
    }

    #[inline]
    fn clear(&mut self) {
        if !self.dirty {
            return;
        }
        for i1 in 0..self.active_l1_len {
            let mut w1 = self.l1[i1];
            if w1 != 0 {
                self.l1[i1] = 0;
                while w1 != 0 {
                    let b1 = w1.trailing_zeros() as usize;
                    w1 &= w1 - 1;
                    let i2 = (i1 << 6) | b1;
                    let mut w2 = self.l2[i2];
                    self.l2[i2] = 0;
                    while w2 != 0 {
                        let b2 = w2.trailing_zeros() as usize;
                        w2 &= w2 - 1;
                        self.vals[(i2 << 6) | b2] = 0;
                    }
                }
            }
        }
        self.dirty = false;
    }

    #[inline]
    fn prepare(&mut self, n_cols: usize) {
        self.clear();
        let n_cols = n_cols.max(1);
        let l2_len = n_cols.div_ceil(64);
        let l1_len = l2_len.div_ceil(64);
        if self.vals.len() < n_cols {
            self.vals.resize(n_cols.next_power_of_two().max(64), 0);
        }
        if self.l2.len() < l2_len {
            self.l2.resize(l2_len.next_power_of_two().max(4), 0);
        }
        if self.l1.len() < l1_len {
            self.l1.resize(l1_len.next_power_of_two().max(4), 0);
        }
        self.active_l1_len = l1_len;
    }

    #[inline(always)]
    fn set_nonzero(&mut self, col: usize, val: u64) {
        if val == 0 {
            return;
        }
        self.vals[col] = val;
        let i2 = col >> 6;
        let prev2 = self.l2[i2];
        self.l2[i2] = prev2 | (1u64 << (col & 63));
        if prev2 == 0 {
            self.l1[i2 >> 6] |= 1u64 << (i2 & 63);
        }
        self.dirty = true;
    }

    #[inline(always)]
    fn add_mul_zip(&mut self, neg_f: u64, cols: &[u32], coeffs: &[u64], fp: Barrett) {
        if cols.is_empty() {
            return;
        }
        self.dirty = true;
        let mut cur_i2 = (cols[0] as usize) >> 6;
        let mut acc_w2 = 0u64;
        if fp.wide {
            for (&cc_u32, &rv) in cols.iter().zip(coeffs) {
                let cc = cc_u32 as usize;
                let i2 = cc >> 6;
                if i2 != cur_i2 {
                    if acc_w2 != 0 {
                        let prev2 = self.l2[cur_i2];
                        self.l2[cur_i2] = prev2 | acc_w2;
                        if prev2 == 0 {
                            self.l1[cur_i2 >> 6] |= 1u64 << (cur_i2 & 63);
                        }
                        acc_w2 = 0;
                    }
                    cur_i2 = i2;
                }
                let cur = self.vals[cc];
                let nxt = fp.muladd_wide(cur, neg_f, rv);
                if cur == 0 && nxt != 0 {
                    acc_w2 |= 1u64 << (cc & 63);
                }
                self.vals[cc] = nxt;
            }
        } else {
            for (&cc_u32, &rv) in cols.iter().zip(coeffs) {
                let cc = cc_u32 as usize;
                let i2 = cc >> 6;
                if i2 != cur_i2 {
                    if acc_w2 != 0 {
                        let prev2 = self.l2[cur_i2];
                        self.l2[cur_i2] = prev2 | acc_w2;
                        if prev2 == 0 {
                            self.l1[cur_i2 >> 6] |= 1u64 << (cur_i2 & 63);
                        }
                        acc_w2 = 0;
                    }
                    cur_i2 = i2;
                }
                let cur = self.vals[cc];
                let nxt = fp.reduce(cur + neg_f * rv);
                if cur == 0 && nxt != 0 {
                    acc_w2 |= 1u64 << (cc & 63);
                }
                self.vals[cc] = nxt;
            }
        }
        if acc_w2 != 0 {
            let prev2 = self.l2[cur_i2];
            self.l2[cur_i2] = prev2 | acc_w2;
            if prev2 == 0 {
                self.l1[cur_i2 >> 6] |= 1u64 << (cur_i2 & 63);
            }
        }
    }

    #[inline(always)]
    fn add_mul_pairs(&mut self, neg_f: u64, tail: &[(u32, u64)], fp: Barrett) {
        if tail.is_empty() {
            return;
        }
        self.dirty = true;
        let mut cur_i2 = (tail[0].0 as usize) >> 6;
        let mut acc_w2 = 0u64;
        for &(cc_u32, rv) in tail {
            let cc = cc_u32 as usize;
            let i2 = cc >> 6;
            if i2 != cur_i2 {
                if acc_w2 != 0 {
                    let prev2 = self.l2[cur_i2];
                    self.l2[cur_i2] = prev2 | acc_w2;
                    if prev2 == 0 {
                        self.l1[cur_i2 >> 6] |= 1u64 << (cur_i2 & 63);
                    }
                    acc_w2 = 0;
                }
                cur_i2 = i2;
            }
            let cur = self.vals[cc];
            let nxt = fp.muladd(cur, neg_f, rv);
            if cur == 0 && nxt != 0 {
                acc_w2 |= 1u64 << (cc & 63);
            }
            self.vals[cc] = nxt;
        }
        if acc_w2 != 0 {
            let prev2 = self.l2[cur_i2];
            self.l2[cur_i2] = prev2 | acc_w2;
            if prev2 == 0 {
                self.l1[cur_i2 >> 6] |= 1u64 << (cur_i2 & 63);
            }
        }
    }

    #[inline(always)]
    fn next_and_clear(&mut self, cur_idx1: &mut usize) -> Option<(usize, u64)> {
        let l1_len = self.active_l1_len;
        let mut i1 = *cur_idx1;
        while i1 < l1_len {
            let w1 = self.l1[i1];
            if w1 != 0 {
                *cur_idx1 = i1;
                let b1 = w1.trailing_zeros() as usize;
                let i2 = (i1 << 6) | b1;
                let w2 = self.l2[i2];
                let b2 = w2.trailing_zeros() as usize;
                let col = (i2 << 6) | b2;
                let val = self.vals[col];
                self.vals[col] = 0;
                let nw2 = w2 & (w2 - 1);
                self.l2[i2] = nw2;
                if nw2 == 0 {
                    self.l1[i1] = w1 & (w1 - 1);
                }
                if val != 0 {
                    return Some((col, val));
                }
                continue;
            }
            i1 += 1;
        }
        *cur_idx1 = l1_len;
        self.dirty = false;
        None
    }
}

// ── Dense row update & counted RREF helpers ────────────────────────

/// Rows × columns of remaining elimination work below which a step runs on one thread.
const PAR_WORK: usize = 1 << 15;

/// Subtract `row[col] · pivot` from a dense row with a monic pivot.
#[inline]
fn eliminate(row: &mut [u64], pivot: &[u64], col: usize, fp: Barrett) {
    let f = row[col];
    if f == 0 {
        return;
    }
    let p = fp.p;
    let neg = p - f;
    note_adds(1);
    row[col] = 0;
    let row = &mut row[col + 1..];
    let pivot = &pivot[col + 1..];
    if !fp.wide {
        let mut updates = 0u64;
        for (x, &y) in row.iter_mut().zip(pivot) {
            if y != 0 {
                *x = fp.reduce(*x + neg * y);
                updates += 1;
            }
        }
        note_mul_adds(updates);
    } else if p < 1 << 63 && row.len() >= 8 {
        let reciprocal = (((neg as u128) << 64) / p as u128) as u64;
        let mut updates = 0u64;
        for (x, &y) in row.iter_mut().zip(pivot) {
            if y != 0 {
                let q = ((y as u128 * reciprocal as u128) >> 64) as u64;
                let r = y.wrapping_mul(neg).wrapping_sub(q.wrapping_mul(p));
                *x = addmod(*x, if r >= p { r - p } else { r }, p);
                updates += 1;
            }
        }
        note_muls(updates);
    } else {
        let mut updates = 0u64;
        for (x, &y) in row.iter_mut().zip(pivot) {
            if y != 0 {
                *x = fp.muladd_wide(*x, neg, y);
                updates += 1;
            }
        }
        note_mul_adds(updates);
    }
}

fn rref_counted(
    rows: &mut Vec<Vec<u64>>,
    fp: Barrett,
    deadline: Option<Instant>,
) -> Option<Vec<usize>> {
    if rows.is_empty() {
        return Some(Vec::new());
    }
    let n_cols = rows[0].len();
    let p = fp.p;
    let mut pivots: Vec<usize> = Vec::new();
    let mut pr = 0usize;
    for c in 0..n_cols {
        if deadline.is_some_and(|d| Instant::now() > d) {
            return None;
        }
        let Some(r) = (pr..rows.len()).find(|&r| rows[r][c] != 0) else {
            continue;
        };
        rows.swap(pr, r);
        let row = &mut rows[pr];
        if row[c] != 1 {
            let inv = invmod(row[c], p);
            row[c] = 1;
            let mut scalings = 0u64;
            for x in &mut row[c + 1..] {
                if *x != 0 {
                    *x = if fp.wide {
                        fp.muladd_wide(0, *x, inv)
                    } else {
                        fp.reduce(*x * inv)
                    };
                    scalings += 1;
                }
            }
            note_muls(scalings);
        }
        let (head, tail) = rows.split_at_mut(pr + 1);
        let prow = &head[pr];
        tail.iter_mut().for_each(|row| eliminate(row, prow, c, fp));
        pivots.push(c);
        pr += 1;
    }
    rows.truncate(pr);
    for i in (1..pr).rev() {
        if deadline.is_some_and(|d| Instant::now() > d) {
            return None;
        }
        let c = pivots[i];
        let (head, tail) = rows.split_at_mut(i);
        let prow = &tail[0];
        head.iter_mut().for_each(|row| eliminate(row, prow, c, fp));
    }
    Some(pivots)
}

/// Exact sparse Reduced Row Echelon Form (RREF) over `n_free` columns (uncounted fast path).
/// Returns sorted `(pivot_free_col, full_monic_sparse_row)` pairs, or `None` on deadline expiry.
fn sparse_rref(
    rows: Vec<Vec<(u32, u64)>>,
    n_free: usize,
    fp: Barrett,
    deadline: Option<Instant>,
) -> Option<Vec<(usize, Vec<(u32, u64)>)>> {
    const NONE: u32 = u32::MAX;
    if rows.is_empty() || n_free == 0 {
        return Some(Vec::new());
    }
    let p = fp.p;
    let mut pivot_at_free = vec![NONE; n_free];
    let mut piv_leads: Vec<u32> = Vec::new();
    let mut piv_tails: Vec<Vec<(u32, u64)>> = Vec::new();
    let mut acc = F4SparseAcc::new();

    for (r_idx, row) in rows.into_iter().enumerate() {
        if row.is_empty() {
            continue;
        }
        if (r_idx & 31) == 0 && deadline.is_some_and(|d| Instant::now() > d) {
            return None;
        }
        acc.prepare(n_free);
        for &(fc, v) in &row {
            acc.set_nonzero(fc as usize, v);
        }
        let mut cur_idx1 = (row[0].0 as usize) >> 12;
        let mut lead_fc_opt: Option<u32> = None;
        let mut lead_val = 0u64;
        let mut tail: Vec<(u32, u64)> = Vec::new();

        while let Some((fc, f)) = acc.next_and_clear(&mut cur_idx1) {
            let pidx = pivot_at_free[fc];
            if pidx != NONE {
                acc.add_mul_pairs(p - f, &piv_tails[pidx as usize], fp);
            } else if lead_fc_opt.is_none() {
                lead_fc_opt = Some(fc as u32);
                lead_val = f;
            } else {
                tail.push((fc as u32, f));
            }
        }

        if let Some(lfc) = lead_fc_opt {
            if lead_val != 1 {
                let inv = invmod_fast(lead_val, p);
                for (_, v) in &mut tail {
                    *v = fp.mul(*v, inv);
                }
            }
            let pidx = piv_leads.len() as u32;
            pivot_at_free[lfc as usize] = pidx;
            piv_leads.push(lfc);
            piv_tails.push(tail);
        }
    }

    if piv_leads.is_empty() {
        return Some(Vec::new());
    }

    let mut order: Vec<usize> = (0..piv_leads.len()).collect();
    order.sort_unstable_by_key(|&i| piv_leads[i]);
    let mut sorted_leads: Vec<u32> = Vec::with_capacity(order.len());
    let mut sorted_tails: Vec<Vec<(u32, u64)>> = Vec::with_capacity(order.len());
    for (new_idx, &old_idx) in order.iter().enumerate() {
        let lfc = piv_leads[old_idx];
        pivot_at_free[lfc as usize] = new_idx as u32;
        sorted_leads.push(lfc);
        sorted_tails.push(std::mem::take(&mut piv_tails[old_idx]));
    }

    for i in (0..sorted_leads.len()).rev() {
        if (i & 63) == 0 && deadline.is_some_and(|d| Instant::now() > d) {
            return None;
        }
        let needs_back = sorted_tails[i]
            .iter()
            .any(|&(fc, _)| pivot_at_free[fc as usize] != NONE);
        if !needs_back {
            continue;
        }
        acc.prepare(n_free);
        let first_fc = sorted_tails[i][0].0 as usize;
        for &(fc, v) in &sorted_tails[i] {
            acc.set_nonzero(fc as usize, v);
        }
        let mut cur_idx1 = first_fc >> 12;
        let mut clean_tail: Vec<(u32, u64)> = Vec::with_capacity(sorted_tails[i].len());
        while let Some((fc, f)) = acc.next_and_clear(&mut cur_idx1) {
            let pidx = pivot_at_free[fc];
            if pidx != NONE {
                acc.add_mul_pairs(p - f, &sorted_tails[pidx as usize], fp);
            } else {
                clean_tail.push((fc as u32, f));
            }
        }
        sorted_tails[i] = clean_tail;
    }

    let mut out = Vec::with_capacity(sorted_leads.len());
    for (lfc, tail) in sorted_leads.into_iter().zip(sorted_tails) {
        let mut full = Vec::with_capacity(1 + tail.len());
        full.push((lfc, 1u64));
        full.extend(tail);
        out.push((lfc as usize, full));
    }
    Some(out)
}

// ── The algorithm ──────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct F4Options {
    pub order: Ordering,
    /// Critical pairs with lcm degree above this are never formed.
    pub max_degree: u32,
    /// Cooperative stop: the run returns `timed_out` once past it.
    pub deadline: Option<Instant>,
    /// Stop once the leading monomials of the basis so far leave at most
    /// this many standard monomials.
    pub stop_staircase: Option<usize>,
}

impl F4Options {
    pub fn new(order: Ordering, max_degree: u32) -> Self {
        F4Options {
            order,
            max_degree,
            deadline: None,
            stop_staircase: None,
        }
    }
    pub fn with_budget(mut self, budget: Duration) -> Self {
        self.deadline = Some(Instant::now() + budget);
        self
    }
    /// See [`F4Options::stop_staircase`].
    pub fn stopping_below(mut self, standard_monomials: usize) -> Self {
        self.stop_staircase = Some(standard_monomials);
        self
    }
}

/// The number of monomials divisible by none of `lms`, or `None` when it exceeds `bound` or is infinite.
fn staircase_at_most(lms: &[&[u32]], n_vars: usize, bound: usize) -> Option<usize> {
    let mut cap = vec![0u32; n_vars];
    for (k, c) in cap.iter_mut().enumerate() {
        *c = lms
            .iter()
            .filter(|m| m.iter().enumerate().all(|(i, &e)| (i == k) == (e > 0)))
            .map(|m| m[k])
            .min()?;
    }
    fn walk(
        k: usize,
        mono: &mut Vec<u32>,
        cap: &[u32],
        lms: &[&[u32]],
        count: &mut usize,
        bound: usize,
    ) -> bool {
        if lms.iter().any(|l| divides(l, mono)) {
            return true;
        }
        if k == cap.len() {
            *count += 1;
            return *count <= bound;
        }
        for e in 0..cap[k] {
            mono[k] = e;
            if !walk(k + 1, mono, cap, lms, count, bound) {
                mono[k] = 0;
                return false;
            }
        }
        mono[k] = 0;
        true
    }
    let mut count = 0usize;
    let mut mono = vec![0u32; n_vars];
    walk(0, &mut mono, &cap, lms, &mut count, bound).then_some(count)
}

#[derive(Clone, Debug)]
pub struct F4Report {
    /// The (interreduced) degree-bounded basis, `[1]` when inconsistent.
    pub basis: Vec<Poly>,
    pub inconsistent: bool,
    /// Highest pair degree processed.
    pub degree_reached: u32,
    /// Degree of the step at which `1` appeared, or at which the last
    /// new basis element was found.
    pub solving_degree: u32,
    /// The highest step degree at which the run learned something new.
    pub solving_degree_max: u32,
    /// The widest matrix up to and including the last productive step.
    pub max_cols_to_solution: usize,
    /// Steps up to and including the last productive one.
    pub steps_to_solution: usize,
    pub steps: usize,
    pub max_rows: usize,
    pub max_cols: usize,
    /// `(pair degree, matrix columns)` for every processed F4 level.
    /// The historical global `max_cols` remains the maximum of these values.
    pub level_max_cols: Vec<(u32, usize)>,
    pub ms: f64,
    pub timed_out: bool,
    /// Pairs dropped because their lcm degree exceeded the bound.
    pub pairs_above_bound: usize,
    /// When the run stopped early (`F4Options::stop_staircase`), the staircase dimension at stop.
    pub staircase_at_stop: Option<usize>,
}

struct Pair {
    i: usize,
    j: usize,
    supp: u64,
    degree: u32,
    lcm: Vec<u32>,
    seq: u64,
}

/// Becker–Weispfenning / Gebauer–Möller `UPDATE` step for inserting `basis[k]` with leading
/// monomial `(h_supp, h_deg, h)`. Valid under every monomial ordering (`Lex`, `Grlex`, `Grevlex`).
#[allow(clippy::too_many_arguments)]
fn gm_update(
    h: &[u32],
    h_supp: u64,
    h_deg: u32,
    lms: &[Vec<u32>],
    lm_supps: &[u64],
    lm_degs: &[u32],
    alive: &mut [bool],
    pairs: &mut Vec<Pair>,
    k: usize,
    n_vars: usize,
    max_degree: u32,
    next_seq: &mut u64,
    pairs_above_bound: &mut usize,
) {
    pairs.retain(|pr| {
        if !divides_meta(h_supp, h_deg, h, pr.supp, pr.degree, &pr.lcm) {
            return true;
        }
        let eq_ik = lms[pr.i]
            .iter()
            .zip(h)
            .zip(&pr.lcm)
            .all(|((&a, &b), &l)| a.max(b) == l);
        if eq_ik {
            return true;
        }
        let eq_jk = lms[pr.j]
            .iter()
            .zip(h)
            .zip(&pr.lcm)
            .all(|((&a, &b), &l)| a.max(b) == l);
        eq_jk
    });

    let mut cands: Vec<(usize, u64, u32, bool, Vec<u32>)> = Vec::with_capacity(k);
    for i in 0..k {
        if !alive[i] {
            continue;
        }
        let cp = is_coprime(lm_supps[i], &lms[i], h_supp, h, n_vars);
        let (ls, ld, lvec) = mono_lcm(&lms[i], h);
        cands.push((i, ls, ld, cp, lvec));
    }
    cands.sort_unstable_by(|a, b| a.2.cmp(&b.2).then_with(|| a.0.cmp(&b.0)));

    let m = cands.len();
    let mut kept = vec![true; m];
    for a in 0..m {
        if !kept[a] {
            continue;
        }
        if cands[a].3 {
            kept[a] = false;
            let (_, sa, da, _, ref la) = cands[a];
            for b in (a + 1)..m {
                if kept[b] && divides_meta(sa, da, la, cands[b].1, cands[b].2, &cands[b].4) {
                    kept[b] = false;
                }
            }
        } else {
            let (_, sa, da, _, ref la) = cands[a];
            for b in (a + 1)..m {
                if !kept[b] {
                    continue;
                }
                if cands[b].2 == da && cands[b].4 == *la {
                    if cands[b].3 {
                        kept[a] = false;
                        kept[b] = false;
                        for c in (b + 1)..m {
                            if kept[c]
                                && divides_meta(sa, da, la, cands[c].1, cands[c].2, &cands[c].4)
                            {
                                kept[c] = false;
                            }
                        }
                        break;
                    } else {
                        kept[b] = false;
                    }
                } else if divides_meta(sa, da, la, cands[b].1, cands[b].2, &cands[b].4) {
                    kept[b] = false;
                }
            }
        }
    }

    for i in 0..k {
        if alive[i] && divides_meta(h_supp, h_deg, h, lm_supps[i], lm_degs[i], &lms[i]) {
            alive[i] = false;
        }
    }

    for ((i, ls, ld, cp, lvec), keep) in cands.into_iter().zip(kept) {
        if !cp && keep {
            if ld > max_degree {
                *pairs_above_bound += 1;
            } else {
                let seq = *next_seq;
                *next_seq += 1;
                pairs.push(Pair {
                    i,
                    j: k,
                    supp: ls,
                    degree: ld,
                    lcm: lvec,
                    seq,
                });
            }
        }
    }
}

/// Exact counted diagnostic F4 implementation used exclusively inside [`with_field_op_counting`],
/// preserving deterministic split-graph operation ledgers bit-for-bit.
fn f4_counted_exact(input: &[Poly], n_vars: usize, p: u64, opts: &F4Options) -> F4Report {
    struct CountedPair {
        i: usize,
        j: usize,
        lcm: Vec<u32>,
        degree: u32,
    }

    let t0 = Instant::now();
    let fp = Barrett::new(p);
    let ord = opts.order;
    let mut basis: Vec<Poly> = Vec::new();
    let mut alive: Vec<bool> = Vec::new();
    let mut pairs: Vec<CountedPair> = Vec::new();
    let mut pairs_above_bound = 0usize;
    let mut level_max_cols = Vec::new();

    let report = |basis: &[Poly],
                  alive: &[bool],
                  inconsistent,
                  dr,
                  sd,
                  steps,
                  mr,
                  mc,
                  to,
                  pab,
                  learned: (u32, usize, usize),
                  levels: &[(u32, usize)]| {
        let b: Vec<Poly> = if inconsistent {
            vec![vec![(vec![0; n_vars], 1)]]
        } else {
            basis
                .iter()
                .zip(alive)
                .filter(|(_, &a)| a)
                .map(|(f, _)| f.clone())
                .collect()
        };
        F4Report {
            basis: b,
            inconsistent,
            degree_reached: dr,
            solving_degree: sd,
            solving_degree_max: learned.0,
            max_cols_to_solution: learned.1,
            steps_to_solution: learned.2,
            steps,
            max_rows: mr,
            max_cols: mc,
            level_max_cols: levels.to_vec(),
            ms: t0.elapsed().as_secs_f64() * 1e3,
            timed_out: to,
            pairs_above_bound: pab,
            staircase_at_stop: None,
        }
    };

    let add = |f: Poly,
               basis: &mut Vec<Poly>,
               alive: &mut Vec<bool>,
               pairs: &mut Vec<CountedPair>,
               max_degree: u32,
               pairs_above_bound: &mut usize| {
        let lm = f[0].0.clone();
        let k = basis.len();
        for i in 0..k {
            if !alive[i] {
                continue;
            }
            let lmi = &basis[i][0].0;
            if divides(&lm, lmi) {
                alive[i] = false;
            }
            if lm.iter().zip(lmi).all(|(a, b)| *a == 0 || *b == 0) {
                continue;
            }
            let l: Vec<u32> = lm.iter().zip(lmi).map(|(a, b)| *a.max(b)).collect();
            let d = total_degree(&l);
            if d > max_degree {
                *pairs_above_bound += 1;
                continue;
            }
            pairs.push(CountedPair {
                i,
                j: k,
                lcm: l,
                degree: d,
            });
        }
        basis.push(f);
        alive.push(true);
    };

    for f in input {
        let f = normalise(f, p, ord);
        if f.is_empty() {
            continue;
        }
        if total_degree(&f[0].0) == 0 {
            return report(
                &basis,
                &alive,
                true,
                0,
                0,
                0,
                0,
                0,
                false,
                0,
                (0, 0, 0),
                &level_max_cols,
            );
        }
        add(
            f,
            &mut basis,
            &mut alive,
            &mut pairs,
            opts.max_degree,
            &mut pairs_above_bound,
        );
    }

    let mut steps = 0usize;
    let mut max_rows = 0usize;
    let mut max_cols = 0usize;
    let mut degree_reached = 0u32;
    let mut solving_degree = 0u32;
    let mut learned = (0u32, 0usize, 0usize);
    let mut staircase_at_stop: Option<usize> = None;

    while !pairs.is_empty() {
        if let Some(d) = opts.deadline {
            if Instant::now() > d {
                return report(
                    &basis,
                    &alive,
                    false,
                    degree_reached,
                    solving_degree,
                    steps,
                    max_rows,
                    max_cols,
                    true,
                    pairs_above_bound,
                    learned,
                    &level_max_cols,
                );
            }
        }
        let d = pairs.iter().map(|pr| pr.degree).min().unwrap();
        degree_reached = degree_reached.max(d);
        let (selected, rest): (Vec<CountedPair>, Vec<CountedPair>) =
            pairs.drain(..).partition(|pr| pr.degree == d);
        pairs = rest;

        let mut rows_poly: Vec<(usize, Vec<u32>)> = Vec::new();
        let mut seen: FxSet<(usize, Vec<u32>)> = FxSet::default();
        for pr in &selected {
            for &idx in &[pr.i, pr.j] {
                let m: Vec<u32> = pr
                    .lcm
                    .iter()
                    .zip(&basis[idx][0].0)
                    .map(|(a, b)| a - b)
                    .collect();
                if seen.insert((idx, m.clone())) {
                    rows_poly.push((idx, m));
                }
            }
        }
        let n_pair_rows = rows_poly.len();
        let mut monomials: FxSet<Vec<u32>> = FxSet::default();
        let mut done: FxSet<Vec<u32>> = FxSet::default();
        let mut queue: Vec<Vec<u32>> = Vec::new();
        for (idx, m) in &rows_poly {
            for (e, _) in &basis[*idx] {
                let em: Vec<u32> = e.iter().zip(m).map(|(x, y)| x + y).collect();
                if monomials.insert(em.clone()) {
                    queue.push(em);
                }
            }
            let lm: Vec<u32> = basis[*idx][0].0.iter().zip(m).map(|(x, y)| x + y).collect();
            done.insert(lm);
        }
        while let Some(mono) = queue.pop() {
            if done.contains(&mono) {
                continue;
            }
            done.insert(mono.clone());
            if let Some(idx) =
                (0..basis.len()).find(|&i| alive[i] && divides(&basis[i][0].0, &mono))
            {
                let m: Vec<u32> = mono
                    .iter()
                    .zip(&basis[idx][0].0)
                    .map(|(a, b)| a - b)
                    .collect();
                if seen.insert((idx, m.clone())) {
                    for (e, _) in &basis[idx] {
                        let em: Vec<u32> = e.iter().zip(&m).map(|(x, y)| x + y).collect();
                        if monomials.insert(em.clone()) {
                            queue.push(em);
                        }
                    }
                    rows_poly.push((idx, m));
                }
            }
        }

        let mut cols: Vec<Vec<u32>> = monomials.into_iter().collect();
        cols.sort_unstable_by(|a, b| cmp_monomial(b, a, ord));
        let col_of: FxMap<&[u32], u32> = cols
            .iter()
            .enumerate()
            .map(|(i, m)| (m.as_slice(), i as u32))
            .collect();
        let n_cols = cols.len();
        let to_sparse = |(idx, m): &(usize, Vec<u32>)| -> Vec<(u32, u64)> {
            let mut em = vec![0u32; n_vars];
            basis[*idx]
                .iter()
                .map(|(e, c)| {
                    for (k, x) in em.iter_mut().enumerate() {
                        *x = e[k] + m[k];
                    }
                    (col_of[em.as_slice()], *c)
                })
                .collect()
        };
        let sparse: Vec<Vec<(u32, u64)>> = rows_poly.iter().map(to_sparse).collect();
        let mut input_lm = vec![false; n_cols];
        for r in &sparse {
            input_lm[r[0].0 as usize] = true;
        }
        max_rows = max_rows.max(sparse.len());
        max_cols = max_cols.max(n_cols);
        level_max_cols.push((d, n_cols));
        steps += 1;

        let (pair_rows, reducers) = sparse.split_at(n_pair_rows);
        const NONE: u32 = u32::MAX;
        let mut reducer_at = vec![NONE; n_cols];
        for (k, r) in reducers.iter().enumerate() {
            reducer_at[r[0].0 as usize] = k as u32;
        }
        let free_cols: Vec<usize> = (0..n_cols).filter(|&c| reducer_at[c] == NONE).collect();
        let deadline = opts.deadline;
        let reduce_pair_row = |r: &Vec<(u32, u64)>| -> Option<Vec<u64>> {
            if deadline.is_some_and(|d| Instant::now() > d) {
                return None;
            }
            let mut acc = vec![0u64; n_cols];
            for &(c, v) in r {
                acc[c as usize] = v;
            }
            for c in r[0].0 as usize..n_cols {
                let f = acc[c];
                if f == 0 || reducer_at[c] == NONE {
                    continue;
                }
                acc[c] = 0;
                let neg = p - f;
                note_adds(1);
                if fp.wide {
                    let mut updates = 0u64;
                    for &(cc, v) in &reducers[reducer_at[c] as usize][1..] {
                        let x = &mut acc[cc as usize];
                        *x = fp.muladd_wide(*x, neg, v);
                        updates += 1;
                    }
                    note_mul_adds(updates);
                    continue;
                }
                let mut updates = 0u64;
                for &(cc, v) in &reducers[reducer_at[c] as usize][1..] {
                    let x = &mut acc[cc as usize];
                    *x = fp.reduce(*x + neg * v);
                    updates += 1;
                }
                note_mul_adds(updates);
            }
            let row: Vec<u64> = free_cols.iter().map(|&c| acc[c]).collect();
            Some(row)
        };
        let reduced: Option<Vec<Vec<u64>>> = pair_rows.iter().map(reduce_pair_row).collect();
        let pivots = reduced.and_then(|mut rows| {
            rows.retain(|r| r.iter().any(|&v| v != 0));
            rref_counted(&mut rows, fp, deadline).map(|piv| (rows, piv))
        });
        let Some((rows, pivots)) = pivots else {
            return report(
                &basis,
                &alive,
                false,
                degree_reached,
                solving_degree,
                steps,
                max_rows,
                max_cols,
                true,
                pairs_above_bound,
                learned,
                &level_max_cols,
            );
        };

        let mut new_polys: Vec<Poly> = Vec::new();
        for (row, &c) in rows.iter().zip(&pivots) {
            if input_lm[free_cols[c]] {
                continue;
            }
            let poly: Poly = row
                .iter()
                .enumerate()
                .filter(|(_, &v)| v != 0)
                .map(|(j, &v)| (cols[free_cols[j]].clone(), v))
                .collect();
            if total_degree(&poly[0].0) == 0 {
                return report(
                    &basis,
                    &alive,
                    true,
                    degree_reached,
                    d,
                    steps,
                    max_rows,
                    max_cols,
                    false,
                    pairs_above_bound,
                    (learned.0.max(d), max_cols, steps),
                    &level_max_cols,
                );
            }
            new_polys.push(poly);
        }
        let learned_now = !new_polys.is_empty();
        if learned_now {
            solving_degree = d;
            learned = (learned.0.max(d), max_cols, steps);
        }
        for f in new_polys {
            add(
                f,
                &mut basis,
                &mut alive,
                &mut pairs,
                opts.max_degree,
                &mut pairs_above_bound,
            );
        }
        if let (Some(bound), true) = (opts.stop_staircase, learned_now && !pairs.is_empty()) {
            let lms: Vec<&[u32]> = basis
                .iter()
                .zip(&alive)
                .filter(|(_, &a)| a)
                .map(|(f, _)| f[0].0.as_slice())
                .collect();
            if let Some(count) = staircase_at_most(&lms, n_vars, bound) {
                staircase_at_stop = Some(count);
                break;
            }
        }
    }

    let mut reduced: Vec<Poly> = basis
        .iter()
        .zip(&alive)
        .filter(|(_, &a)| a)
        .map(|(f, _)| f.clone())
        .collect();
    reduced = interreduce_counted(&reduced, p, ord);
    F4Report {
        basis: reduced,
        inconsistent: false,
        degree_reached,
        solving_degree,
        solving_degree_max: learned.0,
        max_cols_to_solution: learned.1,
        steps_to_solution: learned.2,
        steps,
        max_rows,
        max_cols,
        level_max_cols,
        ms: t0.elapsed().as_secs_f64() * 1e3,
        timed_out: false,
        pairs_above_bound,
        staircase_at_stop,
    }
}

/// Degree-bounded F4.
pub fn f4(input: &[Poly], n_vars: usize, p: u64, opts: &F4Options) -> F4Report {
    if is_counting_ops() {
        return f4_counted_exact(input, n_vars, p, opts);
    }
    const NONE: u32 = u32::MAX;
    const IS_FREE_BIT: u32 = 0x8000_0000;

    let t0 = Instant::now();
    let debug = std::env::var("F4_DEBUG").is_ok();
    if debug {
        eprintln!(
            "f4: {} polys in {n_vars} vars over F_{p}, degrees {:?}",
            input.len(),
            input
                .iter()
                .map(|f| f.iter().map(|(e, _)| total_degree(e)).max().unwrap_or(0))
                .collect::<Vec<_>>()
        );
    }
    let fp = Barrett::new(p);
    let ord = opts.order;

    let mut basis: Vec<Poly> = Vec::new();
    let mut basis_coeffs: Vec<Vec<u64>> = Vec::new();
    let mut lms: Vec<Vec<u32>> = Vec::new();
    let mut lm_supps: Vec<u64> = Vec::new();
    let mut lm_degs: Vec<u32> = Vec::new();
    let mut alive: Vec<bool> = Vec::new();
    let mut pairs: Vec<Pair> = Vec::new();
    let mut next_seq = 0u64;
    let mut pairs_above_bound = 0usize;
    let mut level_max_cols: Vec<(u32, usize)> = Vec::new();

    let report = |basis: &[Poly],
                  alive: &[bool],
                  inconsistent,
                  dr,
                  sd,
                  steps,
                  mr,
                  mc,
                  to,
                  pab,
                  learned: (u32, usize, usize),
                  levels: &[(u32, usize)]| {
        let b: Vec<Poly> = if inconsistent {
            vec![vec![(vec![0; n_vars], 1)]]
        } else {
            basis
                .iter()
                .zip(alive)
                .filter(|(_, &a)| a)
                .map(|(f, _)| f.clone())
                .collect()
        };
        F4Report {
            basis: b,
            inconsistent,
            degree_reached: dr,
            solving_degree: sd,
            solving_degree_max: learned.0,
            max_cols_to_solution: learned.1,
            steps_to_solution: learned.2,
            steps,
            max_rows: mr,
            max_cols: mc,
            level_max_cols: levels.to_vec(),
            ms: t0.elapsed().as_secs_f64() * 1e3,
            timed_out: to,
            pairs_above_bound: pab,
            staircase_at_stop: None,
        }
    };

    let mut add_to_basis = |f: Poly,
                            basis: &mut Vec<Poly>,
                            basis_coeffs: &mut Vec<Vec<u64>>,
                            lms: &mut Vec<Vec<u32>>,
                            lm_supps: &mut Vec<u64>,
                            lm_degs: &mut Vec<u32>,
                            alive: &mut Vec<bool>,
                            pairs: &mut Vec<Pair>,
                            pairs_above_bound: &mut usize| {
        let h = f[0].0.clone();
        let hs = supp_mask(&h);
        let hd = total_degree(&h);
        let k = basis.len();
        gm_update(
            &h,
            hs,
            hd,
            lms,
            lm_supps,
            lm_degs,
            alive,
            pairs,
            k,
            n_vars,
            opts.max_degree,
            &mut next_seq,
            pairs_above_bound,
        );
        let coeffs: Vec<u64> = f.iter().map(|&(_, c)| c).collect();
        lms.push(h);
        lm_supps.push(hs);
        lm_degs.push(hd);
        basis_coeffs.push(coeffs);
        basis.push(f);
        alive.push(true);
    };

    let mut norm_inputs: Vec<Poly> = Vec::with_capacity(input.len());
    for f in input {
        let f = normalise_fast(f, p, ord);
        if f.is_empty() {
            continue;
        }
        if total_degree(&f[0].0) == 0 {
            return report(
                &basis,
                &alive,
                true,
                0,
                0,
                0,
                0,
                0,
                false,
                0,
                (0, 0, 0),
                &level_max_cols,
            );
        }
        norm_inputs.push(f);
    }
    norm_inputs.sort_by(|a, b| cmp_monomial(&a[0].0, &b[0].0, ord));
    for f in norm_inputs {
        add_to_basis(
            f,
            &mut basis,
            &mut basis_coeffs,
            &mut lms,
            &mut lm_supps,
            &mut lm_degs,
            &mut alive,
            &mut pairs,
            &mut pairs_above_bound,
        );
    }

    let mut steps = 0usize;
    let mut max_rows = 0usize;
    let mut max_cols = 0usize;
    let mut degree_reached = 0u32;
    let mut solving_degree = 0u32;
    let mut learned = (0u32, 0usize, 0usize);
    let mut staircase_at_stop: Option<usize> = None;

    let mut lm_buckets: Vec<Vec<(usize, u64, u32)>> = vec![Vec::new(); 64];
    let mut mono_id_map: FxMap<Vec<u32>, u32> = FxMap::default();
    let mut monos: Vec<(u64, u32, Vec<u32>)> = Vec::new();
    let mut done: Vec<bool> = Vec::new();
    let mut queue: Vec<u32> = Vec::new();
    let mut raw_row_meta: Vec<(usize, usize, usize)> = Vec::new();
    let mut raw_col_ids: Vec<u32> = Vec::new();
    let mut serial_acc = F4SparseAcc::new();

    while !pairs.is_empty() {
        if debug {
            eprintln!("f4: {} pairs pending, basis {}", pairs.len(), basis.len());
        }
        if let Some(dl) = opts.deadline {
            if Instant::now() > dl {
                return report(
                    &basis,
                    &alive,
                    false,
                    degree_reached,
                    solving_degree,
                    steps,
                    max_rows,
                    max_cols,
                    true,
                    pairs_above_bound,
                    learned,
                    &level_max_cols,
                );
            }
        }

        let d = pairs.iter().map(|pr| pr.degree).min().unwrap();
        degree_reached = degree_reached.max(d);
        let (mut selected, rest): (Vec<Pair>, Vec<Pair>) =
            pairs.drain(..).partition(|pr| pr.degree == d);
        pairs = rest;
        selected.sort_unstable_by_key(|pr| pr.seq);

        for b in &mut lm_buckets {
            b.clear();
        }
        for i in 0..basis.len() {
            if alive[i] {
                let s = lm_supps[i];
                let anchor = if s == 0 {
                    0
                } else {
                    63 - (s.leading_zeros() as usize)
                };
                lm_buckets[anchor].push((i, s, lm_degs[i]));
            }
        }

        mono_id_map.clear();
        monos.clear();
        done.clear();
        queue.clear();
        raw_row_meta.clear();
        raw_col_ids.clear();

        let intern_mono = |em: Vec<u32>,
                           mono_id_map: &mut FxMap<Vec<u32>, u32>,
                           monos: &mut Vec<(u64, u32, Vec<u32>)>,
                           done: &mut Vec<bool>,
                           queue: &mut Vec<u32>|
         -> u32 {
            if let Some(&id) = mono_id_map.get(em.as_slice()) {
                return id;
            }
            let id = monos.len() as u32;
            let s = supp_mask(&em);
            let dg = total_degree(&em);
            mono_id_map.insert(em.clone(), id);
            monos.push((s, dg, em));
            done.push(false);
            queue.push(id);
            id
        };

        let mut seed_seen: FxMap<(usize, Vec<u32>), ()> = FxMap::default();
        let mut mult_buf = vec![0u32; n_vars];
        for pr in &selected {
            for &idx in &[pr.i, pr.j] {
                for k in 0..n_vars {
                    mult_buf[k] = pr.lcm[k] - basis[idx][0].0[k];
                }
                let key = (idx, mult_buf.clone());
                if let std::collections::hash_map::Entry::Vacant(e) = seed_seen.entry(key) {
                    let m = e.key().1.clone();
                    e.insert(());
                    let start = raw_col_ids.len();
                    for (term_e, _) in &basis[idx] {
                        let em: Vec<u32> = term_e.iter().zip(&m).map(|(&x, &y)| x + y).collect();
                        let id =
                            intern_mono(em, &mut mono_id_map, &mut monos, &mut done, &mut queue);
                        raw_col_ids.push(id);
                    }
                    done[raw_col_ids[start] as usize] = true;
                    raw_row_meta.push((idx, start, basis[idx].len()));
                }
            }
        }
        let n_pair_rows = raw_row_meta.len();

        let mut q_head = 0usize;
        while q_head < queue.len() {
            if (q_head & 1023) == 0 && opts.deadline.is_some_and(|dl| Instant::now() > dl) {
                return report(
                    &basis,
                    &alive,
                    false,
                    degree_reached,
                    solving_degree,
                    steps,
                    max_rows,
                    max_cols,
                    true,
                    pairs_above_bound,
                    learned,
                    &level_max_cols,
                );
            }
            let id = queue[q_head] as usize;
            q_head += 1;
            if done[id] {
                continue;
            }
            done[id] = true;

            let (m_supp, m_deg) = (monos[id].0, monos[id].1);
            let mut best_b = usize::MAX;
            let mut rem = m_supp;
            while rem != 0 {
                let v = 63 - (rem.leading_zeros() as usize);
                rem &= !(1u64 << v);
                for &(b_idx, s, dg) in &lm_buckets[v] {
                    if b_idx >= best_b {
                        break;
                    }
                    if divides_meta(s, dg, &lms[b_idx], m_supp, m_deg, &monos[id].2) {
                        best_b = b_idx;
                        break;
                    }
                }
            }
            if best_b != usize::MAX {
                for k in 0..n_vars {
                    mult_buf[k] = monos[id].2[k] - lms[best_b][k];
                }
                let start = raw_col_ids.len();
                for (term_e, _) in &basis[best_b] {
                    let em: Vec<u32> = term_e.iter().zip(&mult_buf).map(|(&x, &y)| x + y).collect();
                    let tid = intern_mono(em, &mut mono_id_map, &mut monos, &mut done, &mut queue);
                    raw_col_ids.push(tid);
                }
                raw_row_meta.push((best_b, start, basis[best_b].len()));
            }
        }

        let n_cols = monos.len();
        let n_rows = raw_row_meta.len();
        max_rows = max_rows.max(n_rows);
        max_cols = max_cols.max(n_cols);
        level_max_cols.push((d, n_cols));
        steps += 1;

        let mut col_to_id: Vec<u32> = (0..n_cols as u32).collect();
        col_to_id.sort_unstable_by(|&a, &b| {
            cmp_monomial(&monos[b as usize].2, &monos[a as usize].2, ord)
        });
        let mut col_of_id = vec![0u32; n_cols];
        for (col, &id) in col_to_id.iter().enumerate() {
            col_of_id[id as usize] = col as u32;
        }
        for id in &mut raw_col_ids {
            *id = col_of_id[*id as usize];
        }

        let mut input_lm = vec![false; n_cols];
        for &(_, start, _) in &raw_row_meta {
            input_lm[raw_col_ids[start] as usize] = true;
        }

        let (pair_meta, red_meta) = raw_row_meta.split_at(n_pair_rows);
        let mut col_dispatch = vec![NONE; n_cols];
        for (r_idx, &(_, start, _)) in red_meta.iter().enumerate() {
            col_dispatch[raw_col_ids[start] as usize] = r_idx as u32;
        }
        let mut free_cols: Vec<usize> = Vec::new();
        for (c, slot) in col_dispatch.iter_mut().enumerate() {
            if *slot == NONE {
                let fc = free_cols.len() as u32;
                *slot = IS_FREE_BIT | fc;
                free_cols.push(c);
            }
        }
        let n_free = free_cols.len();
        let deadline = opts.deadline;

        let reduce_one_pair = |&(b_idx, start, len): &(usize, usize, usize),
                               acc: &mut F4SparseAcc|
         -> Result<Vec<(u32, u64)>, ()> {
            if deadline.is_some_and(|dl| Instant::now() > dl) {
                return Err(());
            }
            let r_cols = &raw_col_ids[start..(start + len)];
            let r_coeffs = &basis_coeffs[b_idx];
            acc.prepare(n_cols);
            for (&c, &v) in r_cols.iter().zip(r_coeffs) {
                acc.set_nonzero(c as usize, v);
            }
            let mut cur_idx1 = (r_cols[0] as usize) >> 12;
            let mut free_out: Vec<(u32, u64)> = Vec::new();
            while let Some((c, f)) = acc.next_and_clear(&mut cur_idx1) {
                let tag = col_dispatch[c];
                if (tag & IS_FREE_BIT) != 0 {
                    free_out.push((tag & !IS_FREE_BIT, f));
                } else {
                    let (rb_idx, rstart, rlen) = red_meta[tag as usize];
                    if rlen > 1 {
                        let red_cols = &raw_col_ids[(rstart + 1)..(rstart + rlen)];
                        let red_coeffs = &basis_coeffs[rb_idx][1..];
                        acc.add_mul_zip(p - f, red_cols, red_coeffs, fp);
                    }
                }
            }
            Ok(free_out)
        };

        let parallel = n_rows * n_cols > PAR_WORK && n_pair_rows >= 2;
        let reduced_rows: Option<Vec<Vec<(u32, u64)>>> = if parallel {
            pair_meta
                .par_chunks(32)
                .map(|chunk| {
                    let mut local_acc = F4SparseAcc::new();
                    let mut out = Vec::with_capacity(chunk.len());
                    for meta in chunk {
                        let row = reduce_one_pair(meta, &mut local_acc).ok()?;
                        if !row.is_empty() {
                            out.push(row);
                        }
                    }
                    Some(out)
                })
                .collect::<Option<Vec<Vec<Vec<(u32, u64)>>>>>()
                .map(|chunks| chunks.into_iter().flatten().collect())
        } else {
            let mut out = Vec::with_capacity(pair_meta.len());
            let mut ok = true;
            for meta in pair_meta {
                match reduce_one_pair(meta, &mut serial_acc) {
                    Ok(row) => {
                        if !row.is_empty() {
                            out.push(row);
                        }
                    }
                    Err(()) => {
                        ok = false;
                        break;
                    }
                }
            }
            ok.then_some(out)
        };

        let rref_pivots = reduced_rows.and_then(|rows| sparse_rref(rows, n_free, fp, deadline));

        if debug {
            eprintln!(
                "f4 step {steps}: degree {d}, {} pairs, {n_rows} rows × {n_cols} cols, {} pivots, basis {}",
                selected.len(),
                red_meta.len() + rref_pivots.as_ref().map_or(0, Vec::len),
                basis.len()
            );
        }

        let Some(pivots) = rref_pivots else {
            return report(
                &basis,
                &alive,
                false,
                degree_reached,
                solving_degree,
                steps,
                max_rows,
                max_cols,
                true,
                pairs_above_bound,
                learned,
                &level_max_cols,
            );
        };

        let mut new_polys: Vec<Poly> = Vec::new();
        for (lead_fc, srow) in pivots {
            if input_lm[free_cols[lead_fc]] {
                continue;
            }
            let poly: Poly = srow
                .into_iter()
                .map(|(fc, v)| {
                    let mono_id = col_to_id[free_cols[fc as usize]] as usize;
                    (monos[mono_id].2.clone(), v)
                })
                .collect();
            if total_degree(&poly[0].0) == 0 {
                return report(
                    &basis,
                    &alive,
                    true,
                    degree_reached,
                    d,
                    steps,
                    max_rows,
                    max_cols,
                    false,
                    pairs_above_bound,
                    (learned.0.max(d), max_cols, steps),
                    &level_max_cols,
                );
            }
            new_polys.push(poly);
        }

        let learned_now = !new_polys.is_empty();
        if learned_now {
            solving_degree = d;
            learned = (learned.0.max(d), max_cols, steps);
        }
        for f in new_polys {
            add_to_basis(
                f,
                &mut basis,
                &mut basis_coeffs,
                &mut lms,
                &mut lm_supps,
                &mut lm_degs,
                &mut alive,
                &mut pairs,
                &mut pairs_above_bound,
            );
        }
        if let (Some(bound), true) = (opts.stop_staircase, learned_now && !pairs.is_empty()) {
            let active_lms: Vec<&[u32]> = basis
                .iter()
                .zip(&alive)
                .filter(|(_, &a)| a)
                .map(|(f, _)| f[0].0.as_slice())
                .collect();
            if let Some(count) = staircase_at_most(&active_lms, n_vars, bound) {
                staircase_at_stop = Some(count);
                break;
            }
        }
    }

    let mut reduced: Vec<Poly> = basis
        .iter()
        .zip(&alive)
        .filter(|(_, &a)| a)
        .map(|(f, _)| f.clone())
        .collect();
    reduced = interreduce(&reduced, p, ord);
    F4Report {
        basis: reduced,
        inconsistent: false,
        degree_reached,
        solving_degree,
        solving_degree_max: learned.0,
        max_cols_to_solution: learned.1,
        steps_to_solution: learned.2,
        steps,
        max_rows,
        max_cols,
        level_max_cols,
        ms: t0.elapsed().as_secs_f64() * 1e3,
        timed_out: false,
        pairs_above_bound,
        staircase_at_stop,
    }
}

/// A monomial ordered by `cmp_monomial` under a fixed ordering, for the work heap of [`reduce`].
struct Keyed<'a>(Vec<u32>, &'a Ordering);

impl PartialEq for Keyed<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl Eq for Keyed<'_> {}
impl PartialOrd for Keyed<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Keyed<'_> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        cmp_monomial(&self.0, &other.0, *self.1)
    }
}

fn reduce_skipping_counted(f: &Poly, basis: &[Poly], skip: usize, p: u64, ord: Ordering) -> Poly {
    let mut work: FxMap<Vec<u32>, u64> = FxMap::default();
    let mut heap: std::collections::BinaryHeap<Keyed> = std::collections::BinaryHeap::new();
    for (e, c) in f {
        let v = work.entry(e.clone()).or_insert_with(|| {
            heap.push(Keyed(e.clone(), &ord));
            0
        });
        *v = addmod(*v, c % p, p);
    }
    let mut out: Vec<(Vec<u32>, u64)> = Vec::new();
    while let Some(Keyed(mono, _)) = heap.pop() {
        let Some(c) = work.remove(&mono) else {
            continue;
        };
        if c == 0 {
            continue;
        }
        let g = basis
            .iter()
            .enumerate()
            .find(|&(j, g)| j != skip && divides(&g[0].0, &mono));
        if let Some((_, g)) = g {
            let neg = p - c;
            note_adds(1);
            for (e, gc) in &g[1..] {
                let em: Vec<u32> = e
                    .iter()
                    .zip(&mono)
                    .zip(&g[0].0)
                    .map(|((x, a), b)| x + a - b)
                    .collect();
                let v = work.entry(em).or_insert_with_key(|k| {
                    heap.push(Keyed(k.clone(), &ord));
                    0
                });
                *v = addmod(*v, mulmod(neg, *gc, p), p);
            }
        } else {
            out.push((mono, c));
        }
    }
    out
}

fn interreduce_counted(basis: &[Poly], p: u64, ord: Ordering) -> Vec<Poly> {
    let mut keep: Vec<Poly> = Vec::new();
    for (i, f) in basis.iter().enumerate() {
        let redundant = basis
            .iter()
            .enumerate()
            .any(|(j, g)| j != i && divides(&g[0].0, &f[0].0) && (g[0].0 != f[0].0 || j < i));
        if !redundant {
            keep.push(f.clone());
        }
    }
    let mut out = keep;
    out.sort_by(|a, b| cmp_monomial(&a[0].0, &b[0].0, ord));
    for i in 0..out.len() {
        let r = reduce_skipping_counted(&out[i], &out, i, p, ord);
        if !r.is_empty() {
            out[i] = normalise(&r, p, ord);
        }
    }
    out
}

/// Reduce `f` by `basis` (full reduction of every term).
pub fn reduce(f: &Poly, basis: &[Poly], p: u64, ord: Ordering) -> Poly {
    if is_counting_ops() {
        return reduce_skipping_counted(f, basis, usize::MAX, p, ord);
    }
    let meta: Vec<(u64, u32)> = basis
        .iter()
        .map(|g| (supp_mask(&g[0].0), total_degree(&g[0].0)))
        .collect();
    reduce_skipping_with_meta(f, basis, &meta, usize::MAX, p, ord)
}

fn reduce_skipping_with_meta(
    f: &Poly,
    basis: &[Poly],
    meta: &[(u64, u32)],
    skip: usize,
    p: u64,
    ord: Ordering,
) -> Poly {
    let fp = Barrett::new(p);
    let mut work: FxMap<Vec<u32>, u64> = FxMap::default();
    let mut heap: std::collections::BinaryHeap<Keyed> = std::collections::BinaryHeap::new();
    for (e, c) in f {
        let v = work.entry(e.clone()).or_insert_with(|| {
            heap.push(Keyed(e.clone(), &ord));
            0
        });
        *v = addmod_fast(*v, c % p, p);
    }
    let mut out: Vec<(Vec<u32>, u64)> = Vec::new();
    while let Some(Keyed(mono, _)) = heap.pop() {
        let Some(c) = work.remove(&mono) else {
            continue;
        };
        if c == 0 {
            continue;
        }
        let m_supp = supp_mask(&mono);
        let m_deg = total_degree(&mono);
        let g = basis.iter().enumerate().find(|&(j, g)| {
            j != skip && divides_meta(meta[j].0, meta[j].1, &g[0].0, m_supp, m_deg, &mono)
        });
        if let Some((_, g)) = g {
            let neg = p - c;
            for (e, gc) in &g[1..] {
                let em: Vec<u32> = e
                    .iter()
                    .zip(&mono)
                    .zip(&g[0].0)
                    .map(|((x, a), b)| x + a - b)
                    .collect();
                let v = work.entry(em).or_insert_with_key(|k| {
                    heap.push(Keyed(k.clone(), &ord));
                    0
                });
                *v = fp.muladd(*v, neg, *gc);
            }
        } else {
            out.push((mono, c));
        }
    }
    out
}

/// Interreduce a basis: drop elements whose leading monomial another divides,
/// then reduce every tail by the others.
pub fn interreduce(basis: &[Poly], p: u64, ord: Ordering) -> Vec<Poly> {
    if is_counting_ops() {
        return interreduce_counted(basis, p, ord);
    }
    let init_meta: Vec<(u64, u32)> = basis
        .iter()
        .map(|g| (supp_mask(&g[0].0), total_degree(&g[0].0)))
        .collect();
    let mut keep: Vec<Poly> = Vec::new();
    for (i, f) in basis.iter().enumerate() {
        let redundant = basis.iter().enumerate().any(|(j, g)| {
            j != i
                && divides_meta(
                    init_meta[j].0,
                    init_meta[j].1,
                    &g[0].0,
                    init_meta[i].0,
                    init_meta[i].1,
                    &f[0].0,
                )
                && (g[0].0 != f[0].0 || j < i)
        });
        if !redundant {
            keep.push(f.clone());
        }
    }
    let mut out = keep;
    out.sort_by(|a, b| cmp_monomial(&a[0].0, &b[0].0, ord));
    let meta: Vec<(u64, u32)> = out
        .iter()
        .map(|g| (supp_mask(&g[0].0), total_degree(&g[0].0)))
        .collect();
    for i in 0..out.len() {
        if out[i].len() <= 1 {
            continue;
        }
        let any_red = out[i][1..].iter().any(|(te, _)| {
            let ts = supp_mask(te);
            let td = total_degree(te);
            (0..i).any(|j| divides_meta(meta[j].0, meta[j].1, &out[j][0].0, ts, td, te))
        });
        if !any_red {
            continue;
        }
        let r = reduce_skipping_with_meta(&out[i], &out[..i], &meta[..i], usize::MAX, p, ord);
        if !r.is_empty() {
            out[i] = normalise_fast(&r, p, ord);
        }
    }
    out
}

/// Autoreduce a *generating set* (not a Gröbner basis): reduce every
/// element by the others until nothing changes, dropping the ones that
/// reduce to zero.
pub fn autoreduce(polys: &[Poly], p: u64, ord: Ordering) -> Vec<Poly> {
    let mut set: Vec<Poly> = polys
        .iter()
        .map(|f| normalise(f, p, ord))
        .filter(|f| !f.is_empty())
        .collect();
    loop {
        let mut changed = false;
        let mut i = 0;
        while i < set.len() {
            let r = if is_counting_ops() {
                normalise(&reduce_skipping_counted(&set[i], &set, i, p, ord), p, ord)
            } else {
                let meta: Vec<(u64, u32)> = set
                    .iter()
                    .map(|g| (supp_mask(&g[0].0), total_degree(&g[0].0)))
                    .collect();
                normalise_fast(
                    &reduce_skipping_with_meta(&set[i], &set, &meta, i, p, ord),
                    p,
                    ord,
                )
            };
            if r != set[i] {
                changed = true;
                if r.is_empty() {
                    set.remove(i);
                    continue;
                }
                set[i] = r;
            }
            i += 1;
        }
        if !changed {
            break;
        }
    }
    set.sort_by(|a, b| cmp_monomial(&b[0].0, &a[0].0, ord));
    set
}

// ── Solving ────────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    Inconsistent,
    Solutions(Vec<Vec<u64>>),
    /// The degree bound (or the deadline) was reached before the system resolved.
    Undetermined,
}

#[derive(Clone, Debug)]
pub struct SolveReport {
    pub verdict: Verdict,
    /// Solving degree of the top-level run.
    pub solving_degree: u32,
    pub degree_reached: u32,
    pub max_rows: usize,
    pub max_cols: usize,
    pub f4_runs: usize,
    pub ms: f64,
    pub timed_out: bool,
}

/// Roots in `F_p` of a univariate polynomial given as `(degree, coeff)`.
/// Uses closed-form linear inversion, direct Horner scan for `p <= 4096`, and
/// `O(d^2 log p)` Cantor–Zassenhaus above `4096`.
fn roots_univariate(coeffs: &[(u32, u64)], p: u64) -> Vec<u64> {
    let max_deg = coeffs
        .iter()
        .filter(|&&(_, c)| c % p != 0)
        .map(|&(k, _)| k as usize)
        .max()
        .unwrap_or(0);
    if max_deg == 0 {
        return Vec::new();
    }
    if max_deg == 1 && !is_counting_ops() {
        let mut c0 = 0u64;
        let mut c1 = 0u64;
        for &(k, c) in coeffs {
            if k == 0 {
                c0 = addmod_fast(c0, c % p, p);
            } else if k == 1 {
                c1 = addmod_fast(c1, c % p, p);
            }
        }
        if c1 == 0 {
            return Vec::new();
        }
        let neg_c0 = if c0 == 0 { 0 } else { p - c0 };
        return vec![mulmod_fast(neg_c0, invmod_fast(c1, p), p)];
    }
    if p <= 4096 || p == 2 || is_counting_ops() {
        return (0..p)
            .filter(|&x| {
                let mut v = 0u64;
                for (k, c) in coeffs {
                    v = addmod(v, mulmod(*c % p, powmod(x, *k as u64, p), p), p);
                }
                v == 0
            })
            .collect();
    }
    let mut dense = vec![BigUint::from(0u32); max_deg + 1];
    let p_big = BigUint::from(p);
    for &(k, c) in coeffs {
        let idx = k as usize;
        if idx <= max_deg && c % p != 0 {
            dense[idx] = (&dense[idx] + BigUint::from(c % p)) % &p_big;
        }
    }
    find_roots_fp_cz(&dense, &p_big)
        .into_iter()
        .filter_map(|r| r.iter_u64_digits().next().or(Some(0)))
        .collect()
}

pub fn powmod(mut a: u64, mut e: u64, p: u64) -> u64 {
    let mut r = 1u64;
    a %= p;
    while e > 0 {
        if e & 1 == 1 {
            r = mulmod(r, a, p);
        }
        e >>= 1;
        if e > 0 {
            a = mulmod(a, a, p);
        }
    }
    r
}

/// Substitute `x_i = a` and drop variable `i`.
fn specialise(f: &Poly, i: usize, a: u64, p: u64) -> Vec<(Vec<u32>, u64)> {
    f.iter()
        .map(|(e, c)| {
            let mut e2 = e.clone();
            let k = e2.remove(i);
            (e2, mulmod(*c, powmod(a, k as u64, p), p))
        })
        .collect()
}

/// Solve a zero-dimensional system over `F_p` by degree-bounded F4 and substitution.
pub fn solve(input: &[Poly], n_vars: usize, p: u64, opts: &F4Options) -> SolveReport {
    let t0 = Instant::now();
    let mut runs = 0usize;
    let mut max_rows = 0;
    let mut max_cols = 0;
    let mut top: Option<(u32, u32)> = None;
    let mut timed_out = false;
    let verdict = solve_rec(
        input,
        n_vars,
        p,
        opts,
        &mut runs,
        &mut max_rows,
        &mut max_cols,
        &mut top,
        &mut timed_out,
    );
    let (solving_degree, degree_reached) = top.unwrap_or((0, 0));
    SolveReport {
        verdict,
        solving_degree,
        degree_reached,
        max_rows,
        max_cols,
        f4_runs: runs,
        ms: t0.elapsed().as_secs_f64() * 1e3,
        timed_out,
    }
}

#[allow(clippy::too_many_arguments)]
fn solve_rec(
    input: &[Poly],
    n_vars: usize,
    p: u64,
    opts: &F4Options,
    runs: &mut usize,
    max_rows: &mut usize,
    max_cols: &mut usize,
    top: &mut Option<(u32, u32)>,
    timed_out: &mut bool,
) -> Verdict {
    if n_vars == 0 {
        let bad = input.iter().any(|f| f.iter().any(|(_, c)| *c % p != 0));
        return if bad {
            Verdict::Inconsistent
        } else {
            Verdict::Solutions(vec![vec![]])
        };
    }
    let r = f4(input, n_vars, p, opts);
    *runs += 1;
    *max_rows = (*max_rows).max(r.max_rows);
    *max_cols = (*max_cols).max(r.max_cols);
    if top.is_none() {
        *top = Some((r.solving_degree, r.degree_reached));
    }
    if r.timed_out {
        *timed_out = true;
        return Verdict::Undetermined;
    }
    if r.inconsistent {
        return Verdict::Inconsistent;
    }
    let mut best: Option<(usize, Vec<u64>)> = None;
    for g in &r.basis {
        let vars: HashSet<usize> = g
            .iter()
            .flat_map(|(e, _)| e.iter().enumerate().filter(|(_, &k)| k > 0).map(|(i, _)| i))
            .collect();
        if vars.len() == 1 {
            let i = *vars.iter().next().unwrap();
            let coeffs: Vec<(u32, u64)> = g.iter().map(|(e, c)| (e[i], *c)).collect();
            let roots = roots_univariate(&coeffs, p);
            if best.as_ref().is_none_or(|(_, rs)| roots.len() < rs.len()) {
                best = Some((i, roots));
            }
        }
    }
    let (var, values): (usize, Vec<u64>) = match best {
        Some(b) => b,
        None => (0, (0..p).collect()),
    };
    let mut sols: Vec<Vec<u64>> = Vec::new();
    for a in values {
        if let Some(d) = opts.deadline {
            if Instant::now() > d {
                *timed_out = true;
                return Verdict::Undetermined;
            }
        }
        let sub: Vec<Poly> = r
            .basis
            .iter()
            .map(|g| normalise(&specialise(g, var, a, p), p, opts.order))
            .filter(|g| !g.is_empty())
            .collect();
        match solve_rec(
            &sub,
            n_vars - 1,
            p,
            opts,
            runs,
            max_rows,
            max_cols,
            top,
            timed_out,
        ) {
            Verdict::Inconsistent => {}
            Verdict::Undetermined => return Verdict::Undetermined,
            Verdict::Solutions(ss) => {
                for mut s in ss {
                    s.insert(var, a);
                    sols.push(s);
                }
            }
        }
    }
    if sols.is_empty() {
        Verdict::Inconsistent
    } else {
        Verdict::Solutions(sols)
    }
}

/// Evaluate a polynomial at a point.
pub fn eval(f: &Poly, x: &[u64], p: u64) -> u64 {
    let mut v = 0u64;
    for (e, c) in f {
        let mut t = *c % p;
        for (i, &k) in e.iter().enumerate() {
            if k > 0 {
                t = mulmod(t, powmod(x[i], k as u64, p), p);
            }
        }
        v = addmod(v, t, p);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "got p = 1")]
    fn f4_refuses_modulus_one() {
        let _ = Barrett::new(1);
    }

    #[test]
    fn addmod_does_not_overflow_near_2p64() {
        let p = 18_446_744_073_709_551_557u64;
        for (a, b) in [
            (p - 1, p - 1),
            (p - 1, 1),
            (0, 0),
            (p / 2, p / 2 + 1),
            (1 << 63, 1 << 63),
        ] {
            let want = ((u128::from(a) + u128::from(b)) % u128::from(p)) as u64;
            assert_eq!(addmod(a, b, p), want, "{a} + {b}");
        }
    }

    #[test]
    fn wide_muladd_matches_u128() {
        let mut x = 0x0123_4567_89ab_cdefu64;
        for p in [
            4_294_967_311u64,
            (1 << 61) - 1,
            (1 << 63) - 25,
            18_446_744_073_709_551_557,
        ] {
            let fp = Barrett::new(p);
            assert!(fp.wide || p < 1 << 32);
            for _ in 0..10_000 {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                let (a, b, c) = (x % p, x.rotate_left(21) % p, x.rotate_left(42) % p);
                let want = ((u128::from(a) + u128::from(b) * u128::from(c)) % u128::from(p)) as u64;
                assert_eq!(fp.muladd_wide(a, b, c), want);
            }
        }
    }

    #[test]
    fn row_updates_match_direct_remainders() {
        for p in [
            2,
            4_294_967_291,
            4_294_967_311,
            (1 << 63) - 25,
            u64::MAX - 58,
        ] {
            let fp = Barrett::new(p);
            let edges = [0, 1, 2 % p, p / 2, p / 2 + (p > 2) as u64, p - 1];
            for &factor in &edges {
                for len in [2, 9, 10, 27] {
                    let mut pivot = vec![0, 1];
                    let mut row = vec![1, factor];
                    for j in 2..len {
                        pivot.push(edges[j % edges.len()]);
                        row.push(edges[(j / edges.len()) % edges.len()]);
                    }
                    let mut want = row.clone();
                    for (x, &y) in want[1..].iter_mut().zip(&pivot[1..]) {
                        *x = ((u128::from(*x) + u128::from(p - factor) * u128::from(y))
                            % u128::from(p)) as u64;
                    }
                    eliminate(&mut row, &pivot, 1, fp);
                    assert_eq!(row, want, "p={p}, factor={factor}, len={len}");
                }
            }
        }
    }

    fn poly(terms: &[(&[u32], u64)]) -> Poly {
        terms.iter().map(|(e, c)| (e.to_vec(), *c)).collect()
    }

    #[test]
    fn circle_and_line_over_f7_match_buchberger() {
        let p = 7;
        let f = poly(&[(&[2, 0], 1), (&[0, 2], 1), (&[0, 0], 6)]);
        let g = poly(&[(&[1, 0], 1), (&[0, 1], 6)]);
        let r = f4(
            &[f.clone(), g.clone()],
            2,
            p,
            &F4Options::new(Ordering::Grevlex, 8),
        );
        assert!(!r.inconsistent);
        for b in &r.basis {
            for x in 0..p {
                for y in 0..p {
                    if eval(&f, &[x, y], p) == 0 && eval(&g, &[x, y], p) == 0 {
                        assert_eq!(eval(b, &[x, y], p), 0);
                    }
                }
            }
        }
        let s = solve(&[f, g], 2, p, &F4Options::new(Ordering::Grevlex, 8));
        let mut sols = match s.verdict {
            Verdict::Solutions(v) => v,
            other => panic!("{other:?}"),
        };
        sols.sort();
        assert_eq!(sols, vec![vec![2, 2], vec![5, 5]]);
    }

    #[test]
    fn solving_degree_max_sees_the_highest_productive_step() {
        let p = 7;
        let f = poly(&[(&[8], 1), (&[0], 6)]);
        let g = poly(&[(&[2], 1), (&[1], 1), (&[0], 1)]);
        let r = f4(&[f, g], 1, p, &F4Options::new(Ordering::Grevlex, 16));
        assert!(r.inconsistent);
        assert_eq!(r.solving_degree, 2);
        assert_eq!(r.solving_degree_max, 8);
        assert!(r.max_cols_to_solution <= r.max_cols);
        assert!(r.steps_to_solution <= r.steps);
        assert_eq!(
            r.max_cols,
            r.level_max_cols
                .iter()
                .map(|(_, cols)| *cols)
                .max()
                .unwrap_or(0)
        );
        assert!(r.level_max_cols.iter().all(|(degree, _)| *degree > 0));
    }

    #[test]
    fn staircase_counts_standard_monomials() {
        let x2: &[u32] = &[2, 0];
        let y2: &[u32] = &[0, 2];
        let xy: &[u32] = &[1, 1];
        assert_eq!(staircase_at_most(&[x2, y2], 2, 10), Some(4));
        assert_eq!(staircase_at_most(&[x2, y2, xy], 2, 10), Some(3));
        assert_eq!(staircase_at_most(&[x2, y2], 2, 3), None);
        assert_eq!(staircase_at_most(&[x2, xy], 2, 100), None);
    }

    #[test]
    fn stopping_below_a_staircase_keeps_every_solution() {
        let p = 17;
        let tower = |a: usize, b: usize| {
            let mut sq = vec![0u32; 4];
            sq[a] = 2;
            let mut nx = vec![0u32; 4];
            nx[b] = 1;
            vec![(sq, 1), (nx, p - 1)]
        };
        let last = |a: usize| {
            let mut sq = vec![0u32; 4];
            sq[a] = 2;
            vec![(sq, 1), (vec![0; 4], p - 1)]
        };
        for c in 0..p {
            let link = vec![
                (vec![1, 0, 0, 0], 1),
                (vec![0, 0, 1, 0], 1),
                (vec![0; 4], (p - c) % p),
            ];
            let sys: Vec<Poly> = vec![tower(0, 1), last(1), tower(2, 3), last(3), link];
            let mut roots = Vec::new();
            for y0 in 0..p {
                for z0 in 0..p {
                    let x = [y0, y0 * y0 % p, z0, z0 * z0 % p];
                    if sys.iter().all(|f| eval(f, &x, p) == 0) {
                        roots.push(x);
                    }
                }
            }
            let r = f4(
                &sys,
                4,
                p,
                &F4Options::new(Ordering::Grevlex, 12).stopping_below(2),
            );
            if r.inconsistent {
                assert!(roots.is_empty(), "c = {c}: refuted a system with roots");
                continue;
            }
            if let Some(s) = r.staircase_at_stop {
                assert!(
                    s <= 2 && s >= roots.len(),
                    "c = {c}: stopped at {s} with {} roots",
                    roots.len()
                );
            }
            for x in &roots {
                for b in &r.basis {
                    assert_eq!(eval(b, x, p), 0, "c = {c}: a basis element misses a root");
                }
            }
            let full = f4(
                &sys,
                4,
                p,
                &F4Options::new(Ordering::Grevlex, 12).stopping_below(0),
            );
            assert_eq!(full.staircase_at_stop, None);
            assert_eq!(full.inconsistent, roots.is_empty(), "c = {c}");
        }
    }

    #[test]
    fn autoreduce_keeps_generators_with_equal_leading_monomials() {
        let p = 31;
        let f = poly(&[(&[2, 0], 1), (&[0, 1], 1)]);
        let g = poly(&[(&[2, 0], 1), (&[0, 1], 2)]);
        let a = autoreduce(&[f.clone(), g.clone()], p, Ordering::Grevlex);
        assert_eq!(a.len(), 2, "{a:?}");
        assert!(a.iter().any(|h| h == &poly(&[(&[2, 0], 1)])), "{a:?}");
        assert!(a.iter().any(|h| h == &poly(&[(&[0, 1], 1)])), "{a:?}");
        let m = poly(&[(&[3, 1], 1), (&[1, 2], 1)]);
        let a = autoreduce(&[f.clone(), m], p, Ordering::Grevlex);
        assert_eq!(a.len(), 1, "{a:?}");
    }

    #[test]
    fn inconsistent_system_is_refuted() {
        let p = 31;
        let f = poly(&[(&[1, 0], 1), (&[0, 0], 1)]);
        let g = poly(&[(&[1, 0], 1), (&[0, 0], 2)]);
        let r = f4(&[f, g], 2, p, &F4Options::new(Ordering::Grevlex, 4));
        assert!(r.inconsistent);
    }

    #[test]
    fn degree_bound_truncates_and_reports_it() {
        let p = 101;
        let f = poly(&[(&[3, 0], 1), (&[0, 1], p - 1)]);
        let g = poly(&[(&[0, 3], 1), (&[1, 0], p - 1)]);
        let h = poly(&[(&[1, 1], 1), (&[0, 0], p - 1)]);
        let r = f4(
            &[f.clone(), g.clone(), h.clone()],
            2,
            p,
            &F4Options::new(Ordering::Grevlex, 2),
        );
        assert!(r.pairs_above_bound > 0);
        let s = solve(
            &[f.clone(), g.clone(), h.clone()],
            2,
            p,
            &F4Options::new(Ordering::Grevlex, 8),
        );
        let sols = match s.verdict {
            Verdict::Solutions(v) => v,
            other => panic!("{other:?}"),
        };
        for x in 0..p {
            for y in 0..p {
                let on = [&f, &g, &h].iter().all(|q| eval(q, &[x, y], p) == 0);
                assert_eq!(on, sols.contains(&vec![x, y]), "({x}, {y})");
            }
        }
    }

    #[test]
    fn random_zero_dimensional_systems_agree_with_brute_force() {
        let p = 13;
        let mut seed = 0x1234_5678u64;
        let mut rnd = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % p
        };
        let monos: Vec<Vec<u32>> = {
            let mut v = Vec::new();
            for a in 0..=2 {
                for b in 0..=2 - a {
                    for c in 0..=2 - a - b {
                        v.push(vec![a, b, c]);
                    }
                }
            }
            v
        };
        for _ in 0..6 {
            let sys: Vec<Poly> = (0..3)
                .map(|_| monos.iter().map(|m| (m.clone(), rnd())).collect())
                .collect();
            let s = solve(&sys, 3, p, &F4Options::new(Ordering::Grevlex, 10));
            let mut expected: Vec<Vec<u64>> = Vec::new();
            for x in 0..p {
                for y in 0..p {
                    for z in 0..p {
                        if sys.iter().all(|q| eval(q, &[x, y, z], p) == 0) {
                            expected.push(vec![x, y, z]);
                        }
                    }
                }
            }
            let mut got = match s.verdict {
                Verdict::Solutions(v) => v,
                Verdict::Inconsistent => vec![],
                Verdict::Undetermined => panic!("undetermined"),
            };
            got.sort();
            expected.sort();
            assert_eq!(got, expected);
        }
    }

    #[test]
    fn barrett_matches_the_hardware_remainder() {
        let mut x = 0x0123_4567_89ab_cdefu64;
        for p in [2u64, 3, 31, 65_521, 2_147_483_647, 4_294_967_291] {
            let fp = Barrett::new(p);
            for probe in [0, 1, p - 1, p, p + 1, p * p - 1, u64::MAX, u64::MAX - 1] {
                assert_eq!(fp.reduce(probe), probe % p, "{probe} mod {p}");
            }
            for _ in 0..10_000 {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                assert_eq!(fp.reduce(x), x % p, "{x} mod {p}");
            }
        }
    }

    fn spoly(f: &Poly, g: &Poly, p: u64, ord: Ordering) -> Poly {
        let l: Vec<u32> = f[0].0.iter().zip(&g[0].0).map(|(a, b)| *a.max(b)).collect();
        let mut terms: Vec<(Vec<u32>, u64)> = Vec::new();
        for (h, sign) in [(f, 1), (g, p - 1)] {
            for (e, c) in h {
                let em = e
                    .iter()
                    .zip(&l)
                    .zip(&h[0].0)
                    .map(|((x, a), b)| x + a - b)
                    .collect();
                terms.push((em, mulmod(*c, sign, p)));
            }
        }
        let mut map: BTreeMap<Vec<u32>, u64> = BTreeMap::new();
        for (e, c) in terms {
            let v = map.entry(e).or_insert(0);
            *v = addmod(*v, c, p);
        }
        let mut out: Poly = map.into_iter().filter(|(_, c)| *c != 0).collect();
        out.sort_by(|(a, _), (b, _)| cmp_monomial(b, a, ord));
        out
    }

    #[test]
    fn basis_from_the_parallel_path_is_a_reduced_groebner_basis() {
        let (n, p, ord) = (6usize, 65_521u64, Ordering::Grevlex);
        let mut seed = 0x0bad_c0de_1234_5678u64;
        let mut rnd = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % p
        };
        let mut monos: Vec<Vec<u32>> = Vec::new();
        for m in 0u32..(3u32.pow(n as u32)) {
            let e: Vec<u32> = (0..n).map(|i| (m / 3u32.pow(i as u32)) % 3).collect();
            if e.iter().sum::<u32>() <= 2 {
                monos.push(e);
            }
        }
        let sys: Vec<Poly> = (0..n)
            .map(|_| monos.iter().map(|m| (m.clone(), rnd())).collect())
            .collect();
        let r = f4(&sys, n, p, &F4Options::new(ord, 20));
        assert!(!r.inconsistent && !r.timed_out);
        assert_eq!(r.pairs_above_bound, 0);
        assert!(r.max_rows * r.max_cols > PAR_WORK, "not the parallel path");
        let g = &r.basis;
        for f in &sys {
            assert!(reduce(&normalise(f, p, ord), g, p, ord).is_empty());
        }
        for i in 0..g.len() {
            for j in i + 1..g.len() {
                let s = spoly(&g[i], &g[j], p, ord);
                assert!(reduce(&s, g, p, ord).is_empty(), "S({i}, {j})");
            }
            for (e, _) in &g[i] {
                for (j, h) in g.iter().enumerate() {
                    assert!(
                        j == i || !divides(&h[0].0, e),
                        "g[{i}] not reduced by g[{j}]"
                    );
                }
            }
        }
    }

    #[test]
    fn large_prime_univariate_solve_uses_cantor_zassenhaus() {
        let p = 786_433u64;
        let r1 = 12_345u64;
        let r2 = 67_890u64;
        let c1 = p - addmod(r1, r2, p);
        let c0 = mulmod(r1, r2, p);
        let f = poly(&[(&[2, 0], 1), (&[1, 0], c1), (&[0, 0], c0)]);
        let g = poly(&[(&[0, 1], 1), (&[1, 0], p - 2)]);
        let s = solve(&[f, g], 2, p, &F4Options::new(Ordering::Grevlex, 6));
        let mut sols = match s.verdict {
            Verdict::Solutions(v) => v,
            other => panic!("{other:?}"),
        };
        sols.sort();
        assert_eq!(sols, vec![vec![r1, (2 * r1) % p], vec![r2, (2 * r2) % p]]);
    }

    #[test]
    fn counted_and_fast_f4_agree_on_reduced_groebner_basis() {
        let p = 101u64;
        let f = poly(&[(&[3, 0], 1), (&[0, 1], p - 1)]);
        let g = poly(&[(&[0, 3], 1), (&[1, 0], p - 1)]);
        let h = poly(&[(&[1, 1], 1), (&[0, 0], p - 1)]);
        let opts = F4Options::new(Ordering::Grevlex, 8);
        let fast = f4(&[f.clone(), g.clone(), h.clone()], 2, p, &opts);
        let (counted, counts) = with_field_op_counting(|| f4(&[f, g, h], 2, p, &opts));
        assert_eq!(fast.basis, counted.basis);
        assert!(counts.field_adds > 0 && counts.field_muls > 0);
    }
}
