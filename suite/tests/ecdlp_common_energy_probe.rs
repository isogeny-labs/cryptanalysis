//! Route 1 (`A = 6 -> 4 => c = 2` on CM/Koblitz curves) asymmetric off-cone
//! short-box rank and weight feasibility probe for `d = 4` common-`t` Tate
//! quotient products.  Standalone integration test (CPU only, exact linear
//! algebra, no sampling).
//!
//! For odd multiplier `b >= 3` and truncation degree `K`:
//! ```text
//!   Lambda(t) H_b(Z, t) = sum_w F_{b, w}(t) Z^w  (mod t^{K+1}),
//!   C_{b, w}(t) = prod_{i=1}^4 F_{b, w_i}(t)     (mod t^{K+1}).
//! ```
//! On the short box `-c*b <= k_i < (c+1)*b`, `w_i = b*l_i + k_i`, each axis
//! has energy `E_i = T_{l_i} + T_{nu_i + 1} + nu_i*k_i = A_i + T_{j_i}` with
//! `A_i = T_{l_i} - T_{k_i + 1}`, `j_i = nu_i + k_i + 1`.
//!
//! **Test A** asks, for weight families that cannot inspect the unknown
//! target `w`, whether the linear system "weighted short-box sum equals
//! `[t^E] C_{b,w}(t)` for every `w` of a grid and every `E`" is solvable.
//! Families: `Asym(j_1..4, s_1..4)`, `Asym((k_i, nu_i))`,
//! `Asym((k_i, nu_i, l_i mod 2, sgn l_i))`, additive 1-body
//! `sum_i phi_i(l_i,k_i,nu_i)` and pairwise 2-body `Phi_12 + Phi_34`.
//! `negE` adds the equations of negative total energy, whose right-hand side
//! is zero (such terms of a representation must vanish); without them those
//! terms are left unconstrained.
//!
//! Sections A1 and A2 are the cells of the original probe (A1 additionally
//! carries the triangular-carry family at `c = 2`).  Section A3 completes the
//! picture with the negative-energy equations for the additive families (at
//! `c = 2` only for the 2-body family: the 1-body systems are 18 times larger
//! there) and the parity/sign family without them.  Section A4 puts the
//! triangular-carry family on the next contiguous grid `[-2,2]^4`.
//!
//! Exactness of every reported row:
//! * Unknowns whose columns are *identical* are merged into one class (their
//!   weights only ever appear as a sum), and identical equations are merged
//!   (rhs must agree, otherwise the system is inconsistent over `Z` - a
//!   characteristic-free certificate).  Neither merging changes rank or
//!   solvability.
//! * Ranks over `F_p` (`p = 2, 3, 5, 1000003`) come from exact sparse
//!   Gaussian elimination.
//! * Over `Q` every verdict is a certificate checked exactly over `Z`:
//!   full row rank over some `F_p` (so the system is solvable over `Q`);
//!   identical equations with different right-hand sides (inconsistent over
//!   `Z`); a left-kernel row of the equations with nonzero right-hand side, or
//!   a rational solution, reconstructed from its residues modulo 30-bit
//!   primes (CRT, or a p-adic lift for tall ones) and verified entry by
//!   entry; otherwise an exact fraction-free integer elimination (with an
//!   operation budget).  A cell that none of these decides within its budget
//!   is reported as undetermined, never as feasible or infeasible.
//!
//! **Test B** measures the exact `F_1000003` rank of the 2-vs-2 cross-cut
//! matricization of the target operator across `(w_1,w_2) x (w_3,w_4)`.
//!
//! Table columns: `n_eq` equations, `n_cls` distinct equations, `nz_rhs`
//! equations with nonzero right-hand side, `n_var` unknown classes (unknowns
//! with identical columns merged), `rk/aug ok` per modulus, `Q(rk/ok)` with
//! `\u{2265}r` when only `rank_Q >= r` is proved, and `Qc`, the certificate
//! of the verdict over `Q`: `Z` identical equations with different
//! right-hand sides; `f` full row rank over some `F_p`; `c` all column
//! dependencies lifted (exact rank) and the right-hand side independent of
//! the columns; `w` lifted left-kernel row with nonzero right-hand side; `s`
//! lifted rational solution; `p`/`q` the same two by p-adic lift; `B`
//! fraction-free elimination; `-` undetermined.

use num_bigint::BigInt;
use num_traits::{One, Signed, ToPrimitive, Zero};
use std::collections::{BTreeMap, HashMap};

pub const PRIME_LARGE: u64 = 1_000_003;

/// Triangular number `T_l = l * (l - 1) / 2`.
#[inline]
pub fn tri(l: i64) -> i64 {
    l * (l - 1) / 2
}

/// Parity sign `(-1)^i`.
#[inline]
pub fn parity_sign(i: i64) -> i64 {
    if i.rem_euclid(2) == 0 {
        1
    } else {
        -1
    }
}

/// Integer square root `floor(sqrt(n))` for `n >= 0`.
#[inline]
pub fn isqrt_i64(n: i64) -> i64 {
    assert!(n >= 0);
    let mut x = (n as f64).sqrt() as i64;
    while (x + 1) * (x + 1) <= n {
        x += 1;
    }
    while x * x > n {
        x -= 1;
    }
    x
}

/// Axis energy `E_i = T_l + T_{nu + 1} + nu * k`.
#[inline]
pub fn axis_energy(l: i64, k: i64, nu: i64) -> i64 {
    tri(l) + tri(nu + 1) + nu * k
}

/// Canonical decomposition `w = b * l + k` with `0 <= k < b`, shifted by `s`:
/// `l = floor(w / b) + s`, `k = (w mod b) - b * s`.
#[inline]
pub fn decompose_shifted(w: i64, b: i64, shift: i64) -> (i64, i64) {
    let l0 = w.div_euclid(b);
    let k0 = w.rem_euclid(b);
    (l0 + shift, k0 - b * shift)
}

/// Exact integer coefficients `(E, w) -> [t^E Z^w] (Lambda(t) H_b(Z, t))`
/// for `0 <= E <= k_max`, computed by direct Laurent series division
/// `Theta(Z^b, t) / Theta(Z, t)` followed by multiplication by
/// `Lambda(t) = -Theta_Z(1, t)`, matching `test_centered_cone.py::direct`.
pub fn direct_lambda_hb(b: i64, k_max: i64) -> BTreeMap<(i64, i64), i64> {
    assert!(b >= 2 && k_max >= 0);
    let mut theta_terms: Vec<(i64, i64, i64)> = Vec::new();
    for i in (-k_max - 2)..=(k_max + 2) {
        let e = tri(i);
        if e <= k_max {
            theta_terms.push((e, i, parity_sign(i)));
        }
    }

    let mut h_by_e: Vec<BTreeMap<i64, i64>> = Vec::with_capacity((k_max + 1) as usize);
    for e in 0..=k_max {
        let mut rhs: BTreeMap<i64, i64> = BTreeMap::new();
        for &(j, l, c) in &theta_terms {
            if e == j {
                *rhs.entry(b * l).or_insert(0) += c;
            }
            if j > 0 && j <= e {
                for (&w, &a) in &h_by_e[(e - j) as usize] {
                    *rhs.entry(w + l).or_insert(0) -= c * a;
                }
            }
        }
        rhs.retain(|_, v| *v != 0);
        let mut h_row: BTreeMap<i64, i64> = BTreeMap::new();
        if let (Some(&w_min), Some(&w_max)) = (rhs.keys().next(), rhs.keys().next_back()) {
            let mut running = 0i64;
            for w in w_min..=w_max {
                running += rhs.get(&w).copied().unwrap_or(0);
                if running != 0 {
                    h_row.insert(w, running);
                }
            }
            assert_eq!(running, 0, "Theta(Z) division remainder must vanish");
        }
        h_by_e.push(h_row);
    }

    let mut out: BTreeMap<(i64, i64), i64> = BTreeMap::new();
    for &(j, l, c) in &theta_terms {
        if l == 0 {
            continue;
        }
        for e in 0..=(k_max - j) {
            for (&w, &a) in &h_by_e[e as usize] {
                *out.entry((e + j, w)).or_insert(0) -= l * c * a;
            }
        }
    }
    out.retain(|_, v| *v != 0);
    out
}

/// Dense polynomial representation `w -> [c_0, c_1, ..., c_K]` of `F_{b, w}(t)`
/// for all `w` that have at least one nonzero coefficient in `0..=K`.
pub fn single_quotient_polys(b: i64, k_max: i64) -> BTreeMap<i64, Vec<i64>> {
    let raw = direct_lambda_hb(b, k_max);
    let mut polys: BTreeMap<i64, Vec<i64>> = BTreeMap::new();
    for ((e, w), c) in raw {
        let entry = polys
            .entry(w)
            .or_insert_with(|| vec![0i64; (k_max + 1) as usize]);
        entry[e as usize] = c;
    }
    polys
}

/// Truncated polynomial product of two degree-`<= K` integer polynomials.
pub fn poly_mul_trunc(a: &[i64], b: &[i64], k_max: usize) -> Vec<i64> {
    let mut out = vec![0i128; k_max + 1];
    for i in 0..=k_max.min(a.len().saturating_sub(1)) {
        if a[i] == 0 {
            continue;
        }
        let ai = a[i] as i128;
        for j in 0..=(k_max - i).min(b.len().saturating_sub(1)) {
            if b[j] != 0 {
                out[i + j] += ai * (b[j] as i128);
            }
        }
    }
    out.into_iter()
        .map(|v| i64::try_from(v).expect("coefficient fits in i64"))
        .collect()
}

/// Compute `C_{b, w}(t) = prod_{i=1}^4 F_{b, w_i}(t) mod t^{K+1}` for a given `w`.
pub fn target_product_4(polys: &BTreeMap<i64, Vec<i64>>, w: [i64; 4], k_max: usize) -> Vec<i64> {
    let zero = vec![0i64; k_max + 1];
    let p0 = match polys.get(&w[0]) {
        Some(p) => p,
        None => return zero,
    };
    let p1 = match polys.get(&w[1]) {
        Some(p) => p,
        None => return zero,
    };
    let p2 = match polys.get(&w[2]) {
        Some(p) => p,
        None => return zero,
    };
    let p3 = match polys.get(&w[3]) {
        Some(p) => p,
        None => return zero,
    };
    let p01 = poly_mul_trunc(p0, p1, k_max);
    let p23 = poly_mul_trunc(p2, p3, k_max);
    poly_mul_trunc(&p01, &p23, k_max)
}

#[inline]
fn pow_mod(mut base: u64, mut exp: u64, p: u64) -> u64 {
    let mut acc = 1u64;
    base %= p;
    while exp > 0 {
        if exp & 1 == 1 {
            acc = ((acc as u128 * base as u128) % p as u128) as u64;
        }
        base = ((base as u128 * base as u128) % p as u128) as u64;
        exp >>= 1;
    }
    acc
}

#[inline]
fn inv_mod(a: u64, p: u64) -> u64 {
    debug_assert!(!a.is_multiple_of(p));
    pow_mod(a, p - 2, p)
}
/// Rank over `F_p` of a dense `n_rows x n_cols` integer matrix.
pub fn dense_rank_fp(rows: &[Vec<i64>], n_cols: usize, p: u64) -> usize {
    let fp = Fp::new(p);
    let mat: Vec<Vec<u64>> = rows
        .iter()
        .map(|row| {
            (0..n_cols)
                .map(|c| row.get(c).map_or(0, |&v| fp.red(v)))
                .collect()
        })
        .collect();
    dense_rank_u64(mat, p)
}

// ---------------------------------------------------------------------------
// Exact linear algebra engines
// ---------------------------------------------------------------------------

/// `F_p` arithmetic with Barrett reduction (`p < 2^31`, products `< 2^62`).
#[derive(Clone, Copy, Debug)]
pub struct Fp {
    pub p: u64,
    m: u64,
}

impl Fp {
    pub fn new(p: u64) -> Self {
        assert!((2..(1 << 31)).contains(&p));
        Fp { p, m: u64::MAX / p }
    }
    #[inline]
    pub fn red(&self, x: i64) -> u64 {
        ((x as i128).rem_euclid(self.p as i128)) as u64
    }
    #[inline]
    pub fn mul(&self, a: u64, b: u64) -> u64 {
        let prod = a * b;
        let q = ((prod as u128 * self.m as u128) >> 64) as u64;
        let mut r = prod - q * self.p;
        while r >= self.p {
            r -= self.p;
        }
        r
    }
    #[inline]
    pub fn sub(&self, a: u64, b: u64) -> u64 {
        if a >= b {
            a - b
        } else {
            a + self.p - b
        }
    }
}

type FpPivot = (usize, Vec<(usize, u64)>, u64);
type QPivot = (usize, Vec<(usize, i128)>, i128);
type TrackPivot = (usize, Vec<(usize, u64)>, u64, Vec<(usize, u64)>);

fn wipe(work: &mut [i128], touched: &mut Vec<usize>) {
    touched.sort_unstable();
    touched.dedup();
    for &c in touched.iter() {
        work[c] = 0;
    }
    touched.clear();
}

/// Incremental sparse row echelon form over `F_p`.  Every stored pivot row is
/// reduced against all pivots created before it, so a new row is reduced by a
/// single pass over the pivots in creation order (no sorted inserts).
pub struct FpElim {
    fp: Fp,
    /// keyed by pivot column: `(pivot col, normalized entries sorted by col, normalized rhs)`
    piv: Vec<Option<FpPivot>>,
    order: Vec<usize>,
    work: Vec<u64>,
    touched: Vec<usize>,
    pub inconsistent: bool,
    pub ops: u64,
    budget: u64,
    pub aborted: bool,
}

impl FpElim {
    pub fn new(fp: Fp, n_cols: usize) -> Self {
        FpElim {
            fp,
            piv: vec![None; n_cols],
            order: Vec::new(),
            work: vec![0; n_cols],
            touched: Vec::new(),
            inconsistent: false,
            ops: 0,
            budget: u64::MAX,
            aborted: false,
        }
    }
    pub fn with_budget(mut self, budget: u64) -> Self {
        self.budget = budget;
        self
    }
    pub fn rank(&self) -> usize {
        self.order.len()
    }
    pub fn pivot_cols(&self) -> &[usize] {
        &self.order
    }
    /// The normalized basis rows, in creation order.
    pub fn rows(&self) -> impl Iterator<Item = &[(usize, u64)]> {
        self.piv.iter().flatten().map(|p| p.1.as_slice())
    }

    /// Reduce one sparse equation (distinct sorted columns, any integer
    /// values).  Returns `true` if the row became a new pivot.
    pub fn reduce(&mut self, entries: &[(usize, i64)], rhs: i64) -> bool {
        if self.aborted {
            return false;
        }
        let fp = self.fp;
        let FpElim {
            fp: _,
            piv,
            order,
            work,
            touched,
            inconsistent,
            ops,
            ..
        } = self;
        let mut b = fp.red(rhs);
        touched.clear();
        for &(c, v) in entries {
            let vm = fp.red(v);
            if vm != 0 {
                if work[c] == 0 {
                    touched.push(c);
                }
                work[c] = vm;
            }
        }
        // the pass over the pivots costs one lookup per pivot
        *ops += order.len() as u64;
        for &pc in order.iter() {
            let coeff = work[pc];
            if coeff != 0 {
                let (_, pentries, prhs) = piv[pc].as_ref().unwrap();
                for &(c, v) in pentries {
                    let sub = fp.mul(coeff, v);
                    if sub != 0 {
                        if work[c] == 0 {
                            touched.push(c);
                        }
                        work[c] = fp.sub(work[c], sub);
                    }
                }
                *ops += pentries.len() as u64;
                b = fp.sub(b, fp.mul(coeff, *prhs));
                if *ops > self.budget {
                    self.aborted = true;
                    for &c in touched.iter() {
                        work[c] = 0;
                    }
                    touched.clear();
                    return false;
                }
            }
        }
        touched.sort_unstable();
        let mut became = false;
        let mut pc_new = None;
        let mut row: Vec<(usize, u64)> = Vec::new();
        let mut prev = usize::MAX;
        let mut i = 0;
        while i < touched.len() {
            let c = touched[i];
            if c != prev && work[c] != 0 {
                if pc_new.is_none() {
                    pc_new = Some(c);
                }
                row.push((c, work[c]));
            }
            prev = c;
            i += 1;
        }
        if let Some(pc) = pc_new {
            let inv = inv_mod(work[pc], fp.p);
            for e in row.iter_mut() {
                e.1 = fp.mul(e.1, inv);
            }
            piv[pc] = Some((pc, row, fp.mul(b, inv)));
            order.push(pc);
            became = true;
        } else if b != 0 {
            *inconsistent = true;
        }
        let mut prev = usize::MAX;
        for &c in touched.iter() {
            if c != prev {
                work[c] = 0;
            }
            prev = c;
        }
        became
    }

    /// The particular solution of the system reduced so far that sets every
    /// unknown outside the pivot columns to zero, as `(column, value)` pairs
    /// in pivot creation order (empty when there is no pivot: the system is
    /// then `0 = 0`).  `None` if a dependent equation with nonzero rhs was met
    /// (then `inconsistent` is set).
    pub fn solve_zero_free(&self) -> Option<Vec<(usize, u64)>> {
        if self.inconsistent {
            return None;
        }
        let fp = self.fp;
        let mut x = vec![0u64; self.piv.len()];
        // a pivot row only meets pivot columns created after it, so reverse
        // creation order is a valid back-substitution order
        for k in (0..self.order.len()).rev() {
            let pc = self.order[k];
            let (_, row, prhs) = self.piv[pc].as_ref().unwrap();
            let mut acc = *prhs;
            for &(c, v) in row {
                if c != pc && v != 0 && x[c] != 0 {
                    acc = fp.sub(acc, fp.mul(v, x[c]));
                }
            }
            x[pc] = acc;
        }
        Some(self.order.iter().map(|&c| (c, x[c])).collect())
    }
}

fn gcd_i128(mut a: i128, mut b: i128) -> i128 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

/// Exact fraction-free (Bareiss) elimination over `Q` on `i128` integers.
///
/// Equations are reduced against the stored pivot rows in creation order.
/// By Sylvester's identity the entries of a row after `k` acting steps are
/// `(k+1)`-minors of the input divided by the previous pivot, so each acting
/// step divides exactly by the previous pivot; a skipped pivot only rescales
/// the row by the rational `prev/pivot`, tracked as `(num, den)` without
/// touching the entries.  Sets `aborted` on overflow, on a failed exact
/// division, or when the op budget is spent.
pub struct QElim {
    /// `(pivot col, Bareiss entries, Bareiss rhs)`; the entry at the pivot column is the pivot value
    piv: Vec<Option<QPivot>>,
    /// pivot value of each pivot, in creation order
    pivot_values: Vec<i128>,
    order: Vec<usize>,
    work: Vec<i128>,
    touched: Vec<usize>,
    pub inconsistent: bool,
    pub aborted: bool,
    /// 0 = not aborted, 1 = overflow, 2 = budget, 3 = inexact division
    pub abort_reason: u8,
    ops: u64,
    budget: u64,
}

impl QElim {
    pub fn new(n_cols: usize, budget: u64) -> Self {
        QElim {
            piv: vec![None; n_cols],
            pivot_values: Vec::new(),
            order: Vec::new(),
            work: vec![0; n_cols],
            touched: Vec::new(),
            inconsistent: false,
            aborted: false,
            abort_reason: 0,
            ops: 0,
            budget,
        }
    }
    pub fn rank(&self) -> usize {
        self.order.len()
    }

    fn abort(&mut self, reason: u8) -> bool {
        self.aborted = true;
        self.abort_reason = reason;
        wipe(&mut self.work, &mut self.touched);
        false
    }

    /// Reduce one sparse equation over `Q`.  Returns `true` if it became a new pivot.
    pub fn reduce(&mut self, entries: &[(usize, i64)], rhs: i64) -> bool {
        if self.aborted {
            return false;
        }
        let QElim {
            piv,
            pivot_values,
            order,
            work,
            touched,
            ..
        } = self;
        let mut b = rhs as i128;
        touched.clear();
        for &(c, v) in entries {
            if v != 0 {
                if work[c] == 0 {
                    touched.push(c);
                }
                work[c] = v as i128;
            }
        }
        // current row = (num / den) * Bareiss row
        let mut num: i128 = 1;
        let mut den: i128 = 1;
        for k in 0..order.len() {
            let pc = order[k];
            let x = work[pc];
            let pi = pivot_values[k];
            let prev = if k == 0 { 1 } else { pivot_values[k - 1] };
            if x == 0 {
                // skip: row = row * prev / pi
                let (Some(n2), Some(d2)) = (num.checked_mul(prev), den.checked_mul(pi)) else {
                    return self.abort(1);
                };
                let g = gcd_i128(n2, d2);
                num = n2 / g;
                den = d2 / g;
                continue;
            }
            let pentries = &piv[pc].as_ref().unwrap().1;
            let prhs = piv[pc].as_ref().unwrap().2;
            // N = pi * row - x * pivot row   (over the integer working vector)
            let tt = std::mem::take(touched);
            let mut ok = true;
            for &c in &tt {
                match work[c].checked_mul(pi) {
                    Some(v) => work[c] = v,
                    None => ok = false,
                }
            }
            *touched = tt;
            for &(c, v) in pentries {
                match x.checked_mul(v) {
                    Some(t) => {
                        if work[c] == 0 {
                            touched.push(c);
                        }
                        match work[c].checked_sub(t) {
                            Some(r) => work[c] = r,
                            None => ok = false,
                        }
                    }
                    None => ok = false,
                }
            }
            if ok {
                match b
                    .checked_mul(pi)
                    .and_then(|u| x.checked_mul(prhs).map(|v| u - v))
                {
                    Some(v) => b = v,
                    None => ok = false,
                }
            }
            if !ok {
                return self.abort(1);
            }
            // new Bareiss row = (N * den) / (num * prev): exact by Sylvester's identity
            let Some(d) = num.checked_mul(prev).filter(|&d| d != 0) else {
                return self.abort(1);
            };
            let dd = if d < 0 { -d } else { d };
            let mut ok = true;
            let mut exact = true;
            let mut scaled: Vec<i128> = Vec::with_capacity(touched.len());
            for &c in touched.iter() {
                match work[c].checked_mul(den) {
                    Some(t) => {
                        if t % dd != 0 {
                            exact = false;
                        }
                        scaled.push(t);
                    }
                    None => ok = false,
                }
            }
            if !ok {
                return self.abort(1);
            }
            if !exact {
                return self.abort(3);
            }
            for (&c, &t) in touched.iter().zip(&scaled) {
                work[c] = t / d;
            }
            let Some(bs) = b.checked_mul(den) else {
                return self.abort(1);
            };
            if bs % dd != 0 {
                return self.abort(3);
            }
            b = bs / d;
            num = 1;
            den = 1;
            self.ops += (2 * touched.len() as u64) + pentries.len() as u64;
            if self.ops > self.budget {
                return self.abort(2);
            }
        }
        // materialise the Bareiss row (row * den / num), which is integral
        if num != 1 || den != 1 {
            let nn = if num < 0 { -num } else { num };
            let mut ok = true;
            let mut exact = true;
            let mut scaled: Vec<i128> = Vec::with_capacity(touched.len());
            for &c in touched.iter() {
                match work[c].checked_mul(den) {
                    Some(t) => {
                        if t % nn != 0 {
                            exact = false;
                        }
                        scaled.push(t);
                    }
                    None => ok = false,
                }
            }
            if !ok {
                return self.abort(1);
            }
            if !exact {
                return self.abort(3);
            }
            for (&c, &t) in touched.iter().zip(&scaled) {
                work[c] = t / num;
            }
            let Some(bs) = b.checked_mul(den) else {
                return self.abort(1);
            };
            if bs % nn != 0 {
                return self.abort(3);
            }
            b = bs / num;
        }
        touched.sort_unstable();
        touched.dedup();
        let mut pc_new = None;
        let mut row: Vec<(usize, i128)> = Vec::new();
        for &c in touched.iter() {
            if work[c] != 0 {
                if pc_new.is_none() {
                    pc_new = Some(c);
                }
                row.push((c, work[c]));
            }
        }
        let became = if let Some(pc) = pc_new {
            let pv = work[pc];
            piv[pc] = Some((pc, row, b));
            pivot_values.push(pv);
            order.push(pc);
            true
        } else {
            if b != 0 {
                self.inconsistent = true;
            }
            false
        };
        wipe(work, touched);
        became
    }
}

