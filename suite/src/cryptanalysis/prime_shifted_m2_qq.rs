//! Shifted-m2 quadratic-quotient Horner for split-graph `m = 3` all-8 decomposition.
//!
//! Pigeonhole: among the three signs of `e1 P1 + e2 P2 + e3 P3 = R` two coincide, so after moving
//! the minority (or any, when all agree) point across, the relation is a SAME-SIGN `m = 2`
//! relation on the shifted target `Q = R + s P_k`. A same-sign `m = 2` solve is a Horner
//! reduction of `h(x)` modulo the residual quadratic `L_mu` of the secant through `-Q` plus a
//! univariate pseudo-GCD in the slope `mu` -- no bivariate resultant.
//!
//! Std-only and zero-dependency so the standalone crate under
//! `research/prime_field_shifted_m2_qq_20261213/native/shifted-m2-qq/` can `#[path]`-include it.
//! Every field operation is counted in [`Ops`] (add/sub/neg, mul, inv separately); square roots
//! are charged a flat [`SQRT_MUL_CHARGE`] multiplications (the root itself is computed uncounted).
//! Numbers produced with this module are unverified assertions (`[pcc:unverified]`).
#![allow(dead_code, clippy::too_many_arguments, clippy::needless_range_loop, clippy::type_complexity, clippy::manual_is_multiple_of)]

use std::collections::{BTreeSet, HashMap};

/// Flat multiplication charge for one modular square root (Tonelli-Shanks/exponentiation).
pub const SQRT_MUL_CHARGE: u64 = 20;
/// One relation: sorted factor-base indices and their signs.
pub type Rel2 = ([usize; 2], [i8; 2]);
pub type Rel3 = ([usize; 3], [i8; 3]);

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Ops {
    pub adds: u64,
    pub muls: u64,
    pub invs: u64,
}

impl Ops {
    /// Charged total: adds + muls + invs (PR #2755 convention).
    pub fn total_eq(&self) -> u64 {
        self.adds + self.muls + self.invs
    }
    /// Mul-equivalent: muls + 10 * invs.
    pub fn mul_eq(&self) -> u64 {
        self.muls + 10 * self.invs
    }
    pub fn merge(&mut self, o: Ops) {
        self.adds += o.adds;
        self.muls += o.muls;
        self.invs += o.invs;
    }
}
#[derive(Clone, Copy)]
pub struct Fp {
    pub p: u64,
}

impl Fp {
    #[inline]
    pub fn add(self, a: u64, b: u64, ops: &mut Ops) -> u64 {
        ops.adds += 1;
        let s = a + b;
        if s >= self.p { s - self.p } else { s }
    }
    #[inline]
    pub fn sub(self, a: u64, b: u64, ops: &mut Ops) -> u64 {
        ops.adds += 1;
        if a >= b { a - b } else { a + self.p - b }
    }
    #[inline]
    pub fn neg(self, a: u64, ops: &mut Ops) -> u64 {
        ops.adds += 1;
        if a == 0 { 0 } else { self.p - a }
    }
    #[inline]
    pub fn mul(self, a: u64, b: u64, ops: &mut Ops) -> u64 {
        ops.muls += 1;
        ((a as u128 * b as u128) % self.p as u128) as u64
    }
    pub fn pow(self, mut b: u64, mut e: u64, ops: &mut Ops) -> u64 {
        let mut r = 1u64;
        b %= self.p;
        while e > 0 {
            if e & 1 == 1 { r = self.mul(r, b, ops); }
            b = self.mul(b, b, ops);
            e >>= 1;
        }
        r
    }
    pub fn inv(self, a: u64, ops: &mut Ops) -> u64 {
        assert_ne!(a % self.p, 0, "inv(0)");
        ops.invs += 1;
        // Extended Euclidean algorithm
        let (mut t, mut new_t) = (0i128, 1i128);
        let (mut r, mut new_r) = (self.p as i128, (a % self.p) as i128);
        while new_r != 0 {
            let q = r / new_r;
            let tmp_t = t - q * new_t; t = new_t; new_t = tmp_t;
            let tmp_r = r - q * new_r; r = new_r; new_r = tmp_r;
        }
        if t < 0 { t += self.p as i128; }
        t as u64
    }
}

pub fn modpow_raw(mut b: u64, mut e: u64, m: u64) -> u64 {
    let mut r = 1u64;
    b %= m;
    while e > 0 {
        if e & 1 == 1 { r = ((r as u128 * b as u128) % m as u128) as u64; }
        b = ((b as u128 * b as u128) % m as u128) as u64;
        e >>= 1;
    }
    r
}