type SparseU = Vec<(usize, u64)>;
/// (index of the dependent equation, its left-kernel witness over `F_p`)
type Witness = (usize, SparseU);

/// `comb - f * pcomb` for sorted sparse vectors over `F_p`.
fn sub_comb(comb: &SparseU, pcomb: &SparseU, f: u64, fp: Fp) -> SparseU {
    let mut out = Vec::with_capacity(comb.len() + pcomb.len());
    let (mut i, mut j) = (0, 0);
    while i < comb.len() || j < pcomb.len() {
        if j >= pcomb.len() || (i < comb.len() && comb[i].0 < pcomb[j].0) {
            out.push(comb[i]);
            i += 1;
        } else if i >= comb.len() || pcomb[j].0 < comb[i].0 {
            let v = fp.sub(0, fp.mul(f, pcomb[j].1));
            if v != 0 {
                out.push((pcomb[j].0, v));
            }
            j += 1;
        } else {
            let v = fp.sub(comb[i].1, fp.mul(f, pcomb[j].1));
            if v != 0 {
                out.push((comb[i].0, v));
            }
            i += 1;
            j += 1;
        }
    }
    out
}

/// Incremental sparse elimination over `F_p` (rows reduced against the pivot
/// rows in creation order) that can track how each pivot row is built from the
/// original equations.  A row that reduces to zero returns its combination
/// vector: a left-kernel witness.
pub struct TrackElim {
    fp: Fp,
    track: bool,
    /// `(pivot col, normalized entries, normalized rhs, combination over row indices)`
    piv: Vec<Option<TrackPivot>>,
    order: Vec<usize>,
    work: Vec<u64>,
    touched: Vec<usize>,
    pub ops: u64,
    /// upper bound on the work combination tracking costs (counted whether or
    /// not tracking is on, so a later tracked run can be budgeted)
    pub track_ops: u64,
    /// `reduce` gives up (setting `aborted`) once `ops + track_ops` exceeds this
    budget: u64,
    pub aborted: bool,
}

impl TrackElim {
    pub fn new(fp: Fp, n_cols: usize, track: bool) -> Self {
        TrackElim {
            fp,
            track,
            piv: vec![None; n_cols],
            order: Vec::new(),
            work: vec![0; n_cols],
            touched: Vec::new(),
            ops: 0,
            track_ops: 0,
            budget: u64::MAX,
            aborted: false,
        }
    }
    pub fn with_budget(mut self, budget: u64) -> Self {
        self.budget = budget;
        self
    }
    pub fn rank(&self) -> usize {
        self.order.len()
    }

    /// Reduce sparse equation `i`.  Returns `(became_pivot, Some(witness))`,
    /// the witness being present exactly when the row is dependent and
    /// tracking is on (then `witness[i] = 1`).
    pub fn reduce(
        &mut self,
        i: usize,
        entries: &[(usize, i64)],
        rhs: i64,
    ) -> (bool, Option<SparseU>) {
        if self.aborted {
            return (false, None);
        }
        let fp = self.fp;
        let TrackElim {
            piv,
            order,
            work,
            touched,
            ..
        } = self;
        let mut b = fp.red(rhs);
        touched.clear();
        for &(c, v) in entries {
            let vm = fp.red(v);
            if vm != 0 {
                if work[c] == 0 {
                    touched.push(c);
                }
                work[c] = vm;
            }
        }
        let mut comb: SparseU = if self.track { vec![(i, 1)] } else { Vec::new() };
        for &pc in order.iter() {
            let coeff = work[pc];
            if coeff != 0 {
                let (_, pentries, prhs, pcomb) = piv[pc].as_ref().unwrap();
                for &(c, v) in pentries {
                    let sub = fp.mul(coeff, v);
                    if sub != 0 {
                        if work[c] == 0 {
                            touched.push(c);
                        }
                        work[c] = fp.sub(work[c], sub);
                    }
                }
                if self.track {
                    comb = sub_comb(&comb, pcomb, coeff, fp);
                }
                // a combination has at most one entry per pivot so far, plus its own row
                self.track_ops += 2 * (order.len() as u64 + 1);
                self.ops += pentries.len() as u64;
                if self.ops + self.track_ops > self.budget {
                    self.aborted = true;
                    for &c in touched.iter() {
                        work[c] = 0;
                    }
                    touched.clear();
                    return (false, None);
                }
                b = fp.sub(b, fp.mul(coeff, *prhs));
            }
        }
        touched.sort_unstable();
        touched.dedup();
        let mut pc_new = None;
        let mut row: SparseU = Vec::new();
        for &c in touched.iter() {
            if work[c] != 0 {
                if pc_new.is_none() {
                    pc_new = Some(c);
                }
                row.push((c, work[c]));
            }
        }
        let witness = match pc_new {
            Some(pc) => {
                let inv = inv_mod(work[pc], fp.p);
                for e in row.iter_mut() {
                    e.1 = fp.mul(e.1, inv);
                }
                if self.track {
                    for e in comb.iter_mut() {
                        e.1 = fp.mul(e.1, inv);
                    }
                    comb.retain(|e| e.1 != 0);
                }
                piv[pc] = Some((pc, row, fp.mul(b, inv), comb));
                order.push(pc);
                None
            }
            None => Some(comb),
        };
        for &c in touched.iter() {
            work[c] = 0;
        }
        (pc_new.is_some(), witness)
    }
}

/// Dense elimination over `F_p` with the same interface as `TrackElim` (the
/// rows are scattered into dense buffers); used when the transposed system is
/// small enough.  The working row carries values in a lazy band
/// `[M, M + p) + growth` with `M` a multiple of `p`, so a pivot step is the
/// branch-free vectorisable update `x += K - f*y` with `K = M + 2p ≡ 0
/// (mod p)`; entries are reduced only when read, through `as i64`.  `M` is
/// `max(p^2, 2^40)` rounded up to a multiple of `p`, and after `max_updates`
/// pivot steps the row is renormalised so that every entry stays below `2^63`:
/// no update overflows and no read wraps, for every prime `p < 2^31`.
pub struct DenseElim {
    fp: Fp,
    cols: usize,
    track: bool,
    /// `(pivot col, normalized dense row, normalized rhs, combination)`
    piv: Vec<(usize, Vec<u64>, u64, SparseU)>,
    mrec: u64,
    kadd: u64,
    max_updates: u64,
    pub ops: u64,
    pub track_ops: u64,
    budget: u64,
    pub aborted: bool,
}

impl DenseElim {
    pub fn new(fp: Fp, cols: usize, track: bool) -> Self {
        // `M` is a multiple of `p` with `M + 2p > f*y` for all `f, y < p` (so
        // `M >= p^2` is enough), and at least `2^40`, so that small primes
        // allow millions of lazy updates between renormalisations.
        // `Fp::new` guarantees `p < 2^31`, so `p * p` does not overflow.
        let mrec = (fp.p * fp.p).max(1 << 40).div_ceil(fp.p) * fp.p;
        let step = mrec + 2 * fp.p;
        // after `u` pivot steps a row is worth at most `mrec + p + u * step`,
        // and it must stay below `2^63` because entries are read back as `i64`
        let max_updates = ((1u64 << 63) - 1 - mrec - fp.p) / step;
        assert!(
            max_updates >= 1,
            "the dense lazy-band engine needs a prime below 2^31"
        );
        DenseElim {
            fp,
            cols,
            track,
            piv: Vec::new(),
            mrec,
            kadd: step,
            max_updates,
            ops: 0,
            track_ops: 0,
            budget: u64::MAX,
            aborted: false,
        }
    }
    pub fn with_budget(mut self, budget: u64) -> Self {
        self.budget = budget;
        self
    }
    pub fn rank(&self) -> usize {
        self.piv.len()
    }

    pub fn reduce(
        &mut self,
        i: usize,
        entries: &[(usize, i64)],
        rhs: i64,
    ) -> (bool, Option<SparseU>) {
        if self.aborted {
            return (false, None);
        }
        let fp = self.fp;
        let (mrec, kadd) = (self.mrec, self.kadd);
        let mut row = vec![mrec; self.cols];
        self.ops += self.cols as u64;
        for &(c, v) in entries {
            row[c] = mrec + fp.red(v);
        }
        let mut b = fp.red(rhs);
        let mut comb: SparseU = if self.track { vec![(i, 1)] } else { Vec::new() };
        let mut updates: u64 = 0;
        for (pc, prow, prhs, pcomb) in &self.piv {
            let f = fp.red(row[*pc] as i64);
            if f != 0 {
                if updates >= self.max_updates {
                    for x in row.iter_mut() {
                        *x = mrec + fp.red(*x as i64);
                    }
                    updates = 0;
                }
                for (x, &y) in row[*pc..].iter_mut().zip(&prow[*pc..]) {
                    *x += kadd - f * y;
                }
                if self.track {
                    comb = sub_comb(&comb, pcomb, f, fp);
                }
                self.track_ops += (self.piv.len() as u64 + 1) * 2;
                self.ops += (self.cols - pc) as u64;
                updates += 1;
                if self.ops + self.track_ops > self.budget {
                    self.aborted = true;
                    return (false, None);
                }
                b = fp.sub(b, fp.mul(f, *prhs));
            }
        }
        let pc_new = (0..self.cols).find(|&c| fp.red(row[c] as i64) != 0);
        let witness = match pc_new {
            Some(pc) => {
                let inv = inv_mod(fp.red(row[pc] as i64), fp.p);
                for x in row[pc..].iter_mut() {
                    let v = fp.red(*x as i64);
                    *x = if v == 0 { 0 } else { fp.mul(v, inv) };
                }
                if self.track {
                    for e in comb.iter_mut() {
                        e.1 = fp.mul(e.1, inv);
                    }
                    comb.retain(|e| e.1 != 0);
                }
                self.piv.push((pc, row, fp.mul(b, inv), comb));
                None
            }
            None => Some(comb),
        };
        (pc_new.is_some(), witness)
    }
}

type Reducer<'a> = dyn FnMut(usize, &[(usize, i64)], i64) -> (bool, Option<SparseU>) + 'a;

/// Index of the rhs row inside tracked combinations.  It must never be a
/// column index, so it cannot be the row count `m` (a system may have more
/// unknowns than equations).
const RHS_INDEX: usize = usize::MAX;

/// Upper limit on `rows * cols` of the transposed system for the dense engine.
pub const DENSE_LIMIT: u64 = 25_000_000;

/// Which elimination engine to use (the two are exact and must agree).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Engine {
    /// dense when `rows * cols <= DENSE_LIMIT`, sparse otherwise
    Auto,
    Sparse,
    Dense,
}

/// Outcome of one modular elimination of the column-merged system `A x = rhs`.
pub struct ElimOutcome {
    /// rank over `F_p` of `A` itself (columns only)
    pub rank: usize,
    /// the rhs is independent of the columns: `rank [A|rhs] = rank A + 1`
    pub inconsistent: bool,
    /// when tracking: one column dependency per dependent column, normalised
    /// at that column
    pub witnesses: Vec<Witness>,
    /// when tracking and consistent: the rhs row as a combination of the pivot
    /// columns, `e_m - x`, with `x` the particular solution that sets the
    /// dependent unknowns to zero
    pub rhs_witness: Option<SparseU>,
    pub ops: u64,
    /// upper bound on the work combination tracking costs, counted whether or
    /// not tracking is on (so a later tracked run can be budgeted)
    pub track_ops: u64,
}

/// Eliminate the columns of `A` (as rows) over `F_p`, then the rhs (as one
/// more row); collects left-kernel witnesses of `A^T` (column dependencies)
/// when `track` is set.  `rank` is taken before the rhs row is reduced.
pub fn eliminate_cols(
    cols: &[Vec<(usize, i64)>],
    rhs_row: &[(usize, i64)],
    m: usize,
    p: u64,
    track: bool,
) -> ElimOutcome {
    eliminate_cols_bounded(cols, rhs_row, m, p, track, u64::MAX, Engine::Auto)
        .expect("an unbudgeted elimination cannot abort")
}

/// As `eliminate_cols`, with a work budget (`ops + track_ops`) and a forced
/// engine.  Returns `None` when the budget is exceeded.
pub fn eliminate_cols_bounded(
    cols: &[Vec<(usize, i64)>],
    rhs_row: &[(usize, i64)],
    m: usize,
    p: u64,
    track: bool,
    budget: u64,
    engine: Engine,
) -> Option<ElimOutcome> {
    let fp = Fp::new(p);
    let n = cols.len();
    // zero columns are dependent on their own
    let live: Vec<usize> = (0..n).filter(|&c| !cols[c].is_empty()).collect();
    let mut witnesses: Vec<Witness> = Vec::new();
    let mut rhs_witness = None;
    let mut rank = 0usize;
    let mut inconsistent = false;
    let (mut ops, mut track_ops) = (0u64, 0u64);
    if live.is_empty() || m == 0 {
        if m != 0 {
            inconsistent = rhs_row.iter().any(|&(_, v)| fp.red(v) != 0);
        }
        if track {
            witnesses = (0..n).map(|c| (c, vec![(c, 1)])).collect();
            if !inconsistent {
                rhs_witness = Some(vec![(RHS_INDEX, 1)]);
            }
        }
    } else {
        let big = match engine {
            Engine::Auto => live.len() as u64 * m as u64 > DENSE_LIMIT,
            Engine::Sparse => true,
            Engine::Dense => false,
        };
        // columns in index order; zero columns are skipped (trivial witness)
        let mut columns_pass = |el: &mut Reducer| {
            let mut it = live.iter().peekable();
            for (c, col) in cols.iter().enumerate() {
                match it.peek() {
                    Some(&&l) if l == c => {
                        it.next();
                        let (became, w) = el(c, col, 0);
                        if let (false, Some(w)) = (became, w) {
                            witnesses.push((c, w));
                        }
                    }
                    _ => {
                        if track {
                            witnesses.push((c, vec![(c, 1)]));
                        }
                    }
                }
            }
        };
        let (rk, inc, op, top, aborted) = if big {
            let mut el = TrackElim::new(fp, m, track).with_budget(budget);
            columns_pass(&mut |i, e, r| el.reduce(i, e, r));
            let rank = el.rank();
            let (became, w) = el.reduce(RHS_INDEX, rhs_row, 0);
            if !became {
                rhs_witness = w;
            }
            (rank, became, el.ops, el.track_ops, el.aborted)
        } else {
            let mut el = DenseElim::new(fp, m, track).with_budget(budget);
            columns_pass(&mut |i, e, r| el.reduce(i, e, r));
            let rank = el.rank();
            let (became, w) = el.reduce(RHS_INDEX, rhs_row, 0);
            if !became {
                rhs_witness = w;
            }
            (rank, became, el.ops, el.track_ops, el.aborted)
        };
        if aborted {
            return None;
        }
        rank = rk;
        inconsistent = inc;
        ops = op;
        track_ops = top;
    }
    Some(ElimOutcome {
        rank,
        inconsistent,
        witnesses,
        rhs_witness,
        ops,
        track_ops,
    })
}

fn pow_mod_u128(mut base: u128, mut exp: u128, m: u128) -> u128 {
    let mut acc: u128 = 1;
    base %= m;
    while exp > 0 {
        if exp & 1 == 1 {
            acc = acc * base % m;
        }
        base = base * base % m;
        exp >>= 1;
    }
    acc
}

fn isqrt_u128(n: u128) -> u128 {
    if n == 0 {
        return 0;
    }
    let bits = 128 - n.leading_zeros();
    // Newton iteration from above (x0 = 2^ceil(bits/2) >= sqrt(n)): converges to floor(sqrt(n))
    let mut x = 1u128 << bits.div_ceil(2);
    loop {
        let y = (x + n / x) / 2;
        if y >= x {
            break;
        }
        x = y;
    }
    while x.checked_mul(x).map(|v| v > n).unwrap_or(true) {
        x -= 1;
    }
    while (x + 1).checked_mul(x + 1).map(|v| v <= n).unwrap_or(false) {
        x += 1;
    }
    x
}

/// Reconstruct `x mod n` as `num/den` with `|num|, den <= bound`, `den > 0`.
fn rational_reconstruct(x: u128, n: u128, bound: u128) -> Option<(i128, i128)> {
    if x == 0 {
        return Some((0, 1));
    }
    let (mut r0, mut r1) = (n, x);
    // denominators tracked as signed integers
    let (mut s0, mut s1): (i128, i128) = (0, 1);
    while r1 > bound {
        let q = r0 / r1;
        let r2 = r0 - q * r1;
        let s2 = s0 - q as i128 * s1;
        r0 = r1;
        r1 = r2;
        s0 = s1;
        s1 = s2;
        if s1.unsigned_abs() > bound {
            return None;
        }
    }
    if r1 == 0 || s1 == 0 {
        return None;
    }
    let num = if r1 > n / 2 {
        r1 as i128 - n as i128
    } else {
        r1 as i128
    };
    let (num, den) = if s1 < 0 { (-num, -s1) } else { (num, s1) };
    let g = gcd_i128(num, den);
    if g != 1 {
        return None;
    }
    Some((num, den))
}

/// Deterministic Miller-Rabin for `u64` (valid below `3.3e24`).
fn is_prime_u64(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    for &q in &[2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        if n.is_multiple_of(q) {
            return n == q;
        }
    }
    let mut d = n - 1;
    let mut r = 0u32;
    while d.is_multiple_of(2) {
        d /= 2;
        r += 1;
    }
    'outer: for &a in &[2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        let mut x = pow_mod(a, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }
        for _ in 0..r - 1 {
            x = ((x as u128 * x as u128) % n as u128) as u64;
            if x == n - 1 {
                continue 'outer;
            }
        }
        return false;
    }
    true
}

/// `count` primes starting at `start` (about 2^30), used to lift mod-`p`
/// witnesses to rational ones.
pub fn lift_primes(start: u64, count: usize) -> Vec<u64> {
    let mut out = Vec::with_capacity(count);
    let mut c = start | 1;
    while out.len() < count {
        if is_prime_u64(c) {
            out.push(c);
        }
        c += 2;
    }
    out
}

/// Number of lift primes (about 30 bits each): six suffice to lift column
/// dependencies of modest height; the solution lift may use all of them.
/// Beyond them the p-adic lift (`q_padic_decide`) takes over.
pub const N_LIFT_PRIMES: usize = 48;

/// The lift primes, computed once.
pub fn lift_prime_list() -> &'static [u64] {
    static PRIMES: std::sync::OnceLock<Vec<u64>> = std::sync::OnceLock::new();
    PRIMES.get_or_init(|| lift_primes(1_000_003_000, N_LIFT_PRIMES))
}

/// `x mod prod(primes)` from the residues `x mod primes[k]` (Garner), with
/// the modulus, as exact integers of any size.
fn crt_big(res: &[u64], primes: &[u64]) -> (BigInt, BigInt) {
    let mut x = BigInt::from(res[0]);
    let mut modulus = BigInt::from(primes[0]);
    for (&xi, &pi) in res.iter().zip(primes).skip(1) {
        let pi_big = BigInt::from(pi);
        // `t = (xi - x) * modulus^{-1} (mod pi)`
        let xm = (&x % &pi_big).to_u64().unwrap();
        let minv = (&modulus % &pi_big).to_u128().unwrap();
        let inv = pow_mod_u128(minv, pi as u128 - 2, pi as u128) as u64;
        let t = (xi + pi - xm) % pi * inv % pi;
        x += BigInt::from(t) * &modulus;
        modulus *= &pi_big;
    }
    (x, modulus)
}

/// `floor(sqrt(n))` for `n >= 0`.
fn isqrt_big(n: &BigInt) -> BigInt {
    if n.is_zero() {
        return BigInt::zero();
    }
    // Newton iteration from above: `2^ceil(bits/2) >= sqrt(n)`
    let mut x = BigInt::one() << n.bits().div_ceil(2);
    loop {
        let y = (&x + n / &x) / 2;
        if y >= x {
            break;
        }
        x = y;
    }
    while &x * &x > *n {
        x -= 1;
    }
    while {
        let t = &x + 1;
        &t * &t <= *n
    } {
        x += 1;
    }
    x
}

/// Reconstruct `x mod n` (`0 <= x < n`) as `num/den` in lowest terms with
/// `|num|, den <= bound` and `den > 0`; `None` when no such fraction is found.
fn rational_reconstruct_big(x: &BigInt, n: &BigInt, bound: &BigInt) -> Option<(BigInt, BigInt)> {
    if x.is_zero() {
        return Some((BigInt::zero(), BigInt::one()));
    }
    let (mut r0, mut r1) = (n.clone(), x.clone());
    let (mut s0, mut s1): (BigInt, BigInt) = (BigInt::zero(), BigInt::one());
    while r1 > *bound {
        let q = &r0 / &r1;
        let r2 = &r0 - &q * &r1;
        let s2 = &s0 - &q * &s1;
        r0 = r1;
        r1 = r2;
        s0 = s1;
        s1 = s2;
        if s1.abs() > *bound {
            return None;
        }
    }
    if r1.is_zero() || s1.is_zero() {
        return None;
    }
    let mut num = if &r1 * 2 > *n { &r1 - n } else { r1.clone() };
    let mut den = s1.clone();
    if den.is_negative() {
        num = -num;
        den = -den;
    }
    // a genuine reconstruction is in lowest terms
    let (mut a, mut b) = (num.abs(), den.clone());
    while !b.is_zero() {
        let t = &a % &b;
        a = b;
        b = t;
    }
    if a != BigInt::one() {
        return None;
    }
    Some((num, den))
}

/// Lift one sparse vector given by its residues at every prime (the same
/// support at each) to a rational vector: `(integer weights, common positive
/// denominator)` with `weights[k] / common` the rational entry.  `None` when
/// a residue does not reconstruct within the guaranteed bound.
fn lift_rational_vector(
    len: usize,
    residue: impl Fn(usize, usize) -> u64,
    primes: &[u64],
) -> Option<(Vec<BigInt>, BigInt)> {
    let mut fracs: Vec<(BigInt, BigInt)> = Vec::with_capacity(len);
    for k in 0..len {
        let res: Vec<u64> = (0..primes.len()).map(|i| residue(k, i)).collect();
        let (x, modulus) = crt_big(&res, primes);
        let bound = isqrt_big(&(&modulus / 4));
        fracs.push(rational_reconstruct_big(&x, &modulus, &bound)?);
    }
    combine_fractions(&fracs)
}

/// The rational vector `fracs` as `(integer weights, common positive
/// denominator)` with `weights[k] / common` the `k`-th entry.
fn combine_fractions(fracs: &[(BigInt, BigInt)]) -> Option<(Vec<BigInt>, BigInt)> {
    let mut common = BigInt::one();
    for (_, den) in fracs {
        if den.is_zero() || den.is_negative() {
            return None;
        }
        let (mut a, mut b) = (common.clone(), den.clone());
        while !b.is_zero() {
            let t = &a % &b;
            a = b;
            b = t;
        }
        common = &common / &a * den;
    }
    let weights = fracs
        .iter()
        .map(|(num, den)| num * (&common / den))
        .collect();
    Some((weights, common))
}