pub fn sqrt_mod_raw(a: u64, p: u64) -> Option<u64> {
    let a = a % p;
    if a == 0 { return Some(0); }
    if modpow_raw(a, (p - 1) / 2, p) != 1 { return None; }
    if p % 4 == 3 { return Some(modpow_raw(a, (p + 1) / 4, p)); }
    let mut q = p - 1;
    let mut s = 0u32;
    while q % 2 == 0 { q /= 2; s += 1; }
    let mut z = 2u64;
    while modpow_raw(z, (p - 1) / 2, p) != p - 1 { z += 1; }
    let (mut m, mut c, mut t, mut r) = (s, modpow_raw(z, q, p), modpow_raw(a, q, p), modpow_raw(a, q.div_ceil(2), p));
    while t != 1 {
        let mut i = 1u32;
        let mut tmp = (t * t) % p;
        while tmp != 1 { tmp = (tmp * tmp) % p; i += 1; }
        let b = modpow_raw(c, 1u64 << (m - i - 1), p);
        m = i; c = (b * b) % p; t = (t * c) % p; r = (r * b) % p;
    }
    Some(r)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pt { Inf, Aff(u64, u64) }

#[derive(Clone, Copy)]
pub struct Curve { pub p: u64, pub a: u64, pub b: u64, pub r: u64 }

impl Curve {
    pub fn fp(self) -> Fp { Fp { p: self.p } }
    pub fn neg(self, q: Pt, ops: &mut Ops) -> Pt {
        match q {
            Pt::Inf => Pt::Inf,
            Pt::Aff(x, y) => Pt::Aff(x, self.fp().neg(y, ops)),
        }
    }
    pub fn add(self, p1: Pt, p2: Pt, ops: &mut Ops) -> Pt {
        let f = self.fp();
        match (p1, p2) {
            (Pt::Inf, q) | (q, Pt::Inf) => q,
            (Pt::Aff(x1, y1), Pt::Aff(x2, y2)) => {
                if x1 == x2 {
                    if f.add(y1, y2, ops) == 0 { return Pt::Inf; }
                    let x1sq = f.mul(x1, x1, ops);
                    let t = f.add(f.add(x1sq, x1sq, ops), x1sq, ops);
                    let num = f.add(t, self.a, ops);
                    let den = f.add(y1, y1, ops);
                    let lam = f.mul(num, f.inv(den, ops), ops);
                    let l2 = f.mul(lam, lam, ops);
                    let x3 = f.sub(f.sub(l2, x1, ops), x2, ops);
                    let y3 = f.sub(f.mul(lam, f.sub(x1, x3, ops), ops), y1, ops);
                    Pt::Aff(x3, y3)
                } else {
                    let num = f.sub(y2, y1, ops);
                    let den = f.sub(x2, x1, ops);
                    let lam = f.mul(num, f.inv(den, ops), ops);
                    let l2 = f.mul(lam, lam, ops);
                    let x3 = f.sub(f.sub(l2, x1, ops), x2, ops);
                    let y3 = f.sub(f.mul(lam, f.sub(x1, x3, ops), ops), y1, ops);
                    Pt::Aff(x3, y3)
                }
            }
        }
    }
    pub fn mul(self, mut k: u64, mut base: Pt, ops: &mut Ops) -> Pt {
        let mut acc = Pt::Inf;
        while k > 0 {
            if k & 1 == 1 { acc = self.add(acc, base, ops); }
            base = self.add(base, base, ops);
            k >>= 1;
        }
        acc
    }
}

// ---------------------------------------------------------------------------
// Univariate polynomial arithmetic over F_p (exact counted ops)
// ---------------------------------------------------------------------------
pub fn poly_trim(a: &mut Vec<u64>) {
    while a.last() == Some(&0) { a.pop(); }
}

pub fn poly_add(a: &[u64], b: &[u64], f: Fp, ops: &mut Ops) -> Vec<u64> {
    let n = a.len().max(b.len());
    let mut r = vec![0u64; n];
    for i in 0..n {
        let av = if i < a.len() { a[i] } else { 0 };
        let bv = if i < b.len() { b[i] } else { 0 };
        r[i] = f.add(av, bv, ops);
    }
    poly_trim(&mut r);
    r
}

pub fn poly_sub(a: &[u64], b: &[u64], f: Fp, ops: &mut Ops) -> Vec<u64> {
    let n = a.len().max(b.len());
    let mut r = vec![0u64; n];
    for i in 0..n {
        let av = if i < a.len() { a[i] } else { 0 };
        let bv = if i < b.len() { b[i] } else { 0 };
        r[i] = f.sub(av, bv, ops);
    }
    poly_trim(&mut r);
    r
}

pub fn poly_mul(a: &[u64], b: &[u64], f: Fp, ops: &mut Ops) -> Vec<u64> {
    if a.is_empty() || b.is_empty() { return vec![]; }
    let mut r = vec![0u64; a.len() + b.len() - 1];
    for (i, &ai) in a.iter().enumerate() {
        if ai == 0 { continue; }
        for (j, &bj) in b.iter().enumerate() {
            if bj == 0 { continue; }
            let pr = f.mul(ai, bj, ops);
            r[i + j] = f.add(r[i + j], pr, ops);
        }
    }
    poly_trim(&mut r);
    r
}

pub fn poly_eval(a: &[u64], x: u64, f: Fp, ops: &mut Ops) -> u64 {
    let mut r = 0u64;
    for &c in a.iter().rev() {
        r = f.add(f.mul(r, x, ops), c, ops);
    }
    r
}

pub fn poly_rem(a: &[u64], b: &[u64], f: Fp, ops: &mut Ops) -> Vec<u64> {
    let mut r = a.to_vec();
    poly_trim(&mut r);
    if b.is_empty() { panic!("div by 0"); }
    let db = b.len() - 1;
    let inv_lc = if b[db] == 1 { 1 } else { f.inv(b[db], ops) };
    while r.len() > db {
        let dr = r.len() - 1;
        let lc = r[dr];
        let q = if inv_lc == 1 { lc } else { f.mul(lc, inv_lc, ops) };
        let shift = dr - db;
        for j in 0..=db {
            let pr = f.mul(q, b[j], ops);
            r[shift + j] = f.sub(r[shift + j], pr, ops);
        }
        poly_trim(&mut r);
    }
    r
}

/// Inversion-free pseudo-GCD over F_p[m] (matching PR #2755's upoly_pseudogcd!)
pub fn poly_pseudogcd(mut a: Vec<u64>, mut b: Vec<u64>, f: Fp, ops: &mut Ops) -> Vec<u64> {
    poly_trim(&mut a);
    poly_trim(&mut b);
    while !b.is_empty() {
        if a.len() < b.len() { std::mem::swap(&mut a, &mut b); }

        let db = b.len() - 1;
        if db == 0 { return vec![1]; }
        let lc_b = b[db];
        while a.len() > db {
            let cur_d = a.len() - 1;
            let lc_a = a[cur_d];
            let shift = cur_d - db;
            // a <- lc_b * a - lc_a * x^shift * b
            for i in 0..cur_d {
                a[i] = f.mul(a[i], lc_b, ops);
            }
            a[cur_d] = 0;
            for j in 0..db {
                let pr = f.mul(lc_a, b[j], ops);
                a[shift + j] = f.sub(a[shift + j], pr, ops);
            }
            poly_trim(&mut a);
        }
        std::mem::swap(&mut a, &mut b);
    }
    if !a.is_empty() {
        let lc = *a.last().unwrap();
        if lc != 1 {
            let inv = f.inv(lc, ops);
            for c in &mut a { *c = f.mul(*c, inv, ops); }
        }
    }
    a
}

/// Cantor-Zassenhaus root finding for squarefree poly over F_p (exact counted ops)
pub fn poly_powmod_x(exp: u64, m: &[u64], f: Fp, ops: &mut Ops) -> Vec<u64> {
    let mut res = vec![1u64];
    let mut base = vec![0u64, 1u64];
    base = poly_rem(&base, m, f, ops);
    let mut e = exp;
    while e > 0 {
        if e & 1 == 1 {
            let prod = poly_mul(&res, &base, f, ops);
            res = poly_rem(&prod, m, f, ops);
        }
        let sq = poly_mul(&base, &base, f, ops);
        base = poly_rem(&sq, m, f, ops);
        e >>= 1;
    }
    res
}

pub fn poly_deriv(a: &[u64], f: Fp, ops: &mut Ops) -> Vec<u64> {
    if a.len() <= 1 { return vec![]; }
    let mut r = Vec::with_capacity(a.len() - 1);
    for i in 1..a.len() {
        r.push(f.mul(a[i], (i as u64) % f.p, ops));
    }
    poly_trim(&mut r);
    r
}

pub fn poly_roots(g_in: &[u64], f: Fp, ops: &mut Ops) -> Vec<u64> {
    let mut g = g_in.to_vec();
    poly_trim(&mut g);
    if g.len() <= 1 { return vec![]; }
    // Restrict to F_p roots via gcd(g, x^p - x), then make strictly squarefree via g / gcd(g, g')
    let xp = poly_powmod_x(f.p, &g, f, ops);
    let xpx = poly_sub(&xp, &[0, 1], f, ops);
    let mut s = if xpx.is_empty() { g } else { poly_pseudogcd(g, xpx, f, ops) };
    if s.len() > 2 {
        let ds = poly_deriv(&s, f, ops);
        if !ds.is_empty() {
            let g_sq = poly_pseudogcd(s.clone(), ds, f, ops);
            if g_sq.len() > 1 {
                s = poly_div_exact(&s, &g_sq, f, ops);
            }
        }
    }
    let mut roots = Vec::new();
    if s.len() <= 1 { return roots; }
    // Handle root 0
    if s[0] == 0 {
        roots.push(0);
        s.remove(0);
    }
    let mut stack = vec![s];
    let mut shift = 1u64;
    while let Some(cur) = stack.pop() {
        if cur.len() <= 1 { continue; }
        if cur.len() == 2 {
            // c0 + c1*x = 0 -> x = -c0 / c1
            let r = f.mul(f.neg(cur[0], ops), f.inv(cur[1], ops), ops);
            roots.push(r);
            continue;
        }
        if cur.len() == 3 {
            // Quadratic formula
            let (c, b, a) = (cur[0], cur[1], cur[2]);
            let disc = f.sub(f.mul(b, b, ops), f.mul(4 % f.p, f.mul(a, c, ops), ops), ops);
            if let Some(sq) = sqrt_mod_raw(disc, f.p) {
                ops.muls += 20; // conservative sqrt charge
                let inv2a = f.inv(f.add(a, a, ops), ops);
                let nb = f.neg(b, ops);
                roots.push(f.mul(f.add(nb, sq, ops), inv2a, ops));
                if sq != 0 {
                    roots.push(f.mul(f.sub(nb, sq, ops), inv2a, ops));
                }
            }
            continue;
        }
        // Split via ((x + shift)^{(p-1)/2} - 1) mod cur
        let mut base = vec![shift % f.p, 1];
        shift += 1;
        let mut res = vec![1u64];
        let mut e = (f.p - 1) / 2;
        while e > 0 {
            if e & 1 == 1 {
                let prod = poly_mul(&res, &base, f, ops);
                res = poly_rem(&prod, &cur, f, ops);
            }
            let sq = poly_mul(&base, &base, f, ops);
            base = poly_rem(&sq, &cur, f, ops);
            e >>= 1;
        }
        let h = poly_sub(&res, &[1], f, ops);
        let d = poly_pseudogcd(cur.clone(), h, f, ops);
        if d.len() > 1 && d.len() < cur.len() {
            // exact quotient cur / d
            let mut rem = cur;
            let dd = d.len() - 1;
            let inv_lc = f.inv(d[dd], ops);
            let mut q = vec![0u64; rem.len() - dd];
            while rem.len() > dd {
                let dr = rem.len() - 1;
                let coeff = f.mul(rem[dr], inv_lc, ops);
                let sh = dr - dd;
                q[sh] = coeff;
                for j in 0..=dd {
                    let pr = f.mul(coeff, d[j], ops);
                    rem[sh + j] = f.sub(rem[sh + j], pr, ops);
                }
                poly_trim(&mut rem);
            }
            stack.push(d);
            stack.push(q);
        } else {
            stack.push(cur);
        }
    }
    roots.sort_unstable();
    roots.dedup();
    roots
}

// ---------------------------------------------------------------------------
// Split-graph construction (exact h(x)^2 - f(x) = lc * prod(x - v))
// ---------------------------------------------------------------------------
pub struct SplitGraph {
    pub curve: Curve,
    pub d: usize,
    pub h: Vec<u64>,           // degree d
    pub xs: Vec<u64>,          // 2d distinct abscissae
    pub ys: Vec<u64>,          // h(xs[i]) (positive branch y-coordinate)
    pub x_to_idx: HashMap<u64, usize>,
}

/// Exact Lagrange interpolation of degree <= d polynomial through d+1 points (xs[i], ys[i])
pub fn lagrange_interp(xs: &[u64], ys: &[u64], f: Fp, ops: &mut Ops) -> Vec<u64> {
    let n = xs.len();
    let mut res = vec![0u64; n];
    for i in 0..n {
        // Build basis poly prod_{j!=i} (x - xs[j]) and denom prod_{j!=i} (xs[i] - xs[j])
        let mut basis = vec![1u64];
        let mut denom = 1u64;
        for j in 0..n {
            if i == j { continue; }
            let neg_xj = f.neg(xs[j], ops);
            basis = poly_mul(&basis, &[neg_xj, 1], f, ops);
            let d = f.sub(xs[i], xs[j], ops);
            denom = f.mul(denom, d, ops);
        }
        let scale = f.mul(ys[i], f.inv(denom, ops), ops);
        for k in 0..basis.len() {
            let pr = f.mul(basis[k], scale, ops);
            res[k] = f.add(res[k], pr, ops);
        }
    }
    poly_trim(&mut res);
    res
}

/// Exact polynomial division a / b assuming b divides a
pub fn poly_div_exact(a: &[u64], b: &[u64], f: Fp, ops: &mut Ops) -> Vec<u64> {
    let mut r = a.to_vec();
    poly_trim(&mut r);
    let db = b.len() - 1;
    let inv_lc = if b[db] == 1 { 1 } else { f.inv(b[db], ops) };
    let mut q = vec![0u64; r.len() - db];
    while r.len() > db {
        let dr = r.len() - 1;
        let coeff = if inv_lc == 1 { r[dr] } else { f.mul(r[dr], inv_lc, ops) };
        let sh = dr - db;
        q[sh] = coeff;
        for j in 0..=db {
            let pr = f.mul(coeff, b[j], ops);
            r[sh + j] = f.sub(r[sh + j], pr, ops);
        }
        poly_trim(&mut r);
    }
    debug_assert!(r.is_empty(), "non-exact division");
    poly_trim(&mut q);
    q
}

pub fn build_split_graph(curve: Curve, d: usize, seed: u64) -> (SplitGraph, Ops) {
    let mut ops = Ops::default();
    let f = curve.fp();
    // Sublinear-p nodal-quotient split-graph builder (matching PR #2755 Track 3!):
    // Sample d+1 curve points (x_i, +-y_i), interpolate degree-d h(x) through them,
    // divide (h(x)^2 - f(x)) by N(x) = prod(x - x_i) -> nodal quotient R(x) of degree d-1,
    // check Frobenius splitting x^p == x (mod R(x))! Splits with prob ~1/(d-1)! (~1/24 at d=5).
    let mut state = seed ^ 0x9e3779b97f4a7c15;
    let mut next_u64 = || -> u64 {
        state = state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    };
    let f_poly = vec![curve.b, curve.a, 0, 1];
    loop {
        // Pick d+1 distinct curve points via deterministic x probing (O(d), zero O(p) scan!)
        let mut node_xs = Vec::with_capacity(d + 1);
        let mut node_ys = Vec::with_capacity(d + 1);
        while node_xs.len() < d + 1 {
            let x = next_u64() % curve.p;
            if node_xs.contains(&x) { continue; }
            let fx = f.add(f.add(f.mul(f.mul(x, x, &mut ops), x, &mut ops), f.mul(curve.a, x, &mut ops), &mut ops), curve.b, &mut ops);
            if let Some(y) = sqrt_mod_raw(fx, curve.p) {
                ops.muls += 15;
                if y != 0 {
                    node_xs.push(x);
                    node_ys.push(y);
                }
            }
        }
        // Build N(x) = prod(x - node_xs[i])
        let mut n_poly = vec![1u64];
        for &x in &node_xs {
            let nx = f.neg(x, &mut ops);
            n_poly = poly_mul(&n_poly, &[nx, 1], f, &mut ops);
        }
        // Try up to min(64, 2^d) sign flips on node_ys (first sign fixed +1 by symmetry)
        let n_flips = (1usize << d).min(64);
        for mask in 0..n_flips {
            let mut ys_signed = Vec::with_capacity(d + 1);
            ys_signed.push(node_ys[0]);
            for i in 1..=d {
                if (mask >> (i - 1)) & 1 == 1 {
                    ys_signed.push(f.neg(node_ys[i], &mut ops));
                } else {
                    ys_signed.push(node_ys[i]);
                }
            }
            let h = lagrange_interp(&node_xs, &ys_signed, f, &mut ops);
            if h.len() != d + 1 { continue; }
            let h2 = poly_mul(&h, &h, f, &mut ops);
            let diff = poly_sub(&h2, &f_poly, f, &mut ops);
            if diff.len() != 2 * d + 1 { continue; }
            let r_quot = poly_div_exact(&diff, &n_poly, f, &mut ops);
            if r_quot.len() != d { continue; }
            // Fast Frobenius split check on degree-(d-1) nodal quotient R(x)
            let xp = poly_powmod_x(curve.p, &r_quot, f, &mut ops);
            let xpx = poly_sub(&xp, &[0, 1], f, &mut ops);
            if !xpx.is_empty() { continue; }
            let extra_xs = poly_roots(&r_quot, f, &mut ops);
            if extra_xs.len() != d - 1 { continue; }
            // Combine & verify 2d distinct non-2-torsion roots
            let mut xs = node_xs.clone();
            let mut ok = true;
            for x in extra_xs {
                if xs.contains(&x) { ok = false; break; }
                xs.push(x);
            }
            if !ok || xs.len() != 2 * d { continue; }
            xs.sort_unstable();
            let mut ys = Vec::with_capacity(2 * d);
            for &x in &xs {
                let y = poly_eval(&h, x, f, &mut ops);
                if y == 0 { ok = false; break; }
                ys.push(y);
            }
            if !ok { continue; }
            let mut x_to_idx = HashMap::new();
            for (i, &x) in xs.iter().enumerate() { x_to_idx.insert(x, i); }
            return (SplitGraph { curve, d, h, xs, ys, x_to_idx }, ops);
        }
    }
}

/// Horner reduction of `h(x)` modulo `x^2 - P(mu) x - S(mu)` (the residual quadratic of the secant
/// through `-Q`), `P = mu^2 - xQ`, `S = -(xQ^2 + a) - 2 yQ mu - xQ mu^2`. Returns `(P, S, r1, r0)`
/// with `h(x) = r1(mu) x + r0(mu)` modulo that quadratic; `deg_mu r1, r0 <= 2(d-1)`.
pub fn horner_quotient(sg: &SplitGraph, xq: u64, yq: u64, ops: &mut Ops) -> (Vec<u64>, Vec<u64>, Vec<u64>, Vec<u64>) {
    let f = sg.curve.fp();
    let d = sg.d;
    let p_poly = vec![f.neg(xq, ops), 0, 1];
    let xq2_a = f.add(f.mul(xq, xq, ops), sg.curve.a, ops);
    let two_yq = f.add(yq, yq, ops);
    let s_poly = vec![f.neg(xq2_a, ops), f.neg(two_yq, ops), f.neg(xq, ops)];
    let mut r1: Vec<u64> = vec![];
    let mut r0: Vec<u64> = vec![sg.h[d]];
    for k in (0..d).rev() {
        let new_r1 = poly_add(&poly_mul(&r1, &p_poly, f, ops), &r0, f, ops);
        let mut new_r0 = poly_mul(&r1, &s_poly, f, ops);
        if sg.h[k] != 0 {
            if new_r0.is_empty() { new_r0.push(sg.h[k]); } else { new_r0[0] = f.add(new_r0[0], sg.h[k], ops); }
        }
        poly_trim(&mut new_r0);
        r1 = new_r1;
        r0 = new_r0;
    }
    (p_poly, s_poly, r1, r0)
}


/// Same-sign m=2 by quadratic-quotient Horner on target `q`: returns `(i1, i2, eps)`, `i1 < i2`,
/// with `eps P_i1 + eps P_i2 = q`. One Horner pass serves BOTH eps (r0, r1 are eps-free).
pub fn solve_m2_same_sign_qq(
    sg: &SplitGraph,
    q: Pt,
    ops: &mut Ops,
) -> Vec<(usize, usize, i8)> {
    // Returns list of (idx1, idx2, eps) with idx1 < idx2, eps in {+1, -1}
    // such that eps*P_{idx1} + eps*P_{idx2} = q.
    let (xq, yq) = match q {
        Pt::Inf => return vec![],
        Pt::Aff(x, y) => (x, y),
    };
    let f = sg.curve.fp();
    let (p_poly, s_poly, r1, r0) = horner_quotient(sg, xq, yq, ops);
    let mut out = Vec::new();
    for eps in [1i8, -1i8] {
        // Branch eps: eps*(r1*x + r0) - m*x + (m*xQ + yQ) == 0
        // If eps == +1: g1 = r1 - m,  g0 = r0 + yQ + xQ*m
        // If eps == -1: g1 = r1 + m,  g0 = r0 - yQ - xQ*m  (multiplying by -1)
        let g1 = if eps == 1 {
            poly_sub(&r1, &[0, 1], f, ops)
        } else {
            poly_add(&r1, &[0, 1], f, ops)
        };
        let g0 = if eps == 1 {
            poly_add(&r0, &[yq, xq], f, ops)
        } else {
            poly_sub(&r0, &[yq, xq], f, ops)
        };
        let gcd = poly_pseudogcd(g1, g0, f, ops);
        if gcd.len() <= 1 { continue; }
        let ms = poly_roots(&gcd, f, ops);
        for m in ms {
            // Solve x^2 - P(m)*x - S(m) = 0
            let pm = poly_eval(&p_poly, m, f, ops);
            let sm = poly_eval(&s_poly, m, f, ops);
            // disc = pm^2 + 4*sm
            let disc = f.add(f.mul(pm, pm, ops), f.mul(4 % f.p, sm, ops), ops);
            if let Some(sq) = sqrt_mod_raw(disc, f.p) {
                ops.muls += 20;
                if sq == 0 { continue; } // distinct abscissae only
                let inv2 = f.inv(2, ops);
                let x1 = f.mul(f.add(pm, sq, ops), inv2, ops);
                let x2 = f.mul(f.sub(pm, sq, ops), inv2, ops);
                if let (Some(&i1), Some(&i2)) = (sg.x_to_idx.get(&x1), sg.x_to_idx.get(&x2)) {
                    let (a, b) = if i1 < i2 { (i1, i2) } else { (i2, i1) };
                    if a != b {
                        // Verify sign on both
                        let y1_line = f.sub(f.mul(m, f.sub(x1, xq, ops), ops), yq, ops);
                        let y1_exp = if eps == 1 { sg.ys[i1] } else { f.neg(sg.ys[i1], ops) };
                        let y2_line = f.sub(f.mul(m, f.sub(x2, xq, ops), ops), yq, ops);
                        let y2_exp = if eps == 1 { sg.ys[i2] } else { f.neg(sg.ys[i2], ops) };
                        if y1_line == y1_exp && y2_line == y2_exp {
                            out.push((a, b, eps));
                        }
                    }
                }
            }
        }
    }
    out
}

/// All four sign branches of m=2 (`U^2 - V^2` divisible by the residual quadratic) in one pass.
pub fn solve_m2_all4_qq(sg: &SplitGraph, q: Pt, ops: &mut Ops) -> BTreeSet<([usize; 2], [i8; 2])> {
    let (xq, yq) = match q {
        Pt::Inf => return BTreeSet::new(),
        Pt::Aff(x, y) => (x, y),
    };
    let f = sg.curve.fp();
    let (p_poly, s_poly, r1, r0) = horner_quotient(sg, xq, yq, ops);
    // 1. Same-sign branches via degree-(2d-2) GCD (fast!)
    let mut rels: BTreeSet<([usize; 2], [i8; 2])> = BTreeSet::new();
    let check_m = |m: u64, ops: &mut Ops, rels: &mut BTreeSet<([usize; 2], [i8; 2])>| {
        let pm = poly_eval(&p_poly, m, f, ops);
        let sm = poly_eval(&s_poly, m, f, ops);
        let disc = f.add(f.mul(pm, pm, ops), f.mul(4 % f.p, sm, ops), ops);
        if let Some(sq) = sqrt_mod_raw(disc, f.p) {
            ops.muls += 20;
            if sq == 0 { return; }
            let inv2 = f.inv(2, ops);
            let x1 = f.mul(f.add(pm, sq, ops), inv2, ops);
            let x2 = f.mul(f.sub(pm, sq, ops), inv2, ops);
            if let (Some(&i1), Some(&i2)) = (sg.x_to_idx.get(&x1), sg.x_to_idx.get(&x2)) {
                if i1 == i2 { return; }
                let y1_l = f.sub(f.mul(m, f.sub(x1, xq, ops), ops), yq, ops);
                let y2_l = f.sub(f.mul(m, f.sub(x2, xq, ops), ops), yq, ops);
                let s1 = if y1_l == sg.ys[i1] { 1 } else if y1_l == f.neg(sg.ys[i1], ops) { -1 } else { 0 };
                let s2 = if y2_l == sg.ys[i2] { 1 } else if y2_l == f.neg(sg.ys[i2], ops) { -1 } else { 0 };
                if s1 != 0 && s2 != 0 {
                    if i1 < i2 { rels.insert(([i1, i2], [s1, s2])); }
                    else { rels.insert(([i2, i1], [s2, s1])); }
                }
            }
        }
    };

    let c_poly = vec![yq, xq];
    let r1_sq = poly_mul(&r1, &r1, f, ops);
    let r1_sq_m2 = poly_sub(&r1_sq, &[0, 0, 1], f, ops);
    let r1_r0 = poly_mul(&r1, &r0, f, ops);
    let m_c = poly_mul(&[0, 1], &c_poly, f, ops);
    let sum_mc = poly_add(&r1_r0, &m_c, f, ops);
    let two_sum_mc = poly_add(&sum_mc, &sum_mc, f, ops);
    let e1 = poly_add(&poly_mul(&r1_sq_m2, &p_poly, f, ops), &two_sum_mc, f, ops);

    let r0_sq = poly_mul(&r0, &r0, f, ops);
    let c_sq = poly_mul(&c_poly, &c_poly, f, ops);
    let e0 = poly_add(&poly_mul(&r1_sq_m2, &s_poly, f, ops), &poly_sub(&r0_sq, &c_sq, f, ops), f, ops);

    let gcd = poly_pseudogcd(e1, e0, f, ops);
    if gcd.len() > 1 {
        let ms = poly_roots(&gcd, f, ops);
        for m in ms {
            check_m(m, ops, &mut rels);
        }
    }
    rels
}

/// All 8 sign branches of split-graph m=3 by shifting the target by each of the 2d points, both signs.
/// Denominators `x_k - x_R` share one Montgomery batch inversion; `x_k == x_R` uses the generic add.
pub fn solve_m3_all8_shifted_m2(sg: &SplitGraph, r_pt: Pt, ops: &mut Ops) -> BTreeSet<([usize; 3], [i8; 3])> {
    let (xr, yr) = match r_pt {
        Pt::Inf => return BTreeSet::new(),
        Pt::Aff(x, y) => (x, y),
    };
    let f = sg.curve.fp();
    let m_pts = sg.xs.len(); // 2d
    let mut rels: BTreeSet<([usize; 3], [i8; 3])> = BTreeSet::new();

    // Handle dx == 0 (doubling Q = R +- P_k when x_k == x_R) and batch-invert dx != 0
    let mut valid_k = Vec::with_capacity(m_pts);
    let mut diffs = Vec::with_capacity(m_pts);
    let mut same_x_k = Vec::new();
    for k in 0..m_pts {
        let dx = f.sub(sg.xs[k], xr, ops);
        if dx != 0 {
            valid_k.push(k);
            diffs.push(dx);
        } else {
            same_x_k.push(k);
        }
    }

    for &k in &same_x_k {
        for s3 in [1i8, -1i8] {
            let pk_add = Pt::Aff(sg.xs[k], if s3 == 1 { f.neg(sg.ys[k], ops) } else { sg.ys[k] });
            let q = sg.curve.add(r_pt, pk_add, ops);
            if q == Pt::Inf { continue; }
            let hits = solve_m2_same_sign_qq(sg, q, ops);
            for (i1, i2, eps) in hits {
                if i1 == k || i2 == k { continue; }
                let mut arr = [(i1, eps), (i2, eps), (k, s3)];
                arr.sort_by_key(|t| t.0);
                rels.insert(([arr[0].0, arr[1].0, arr[2].0], [arr[0].1, arr[1].1, arr[2].1]));
            }
        }
    }

    if valid_k.is_empty() { return rels; }

    let mut pref = Vec::with_capacity(diffs.len());
    let mut acc = 1u64;
    for &dx in &diffs {
        pref.push(acc);
        acc = f.mul(acc, dx, ops);
    }
    let mut inv_acc = f.inv(acc, ops);
    let mut inv_diffs = vec![0u64; diffs.len()];
    for i in (0..diffs.len()).rev() {
        inv_diffs[i] = f.mul(inv_acc, pref[i], ops);
        inv_acc = f.mul(inv_acc, diffs[i], ops);
    }

    for (pos, &k) in valid_k.iter().enumerate() {
        let xk = sg.xs[k];
        let yk = sg.ys[k];
        let inv_dx = inv_diffs[pos];

        // s3 = +1 => Q = R - P_k = R + (xk, -yk)
        // s3 = -1 => Q = R + P_k = R + (xk, +yk)
        for s3 in [1i8, -1i8] {
            let y_add = if s3 == 1 { f.neg(yk, ops) } else { yk };
            let lam = f.mul(f.sub(y_add, yr, ops), inv_dx, ops);
            let xq = f.sub(f.sub(f.mul(lam, lam, ops), xr, ops), xk, ops);
            let yq = f.sub(f.mul(lam, f.sub(xr, xq, ops), ops), yr, ops);
            let q = Pt::Aff(xq, yq);

            let hits = solve_m2_same_sign_qq(sg, q, ops);
            for (i1, i2, eps) in hits {
                if i1 == k || i2 == k { continue; }
                // Canonicalize triple sorted by index
                let mut arr = [(i1, eps), (i2, eps), (k, s3)];
                arr.sort_by_key(|t| t.0);
                rels.insert(([arr[0].0, arr[1].0, arr[2].0], [arr[0].1, arr[1].1, arr[2].1]));
            }
        }
    }
    rels
}

/// Exhaustive ground-truth relation set (uncounted).
pub fn solve_m3_all8_ground_truth(sg: &SplitGraph, r_pt: Pt) -> BTreeSet<([usize; 3], [i8; 3])> {
    let mut dummy = Ops::default();
    let n = sg.xs.len();
    let mut pts_pos = Vec::with_capacity(n);
    let mut pts_neg = Vec::with_capacity(n);
    for i in 0..n {
        pts_pos.push(Pt::Aff(sg.xs[i], sg.ys[i]));
        pts_neg.push(Pt::Aff(sg.xs[i], (sg.curve.p - sg.ys[i]) % sg.curve.p));
    }
    let mut rels = BTreeSet::new();
    for i in 0..n {
        for j in (i + 1)..n {
            for k in (j + 1)..n {
                for si in [1i8, -1i8] {
                    let pi = if si == 1 { pts_pos[i] } else { pts_neg[i] };
                    for sj in [1i8, -1i8] {
                        let pj = if sj == 1 { pts_pos[j] } else { pts_neg[j] };
                        let s12 = sg.curve.add(pi, pj, &mut dummy);
                        for sk in [1i8, -1i8] {
                            let pk = if sk == 1 { pts_pos[k] } else { pts_neg[k] };
                            if sg.curve.add(s12, pk, &mut dummy) == r_pt {
                                rels.insert(([i, j, k], [si, sj, sk]));
                            }
                        }
                    }
                }
            }
        }
    }
    rels
}

/// Generic MITM / pair-table m=3 baseline (counts EVERY group/field op to compare fairly!)
pub fn build_pair_table_m3(sg: &SplitGraph, ops: &mut Ops) -> HashMap<Pt, Vec<(usize, usize, i8, i8)>> {
    let n = sg.xs.len();
    let mut table: HashMap<Pt, Vec<(usize, usize, i8, i8)>> = HashMap::new();
    for i in 0..n {
        for j in (i + 1)..n {
            for si in [1i8, -1i8] {
                let pi = Pt::Aff(sg.xs[i], if si == 1 { sg.ys[i] } else { sg.curve.p - sg.ys[i] });
                for sj in [1i8, -1i8] {
                    let pj = Pt::Aff(sg.xs[j], if sj == 1 { sg.ys[j] } else { sg.curve.p - sg.ys[j] });
                    let s = sg.curve.add(pi, pj, ops);
                    table.entry(s).or_default().push((i, j, si, sj));
                }
            }
        }
    }
    table
}

pub fn solve_m3_mitm_query(
    sg: &SplitGraph,
    table: &HashMap<Pt, Vec<(usize, usize, i8, i8)>>,
    r_pt: Pt,
    ops: &mut Ops,
) -> BTreeSet<([usize; 3], [i8; 3])> {
    let n = sg.xs.len();
    let mut rels = BTreeSet::new();
    for k in 0..n {
        for sk in [1i8, -1i8] {
            let pk_neg = Pt::Aff(sg.xs[k], if sk == 1 { sg.curve.p - sg.ys[k] } else { sg.ys[k] });
            let rem = sg.curve.add(r_pt, pk_neg, ops);
            if let Some(hits) = table.get(&rem) {
                for &(i, j, si, sj) in hits {
                    if i == k || j == k { continue; }
                    let mut arr = [(i, si), (j, sj), (k, sk)];
                    arr.sort_by_key(|t| t.0);
                    rels.insert(([arr[0].0, arr[1].0, arr[2].0], [arr[0].1, arr[1].1, arr[2].1]));
                }
            }
        }
    }
    rels
}

// ---------------------------------------------------------------------------
// Small helpers
// ---------------------------------------------------------------------------

pub fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2u64;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 1;
    }
    true
}