/// The residues `x[k]` modulo `modulus` as a rational vector, in lowest
/// terms with `|num|, den <= sqrt(modulus / 4)`; `None` when an entry does
/// not reconstruct within that bound.  From 12000 bits of modulus every
/// reconstruction is an extended Euclid on such numbers, so the entries are
/// then split over a few scoped threads.
fn reconstruct_integer_vector(x: &[BigInt], modulus: &BigInt) -> Option<(Vec<BigInt>, BigInt)> {
    let bound = isqrt_big(&(modulus / 4));
    let threads = if modulus.bits() >= 12_000 {
        (x.len() / 512).clamp(1, 8)
    } else {
        1
    };
    let chunk = x.len().div_ceil(threads).max(1);
    let bound = &bound;
    let parts: Vec<Option<Vec<(BigInt, BigInt)>>> = std::thread::scope(|scope| {
        let handles: Vec<_> = x
            .chunks(chunk)
            .map(|part| {
                scope.spawn(move || {
                    part.iter()
                        .map(|v| rational_reconstruct_big(v, modulus, bound))
                        .collect()
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("a reconstruction thread panicked"))
            .collect()
    });
    let mut fracs = Vec::with_capacity(x.len());
    for part in parts {
        fracs.extend(part?);
    }
    combine_fractions(&fracs)
}

/// The weights as `i128`, when they all fit.
fn weights_i128(weights: &[BigInt]) -> Option<Vec<i128>> {
    weights.iter().map(|w| w.to_i128()).collect()
}

/// `sum_k weights[k] * cols[support[k]] == 0` over `Z` (exact; `i128` when the
/// weights fit, `BigInt` otherwise).
fn column_combination_vanishes(
    weights: &[BigInt],
    cols: &[Vec<(usize, i64)>],
    support: &[usize],
    m: usize,
    acc: &mut Vec<i128>,
) -> bool {
    if let Some(ws) = weights_i128(weights) {
        acc.iter_mut().for_each(|v| *v = 0);
        acc.resize(m, 0);
        let mut ok = true;
        'outer: for (k, &w) in ws.iter().enumerate() {
            for &(r_idx, val) in &cols[support[k]] {
                match w
                    .checked_mul(val as i128)
                    .and_then(|x| acc[r_idx].checked_add(x))
                {
                    Some(x) => acc[r_idx] = x,
                    None => {
                        ok = false;
                        break 'outer;
                    }
                }
            }
        }
        if ok {
            return acc.iter().all(|&x| x == 0);
        }
    }
    let mut big = vec![BigInt::zero(); m];
    for (k, w) in weights.iter().enumerate() {
        for &(r_idx, val) in &cols[support[k]] {
            big[r_idx] += w * val;
        }
    }
    big.iter().all(|x| x.is_zero())
}

/// Lift the tracked column eliminations over `primes` to `n - r` exact integer
/// column dependencies.
///
/// Every dependent column contributes, at each prime, one left-kernel witness
/// of `A^T` (a dependency among the columns) in echelon form with its own
/// coefficient equal to `1` and its other support on pivot columns.  The
/// witnesses are CRT-combined, rationally reconstructed and verified exactly
/// over `Z`.  When all of them verify they are linearly independent, so
/// `rank_Q(A) <= ranks[0]`; as `rank_Q(A) >= rank_Fp(A)` the rank is then
/// exact.  Returns `false` if any witness fails to lift.
fn certify_column_dependencies(
    cols: &[Vec<(usize, i64)>],
    primes: &[u64],
    ranks: &[usize],
    witnesses: &[Vec<Witness>],
) -> bool {
    let n = cols.len();
    let r = ranks[0];
    // exactly the `n - r` dependent columns must each contribute one witness
    let count = witnesses[0].len();
    if count != n - r || witnesses.iter().any(|f| f.len() != count) {
        return false;
    }
    let m = cols
        .iter()
        .flat_map(|c| c.iter().map(|e| e.0 + 1))
        .max()
        .unwrap_or(0);
    let mut acc: Vec<i128> = Vec::new();
    for t in 0..count {
        let (i_star, w0) = &witnesses[0][t];
        let support: Vec<usize> = w0.iter().map(|e| e.0).collect();
        let aligned = witnesses
            .iter()
            .all(|f| f[t].0 == *i_star && f[t].1.iter().map(|e| e.0).eq(support.iter().copied()));
        if !aligned {
            return false;
        }
        let Some((weights, common)) =
            lift_rational_vector(support.len(), |k, i| witnesses[i][t].1[k].1, primes)
        else {
            return false;
        };
        // the witness is normalised at its own column
        let pos = support.iter().position(|&x| x == *i_star).unwrap();
        if weights[pos] != common {
            return false;
        }
        // exact verification over Z: sum_k w_k * A[:, support[k]] == 0
        if !column_combination_vanishes(&weights, cols, &support, m, &mut acc) {
            return false;
        }
    }
    true
}

/// `A x = rhs` over `Z` for `x_c = weights[k] / common` on the columns
/// `support[k]` (and zero elsewhere): for every equation `r`,
/// `sum_k weights[k] A[r, support[k]] == common * rhs_r`.
fn solution_satisfies(
    weights: &[BigInt],
    common: &BigInt,
    support: &[usize],
    cols: &[Vec<(usize, i64)>],
    rhs_row: &[(usize, i64)],
) -> bool {
    let m = rhs_row.len();
    let mut acc = vec![BigInt::zero(); m];
    for (k, &c) in support.iter().enumerate() {
        if weights[k].is_zero() {
            continue;
        }
        for &(r_idx, val) in &cols[c] {
            acc[r_idx] += &weights[k] * val;
        }
    }
    rhs_row
        .iter()
        .enumerate()
        .all(|(r, &(_, v))| acc[r] == common * v)
}

/// The reduction of the rhs row at each prime is `e_m - x`, with `x` supported
/// on the pivot columns: the particular solution that sets the dependent
/// unknowns to zero.  Lift it to a rational vector and verify `A x = rhs`
/// exactly over `Z`.
fn certify_rational_solution(
    cols: &[Vec<(usize, i64)>],
    rhs_row: &[(usize, i64)],
    primes: &[u64],
    rhs_witness: &[SparseU],
) -> bool {
    let Some(w0) = rhs_witness.first() else {
        return false;
    };
    let support: Vec<usize> = w0.iter().map(|e| e.0).filter(|&c| c != RHS_INDEX).collect();
    let aligned = rhs_witness
        .iter()
        .all(|w| w.last().is_some_and(|e| e.0 == RHS_INDEX && e.1 == 1));
    if !aligned
        || !rhs_witness.iter().all(|w| {
            w.iter()
                .map(|e| e.0)
                .filter(|&c| c != RHS_INDEX)
                .eq(support.iter().copied())
        })
    {
        return false;
    }
    // `x_c = -w[c] (mod p)`
    let Some((weights, common)) = lift_rational_vector(
        support.len(),
        |k, i| {
            let p = primes[i];
            let v = rhs_witness[i][k].1;
            if v == 0 {
                0
            } else {
                p - v
            }
        },
        primes,
    ) else {
        return false;
    };
    solution_satisfies(&weights, &common, &support, cols, rhs_row)
}

/// Outcome of the solution lift.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SolutionLift {
    /// a rational solution was reconstructed and verified over `Z`
    Verified,
    /// the equations are inconsistent modulo lift prime number `k` (0-based):
    /// a row witness at that prime may certify inconsistency over `Q`
    InconsistentMod(usize),
    /// not certified (budget, or the solution does not reconstruct)
    Failed,
}

/// `A x = rhs` over `Z` for the lifted particular solutions `x` (columns
/// `sols[i][k].0`, values `weights[k] / common`): every equation `r` must
/// satisfy `sum_c w_c A[r, c] == common * rhs_r`.
fn certify_row_solutions(
    rows: &[Vec<(usize, i64)>],
    rhs: &[i64],
    primes: &[u64],
    sols: &[Vec<(usize, u64)>],
) -> bool {
    let Some(x0) = sols.first() else {
        return false;
    };
    let Some((weights, common)) = lift_rational_vector(x0.len(), |k, i| sols[i][k].1, primes)
    else {
        return false;
    };
    row_solution_holds(
        rows,
        rhs,
        &x0.iter().map(|&(c, _)| c).collect::<Vec<_>>(),
        &weights,
        &common,
    )
}

/// `A x = rhs` over `Z` for `x_c = weights[k] / common` on the columns
/// `support[k]` (and zero elsewhere): for every equation `r`,
/// `sum_k weights[k] A[r, support[k]] == common * rhs_r`.
fn row_solution_holds(
    rows: &[Vec<(usize, i64)>],
    rhs: &[i64],
    support: &[usize],
    weights: &[BigInt],
    common: &BigInt,
) -> bool {
    let mut x: Vec<(usize, &BigInt)> = support.iter().copied().zip(weights).collect();
    x.sort_unstable_by_key(|e| e.0);
    for (row, &b) in rows.iter().zip(rhs) {
        let mut acc = BigInt::zero();
        let (mut i, mut j) = (0usize, 0usize);
        while i < row.len() && j < x.len() {
            match row[i].0.cmp(&x[j].0) {
                std::cmp::Ordering::Less => i += 1,
                std::cmp::Ordering::Greater => j += 1,
                std::cmp::Ordering::Equal => {
                    acc += x[j].1 * row[i].1;
                    i += 1;
                    j += 1;
                }
            }
        }
        if acc != common * b {
            return false;
        }
    }
    true
}

/// Try to certify consistency over `Q`.  The distinct equations are solved by
/// row echelon elimination over lift primes (one at a time; unknowns outside
/// the pivot columns are set to zero), the solutions are CRT-combined and
/// rationally reconstructed, and `A x = rhs` is verified exactly over `Z`.
/// This is cheap when there are many more unknowns than equations, where
/// lifting every column dependency is not.  Each elimination may spend
/// `budget` work units and all together twice that: a solution of larger
/// height is left to the p-adic lift, which needs one elimination only.
pub fn q_solution_lift(
    rows: &[Vec<(usize, i64)>],
    rhs: &[i64],
    n_cols: usize,
    budget: u64,
) -> SolutionLift {
    let primes = lift_prime_list();
    let mut used: Vec<u64> = Vec::new();
    let mut sols: Vec<Vec<(usize, u64)>> = Vec::new();
    let mut spent = 0u64;
    for (k, &p) in primes.iter().enumerate() {
        let fp = Fp::new(p);
        let mut el = FpElim::new(fp, n_cols).with_budget(budget);
        for (row, &b) in rows.iter().zip(rhs) {
            el.reduce(row, b);
            if el.aborted {
                return SolutionLift::Failed;
            }
        }
        spent += el.ops;
        if spent > budget.saturating_mul(2) {
            return SolutionLift::Failed;
        }
        if el.inconsistent {
            return SolutionLift::InconsistentMod(k);
        }
        let Some(x) = el.solve_zero_free() else {
            return SolutionLift::Failed;
        };
        // the pivot columns decide which unknowns are zero: they must agree
        if let Some(x0) = sols.first() {
            if x0.iter().map(|e| e.0).ne(x.iter().map(|e| e.0)) {
                continue;
            }
        }
        used.push(p);
        sols.push(x);
        // a failed reconstruction stops at its first entry, so trying after
        // every one of the first dozen primes is cheap; later every sixth
        if (used.len() <= 12 || used.len().is_multiple_of(6))
            && certify_row_solutions(rows, rhs, &used, &sols)
        {
            return SolutionLift::Verified;
        }
    }
    SolutionLift::Failed
}

/// Result of a successful column lift: the exact rank of `A` over `Q`.
#[derive(Clone, Copy, Debug)]
pub struct ColumnLift {
    pub rank: usize,
    /// `Some(false)`: the rhs is independent of the columns over `Q` (it is
    /// independent of them modulo a prime at which `A` has rank `rank`);
    /// `Some(true)`: a rational solution was reconstructed and verified over
    /// `Z`; `None`: consistency over `Q` was not certified.
    pub ok: Option<bool>,
}

/// Certify the exact rank over `Q` of the system given by its column lists
/// (`cols[c]` = the sparse column `c` of `A`) by lifting every column
/// dependency, and decide consistency over `Q` when that is possible.  Primes
/// are added one at a time until reconstruction succeeds; `None` when the
/// tracked elimination exceeds `budget`, when no prime is usable, or when the
/// dependencies never reconstruct.
pub fn q_column_lift(
    cols: &[Vec<(usize, i64)>],
    rhs_row: &[(usize, i64)],
    m: usize,
    budget: u64,
) -> Option<ColumnLift> {
    let primes = &lift_prime_list()[..6];
    let mut used: Vec<u64> = Vec::new();
    let mut ranks: Vec<usize> = Vec::new();
    let mut witnesses: Vec<Vec<Witness>> = Vec::new();
    let mut rhs_witness: Vec<SparseU> = Vec::new();
    let mut inconsistent = false;
    let mut certified = false;
    for &p in primes {
        // over budget once means over budget at every further prime
        let out = eliminate_cols_bounded(cols, rhs_row, m, p, true, budget, Engine::Auto)?;
        if let Some(&r0) = ranks.first() {
            if r0 != out.rank {
                // a prime at which the rank drops cannot be combined with the others
                continue;
            }
        }
        inconsistent |= out.inconsistent;
        used.push(p);
        ranks.push(out.rank);
        witnesses.push(out.witnesses);
        rhs_witness.push(out.rhs_witness.unwrap_or_default());
        if !certified {
            certified = certify_column_dependencies(cols, &used, &ranks, &witnesses);
        }
        if certified {
            if inconsistent {
                return Some(ColumnLift {
                    rank: ranks[0],
                    ok: Some(false),
                });
            }
            if certify_rational_solution(cols, rhs_row, &used, &rhs_witness) {
                return Some(ColumnLift {
                    rank: ranks[0],
                    ok: Some(true),
                });
            }
        }
    }
    certified.then_some(ColumnLift {
        rank: ranks[0],
        ok: None,
    })
}

enum DepSearch {
    /// `(row index, combination)` with `sum_k y_k rhs_k != 0 (mod p)`
    Found(usize, SparseU),
    /// every dependency has zero rhs: the system is consistent over this `F_p`
    Consistent,
    /// over budget, or an unexpected earlier dependency at this prime
    GiveUp,
}

/// Reduce the distinct equations over `F_p` with combination tracking until
/// the first dependent equation whose combination has nonzero rhs.  When
/// `expect` is given, a dependency at any other row makes this prime unusable.
fn first_inconsistent_dependency(
    rows: &[Vec<(usize, i64)>],
    rhs: &[i64],
    n_cols: usize,
    p: u64,
    budget: u64,
    expect: Option<usize>,
) -> DepSearch {
    let fp = Fp::new(p);
    let mut el = TrackElim::new(fp, n_cols, true).with_budget(budget);
    for (i, (row, &b)) in rows.iter().zip(rhs).enumerate() {
        let (became, witness) = el.reduce(i, row, b);
        if el.aborted {
            return DepSearch::GiveUp;
        }
        if let (false, Some(w)) = (became, witness) {
            let mut acc = 0u64;
            for &(j, v) in &w {
                acc = add_mod(fp, acc, fp.mul(v, fp.red(rhs[j])));
            }
            if acc != 0 {
                return if expect.is_none_or(|e| e == i) {
                    DepSearch::Found(i, w)
                } else {
                    DepSearch::GiveUp
                };
            }
        }
    }
    DepSearch::Consistent
}

/// Verify lifted left-kernel witnesses `y` of the distinct equations exactly
/// over `Z`: `sum_k y_k A[support[k], :] == 0` and `sum_k y_k rhs_k != 0`.
fn verify_row_witness(
    rows: &[Vec<(usize, i64)>],
    rhs: &[i64],
    primes: &[u64],
    found: &[(usize, SparseU)],
) -> bool {
    let Some(&(i0, ref w0)) = found.first() else {
        return false;
    };
    let support: Vec<usize> = w0.iter().map(|e| e.0).collect();
    if !found
        .iter()
        .all(|(_, w)| w.iter().map(|e| e.0).eq(support.iter().copied()))
    {
        return false;
    }
    let Some((weights, common)) =
        lift_rational_vector(support.len(), |k, i| found[i].1[k].1, primes)
    else {
        return false;
    };
    // the witness is normalised at its own row
    let pos = support.iter().position(|&x| x == i0).unwrap();
    weights[pos] == common && row_witness_holds(rows, rhs, &support, &weights)
}

/// `sum_k weights[k] * A[support[k], :] == 0` over `Z` and
/// `sum_k weights[k] * rhs[support[k]] != 0`: the equations `support` are
/// linearly dependent with a right-hand side that is not.
fn row_witness_holds(
    rows: &[Vec<(usize, i64)>],
    rhs: &[i64],
    support: &[usize],
    weights: &[BigInt],
) -> bool {
    let mut terms: Vec<(usize, BigInt)> = Vec::new();
    for (k, &j) in support.iter().enumerate() {
        if weights[k].is_zero() {
            continue;
        }
        for &(c, v) in &rows[j] {
            terms.push((c, &weights[k] * v));
        }
    }
    terms.sort_by_key(|t| t.0);
    let mut i = 0;
    while i < terms.len() {
        let c = terms[i].0;
        let mut acc = BigInt::zero();
        while i < terms.len() && terms[i].0 == c {
            acc += &terms[i].1;
            i += 1;
        }
        if c != usize::MAX && !acc.is_zero() {
            return false;
        }
    }
    let mut s = BigInt::zero();
    for (k, &j) in support.iter().enumerate() {
        s += &weights[k] * rhs[j];
    }
    !s.is_zero()
}

// ---------------------------------------------------------------------------
// p-adic lift: one recorded elimination, then Newton iteration
// ---------------------------------------------------------------------------

/// What the reduction of one equation by `RecElim` produced.
#[derive(Clone, Copy, Debug)]
pub enum ResStep {
    /// the equation became a new pivot
    Pivot,
    /// the reduced equation is a combination of the stored pivot rows, and
    /// the same combination of the right-hand sides leaves `residual`
    Dependent { residual: u64 },
}

/// Recorded incremental sparse row echelon form over `F_p`.  The elimination
/// is that of `FpElim`; it additionally remembers how every stored pivot row
/// is built from the pivot rows created before it, which is all the p-adic
/// lift of a square subsystem of the pivot equations needs.
pub struct RecElim {
    fp: Fp,
    /// keyed by pivot column: `(pivot col, normalized entries sorted by col, normalized rhs)`
    piv: Vec<Option<FpPivot>>,
    /// pivot column, equation index and normalizing factor of each pivot, in creation order
    cols: Vec<usize>,
    rows_of: Vec<usize>,
    invs: Vec<u64>,
    /// of each pivot, in creation order: `(k', c)`; the stored row `s_k` is
    /// `inv_k * (a_k - sum_k' c * s_k')` over the pivots `k'` created before it
    used: Vec<Vec<(u32, u64)>>,
    work: Vec<u64>,
    touched: Vec<usize>,
    pub ops: u64,
    pub aborted: bool,
    budget: u64,
}

impl RecElim {
    pub fn new(fp: Fp, n_cols: usize) -> Self {
        RecElim {
            fp,
            piv: vec![None; n_cols],
            cols: Vec::new(),
            rows_of: Vec::new(),
            invs: Vec::new(),
            used: Vec::new(),
            work: vec![0; n_cols],
            touched: Vec::new(),
            ops: 0,
            aborted: false,
            budget: u64::MAX,
        }
    }
    pub fn with_budget(mut self, budget: u64) -> Self {
        self.budget = budget;
        self
    }
    pub fn rank(&self) -> usize {
        self.cols.len()
    }

    /// Reduce one sparse equation (distinct sorted columns).  When it becomes
    /// a pivot, the reduction steps are recorded.
    pub fn reduce(&mut self, i: usize, entries: &[(usize, i64)], rhs: i64) -> ResStep {
        let nothing = ResStep::Dependent { residual: 0 };
        if self.aborted {
            return nothing;
        }
        let fp = self.fp;
        let RecElim {
            fp: _,
            piv,
            cols,
            work,
            touched,
            ops,
            ..
        } = self;
        let mut b = fp.red(rhs);
        let mut coeffs: Vec<(u32, u64)> = Vec::new();
        touched.clear();
        for &(c, v) in entries {
            let vm = fp.red(v);
            if vm != 0 {
                if work[c] == 0 {
                    touched.push(c);
                }
                work[c] = vm;
            }
        }
        for (k, &pc) in cols.iter().enumerate() {
            let coeff = work[pc];
            if coeff != 0 {
                let (_, pentries, prhs) = piv[pc].as_ref().unwrap();
                for &(c, v) in pentries {
                    let sub = fp.mul(coeff, v);
                    if sub != 0 {
                        if work[c] == 0 {
                            touched.push(c);
                        }
                        work[c] = fp.sub(work[c], sub);
                    }
                }
                *ops += pentries.len() as u64;
                b = fp.sub(b, fp.mul(coeff, *prhs));
                coeffs.push((k as u32, coeff));
            }
        }
        if *ops > self.budget {
            self.aborted = true;
            coeffs.clear();
            let mut prev = usize::MAX;
            for &c in touched.iter() {
                if c != prev {
                    work[c] = 0;
                }
                prev = c;
            }
            touched.clear();
            return nothing;
        }
        touched.sort_unstable();
        let mut pc_new = None;
        let mut row: Vec<(usize, u64)> = Vec::new();
        let mut prev = usize::MAX;
        for &c in touched.iter() {
            if c != prev && work[c] != 0 {
                if pc_new.is_none() {
                    pc_new = Some(c);
                }
                row.push((c, work[c]));
            }
            prev = c;
        }
        let step = match pc_new {
            Some(pc) => {
                let inv = inv_mod(work[pc], fp.p);
                for e in row.iter_mut() {
                    e.1 = fp.mul(e.1, inv);
                }
                piv[pc] = Some((pc, row, fp.mul(b, inv)));
                let _ = cols;
                self.cols.push(pc);
                self.rows_of.push(i);
                self.invs.push(inv);
                self.used.push(coeffs);
                ResStep::Pivot
            }
            None => ResStep::Dependent { residual: b },
        };
        let mut prev = usize::MAX;
        for &c in touched.iter() {
            if c != prev {
                work[c] = 0;
            }
            prev = c;
        }
        step
    }
}

/// Upper limit on the rank of the systems decided by the p-adic lift (two
/// dense `r x r` factors are materialised, about 1 GiB at the limit).
pub const PADIC_MAX_RANK: usize = 8192;

/// Lifting stages, in digits of the lift prime (about 30 bits each).  An
/// entry is recovered once its numerator and denominator are at most
/// `sqrt(p^k / 4)`, so the last stage reaches `2^15359`.
pub const PADIC_STAGES: [usize; 3] = [256, 512, 1024];

/// Work units the recorded elimination of the p-adic lift may spend.
pub const PADIC_ELIM_BUDGET: u64 = 20_000_000_000;

/// A square `r x r` subsystem of the pivot equations of a recorded
/// elimination over `F_p`, with the triangular factors that apply its
/// inverse modulo `p`.
///
/// With `s_k` the stored pivot rows and `a_k` the original pivot equations,
/// `s_k = inv_k (a_k - sum_k' c_kk' s_k')` over the recorded steps `(k', c)`
/// of `k`, i.e. `S = L A` with `L = (I + DC)^{-1} D`, `D = diag(inv_k)` and
/// `C[k][k'] = c_kk'`; and `T[k][k'] = s_k[pcol_k']` (zero for `k' < k`, one
/// for `k' = k`).
struct PadicSystem {
    fp: Fp,
    r: usize,
    /// `true`: `sum_k y_k A[j_k, c] = v_c` over the pivot columns (a
    /// left-kernel row); `false`: `sum_c A[j_k, c] x_c = v_k` (a solution on
    /// the pivot columns)
    kernel: bool,
    /// original index of each pivot equation `j_k` (creation order)
    prow: Vec<usize>,
    /// pivot column of each pivot equation (creation order)
    pcol: Vec<usize>,
    /// creation index of column `c`; `usize::MAX` when it is not a pivot column
    col_pos: Vec<usize>,
    /// the original pivot equations restricted to the pivot columns, as
    /// `(creation index of the column, value)`
    entries: Vec<Vec<(usize, i64)>>,
    /// normalizing factor of each stored pivot row (creation order)
    invs: Vec<u64>,
    /// row-major `r x r`: `T[k][k']` (`false`) or `T[k'][k]` (`true`)
    stored: Vec<u64>,
    /// row-major `r x r` step matrix: `inv_k c_kk'` at `[k][k']` (`false`) or
    /// at `[k'][k]` (`true`)
    comb: Vec<u64>,
}

impl PadicSystem {
    fn build(el: &RecElim, rows: &[Vec<(usize, i64)>], kernel: bool) -> Option<Self> {
        let r = el.cols.len();
        if r > PADIC_MAX_RANK {
            return None;
        }
        let fp = el.fp;
        let mut col_pos = vec![usize::MAX; el.piv.len()];
        for (k, &c) in el.cols.iter().enumerate() {
            col_pos[c] = k;
        }
        let mut stored = vec![0u64; r * r];
        let mut comb = vec![0u64; r * r];
        for k in 0..r {
            let (_, entries, _) = el.piv[el.cols[k]].as_ref().unwrap();
            for &(c, val) in entries {
                let kp = col_pos[c];
                if kp == usize::MAX {
                    continue;
                }
                if kernel {
                    stored[kp * r + k] = val;
                } else {
                    stored[k * r + kp] = val;
                }
            }
            for &(j, c) in &el.used[k] {
                let v = fp.mul(el.invs[k], c);
                if kernel {
                    comb[j as usize * r + k] = v;
                } else {
                    comb[k * r + j as usize] = v;
                }
            }
        }
        let entries = el
            .rows_of
            .iter()
            .map(|&j| {
                rows[j]
                    .iter()
                    .filter_map(|&(c, v)| {
                        let pos = col_pos[c];
                        (pos != usize::MAX).then_some((pos, v))
                    })
                    .collect()
            })
            .collect();
        Some(Self {
            fp,
            r,
            kernel,
            prow: el.rows_of.clone(),
            pcol: el.cols.clone(),
            col_pos,
            entries,
            invs: el.invs.clone(),
            stored,
            comb,
        })
    }

    /// `sum_j a[k * r + j] * x[j]` over `F_p` for `j` in `lo..r` (lazy
    /// reduction: at most `r` products below `2^62`).
    fn dot(a: &[u64], x: &[u64], r: usize, k: usize, lo: usize, p: u128) -> u64 {
        let mut acc = 0u128;
        for (&ai, &xi) in a[k * r + lo..(k + 1) * r].iter().zip(x[lo..].iter()) {
            if ai != 0 && xi != 0 {
                acc += ai as u128 * xi as u128;
            }
        }
        (acc % p) as u64
    }

    /// The solution of the square system over `F_p`.
    ///
    /// * solution: `w = L v` by the forward substitution
    ///   `w_k = inv_k v_k - sum_k' (inv_k c_kk') w_k'`, then `x` by
    ///   `T x = w` in decreasing creation order (`S = L M'` is the stored-row
    ///   factor);
    /// * kernel: `z` by `T^T z = v` in increasing creation order, then
    ///   `y = L^T z = D w` where `(I + C^T D) w = z`, a backward substitution
    ///   reading `D C^T`.
    fn apply_inverse(&self, v: &[u64]) -> Vec<u64> {
        let (r, fp) = (self.r, self.fp);
        let p = fp.p as u128;
        if self.kernel {
            let mut z = vec![0u64; r];
            for k in 0..r {
                // the diagonal of the stored factor is one and `z[k]` still zero
                z[k] = fp.sub(v[k], Self::dot(&self.stored, &z, r, k, 0, p));
            }
            let mut w = vec![0u64; r];
            for k in (0..r).rev() {
                w[k] = fp.sub(z[k], Self::dot(&self.comb, &w, r, k, k + 1, p));
            }
            (0..r).map(|k| fp.mul(self.invs[k], w[k])).collect()
        } else {
            let mut w = vec![0u64; r];
            for k in 0..r {
                w[k] = fp.sub(
                    fp.mul(self.invs[k], v[k]),
                    Self::dot(&self.comb, &w, r, k, 0, p),
                );
            }
            let mut x = vec![0u64; r];
            for k in (0..r).rev() {
                x[k] = fp.sub(w[k], Self::dot(&self.stored, &x, r, k, k + 1, p));
            }
            x
        }
    }

    /// `M d` over `Z` for a vector with entries below `p` (the original
    /// entries are small, so every entry fits in `i128`).
    fn apply_matrix(&self, d: &[u64]) -> Vec<i128> {
        let mut s = vec![0i128; self.r];
        for (k, es) in self.entries.iter().enumerate() {
            if self.kernel {
                for &(pos, val) in es {
                    s[pos] += val as i128 * d[k] as i128;
                }
            } else {
                let mut acc = 0i128;
                for &(pos, val) in es {
                    acc += val as i128 * d[pos] as i128;
                }
                s[k] = acc;
            }
        }
        s
    }

    /// `M x` over `Z` for an integer vector.
    fn apply_matrix_big(&self, x: &[BigInt]) -> Vec<BigInt> {
        let mut s = vec![BigInt::zero(); self.r];
        for (k, es) in self.entries.iter().enumerate() {
            if self.kernel {
                if x[k].is_zero() {
                    continue;
                }
                for &(pos, val) in es {
                    s[pos] += &x[k] * val;
                }
            } else {
                for &(pos, val) in es {
                    if !x[pos].is_zero() {
                        s[k] += &x[pos] * val;
                    }
                }
            }
        }
        s
    }

    /// Newton iteration: `x` (in `[0, p^h)`, solving the square system
    /// modulo `p^h`) is extended to a solution in `[0, p^k)`; `pow[j] = p^j`.
    ///
    /// The normalised residual `t = (v - M x) / p^h` is kept exact and only
    /// modulo the digits still needed.  Each step takes `d = M^{-1} (t mod p)`
    /// modulo `p`, appends it to `x`, and replaces `t` by `(t - M d) / p`.
    fn lift(&self, v: &[BigInt], x: &mut [BigInt], h: usize, k: usize, p: u32, pow: &[BigInt]) {
        let r = self.r;
        let big = self.apply_matrix_big(x);
        let mut t: Vec<BigInt> = Vec::with_capacity(r);
        for j in 0..r {
            let mut tj = (&v[j] - &big[j]) / &pow[h];
            let m = &pow[k - h];
            if !m.is_one() {
                tj %= m;
                if tj.is_negative() {
                    tj += m;
                }
            }
            t.push(tj);
        }
        for step in 0..k - h {
            let gv: Vec<u64> = t
                .iter()
                .map(|b| {
                    let lo = b % p;
                    lo.to_u64().unwrap()
                })
                .collect();
            let d = self.apply_inverse(&gv);
            let s = self.apply_matrix(&d);
            let rem = &pow[k - h - step - 1];
            let scale = &pow[h + step];
            for j in 0..r {
                if d[j] != 0 {
                    x[j] += scale * (d[j] as i64);
                }
                let mut tj = (&t[j] - BigInt::from(s[j])) / p;
                if !rem.is_one() {
                    while tj.is_negative() {
                        tj += rem;
                    }
                    while tj >= *rem {
                        tj -= rem;
                    }
                }
                t[j] = tj;
            }
        }
    }
}

/// Decide `A x = rhs` over `Q` with one recorded elimination over `F_p` and a
/// p-adic lift.
///
/// The first equation that reduces to a dependent one with nonzero residual
/// gives the square system `sum_k y_k A[j_k, c] = -A[i, c]` over the pivot
/// columns `c` and pivot equations `j_k`; when there is none, the square
/// system is `sum_c A[j_k, c] x_c = rhs_k`.  Its solution in `Z_p^r` is
/// computed in stages of `PADIC_STAGES` digits, each stage reconstructing
/// the rational vector and verifying it exactly over `Z` on every equation:
/// a verified left-kernel row with nonzero right-hand side proves
/// inconsistency (`Some(false)`), a verified solution proves consistency
/// (`Some(true)`).  `None` when the elimination exceeds `elim_budget`, the
/// rank exceeds `PADIC_MAX_RANK`, no stage reconstructs the vector, or the
/// reconstructed vector fails the exact check (a prime at which the rank
/// drops).
pub fn q_padic_decide(
    rows: &[Vec<(usize, i64)>],
    rhs: &[i64],
    n_cols: usize,
    p: u64,
    elim_budget: u64,
) -> Option<bool> {
    let mut el = RecElim::new(Fp::new(p), n_cols).with_budget(elim_budget);
    let mut kernel_row: Option<usize> = None;
    for (i, (row, &b)) in rows.iter().zip(rhs).enumerate() {
        if let ResStep::Dependent { residual, .. } = el.reduce(i, row, b) {
            if el.aborted {
                return None;
            }
            if residual != 0 {
                kernel_row = Some(i);
                break;
            }
        }
    }
    if el.aborted {
        return None;
    }
    let sys = PadicSystem::build(&el, rows, kernel_row.is_some())?;
    let r = sys.r;
    let k_max = PADIC_STAGES[PADIC_STAGES.len() - 1];
    let mut pow: Vec<BigInt> = Vec::with_capacity(k_max + 1);
    pow.push(BigInt::one());
    for _ in 0..k_max {
        pow.push(&pow[pow.len() - 1] * (p as i64));
    }
    // right-hand side of the square system
    let v: Vec<BigInt> = match kernel_row {
        Some(i) => {
            let mut v = vec![BigInt::zero(); r];
            for &(c, val) in &rows[i] {
                let pos = sys.col_pos[c];
                if pos != usize::MAX {
                    v[pos] -= val;
                }
            }
            v
        }
        None => sys.prow.iter().map(|&j| BigInt::from(rhs[j])).collect(),
    };
    let mut x = vec![BigInt::zero(); r];
    let mut h = 0usize;
    for &k in &PADIC_STAGES {
        sys.lift(&v, &mut x, h, k, p as u32, &pow);
        h = k;
        let Some((weights, common)) = reconstruct_integer_vector(&x, &pow[k]) else {
            continue;
        };
        return match kernel_row {
            // the witness has coefficient one at its own equation
            Some(i) => {
                let mut support = sys.prow.clone();
                let mut w = weights;
                support.push(i);
                w.push(common);
                row_witness_holds(rows, rhs, &support, &w).then_some(false)
            }
            None => row_solution_holds(rows, rhs, &sys.pcol, &weights, &common).then_some(true),
        };
    }
    None
}

/// Certify inconsistency over `Q` with a single lifted left-kernel vector `y`
/// of the distinct equations with `y . rhs != 0`.  This needs the tracked
/// elimination of the rows only up to the first useful dependency, so it is
/// the cheap certificate when there are many more unknowns than equations.
/// The primes are tried from number `first` on, among the first twelve (the
/// height a dozen primes can reach); taller witnesses are left to the p-adic
/// lift.
pub fn q_row_inconsistency_witness(
    rows: &[Vec<(usize, i64)>],
    rhs: &[i64],
    n_cols: usize,
    budget: u64,
    first: usize,
) -> bool {
    let primes = &lift_prime_list()[..12];
    let mut used: Vec<u64> = Vec::new();
    let mut found: Vec<(usize, SparseU)> = Vec::new();
    for &p in primes.iter().skip(first) {
        match first_inconsistent_dependency(
            rows,
            rhs,
            n_cols,
            p,
            budget,
            found.first().map(|f| f.0),
        ) {
            DepSearch::Found(i, w) => {
                used.push(p);
                found.push((i, w));
            }
            // consistent modulo a 30-bit prime: no certificate can come from
            // this method, and over budget once means over budget always
            DepSearch::Consistent | DepSearch::GiveUp => return false,
        }
        if verify_row_witness(rows, rhs, &used, &found) {
            return true;
        }
    }
    false
}

/// How the verdict over `Q` was reached.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QCert {
    /// not decided over `Q`
    None,
    /// identical equations with different right-hand sides (or `0 = rhs != 0`)
    Z,
    /// full row rank over some `F_p`
    FullRowRank,
    /// `rank_Q` exact by lifted column dependencies; rhs independent of the columns
    ColumnLiftInconsistent,
    /// a rational solution was reconstructed and verified over `Z`
    SolutionLift,
    /// one lifted left-kernel witness with nonzero rhs, verified over `Z`
    RowWitness,
    /// exact fraction-free elimination over `Q`
    Bareiss,
    /// p-adic lift of one left-kernel row with nonzero rhs, verified over `Z`
    PadicWitness,
    /// p-adic lift of a rational solution, verified over `Z`
    PadicSolution,
}

impl QCert {
    pub fn tag(self) -> char {
        match self {
            QCert::None => '-',
            QCert::Z => 'Z',
            QCert::FullRowRank => 'f',
            QCert::ColumnLiftInconsistent => 'c',
            QCert::SolutionLift => 's',
            QCert::RowWitness => 'w',
            QCert::Bareiss => 'B',
            QCert::PadicWitness => 'p',
            QCert::PadicSolution => 'q',
        }
    }
}

/// A sparse integer linear system `A x = rhs` (rows have distinct sorted columns).
#[derive(Clone, Debug, Default)]
pub struct LinearSystem {
    pub n_cols: usize,
    pub rows: Vec<Vec<(usize, i64)>>,
    pub rhs: Vec<i64>,
    pub nz_rhs: usize,
}

#[derive(Clone, Debug)]
pub struct SystemResult {
    pub n_eq: usize,
    pub n_distinct: usize,
    pub n_var: usize,
    pub nz_rhs: usize,
    /// `(p, rank A, rank [A|rhs], consistent over F_p)`
    pub fp: Vec<(u64, usize, usize, bool)>,
    /// over `Q`: `(rank A, exact?)`; when not exact only `rank_Q >= rank` is proved
    pub q_rank: Option<(usize, bool)>,
    /// consistency over `Q`; `None` = undetermined
    pub q_ok: Option<bool>,
    /// inconsistency certified over `Z` (identical equations with different rhs, or `0 = rhs != 0`)
    pub z_cert: bool,
    /// how the verdict over `Q` was reached
    pub q_cert: QCert,
    pub q_ops: u64,
    pub fp_ops: u64,
    /// 0 = decided over `Q`, 1 = overflow, 2 = budget, 3 = inexact division,
    /// 4 = no method decided it
    pub q_abort: u8,
}

fn row_hash(entries: &[(usize, i64)]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for &(c, v) in entries {
        c.hash(&mut h);
        v.hash(&mut h);
    }
    h.finish()
}

/// Solve exactly over each prime and (budgeted) over `Q`, merging identical
/// equations first.
///
/// * Over `F_p` the answer is that of the full system: identical equations
///   must have right-hand sides that agree modulo `p`.
/// * Identical equations with right-hand sides that differ over `Z` give a
///   characteristic-free certificate of inconsistency (`Z`).
/// * Otherwise `Q` is decided by a lifted certificate (see `q_column_lift`,
///   `q_row_inconsistency_witness`) or by fraction-free elimination, each
///   within `q_budget` work units; a row that stays undecided is reported
///   with `rank_Q >= max_p rank` and verdict `?`, never as feasible or
///   infeasible.
pub fn solve_system(sys: &LinearSystem, primes: &[u64], q_budget: u64) -> SystemResult {
    let n = sys.rows.len();
    let mut bucket: HashMap<u64, Vec<usize>> = HashMap::new();
    let mut merged_rows: Vec<Vec<(usize, i64)>> = Vec::new();
    let mut merged_rhs: Vec<i64> = Vec::new();
    // further right-hand sides seen with the same left-hand side
    let mut other_rhs: Vec<Vec<i64>> = Vec::new();
    let mut z_cert = false;
    for (row_i, rhs_i) in sys.rows.iter().zip(&sys.rhs) {
        let h = row_hash(row_i);
        let list = bucket.entry(h).or_default();
        let mut found = None;
        for &j in list.iter() {
            if merged_rows[j] == *row_i {
                found = Some(j);
                break;
            }
        }
        match found {
            Some(j) => {
                if merged_rhs[j] != *rhs_i {
                    z_cert = true;
                    if !other_rhs[j].contains(rhs_i) {
                        other_rhs[j].push(*rhs_i);
                    }
                }
            }
            None => {
                let j = merged_rows.len();
                merged_rows.push(row_i.clone());
                merged_rhs.push(*rhs_i);
                other_rhs.push(Vec::new());
                list.push(j);
            }
        }
    }
    // drop zero equations (they only matter through their rhs)
    let mut keep: Vec<usize> = Vec::new();
    for (j, r) in merged_rows.iter().enumerate() {
        if !r.is_empty() {
            keep.push(j);
        } else if merged_rhs[j] != 0 {
            z_cert = true;
        }
    }
    let m = keep.len();
    let mut cols: Vec<Vec<(usize, i64)>> = vec![Vec::new(); sys.n_cols];
    for (r, &j) in keep.iter().enumerate() {
        for &(c, v) in &merged_rows[j] {
            cols[c].push((r, v));
        }
    }
    let n_var = cols.iter().filter(|c| !c.is_empty()).count();
    let rhs_row: Vec<(usize, i64)> = keep
        .iter()
        .enumerate()
        .map(|(r, &j)| (r, merged_rhs[j]))
        .collect();
    let keep_rows: Vec<Vec<(usize, i64)>> = keep.iter().map(|&j| merged_rows[j].clone()).collect();
    let keep_rhs: Vec<i64> = keep.iter().map(|&j| merged_rhs[j]).collect();

    let mut fp_res = Vec::new();
    let mut fp_ops = 0u64;
    // work of the most expensive prime, tracking included: the price of a lift
    let mut max_work = 0u64;
    for &p in primes {
        let fp = Fp::new(p);
        let out = eliminate_cols(&cols, &rhs_row, m, p, false);
        fp_ops += out.ops;
        max_work = max_work.max(out.ops + out.track_ops);
        // identical equations whose right-hand sides disagree modulo p
        let conflict = (0..merged_rows.len()).any(|j| {
            if merged_rows[j].is_empty() {
                fp.red(merged_rhs[j]) != 0 || other_rhs[j].iter().any(|&v| fp.red(v) != 0)
            } else {
                let r0 = fp.red(merged_rhs[j]);
                other_rhs[j].iter().any(|&v| fp.red(v) != r0)
            }
        });
        let inc = out.inconsistent || conflict;
        fp_res.push((p, out.rank, out.rank + usize::from(inc), !inc));
    }

    // Q
    let max_p_rank = fp_res.iter().map(|x| x.1).max().unwrap_or(0);
    let mut q_rank: Option<(usize, bool)> = None;
    let mut q_ok: Option<bool> = None;
    let mut cert = QCert::None;
    let mut q_ops = 0u64;
    let mut q_abort = 0u8;
    if z_cert {
        q_ok = Some(false);
        cert = QCert::Z;
    }
    if fp_res.iter().any(|&(_, r, _, _)| r == m) {
        // full row rank over some F_p implies full row rank over Q
        q_rank = Some((m, true));
        if q_ok.is_none() {
            q_ok = Some(true);
        }
        if cert == QCert::None {
            cert = QCert::FullRowRank;
        }
    }
    // exact verdicts for the rank-deficient systems
    let consistent_at_largest = fp_res.last().is_some_and(|x| x.3);
    if q_ok.is_none() {
        if consistent_at_largest {
            // modulo the largest table prime the system is consistent: a
            // rational solution, if one exists, is the certificate to look for
            match q_solution_lift(&keep_rows, &keep_rhs, sys.n_cols, q_budget) {
                SolutionLift::Verified => {
                    q_ok = Some(true);
                    cert = QCert::SolutionLift;
                }
                SolutionLift::InconsistentMod(k) => {
                    if q_row_inconsistency_witness(&keep_rows, &keep_rhs, sys.n_cols, q_budget, k) {
                        q_ok = Some(false);
                        cert = QCert::RowWitness;
                    }
                }
                SolutionLift::Failed => {
                    if q_row_inconsistency_witness(&keep_rows, &keep_rhs, sys.n_cols, q_budget, 0) {
                        q_ok = Some(false);
                        cert = QCert::RowWitness;
                    }
                }
            }
        } else if q_row_inconsistency_witness(&keep_rows, &keep_rhs, sys.n_cols, q_budget, 0) {
            q_ok = Some(false);
            cert = QCert::RowWitness;
        }
    }
    // the exact rank over Q, by lifting every column dependency, when affordable
    if q_rank.is_none() && max_work <= q_budget {
        match q_column_lift(&cols, &rhs_row, m, q_budget) {
            Some(lift) => {
                q_rank = Some((lift.rank, true));
                if q_ok.is_none() {
                    match lift.ok {
                        Some(false) => {
                            q_ok = Some(false);
                            cert = QCert::ColumnLiftInconsistent;
                        }
                        Some(true) => {
                            q_ok = Some(true);
                            cert = QCert::SolutionLift;
                        }
                        None => {}
                    }
                }
            }
            None => q_abort = 2,
        }
    } else if q_rank.is_none() {
        q_abort = 2;
    }
    // last resort before the fraction-free elimination: certificates taller
    // than a dozen primes reach, by one recorded elimination and a p-adic
    // lift (at most three lift primes)
    if q_ok.is_none() {
        for &p in lift_prime_list().iter().take(3) {
            if let Some(ok) = q_padic_decide(
                &keep_rows,
                &keep_rhs,
                sys.n_cols,
                p,
                PADIC_ELIM_BUDGET.max(q_budget),
            ) {
                q_ok = Some(ok);
                cert = if ok {
                    QCert::PadicSolution
                } else {
                    QCert::PadicWitness
                };
                break;
            }
        }
    }
    if q_rank.is_none() && (q_ok.is_none() || cert == QCert::Z) {
        let mut q = QElim::new(m, q_budget);
        for c in cols.iter() {
            q.reduce(c, 0);
            if q.aborted {
                break;
            }
        }
        if !q.aborted {
            let rank = q.rank();
            q.reduce(&rhs_row, 0);
            if !q.aborted {
                q_rank = Some((rank, true));
                if q_ok.is_none() {
                    q_ok = Some(!q.inconsistent);
                    cert = QCert::Bareiss;
                }
            }
        }
        q_ops = q.ops;
        if q.aborted && q_abort == 0 {
            q_abort = q.abort_reason;
        }
    }
    if q_rank.is_none() {
        // rank_Q >= rank_Fp for every prime
        q_rank = Some((max_p_rank, false));
    }
    if q_ok.is_none() && q_abort == 0 {
        q_abort = 4;
    }
    SystemResult {
        n_eq: n,
        n_distinct: merged_rows.len(),
        n_var,
        nz_rhs: sys.nz_rhs,
        fp: fp_res,
        q_rank,
        q_ok,
        z_cert,
        q_cert: cert,
        q_ops,
        fp_ops,
        q_abort,
    }
}