// ---------------------------------------------------------------------------
// Deterministic seeds: SHA-256 and SplitMix64 (zero dependency)
// ---------------------------------------------------------------------------

/// Frozen experiment root (`SEEDS.json`), used as the ASCII string.
pub const ROOT: &str = "0xa1fc781e4a187d89";

pub fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bitlen = (data.len() as u64) * 8;
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bitlen.to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v[7] = v[6];
            v[6] = v[5];
            v[5] = v[4];
            v[4] = v[3].wrapping_add(t1);
            v[3] = v[2];
            v[2] = v[1];
            v[1] = v[0];
            v[0] = t1.wrapping_add(t2);
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(v[i]);
        }
    }
    let mut out = [0u8; 32];
    for i in 0..8 {
        out[4 * i..4 * i + 4].copy_from_slice(&h[i].to_be_bytes());
    }
    out
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// `u64(SHA256(stream || root || tail)[0..8])`, big-endian (the SEEDS.json derivation rule).
pub fn derive_u64(stream: &str, tail: &str) -> u64 {
    let d = sha256(format!("{stream}{ROOT}{tail}").as_bytes());
    u64::from_be_bytes([d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7]])
}

/// SplitMix64 (version 1: state += 0x9e3779b97f4a7c15, standard finalizer).
pub struct SplitMix64(pub u64);
impl SplitMix64 {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

// ---------------------------------------------------------------------------
// Pinned instances (SEEDS.json)
// ---------------------------------------------------------------------------

/// Curve and generator pinned in `SEEDS.json` (PR #2755 track-4 curves and deterministic `find_curve`).
pub fn pinned_curve(p: u64) -> (Curve, Pt) {
    let (a, b, r, gx, gy) = match p {
        131 => (7, 104, 139, 1, 51),
        149 => (1, 15, 151, 1, 49),
        137 => (1, 17, 157, 0, 90),
        157 => (1, 4, 151, 0, 155),
        1009 => (81, 926, 997, 1, 469),
        4099 => (263, 3596, 4129, 0, 443),
        _ => panic!("no pinned curve for p={p}"),
    };
    (Curve { p, a, b, r }, Pt::Aff(gx, gy))
}

/// Per-cell split-graph seed (`factor_base` stream).
pub fn factor_base_seed(p: u64, d: usize) -> u64 {
    derive_u64("factor_base", &format!(":{p}:{d}"))
}

/// Per-target scalar of an end-to-end cell (`targets` stream); evaluator custody, never enters a solver.
pub fn holdout_scalar(curve: Curve, i: usize) -> u64 {
    1 + derive_u64("targets", &format!(":{}:{}", curve.p, i)) % (curve.r - 1)
}

/// Per-target walk/rho seed (`walk` stream).
pub fn walk_seed(p: u64, d: usize, i: usize) -> u64 {
    derive_u64("walk", &format!(":{p}:{d}:{i}"))
}

// ---------------------------------------------------------------------------
// Counted linear algebra mod the group order r (incremental rank + final Gauss)
// ---------------------------------------------------------------------------

/// Incremental row-echelon basis mod `r`; every reduction operation is counted in `ops`.
pub struct RankBasis {
    pub ncols: usize,
    fr: Fp,
    basis: Vec<(usize, Vec<u64>)>,
    pub rows: Vec<Vec<u64>>,
    pub rhs: Vec<u64>,
    pub ops: Ops,
}

impl RankBasis {
    pub fn new(ncols: usize, r: u64) -> Self {
        RankBasis { ncols, fr: Fp { p: r }, basis: vec![], rows: vec![], rhs: vec![], ops: Ops::default() }
    }
    pub fn rank(&self) -> usize {
        self.basis.len()
    }
    /// Insert a relation row; returns true when it raised the rank.
    pub fn try_add(&mut self, mut row: Vec<u64>, val: u64) -> bool {
        let orig = row.clone();
        let fr = self.fr;
        for (pcol, brow) in self.basis.iter() {
            let fac = row[*pcol];
            if fac != 0 {
                for c in *pcol..self.ncols {
                    let prod = fr.mul(fac, brow[c], &mut self.ops);
                    row[c] = fr.sub(row[c], prod, &mut self.ops);
                }
            }
        }
        if let Some(pcol) = row.iter().position(|&v| v != 0) {
            let inv = fr.inv(row[pcol], &mut self.ops);
            for c in pcol..self.ncols {
                row[c] = fr.mul(row[c], inv, &mut self.ops);
            }
            self.basis.push((pcol, row));
            self.rows.push(orig);
            self.rhs.push(val);
            true
        } else {
            false
        }
    }
}

/// Gauss-Jordan mod prime `r`; unique solution of a full-rank consistent system, counted in `ops`.
pub fn solve_linear_mod_r(mut rows: Vec<Vec<u64>>, mut rhs: Vec<u64>, r: u64, ops: &mut Ops) -> Option<Vec<u64>> {
    let m = rows.len();
    if m == 0 {
        return None;
    }
    let ncols = rows[0].len();
    let fr = Fp { p: r };
    let mut piv_row = 0usize;
    let mut npiv = 0usize;
    for col in 0..ncols {
        let pr = match (piv_row..m).find(|&row| rows[row][col] != 0) {
            Some(x) => x,
            None => continue,
        };
        rows.swap(piv_row, pr);
        rhs.swap(piv_row, pr);
        let inv = fr.inv(rows[piv_row][col], ops);
        for c in col..ncols {
            rows[piv_row][c] = fr.mul(rows[piv_row][c], inv, ops);
        }
        rhs[piv_row] = fr.mul(rhs[piv_row], inv, ops);
        for row in 0..m {
            if row == piv_row || rows[row][col] == 0 {
                continue;
            }
            let fac = rows[row][col];
            for c in col..ncols {
                let prod = fr.mul(fac, rows[piv_row][c], ops);
                rows[row][c] = fr.sub(rows[row][c], prod, ops);
            }
            let prod = fr.mul(fac, rhs[piv_row], ops);
            rhs[row] = fr.sub(rhs[row], prod, ops);
        }
        npiv += 1;
        piv_row += 1;
        if piv_row == ncols {
            break;
        }
    }
    if npiv < ncols {
        return None;
    }
    if rhs[piv_row..m].iter().any(|&v| v != 0) {
        return None;
    }
    Some(rhs[..ncols].to_vec())
}

// ---------------------------------------------------------------------------
// Matched Teske-16 negation-map Pollard rho (coordinate-only, counted)
// ---------------------------------------------------------------------------

/// Returns `(k_hat, steps, ops)`; `ops` includes the 16-entry table setup. Fruitless cycles restart.
pub fn solve_rho(curve: Curve, g: Pt, q: Pt, seed: u64) -> (u64, u64, Ops) {
    let mut ops = Ops::default();
    let r = curve.r;
    let mut sm = SplitMix64(seed);
    let mut step_a = [0u64; 16];
    let mut step_b = [0u64; 16];
    let mut step_p = [Pt::Inf; 16];
    for i in 0..16 {
        step_a[i] = 1 + sm.next() % (r - 1);
        step_b[i] = 1 + sm.next() % (r - 1);
        let p1 = curve.mul(step_a[i], g, &mut ops);
        let p2 = curve.mul(step_b[i], q, &mut ops);
        step_p[i] = curve.add(p1, p2, &mut ops);
    }
    let mut seen: HashMap<u64, (u64, u64, u64)> = HashMap::new();
    let mut cur_a = 1u64;
    let mut cur_b = 1u64;
    let mut cur_p = curve.add(g, q, &mut ops);
    let mut steps = 0u64;
    let mut restarts = 0u64;
    loop {
        steps += 1;
        if let Pt::Aff(x, y) = cur_p {
            let (cy, ca, cb) =
                if y > curve.p / 2 { (curve.p - y, (r - cur_a) % r, (r - cur_b) % r) } else { (y, cur_a, cur_b) };
            if let Some(&(_oy, oa, ob)) = seen.get(&x) {
                let db = (cb + r - ob) % r;
                if db != 0 {
                    let da = (oa + r - ca) % r;
                    let mut inv_ops = Ops::default();
                    let k = ((da as u128 * Fp { p: r }.inv(db, &mut inv_ops) as u128) % r as u128) as u64;
                    ops.merge(inv_ops);
                    return (k, steps, ops);
                }
                restarts += 1;
                cur_a = (1 + restarts * 37) % r;
                cur_b = (1 + restarts * 53) % r;
                let p1 = curve.mul(cur_a, g, &mut ops);
                let p2 = curve.mul(cur_b, q, &mut ops);
                cur_p = curve.add(p1, p2, &mut ops);
                continue;
            }
            seen.insert(x, (cy, ca, cb));
            let idx = (x as usize) & 15;
            cur_p = curve.add(Pt::Aff(x, cy), step_p[idx], &mut ops);
            cur_a = (ca + step_a[idx]) % r;
            cur_b = (cb + step_b[idx]) % r;
        } else {
            cur_a = (cur_a + 1) % r;
            cur_p = curve.add(cur_p, g, &mut ops);
        }
        if steps > 50 * r {
            return (0, steps, ops); // censored (never expected at toy sizes)
        }
    }
}

// ---------------------------------------------------------------------------
// End-to-end hybrid IC solve: m=2 all-4 first, shifted-m3 all-8 on a miss
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct E2e {
    pub k_hat: Option<u64>,
    pub verified: bool,
    pub trials: u64,
    pub m3_calls: u64,
    pub setup: Ops,
    pub walk: Ops,
    pub m2: Ops,
    pub m3: Ops,
    pub rank: Ops,
    pub la: Ops,
    pub check: Ops,
}

impl E2e {
    pub fn total(&self) -> Ops {
        let mut t = Ops::default();
        for o in [self.setup, self.walk, self.m2, self.m3, self.rank, self.la, self.check] {
            t.merge(o);
        }
        t
    }
}

/// Cold coordinate-only solve of `[k]G = Q`. `sg`/`setup` is the (charged) split graph;
/// `use_m3 = false` is the m=2-only arm. `max_trials` bounds a run (censored when hit).
pub fn solve_ic_hybrid(curve: Curve, g: Pt, q: Pt, sg: &SplitGraph, setup: Ops, use_m3: bool, seed: u64, max_trials: u64) -> E2e {
    let mut out = E2e { setup, ..Default::default() };
    let ncols = sg.xs.len() + 1;
    let r = curve.r;
    let mut rb = RankBasis::new(ncols, r);
    let w_a = [1u64, 0, 1, 2];
    let w_b = [0u64, 1, 1, 1];
    let g_plus_q = curve.add(g, q, &mut out.walk);
    let two_g_plus_q = curve.add(g_plus_q, g, &mut out.walk);
    let w_pts = [g, q, g_plus_q, two_g_plus_q];
    let mut cur = g_plus_q;
    let (mut ca, mut cb) = (1u64, 1u64);
    let mut sm = SplitMix64(seed);
    while rb.rank() < ncols {
        if out.trials >= max_trials {
            out.rank = rb.ops;
            return out;
        }
        out.trials += 1;
        let mut found_new = false;
        for (idxs, signs) in solve_m2_all4_qq(sg, cur, &mut out.m2) {
            let mut row = vec![0u64; ncols];
            for t in 0..2 {
                row[idxs[t]] = if signs[t] == 1 { 1 } else { r - 1 };
            }
            row[ncols - 1] = (r - cb) % r;
            found_new |= rb.try_add(row, ca);
        }
        if use_m3 && !found_new && rb.rank() < ncols {
            out.m3_calls += 1;
            for (idxs, signs) in solve_m3_all8_shifted_m2(sg, cur, &mut out.m3) {
                let mut row = vec![0u64; ncols];
                for t in 0..3 {
                    row[idxs[t]] = if signs[t] == 1 { 1 } else { r - 1 };
                }
                row[ncols - 1] = (r - cb) % r;
                rb.try_add(row, ca);
                if rb.rank() >= ncols {
                    break;
                }
            }
        }
        let step_idx = (sm.next() >> 32) as usize & 3;
        cur = curve.add(cur, w_pts[step_idx], &mut out.walk);
        ca = (ca + w_a[step_idx]) % r;
        cb = (cb + w_b[step_idx]) % r;
    }
    out.rank = rb.ops;
    if let Some(sol) = solve_linear_mod_r(rb.rows.clone(), rb.rhs.clone(), r, &mut out.la) {
        let k = sol[ncols - 1];
        out.k_hat = Some(k);
        out.verified = curve.mul(k, g, &mut out.check) == q;
    }
    out
}

/// Relabel the factor base by `perm` (new index `perm[i]` holds old point `i`); null-permutation control.
pub fn permute_graph(sg: &SplitGraph, perm: &[usize]) -> SplitGraph {
    let n = sg.xs.len();
    let mut xs = vec![0; n];
    let mut ys = vec![0; n];
    for i in 0..n {
        xs[perm[i]] = sg.xs[i];
        ys[perm[i]] = sg.ys[i];
    }
    let x_to_idx = xs.iter().enumerate().map(|(i, &x)| (x, i)).collect();
    SplitGraph { curve: sg.curve, d: sg.d, h: sg.h.clone(), xs, ys, x_to_idx }
}

/// Fisher-Yates permutation of `0..n` from the `null_permutations` stream.
pub fn null_permutation(n: usize) -> Vec<usize> {
    let mut sm = SplitMix64(derive_u64("null_permutations", ""));
    let mut v: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        let j = (sm.next() % (i as u64 + 1)) as usize;
        v.swap(i, j);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn brute_count(curve: Curve) -> u64 {
        let f = curve.fp();
        let mut d = Ops::default();
        let mut n = 1;
        for x in 0..curve.p {
            let rhs = f.add(f.add(f.mul(f.mul(x, x, &mut d), x, &mut d), f.mul(curve.a, x, &mut d), &mut d), curve.b, &mut d);
            n += if rhs == 0 { 1 } else if modpow_raw(rhs, (curve.p - 1) / 2, curve.p) == 1 { 2 } else { 0 };
        }
        n
    }

    #[test]
    fn sha256_known_answer() {
        assert_eq!(hex(&sha256(b"abc")), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(hex(&sha256(b"")), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    }

    #[test]
    fn pinned_curves_are_valid_prime_order() {
        for p in [131u64, 149, 137, 157, 1009, 4099] {
            let (c, g) = pinned_curve(p);
            assert_eq!(brute_count(c), c.r, "group order p={p}");
            assert!(is_prime(c.r));
            let mut o = Ops::default();
            assert_eq!(c.mul(c.r, g, &mut o), Pt::Inf, "r*G = O p={p}");
            let disc = (4 * c.a * c.a % p * c.a + 27 * c.b % p * c.b) % p;
            assert_ne!(disc, 0);
        }
    }

    #[test]
    fn batch_inversion_matches_single_inverses() {
        let f = Fp { p: 1009 };
        let mut o = Ops::default();
        let xs = [3u64, 17, 500, 1008, 2];
        let mut pref = vec![];
        let mut acc = 1;
        for &x in &xs {
            pref.push(acc);
            acc = f.mul(acc, x, &mut o);
        }
        let mut inv_acc = f.inv(acc, &mut o);
        let mut batch = vec![0; xs.len()];
        for i in (0..xs.len()).rev() {
            batch[i] = f.mul(inv_acc, pref[i], &mut o);
            inv_acc = f.mul(inv_acc, xs[i], &mut o);
        }
        for (i, &x) in xs.iter().enumerate() {
            assert_eq!(batch[i], f.inv(x, &mut o));
        }
    }

    #[test]
    fn horner_remainder_identity() {
        // h(x) == r1(mu) x + r0(mu) (mod x^2 - P(mu) x - S(mu)) for random mu: check via roots of L_mu in Fp.
        let (curve, g) = pinned_curve(131);
        let (sg, _) = build_split_graph(curve, 3, 11);
        let mut o = Ops::default();
        let q = curve.mul(5, g, &mut o);
        let (xq, yq) = match q { Pt::Aff(x, y) => (x, y), _ => unreachable!() };
        let f = curve.fp();
        let (pp, sp, r1, r0) = horner_quotient(&sg, xq, yq, &mut o);
        assert!(r1.len() <= 2 * (sg.d - 1) + 1 && r0.len() <= 2 * (sg.d - 1) + 1);
        let mut checked = 0;
        for mu in 0..curve.p {
            let pm = poly_eval(&pp, mu, f, &mut o);
            let sm = poly_eval(&sp, mu, f, &mut o);
            for x in 0..curve.p {
                // x is a root of x^2 - pm x - sm
                if f.sub(f.sub(f.mul(x, x, &mut o), f.mul(pm, x, &mut o), &mut o), sm, &mut o) != 0 {
                    continue;
                }
                let lhs = poly_eval(&sg.h, x, f, &mut o);
                let rhs = f.add(f.mul(poly_eval(&r1, mu, f, &mut o), x, &mut o), poly_eval(&r0, mu, f, &mut o), &mut o);
                assert_eq!(lhs, rhs, "mu={mu} x={x}");
                checked += 1;
            }
        }
        assert!(checked > 100);
    }

    #[test]
    fn residual_quadratic_identity() {
        // f(xQ+t) - (mu t - yQ)^2 = t (t^2 + (3xQ - mu^2) t + 3xQ^2 + a + 2 mu yQ) when f(xQ) = yQ^2.
        let (curve, g) = pinned_curve(131);
        let f = curve.fp();
        let mut o = Ops::default();
        let q = curve.mul(9, g, &mut o);
        let (xq, yq) = match q { Pt::Aff(x, y) => (x, y), _ => unreachable!() };
        let fx = |x: u64| (x * x % 131 * x + curve.a * x + curve.b) % 131;
        for mu in 0..131u64 {
            for t in 0..131u64 {
                let x = (xq + t) % 131;
                let lhs = (fx(x) + 131 - (mu * t % 131 + 131 - yq).pow(2) % 131) % 131;
                let quad = (t * t + (3 * xq + 131 * 131 - mu * mu) % 131 * t + 3 * xq * xq + curve.a + 2 * mu * yq) % 131;
                assert_eq!(lhs, t * quad % 131);
            }
        }
        let _ = f;
    }

    #[test]
    fn shifted_m3_equals_ground_truth_p131_d3_exhaustive() {
        let (curve, g) = pinned_curve(131);
        let (sg, _) = build_split_graph(curve, 3, factor_base_seed(131, 3));
        let mut ops = Ops::default();
        let mut dummy = Ops::default();
        let mut cur = g;
        let mut total = 0;
        for i in 1..curve.r {
            let gt = solve_m3_all8_ground_truth(&sg, cur);
            let sh = solve_m3_all8_shifted_m2(&sg, cur, &mut ops);
            assert_eq!(sh, gt, "target k={i}");
            total += gt.len();
            cur = curve.add(cur, g, &mut dummy);
        }
        assert!(total > 50);
    }

    #[test]
    fn m2_all4_equals_ground_truth_p131_d3() {
        let (curve, g) = pinned_curve(131);
        let (sg, _) = build_split_graph(curve, 3, factor_base_seed(131, 3));
        let mut dummy = Ops::default();
        let mut cur = g;
        for k in 1..curve.r {
            let mut gt = BTreeSet::new();
            for i in 0..6 {
                for j in (i + 1)..6 {
                    for si in [1i8, -1] {
                        for sj in [1i8, -1] {
                            let pi = Pt::Aff(sg.xs[i], if si == 1 { sg.ys[i] } else { curve.p - sg.ys[i] });
                            let pj = Pt::Aff(sg.xs[j], if sj == 1 { sg.ys[j] } else { curve.p - sg.ys[j] });
                            if curve.add(pi, pj, &mut dummy) == cur {
                                gt.insert(([i, j], [si, sj]));
                            }
                        }
                    }
                }
            }
            assert_eq!(solve_m2_all4_qq(&sg, cur, &mut dummy), gt, "k={k}");
            cur = curve.add(cur, g, &mut dummy);
        }
    }

    #[test]
    fn planted_mixed_sign_triple_is_found() {
        let (curve, _g) = pinned_curve(1009);
        let (sg, _) = build_split_graph(curve, 5, factor_base_seed(1009, 5));
        let mut o = Ops::default();
        let pt = |i: usize, s: i8| Pt::Aff(sg.xs[i], if s == 1 { sg.ys[i] } else { curve.p - sg.ys[i] });
        let r = curve.add(curve.add(pt(2, 1), pt(5, 1), &mut o), pt(8, -1), &mut o);
        let found = solve_m3_all8_shifted_m2(&sg, r, &mut o);
        assert!(found.contains(&([2, 5, 8], [1, 1, -1])));
        assert_eq!(found, solve_m3_all8_ground_truth(&sg, r));
    }

    #[test]
    fn permutation_null_preserves_relations_and_ops() {
        let (curve, g) = pinned_curve(131);
        let (sg, _) = build_split_graph(curve, 3, factor_base_seed(131, 3));
        let perm = null_permutation(6);
        let sg2 = permute_graph(&sg, &perm);
        let (mut o1, mut o2) = (Ops::default(), Ops::default());
        let r1 = solve_m3_all8_shifted_m2(&sg, g, &mut o1);
        let r2 = solve_m3_all8_shifted_m2(&sg2, g, &mut o2);
        let mapped: BTreeSet<Rel3> = r1
            .iter()
            .map(|(ix, sg_)| {
                let mut a = [(perm[ix[0]], sg_[0]), (perm[ix[1]], sg_[1]), (perm[ix[2]], sg_[2])];
                a.sort_by_key(|t| t.0);
                ([a[0].0, a[1].0, a[2].0], [a[0].1, a[1].1, a[2].1])
            })
            .collect();
        assert_eq!(mapped, r2);
    }

    #[test]
    fn end_to_end_recovers_log_p131() {
        let (curve, g) = pinned_curve(131);
        let (sg, setup) = build_split_graph(curve, 3, factor_base_seed(131, 3));
        let mut o = Ops::default();
        for i in 0..3 {
            let k = holdout_scalar(curve, i);
            let q = curve.mul(k, g, &mut o);
            let res = solve_ic_hybrid(curve, g, q, &sg, setup, true, walk_seed(131, 3, i), 100_000);
            assert!(res.verified);
            assert_eq!(res.k_hat, Some(k));
        }
    }
}