// ---------------------------------------------------------------------------
// Test A: w-agnostic short-box weight families
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeightFamily {
    /// `W(j_1..j_4, s_1..s_4)`: per-axis identity is the carry shift `s_i`.
    AsymmetricTriangularCarry,
    /// `W((k_1, nu_1), ..., (k_4, nu_4))`: per-axis identity is the residue `k_i`.
    AsymmetricKandNu,
    /// `W((k_i, nu_i, l_i mod 2, sgn l_i))`.
    AsymmetricKandNuParitySign,
    /// `sum_i phi_i(l_i, k_i, nu_i)`.
    AdditiveOneBodyFullTriple,
    /// `Phi_12((l,k,nu)_1,(l,k,nu)_2) + Phi_34((l,k,nu)_3,(l,k,nu)_4)`.
    PairwiseTwoBodyFullTriple,
}

impl WeightFamily {
    pub fn is_product(&self) -> bool {
        matches!(
            self,
            WeightFamily::AsymmetricTriangularCarry
                | WeightFamily::AsymmetricKandNu
                | WeightFamily::AsymmetricKandNuParitySign
        )
    }
    pub fn short_name(&self) -> &'static str {
        match self {
            WeightFamily::AsymmetricTriangularCarry => "Asym(j1..4,s1..4)",
            WeightFamily::AsymmetricKandNu => "Asym(k1..4,nu1..4)",
            WeightFamily::AsymmetricKandNuParitySign => "Asym(k,nu,l%2,sgn(l))",
            WeightFamily::AdditiveOneBodyFullTriple => "Add1Body(l,k,nu)",
            WeightFamily::PairwiseTwoBodyFullTriple => "Pair2Body(l,k,nu)",
        }
    }
}

fn pack_l_par_sign(l: i64) -> i64 {
    let par = l.rem_euclid(2);
    let sgn = if l < 0 {
        0
    } else if l == 0 {
        1
    } else {
        2
    };
    par * 3 + sgn
}

/// Per-axis short-box data: for every grid value `v` (index `vi`) and shift
/// `s in [-c, c]` (index `si = s + c`) the pair `(l, k)` and `a = T_l - T_{k+1}`.
struct AxisTable {
    c: i64,
    grid: Vec<i64>,
    lka: Vec<Vec<(i64, i64, i64)>>,
    min_a: i64,
}

impl AxisTable {
    fn new(b: i64, c: i64, grid: &[i64]) -> Self {
        let mut lka = Vec::new();
        let mut min_a = i64::MAX;
        for &v in grid {
            let mut row = Vec::new();
            for s in -c..=c {
                let (l, k) = decompose_shifted(v, b, s);
                let a = tri(l) - tri(k + 1);
                min_a = min_a.min(a);
                row.push((l, k, a));
            }
            lka.push(row);
        }
        Self {
            c,
            grid: grid.to_vec(),
            lka,
            min_a,
        }
    }
    /// Family-dependent per-axis identity of grid value `vi` at shift index `si`.
    fn zeta(&self, fam: WeightFamily, vi: usize, si: usize) -> i64 {
        let (l, k, _) = self.lka[vi][si];
        match fam {
            WeightFamily::AsymmetricTriangularCarry => si as i64 - self.c,
            WeightFamily::AsymmetricKandNu => k,
            WeightFamily::AsymmetricKandNuParitySign => k * 8 + pack_l_par_sign(l),
            _ => unreachable!("not a product family"),
        }
    }
}

fn conv(a: &[i64], b: &[i64]) -> Vec<i64> {
    let mut out = vec![0i64; a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        if x == 0 {
            continue;
        }
        for (j, &y) in b.iter().enumerate() {
            if y != 0 {
                out[i + j] += x * y;
            }
        }
    }
    out
}

/// Build the (column-merged, hence small but equivalent) linear system of a
/// product family.
///
/// Every unknown `kappa` of a product family has a 0/1 column supported on
/// the equations `(w, E)` with `E = A(w, s(w, kappa)) + R`, `R = sum_i T_{j_i}`.
/// Two unknowns with equal per-axis identities `zeta_i` and equal `R` have
/// identical columns, so unknowns are merged into classes `(zeta_1..zeta_4, R)`.
/// Any `R` in `[0, K - 4*min_a]` occurs, and only such `R` can meet an
/// equation `E <= K` (because `A >= 4*min_a`).
fn build_product_system(
    tab: &AxisTable,
    fam: WeightFamily,
    k_max: i64,
    neg_e: bool,
    polys: &BTreeMap<i64, Vec<i64>>,
) -> LinearSystem {
    let g = tab.grid.len();
    let n_shift = (2 * tab.c + 1) as usize;
    let min_a = tab.min_a;
    let e_min = if neg_e { 4 * min_a } else { 0 };
    let n_e = (k_max - e_min + 1).max(0) as usize;
    let max_r = k_max - 4 * min_a;
    let width = (max_r + 1).max(0) as usize;

    let zeta_of: Vec<Vec<i64>> = (0..g)
        .map(|vi| (0..n_shift).map(|si| tab.zeta(fam, vi, si)).collect())
        .collect();
    // union-find over grid values sharing an identity
    let mut parent: Vec<usize> = (0..g).collect();
    fn find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    let mut first_seen: HashMap<i64, usize> = HashMap::new();
    for (vi, zs) in zeta_of.iter().enumerate() {
        for &z in zs {
            match first_seen.get(&z) {
                Some(&u) => {
                    let (ru, rv) = (find(&mut parent, u), find(&mut parent, vi));
                    if ru != rv {
                        parent[ru] = rv;
                    }
                }
                None => {
                    first_seen.insert(z, vi);
                }
            }
        }
    }
    let mut comp_of: Vec<usize> = vec![usize::MAX; g];
    let mut comps: Vec<Vec<usize>> = Vec::new();
    for vi in 0..g {
        let r = find(&mut parent, vi);
        if comp_of[r] == usize::MAX {
            comp_of[r] = comps.len();
            comps.push(Vec::new());
        }
        comps[comp_of[r]].push(vi);
    }
    for vi in 0..g {
        comp_of[vi] = comp_of[find(&mut parent, vi)];
    }
    let ncomp = comps.len();
    // sorted identity sets per component and per value options `(pos in Z, shift index)`
    let zsets: Vec<Vec<i64>> = comps
        .iter()
        .map(|vs| {
            let mut z: Vec<i64> = vs
                .iter()
                .flat_map(|&vi| zeta_of[vi].iter().copied())
                .collect();
            z.sort_unstable();
            z.dedup();
            z
        })
        .collect();
    let opts: Vec<Vec<(usize, usize)>> = (0..g)
        .map(|vi| {
            (0..n_shift)
                .map(|si| {
                    let z = zeta_of[vi][si];
                    let pos = zsets[comp_of[vi]].binary_search(&z).unwrap();
                    (pos, si)
                })
                .collect()
        })
        .collect();

    let mut sys = LinearSystem::default();
    let mut col_base = 0usize;
    // every unknown of the family, also those whose column turns out to be zero
    let mut total_cols = 0usize;
    for c0 in 0..ncomp {
        for c1 in 0..ncomp {
            for c2 in 0..ncomp {
                for c3 in 0..ncomp {
                    total_cols += zsets[c0].len()
                        * zsets[c1].len()
                        * zsets[c2].len()
                        * zsets[c3].len()
                        * width;
                }
            }
        }
    }
    // `stamp[col] == id` while the columns of the equation set `id` are collected
    let mut stamp = vec![0u32; total_cols];
    let mut stamp_id = 0u32;
    for c0 in 0..ncomp {
        for c1 in 0..ncomp {
            for c2 in 0..ncomp {
                for c3 in 0..ncomp {
                    let cc = [c0, c1, c2, c3];
                    let nz: Vec<usize> = cc.iter().map(|&c| zsets[c].len()).collect();
                    sys.n_cols += nz[0] * nz[1] * nz[2] * nz[3] * width;
                    for &v0 in &comps[c0] {
                        for &v1 in &comps[c1] {
                            for &v2 in &comps[c2] {
                                for &v3 in &comps[c3] {
                                    let w =
                                        [tab.grid[v0], tab.grid[v1], tab.grid[v2], tab.grid[v3]];
                                    let target = target_product_4(polys, w, k_max as usize);
                                    let mut rows_e: Vec<Vec<usize>> = vec![Vec::new(); n_e];
                                    if max_r >= 0 {
                                        stamp_id += 1;
                                        for &(p0, s0) in &opts[v0] {
                                            let a0 = tab.lka[v0][s0].2;
                                            for &(p1, s1) in &opts[v1] {
                                                let a1 = a0 + tab.lka[v1][s1].2;
                                                for &(p2, s2) in &opts[v2] {
                                                    let a2 = a1 + tab.lka[v2][s2].2;
                                                    for &(p3, s3) in &opts[v3] {
                                                        let a = a2 + tab.lka[v3][s3].2;
                                                        let idx = ((p0 * nz[1] + p1) * nz[2] + p2)
                                                            * nz[3]
                                                            + p3;
                                                        let base = col_base + idx * width;
                                                        let e_lo = e_min.max(a);
                                                        let e_hi = k_max.min(a + max_r);
                                                        for e in e_lo..=e_hi {
                                                            // an unknown is met once per
                                                            // equation, whatever the number
                                                            // of short-box triples behind it
                                                            let col = base + (e - a) as usize;
                                                            if stamp[col] != stamp_id {
                                                                stamp[col] = stamp_id;
                                                                rows_e[(e - e_min) as usize]
                                                                    .push(col);
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    for (ei, r) in rows_e.iter_mut().enumerate() {
                                        let e = e_min + ei as i64;
                                        let rhs = if e >= 0 { target[e as usize] } else { 0 };
                                        if r.is_empty() && rhs == 0 {
                                            continue;
                                        }
                                        r.sort_unstable();
                                        let entries: Vec<(usize, i64)> =
                                            r.iter().map(|&c| (c, 1)).collect();
                                        sys.rows.push(entries);
                                        sys.rhs.push(rhs);
                                        if rhs != 0 {
                                            sys.nz_rhs += 1;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    col_base = sys.n_cols;
                }
            }
        }
    }
    sys
}

/// Build the column-merged system of the additive 1-body or pairwise 2-body family.
///
/// A 1-body unknown `(i, l, k, nu)` has a column supported on the equations
/// with `w_i = b*l + k`, with entries the number `N_{-i}` of short-box triples
/// of the other three axes of energy `E - e`; unknowns with equal
/// `(i, w_i, e)` therefore have identical columns and are merged.  Likewise a
/// 2-body unknown is merged by `(pair, (w_a, w_b), e_a + e_b)`.
fn build_additive_system(
    tab: &AxisTable,
    pair2: bool,
    k_max: i64,
    neg_e: bool,
    polys: &BTreeMap<i64, Vec<i64>>,
) -> LinearSystem {
    let g = tab.grid.len();
    let min_a = tab.min_a;
    let e_min = if neg_e { 4 * min_a } else { 0 };
    let n_e = (k_max - e_min + 1).max(0) as usize;
    let e_hi = k_max - 3 * min_a; // per-axis energy bound of the original probe
    let max_r = k_max - 4 * min_a;
    let len = (e_hi - min_a + 1).max(0) as usize;
    let mut sys = LinearSystem::default();
    if len == 0 || n_e == 0 {
        return sys;
    }
    let mut mult = vec![vec![0i64; len]; g];
    let j_lim = 2 + isqrt_i64((2 * max_r + 1).max(0));
    for (mv, lka) in mult.iter_mut().zip(&tab.lka) {
        for &(_, _, a) in lka {
            for j in -j_lim..=j_lim {
                let tj = tri(j);
                let e = a + tj;
                if tj <= max_r && (min_a..=e_hi).contains(&e) {
                    mv[(e - min_a) as usize] += 1;
                }
            }
        }
    }
    let at = |prof: &[i64], lo: i64, x: i64| -> i64 {
        if x < lo || x - lo >= prof.len() as i64 {
            0
        } else {
            prof[(x - lo) as usize]
        }
    };
    let lo3 = 3 * min_a;
    let lo2 = 2 * min_a;
    let plen = 2 * len - 1;
    let mut tri3: HashMap<[usize; 3], Vec<i64>> = HashMap::new();
    let mut cv2: HashMap<(usize, usize), Vec<i64>> = HashMap::new();
    if pair2 {
        for i0 in 0..g {
            for i1 in 0..g {
                cv2.insert((i0, i1), conv(&mult[i0], &mult[i1]));
            }
        }
    } else {
        for i0 in 0..g {
            for i1 in 0..g {
                for i2 in 0..g {
                    let mut key = [i0, i1, i2];
                    key.sort_unstable();
                    tri3.entry(key).or_insert_with(|| {
                        let c2 = conv(&mult[key[0]], &mult[key[1]]);
                        conv(&c2, &mult[key[2]])
                    });
                }
            }
        }
    }
    for i0 in 0..g {
        for i1 in 0..g {
            for i2 in 0..g {
                for i3 in 0..g {
                    let vv = [i0, i1, i2, i3];
                    let w = [tab.grid[i0], tab.grid[i1], tab.grid[i2], tab.grid[i3]];
                    let target = target_product_4(polys, w, k_max as usize);
                    for ei in 0..n_e {
                        let e = e_min + ei as i64;
                        let rhs = if e >= 0 { target[e as usize] } else { 0 };
                        let mut entries: Vec<(usize, i64)> = Vec::new();
                        if pair2 {
                            sys.n_cols = 2 * g * g * plen;
                            for (blk, (ia, ib), other) in
                                [(0usize, (i0, i1), (i2, i3)), (1, (i2, i3), (i0, i1))]
                            {
                                let pb = &cv2[&(ia, ib)];
                                let pa = &cv2[&other];
                                for (ep, &m) in pb.iter().enumerate() {
                                    if m == 0 {
                                        continue;
                                    }
                                    let n = at(pa, lo2, e - (lo2 + ep as i64));
                                    if n != 0 {
                                        entries.push(((blk * g * g + ia * g + ib) * plen + ep, n));
                                    }
                                }
                            }
                        } else {
                            sys.n_cols = 4 * g * len;
                            for (i, &vi) in vv.iter().enumerate() {
                                let mut key: Vec<usize> = vv
                                    .iter()
                                    .enumerate()
                                    .filter(|&(k, _)| k != i)
                                    .map(|(_, &x)| x)
                                    .collect();
                                key.sort_unstable();
                                let key = [key[0], key[1], key[2]];
                                let prof = &tri3[&key];
                                for (ee, &m) in mult[vi].iter().enumerate() {
                                    if m == 0 {
                                        continue;
                                    }
                                    let n = at(prof, lo3, e - (min_a + ee as i64));
                                    if n != 0 {
                                        entries.push(((i * g + vi) * len + ee, n));
                                    }
                                }
                            }
                        }
                        if entries.is_empty() && rhs == 0 {
                            continue;
                        }
                        entries.sort_unstable_by_key(|x| x.0);
                        sys.rows.push(entries);
                        sys.rhs.push(rhs);
                        if rhs != 0 {
                            sys.nz_rhs += 1;
                        }
                    }
                }
            }
        }
    }
    sys
}

#[derive(Clone, Debug)]
pub struct TestARecord {
    pub b: i64,
    pub k_max: i64,
    pub c_halfwidth: i64,
    pub grid_label: String,
    pub family: WeightFamily,
    pub include_negative_e: bool,
    pub res: SystemResult,
    pub ms: u128,
}

/// One Test A cell.
#[derive(Clone, Debug)]
pub struct TestASpec {
    pub b: i64,
    pub k_max: i64,
    pub c_halfwidth: i64,
    pub grid: Vec<i64>,
    pub grid_label: &'static str,
    pub family: WeightFamily,
    pub neg_e: bool,
}

/// Test A driver: build the merged system of `family` on `grid^4` for box
/// half-width `c_halfwidth` and truncation `k_max`, then solve it exactly.
pub fn run_test_a(spec: &TestASpec, primes: &[u64], q_budget: u64) -> TestARecord {
    let t0 = std::time::Instant::now();
    let TestASpec {
        b,
        k_max,
        c_halfwidth,
        grid,
        grid_label,
        family,
        neg_e,
    } = spec;
    let polys = single_quotient_polys(*b, *k_max);
    let tab = AxisTable::new(*b, *c_halfwidth, grid);
    let sys = if family.is_product() {
        build_product_system(&tab, *family, *k_max, *neg_e, &polys)
    } else {
        build_additive_system(
            &tab,
            *family == WeightFamily::PairwiseTwoBodyFullTriple,
            *k_max,
            *neg_e,
            &polys,
        )
    };
    let res = solve_system(&sys, primes, q_budget);
    TestARecord {
        b: *b,
        k_max: *k_max,
        c_halfwidth: *c_halfwidth,
        grid_label: grid_label.to_string(),
        family: *family,
        include_negative_e: *neg_e,
        res,
        ms: t0.elapsed().as_millis(),
    }
}

pub const TEST_A_HEADER: &str = "b   K   c   grid        negE  family                   n_eq   n_cls  nz_rhs  n_var   F_2(rk/aug/ok)  F_3(rk/aug/ok)  F_5(rk/aug/ok)  F_1000003      Q(rk/ok)   Qc  work(M)  ms";

pub fn format_test_a(rec: &TestARecord) -> String {
    let fp = |idx: usize| -> String {
        let (_, rka, rkb, ok) = rec.res.fp[idx];
        format!("{}/{} {}", rka, rkb, if ok { "YES" } else { "NO " })
    };
    let rank = match rec.res.q_rank {
        Some((r, true)) => r.to_string(),
        Some((r, false)) => format!("\u{2265}{r}"),
        None => "?".to_string(),
    };
    let ok = match rec.res.q_ok {
        Some(true) => "YES",
        Some(false) => "NO",
        None => "?",
    };
    format!(
        "{:<3} {:<3} {:<3} {:<11} {:<5} {:<24} {:<6} {:<6} {:<6}  {:<6} {:<15} {:<15} {:<15} {:<14} {:<11} {:<3} {:<8} {}",
        rec.b,
        rec.k_max,
        rec.c_halfwidth,
        rec.grid_label,
        rec.include_negative_e,
        rec.family.short_name(),
        rec.res.n_eq,
        rec.res.n_distinct,
        rec.res.nz_rhs,
        rec.res.n_var,
        fp(0),
        fp(1),
        fp(2),
        fp(3),
        format!("{rank}/{ok}"),
        rec.res.q_cert.tag(),
        format!("{:.1}", (rec.res.fp_ops + rec.res.q_ops) as f64 / 1e6),
        rec.ms
    )
}

/// Number of worker threads of one thread pool.
pub fn worker_threads() -> usize {
    (std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(8)
        / 2)
    .max(1)
}

/// Permits for running jobs, shared by every test of this file: the test
/// harness may run the tests concurrently and each builds its own pool, so
/// at most `worker_threads()` jobs of this file run at any time.
fn job_permits() -> &'static (std::sync::Mutex<usize>, std::sync::Condvar) {
    static PERMITS: std::sync::OnceLock<(std::sync::Mutex<usize>, std::sync::Condvar)> =
        std::sync::OnceLock::new();
    PERMITS.get_or_init(|| {
        (
            std::sync::Mutex::new(worker_threads()),
            std::sync::Condvar::new(),
        )
    })
}

/// One permit, released on drop.
struct Permit;

impl Permit {
    fn acquire() -> Permit {
        let (free, cv) = job_permits();
        let mut n = free.lock().unwrap();
        while *n == 0 {
            n = cv.wait(n).unwrap();
        }
        *n -= 1;
        Permit
    }
}

impl Drop for Permit {
    fn drop(&mut self) {
        let (free, cv) = job_permits();
        *free.lock().unwrap() += 1;
        cv.notify_one();
    }
}

/// Run independent `(weight, job)` pairs on a thread pool of `n_threads`
/// workers, heaviest weight first; returns the outputs in job order.
pub fn run_jobs_weighted<J: FnOnce() -> String + Send>(
    jobs: Vec<(u64, J)>,
    n_threads: usize,
) -> Vec<String> {
    let n = jobs.len();
    if n == 0 {
        return Vec::new();
    }
    // ascending weight, and the pool is popped from the back: heaviest first
    let mut ordered: Vec<(u64, usize, J)> = jobs
        .into_iter()
        .enumerate()
        .map(|(i, (w, j))| (w, i, j))
        .collect();
    ordered.sort_by_key(|x| x.0);
    let pool = std::sync::Mutex::new(ordered);
    let results = std::sync::Mutex::new(vec![None::<String>; n]);
    let n_threads = n_threads.max(1).min(n);
    std::thread::scope(|scope| {
        for _ in 0..n_threads {
            scope.spawn(|| loop {
                let item = pool.lock().unwrap().pop();
                match item {
                    Some((_, i, j)) => {
                        let _permit = Permit::acquire();
                        let out = j();
                        results.lock().unwrap()[i] = Some(out);
                    }
                    None => break,
                }
            });
        }
    });
    results
        .into_inner()
        .unwrap()
        .into_iter()
        .map(|o| o.unwrap())
        .collect()
}

/// Rough size of a Test A cell, used only to start the heaviest cells first.
pub fn test_a_cell_weight(sp: &TestASpec) -> u64 {
    let g = sp.grid.len() as u64;
    let shifts = (2 * sp.c_halfwidth + 1) as u64;
    let energies = (sp.k_max + 4 * tri(sp.b + sp.c_halfwidth + 1)) as u64;
    g.pow(4) * shifts.pow(4) * energies * energies
}

// ---------------------------------------------------------------------------
// Test B: 2-vs-2 cross-cut matricization rank
// ---------------------------------------------------------------------------

/// Rank over `F_p` of a dense matrix `rows` (entries in `[0, p)`, rows of equal length).
pub fn dense_rank_u64(rows: Vec<Vec<u64>>, p: u64) -> usize {
    let n_rows = rows.len();
    let n_cols = rows.first().map_or(0, |r| r.len());
    if n_rows == 0 || n_cols == 0 {
        return 0;
    }
    let fp = Fp::new(p);
    let mut mat: Vec<u64> = rows.into_iter().flatten().collect();
    let mut pivot_row = 0usize;
    for col in 0..n_cols {
        let sel = (pivot_row..n_rows).find(|&r| mat[r * n_cols + col] != 0);
        let Some(r_piv) = sel else {
            continue;
        };
        if r_piv != pivot_row {
            // exchange the pivot slot with the selected row (which lies after it)
            let (head, tail) = mat.split_at_mut(r_piv * n_cols);
            head[pivot_row * n_cols..(pivot_row + 1) * n_cols].swap_with_slice(&mut tail[..n_cols]);
        }
        let base = pivot_row * n_cols;
        let inv = inv_mod(mat[base + col], p);
        for x in mat[base + col..base + n_cols].iter_mut() {
            *x = fp.mul(*x, inv);
        }
        let (top, bottom) = mat.split_at_mut((pivot_row + 1) * n_cols);
        let prow = &top[base..];
        for r in 0..(n_rows - pivot_row - 1) {
            let f = bottom[r * n_cols + col];
            if f != 0 {
                let row = &mut bottom[r * n_cols..(r + 1) * n_cols];
                for (x, &y) in row[col..].iter_mut().zip(&prow[col..]) {
                    *x = fp.sub(*x, fp.mul(f, y));
                }
            }
        }
        pivot_row += 1;
        if pivot_row == n_rows {
            break;
        }
    }
    pivot_row
}

/// One remainder profile: `a` and the coefficients of `Q_u = t^{-a} F_{w1} F_{w2}` modulo `p`.
type Profile = (i64, Vec<u64>);

/// The profiles of one `a`-value and a row echelon basis of their coefficient
/// vectors (`pivot[c]` is the leading, i.e. smallest, nonzero index of `basis[c]`).
struct AClass {
    a: i64,
    members: Vec<usize>,
    basis: Vec<Vec<u64>>,
    pivot: Vec<usize>,
}

/// Row echelon basis over `F_p` (pivot = leading entry).  The row space of
/// the vectors cut at degree `r` is the image of the truncation, and the basis
/// rows with pivot `<= r`, truncated, are exactly a basis of it.
fn echelon_leading(
    vectors: impl IntoIterator<Item = Vec<u64>>,
    fp: Fp,
) -> (Vec<Vec<u64>>, Vec<usize>) {
    // (pivot, normalized row), pivots in increasing order
    let mut basis: Vec<(usize, Vec<u64>)> = Vec::new();
    for mut v in vectors {
        let mut q = match v.iter().position(|&x| x != 0) {
            Some(q) => q,
            None => continue,
        };
        loop {
            match basis.iter().find(|(p, _)| *p == q) {
                Some((_, row)) => {
                    let f = v[q];
                    for (x, &y) in v.iter_mut().zip(row) {
                        if y != 0 {
                            *x = fp.sub(*x, fp.mul(f, y));
                        }
                    }
                    // `row[q] == 1`, so the leading entry is now zero
                    match v.iter().position(|&x| x != 0) {
                        Some(nq) => q = nq,
                        None => break,
                    }
                }
                None => {
                    let inv = inv_mod(v[q], fp.p);
                    for x in v.iter_mut() {
                        if *x != 0 {
                            *x = fp.mul(*x, inv);
                        }
                    }
                    let pos = basis.partition_point(|(p, _)| *p < q);
                    basis.insert(pos, (q, v));
                    break;
                }
            }
        }
    }
    let (pivot, basis): (Vec<usize>, Vec<Vec<u64>>) = basis.into_iter().unzip();
    (basis, pivot)
}

/// The `a`-classes of the profiles `idx` (sorted by `a`), each with its echelon basis.
fn build_classes(prof: &[Profile], idx: &[usize], fp: Fp) -> Vec<AClass> {
    let mut classes: Vec<AClass> = Vec::new();
    for &u in idx {
        let a = prof[u].0;
        match classes.last_mut() {
            Some(c) if c.a == a => c.members.push(u),
            _ => classes.push(AClass {
                a,
                members: vec![u],
                basis: Vec::new(),
                pivot: Vec::new(),
            }),
        }
    }
    for c in &mut classes {
        let (basis, pivot) = echelon_leading(c.members.iter().map(|&u| prof[u].1.clone()), fp);
        c.basis = basis;
        c.pivot = pivot;
    }
    classes
}

/// Exact rank over `F_p` of the masked `R`-slice
/// `M[u, v] = [t^R](Q_u Q_v) * 1[lo <= a_u + a_v + R <= hi]`, `u, v` ranging
/// over the profiles of `classes`.
///
/// With `U_g` the row space of the coefficient vectors of class `g` cut at
/// degree `R` and `y_v` the reversal of `Q_v` cut at `R`, the rows of class
/// `g` are `x (y_v 1[allowed(g, v)])_v` for `x` in `U_g`.  So `rank M` is the
/// rank of `Phi : bigoplus_g U_g -> F^prof`, and `Phi(u) = 0` exactly when
/// `sum_{g allowed for h} u_g` is orthogonal to every `y_v` of each class
/// `h`.  Grouping by class, `rank M` is the rank of the small matrix
/// `A[(h, j), (g, k)] = <y_{h,j}, b_{g,k}> 1[allowed(g, h)]` over bases
/// `y_{h,j}` of the reversed cut spaces and `b_{g,k}` of the `U_g`.
fn masked_slice_rank(classes: &[AClass], r: i64, lo: i64, hi: i64, fp: Fp) -> usize {
    if r < 0 || classes.is_empty() {
        return 0;
    }
    let dr = (r + 1) as usize;
    // bases of `U_g` cut at degree r (rows with pivot <= r, truncated) and of
    // the reversed cut spaces
    let us: Vec<Vec<Vec<u64>>> = classes
        .iter()
        .map(|c| {
            c.basis
                .iter()
                .zip(&c.pivot)
                .filter(|(_, &p)| p < dr)
                .map(|(b, _)| b[..dr].to_vec())
                .collect()
        })
        .collect();
    let ys: Vec<Vec<Vec<u64>>> = us
        .iter()
        .map(|u| {
            u.iter()
                .map(|b| b.iter().rev().copied().collect())
                .collect()
        })
        .collect();
    // classes `g` allowed to meet class `h`: `lo <= a_g + a_h + R <= hi`
    let bounds = |h: usize| -> (usize, usize) {
        let ah = classes[h].a;
        (
            classes.partition_point(|c| c.a < lo - r - ah),
            classes.partition_point(|c| c.a <= hi - r - ah),
        )
    };
    let Some(g_min) = (0..classes.len())
        .filter(|&h| !ys[h].is_empty())
        .map(|h| bounds(h).0)
        .min()
    else {
        return 0;
    };
    let g_max = (0..classes.len())
        .filter(|&h| !ys[h].is_empty())
        .map(|h| bounds(h).1)
        .max()
        .unwrap_or(0);
    if g_max <= g_min {
        return 0;
    }
    let widths: Vec<usize> = (g_min..g_max).map(|g| us[g].len()).collect();
    let ncols: usize = widths.iter().sum();
    if ncols == 0 {
        return 0;
    }
    let mut offset = vec![0usize; widths.len() + 1];
    for (i, &w) in widths.iter().enumerate() {
        offset[i + 1] = offset[i] + w;
    }
    let mut mat: Vec<Vec<u64>> = Vec::new();
    for (h, yh) in ys.iter().enumerate() {
        if yh.is_empty() {
            continue;
        }
        let (g_lo, g_hi) = bounds(h);
        if g_hi <= g_lo {
            continue;
        }
        for y in yh {
            let mut row = vec![0u64; ncols];
            for g in g_lo..g_hi {
                for (k, b) in us[g].iter().enumerate() {
                    let mut acc = 0u64;
                    for d in 0..dr {
                        if y[d] != 0 && b[d] != 0 {
                            acc = add_mod(fp, acc, fp.mul(y[d], b[d]));
                        }
                    }
                    row[offset[g - g_min] + k] = acc;
                }
            }
            mat.push(row);
        }
    }
    if mat.is_empty() {
        return 0;
    }
    dense_rank_u64(mat, fp.p)
}

/// Bounds standing for "no mask".
const UNBOUNDED: (i64, i64) = (-(1i64 << 60), 1i64 << 60);

#[derive(Clone, Debug)]
pub struct TestBRecord {
    pub b: i64,
    pub k_max: i64,
    pub active_w_count: usize,
    pub pair_count: usize,
    pub n_profiles: usize,
    /// Span rank of `{F_{w1} F_{w2} mod t^{K+1}}` (ceiling `K + 1`).
    pub pair_poly_span_rank: usize,
    /// Rank of the fixed-`E` 2-vs-2 cross-cut matrix `M_K[(w1,w2),(w3,w4)] = [t^K] C_{b,w}(t)`.
    pub slice_e_eq_k_rank: usize,
    /// `max_{0 <= E <= K}` of the fixed-`E` cross-cut rank: `r(b, K)`.
    pub max_fixed_e_slice_rank: usize,
    /// Rank of the joint transfer matrix `[(w1,w2)] x [(w3,w4), E]` with
    /// entries `[t^E] C_{b,w}(t)`, `0 <= E <= K` (rows and columns reduced to
    /// distinct remainder profiles).
    pub joint_rank: usize,
    /// Rank of the `R = 0` slice `[t^{a_u + a_v}] C_{b,w}(t)` (zero when
    /// `a_u + a_v` lies outside `[0, K]`).
    pub slice_r_eq_0_rank: usize,
    /// `(R_best, max_R rank)` of the truncated `R`-slices
    /// `M^{(R)}[u,v] = [t^{a_u + a_v + R}] C_{b,w}(t)`, `R <= K + 4 T_b`.
    pub max_fixed_r_slice_rank: (i64, usize),
    /// `(R_best, max_R rank, size)` of the untruncated `[t^R](Q_u Q_v)` on the
    /// interior `{a_u <= (K - R) / 2}`.
    pub interior_untruncated_max_r_rank: (i64, usize, usize),
    /// `(R_best, max_R rank, size)` of the truncated slices on the zero-residue
    /// fiber `w1 = w2 = 0 (mod b)`; `None` when the fiber is empty.
    pub zero_residue_fiber_max_r_rank: Option<(i64, usize, usize)>,
    pub single_axis_short_box_missing_w: [usize; 3],
    pub ms: u128,
}

/// Number of active `w` failing single-axis exact polynomial recovery on
/// `-c*b <= k < (c+1)*b` (coefficients judged modulo `p`).
pub fn count_single_axis_short_box_deficits(
    b: i64,
    k_max: i64,
    c_halfwidth: i64,
    polys: &BTreeMap<i64, Vec<i64>>,
    p: u64,
) -> usize {
    let fp = Fp::new(p);
    let mut deficits = 0usize;
    for (w, coeff_vec) in polys {
        let mut covered_e = vec![false; (k_max + 1) as usize];
        for s in -c_halfwidth..=c_halfwidth {
            let (l, k) = decompose_shifted(*w, b, s);
            let a_base = tri(l) - tri(k + 1);
            let r_lim = k_max - a_base;
            if r_lim < 0 {
                continue;
            }
            let j_lim = 2 + isqrt_i64(2 * r_lim + 1);
            for j in -j_lim..=j_lim {
                let e = a_base + tri(j);
                if (0..=k_max).contains(&e) {
                    covered_e[e as usize] = true;
                }
            }
        }
        if coeff_vec
            .iter()
            .enumerate()
            .any(|(e_idx, &c_val)| fp.red(c_val) != 0 && !covered_e[e_idx])
        {
            deficits += 1;
        }
    }
    deficits
}

fn basis_dense(el: &FpElim, width: usize) -> Vec<Vec<u64>> {
    el.rows()
        .map(|row| {
            let mut v = vec![0u64; width];
            for &(c, val) in row {
                v[c] = val;
            }
            v
        })
        .collect()
}

#[inline]
fn add_mod(fp: Fp, acc: u64, prod: u64) -> u64 {
    let s = acc + prod;
    if s >= fp.p {
        s - fp.p
    } else {
        s
    }
}

/// Rank of the `rho x rho` matrix `[sum_{d1 + d2 = r} b_i[d1] b_j[d2]]`.
fn bilinear_rank(brows: &[Vec<u64>], r: usize, fp: Fp) -> usize {
    let rho = brows.len();
    if rho == 0 {
        return 0;
    }
    let d = brows[0].len();
    let lo = r.saturating_sub(d - 1);
    let hi = r.min(d - 1);
    let mut mat = vec![vec![0u64; rho]; rho];
    for (i, bi) in brows.iter().enumerate() {
        for (j, bj) in brows.iter().enumerate() {
            let mut acc = 0u64;
            for d1 in lo..=hi {
                if bi[d1] != 0 && bj[r - d1] != 0 {
                    acc = add_mod(fp, acc, fp.mul(bi[d1], bj[r - d1]));
                }
            }
            mat[i][j] = acc;
        }
    }
    dense_rank_u64(mat, fp.p)
}

/// One Test B cell over `F_p`; every column is computed exactly.
pub fn run_test_b_case(b: i64, k_max: i64, p: u64) -> TestBRecord {
    let t0 = std::time::Instant::now();
    let fp = Fp::new(p);
    let polys = single_quotient_polys(b, k_max);
    let active_ws: Vec<i64> = polys.keys().copied().collect();
    let n_w = active_ws.len();
    let km = k_max as usize;
    let a_of = |w: i64| tri(w.div_euclid(b)) - tri(w.rem_euclid(b) + 1);

    // pairs `(w1, w2)` with a nonzero product, their base `a_1 + a_2` and the product
    let mut pair_list: Vec<(i64, i64, i64, Vec<i64>)> = Vec::new();
    for &w1 in &active_ws {
        for &w2 in &active_ws {
            let prod = poly_mul_trunc(&polys[&w1], &polys[&w2], km);
            if prod.iter().any(|&c| c != 0) {
                pair_list.push((w1, w2, a_of(w1) + a_of(w2), prod));
            }
        }
    }
    let n_pairs = pair_list.len();
    let pair_poly_span_rank = dense_rank_fp(
        &pair_list.iter().map(|x| x.3.clone()).collect::<Vec<_>>(),
        km + 1,
        p,
    );

    // fixed-E cross-cut ranks: M_E = P_E J_E P_E^T with P_E the pair products
    // cut at degree E (entries with a_u + a_v > E vanish by the common-energy lemma)
    let mut max_fixed_e_slice_rank = 0usize;
    let mut slice_e_eq_k_rank = 0usize;
    for e in 0..=km {
        let mut el = FpElim::new(fp, e + 1);
        for item in &pair_list {
            let entries: Vec<(usize, i64)> = (0..=e)
                .filter_map(|c| (item.3[c] != 0).then_some((c, item.3[c])))
                .collect();
            el.reduce(&entries, 0);
            if el.rank() == e + 1 {
                break;
            }
        }
        let rk = bilinear_rank(&basis_dense(&el, e + 1), e, fp);
        if e == km {
            slice_e_eq_k_rank = rk;
        }
        max_fixed_e_slice_rank = max_fixed_e_slice_rank.max(rk);
    }

    // remainder profiles `Q_u = t^{-a} F_{w1} F_{w2}`, distinct, sorted by `a`
    let d_max = (k_max + 4 * tri(b + 1)) as usize;
    let mut seen: HashMap<(i64, Vec<i64>), ()> = HashMap::new();
    // `(a, w1, w2, Q)` with integer coefficients
    let mut ints: Vec<(i64, i64, i64, Vec<i64>)> = Vec::new();
    for &(w1, w2, a12, ref prod) in &pair_list {
        let mut q = vec![0i64; d_max + 1];
        for (e, &val) in prod.iter().enumerate() {
            if val != 0 {
                let deg = e as i64 - a12;
                assert!(
                    deg >= 0,
                    "common-energy lemma violated at w=({w1},{w2}), e={e}, a12={a12}"
                );
                q[deg as usize] = val;
            }
        }
        if seen.insert((a12, q.clone()), ()).is_some() {
            continue;
        }
        ints.push((a12, w1, w2, q));
    }
    ints.sort_by(|x, y| (x.0, &x.3).cmp(&(y.0, &y.3)));
    let n_prof = ints.len();
    let prof: Vec<Profile> = ints
        .iter()
        .map(|(a, _, _, q)| (*a, q.iter().map(|&v| fp.red(v)).collect()))
        .collect();

    // joint transfer matrix `[u | (v, E)]`: `[t^E](P_u P_v) = <P_u, y_(v,E)>`,
    // `y_(v,E)[d] = P_v[E - d]`, so its rank is that of `P · (basis of the y's)^T`
    let pmat: Vec<Vec<u64>> = ints
        .iter()
        .map(|(a, _, _, q)| {
            (0..=km)
                .map(|e| {
                    let d = e as i64 - a;
                    if d >= 0 && (d as usize) <= d_max {
                        fp.red(q[d as usize])
                    } else {
                        0
                    }
                })
                .collect()
        })
        .collect();
    let ys: Vec<Vec<u64>> = pmat
        .iter()
        .flat_map(|pv| {
            (0..=km).map(move |e| {
                (0..=km)
                    .map(|d| if d <= e { pv[e - d] } else { 0 })
                    .collect()
            })
        })
        .collect();
    let (ybasis, _) = echelon_leading(ys, fp);
    let dot = |x: &[u64], y: &[u64]| {
        x.iter()
            .zip(y)
            .fold(0u64, |s, (&a, &c)| add_mod(fp, s, fp.mul(a, c)))
    };
    let joint_rank = dense_rank_u64(
        pmat.iter()
            .map(|x| ybasis.iter().map(|y| dot(x, y)).collect())
            .collect(),
        p,
    );

    // R-slices
    let all: Vec<usize> = (0..n_prof).collect();
    let classes = build_classes(&prof, &all, fp);
    let zp: Vec<usize> = (0..n_prof)
        .filter(|&u| ints[u].1.rem_euclid(b) == 0 && ints[u].2.rem_euclid(b) == 0)
        .collect();
    let classes_zp = build_classes(&prof, &zp, fp);
    let r_max = k_max + 4 * tri(b);
    let mut slice_r_eq_0_rank = 0usize;
    let mut best = (0i64, 0usize);
    let mut best_interior = (0i64, 0usize, 0usize);
    let mut best_zp: Option<(i64, usize, usize)> = None;
    for r in 0..=r_max {
        let rk = masked_slice_rank(&classes, r, 0, k_max, fp);
        if r == 0 {
            slice_r_eq_0_rank = rk;
        }
        if rk > best.1 {
            best = (r, rk);
        }
        // the interior is a prefix of the classes, which are sorted by `a`
        let c_cap = classes.partition_point(|c| c.a <= (k_max - r).div_euclid(2));
        let ni: usize = classes[..c_cap].iter().map(|c| c.members.len()).sum();
        if ni > 0 {
            let rk = masked_slice_rank(&classes[..c_cap], r, UNBOUNDED.0, UNBOUNDED.1, fp);
            if rk > best_interior.1 {
                best_interior = (r, rk, ni);
            }
        }
        if !classes_zp.is_empty() {
            let rk = masked_slice_rank(&classes_zp, r, 0, k_max, fp);
            if best_zp.is_none_or(|(_, m, _)| rk > m) {
                best_zp = Some((r, rk, zp.len()));
            }
        }
    }

    TestBRecord {
        b,
        k_max,
        active_w_count: n_w,
        pair_count: n_pairs,
        n_profiles: n_prof,
        pair_poly_span_rank,
        slice_e_eq_k_rank,
        max_fixed_e_slice_rank,
        joint_rank,
        slice_r_eq_0_rank,
        max_fixed_r_slice_rank: best,
        interior_untruncated_max_r_rank: best_interior,
        zero_residue_fiber_max_r_rank: best_zp,
        single_axis_short_box_missing_w: [
            count_single_axis_short_box_deficits(b, k_max, 0, &polys, p),
            count_single_axis_short_box_deficits(b, k_max, 1, &polys, p),
            count_single_axis_short_box_deficits(b, k_max, 2, &polys, p),
        ],
        ms: t0.elapsed().as_millis(),
    }
}

pub const TEST_B_HEADER: &str = "b   K   |Wact| |Pairs| |Prof| SpanRk rk(E=K) maxErk  JointRk  rk(R=0)  maxR(R,rk)  IntUntr(R,rk/n)  k=0Fib(R,rk/n)  1AxisMiss[c=0,1,2]  ms";

pub fn format_test_b(rec: &TestBRecord) -> String {
    format!(
        "{:<3} {:<3} {:<6} {:<7} {:<6} {:<6} {:<7} {:<7} {:<8} {:<9} {:<11} {:<17} {:<16} {:<19} {}",
        rec.b,
        rec.k_max,
        rec.active_w_count,
        rec.pair_count,
        rec.n_profiles,
        rec.pair_poly_span_rank,
        rec.slice_e_eq_k_rank,
        rec.max_fixed_e_slice_rank,
        rec.joint_rank,
        rec.slice_r_eq_0_rank,
        format!("({},{})", rec.max_fixed_r_slice_rank.0, rec.max_fixed_r_slice_rank.1),
        format!(
            "({},{},{})",
            rec.interior_untruncated_max_r_rank.0,
            rec.interior_untruncated_max_r_rank.1,
            rec.interior_untruncated_max_r_rank.2
        ),
        rec.zero_residue_fiber_max_r_rank
            .map(|(r, k, n)| format!("({r},{k}/{n})"))
            .unwrap_or_else(|| "-".into()),
        format!("{:?}", rec.single_axis_short_box_missing_w),
        rec.ms
    )
}

// ---------------------------------------------------------------------------
// Independent cross-check: the first worker's unmerged system assembly
// ---------------------------------------------------------------------------

/// Rebuild the Test A system *without* merging (one unknown per key, one
/// equation per `(w, E)`), exactly as the original probe assembled it.  Only
/// affordable for small cells; used to validate the merged engines.
fn direct_system(
    b: i64,
    k_max: i64,
    c: i64,
    grid: &[i64],
    family: WeightFamily,
    neg_e: bool,
) -> LinearSystem {
    let polys = single_quotient_polys(b, k_max);
    let mut min_single_a = i64::MAX;
    for &wv in grid {
        for s in -c..=c {
            let (l, k) = decompose_shifted(wv, b, s);
            min_single_a = min_single_a.min(tri(l) - tri(k + 1));
        }
    }
    let max_r_possible = (k_max - 4 * min_single_a).max(0);
    let j_lim = 2 + isqrt_i64(2 * max_r_possible + 1);
    #[derive(Clone, Copy)]
    struct Rep {
        s: i64,
        l: i64,
        k: i64,
        nu: i64,
        j: i64,
        e: i64,
    }
    let reps: Vec<Vec<Rep>> = grid
        .iter()
        .map(|&wv| {
            let mut list = Vec::new();
            for s in -c..=c {
                let (l, k) = decompose_shifted(wv, b, s);
                let a = tri(l) - tri(k + 1);
                for j in -j_lim..=j_lim {
                    let nu = j - k - 1;
                    let e = a + tri(j);
                    if tri(j) <= max_r_possible && e <= k_max - 3 * min_single_a {
                        list.push(Rep { s, l, k, nu, j, e });
                    }
                }
            }
            list
        })
        .collect();
    let e_min = if neg_e { 4 * min_single_a } else { 0 };
    let mut var_map: HashMap<[i64; 8], usize> = HashMap::new();
    let mut sys = LinearSystem::default();
    for &w0 in grid {
        for &w1 in grid {
            for &w2 in grid {
                for &w3 in grid {
                    let i0 = grid.iter().position(|&x| x == w0).unwrap();
                    let i1 = grid.iter().position(|&x| x == w1).unwrap();
                    let i2 = grid.iter().position(|&x| x == w2).unwrap();
                    let i3 = grid.iter().position(|&x| x == w3).unwrap();
                    let target = target_product_4(&polys, [w0, w1, w2, w3], k_max as usize);
                    let mut eq_for_e: BTreeMap<i64, HashMap<usize, i64>> = BTreeMap::new();
                    for &a0 in &reps[i0] {
                        for &a1 in &reps[i1] {
                            for &a2 in &reps[i2] {
                                for &a3 in &reps[i3] {
                                    let e = a0.e + a1.e + a2.e + a3.e;
                                    if e < e_min || e > k_max {
                                        continue;
                                    }
                                    let keys: Vec<[i64; 8]> = match family {
                                        WeightFamily::AsymmetricTriangularCarry => {
                                            vec![[a0.j, a1.j, a2.j, a3.j, a0.s, a1.s, a2.s, a3.s]]
                                        }
                                        WeightFamily::AsymmetricKandNu => vec![[
                                            a0.k, a0.nu, a1.k, a1.nu, a2.k, a2.nu, a3.k, a3.nu,
                                        ]],
                                        WeightFamily::AsymmetricKandNuParitySign => vec![[
                                            a0.k * 8 + pack_l_par_sign(a0.l),
                                            a0.nu,
                                            a1.k * 8 + pack_l_par_sign(a1.l),
                                            a1.nu,
                                            a2.k * 8 + pack_l_par_sign(a2.l),
                                            a2.nu,
                                            a3.k * 8 + pack_l_par_sign(a3.l),
                                            a3.nu,
                                        ]],
                                        WeightFamily::AdditiveOneBodyFullTriple => {
                                            [(0, a0), (1, a1), (2, a2), (3, a3)]
                                                .iter()
                                                .map(|&(ax, r)| [ax, r.l, r.k, r.nu, 0, 0, 0, 0])
                                                .collect()
                                        }
                                        WeightFamily::PairwiseTwoBodyFullTriple => vec![
                                            [0, a0.l, a0.k, a0.nu, a1.l, a1.k, a1.nu, 0],
                                            [1, a2.l, a2.k, a2.nu, a3.l, a3.k, a3.nu, 0],
                                        ],
                                    };
                                    let acc = eq_for_e.entry(e).or_default();
                                    for key in keys {
                                        let next = var_map.len();
                                        let col = *var_map.entry(key).or_insert(next);
                                        *acc.entry(col).or_insert(0) += 1;
                                    }
                                }
                            }
                        }
                    }
                    for e in e_min..=k_max {
                        let rhs = if e >= 0 { target[e as usize] } else { 0 };
                        let maybe = eq_for_e.remove(&e);
                        if maybe.is_none() && rhs == 0 {
                            continue;
                        }
                        let mut entries: Vec<(usize, i64)> = maybe
                            .unwrap_or_default()
                            .into_iter()
                            .filter(|&(_, v)| v != 0)
                            .collect();
                        entries.sort_unstable_by_key(|x| x.0);
                        sys.rows.push(entries);
                        sys.rhs.push(rhs);
                        if rhs != 0 {
                            sys.nz_rhs += 1;
                        }
                    }
                }
            }
        }
    }
    sys.n_cols = var_map.len();
    sys
}

#[cfg(test)]
mod tests {
    use super::*;

    const PRIMES: [u64; 4] = [2, 3, 5, PRIME_LARGE];

    #[test]
    fn verify_direct_lambda_hb_against_centered_cone_identities() {
        for b in [3i64, 5, 7, 9, 11] {
            let polys = single_quotient_polys(b, 6);
            for w in -10..=15 {
                let c0 = polys.get(&w).map(|v| v[0]).unwrap_or(0);
                let expected = i64::from((0..b).contains(&w));
                assert_eq!(c0, expected, "b={b}, w={w} constant term mismatch");
            }
            let k_max = 12i64;
            let polys12 = single_quotient_polys(b, k_max);
            let d = b * b - 1;
            for w in -4..=4 {
                let shift_deg = w + b * (b - 1) / 2;
                if shift_deg < 0 {
                    continue;
                }
                let fw = polys12
                    .get(&w)
                    .cloned()
                    .unwrap_or_else(|| vec![0; (k_max + 1) as usize]);
                let fwd = polys12
                    .get(&(w + d))
                    .cloned()
                    .unwrap_or_else(|| vec![0; (k_max + 1) as usize]);
                for e in shift_deg..=k_max {
                    assert_eq!(
                        fwd[e as usize],
                        fw[(e - shift_deg) as usize],
                        "periodicity failed at b={b}, w={w}, e={e}"
                    );
                }
            }
        }
        let polys3 = single_quotient_polys(3, 4);
        let c = target_product_4(&polys3, [0, 0, 0, 1], 4);
        assert_eq!(c[0], 1);
        for n in [
            0u128,
            1,
            2,
            3,
            4,
            15,
            16,
            17,
            1 << 100,
            (1 << 100) + 12345,
            u128::MAX - 3,
        ] {
            let r = isqrt_u128(n);
            assert!(
                r * r <= n && (r + 1).checked_mul(r + 1).map(|v| v > n).unwrap_or(true),
                "isqrt({n})"
            );
        }
        // rational reconstruction self-check: num/den == x (mod n) whenever it returns
        let n = (1u128 << 127) - 1;
        let bound = isqrt_u128(n / 4);
        for x in [
            0u128,
            1,
            7,
            1 << 60,
            (1u128 << 100) + 999,
            n - 5,
            12345 * 7u128.pow(40),
        ] {
            if let Some((a, b)) = rational_reconstruct(x % n, n, bound) {
                let t = x % n * b as u128 % n;
                let lhs = if a < 0 { (n - t) % n } else { t };
                assert_eq!(lhs, a.unsigned_abs() % n, "reconstruction of {x}");
                assert!(a.unsigned_abs() <= bound && b as u128 <= bound && b > 0);
            }
        }
        // known primes are accepted and composites rejected
        assert!(is_prime_u64(1_000_000_007) && is_prime_u64(999_999_937));
        assert!(!is_prime_u64(1_000_000_005) && !is_prime_u64(1_000_002_001));
    }

    fn spec(
        b: i64,
        k_max: i64,
        c: i64,
        grid: &[i64],
        label: &'static str,
        family: WeightFamily,
        neg_e: bool,
    ) -> TestASpec {
        TestASpec {
            b,
            k_max,
            c_halfwidth: c,
            grid: grid.to_vec(),
            grid_label: label,
            family,
            neg_e,
        }
    }

    fn check_fp(rec: &TestARecord, fp: [(usize, usize, bool); 4]) {
        for (i, (rka, rkb, ok)) in fp.into_iter().enumerate() {
            assert_eq!(
                (rec.res.fp[i].1, rec.res.fp[i].2, rec.res.fp[i].3),
                (rka, rkb, ok),
                "{:?} F_p column {i}",
                rec.family
            );
        }
    }

    /// The four rows the original (unmerged) probe printed before it stalled,
    /// `b = 3, K = 4, c = 0, grid [-2,2]^4` (its `Q` column came from its own
    /// `BigRational` solver):
    /// ```text
    /// Asym(j1..4,s1..4) negE=false  17/18/NO x4  Q 17/NO
    /// Asym(j1..4,s1..4) negE=true   17/18/NO x4  Q 17/NO
    /// Add1Body(l,k,nu)             F_2 0/1/NO, F_3 90/91, F_5 90/91, F_p 90/91, Q 90/NO
    /// Pair2Body(l,k,nu)            F_2 0/1/NO, F_3 488/489, F_5 511/512, F_p 511/512, Q 511/NO
    /// ```
    #[test]
    fn test_a_reproduces_previous_worker_rows() {
        let g5 = [-2i64, -1, 0, 1, 2];
        let no17 = [(17, 18, false); 4];
        let tri_f = spec(
            3,
            4,
            0,
            &g5,
            "[-2,2]^4",
            WeightFamily::AsymmetricTriangularCarry,
            false,
        );
        let tri_t = spec(
            3,
            4,
            0,
            &g5,
            "[-2,2]^4",
            WeightFamily::AsymmetricTriangularCarry,
            true,
        );
        let add1 = spec(
            3,
            4,
            0,
            &g5,
            "[-2,2]^4",
            WeightFamily::AdditiveOneBodyFullTriple,
            false,
        );
        let pair2 = spec(
            3,
            4,
            0,
            &g5,
            "[-2,2]^4",
            WeightFamily::PairwiseTwoBodyFullTriple,
            false,
        );
        let jobs: Vec<Box<dyn FnOnce() -> TestARecord + Send>> = vec![
            Box::new(move || run_test_a(&tri_f, &PRIMES, 6_000_000_000)),
            Box::new(move || run_test_a(&tri_t, &PRIMES, 6_000_000_000)),
            Box::new(move || run_test_a(&add1, &PRIMES, 6_000_000_000)),
            Box::new(move || run_test_a(&pair2, &PRIMES, 6_000_000_000)),
        ];
        let recs: Vec<TestARecord> = std::thread::scope(|s| {
            let handles: Vec<_> = jobs.into_iter().map(|j| s.spawn(j)).collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        for rec in &recs {
            println!("{}", format_test_a(rec));
        }
        check_fp(&recs[0], no17);
        check_fp(&recs[1], no17);
        check_fp(
            &recs[2],
            [
                (0, 1, false),
                (90, 91, false),
                (90, 91, false),
                (90, 91, false),
            ],
        );
        check_fp(
            &recs[3],
            [
                (0, 1, false),
                (488, 489, false),
                (511, 512, false),
                (511, 512, false),
            ],
        );
        // over Q this file proves: rank 17 and inconsistent (both TriCarry rows, Z certificate),
        // and for Add1Body rank 90 exactly (verified column dependencies) and inconsistent
        for rec in &recs {
            assert_ne!(
                rec.res.q_ok,
                Some(true),
                "{:?} must not be Q-solvable",
                rec.family
            );
        }
        assert_eq!(recs[0].res.q_rank, Some((17, true)));
        assert_eq!(recs[1].res.q_rank, Some((17, true)));
        assert_eq!(recs[2].res.q_rank, Some((90, true)));
        assert_eq!(recs[2].res.q_ok, Some(false));
        eprintln!(
            "Pair2Body Q verdict of this file: {:?} (the original probe's BigRational solver decided 511/NO)",
            (recs[3].res.q_rank, recs[3].res.q_ok)
        );
    }

    /// Differential test: the dense (lazy-reduction) and sparse engines must
    /// agree on rank, consistency and on every witness (over `F_p`) for random
    /// sparse integer systems.
    #[test]
    fn dense_and_sparse_elimination_agree() {
        let mut seed = 0x9e3779b97f4a7c15u64;
        let mut rnd = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for case in 0..80 {
            let n = 1 + (rnd() % 40) as usize; // columns (unknowns)
            let m = 1 + (rnd() % 30) as usize; // rows (equations)
            let density = 1 + rnd() % 5;
            let mut cols: Vec<Vec<(usize, i64)>> = Vec::new();
            for _ in 0..n {
                let col: Vec<(usize, i64)> = (0..m)
                    .filter_map(|r| {
                        (rnd() % density == 0).then_some((r, ((rnd() % 13) as i64) - 6))
                    })
                    .collect();
                cols.push(col);
            }
            let rhs_row: Vec<(usize, i64)> = (0..m)
                .filter_map(|r| (rnd() % 3 == 0).then_some((r, ((rnd() % 9) as i64) - 4)))
                .collect();
            // the 30- and 31-bit primes force the dense engine to renormalise
            for p in [2u64, 3, 5, 1_000_003, 999_999_937, 2_147_483_629] {
                let fp = Fp::new(p);
                let sparse =
                    eliminate_cols_bounded(&cols, &rhs_row, m, p, true, u64::MAX, Engine::Sparse)
                        .unwrap();
                let dense =
                    eliminate_cols_bounded(&cols, &rhs_row, m, p, true, u64::MAX, Engine::Dense)
                        .unwrap();
                // independent reference: dense Gaussian elimination on the explicit matrix
                let mat: Vec<Vec<i64>> = (0..m)
                    .map(|i| {
                        (0..n)
                            .map(|j| cols[j].iter().find(|e| e.0 == i).map_or(0, |e| e.1))
                            .collect()
                    })
                    .collect();
                let mut aug = mat.clone();
                for (i, row) in aug.iter_mut().enumerate() {
                    row.push(rhs_row.iter().find(|e| e.0 == i).map_or(0, |e| e.1));
                }
                let rank_ref = dense_rank_fp(&mat, n, p);
                let rank_aug_ref = dense_rank_fp(&aug, n + 1, p);
                for (name, out) in [("sparse", &sparse), ("dense", &dense)] {
                    assert_eq!(out.rank, rank_ref, "case {case} p={p} {name}: rank");
                    assert_eq!(
                        out.rank + usize::from(out.inconsistent),
                        rank_aug_ref,
                        "case {case} p={p} {name}: augmented rank"
                    );
                    // one witness per dependent column, each a genuine column
                    // dependency over F_p, normalised at its own column
                    assert_eq!(
                        out.witnesses.len(),
                        n - rank_ref,
                        "case {case} p={p} {name}"
                    );
                    for (c, w) in &out.witnesses {
                        assert_eq!(
                            w.iter().find(|e| e.0 == *c).map(|e| e.1),
                            Some(1),
                            "case {case} p={p} {name} witness {c}"
                        );
                        let mut acc = vec![0u64; m];
                        for &(j, v) in w {
                            for &(r, x) in &cols[j] {
                                acc[r] = fp.sub(acc[r], fp.mul(v, fp.red(x)));
                            }
                        }
                        assert!(
                            acc.iter().all(|&x| x == 0),
                            "case {case} p={p} {name} witness {c}"
                        );
                    }
                    match (&out.rhs_witness, out.inconsistent) {
                        // `e_m - x` with `x` the solution over the pivot columns
                        (Some(w), false) => {
                            assert_eq!(w.last().map(|e| (e.0, e.1)), Some((RHS_INDEX, 1)));
                            for (i, row) in mat.iter().enumerate() {
                                let mut acc = 0u64;
                                for &(c, v) in w.iter().take(w.len() - 1) {
                                    let x = if v == 0 { 0 } else { p - v };
                                    acc = add_mod(fp, acc, fp.mul(x, fp.red(row[c])));
                                }
                                let b = rhs_row.iter().find(|e| e.0 == i).map_or(0, |e| e.1);
                                assert_eq!(acc, fp.red(b), "case {case} p={p} {name} solution");
                            }
                        }
                        (None, true) => {}
                        _ => panic!(
                            "case {case} p={p} {name}: rhs witness {:?} with inconsistent {}",
                            out.rhs_witness, out.inconsistent
                        ),
                    }
                }
            }
        }
    }

    /// Independent exact reference: `(rank_Q A, rank_Q [A|rhs])` by rational
    /// Gaussian elimination on the rows.
    fn rational_ranks(n_cols: usize, rows: &[Vec<(usize, i64)>], rhs: &[i64]) -> (usize, usize) {
        use num_rational::BigRational;
        use num_traits::Zero;
        let rat = |v: i64| BigRational::from_integer(num_bigint::BigInt::from(v));
        let m = rows.len();
        let mut a: Vec<Vec<BigRational>> = (0..m)
            .map(|i| {
                let mut v = vec![rat(0); n_cols + 1];
                for &(c, x) in &rows[i] {
                    v[c] = rat(x);
                }
                v[n_cols] = rat(rhs[i]);
                v
            })
            .collect();
        let mut pr = 0usize;
        for col in 0..n_cols {
            let Some(piv) = (pr..m).find(|&i| !a[i][col].is_zero()) else {
                continue;
            };
            a.swap(pr, piv);
            let inv = a[pr][col].clone();
            for x in &mut a[pr] {
                *x = &*x / &inv;
            }
            let prow = a[pr].clone();
            for row in a.iter_mut().take(m).skip(pr + 1) {
                if !row[col].is_zero() {
                    let f = row[col].clone();
                    for (x, y) in row.iter_mut().zip(&prow) {
                        *x = &*x - &f * y;
                    }
                }
            }
            pr += 1;
            if pr == m {
                break;
            }
        }
        let rank = pr;
        let aug = rank + usize::from((pr..m).any(|i| !a[i][n_cols].is_zero()));
        (rank, aug)
    }

    /// The `Q` verdicts of `solve_system` (lifted certificates, fraction-free
    /// elimination) against the independent exact rational solver, on random
    /// sparse systems, half of them built with a rational solution.
    #[test]
    fn lifted_certificates_match_exact_rational_solver() {
        let mut seed = 0x51ed_270b_13a7_4f1du64;
        let mut rnd = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let mut infeasible = 0usize;
        let mut feasible = 0usize;
        for case in 0..150 {
            let n = 1 + (rnd() % 12) as usize;
            let m = 1 + (rnd() % 16) as usize;
            let density = 1 + rnd() % 4;
            let mut rows: Vec<Vec<(usize, i64)>> = (0..m)
                .map(|_| {
                    (0..n)
                        .filter_map(|c| {
                            (rnd() % density == 0).then_some((c, ((rnd() % 11) as i64) - 5))
                        })
                        .collect()
                })
                .collect();
            let mut rhs = vec![0i64; m];
            if rnd() % 2 == 0 {
                // `den * A_i . nums / den`: a consistent system with solution `nums / den`
                let den = 1 + (rnd() % 6) as i64;
                let nums: Vec<i64> = (0..n).map(|_| ((rnd() % 21) as i64) - 10).collect();
                for (i, row) in rows.iter_mut().enumerate() {
                    let mut dot = 0i64;
                    for &(c, x) in row.iter() {
                        dot += x * nums[c];
                    }
                    for e in row.iter_mut() {
                        e.1 *= den;
                    }
                    rhs[i] = dot;
                }
            } else {
                rhs = (0..m).map(|_| ((rnd() % 11) as i64) - 5).collect();
            }
            let (rank_q, aug_q) = rational_ranks(n, &rows, &rhs);
            let sys = LinearSystem {
                n_cols: n,
                nz_rhs: rhs.iter().filter(|&&v| v != 0).count(),
                rows,
                rhs,
            };
            // the p-adic lift on its own (both orientations, two primes)
            for &p in lift_prime_list().iter().take(2) {
                assert_eq!(
                    q_padic_decide(&sys.rows, &sys.rhs, n, p, u64::MAX),
                    Some(rank_q == aug_q),
                    "case {case}: p-adic lift at p={p}"
                );
            }
            let res = solve_system(&sys, &PRIMES, u64::MAX);
            assert_eq!(res.q_rank, Some((rank_q, true)), "case {case}: rank over Q");
            assert_eq!(
                res.q_ok,
                Some(rank_q == aug_q),
                "case {case}: consistency over Q"
            );
            assert_ne!(res.q_cert, QCert::None, "case {case}: no certificate");
            if rank_q == aug_q {
                feasible += 1;
            } else {
                infeasible += 1;
            }
            for &(p, rk, rk_aug, ok) in &res.fp {
                // ranks can only drop modulo a prime
                assert!(rk <= rank_q, "case {case} p={p}");
                assert!(rk_aug <= aug_q, "case {case} p={p}");
                assert_eq!(rk_aug, rk + usize::from(!ok), "case {case} p={p}");
            }
            // the row-witness certificate on its own
            assert_eq!(
                q_row_inconsistency_witness(&sys.rows, &sys.rhs, n, u64::MAX, 0),
                rank_q < aug_q,
                "case {case}: row witness"
            );
            // the solution lift on its own
            let sol = q_solution_lift(&sys.rows, &sys.rhs, n, u64::MAX);
            if rank_q == aug_q {
                assert_eq!(sol, SolutionLift::Verified, "case {case}: solution lift");
            } else {
                assert!(
                    matches!(sol, SolutionLift::InconsistentMod(_)),
                    "case {case}: solution lift on an inconsistent system: {sol:?}"
                );
            }
        }
        assert!(
            infeasible >= 20 && feasible >= 20,
            "{infeasible} infeasible, {feasible} feasible"
        );
    }

    /// The p-adic lift against the exact rational solver on dense square
    /// systems with tall solutions (entries up to `10^4`): a consistent
    /// system, the same with a perturbed right-hand side (still consistent,
    /// the matrix is invertible) and with an appended equation that
    /// contradicts the others.
    #[test]
    fn padic_lift_matches_exact_rational_solver() {
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut rnd = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let p = lift_prime_list()[0];
        for case in 0..24 {
            let n = 6 + (rnd() % 15) as usize;
            let rows: Vec<Vec<(usize, i64)>> = (0..n)
                .map(|_| {
                    (0..n)
                        .map(|c| (c, ((rnd() % 20_001) as i64) - 10_000))
                        .collect()
                })
                .collect();
            let nums: Vec<i64> = (0..n).map(|_| ((rnd() % 2001) as i64) - 1000).collect();
            let rhs: Vec<i64> = rows
                .iter()
                .map(|row| row.iter().map(|&(c, x)| x * nums[c]).sum())
                .collect();
            let expect = |rows: &[Vec<(usize, i64)>], rhs: &[i64]| {
                let (rank_q, aug_q) = rational_ranks(n, rows, rhs);
                Some(rank_q == aug_q)
            };
            assert_eq!(
                q_padic_decide(&rows, &rhs, n, p, u64::MAX),
                expect(&rows, &rhs),
                "case {case}: consistent"
            );
            let mut rhs2 = rhs.clone();
            rhs2[0] += 1;
            assert_eq!(
                q_padic_decide(&rows, &rhs2, n, p, u64::MAX),
                expect(&rows, &rhs2),
                "case {case}: perturbed"
            );
            let coefs: Vec<i64> = (0..n).map(|_| ((rnd() % 7) as i64) - 3).collect();
            let combo: Vec<(usize, i64)> = (0..n)
                .map(|c| {
                    (
                        c,
                        (0..n).map(|k| coefs[k] * rows[k][c].1).sum::<i64>() % 997,
                    )
                })
                .collect();
            let b: i64 = (0..n).map(|k| coefs[k] * rhs[k]).sum::<i64>() % 997;
            let mut rows3 = rows.clone();
            let mut rhs3 = rhs.clone();
            rows3.push(combo);
            rhs3.push(b + 1);
            assert_eq!(
                q_padic_decide(&rows3, &rhs3, n, p, u64::MAX),
                expect(&rows3, &rhs3),
                "case {case}: contradictory equation"
            );
            assert_eq!(
                q_padic_decide(&rows3, &rhs3, n, p, u64::MAX),
                Some(false),
                "case {case}: the contradictory equation must be certified"
            );
        }
    }

    /// The `BigInt` rational reconstruction (used by every lift) agrees with
    /// the `u128` one where the latter is defined (at most four 30-bit
    /// primes), and recovers every fraction inside its bound from up to
    /// twelve primes.
    #[test]
    fn big_reconstruction_matches_u128() {
        let primes = lift_prime_list();
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut rnd = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let product = |ks: &[u64]| ks.iter().fold(BigInt::from(1u32), |a, &p| a * p as i64);
        for count in 1..=4usize {
            let n: u128 = primes[..count].iter().map(|&p| p as u128).product();
            let big = product(&primes[..count]);
            let bound = isqrt_u128(n / 4);
            for _ in 0..2000 {
                let x = (((rnd() as u128) << 64) | rnd() as u128) % n;
                let xb = BigInt::from(x);
                assert_eq!(
                    rational_reconstruct(x, n, bound)
                        .map(|(a, b)| (BigInt::from(a), BigInt::from(b))),
                    rational_reconstruct_big(&xb, &big, &isqrt_big(&(big.clone() / 4))),
                    "{count} primes, x={x}"
                );
            }
        }
        // `a^{-1} modulo m` for `gcd(a, m) = 1` (extended Euclid)
        fn mod_inverse_big(a: &BigInt, m: &BigInt) -> BigInt {
            let (mut old_r, mut r) = ((a % m + m) % m, m.clone());
            let (mut old_s, mut s) = (BigInt::one(), BigInt::zero());
            while !r.is_zero() {
                let q = &old_r / &r;
                let t = &old_r - &q * &r;
                old_r = std::mem::replace(&mut r, t);
                let t = &old_s - &q * &s;
                old_s = std::mem::replace(&mut s, t);
            }
            (&old_s % m + m) % m
        }
        for count in [1usize, 2, 5, 8, 12] {
            let modulus = product(&primes[..count]);
            let bound = isqrt_big(&(modulus.clone() / 4));
            assert!(bound > BigInt::from(1000u32));
            for _ in 0..300 {
                // fractions of small height: the reconstruction is unique and
                // must return them in lowest terms
                let num = BigInt::from((rnd() % 1000) as i128 - 500);
                let den = BigInt::from(1 + (rnd() % 1000) as u32);
                let x = if num.is_zero() {
                    BigInt::zero()
                } else {
                    let x = &num * mod_inverse_big(&den, &modulus) % &modulus;
                    if x.is_negative() {
                        x + &modulus
                    } else {
                        x
                    }
                };
                let mut want = (num.clone(), den.clone());
                if num.is_zero() {
                    want.1 = BigInt::one();
                } else {
                    let (mut a, mut b) = (num.abs(), den);
                    while !b.is_zero() {
                        let t = &a % &b;
                        a = b;
                        b = t;
                    }
                    want = (num / &a, want.1 / a);
                }
                assert_eq!(
                    rational_reconstruct_big(&x, &modulus, &bound),
                    Some(want),
                    "{count} primes"
                );
            }
        }
    }

    /// Per-prime answers are those of the full system: identical equations
    /// whose right-hand sides differ by `2` are consistent over `F_2` only.
    #[test]
    fn identical_equations_are_judged_prime_by_prime() {
        let sys = LinearSystem {
            n_cols: 2,
            rows: vec![vec![(0, 2)], vec![(0, 2)], vec![(0, 1), (1, 1)]],
            rhs: vec![2, 4, 3],
            nz_rhs: 3,
        };
        let res = solve_system(&sys, &PRIMES, u64::MAX);
        assert_eq!(
            res.fp,
            vec![
                (2, 1, 1, true),
                (3, 2, 3, false),
                (5, 2, 3, false),
                (PRIME_LARGE, 2, 3, false)
            ]
        );
        assert_eq!(res.n_distinct, 2);
        assert!(res.z_cert);
        assert_eq!(res.q_ok, Some(false));
        assert_eq!(res.q_cert, QCert::Z);
        assert_eq!(res.q_rank, Some((2, true)));
    }

    /// Merged engines versus the original unmerged assembly on small cells:
    /// identical `F_p` ranks and identical solvability.
    #[test]
    fn test_a_merged_engines_match_direct_assembly() {
        let g5 = [-2i64, -1, 0, 1, 2];
        let g2 = [-1i64, 1];
        let fams = [
            WeightFamily::AsymmetricTriangularCarry,
            WeightFamily::AsymmetricKandNu,
            WeightFamily::AsymmetricKandNuParitySign,
            WeightFamily::AdditiveOneBodyFullTriple,
            WeightFamily::PairwiseTwoBodyFullTriple,
        ];
        let mut cells: Vec<TestASpec> = Vec::new();
        for &fam in &fams {
            for &neg in &[false, true] {
                cells.push(spec(3, 4, 0, &g5, "[-2,2]^4", fam, neg));
                cells.push(spec(3, 3, 1, &g2, "[-1,1]^4", fam, neg));
            }
        }
        let primes = [3u64, 5, PRIME_LARGE];
        for sp in cells {
            let direct = direct_system(
                sp.b,
                sp.k_max,
                sp.c_halfwidth,
                &sp.grid,
                sp.family,
                sp.neg_e,
            );
            let mut direct_fp = Vec::new();
            for &p in &primes {
                let mut el = FpElim::new(Fp::new(p), direct.n_cols);
                for (row, &rhs) in direct.rows.iter().zip(&direct.rhs) {
                    el.reduce(row, rhs);
                }
                direct_fp.push((el.rank(), el.inconsistent));
            }
            let rec = run_test_a(&sp, &primes, 0);
            for (i, &(rk, inc)) in direct_fp.iter().enumerate() {
                assert_eq!(
                    (rec.res.fp[i].1, !rec.res.fp[i].3),
                    (rk, inc),
                    "merged != direct: {:?} c={} K={} negE={} p={}",
                    sp.family,
                    sp.c_halfwidth,
                    sp.k_max,
                    sp.neg_e,
                    primes[i]
                );
            }
            println!(
                "direct check ok: {:<24} c={} K={} negE={:<5} n_var(direct)={} ranks={:?}",
                sp.family.short_name(),
                sp.c_halfwidth,
                sp.k_max,
                sp.neg_e,
                direct.n_cols,
                direct_fp.iter().map(|x| x.0).collect::<Vec<_>>()
            );
        }
    }

    fn sweep_spec(
        b: i64,
        k_max: i64,
        c: i64,
        grid: &[i64],
        label: &'static str,
        fam: WeightFamily,
        neg: bool,
    ) -> TestASpec {
        spec(b, k_max, c, grid, label, fam, neg)
    }

    /// Cells of the Test A sweep.  A1 and A2 are the cells of the original
    /// probe; A1 additionally carries the triangular-carry family at `c = 2`,
    /// so that every family is seen at every box width `c = 0, 1, 2`.  A3
    /// (`test_a3_cells`) is not part of the original probe.
    fn test_a_sweep_cells() -> (Vec<TestASpec>, Vec<TestASpec>) {
        use WeightFamily::*;
        let g5 = [-2i64, -1, 0, 1, 2];
        let g3 = [-1i64, 0, 1];
        let mut a1: Vec<TestASpec> = Vec::new();
        for b in [3i64, 5] {
            for k_max in [4i64, 6, 8, 12] {
                let s = |c, grid, label, fam, neg| sweep_spec(b, k_max, c, grid, label, fam, neg);
                // canonical box c = 0 (0 <= k < b: one (l, k) per w)
                a1.push(s(0, &g5, "[-2,2]^4", AsymmetricTriangularCarry, false));
                a1.push(s(0, &g5, "[-2,2]^4", AsymmetricTriangularCarry, true));
                a1.push(s(0, &g5, "[-2,2]^4", AdditiveOneBodyFullTriple, false));
                a1.push(s(0, &g5, "[-2,2]^4", PairwiseTwoBodyFullTriple, false));
                // c = 1 (-b <= k < 2b: three (l, k) per w)
                a1.push(s(1, &g3, "[-1,1]^4", AsymmetricTriangularCarry, false));
                a1.push(s(1, &g3, "[-1,1]^4", AsymmetricTriangularCarry, true));
                a1.push(s(1, &g5, "[-2,2]^4", AdditiveOneBodyFullTriple, false));
                a1.push(s(1, &g3, "[-1,1]^4", PairwiseTwoBodyFullTriple, false));
                // c = 2 (-2b <= k < 3b: five (l, k) per w)
                a1.push(s(2, &g3, "[-1,1]^4", AsymmetricTriangularCarry, false));
                a1.push(s(2, &g3, "[-1,1]^4", AsymmetricTriangularCarry, true));
                a1.push(s(2, &g5, "[-2,2]^4", AdditiveOneBodyFullTriple, false));
                a1.push(s(2, &g3, "[-1,1]^4", PairwiseTwoBodyFullTriple, false));
            }
        }
        let mut a2: Vec<TestASpec> = Vec::new();
        for b in [3i64, 5] {
            let gc3 = [-b, 0, b];
            let gc4 = [0, b, 2 * b, 3 * b];
            for k_max in [4i64, 6, 8, 12] {
                for c in [0i64, 1, 2] {
                    a2.push(sweep_spec(
                        b,
                        k_max,
                        c,
                        &gc3,
                        "{-b,0,b}^4",
                        AsymmetricKandNu,
                        false,
                    ));
                    a2.push(sweep_spec(
                        b,
                        k_max,
                        c,
                        &gc3,
                        "{-b,0,b}^4",
                        AsymmetricKandNu,
                        true,
                    ));
                    let (grid, label): (&[i64], &'static str) = if c == 2 {
                        (&gc3, "{-b,0,b}^4")
                    } else {
                        (&gc4, "{0..3b}^4")
                    };
                    a2.push(sweep_spec(
                        b,
                        k_max,
                        c,
                        grid,
                        label,
                        AsymmetricKandNuParitySign,
                        true,
                    ));
                }
            }
        }
        (a1, a2)
    }

    /// Section A3: the negative-energy equations for the additive families
    /// (for the 1-body family at `c = 0, 1` only: at `c = 2` its systems have
    /// 18 times more equations) and the parity/sign family without them.
    fn test_a3_cells() -> Vec<TestASpec> {
        use WeightFamily::*;
        let g5 = [-2i64, -1, 0, 1, 2];
        let g3 = [-1i64, 0, 1];
        let mut a3: Vec<TestASpec> = Vec::new();
        for b in [3i64, 5] {
            for k_max in [4i64, 6, 8, 12] {
                a3.push(sweep_spec(
                    b,
                    k_max,
                    0,
                    &g5,
                    "[-2,2]^4",
                    AdditiveOneBodyFullTriple,
                    true,
                ));
                a3.push(sweep_spec(
                    b,
                    k_max,
                    1,
                    &g5,
                    "[-2,2]^4",
                    AdditiveOneBodyFullTriple,
                    true,
                ));
                a3.push(sweep_spec(
                    b,
                    k_max,
                    0,
                    &g5,
                    "[-2,2]^4",
                    PairwiseTwoBodyFullTriple,
                    true,
                ));
                a3.push(sweep_spec(
                    b,
                    k_max,
                    1,
                    &g3,
                    "[-1,1]^4",
                    PairwiseTwoBodyFullTriple,
                    true,
                ));
                a3.push(sweep_spec(
                    b,
                    k_max,
                    2,
                    &g3,
                    "[-1,1]^4",
                    PairwiseTwoBodyFullTriple,
                    true,
                ));
                for c in [0i64, 1, 2] {
                    let (grid, label): (&[i64], &str) = if c == 2 {
                        (&[-b, 0, b], "{-b,0,b}^4")
                    } else {
                        (&[0, b, 2 * b, 3 * b], "{0..3b}^4")
                    };
                    a3.push(sweep_spec(
                        b,
                        k_max,
                        c,
                        grid,
                        label,
                        AsymmetricKandNuParitySign,
                        false,
                    ));
                }
            }
        }
        a3
    }

    /// Section A4: the triangular-carry family on the next contiguous grid
    /// `[-2,2]^4` at `K = 4`.  Its unknowns are not indexed by the grid, so
    /// an infeasible cell here is a subsystem of the cell of every larger
    /// grid and truncation; `[-1,1]^4` has 81 points, this grid 625.
    fn test_a4_cells() -> Vec<TestASpec> {
        use WeightFamily::*;
        let mut a4: Vec<TestASpec> = Vec::new();
        for b in [3i64, 5] {
            for c in [1i64, 2] {
                for neg in [false, true] {
                    // at `c = 2` the cells are 25 to 200 s: only the smaller one
                    if c == 2 && (neg || b == 5) {
                        continue;
                    }
                    a4.push(sweep_spec(
                        b,
                        4,
                        c,
                        &[-2, -1, 0, 1, 2],
                        "[-2,2]^4",
                        AsymmetricTriangularCarry,
                        neg,
                    ));
                }
            }
        }
        a4
    }

    /// Test A sweep (the cells of the original probe, plus the triangular-carry
    /// family at `c = 2`) on a thread pool; one progress line per cell on
    /// stderr, the tables in cell order on stdout.
    #[test]
    fn test_a_w_agnostic_short_box_weight_solver() {
        let q_budget: u64 = 1_200_000_000;
        let nt = worker_threads();
        let (a1, a2) = test_a_sweep_cells();
        let a3 = test_a3_cells();
        let a4 = test_a4_cells();
        let t0 = std::time::Instant::now();
        // every cell of the three sections on one pool, heaviest first; the
        // tables are printed in cell order afterwards
        let sections: [(&str, Vec<TestASpec>); 4] = [
            (
                "=== TEST A1: w-agnostic short-box weight solver, contiguous grids ===",
                a1,
            ),
            (
                "=== TEST A2: full 4-way asymmetric W((k_i,nu_i)) and W((k_i,nu_i,l_i mod 2,sgn l_i)) on carry grids ===",
                a2,
            ),
            (
                "=== TEST A3 (added): negative-energy equations for the additive families, parity/sign family without them ===",
                a3,
            ),
            (
                "=== TEST A4 (added): triangular-carry family on the next grid [-2,2]^4 at K=4 (unknowns do not depend on the grid) ===",
                a4,
            ),
        ];
        let sizes: Vec<usize> = sections.iter().map(|(_, sp)| sp.len()).collect();
        let jobs: Vec<(u64, Box<dyn FnOnce() -> String + Send>)> = sections
            .iter()
            .flat_map(|(_, specs)| specs.iter())
            .map(|sp| {
                let weight = test_a_cell_weight(sp);
                let job: Box<dyn FnOnce() -> String + Send> = Box::new(move || {
                    let rec = run_test_a(sp, &PRIMES, q_budget);
                    let row = format_test_a(&rec);
                    eprintln!(
                        "[{:7.1}s] b={} K={} c={} {:<11} negE={:<5} {:<24} done in {} ms",
                        t0.elapsed().as_secs_f64(),
                        sp.b,
                        sp.k_max,
                        sp.c_halfwidth,
                        sp.grid_label,
                        sp.neg_e,
                        sp.family.short_name(),
                        rec.ms
                    );
                    row
                });
                (weight, job)
            })
            .collect();
        let mut rows = run_jobs_weighted(jobs, nt).into_iter();
        println!(
            "\n(Test A: {} cells on one pool, wall time {} ms)",
            sizes.iter().sum::<usize>(),
            t0.elapsed().as_millis()
        );
        for ((title, _), n) in sections.iter().zip(&sizes) {
            println!("\n{title}");
            println!("{TEST_A_HEADER}");
            for _ in 0..*n {
                println!("{}", rows.next().unwrap());
            }
        }
    }

    /// Test B sweep over `F_1000003`: the cells of the original probe, every
    /// column exact, on a thread pool.
    #[test]
    fn test_b_2vs2_crosscut_matricization_rank() {
        let cells: &[(i64, &[i64])] = &[
            (3, &[2, 4, 6, 8, 10, 12, 16, 20]),
            (5, &[2, 4, 6, 8, 10, 12, 16]),
            (7, &[2, 4, 6, 8, 10, 12, 16]),
        ];
        let t0 = std::time::Instant::now();
        let jobs: Vec<(u64, Box<dyn FnOnce() -> String + Send>)> = cells
            .iter()
            .flat_map(|&(b, ks)| {
                ks.iter().map(move |&k| {
                    let weight = (k + 4 * tri(b)).pow(3) as u64 * (b * b) as u64;
                    let job: Box<dyn FnOnce() -> String + Send> = Box::new(move || {
                        let rec = run_test_b_case(b, k, PRIME_LARGE);
                        let row = format_test_b(&rec);
                        eprintln!(
                            "[{:7.1}s] Test B b={b} K={k} done in {} ms",
                            t0.elapsed().as_secs_f64(),
                            rec.ms
                        );
                        row
                    });
                    (weight, job)
                })
            })
            .collect();
        let out = run_jobs_weighted(jobs, worker_threads());
        println!("\n=== TEST B: 2-vs-2 cross-cut matricization rank r(b,K) over F_1000003 ===");
        println!("{TEST_B_HEADER}");
        for r in &out {
            println!("{r}");
        }
        println!("(wall time: {} ms)", t0.elapsed().as_millis());
    }

    /// Every Test B column against explicitly assembled matrices on small
    /// cells: the span, every fixed-`E` slice, the joint transfer matrix and,
    /// for every `R`, the truncated slice, the untruncated interior and the
    /// zero-residue fiber.
    #[test]
    fn test_b_columns_match_explicit_matrices() {
        let p = PRIME_LARGE;
        let fp = Fp::new(p);
        let red = |x: i128| x.rem_euclid(p as i128) as i64;
        for (b, k_max) in [(3i64, 2i64), (3, 4), (3, 6), (5, 4), (5, 6)] {
            let tag = format!("b={b} K={k_max}");
            let km = k_max as usize;
            let polys = single_quotient_polys(b, k_max);
            let ws: Vec<i64> = polys.keys().copied().collect();
            let a_of = |w: i64| tri(w.div_euclid(b)) - tri(w.rem_euclid(b) + 1);
            let d_max = (k_max + 4 * tri(b + 1)) as usize;
            let r_max = k_max + 4 * tri(b);
            // `(a, w1, w2, Q)` of every pair with a nonzero product, distinct, sorted by `a`
            let mut ints: Vec<(i64, i64, i64, Vec<i64>)> = Vec::new();
            let mut span_rows: Vec<Vec<i64>> = Vec::new();
            for &w1 in &ws {
                for &w2 in &ws {
                    let prod = poly_mul_trunc(&polys[&w1], &polys[&w2], km);
                    if prod.iter().all(|&c| c == 0) {
                        continue;
                    }
                    span_rows.push(prod.clone());
                    let a = a_of(w1) + a_of(w2);
                    let mut q = vec![0i64; d_max + 1];
                    for (e, &v) in prod.iter().enumerate() {
                        if v != 0 {
                            q[e - a as usize] = v;
                        }
                    }
                    if !ints.iter().any(|x| x.0 == a && x.3 == q) {
                        ints.push((a, w1, w2, q));
                    }
                }
            }
            ints.sort_by(|x, y| (x.0, &x.3).cmp(&(y.0, &y.3)));
            let n = ints.len();
            let rank_of =
                |mat: &[Vec<i64>]| dense_rank_fp(mat, mat.first().map_or(0, |r| r.len()), p);
            let span_rank = rank_of(&span_rows);
            // `P_u = t^{a_u} Q_u` cut at `K`
            let pmat: Vec<Vec<i64>> = ints
                .iter()
                .map(|(a, _, _, q)| {
                    (0..=km)
                        .map(|e| {
                            let d = e as i64 - a;
                            if d >= 0 {
                                q[d as usize]
                            } else {
                                0
                            }
                        })
                        .collect()
                })
                .collect();
            // fixed-E slices `[t^E](P_u P_v)`
            let mut max_e = 0usize;
            let mut rk_k = 0usize;
            for e in 0..=km {
                let mat: Vec<Vec<i64>> = pmat
                    .iter()
                    .map(|pu| {
                        pmat.iter()
                            .map(|pv| {
                                red((0..=e)
                                    .map(|d| pu[d] as i128 * pv[e - d] as i128)
                                    .sum::<i128>())
                            })
                            .collect()
                    })
                    .collect();
                let rk = rank_of(&mat);
                if e == km {
                    rk_k = rk;
                }
                max_e = max_e.max(rk);
            }
            // joint transfer matrix `[u | (v, E)]`
            let joint: Vec<Vec<i64>> = pmat
                .iter()
                .map(|pu| {
                    pmat.iter()
                        .flat_map(|pv| {
                            (0..=km).map(|e| {
                                red((0..=e)
                                    .map(|d| pu[d] as i128 * pv[e - d] as i128)
                                    .sum::<i128>())
                            })
                        })
                        .collect()
                })
                .collect();
            let joint_rank = rank_of(&joint);
            // explicit R-slices over `idx` (rows and columns are profiles)
            let slice = |idx: &[usize], r: i64, masked: bool| -> usize {
                let mat: Vec<Vec<i64>> = idx
                    .iter()
                    .map(|&u| {
                        idx.iter()
                            .map(|&v| {
                                let inside =
                                    !masked || (0..=k_max).contains(&(ints[u].0 + ints[v].0 + r));
                                if inside {
                                    red((0..=r as usize)
                                        .map(|d| {
                                            ints[u].3[d] as i128 * ints[v].3[r as usize - d] as i128
                                        })
                                        .sum::<i128>())
                                } else {
                                    0
                                }
                            })
                            .collect()
                    })
                    .collect();
                rank_of(&mat)
            };
            let prof: Vec<Profile> = ints
                .iter()
                .map(|(a, _, _, q)| (*a, q.iter().map(|&v| fp.red(v)).collect()))
                .collect();
            let all: Vec<usize> = (0..n).collect();
            let classes = build_classes(&prof, &all, fp);
            let zp: Vec<usize> = (0..n)
                .filter(|&u| ints[u].1.rem_euclid(b) == 0 && ints[u].2.rem_euclid(b) == 0)
                .collect();
            let classes_zp = build_classes(&prof, &zp, fp);
            let mut at0 = 0usize;
            let mut best = (0i64, 0usize);
            let mut best_int = (0i64, 0usize, 0usize);
            let mut best_zp: Option<(i64, usize, usize)> = None;
            for r in 0..=r_max {
                let rk = slice(&all, r, true);
                assert_eq!(
                    masked_slice_rank(&classes, r, 0, k_max, fp),
                    rk,
                    "{tag} R={r} truncated"
                );
                if r == 0 {
                    at0 = rk;
                }
                if rk > best.1 {
                    best = (r, rk);
                }
                let c_cap = classes.partition_point(|c| c.a <= (k_max - r).div_euclid(2));
                let ni: usize = classes[..c_cap].iter().map(|c| c.members.len()).sum();
                if ni > 0 {
                    let rk = slice(&all[..ni], r, false);
                    assert_eq!(
                        masked_slice_rank(&classes[..c_cap], r, UNBOUNDED.0, UNBOUNDED.1, fp),
                        rk,
                        "{tag} R={r} interior"
                    );
                    if rk > best_int.1 {
                        best_int = (r, rk, ni);
                    }
                }
                if !zp.is_empty() {
                    let rk = slice(&zp, r, true);
                    assert_eq!(
                        masked_slice_rank(&classes_zp, r, 0, k_max, fp),
                        rk,
                        "{tag} R={r} fiber"
                    );
                    if best_zp.is_none_or(|(_, m, _)| rk > m) {
                        best_zp = Some((r, rk, zp.len()));
                    }
                }
            }
            let rec = run_test_b_case(b, k_max, p);
            assert_eq!(rec.n_profiles, n, "{tag}");
            assert_eq!(rec.pair_poly_span_rank, span_rank, "{tag}");
            assert_eq!(rec.slice_e_eq_k_rank, rk_k, "{tag}");
            assert_eq!(rec.max_fixed_e_slice_rank, max_e, "{tag}");
            assert_eq!(rec.joint_rank, joint_rank, "{tag}");
            assert_eq!(rec.slice_r_eq_0_rank, at0, "{tag}");
            assert_eq!(rec.max_fixed_r_slice_rank, best, "{tag}");
            assert_eq!(rec.interior_untruncated_max_r_rank, best_int, "{tag}");
            assert_eq!(rec.zero_residue_fiber_max_r_rank, best_zp, "{tag}");
            assert!(rec.max_fixed_e_slice_rank <= km + 1, "{tag}");
            println!(
                "explicit check ok: {tag}: profiles={n} span={span_rank} rk(E=K)={rk_k} maxE={max_e} joint={joint_rank} maxR=({},{}) interior=({},{},{}) fiber={:?}",
                best.0, best.1, best_int.0, best_int.1, best_int.2, best_zp
            );
        }
    }

    /// Extra cells that are informative but were not part of the original
    /// sweep (run with `-- --ignored`): mixed-residue contiguous grids and the
    /// `(2b, 4b)` indistinguishable pair.
    #[test]
    #[ignore = "extended Test A cells: mixed-residue contiguous grids and the (2b, 4b) indistinguishable pair"]
    fn test_a_extended_cells() {
        let q_budget: u64 = 1_200_000_000;
        let mut specs: Vec<TestASpec> = Vec::new();
        for b in [3i64, 5] {
            let g5 = [-2i64, -1, 0, 1, 2];
            for k_max in [4i64, 8, 12] {
                for c in [0i64, 1, 2] {
                    specs.push(sweep_spec(
                        b,
                        k_max,
                        c,
                        &g5,
                        "[-2,2]^4",
                        WeightFamily::AsymmetricKandNu,
                        false,
                    ));
                    specs.push(sweep_spec(
                        b,
                        k_max,
                        c,
                        &g5,
                        "[-2,2]^4",
                        WeightFamily::AsymmetricKandNu,
                        true,
                    ));
                }
            }
            // grid containing the pair (2b, 4b): same residue, parity and sign
            // for all shifts |s| <= 1
            let g_dev = [0, b, 2 * b, 4 * b];
            for k_max in [4i64, 8] {
                for c in [0i64, 1] {
                    specs.push(sweep_spec(
                        b,
                        k_max,
                        c,
                        &g_dev,
                        "{0,b,2b,4b}^4",
                        WeightFamily::AsymmetricKandNuParitySign,
                        true,
                    ));
                }
            }
        }
        let jobs: Vec<_> = specs
            .into_iter()
            .map(|sp| {
                let weight = test_a_cell_weight(&sp);
                (weight, move || {
                    let rec = run_test_a(&sp, &PRIMES, q_budget);
                    format_test_a(&rec)
                })
            })
            .collect();
        println!("\n=== TEST A4 (extended cells, ignored by default): KandNu on [-2,2]^4 and KandNuParitySign on {{0,b,2b,4b}}^4 ===");
        println!("{TEST_A_HEADER}");
        for r in run_jobs_weighted(jobs, worker_threads()) {
            println!("{r}");
        }
    }
}
