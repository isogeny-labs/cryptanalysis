//! **Executable implementation and cost analysis of Eike Kiltz,
//! "Elliptic Curve Discrete Logarithms in L[1/2, 2] Time"
//! (`hexagon:2612.03048v1`, 16 December 2026).**
//!
//! Kiltz improves Zhang's `L_q[1/2, sqrt(12)]` bound to `L_ell[1/2, 2]` for a
//! base point `P` of prime order `ell` by encoding the discrete logarithm `x`
//! (`Q = [x]P`) into a maximal isotropic plane `V_x = <u(x), v(x)>` in
//! `F_ell^4` and evaluating two nested complete sums of products of four theta
//! functions over `[ell]Z + H`.
//!
//! What this module implements and executes:
//!
//! * **Sections 16 and 23.1:** deterministic `a0^2 + b0^2 = -1 (mod ell)`
//!   (both `ell = 1 mod 4` and the norm-1 tower in `F_{ell^2}` for
//!   `ell = 3 mod 4`), the isotropic basis `(e1, e2, d1, d2)`, the pencil
//!   `V_X = <u(X), v(X)>`, and an explicit verification helper for the
//!   `M M^T = ell I_4` lattice of Lemma 16.1.
//! * **Sections 18.3 and 23.2 (Lemma 23.1):** rank-3 elliptic nets
//!   `W_{(s, t, c)}(P, Q, D_1)` over arbitrary finite fields (prime fields
//!   `F_p`, binary fields `F_{2^m}` including the ECC2K-130 field `GF(2^131)`,
//!   and arbitrary polynomial / quadratic field extensions containing auxiliary
//!   `r`-torsion points `T_r`), computing `Gamma_B` (`B in {P, Q, P+Q}`),
//!   `beta_{B, 1}`, and the coherent sample `H_0(z, j, k)` without extracting
//!   any `ell`-th root.
//! * **Sections 17, 19 and 21:** direct evaluation of the nested double sum
//!   `S_V(z T_r)` on all projective points `z in P^3(F_r)`, exact extraction
//!   of the four hyperplanes `{m_i . z = 0}`, CRT reconstruction of the
//!   294-monomial integer polynomial `F(Y, Z) = prod_i (Y - (m_i . Z)^2)`
//!   across auxiliary primes `r` with `prod r > 2 (1 + 4 ell)^4`, reduction
//!   mod `ell`, substitution `Z = u(X)`, polynomial GCD scalar recovery, and
//!   independent verification `[x]P = Q`.
//! * **Sections 2 and 4–5:** exact parameter schedule `(a, d, g, A_rad, B, Y,
//!   H_d, C)`, concrete bit-cost comparison of Kiltz `L[1/2, 2]` vs Zhang
//!   `L[1/2, sqrt(12)]` vs Pollard rho across 32..512 bits, and exact
//!   accounting of the Section 4–5 hidden constants (`b = 256`, `delta = 6144`,
//!   `m_0 > 9.09e18`, triple-sum tensor rank `~5.17e27`).
//!
//! **Honest scope boundary:** Sections 4–15 (the level-four theta embedding on
//! `E^4` over the `m_0`-torsion grid and the `O(n^{d/2} Y^2)` Gaussian-sum
//! evaluator of Theorem 3.2) are **not** instantiated here; their hidden
//! constants (e.g., `m_0 > 2^62.98` and triple-sum tensor rank `~2^92.06`)
//! make literal instantiation impractical at any size, as Kiltz notes in
//! Remark 1.3. Direct double-sum evaluation of Sections 16–23 runs end-to-end
//! on small prime orders `ell` (recovering real discrete logarithms on prime
//! and binary/Koblitz curves), and single coherent samples `H_0(z, j, k)` run
//! live on the real 131-bit Certicom ECC2K-130 curve.

use std::collections::HashMap;
use std::fmt::Debug;
use std::hash::Hash;

use num_bigint::{BigInt, BigUint};
use num_integer::Integer;
use num_traits::{One, Signed, ToPrimitive, Zero};
use rayon::prelude::*;

use crate::cryptanalysis::zhang_sphere_sum::{is_prime_u64, Curve, F2m, F2mElem, Field, Fp};

// ── Extension fields for auxiliary r-torsion E[r] ───────────────────────────

/// Finite-field interface supporting non-`Copy` extension-field elements
/// (`F[u]/(g(u))` and quadratic towers over it), used for `E(F_q(T_r))[r]`.
pub trait ExtField: Clone + Debug + Send + Sync {
    type E: Clone + Eq + Hash + Debug + Send + Sync;

    fn zero(&self) -> Self::E;
    fn one(&self) -> Self::E;
    fn is_zero(&self, a: &Self::E) -> bool;
    fn add(&self, a: &Self::E, b: &Self::E) -> Self::E;
    fn sub(&self, a: &Self::E, b: &Self::E) -> Self::E;
    fn neg(&self, a: &Self::E) -> Self::E;
    fn mul(&self, a: &Self::E, b: &Self::E) -> Self::E;
    fn inv(&self, a: &Self::E) -> Self::E;
    fn small(&self, n: u64) -> Self::E;
    fn characteristic(&self) -> u64;
    /// Total field size `q` as a `BigUint` (`|K| = p^{deg}`).
    fn field_order(&self) -> BigUint;
    /// Degree over the prime subfield `F_p` (used for char-2 trace/half-trace).
    fn prime_degree(&self) -> u32;

    fn sq(&self, a: &Self::E) -> Self::E {
        self.mul(a, a)
    }

    /// Compute `sum_i a[i] * b[i]`. Overridden for `PolyExt` to accumulate
    /// unreduced products in a single buffer and reduce once at the end.
    fn dot_sum(&self, a: &[Self::E], b: &[Self::E]) -> Self::E {
        let mut sum = self.zero();
        for (x, y) in a.iter().zip(b.iter()) {
            let term = self.mul(x, y);
            sum = self.add(&sum, &term);
        }
        sum
    }

    /// Return `true` iff `sum_i a[i] * b[i] == 0`.
    fn dot_is_zero(&self, a: &[Self::E], b: &[Self::E]) -> bool {
        let s = self.dot_sum(a, b);
        self.is_zero(&s)
    }

    fn pow_u64(&self, a: &Self::E, mut e: u64) -> Self::E {
        let mut r = self.one();
        let mut x = a.clone();
        while e > 0 {
            if e & 1 == 1 {
                r = self.mul(&r, &x);
            }
            x = self.sq(&x);
            e >>= 1;
        }
        r
    }

    fn pow_i64(&self, a: &Self::E, e: i64) -> Self::E {
        if e >= 0 {
            self.pow_u64(a, e as u64)
        } else {
            let inv = self.inv(a);
            self.pow_u64(&inv, e.unsigned_abs())
        }
    }

    fn pow_big(&self, a: &Self::E, e: &BigUint) -> Self::E {
        let mut r = self.one();
        let mut x = a.clone();
        let bits = e.bits();
        for i in 0..bits {
            if e.bit(i) {
                r = self.mul(&r, &x);
            }
            x = self.sq(&x);
        }
        r
    }

    fn pow_signed(&self, a: &Self::E, e: &BigInt) -> Self::E {
        if e.is_negative() {
            let inv = self.inv(a);
            self.pow_big(&inv, e.magnitude())
        } else {
            self.pow_big(a, e.magnitude())
        }
    }

    /// Return a deterministic list of elements that span `K` over `F_p`
    /// (used to pick an element of trace 1 in characteristic 2 or a
    /// non-residue in odd characteristic).
    fn basis_elements(&self) -> Vec<Self::E>;

    /// Solve `y^2 + b y = c` in `K`, returning one root if it splits.
    fn solve_quadratic(&self, b: &Self::E, c: &Self::E) -> Option<Self::E> {
        if self.characteristic() == 2 {
            let n = self.prime_degree();
            if self.is_zero(b) {
                // y^2 = c => y = c^{2^{n-1}}
                let mut y = c.clone();
                for _ in 0..n.saturating_sub(1) {
                    y = self.sq(&y);
                }
                return Some(y);
            }
            // Substitute y = b * z => z^2 + z = t = c / b^2.
            let b2_inv = self.inv(&self.sq(b));
            let t = self.mul(c, &b2_inv);
            // Check Tr_{K/F_2}(t) = sum_{i=0}^{n-1} t^{2^i} == 0.
            let mut tr = self.zero();
            let mut cur = t.clone();
            for _ in 0..n {
                tr = self.add(&tr, &cur);
                cur = self.sq(&cur);
            }
            if !self.is_zero(&tr) {
                return None;
            }
            if n % 2 == 1 {
                // Half-trace: z = sum_{i=0}^{(n-1)/2} t^{2^{2i}}.
                let mut z = self.zero();
                let mut cur = t;
                for _ in 0..=(n - 1) / 2 {
                    z = self.add(&z, &cur);
                    cur = self.sq(&self.sq(&cur));
                }
                return Some(self.mul(b, &z));
            }
            // Even degree n: find w with Tr(w) = 1 from basis_elements,
            // then z = sum_{i=0}^{n-2} (sum_{j=i+1}^{n-1} w^{2^j}) t^{2^i}.
            let w = self.basis_elements().into_iter().find(|cand| {
                let mut tw = self.zero();
                let mut ccur = cand.clone();
                for _ in 0..n {
                    tw = self.add(&tw, &ccur);
                    ccur = self.sq(&ccur);
                }
                !self.is_zero(&tw)
            })?;
            let mut w_pows = Vec::with_capacity(n as usize);
            let mut cur_w = w;
            for _ in 0..n {
                w_pows.push(cur_w.clone());
                cur_w = self.sq(&cur_w);
            }
            let mut t_pows = Vec::with_capacity(n as usize);
            let mut cur_t = t;
            for _ in 0..n {
                t_pows.push(cur_t.clone());
                cur_t = self.sq(&cur_t);
            }
            let mut z = self.zero();
            for i in 0..(n as usize - 1) {
                let mut tail = self.zero();
                for j in (i + 1)..(n as usize) {
                    tail = self.add(&tail, &w_pows[j]);
                }
                z = self.add(&z, &self.mul(&tail, &t_pows[i]));
            }
            let y = self.mul(b, &z);
            debug_assert_eq!(self.add(&self.sq(&y), &self.mul(b, &y)), *c);
            Some(y)
        } else {
            // Odd characteristic: (y + b/2)^2 = c + (b/2)^2.
            let two_inv = self.inv(&self.small(2));
            let half_b = self.mul(b, &two_inv);
            let disc = self.add(c, &self.sq(&half_b));
            let root = self.sqrt_odd(&disc)?;
            Some(self.sub(&root, &half_b))
        }
    }

    /// Square root in odd-characteristic field `K` via Tonelli–Shanks.
    fn sqrt_odd(&self, a: &Self::E) -> Option<Self::E> {
        if self.is_zero(a) {
            return Some(self.zero());
        }
        let q = self.field_order();
        let q_minus_1 = &q - BigUint::one();
        let half = &q_minus_1 >> 1usize;
        if self.pow_big(a, &half) != self.one() {
            return None;
        }
        // Write q - 1 = odd_q * 2^s.
        let mut s = 0u32;
        let mut odd_q = q_minus_1.clone();
        while !odd_q.bit(0) {
            odd_q >>= 1usize;
            s += 1;
        }
        if s == 1 {
            let exp = (&q + BigUint::one()) >> 2usize;
            return Some(self.pow_big(a, &exp));
        }
        // Deterministic quadratic non-residue search over linear combinations
        // of basis elements.
        let z = find_non_square_odd(self, &half);
        let mut m = s;
        let mut c = self.pow_big(&z, &odd_q);
        let mut t = self.pow_big(a, &odd_q);
        let mut r = self.pow_big(a, &((&odd_q + BigUint::one()) >> 1usize));
        while t != self.one() {
            let mut i = 1u32;
            let mut tt = self.sq(&t);
            while tt != self.one() {
                tt = self.sq(&tt);
                i += 1;
            }
            let mut b = c.clone();
            for _ in 0..(m - i - 1) {
                b = self.sq(&b);
            }
            m = i;
            c = self.sq(&b);
            t = self.mul(&t, &c);
            r = self.mul(&r, &b);
        }
        debug_assert_eq!(self.sq(&r), *a);
        Some(r)
    }
}

fn find_non_square_odd<K: ExtField>(k: &K, half: &BigUint) -> K::E {
    let one = k.one();
    let basis = k.basis_elements();
    // Try small integers first, then basis + integer shifts.
    for n in 2u64..1000 {
        let cand = k.small(n);
        if !k.is_zero(&cand) && k.pow_big(&cand, half) != one {
            return cand;
        }
    }
    for b in &basis {
        for shift in 0u64..200 {
            let cand = k.add(b, &k.small(shift));
            if !k.is_zero(&cand) && k.pow_big(&cand, half) != one {
                return cand;
            }
        }
    }
    // Pairwise sums of basis elements with small coefficients.
    for (i, bi) in basis.iter().enumerate() {
        for bj in basis.iter().skip(i + 1) {
            for s in 1u64..100 {
                let cand = k.add(bi, &k.mul(&k.small(s), bj));
                if !k.is_zero(&cand) && k.pow_big(&cand, half) != one {
                    return cand;
                }
            }
        }
    }
    panic!("failed to locate a quadratic non-residue in extension field");
}

/// Wrapper lifting `Fp` to `ExtField`.
#[derive(Clone, Debug)]
pub struct FpExt(pub Fp);

impl ExtField for FpExt {
    type E = u64;
    fn zero(&self) -> u64 {
        0
    }
    fn one(&self) -> u64 {
        1
    }
    fn is_zero(&self, a: &u64) -> bool {
        *a == 0
    }
    fn add(&self, a: &u64, b: &u64) -> u64 {
        self.0.add(*a, *b)
    }
    fn sub(&self, a: &u64, b: &u64) -> u64 {
        self.0.sub(*a, *b)
    }
    fn neg(&self, a: &u64) -> u64 {
        self.0.neg(*a)
    }
    fn mul(&self, a: &u64, b: &u64) -> u64 {
        self.0.mul(*a, *b)
    }
    fn inv(&self, a: &u64) -> u64 {
        self.0.inv(*a)
    }
    fn small(&self, n: u64) -> u64 {
        self.0.small(n)
    }
    fn characteristic(&self) -> u64 {
        self.0.p
    }
    fn field_order(&self) -> BigUint {
        BigUint::from(self.0.p)
    }
    fn prime_degree(&self) -> u32 {
        1
    }
    fn basis_elements(&self) -> Vec<u64> {
        vec![1]
    }
}

/// Wrapper lifting `F2m` to `ExtField`.
#[derive(Clone, Debug)]
pub struct F2mExt(pub F2m);

impl ExtField for F2mExt {
    type E = F2mElem;
    fn zero(&self) -> F2mElem {
        self.0.zero()
    }
    fn one(&self) -> F2mElem {
        self.0.one()
    }
    fn is_zero(&self, a: &F2mElem) -> bool {
        self.0.is_zero(*a)
    }
    fn add(&self, a: &F2mElem, b: &F2mElem) -> F2mElem {
        self.0.add(*a, *b)
    }
    fn sub(&self, a: &F2mElem, b: &F2mElem) -> F2mElem {
        self.0.sub(*a, *b)
    }
    fn neg(&self, a: &F2mElem) -> F2mElem {
        self.0.neg(*a)
    }
    fn mul(&self, a: &F2mElem, b: &F2mElem) -> F2mElem {
        self.0.mul(*a, *b)
    }
    fn inv(&self, a: &F2mElem) -> F2mElem {
        self.0.inv(*a)
    }
    fn small(&self, n: u64) -> F2mElem {
        self.0.small(n)
    }
    fn characteristic(&self) -> u64 {
        2
    }
    fn field_order(&self) -> BigUint {
        BigUint::one() << (self.0.m as usize)
    }
    fn prime_degree(&self) -> u32 {
        self.0.m
    }
    fn basis_elements(&self) -> Vec<F2mElem> {
        (0..self.0.m)
            .map(|i| {
                let mut e = [0u64; 3];
                e[(i / 64) as usize] = 1u64 << (i % 64);
                e
            })
            .collect()
    }
}

/// Polynomial quotient extension `K = Base[u] / (modulus(u))`, where `modulus`
/// is monic irreducible of degree `d >= 1`.
#[derive(Clone, Debug)]
pub struct PolyExt<B: ExtField> {
    pub base: B,
    /// Monic irreducible polynomial `modulus[0] + ... + modulus[d] u^d` with
    /// `modulus[d] == 1`.
    pub modulus: Vec<B::E>,
    pub deg: usize,
}

impl<B: ExtField> PolyExt<B> {
    pub fn new(base: B, modulus: Vec<B::E>) -> Self {
        let deg = modulus.len() - 1;
        assert!(deg >= 1, "PolyExt modulus must have degree >= 1");
        assert_eq!(modulus[deg], base.one(), "PolyExt modulus must be monic");
        PolyExt { base, modulus, deg }
    }

    pub fn embed(&self, c: &B::E) -> Vec<B::E> {
        let mut v = vec![self.base.zero(); self.deg];
        v[0] = c.clone();
        v
    }

    /// Generator `u` of `Base[u]/(modulus)` (or `0` when `deg == 1`, wait:
    /// when `deg == 1`, `modulus = [c, 1]` so `u = -c`).
    pub fn gen(&self) -> Vec<B::E> {
        if self.deg == 1 {
            vec![self.base.neg(&self.modulus[0])]
        } else {
            let mut v = vec![self.base.zero(); self.deg];
            v[1] = self.base.one();
            v
        }
    }

    fn reduce_buf(&self, prod: &mut Vec<B::E>) {
        let d = self.deg;
        for i in (d..prod.len()).rev() {
            let lead = prod[i].clone();
            if self.base.is_zero(&lead) {
                continue;
            }
            for j in 0..d {
                let term = self.base.mul(&lead, &self.modulus[j]);
                prod[i - d + j] = self.base.sub(&prod[i - d + j], &term);
            }
            prod[i] = self.base.zero();
        }
        prod.truncate(d);
    }
}

impl<B: ExtField> ExtField for PolyExt<B> {
    type E = Vec<B::E>;

    fn zero(&self) -> Vec<B::E> {
        vec![self.base.zero(); self.deg]
    }
    fn one(&self) -> Vec<B::E> {
        let mut v = vec![self.base.zero(); self.deg];
        v[0] = self.base.one();
        v
    }
    fn is_zero(&self, a: &Vec<B::E>) -> bool {
        a.iter().all(|c| self.base.is_zero(c))
    }
    fn add(&self, a: &Vec<B::E>, b: &Vec<B::E>) -> Vec<B::E> {
        (0..self.deg).map(|i| self.base.add(&a[i], &b[i])).collect()
    }
    fn sub(&self, a: &Vec<B::E>, b: &Vec<B::E>) -> Vec<B::E> {
        (0..self.deg).map(|i| self.base.sub(&a[i], &b[i])).collect()
    }
    fn neg(&self, a: &Vec<B::E>) -> Vec<B::E> {
        (0..self.deg).map(|i| self.base.neg(&a[i])).collect()
    }
    fn mul(&self, a: &Vec<B::E>, b: &Vec<B::E>) -> Vec<B::E> {
        let d = self.deg;
        let mut prod = vec![self.base.zero(); 2 * d - 1];
        for i in 0..d {
            if self.base.is_zero(&a[i]) {
                continue;
            }
            for j in 0..d {
                if self.base.is_zero(&b[j]) {
                    continue;
                }
                let p = self.base.mul(&a[i], &b[j]);
                prod[i + j] = self.base.add(&prod[i + j], &p);
            }
        }
        self.reduce_buf(&mut prod);
        prod
    }
    fn dot_sum(&self, a: &[Vec<B::E>], b: &[Vec<B::E>]) -> Vec<B::E> {
        let d = self.deg;
        let mut acc = vec![self.base.zero(); 2 * d - 1];
        for (x, y) in a.iter().zip(b.iter()) {
            for i in 0..d {
                if self.base.is_zero(&x[i]) {
                    continue;
                }
                for j in 0..d {
                    if self.base.is_zero(&y[j]) {
                        continue;
                    }
                    let p = self.base.mul(&x[i], &y[j]);
                    acc[i + j] = self.base.add(&acc[i + j], &p);
                }
            }
        }
        self.reduce_buf(&mut acc);
        acc
    }
    fn inv(&self, a: &Vec<B::E>) -> Vec<B::E> {
        assert!(!self.is_zero(a), "PolyExt::inv of zero");
        let (g, s, _) = poly_xgcd(&self.base, &poly_trim(&self.base, a), &self.modulus);
        assert_eq!(g.len(), 1, "PolyExt modulus is not irreducible or element not invertible");
        let g_inv = self.base.inv(&g[0]);
        let mut res = vec![self.base.zero(); self.deg];
        for (i, c) in s.iter().enumerate() {
            if i < self.deg {
                res[i] = self.base.mul(c, &g_inv);
            }
        }
        res
    }
    fn small(&self, n: u64) -> Vec<B::E> {
        self.embed(&self.base.small(n))
    }
    fn characteristic(&self) -> u64 {
        self.base.characteristic()
    }
    fn field_order(&self) -> BigUint {
        self.base.field_order().pow(self.deg as u32)
    }
    fn prime_degree(&self) -> u32 {
        self.base.prime_degree() * (self.deg as u32)
    }
    fn basis_elements(&self) -> Vec<Vec<B::E>> {
        let base_basis = self.base.basis_elements();
        let mut out = Vec::with_capacity(self.deg * base_basis.len());
        for i in 0..self.deg {
            for b in &base_basis {
                let mut v = vec![self.base.zero(); self.deg];
                v[i] = b.clone();
                out.push(v);
            }
        }
        out
    }
}

/// Quadratic extension `K[v] / (v^2 + b_lin * v - c_const)` over `K`, used
/// when the `y`-coordinate of `T_r` lies in a quadratic extension of `K(x(T_r))`.
#[derive(Clone, Debug)]
pub struct QuadOver<K: ExtField> {
    pub base: K,
    pub b_lin: K::E,
    pub c_const: K::E,
}

impl<K: ExtField> QuadOver<K> {
    pub fn new(base: K, b_lin: K::E, c_const: K::E) -> Self {
        QuadOver { base, b_lin, c_const }
    }
    pub fn embed(&self, x: &K::E) -> (K::E, K::E) {
        (x.clone(), self.base.zero())
    }
    pub fn gen(&self) -> (K::E, K::E) {
        (self.base.zero(), self.base.one())
    }
}

impl<K: ExtField> ExtField for QuadOver<K> {
    type E = (K::E, K::E);

    fn zero(&self) -> Self::E {
        (self.base.zero(), self.base.zero())
    }
    fn one(&self) -> Self::E {
        (self.base.one(), self.base.zero())
    }
    fn is_zero(&self, a: &Self::E) -> bool {
        self.base.is_zero(&a.0) && self.base.is_zero(&a.1)
    }
    fn add(&self, a: &Self::E, b: &Self::E) -> Self::E {
        (self.base.add(&a.0, &b.0), self.base.add(&a.1, &b.1))
    }
    fn sub(&self, a: &Self::E, b: &Self::E) -> Self::E {
        (self.base.sub(&a.0, &b.0), self.base.sub(&a.1, &b.1))
    }
    fn neg(&self, a: &Self::E) -> Self::E {
        (self.base.neg(&a.0), self.base.neg(&a.1))
    }
    fn mul(&self, a: &Self::E, b: &Self::E) -> Self::E {
        // (a0 + a1 v)(b0 + b1 v) with v^2 = c_const - b_lin * v.
        let a0b0 = self.base.mul(&a.0, &b.0);
        let a1b1 = self.base.mul(&a.1, &b.1);
        let cross = self.base.add(&self.base.mul(&a.0, &b.1), &self.base.mul(&a.1, &b.0));
        let r0 = self.base.add(&a0b0, &self.base.mul(&a1b1, &self.c_const));
        let r1 = self.base.sub(&cross, &self.base.mul(&a1b1, &self.b_lin));
        (r0, r1)
    }
    fn dot_sum(&self, a: &[Self::E], b: &[Self::E]) -> Self::E {
        let a0: Vec<K::E> = a.iter().map(|x| x.0.clone()).collect();
        let a1: Vec<K::E> = a.iter().map(|x| x.1.clone()).collect();
        let b0: Vec<K::E> = b.iter().map(|x| x.0.clone()).collect();
        let b1: Vec<K::E> = b.iter().map(|x| x.1.clone()).collect();
        let s00 = self.base.dot_sum(&a0, &b0);
        let s11 = self.base.dot_sum(&a1, &b1);
        let s01 = self.base.add(&self.base.dot_sum(&a0, &b1), &self.base.dot_sum(&a1, &b0));
        let r0 = self.base.add(&s00, &self.base.mul(&s11, &self.c_const));
        let r1 = self.base.sub(&s01, &self.base.mul(&s11, &self.b_lin));
        (r0, r1)
    }
    fn inv(&self, a: &Self::E) -> Self::E {
        // Conjugate of (a0 + a1 v) under v -> -b_lin - v is (a0 - a1 b_lin) - a1 v.
        let conj = (self.base.sub(&a.0, &self.base.mul(&a.1, &self.b_lin)), self.base.neg(&a.1));
        let norm = self.mul(a, &conj);
        debug_assert!(self.base.is_zero(&norm.1));
        let norm_inv = self.base.inv(&norm.0);
        (self.base.mul(&conj.0, &norm_inv), self.base.mul(&conj.1, &norm_inv))
    }
    fn small(&self, n: u64) -> Self::E {
        (self.base.small(n), self.base.zero())
    }
    fn characteristic(&self) -> u64 {
        self.base.characteristic()
    }
    fn field_order(&self) -> BigUint {
        let q = self.base.field_order();
        &q * &q
    }
    fn prime_degree(&self) -> u32 {
        self.base.prime_degree() * 2
    }
    fn basis_elements(&self) -> Vec<Self::E> {
        let mut out = Vec::new();
        for b in self.base.basis_elements() {
            out.push((b.clone(), self.base.zero()));
            out.push((self.base.zero(), b));
        }
        out
    }
}

// ── Univariate polynomial helpers over any ExtField ─────────────────────────

fn poly_trim<K: ExtField>(k: &K, p: &[K::E]) -> Vec<K::E> {
    let mut v = p.to_vec();
    while let Some(last) = v.last() {
        if k.is_zero(last) {
            v.pop();
        } else {
            break;
        }
    }
    v
}

fn poly_monic<K: ExtField>(k: &K, p: &[K::E]) -> Vec<K::E> {
    let mut v = poly_trim(k, p);
    if let Some(lead) = v.last().cloned() {
        let inv = k.inv(&lead);
        for c in &mut v {
            *c = k.mul(c, &inv);
        }
    }
    v
}

fn poly_add<K: ExtField>(k: &K, a: &[K::E], b: &[K::E]) -> Vec<K::E> {
    let len = a.len().max(b.len());
    let mut out = vec![k.zero(); len];
    for i in 0..len {
        let ai = if i < a.len() { a[i].clone() } else { k.zero() };
        let bi = if i < b.len() { b[i].clone() } else { k.zero() };
        out[i] = k.add(&ai, &bi);
    }
    poly_trim(k, &out)
}

fn poly_sub<K: ExtField>(k: &K, a: &[K::E], b: &[K::E]) -> Vec<K::E> {
    let len = a.len().max(b.len());
    let mut out = vec![k.zero(); len];
    for i in 0..len {
        let ai = if i < a.len() { a[i].clone() } else { k.zero() };
        let bi = if i < b.len() { b[i].clone() } else { k.zero() };
        out[i] = k.sub(&ai, &bi);
    }
    poly_trim(k, &out)
}

fn poly_mul<K: ExtField>(k: &K, a: &[K::E], b: &[K::E]) -> Vec<K::E> {
    let a = poly_trim(k, a);
    let b = poly_trim(k, b);
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut out = vec![k.zero(); a.len() + b.len() - 1];
    for (i, ai) in a.iter().enumerate() {
        if k.is_zero(ai) {
            continue;
        }
        for (j, bj) in b.iter().enumerate() {
            if k.is_zero(bj) {
                continue;
            }
            let p = k.mul(ai, bj);
            out[i + j] = k.add(&out[i + j], &p);
        }
    }
    poly_trim(k, &out)
}

fn poly_divrem<K: ExtField>(k: &K, a: &[K::E], b: &[K::E]) -> (Vec<K::E>, Vec<K::E>) {
    let mut r = poly_trim(k, a);
    let b = poly_trim(k, b);
    assert!(!b.is_empty(), "polynomial division by zero");
    if r.len() < b.len() {
        return (Vec::new(), r);
    }
    let deg_b = b.len() - 1;
    let lead_inv = k.inv(&b[deg_b]);
    let mut q = vec![k.zero(); r.len() - deg_b];
    while r.len() >= b.len() {
        let shift = r.len() - b.len();
        let coeff = k.mul(r.last().unwrap(), &lead_inv);
        q[shift] = coeff.clone();
        for j in 0..b.len() {
            let term = k.mul(&coeff, &b[j]);
            r[shift + j] = k.sub(&r[shift + j], &term);
        }
        r = poly_trim(k, &r);
    }
    (poly_trim(k, &q), r)
}

fn poly_rem<K: ExtField>(k: &K, a: &[K::E], b: &[K::E]) -> Vec<K::E> {
    poly_divrem(k, a, b).1
}

fn poly_gcd<K: ExtField>(k: &K, a: &[K::E], b: &[K::E]) -> Vec<K::E> {
    let mut x = poly_trim(k, a);
    let mut y = poly_trim(k, b);
    while !y.is_empty() {
        let r = poly_rem(k, &x, &y);
        x = y;
        y = r;
    }
    poly_monic(k, &x)
}

fn poly_xgcd<K: ExtField>(k: &K, a: &[K::E], b: &[K::E]) -> (Vec<K::E>, Vec<K::E>, Vec<K::E>) {
    let mut r0 = poly_trim(k, a);
    let mut r1 = poly_trim(k, b);
    let mut s0 = vec![k.one()];
    let mut s1: Vec<K::E> = Vec::new();
    let mut t0: Vec<K::E> = Vec::new();
    let mut t1 = vec![k.one()];
    while !r1.is_empty() {
        let (q, r2) = poly_divrem(k, &r0, &r1);
        let s2 = poly_sub(k, &s0, &poly_mul(k, &q, &s1));
        let t2 = poly_sub(k, &t0, &poly_mul(k, &q, &t1));
        r0 = r1;
        r1 = r2;
        s0 = s1;
        s1 = s2;
        t0 = t1;
        t1 = t2;
    }
    (r0, s0, t0)
}

fn poly_powmod<K: ExtField>(k: &K, base: &[K::E], exp: &BigUint, modulus: &[K::E]) -> Vec<K::E> {
    let mut res = vec![k.one()];
    let mut cur = poly_rem(k, base, modulus);
    let bits = exp.bits();
    for i in 0..bits {
        if exp.bit(i) {
            res = poly_rem(k, &poly_mul(k, &res, &cur), modulus);
        }
        cur = poly_rem(k, &poly_mul(k, &cur, &cur), modulus);
    }
    res
}

// ── Elliptic curve over ExtField ────────────────────────────────────────────

/// Long Weierstrass elliptic curve `y^2 + a1 xy + a3 y = x^3 + a2 x^2 + a4 x + a6`
/// over an [`ExtField`].
#[derive(Clone, Debug)]
pub struct ExtCurve<K: ExtField> {
    pub k: K,
    pub a1: K::E,
    pub a2: K::E,
    pub a3: K::E,
    pub a4: K::E,
    pub a6: K::E,
}

pub type ExtPt<K> = Option<(<K as ExtField>::E, <K as ExtField>::E)>;

impl<K: ExtField> ExtCurve<K> {
    pub fn new(k: K, a1: K::E, a2: K::E, a3: K::E, a4: K::E, a6: K::E) -> Self {
        ExtCurve { k, a1, a2, a3, a4, a6 }
    }

    pub fn rhs(&self, x: &K::E) -> K::E {
        let k = &self.k;
        let x2 = k.sq(x);
        let x3 = k.mul(&x2, x);
        k.add(&k.add(&x3, &k.mul(&self.a2, &x2)), &k.add(&k.mul(&self.a4, x), &self.a6))
    }

    pub fn z_val(&self, pt: &(K::E, K::E)) -> K::E {
        let k = &self.k;
        let two_y = k.add(&pt.1, &pt.1);
        k.add(&two_y, &k.add(&k.mul(&self.a1, &pt.0), &self.a3))
    }

    pub fn on_curve(&self, pt: &(K::E, K::E)) -> bool {
        let k = &self.k;
        let lhs = k.add(&k.sq(&pt.1), &k.mul(&k.add(&k.mul(&self.a1, &pt.0), &self.a3), &pt.1));
        lhs == self.rhs(&pt.0)
    }

    pub fn neg(&self, p: &ExtPt<K>) -> ExtPt<K> {
        let (x, y) = p.as_ref()?;
        let k = &self.k;
        let ny = k.neg(&k.add(y, &k.add(&k.mul(&self.a1, x), &self.a3)));
        Some((x.clone(), ny))
    }

    pub fn add(&self, p: &ExtPt<K>, q: &ExtPt<K>) -> ExtPt<K> {
        let (x1, y1) = match p {
            None => return q.clone(),
            Some(pt) => pt,
        };
        let (x2, y2) = match q {
            None => return p.clone(),
            Some(pt) => pt,
        };
        let k = &self.k;
        let lam = if x1 == x2 {
            let denom = self.z_val(&(x1.clone(), y1.clone()));
            if y1 != y2 || k.is_zero(&denom) {
                return None;
            }
            let x1_2 = k.sq(x1);
            let num = k.sub(
                &k.add(
                    &k.add(&k.mul(&k.small(3), &x1_2), &k.mul(&k.small(2), &k.mul(&self.a2, x1))),
                    &self.a4,
                ),
                &k.mul(&self.a1, y1),
            );
            k.mul(&num, &k.inv(&denom))
        } else {
            k.mul(&k.sub(y2, y1), &k.inv(&k.sub(x2, x1)))
        };
        let x3 = k.sub(
            &k.sub(&k.sub(&k.add(&k.sq(&lam), &k.mul(&self.a1, &lam)), &self.a2), x1),
            x2,
        );
        let y3 = k.sub(
            &k.sub(&k.mul(&lam, &k.sub(x1, &x3)), y1),
            &k.add(&k.mul(&self.a1, &x3), &self.a3),
        );
        Some((x3, y3))
    }

    pub fn mul_u64(&self, mut n: u64, p: &ExtPt<K>) -> ExtPt<K> {
        let mut acc: ExtPt<K> = None;
        let mut cur = p.clone();
        while n > 0 {
            if n & 1 == 1 {
                acc = self.add(&acc, &cur);
            }
            cur = self.add(&cur, &cur);
            n >>= 1;
        }
        acc
    }

    pub fn mul_i64(&self, n: i64, p: &ExtPt<K>) -> ExtPt<K> {
        if n < 0 {
            self.mul_u64(n.unsigned_abs(), &self.neg(p))
        } else {
            self.mul_u64(n as u64, p)
        }
    }

    pub fn mul_big(&self, n: &BigInt, p: &ExtPt<K>) -> ExtPt<K> {
        let base = if n.is_negative() { self.neg(p) } else { p.clone() };
        let mag = n.magnitude();
        let mut acc: ExtPt<K> = None;
        let mut cur = base;
        for i in 0..mag.bits() {
            if mag.bit(i) {
                acc = self.add(&acc, &cur);
            }
            cur = self.add(&cur, &cur);
        }
        acc
    }

    pub fn b_invariants(&self) -> (K::E, K::E, K::E, K::E) {
        let k = &self.k;
        let b2 = k.add(&k.sq(&self.a1), &k.mul(&k.small(4), &self.a2));
        let b4 = k.add(&k.mul(&k.small(2), &self.a4), &k.mul(&self.a1, &self.a3));
        let b6 = k.add(&k.sq(&self.a3), &k.mul(&k.small(4), &self.a6));
        let b8 = k.sub(
            &k.sub(
                &k.add(
                    &k.add(&k.mul(&k.sq(&self.a1), &self.a6), &k.mul(&k.small(4), &k.mul(&self.a2, &self.a6))),
                    &k.mul(&self.a2, &k.sq(&self.a3)),
                ),
                &k.mul(&self.a1, &k.mul(&self.a3, &self.a4)),
            ),
            &k.sq(&self.a4),
        );
        (b2, b4, b6, b8)
    }

    pub fn psi34(&self, pt: &(K::E, K::E)) -> (K::E, K::E) {
        let k = &self.k;
        let (b2, b4, b6, b8) = self.b_invariants();
        let x = &pt.0;
        let x2 = k.sq(x);
        let x3 = k.mul(&x2, x);
        let x4 = k.sq(&x2);
        let x5 = k.mul(&x4, x);
        let x6 = k.sq(&x3);
        let p3 = k.add(
            &k.add(&k.add(&k.mul(&k.small(3), &x4), &k.mul(&b2, &x3)), &k.mul(&k.mul(&k.small(3), &b4), &x2)),
            &k.add(&k.mul(&k.mul(&k.small(3), &b6), x), &b8),
        );
        let p4 = k.add(
            &k.add(
                &k.add(&k.add(&k.mul(&k.small(2), &x6), &k.mul(&b2, &x5)), &k.mul(&k.mul(&k.small(5), &b4), &x4)),
                &k.add(&k.mul(&k.mul(&k.small(10), &b6), &x3), &k.mul(&k.mul(&k.small(10), &b8), &x2)),
            ),
            &k.add(
                &k.mul(&k.sub(&k.mul(&b2, &b8), &k.mul(&b4, &b6)), x),
                &k.sub(&k.mul(&b4, &b8), &k.sq(&b6)),
            ),
        );
        (p3, k.mul(&self.z_val(pt), &p4))
    }

    /// Reduced `m`-th division polynomial `f_m(X) in K[X]` (valid in all
    /// characteristics, including `p = 2`, with no division by 2).
    /// For odd `m`, `f_m(X) = psi_m(X)` has degree `(m^2 - 1)/2` and its roots
    /// are the abscissae of nonzero `m`-torsion points.
    pub fn reduced_division_poly(&self, m: usize) -> Vec<K::E> {
        let k = &self.k;
        let (b2, b4, b6, b8) = self.b_invariants();
        let phi2 = poly_trim(
            k,
            &[b6.clone(), k.mul(&k.small(2), &b4), b2.clone(), k.small(4)],
        );
        let phi2_sq = poly_mul(k, &phi2, &phi2);

        let f0: Vec<K::E> = Vec::new();
        let f1 = vec![k.one()];
        let f2 = vec![k.one()];
        let f3 = poly_trim(
            k,
            &[
                b8.clone(),
                k.mul(&k.small(3), &b6),
                k.mul(&k.small(3), &b4),
                b2.clone(),
                k.small(3),
            ],
        );
        let f4 = poly_trim(
            k,
            &[
                k.sub(&k.mul(&b4, &b8), &k.sq(&b6)),
                k.sub(&k.mul(&b2, &b8), &k.mul(&b4, &b6)),
                k.mul(&k.small(10), &b8),
                k.mul(&k.small(10), &b6),
                k.mul(&k.small(5), &b4),
                b2,
                k.small(2),
            ],
        );
        let mut cache: HashMap<usize, Vec<K::E>> = HashMap::new();
        cache.insert(0, f0);
        cache.insert(1, f1);
        cache.insert(2, f2);
        cache.insert(3, f3);
        cache.insert(4, f4);

        fn compute<K: ExtField>(
            n: usize,
            k: &K,
            phi2_sq: &[K::E],
            cache: &mut HashMap<usize, Vec<K::E>>,
        ) -> Vec<K::E> {
            if let Some(p) = cache.get(&n) {
                return p.clone();
            }
            let res = if n % 2 == 1 {
                let h = (n - 1) / 2;
                let fp2 = compute(h + 2, k, phi2_sq, cache);
                let fp1 = compute(h + 1, k, phi2_sq, cache);
                let fm0 = compute(h, k, phi2_sq, cache);
                let fm1 = compute(h - 1, k, phi2_sq, cache);
                let fm0_3 = poly_mul(k, &poly_mul(k, &fm0, &fm0), &fm0);
                let fp1_3 = poly_mul(k, &poly_mul(k, &fp1, &fp1), &fp1);
                let mut t1 = poly_mul(k, &fp2, &fm0_3);
                let mut t2 = poly_mul(k, &fm1, &fp1_3);
                if h % 2 == 1 {
                    t2 = poly_mul(k, phi2_sq, &t2);
                } else {
                    t1 = poly_mul(k, phi2_sq, &t1);
                }
                poly_sub(k, &t1, &t2)
            } else {
                let h = n / 2;
                let fp2 = compute(h + 2, k, phi2_sq, cache);
                let fp1 = compute(h + 1, k, phi2_sq, cache);
                let fm0 = compute(h, k, phi2_sq, cache);
                let fm1 = compute(h - 1, k, phi2_sq, cache);
                let fm2 = compute(h - 2, k, phi2_sq, cache);
                let t1 = poly_mul(k, &fp2, &poly_mul(k, &fm1, &fm1));
                let t2 = poly_mul(k, &fm2, &poly_mul(k, &fp1, &fp1));
                poly_mul(k, &fm0, &poly_sub(k, &t1, &t2))
            };
            cache.insert(n, res.clone());
            res
        }

        poly_monic(k, &compute(m, k, &phi2_sq, &mut cache))
    }

    pub fn embed_into<K2: ExtField>(&self, k2: K2, map: impl Fn(&K::E) -> K2::E) -> ExtCurve<K2> {
        ExtCurve {
            k: k2,
            a1: map(&self.a1),
            a2: map(&self.a2),
            a3: map(&self.a3),
            a4: map(&self.a4),
            a6: map(&self.a6),
        }
    }
}

/// Convert `zhang_sphere_sum::Curve<Fp>` to `ExtCurve<FpExt>`.
pub fn curve_fp_ext(c: &Curve<Fp>) -> ExtCurve<FpExt> {
    ExtCurve::new(FpExt(c.f), c.a1, c.a2, c.a3, c.a4, c.a6)
}

/// Convert `zhang_sphere_sum::Curve<F2m>` to `ExtCurve<F2mExt>`.
pub fn curve_f2m_ext(c: &Curve<F2m>) -> ExtCurve<F2mExt> {
    ExtCurve::new(F2mExt(c.f.clone()), c.a1, c.a2, c.a3, c.a4, c.a6)
}

// ── Deterministic smallest-degree irreducible factor for E[r] ───────────────

/// Find one irreducible factor of `f(X) in K[X]` of minimum degree `d >= 1`.
/// Uses distinct-degree factorization (DDF) followed by equal-degree splitting
/// (Cantor–Zassenhaus in odd characteristic; Frobenius trace in char 2).
pub fn smallest_irreducible_factor<K: ExtField>(k: &K, f: &[K::E]) -> Vec<K::E> {
    let rem = poly_monic(k, f);
    assert!(rem.len() >= 2, "polynomial must have positive degree");
    let q = k.field_order();
    let x_poly = vec![k.zero(), k.one()];
    let mut x_qd = x_poly.clone();
    let mut d = 1usize;
    loop {
        x_qd = poly_powmod(k, &x_qd, &q, &rem);
        let diff = poly_sub(k, &x_qd, &x_poly);
        let g = poly_gcd(k, &rem, &diff);
        if g.len() > 1 {
            return split_equal_degree(k, &g, d);
        }
        d += 1;
        if 2 * d > rem.len() - 1 {
            return rem;
        }
    }
}

fn split_equal_degree<K: ExtField>(k: &K, f: &[K::E], d: usize) -> Vec<K::E> {
    let mut cur = poly_monic(k, f);
    if cur.len() - 1 == d {
        return cur;
    }
    let q = k.field_order();
    let qd = q.pow(d as u32);
    let basis = k.basis_elements();
    let mut trial = 0usize;
    while cur.len() - 1 > d {
        // Deterministic candidate polynomial a(X) of degree < cur.len()-1.
        let deg_cur = cur.len() - 1;
        let a = candidate_splitter_poly(k, &basis, deg_cur, trial);
        trial += 1;
        let g0 = poly_gcd(k, &a, &cur);
        if g0.len() > 1 && g0.len() < cur.len() {
            cur = if g0.len() <= cur.len() - g0.len() + 1 {
                g0
            } else {
                poly_divrem(k, &cur, &g0).0
            };
            continue;
        }
        let h = if k.characteristic() == 2 {
            // Trace map Tr_{F_{2^{m*d}}/F_2}(a(X)) = sum_{i=0}^{m*d-1} a(X)^{2^i} mod cur.
            let total_deg = k.prime_degree() * (d as u32);
            let mut tr: Vec<K::E> = Vec::new();
            let mut sq = poly_rem(k, &a, &cur);
            for _ in 0..total_deg {
                tr = poly_add(k, &tr, &sq);
                sq = poly_rem(k, &poly_mul(k, &sq, &sq), &cur);
            }
            tr
        } else {
            let exp = (&qd - BigUint::one()) >> 1usize;
            let p = poly_powmod(k, &a, &exp, &cur);
            poly_sub(k, &p, &[k.one()])
        };
        let g = poly_gcd(k, &cur, &h);
        if g.len() > 1 && g.len() < cur.len() {
            cur = if g.len() - 1 <= (cur.len() - 1) - (g.len() - 1) {
                g
            } else {
                poly_divrem(k, &cur, &g).0
            };
        }
        assert!(trial < 4096, "equal-degree splitting exceeded deterministic trial cap");
    }
    poly_monic(k, &cur)
}

fn candidate_splitter_poly<K: ExtField>(
    k: &K,
    basis: &[K::E],
    deg_bound: usize,
    trial: usize,
) -> Vec<K::E> {
    let mut state = (trial as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(1);
    let mut next = || -> u64 {
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        state.wrapping_mul(0x2545_F491_4F6C_DD1D)
    };
    let d = 1 + (trial % deg_bound.saturating_sub(1).max(1));
    let mut coeffs = Vec::with_capacity(d + 1);
    for _ in 0..=d {
        let mut c = k.small(next() % 17);
        if !basis.is_empty() {
            let b1 = &basis[(next() as usize) % basis.len()];
            let b2 = &basis[(next() as usize) % basis.len()];
            c = k.add(&c, &k.add(b1, &k.mul(&k.small(1 + (next() % 5)), b2)));
        }
        coeffs.push(c);
    }
    if k.is_zero(coeffs.last().unwrap()) {
        *coeffs.last_mut().unwrap() = k.one();
    }
    poly_trim(k, &coeffs)
}

// ── Exact Rank-3 Elliptic Net W_{(s, t, c)}(P, Q, R) (Section 18.3) ─────────

/// Rank-3 elliptic net `W_{(s, t, c)}(P, Q, R)` in the normalization of
/// Kiltz Section 18.3 / Zhang Section 3:
/// * `W(e_i) = 1`, `W(e_i + e_j) = 1` (`i < j`), `W(2 e_i) = Z_i`,
/// * `W(e_i - e_j) = x_j - x_i` (`i < j`),
/// * `W(1, 1, 1) = det(P, Q, R) / ((x_Q - x_P)(x_R - x_P)(x_R - x_Q))`.
///
/// Works even when `Q = [x]P` has small relations (e.g., `x = 2` or `ell = 5`),
/// as long as `P, Q, R` are pairwise distinct up to sign and have odd order > 1
/// (Section 23.2).
pub struct Net3<K: ExtField> {
    pub curve: ExtCurve<K>,
    pub p1: (K::E, K::E),
    pub p2: (K::E, K::E),
    pub p3: (K::E, K::E),
    /// Parity-class pivots `b0` with `W(b0) != 0` and their cached `W(b0)^{-1}`,
    /// indexed by `((t0 & 1) | ((t1 & 1) << 1) | ((t2 & 1) << 2))`.
    pivots: [((i64, i64, i64), K::E); 8],
    memo: HashMap<(i64, i64, i64), K::E>,
    memo_big: HashMap<(BigInt, BigInt, BigInt), K::E>,
}

fn det3<K: ExtField>(k: &K, a: &(K::E, K::E), b: &(K::E, K::E), c: &(K::E, K::E)) -> K::E {
    // det [[1, xa, ya], [1, xb, yb], [1, xc, yc]]
    //   = (xb - xa)(yc - ya) - (xc - xa)(yb - ya)
    let t1 = k.mul(&k.sub(&b.0, &a.0), &k.sub(&c.1, &a.1));
    let t2 = k.mul(&k.sub(&c.0, &a.0), &k.sub(&b.1, &a.1));
    k.sub(&t1, &t2)
}

impl<K: ExtField> Net3<K> {
    pub fn new(
        curve: ExtCurve<K>,
        p1: (K::E, K::E),
        p2: (K::E, K::E),
        p3: (K::E, K::E),
    ) -> Result<Self, String> {
        let k = &curve.k;
        if !curve.on_curve(&p1) || !curve.on_curve(&p2) || !curve.on_curve(&p3) {
            return Err("Net3 column point is not on the curve".to_string());
        }
        if p1.0 == p2.0 || p1.0 == p3.0 || p2.0 == p3.0 {
            return Err("Net3 columns must have pairwise distinct x-coordinates".to_string());
        }
        let z1 = curve.z_val(&p1);
        let z2 = curve.z_val(&p2);
        let z3 = curve.z_val(&p3);
        if k.is_zero(&z1) || k.is_zero(&z2) || k.is_zero(&z3) {
            return Err("Net3 columns must not be 2-torsion (Z_i == 0)".to_string());
        }

        let mut memo: HashMap<(i64, i64, i64), K::E> = HashMap::new();
        let insert_odd = |m: &mut HashMap<(i64, i64, i64), K::E>, v: (i64, i64, i64), w: K::E| {
            m.insert(v, w.clone());
            m.insert((-v.0, -v.1, -v.2), k.neg(&w));
        };

        memo.insert((0, 0, 0), k.zero());
        // Singletons and pair sums.
        insert_odd(&mut memo, (1, 0, 0), k.one());
        insert_odd(&mut memo, (0, 1, 0), k.one());
        insert_odd(&mut memo, (0, 0, 1), k.one());
        insert_odd(&mut memo, (1, 1, 0), k.one());
        insert_odd(&mut memo, (1, 0, 1), k.one());
        insert_odd(&mut memo, (0, 1, 1), k.one());

        // Pair differences: W(e_i - e_j) = x_j - x_i.
        let d12 = k.sub(&p2.0, &p1.0);
        let d13 = k.sub(&p3.0, &p1.0);
        let d23 = k.sub(&p3.0, &p2.0);
        insert_odd(&mut memo, (1, -1, 0), d12.clone());
        insert_odd(&mut memo, (1, 0, -1), d13.clone());
        insert_odd(&mut memo, (0, 1, -1), d23.clone());

        // All 8 sign combinations of (+/-1, +/-1, +/-1) in exact closed form:
        //   W(1, 1, 1)  = det(P1, P2, P3) / (d12 * d13 * d23)
        //   W(1, 1,-1)  = -det(P1, P2, -P3) / d12
        //   W(1,-1, 1)  =  det(P1, -P2, P3) / d13
        //   W(-1,1, 1)  = -det(-P1, P2, P3) / d23
        let np1 = curve.neg(&Some(p1.clone())).unwrap();
        let np2 = curve.neg(&Some(p2.clone())).unwrap();
        let np3 = curve.neg(&Some(p3.clone())).unwrap();
        let w111 = k.mul(&det3(k, &p1, &p2, &p3), &k.inv(&k.mul(&k.mul(&d12, &d13), &d23)));
        let w11m = k.neg(&k.mul(&det3(k, &p1, &p2, &np3), &k.inv(&d12)));
        let w1m1 = k.mul(&det3(k, &p1, &np2, &p3), &k.inv(&d13));
        let wm11 = k.neg(&k.mul(&det3(k, &np1, &p2, &p3), &k.inv(&d23)));
        insert_odd(&mut memo, (1, 1, 1), w111.clone());
        insert_odd(&mut memo, (1, 1, -1), w11m.clone());
        insert_odd(&mut memo, (1, -1, 1), w1m1.clone());
        insert_odd(&mut memo, (-1, 1, 1), wm11.clone());

        // Axes up to 4 via division polynomials (always exact, no division).
        let (p1_3, p1_4) = curve.psi34(&p1);
        let (p2_3, p2_4) = curve.psi34(&p2);
        let (p3_3, p3_4) = curve.psi34(&p3);
        insert_odd(&mut memo, (2, 0, 0), z1.clone());
        insert_odd(&mut memo, (3, 0, 0), p1_3);
        insert_odd(&mut memo, (4, 0, 0), p1_4);
        insert_odd(&mut memo, (0, 2, 0), z2);
        insert_odd(&mut memo, (0, 3, 0), p2_3);
        insert_odd(&mut memo, (0, 4, 0), p2_4);
        insert_odd(&mut memo, (0, 0, 2), z3);
        insert_odd(&mut memo, (0, 0, 3), p3_3);
        insert_odd(&mut memo, (0, 0, 4), p3_4);

        // Choose nonzero parity pivots for doubling recursion.
        let (odd_pivot, odd_pivot_val) = if !k.is_zero(&w111) {
            ((1, 1, 1), w111)
        } else if !k.is_zero(&w11m) {
            ((1, 1, -1), w11m)
        } else if !k.is_zero(&w1m1) {
            ((1, -1, 1), w1m1)
        } else if !k.is_zero(&wm11) {
            ((-1, 1, 1), wm11)
        } else {
            return Err("all four (+/-1,+/-1,+/-1) net values vanished".to_string());
        };
        let pivots = [
            ((2, 0, 0), k.inv(&z1)),
            ((1, 0, 0), k.one()),
            ((0, 1, 0), k.one()),
            ((1, 1, 0), k.one()),
            ((0, 0, 1), k.one()),
            ((1, 0, 1), k.one()),
            ((0, 1, 1), k.one()),
            (odd_pivot, k.inv(&odd_pivot_val)),
        ];

        let mut net = Net3 {
            curve,
            p1,
            p2,
            p3,
            pivots,
            memo,
            memo_big: HashMap::new(),
        };
        // Fill the base box {-4..4}^3 in increasing L1-norm order using exact
        // 4-term recurrences from strictly smaller L1-norm terms (zero
        // reliance on absence of small relations between P1 and P2). Radius 4
        // guarantees strict L-inf shrinkage for all |v|_inf >= 5 even when
        // b0 = (2, 0, 0) (since (5+1)/2 + 1 = 4 < 5 and (6+2)/2 + 1 = 5 < 6).
        net.fill_base_box(4)?;
        Ok(net)
    }

    fn point_i64(&self, v: (i64, i64, i64)) -> ExtPt<K> {
        let a = self.curve.mul_i64(v.0, &Some(self.p1.clone()));
        let b = self.curve.mul_i64(v.1, &Some(self.p2.clone()));
        let c = self.curve.mul_i64(v.2, &Some(self.p3.clone()));
        self.curve.add(&self.curve.add(&a, &b), &c)
    }

    fn fill_base_box(&mut self, rad: i64) -> Result<(), String> {
        let mut vecs: Vec<(i64, i64, i64)> = Vec::new();
        for a in -rad..=rad {
            for b in -rad..=rad {
                for c in -rad..=rad {
                    if !self.memo.contains_key(&(a, b, c)) {
                        vecs.push((a, b, c));
                    }
                }
            }
        }
        // Sort by L1 norm, then L-inf norm.
        vecs.sort_by_key(|&(a, b, c)| (a.abs() + b.abs() + c.abs(), a.abs().max(b.abs()).max(c.abs())));

        let shifts: [(i64, i64, i64); 6] = [
            (1, 0, 0),
            (0, 1, 0),
            (0, 0, 1),
            (1, 1, 0),
            (1, 0, 1),
            (0, 1, 1),
        ];

        for v in vecs {
            if self.memo.contains_key(&v) {
                continue;
            }
            let k = self.curve.k.clone();
            if self.point_i64(v).is_none() {
                self.memo.insert(v, k.zero());
                self.memo.insert((-v.0, -v.1, -v.2), k.zero());
                continue;
            }
            let val = self.compute_from_memo(v, &shifts)?;
            self.memo.insert(v, val.clone());
            self.memo.insert((-v.0, -v.1, -v.2), k.neg(&val));
        }
        Ok(())
    }

    /// Compute `W(v)` from already-memoised entries using the 4-term net
    /// identity `W(u+v') W(u-v') W(w)^2 = W(u+w)W(u-w)W(v')^2 - W(v'+w)W(v'-w)W(u)^2`
    /// or the coordinate identity `W(u+e)W(u-e) = (x(e) - x(R_u)) W(u)^2`.
    fn compute_from_memo(
        &self,
        t: (i64, i64, i64),
        shifts: &[(i64, i64, i64)],
    ) -> Result<K::E, String> {
        let k = &self.curve.k;
        let axes = [
            ((1i64, 0, 0), &self.p1.0),
            ((0, 1, 0), &self.p2.0),
            ((0, 0, 1), &self.p3.0),
        ];
        // Method 1: W(u+e) W(u-e) = (x_e - x(R_u)) W(u)^2 with u = t - s*e.
        for &(e, xe) in &axes {
            for sign in [-1i64, 1] {
                let se = (sign * e.0, sign * e.1, sign * e.2);
                let u = (t.0 - se.0, t.1 - se.1, t.2 - se.2);
                let um = (t.0 - 2 * se.0, t.1 - 2 * se.1, t.2 - 2 * se.2);
                if let (Some(wu), Some(wum)) = (self.memo.get(&u), self.memo.get(&um)) {
                    if !k.is_zero(wum) && !k.is_zero(wu) {
                        if let Some((xu, _)) = self.point_i64(u) {
                            let num = k.mul(&k.sub(xe, &xu), &k.sq(wu));
                            return Ok(k.mul(&num, &k.inv(wum)));
                        }
                    }
                }
            }
        }
        // Method 2: 4-term recurrence with u + v' = t, small v' in {-2..2}^3.
        for v0 in -2i64..=2 {
            for v1 in -2i64..=2 {
                for v2 in -2i64..=2 {
                    let vp = (v0, v1, v2);
                    let u = (t.0 - v0, t.1 - v1, t.2 - v2);
                    let diff = (u.0 - vp.0, u.1 - vp.1, u.2 - vp.2);
                    let Some(wdiff) = self.memo.get(&diff) else { continue };
                    if k.is_zero(wdiff) {
                        continue;
                    }
                    let (Some(wu), Some(wvp)) = (self.memo.get(&u), self.memo.get(&vp)) else {
                        continue;
                    };
                    for &w in shifts {
                        let Some(ww) = self.memo.get(&w) else { continue };
                        if k.is_zero(ww) {
                            continue;
                        }
                        let upw = (u.0 + w.0, u.1 + w.1, u.2 + w.2);
                        let umw = (u.0 - w.0, u.1 - w.1, u.2 - w.2);
                        let vpw = (vp.0 + w.0, vp.1 + w.1, vp.2 + w.2);
                        let vmw = (vp.0 - w.0, vp.1 - w.1, vp.2 - w.2);
                        if let (Some(a), Some(b), Some(c), Some(d)) = (
                            self.memo.get(&upw),
                            self.memo.get(&umw),
                            self.memo.get(&vpw),
                            self.memo.get(&vmw),
                        ) {
                            let lhs1 = k.mul(&k.mul(a, b), &k.sq(wvp));
                            let lhs2 = k.mul(&k.mul(c, d), &k.sq(wu));
                            let denom = k.mul(wdiff, &k.sq(ww));
                            return Ok(k.mul(&k.sub(&lhs1, &lhs2), &k.inv(&denom)));
                        }
                    }
                }
            }
        }
        Err(format!("Net3 base-box recurrence could not resolve {:?}", t))
    }

    /// Evaluate `W_{(a, b, c)}(P1, P2, P3)` for `i64` indices via Kiltz
    /// Section 18.3 doubling recursion.
    pub fn w(&mut self, v: (i64, i64, i64)) -> K::E {
        if let Some(val) = self.memo.get(&v) {
            return val.clone();
        }
        let parity = ((v.0.rem_euclid(2))
            | ((v.1.rem_euclid(2)) << 1)
            | ((v.2.rem_euclid(2)) << 2)) as usize;
        let (b0, wb0_inv) = (self.pivots[parity].0, self.pivots[parity].1.clone());
        let u = ((v.0 + b0.0) / 2, (v.1 + b0.1) / 2, (v.2 + b0.2) / 2);
        let w = ((v.0 - b0.0) / 2, (v.1 - b0.1) / 2, (v.2 - b0.2) / 2);
        let wu = self.w(u);
        let ww = self.w(w);
        let wu_pe = self.w((u.0 + 1, u.1, u.2));
        let wu_me = self.w((u.0 - 1, u.1, u.2));
        let ww_pe = self.w((w.0 + 1, w.1, w.2));
        let ww_me = self.w((w.0 - 1, w.1, w.2));
        let k = &self.curve.k;
        let t1 = k.mul(&k.mul(&wu_pe, &wu_me), &k.sq(&ww));
        let t2 = k.mul(&k.mul(&ww_pe, &ww_me), &k.sq(&wu));
        let val = k.mul(&k.sub(&t1, &t2), &wb0_inv);
        self.memo.insert(v, val.clone());
        self.memo.insert((-v.0, -v.1, -v.2), k.neg(&val));
        val
    }

    /// Evaluate `W_{(a, b, c)}(P1, P2, P3)` for arbitrary-size `BigInt` indices
    /// (used for real 129-bit ECC2K-130 single-sample evaluation).
    pub fn w_big(&mut self, v: &(BigInt, BigInt, BigInt)) -> K::E {
        if let (Some(a), Some(b), Some(c)) = (v.0.to_i64(), v.1.to_i64(), v.2.to_i64()) {
            if a.abs() <= 4 && b.abs() <= 4 && c.abs() <= 4 {
                return self.w((a, b, c));
            }
        }
        if let Some(val) = self.memo_big.get(v) {
            return val.clone();
        }
        let p0 = if v.0.is_odd() { 1usize } else { 0 };
        let p1 = if v.1.is_odd() { 2usize } else { 0 };
        let p2 = if v.2.is_odd() { 4usize } else { 0 };
        let (b0, wb0_inv) = (self.pivots[p0 | p1 | p2].0, self.pivots[p0 | p1 | p2].1.clone());
        let two = BigInt::from(2);
        let u = (
            (&v.0 + BigInt::from(b0.0)) / &two,
            (&v.1 + BigInt::from(b0.1)) / &two,
            (&v.2 + BigInt::from(b0.2)) / &two,
        );
        let w = (
            (&v.0 - BigInt::from(b0.0)) / &two,
            (&v.1 - BigInt::from(b0.1)) / &two,
            (&v.2 - BigInt::from(b0.2)) / &two,
        );
        let one = BigInt::one();
        let wu = self.w_big(&u);
        let ww = self.w_big(&w);
        let wu_pe = self.w_big(&(&u.0 + &one, u.1.clone(), u.2.clone()));
        let wu_me = self.w_big(&(&u.0 - &one, u.1.clone(), u.2.clone()));
        let ww_pe = self.w_big(&(&w.0 + &one, w.1.clone(), w.2.clone()));
        let ww_me = self.w_big(&(&w.0 - &one, w.1.clone(), w.2.clone()));
        let k = &self.curve.k;
        let t1 = k.mul(&k.mul(&wu_pe, &wu_me), &k.sq(&ww));
        let t2 = k.mul(&k.mul(&ww_pe, &ww_me), &k.sq(&wu));
        let val = k.mul(&k.sub(&t1, &t2), &wb0_inv);
        self.memo_big.insert(v.clone(), val.clone());
        val
    }
}

/// Rank-1 elliptic net `W_n(B)` (division sequence) over `ExtField`, used to
/// compute `Gamma_B` for `B in {P, Q, P+Q}` in Lemma 23.1.
pub fn rank1_net_big<K: ExtField>(curve: &ExtCurve<K>, b: &(K::E, K::E), n: &BigInt) -> K::E {
    let k = &curve.k;
    let z = curve.z_val(b);
    let z_inv = k.inv(&z);
    let (p3, p4) = curve.psi34(b);
    let mut memo: HashMap<BigInt, K::E> = HashMap::new();
    memo.insert(BigInt::zero(), k.zero());
    memo.insert(BigInt::one(), k.one());
    memo.insert(BigInt::from(2), z);
    memo.insert(BigInt::from(3), p3);
    memo.insert(BigInt::from(4), p4);

    fn eval<K: ExtField>(
        k: &K,
        z_inv: &K::E,
        m: &BigInt,
        memo: &mut HashMap<BigInt, K::E>,
    ) -> K::E {
        if m.is_negative() {
            return k.neg(&eval(k, z_inv, &(-m), memo));
        }
        if let Some(v) = memo.get(m) {
            return v.clone();
        }
        let two = BigInt::from(2);
        let one = BigInt::one();
        let val = if m.is_odd() {
            // m = 2h + 1: W_{2h+1} = W_{h+2} W_h^3 - W_{h-1} W_{h+1}^3
            let h = (m - &one) / &two;
            let fp2 = eval(k, z_inv, &(&h + &two), memo);
            let fp1 = eval(k, z_inv, &(&h + &one), memo);
            let fm0 = eval(k, z_inv, &h, memo);
            let fm1 = eval(k, z_inv, &(&h - &one), memo);
            let t1 = k.mul(&fp2, &k.mul(&k.sq(&fm0), &fm0));
            let t2 = k.mul(&fm1, &k.mul(&k.sq(&fp1), &fp1));
            k.sub(&t1, &t2)
        } else {
            // m = 2h: W_{2h} = W_h (W_{h+2} W_{h-1}^2 - W_{h-2} W_{h+1}^2) / W_2
            let h = m / &two;
            let fp2 = eval(k, z_inv, &(&h + &two), memo);
            let fp1 = eval(k, z_inv, &(&h + &one), memo);
            let fm0 = eval(k, z_inv, &h, memo);
            let fm1 = eval(k, z_inv, &(&h - &one), memo);
            let fm2 = eval(k, z_inv, &(&h - &two), memo);
            let t1 = k.mul(&fp2, &k.sq(&fm1));
            let t2 = k.mul(&fm2, &k.sq(&fp1));
            k.mul(&k.mul(&fm0, &k.sub(&t1, &t2)), z_inv)
        };
        memo.insert(m.clone(), val.clone());
        val
    }

    eval(k, &z_inv, n, &mut memo)
}

// ── Section 16 & 23.1: Isotropic plane V_X in F_ell^4 ───────────────────────

fn mod_inv_big(a: &BigUint, m: &BigUint) -> BigUint {
    let a_i = BigInt::from(a.clone());
    let m_i = BigInt::from(m.clone());
    let eg = a_i.extended_gcd(&m_i);
    assert_eq!(eg.gcd, BigInt::one(), "mod_inv_big: not coprime");
    eg.x.mod_floor(&m_i).to_biguint().unwrap()
}

fn mod_pow_big(base: &BigUint, exp: &BigUint, m: &BigUint) -> BigUint {
    base.modpow(exp, m)
}

/// Deterministic solution of `a0^2 + b0^2 = -1 (mod ell)` for prime `ell > 3`
/// (Kiltz Section 23.1).
///
/// * For `ell = 1 mod 4`: `b0 = 0`, `a0 = sqrt(-1) mod ell`.
/// * For `ell = 3 mod 4`: exact norm-one doubling tower in `F_{ell^2} = F_ell[i]`
///   starting from `z = i`, doubling the 2-power order of `z` via
///   `c = 2 + z + z^{-1}` until `-c` is a square, then returning `(1 + z)/sqrt(-c)`.
pub fn solve_sum_of_two_squares_neg_one(ell: &BigUint) -> (BigUint, BigUint) {
    let one = BigUint::one();
    let two = BigUint::from(2u8);
    let four = BigUint::from(4u8);
    let rem4 = (ell % &four).to_u64().unwrap();
    let neg_one = ell - &one;

    if rem4 == 1 {
        let exp = (ell - &one) / &four;
        let half = (ell - &one) / &two;
        let mut g = BigUint::from(2u8);
        loop {
            if mod_pow_big(&g, &half, ell) == neg_one {
                let a0 = mod_pow_big(&g, &exp, ell);
                assert_eq!((&a0 * &a0) % ell, neg_one);
                return (a0, BigUint::zero());
            }
            g += &one;
        }
    }

    assert_eq!(rem4, 3, "ell must be an odd prime");
    // Norm-1 tower in F_{ell^2} = F_ell[i], i^2 = -1.
    let half = (ell - &one) / &two;
    let sqrt_exp = (ell + &one) / &four;
    let add_m = |x: &BigUint, y: &BigUint| (x + y) % ell;
    let sub_m = |x: &BigUint, y: &BigUint| (x + ell - (y % ell)) % ell;
    let mul_m = |x: &BigUint, y: &BigUint| (x * y) % ell;
    // Start at z = i = (0, 1). Since N(z) = 1, z^{-1} = conj(z) = (z0, -z1),
    // so c = 2 + z + z^{-1} = 2 + 2*z0 in F_ell!
    let mut z0 = BigUint::zero();
    let mut z1 = one.clone();
    loop {
        let c = add_m(&two, &add_m(&z0, &z0));
        assert!(!c.is_zero(), "z = -1 should never occur in the norm-1 tower");
        if mod_pow_big(&c, &half, ell) == one {
            let sc = mod_pow_big(&c, &sqrt_exp, ell);
            let sc_inv = mod_inv_big(&sc, ell);
            z0 = mul_m(&add_m(&one, &z0), &sc_inv);
            z1 = mul_m(&z1, &sc_inv);
        } else {
            let neg_c = sub_m(&BigUint::zero(), &c);
            let snc = mod_pow_big(&neg_c, &sqrt_exp, ell);
            let snc_inv = mod_inv_big(&snc, ell);
            let a0 = mul_m(&add_m(&one, &z0), &snc_inv);
            let b0 = mul_m(&z1, &snc_inv);
            assert_eq!(add_m(&mul_m(&a0, &a0), &mul_m(&b0, &b0)), neg_one);
            return (a0, b0);
        }
    }
}

/// The maximal isotropic plane pencil `V_X = <u(X), v(X)>` in `F_ell^4`
/// (Kiltz Section 16, eq. (16.1)).
#[derive(Clone, Debug)]
pub struct IsotropicPlane {
    pub ell: BigUint,
    pub a0: BigUint,
    pub b0: BigUint,
    pub e1: [BigUint; 4],
    pub e2: [BigUint; 4],
    pub d1: [BigUint; 4],
    pub d2: [BigUint; 4],
}

impl IsotropicPlane {
    pub fn new(ell: BigUint) -> Self {
        let (a0, b0) = solve_sum_of_two_squares_neg_one(&ell);
        let one = BigUint::one();
        let zero = BigUint::zero();
        let neg = |x: &BigUint| if x.is_zero() { BigUint::zero() } else { &ell - (x % &ell) };
        let inv2 = mod_inv_big(&BigUint::from(2u8), &ell);
        let half = |x: BigUint| (x * &inv2) % &ell;

        let e1 = [one.clone(), zero.clone(), a0.clone(), b0.clone()];
        let e2 = [zero.clone(), one.clone(), neg(&b0), a0.clone()];
        let d1 = [half(one.clone()), zero.clone(), half(neg(&a0)), half(neg(&b0))];
        let d2 = [zero.clone(), half(one.clone()), half(b0.clone()), half(neg(&a0))];

        let plane = IsotropicPlane { ell, a0, b0, e1, e2, d1, d2 };
        // Verify pairing identities e_i . d_j = delta_{ij}, e_i . e_j = d_i . d_j = 0.
        debug_assert_eq!(plane.dot(&plane.e1, &plane.e1), BigUint::zero());
        debug_assert_eq!(plane.dot(&plane.e2, &plane.e2), BigUint::zero());
        debug_assert_eq!(plane.dot(&plane.e1, &plane.e2), BigUint::zero());
        debug_assert_eq!(plane.dot(&plane.d1, &plane.d1), BigUint::zero());
        debug_assert_eq!(plane.dot(&plane.d2, &plane.d2), BigUint::zero());
        debug_assert_eq!(plane.dot(&plane.d1, &plane.d2), BigUint::zero());
        debug_assert_eq!(plane.dot(&plane.e1, &plane.d1), BigUint::one());
        debug_assert_eq!(plane.dot(&plane.e2, &plane.d2), BigUint::one());
        debug_assert_eq!(plane.dot(&plane.e1, &plane.d2), BigUint::zero());
        debug_assert_eq!(plane.dot(&plane.e2, &plane.d1), BigUint::zero());
        plane
    }

    pub fn dot(&self, u: &[BigUint; 4], v: &[BigUint; 4]) -> BigUint {
        let mut s = BigUint::zero();
        for i in 0..4 {
            s += &u[i] * &v[i];
        }
        s % &self.ell
    }

    /// `u(X) = e1 + X d2 (mod ell)`.
    pub fn u_of(&self, x: &BigUint) -> [BigUint; 4] {
        std::array::from_fn(|i| (&self.e1[i] + x * &self.d2[i]) % &self.ell)
    }

    /// `v(X) = e2 - X d1 (mod ell)`.
    pub fn v_of(&self, x: &BigUint) -> [BigUint; 4] {
        std::array::from_fn(|i| {
            let term = (x * &self.d1[i]) % &self.ell;
            (&self.e2[i] + &self.ell - term) % &self.ell
        })
    }

    /// Fixed centered integer representatives `(a, b)` for `j u + k v = a + x b mod ell`
    /// with `a = j e1 + k e2`, `b = j d2 - k d1`, reduced into `[-ell/2, ell/2]`,
    /// together with the exact quotients `((a.a)/ell, (b.b)/ell, (a.b)/ell)`.
    pub fn ab_vectors_i64(&self, j: i64, k: i64) -> ([i64; 4], [i64; 4], i64, i64, i64) {
        let ell = self.ell.to_i64().expect("ell fits i64");
        let half = ell / 2;
        let center = |v: i128| -> i64 {
            let r = v.rem_euclid(ell as i128) as i64;
            if r > half { r - ell } else { r }
        };
        let mut a = [0i64; 4];
        let mut b = [0i64; 4];
        for i in 0..4 {
            let e1i = self.e1[i].to_i64().unwrap() as i128;
            let e2i = self.e2[i].to_i64().unwrap() as i128;
            let d1i = self.d1[i].to_i64().unwrap() as i128;
            let d2i = self.d2[i].to_i64().unwrap() as i128;
            a[i] = center(j as i128 * e1i + k as i128 * e2i);
            b[i] = center(j as i128 * d2i - k as i128 * d1i);
        }
        let aa: i128 = a.iter().map(|&v| (v as i128) * (v as i128)).sum();
        let bb: i128 = b.iter().map(|&v| (v as i128) * (v as i128)).sum();
        let ab: i128 = a.iter().zip(b.iter()).map(|(&x, &y)| (x as i128) * (y as i128)).sum();
        debug_assert_eq!(aa % ell as i128, 0);
        debug_assert_eq!(bb % ell as i128, 0);
        debug_assert_eq!(ab % ell as i128, 0);
        (a, b, (aa / ell as i128) as i64, (bb / ell as i128) as i64, (ab / ell as i128) as i64)
    }

    /// Arbitrary-precision version of `ab_vectors_i64` for large `ell` (e.g.
    /// the 129-bit ECC2K-130 prime order).
    pub fn ab_vectors_big(
        &self,
        j: &BigInt,
        k: &BigInt,
    ) -> ([BigInt; 4], [BigInt; 4], BigInt, BigInt, BigInt) {
        let ell_i = BigInt::from(self.ell.clone());
        let half = &ell_i / BigInt::from(2);
        let center = |v: BigInt| -> BigInt {
            let r = v.mod_floor(&ell_i);
            if r > half { r - &ell_i } else { r }
        };
        let a: [BigInt; 4] = std::array::from_fn(|i| {
            center(j * BigInt::from(self.e1[i].clone()) + k * BigInt::from(self.e2[i].clone()))
        });
        let b: [BigInt; 4] = std::array::from_fn(|i| {
            center(j * BigInt::from(self.d2[i].clone()) - k * BigInt::from(self.d1[i].clone()))
        });
        let aa: BigInt = a.iter().map(|v| v * v).sum();
        let bb: BigInt = b.iter().map(|v| v * v).sum();
        let ab: BigInt = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
        debug_assert!((&aa % &ell_i).is_zero());
        debug_assert!((&bb % &ell_i).is_zero());
        debug_assert!((&ab % &ell_i).is_zero());
        (a, b, aa / &ell_i, bb / &ell_i, ab / &ell_i)
    }
}

// ── Section 23.2 (Lemma 23.1): Coherent sample evaluator H_0(z, j, k) ───────

/// Precomputed normalization constants for one auxiliary prime `r` and point
/// `T_r in E(K)[r]` (Lemma 23.1).
pub struct ProbeContext<K: ExtField> {
    pub curve: ExtCurve<K>,
    pub ell: BigUint,
    pub r: u64,
    pub p: (K::E, K::E),
    pub q: (K::E, K::E),
    pub t_r: (K::E, K::E),
    pub d1: (K::E, K::E),
    pub gamma_p: K::E,
    pub gamma_q: K::E,
    pub delta_ell: K::E,
    pub beta_p: K::E,
    pub beta_q: K::E,
    pub net: Net3<K>,
}

/// Compute `Gamma_B = gamma_B^ell` from `B` alone using Lemma 23.1:
/// `Gamma_B^{ell + 2j} = W_j(B) / W_{ell + j}(B)` for `j = 1, 2`,
/// with the closed-form Bézout identity `(ell+2)(ell+3)/2 - (ell+4)(ell+1)/2 = 1`.
pub fn compute_gamma_b<K: ExtField>(
    curve: &ExtCurve<K>,
    b: &(K::E, K::E),
    ell: &BigUint,
) -> K::E {
    let k = &curve.k;
    let ell_i = BigInt::from(ell.clone());
    let one_i = BigInt::one();
    let two_i = BigInt::from(2);
    let w1 = k.one();
    let w2 = curve.z_val(b);
    let w_l1 = rank1_net_big(curve, b, &(&ell_i + &one_i));
    let w_l2 = rank1_net_big(curve, b, &(&ell_i + &two_i));
    let r1 = k.mul(&w1, &k.inv(&w_l1)); // Gamma_B^{ell + 2}
    let r2 = k.mul(&w2, &k.inv(&w_l2)); // Gamma_B^{ell + 4}
    let e1 = (ell + BigUint::from(3u8)) >> 1usize; // (ell + 3)/2
    let e2 = (ell + BigUint::one()) >> 1usize; // (ell + 1)/2
    let p1 = k.pow_big(&r1, &e1);
    let p2 = k.pow_big(&k.inv(&r2), &e2);
    let gamma = k.mul(&p1, &p2);
    // Self-check both defining equations.
    debug_assert_eq!(k.pow_big(&gamma, &(ell + BigUint::from(2u8))), r1);
    debug_assert_eq!(k.pow_big(&gamma, &(ell + BigUint::from(4u8))), r2);
    gamma
}

/// Compute `beta_{B, 1}` via (23.3) with `m = r` (`gcd(ell, r) = 1`):
/// * `beta^ell = 1 / (Gamma_B^ell * W_{ell, 1}(B, D1))`
/// * `beta^r   = (W_{1, 1} * W_{0, 1+r}) / (W_{1, 1+r} * W_{0, 1})`.
fn compute_beta_from_net3<K: ExtField>(
    net: &mut Net3<K>,
    is_p: bool,
    gamma_b: &K::E,
    ell: &BigUint,
    r: u64,
) -> K::E {
    let ell_i = BigInt::from(ell.clone());
    let r_i = BigInt::from(r);
    let zero = BigInt::zero();
    let one = BigInt::one();
    let one_plus_r = &one + &r_i;

    let eval2 = |net: &mut Net3<K>, s: &BigInt, c: &BigInt| -> K::E {
        if is_p {
            net.w_big(&(s.clone(), zero.clone(), c.clone()))
        } else {
            net.w_big(&(zero.clone(), s.clone(), c.clone()))
        }
    };

    let w_ell_1 = eval2(net, &ell_i, &one);
    let w_1_1 = eval2(net, &one, &one);
    let w_0_1r = eval2(net, &zero, &one_plus_r);
    let w_1_1r = eval2(net, &one, &one_plus_r);
    let w_0_1 = eval2(net, &zero, &one);

    let k = &net.curve.k;
    let beta_ell = k.inv(&k.mul(&k.pow_big(gamma_b, ell), &w_ell_1));
    let beta_r = k.mul(&k.mul(&w_1_1, &w_0_1r), &k.inv(&k.mul(&w_1_1r, &w_0_1)));

    // Bezout: u * ell + v * r = 1.
    let eg = ell_i.extended_gcd(&r_i);
    assert_eq!(eg.gcd, BigInt::one(), "ell and r must be coprime");
    let beta = k.mul(&k.pow_signed(&beta_ell, &eg.x), &k.pow_signed(&beta_r, &eg.y));
    debug_assert_eq!(k.pow_big(&beta, ell), beta_ell);
    debug_assert_eq!(k.pow_u64(&beta, r), beta_r);
    beta
}

impl<K: ExtField> ProbeContext<K> {
    pub fn new(
        curve: ExtCurve<K>,
        ell: BigUint,
        r: u64,
        p: (K::E, K::E),
        q: (K::E, K::E),
        t_r: (K::E, K::E),
    ) -> Result<Self, String> {
        let p_plus_q = curve
            .add(&Some(p.clone()), &Some(q.clone()))
            .ok_or_else(|| "P + Q == O (handle Q = -P directly first)".to_string())?;
        let d1 = curve
            .mul_big(&BigInt::from(ell.clone()), &Some(t_r.clone()))
            .ok_or_else(|| "[ell] T_r == O (r must not divide ell)".to_string())?;

        let gamma_p = compute_gamma_b(&curve, &p, &ell);
        let gamma_q = compute_gamma_b(&curve, &q, &ell);
        let gamma_pq = compute_gamma_b(&curve, &p_plus_q, &ell);
        let delta_ell = curve.k.mul(&gamma_pq, &curve.k.inv(&curve.k.mul(&gamma_p, &gamma_q)));

        let mut net = Net3::new(curve.clone(), p.clone(), q.clone(), d1.clone())?;
        let beta_p = compute_beta_from_net3(&mut net, true, &gamma_p, &ell, r);
        let beta_q = compute_beta_from_net3(&mut net, false, &gamma_q, &ell, r);

        Ok(ProbeContext {
            curve,
            ell,
            r,
            p,
            q,
            t_r,
            d1,
            gamma_p,
            gamma_q,
            delta_ell,
            beta_p,
            beta_q,
            net,
        })
    }

    /// Evaluate the coherent sample `H_0(z, j, k)` of Lemma 23.1 for arbitrary
    /// `BigInt` indices `(j, k)` and `z in Z^4` (using explicit integer lifts
    /// `(a, b)` of `j e1 + k e2` and `j d2 - k d1`).
    pub fn eval_h0_explicit(
        &mut self,
        a: &[BigInt; 4],
        b: &[BigInt; 4],
        z: &[i64; 4],
    ) -> K::E {
        let ell_i = BigInt::from(self.ell.clone());
        let aa: BigInt = a.iter().map(|v| v * v).sum();
        let bb: BigInt = b.iter().map(|v| v * v).sum();
        let ab: BigInt = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
        assert!((&aa % &ell_i).is_zero() && (&bb % &ell_i).is_zero() && (&ab % &ell_i).is_zero());
        let qa = aa / &ell_i;
        let qb = bb / &ell_i;
        let qab = ab / &ell_i;
        let k = self.curve.k.clone();
        let mut acc = k.mul(
            &k.mul(&k.pow_signed(&self.gamma_p, &qa), &k.pow_signed(&self.gamma_q, &qb)),
            &k.pow_signed(&self.delta_ell, &qab),
        );
        for i in 0..4 {
            let zi = BigInt::from(z[i]);
            let w_val = self.net.w_big(&(a[i].clone(), b[i].clone(), zi.clone()));
            let bp = k.pow_signed(&self.beta_p, &(&a[i] * &zi));
            let bq = k.pow_signed(&self.beta_q, &(&b[i] * &zi));
            acc = k.mul(&acc, &k.mul(&w_val, &k.mul(&bp, &bq)));
        }
        acc
    }

    /// Evaluate `H_0(z, j, k)` using the plane's centered representatives.
    pub fn eval_h0(&mut self, plane: &IsotropicPlane, z: &[i64; 4], j: &BigInt, k_idx: &BigInt) -> K::E {
        let (a, b, _, _, _) = plane.ab_vectors_big(j, k_idx);
        self.eval_h0_explicit(&a, &b, z)
    }

    /// Evaluate the complete plane sum `S_V(z T_r)` across all projective
    /// points `z in P^3(F_r)` by factoring the 4-coordinate product into
    /// `L(z1, z2)[idx] * R(z3, z4)[idx]` (exact double sum over `F_ell^2`).
    ///
    /// Returns the list of all projective points `z in P^3(F_r)` where the
    /// sum vanishes.
    pub fn zero_set_projective(&mut self, plane: &IsotropicPlane) -> Vec<[u64; 4]> {
        let ell = self.ell.to_u64().expect("direct double sum requires small ell") as usize;
        let r = self.r as usize;
        let n_jk = ell * ell;
        let k = self.curve.k.clone();

        // Precompute per-(j, k) global multiplier M[idx] and per-coordinate
        // tables T[coord][c][idx] = W(a_i, b_i, c) * beta_P^{a_i c} * beta_Q^{b_i c}.
        let mut mult = Vec::with_capacity(n_jk);
        let mut t_tab: Vec<Vec<Vec<K::E>>> = vec![vec![vec![k.zero(); n_jk]; r]; 4];

        for j in 0..ell {
            for kk in 0..ell {
                let idx = j * ell + kk;
                let (a, b, qa, qb, qab) = plane.ab_vectors_i64(j as i64, kk as i64);
                let m_val = k.mul(
                    &k.mul(&k.pow_i64(&self.gamma_p, qa), &k.pow_i64(&self.gamma_q, qb)),
                    &k.pow_i64(&self.delta_ell, qab),
                );
                mult.push(m_val);
                for coord in 0..4 {
                    let ai = a[coord];
                    let bi = b[coord];
                    let bp_step = k.pow_i64(&self.beta_p, ai);
                    let bq_step = k.pow_i64(&self.beta_q, bi);
                    let step = k.mul(&bp_step, &bq_step);
                    let mut b_pow = k.one();
                    for c in 0..r {
                        let w_val = self.net.w((ai, bi, c as i64));
                        t_tab[coord][c][idx] = k.mul(&w_val, &b_pow);
                        b_pow = k.mul(&b_pow, &step);
                    }
                }
            }
        }

        // Factor into L[z0 * r + z1][idx] = M[idx] * T[0][z0][idx] * T[1][z1][idx]
        // and         R[z2 * r + z3][idx] = T[2][z2][idx] * T[3][z3][idx].
        let mut left: Vec<Vec<K::E>> = Vec::with_capacity(r * r);
        let mut right: Vec<Vec<K::E>> = Vec::with_capacity(r * r);
        for z0 in 0..r {
            for z1 in 0..r {
                let mut row = Vec::with_capacity(n_jk);
                for idx in 0..n_jk {
                    let v = k.mul(&mult[idx], &k.mul(&t_tab[0][z0][idx], &t_tab[1][z1][idx]));
                    row.push(v);
                }
                left.push(row);
            }
        }
        for z2 in 0..r {
            for z3 in 0..r {
                let mut row = Vec::with_capacity(n_jk);
                for idx in 0..n_jk {
                    row.push(k.mul(&t_tab[2][z2][idx], &t_tab[3][z3][idx]));
                }
                right.push(row);
            }
        }

        // Enumerate projective points in P^3(F_r) (first nonzero coordinate == 1)
        // in parallel with rayon.
        let pts = projective_points_p3(self.r);
        pts.into_par_iter()
            .filter(|z| {
                let lrow = &left[(z[0] as usize) * r + (z[1] as usize)];
                let rrow = &right[(z[2] as usize) * r + (z[3] as usize)];
                k.dot_is_zero(lrow, rrow)
            })
            .collect()
    }
}

/// Canonical representatives of `P^3(F_r)` (first nonzero entry is `1`).
pub fn projective_points_p3(r: u64) -> Vec<[u64; 4]> {
    let mut out = Vec::with_capacity((r * r * r + r * r + r + 1) as usize);
    // (1, *, *, *)
    for b in 0..r {
        for c in 0..r {
            for d in 0..r {
                out.push([1, b, c, d]);
            }
        }
    }
    // (0, 1, *, *)
    for c in 0..r {
        for d in 0..r {
            out.push([0, 1, c, d]);
        }
    }
    // (0, 0, 1, *)
    for d in 0..r {
        out.push([0, 0, 1, d]);
    }
    // (0, 0, 0, 1)
    out.push([0, 0, 0, 1]);
    out
}

fn canonicalize_p3(mut v: [u64; 4], r: u64) -> Option<[u64; 4]> {
    for x in &mut v {
        *x %= r;
    }
    let first = v.iter().position(|&x| x != 0)?;
    let inv = mod_inv_u64(v[first], r);
    for x in &mut v {
        *x = (*x * inv) % r;
    }
    Some(v)
}

fn mod_inv_u64(a: u64, p: u64) -> u64 {
    Fp::new(p).expect("prime modulus").inv(a % p)
}

// ── Section 21: Hyperplane extraction, CRT of F(Y, Z), and GCD recovery ─────

/// Extract the exact four projective normals `w in P^3(F_r)` whose hyperplanes
/// `{z : w . z = 0}` are contained in the zero set (Section 21).
pub fn extract_four_hyperplanes(r: u64, zero_set: &[[u64; 4]]) -> Result<Vec<[u64; 4]>, String> {
    let zset: std::collections::HashSet<[u64; 4]> = zero_set.iter().copied().collect();
    let all_w = projective_points_p3(r);
    let mut normals = Vec::new();
    for w in all_w {
        // Check every z in H_w = {z in P^3(F_r) : w . z == 0}.
        // Pivot on the first nonzero entry of w (which is 1 by canonicalization).
        let piv = w.iter().position(|&x| x != 0).unwrap();
        let others: Vec<usize> = (0..4).filter(|&i| i != piv).collect();
        let mut contained = true;
        // Enumerate projective triples (t0, t1, t2) in P^2(F_r) for the 3 free coords.
        'check: for mode in 0..3 {
            let ranges: [std::ops::Range<u64>; 3] = match mode {
                0 => [1..2, 0..r, 0..r],
                1 => [0..1, 1..2, 0..r],
                _ => [0..1, 0..1, 1..2],
            };
            for t0 in ranges[0].clone() {
                for t1 in ranges[1].clone() {
                    for t2 in ranges[2].clone() {
                        let ts = [t0, t1, t2];
                        let mut z = [0u64; 4];
                        let mut s = 0u64;
                        for idx in 0..3 {
                            z[others[idx]] = ts[idx];
                            s = (s + w[others[idx]] * ts[idx]) % r;
                        }
                        z[piv] = (r - s) % r;
                        let zc = canonicalize_p3(z, r).unwrap();
                        if !zset.contains(&zc) {
                            contained = false;
                            break 'check;
                        }
                    }
                }
            }
        }
        if contained {
            normals.push(w);
        }
    }
    if normals.len() != 4 {
        return Err(format!(
            "expected exactly 4 hyperplanes mod {r}, found {} (zero_set size = {})",
            normals.len(),
            zero_set.len()
        ));
    }
    Ok(normals)
}

/// Ordered monomial list of homogeneous degree `deg` in 4 variables `(Z0..Z3)`.
pub fn monomials_4(deg: usize) -> Vec<[usize; 4]> {
    let mut out = Vec::new();
    for a in 0..=deg {
        for b in 0..=(deg - a) {
            for c in 0..=(deg - a - b) {
                let d = deg - a - b - c;
                out.push([a, b, c, d]);
            }
        }
    }
    out
}

/// `F_r(Y, Z) = prod_{i=1}^4 (Y - q_i(Z)) mod r` where `q_i(Z) = ell (w_i . Z)^2 / (w_i . w_i)`.
/// Returns the 4 elementary symmetric polynomials `(e1, e2, e3, e4)` modulo `r`,
/// indexed by `monomials_4(2*k)` (`k = 1..=4`, lengths 10, 35, 84, 165).
pub fn poly_f_mod_r(
    ell: &BigUint,
    r: u64,
    normals: &[[u64; 4]],
) -> Result<[Vec<u64>; 4], String> {
    assert_eq!(normals.len(), 4);
    let ell_r = (ell % BigUint::from(r)).to_u64().unwrap();
    let m2 = monomials_4(2);
    let idx2: HashMap<[usize; 4], usize> = m2.iter().enumerate().map(|(i, &m)| (m, i)).collect();

    // Build q_i(Z) = ell * (w_i . Z)^2 / (w_i . w_i) mod r.
    let mut qs: Vec<Vec<u64>> = Vec::with_capacity(4);
    for w in normals {
        let norm_sq: u64 = w.iter().map(|&x| (x * x) % r).sum::<u64>() % r;
        if norm_sq == 0 {
            return Err(format!("normal {:?} is isotropic mod {r}", w));
        }
        let scale = (ell_r * mod_inv_u64(norm_sq, r)) % r;
        let mut q = vec![0u64; m2.len()];
        for a in 0..4 {
            for b in a..4 {
                let mut exp = [0usize; 4];
                exp[a] += 1;
                exp[b] += 1;
                let mult = if a == b { 1 } else { 2 };
                let coeff = (scale * mult % r) * ((w[a] * w[b]) % r) % r;
                q[idx2[&exp]] = coeff;
            }
        }
        qs.push(q);
    }

    // Helper: multiply homogeneous poly of degree d1 by homogeneous poly of degree d2 mod r.
    let mul_hom = |p1: &[u64], d1: usize, p2: &[u64], d2: usize| -> Vec<u64> {
        let m1 = monomials_4(d1);
        let m2_l = monomials_4(d2);
        let md = monomials_4(d1 + d2);
        let idxd: HashMap<[usize; 4], usize> = md.iter().enumerate().map(|(i, &m)| (m, i)).collect();
        let mut out = vec![0u64; md.len()];
        for (i, &c1) in p1.iter().enumerate() {
            if c1 == 0 {
                continue;
            }
            for (j, &c2) in p2.iter().enumerate() {
                if c2 == 0 {
                    continue;
                }
                let e = [m1[i][0] + m2_l[j][0], m1[i][1] + m2_l[j][1], m1[i][2] + m2_l[j][2], m1[i][3] + m2_l[j][3]];
                let k_idx = idxd[&e];
                out[k_idx] = (out[k_idx] + c1 * c2) % r;
            }
        }
        out
    };

    // Elementary symmetric polynomials in (q0, q1, q2, q3):
    //   e1 = sum q_i
    let mut e1 = vec![0u64; m2.len()];
    for q in &qs {
        for i in 0..m2.len() {
            e1[i] = (e1[i] + q[i]) % r;
        }
    }
    // Automatic Section 21 self-check: e1(Z) == ell * (Z0^2 + Z1^2 + Z2^2 + Z3^2) mod r!
    for (i, exp) in m2.iter().enumerate() {
        let want = if exp.contains(&2) { ell_r } else { 0 };
        if e1[i] != want {
            return Err(format!(
                "e1 self-check failed mod {r} at monomial {:?}: got {}, expected {}",
                exp, e1[i], want
            ));
        }
    }

    // e2 = sum_{i<j} q_i q_j
    let mut e2 = vec![0u64; monomials_4(4).len()];
    for i in 0..4 {
        for j in (i + 1)..4 {
            let p = mul_hom(&qs[i], 2, &qs[j], 2);
            for t in 0..e2.len() {
                e2[t] = (e2[t] + p[t]) % r;
            }
        }
    }
    // e3 = sum_{i<j<k} q_i q_j q_k
    let mut e3 = vec![0u64; monomials_4(6).len()];
    for i in 0..4 {
        for j in (i + 1)..4 {
            let pij = mul_hom(&qs[i], 2, &qs[j], 2);
            for k_idx in (j + 1)..4 {
                let p = mul_hom(&pij, 4, &qs[k_idx], 2);
                for t in 0..e3.len() {
                    e3[t] = (e3[t] + p[t]) % r;
                }
            }
        }
    }
    // e4 = q0 q1 q2 q3
    let p01 = mul_hom(&qs[0], 2, &qs[1], 2);
    let p23 = mul_hom(&qs[2], 2, &qs[3], 2);
    let e4 = mul_hom(&p01, 4, &p23, 4);

    Ok([e1, e2, e3, e4])
}

/// Signed Chinese Remainder Theorem across pairwise coprime moduli.
pub fn crt_signed(residues: &[(u64, u64)]) -> BigInt {
    let mut m_prod = BigUint::one();
    let mut x = BigUint::zero();
    for &(rem, r) in residues {
        let r_big = BigUint::from(r);
        let rem_big = BigUint::from(rem % r);
        let cur_mod_r = &x % &r_big;
        let diff = (&rem_big + &r_big - cur_mod_r) % &r_big;
        let m_inv = mod_inv_big(&(&m_prod % &r_big), &r_big);
        let k = (diff * m_inv) % &r_big;
        x += &m_prod * k;
        m_prod *= r_big;
    }
    let half = &m_prod >> 1usize;
    if x > half {
        BigInt::from(x) - BigInt::from(m_prod)
    } else {
        BigInt::from(x)
    }
}

/// Reconstruct the integer polynomial `F(Y, Z)` (its 4 elementary symmetric
/// coefficient vectors `e1..e4`) via signed CRT over the collected probe
/// residues.
pub fn crt_reconstruct_f(probes: &[(u64, [Vec<u64>; 4])]) -> [Vec<BigInt>; 4] {
    std::array::from_fn(|k_idx| {
        let n_mon = probes[0].1[k_idx].len();
        (0..n_mon)
            .map(|m_idx| {
                let res: Vec<(u64, u64)> =
                    probes.iter().map(|(r, es)| (es[k_idx][m_idx], *r)).collect();
                crt_signed(&res)
            })
            .collect()
    })
}

/// Evaluate a homogeneous degree-`2k` integer polynomial in 4 variables at
/// `Z = u(X) = e1 + X d2 in F_ell[X]^4`, returning a univariate polynomial in
/// `F_ell[X]` of degree `<= 2k`.
fn eval_hom_at_u_of_x(
    coeffs: &[BigInt],
    deg: usize,
    plane: &IsotropicPlane,
    f_ell: &FpExt,
) -> Vec<u64> {
    let ell_i = BigInt::from(plane.ell.clone());
    let mons = monomials_4(deg);
    // Linear polynomials u_i(X) = e1[i] + d2[i] * X in F_ell[X].
    let u_lin: [Vec<u64>; 4] = std::array::from_fn(|i| {
        poly_trim(f_ell, &[plane.e1[i].to_u64().unwrap(), plane.d2[i].to_u64().unwrap()])
    });
    // Precompute powers u_i(X)^a for a = 0..=deg.
    let u_pows: [Vec<Vec<u64>>; 4] = std::array::from_fn(|i| {
        let mut p = Vec::with_capacity(deg + 1);
        p.push(vec![1u64]);
        for _ in 1..=deg {
            let next = poly_mul(f_ell, p.last().unwrap(), &u_lin[i]);
            p.push(next);
        }
        p
    });

    let mut acc: Vec<u64> = Vec::new();
    for (coeff, exp) in coeffs.iter().zip(mons.iter()) {
        let c_mod = coeff.mod_floor(&ell_i).to_u64().unwrap();
        if c_mod == 0 {
            continue;
        }
        let mut term = vec![c_mod];
        for i in 0..4 {
            if exp[i] > 0 {
                term = poly_mul(f_ell, &term, &u_pows[i][exp[i]]);
            }
        }
        acc = poly_add(f_ell, &acc, &term);
    }
    acc
}

/// Recover the unique scalar `x in F_ell` from the reconstructed integer
/// polynomial `F(Y, Z)` via Section 21: reduce mod `ell`, substitute
/// `Z = u(X)`, and take the monic gcd of the nonleading `Y`-coefficients
/// with `X^ell - X`.
pub fn recover_x_from_f(es: &[Vec<BigInt>; 4], plane: &IsotropicPlane) -> Result<u64, String> {
    let ell = plane.ell.to_u64().ok_or("ell must fit u64 for FpExt gcd")?;
    let f_ell = FpExt(Fp::new(ell).ok_or("ell must be prime >= 5")?);
    let mut g: Vec<u64> = Vec::new();
    for k_idx in 0..4 {
        let poly = eval_hom_at_u_of_x(&es[k_idx], 2 * (k_idx + 1), plane, &f_ell);
        if !poly.is_empty() {
            g = if g.is_empty() { poly_monic(&f_ell, &poly) } else { poly_gcd(&f_ell, &g, &poly) };
        }
    }
    if g.is_empty() {
        return Err("all nonleading coefficients of F(Y, u(X)) vanished mod ell".to_string());
    }
    // Remove multiplicity via gcd(g, X^ell - X).
    let x_poly = vec![0u64, 1];
    let x_ell = poly_powmod(&f_ell, &x_poly, &plane.ell, &g);
    let x_ell_minus_x = poly_sub(&f_ell, &x_ell, &x_poly);
    let lin = poly_gcd(&f_ell, &g, &x_ell_minus_x);
    if lin.len() != 2 {
        return Err(format!(
            "expected linear gcd X - x, got degree {} ({:?})",
            lin.len().saturating_sub(1),
            lin
        ));
    }
    // lin = [ -x, 1 ] => x = -lin[0] mod ell.
    Ok(f_ell.neg(&lin[0]))
}

// ── End-to-end solver over arbitrary base ExtField ──────────────────────────

/// Audit receipt for a single auxiliary prime probe `r`.
#[derive(Clone, Debug)]
pub struct ProbeReceipt {
    pub r: u64,
    pub ext_degree_over_base: usize,
    pub zero_set_size: usize,
    pub normals: Vec<[u64; 4]>,
}

/// Complete result of running Kiltz's Sections 16–23 algorithm on `(E, P, Q, ell)`.
#[derive(Clone, Debug)]
pub struct KiltzSolveResult {
    pub ell: u64,
    pub recovered_x: u64,
    pub verified: bool,
    pub direct_case: bool,
    pub probes: Vec<ProbeReceipt>,
    pub crt_modulus_bits: f64,
    pub required_crt_bits: f64,
    pub elapsed_ms: f64,
}

/// Run one auxiliary-prime probe `r` on a base curve `E/B`, automatically
/// building the minimal extension field `K = B(T_r)` containing an `r`-torsion
/// point, evaluating the complete double sum on `P^3(F_r)`, extracting the 4
/// hyperplanes, and computing `F_r(Y, Z)`.
pub fn run_probe<B: ExtField>(
    curve: &ExtCurve<B>,
    ell: &BigUint,
    plane: &IsotropicPlane,
    p: &(B::E, B::E),
    q: &(B::E, B::E),
    r: u64,
) -> Result<(ProbeReceipt, [Vec<u64>; 4]), String> {
    let f_r = curve.reduced_division_poly(r as usize);
    let factor = smallest_irreducible_factor(&curve.k, &f_r);
    let dx = factor.len() - 1;

    if dx == 1 {
        let x_t = curve.k.neg(&factor[0]);
        let b_lin = curve.k.add(&curve.k.mul(&curve.a1, &x_t), &curve.a3);
        let rhs = curve.rhs(&x_t);
        if let Some(y_t) = curve.k.solve_quadratic(&b_lin, &rhs) {
            let t_r = (x_t, y_t);
            assert!(curve.on_curve(&t_r));
            assert!(curve.mul_u64(r, &Some(t_r.clone())).is_none());
            let mut ctx = ProbeContext::new(curve.clone(), ell.clone(), r, p.clone(), q.clone(), t_r)?;
            let zeros = ctx.zero_set_projective(plane);
            let normals = extract_four_hyperplanes(r, &zeros)?;
            let f_mod_r = poly_f_mod_r(ell, r, &normals)?;
            return Ok((
                ProbeReceipt { r, ext_degree_over_base: 1, zero_set_size: zeros.len(), normals },
                f_mod_r,
            ));
        } else {
            let k2 = QuadOver::new(curve.k.clone(), b_lin, rhs);
            let c2 = curve.embed_into(k2.clone(), |e| k2.embed(e));
            let p2 = (k2.embed(&p.0), k2.embed(&p.1));
            let q2 = (k2.embed(&q.0), k2.embed(&q.1));
            let t_r = (k2.embed(&x_t), k2.gen());
            assert!(c2.on_curve(&t_r));
            assert!(c2.mul_u64(r, &Some(t_r.clone())).is_none());
            let mut ctx = ProbeContext::new(c2, ell.clone(), r, p2, q2, t_r)?;
            let zeros = ctx.zero_set_projective(plane);
            let normals = extract_four_hyperplanes(r, &zeros)?;
            let f_mod_r = poly_f_mod_r(ell, r, &normals)?;
            return Ok((
                ProbeReceipt { r, ext_degree_over_base: 2, zero_set_size: zeros.len(), normals },
                f_mod_r,
            ));
        }
    }

    let k1 = PolyExt::new(curve.k.clone(), factor);
    let c1 = curve.embed_into(k1.clone(), |e| k1.embed(e));
    let p1 = (k1.embed(&p.0), k1.embed(&p.1));
    let q1 = (k1.embed(&q.0), k1.embed(&q.1));
    let x_t = k1.gen();
    let b_lin = k1.add(&k1.mul(&c1.a1, &x_t), &c1.a3);
    let rhs = c1.rhs(&x_t);
    if let Some(y_t) = k1.solve_quadratic(&b_lin, &rhs) {
        let t_r = (x_t, y_t);
        assert!(c1.on_curve(&t_r));
        assert!(c1.mul_u64(r, &Some(t_r.clone())).is_none());
        let mut ctx = ProbeContext::new(c1, ell.clone(), r, p1, q1, t_r)?;
        let zeros = ctx.zero_set_projective(plane);
        let normals = extract_four_hyperplanes(r, &zeros)?;
        let f_mod_r = poly_f_mod_r(ell, r, &normals)?;
        Ok((
            ProbeReceipt { r, ext_degree_over_base: dx, zero_set_size: zeros.len(), normals },
            f_mod_r,
        ))
    } else {
        let k2 = QuadOver::new(k1, b_lin, rhs);
        let c2 = c1.embed_into(k2.clone(), |e| k2.embed(e));
        let p2 = (k2.embed(&p1.0), k2.embed(&p1.1));
        let q2 = (k2.embed(&q1.0), k2.embed(&q1.1));
        let t_r = (k2.embed(&x_t), k2.gen());
        assert!(c2.on_curve(&t_r));
        assert!(c2.mul_u64(r, &Some(t_r.clone())).is_none());
        let mut ctx = ProbeContext::new(c2, ell.clone(), r, p2, q2, t_r)?;
        let zeros = ctx.zero_set_projective(plane);
        let normals = extract_four_hyperplanes(r, &zeros)?;
        let f_mod_r = poly_f_mod_r(ell, r, &normals)?;
        Ok((
            ProbeReceipt { r, ext_degree_over_base: 2 * dx, zero_set_size: zeros.len(), normals },
            f_mod_r,
        ))
    }
}

/// Solve `Q = [x]P` for a point `P` of prime order `ell > 3` (`ell != p`)
/// using Kiltz's exact Sections 16–23 pipeline (direct double sum over
/// `F_ell^2`).
///
/// When `strict_crt` is `true`, probes continue until `prod r > 2 (1 + 4 ell)^4`
/// (exact Section 21 bound). When `false`, progressive CRT checks whether the
/// recovered `x` already satisfies `[x]P = Q` once `prod r` exceeds the
/// `e2`-level bound `2 * 6 * (4 ell)^2` (still deterministic and independently
/// verified against `[x]P = Q`).
pub fn solve_prime_order<B: ExtField>(
    curve: &ExtCurve<B>,
    p: &ExtPt<B>,
    q: &ExtPt<B>,
    ell: u64,
    strict_crt: bool,
) -> Result<KiltzSolveResult, String> {
    let t0 = std::time::Instant::now();
    let p_aff = p.as_ref().ok_or("P cannot be identity")?;
    assert!(is_prime_u64(ell) && ell > 3, "ell must be prime > 3");
    assert_ne!(ell, curve.k.characteristic(), "ell == p uses Semaev's additive differential");

    // Direct comparisons of Section 23.1: Q in {O, P, -P}.
    if q.is_none() {
        return Ok(KiltzSolveResult {
            ell,
            recovered_x: 0,
            verified: true,
            direct_case: true,
            probes: Vec::new(),
            crt_modulus_bits: 0.0,
            required_crt_bits: 0.0,
            elapsed_ms: t0.elapsed().as_secs_f64() * 1e3,
        });
    }
    let q_aff = q.as_ref().unwrap();
    if q_aff == p_aff {
        return Ok(KiltzSolveResult {
            ell,
            recovered_x: 1,
            verified: true,
            direct_case: true,
            probes: Vec::new(),
            crt_modulus_bits: 0.0,
            required_crt_bits: 0.0,
            elapsed_ms: t0.elapsed().as_secs_f64() * 1e3,
        });
    }
    if curve.neg(p).as_ref() == Some(q_aff) {
        return Ok(KiltzSolveResult {
            ell,
            recovered_x: ell - 1,
            verified: true,
            direct_case: true,
            probes: Vec::new(),
            crt_modulus_bits: 0.0,
            required_crt_bits: 0.0,
            elapsed_ms: t0.elapsed().as_secs_f64() * 1e3,
        });
    }

    let ell_big = BigUint::from(ell);
    let plane = IsotropicPlane::new(ell_big.clone());
    let char_p = curve.k.characteristic();

    // Section 21 CRT threshold: prod r > 2 * (1 + 4*ell)^4.
    let bound_base = BigUint::one() + BigUint::from(4u8) * &ell_big;
    let strict_bound = BigUint::from(2u8) * bound_base.pow(4);
    let e2_bound = BigUint::from(192u64) * &ell_big * &ell_big;
    let required_bits = strict_bound.to_f64().unwrap_or(f64::INFINITY).log2();

    let mut prod_r = BigUint::one();
    let mut receipts = Vec::new();
    let mut residues: Vec<(u64, [Vec<u64>; 4])> = Vec::new();

    let mut cand_r = 5u64;
    while prod_r <= strict_bound {
        if is_prime_u64(cand_r) && cand_r != char_p && cand_r != ell {
            let (rec, f_mod_r) = run_probe(curve, &ell_big, &plane, p_aff, q_aff, cand_r)?;
            prod_r *= BigUint::from(cand_r);
            receipts.push(rec);
            residues.push((cand_r, f_mod_r));

            if !strict_crt && prod_r > e2_bound {
                let es = crt_reconstruct_f(&residues);
                if let Ok(x_cand) = recover_x_from_f(&es, &plane) {
                    if curve.mul_u64(x_cand, p) == *q {
                        return Ok(KiltzSolveResult {
                            ell,
                            recovered_x: x_cand,
                            verified: true,
                            direct_case: false,
                            probes: receipts,
                            crt_modulus_bits: prod_r.to_f64().unwrap_or(0.0).log2(),
                            required_crt_bits: required_bits,
                            elapsed_ms: t0.elapsed().as_secs_f64() * 1e3,
                        });
                    }
                }
            }
        }
        cand_r += 2;
    }

    let es = crt_reconstruct_f(&residues);
    let x = recover_x_from_f(&es, &plane)?;
    let verified = curve.mul_u64(x, p) == *q;
    Ok(KiltzSolveResult {
        ell,
        recovered_x: x,
        verified,
        direct_case: false,
        probes: receipts,
        crt_modulus_bits: prod_r.to_f64().unwrap_or(0.0).log2(),
        required_crt_bits: required_bits,
        elapsed_ms: t0.elapsed().as_secs_f64() * 1e3,
    })
}

/// Evaluate a single coherent sample `H_0(z, j, k)` on the **real** 131-bit
/// Certicom ECC2K-130 curve `y^2 + xy = x^3 + 1` over `GF(2^131)` (subgroup
/// order `ell = 680564733841876926932320129493409985129`), verifying
/// periodicity under shifting any `a_i -> a_i + ell` or `b_i -> b_i + ell`
/// (Lemma 23.1).
///
/// Uses `r = 11` torsion, which lives in a degree-5 extension of `GF(2^131)`
/// (`#E_0(GF(2^5)) = 44 = 4 * 11`).
pub fn ecc2k130_single_sample_check(planted_x: u64) -> Result<Ecc2k130SpotCheck, String> {
    let t0 = std::time::Instant::now();
    let f = F2m::ecc2k130();
    let curve_f2 = Curve::<F2m>::koblitz(f.clone(), 0);
    // Standard Certicom ECC2K-130 generator P and subgroup order ell:
    let ell = BigUint::parse_bytes(b"680564733841876926932320129493409985129", 10).unwrap();
    let gx = f.from_hex("051C99BFA6F18DE467C80C23B98C7994AA");
    let gy = f.from_hex("042EA2D112ECEC71FCF7E000D7EFC978BD");
    assert!(curve_f2.on_curve((gx, gy)));

    let curve = curve_f2m_ext(&curve_f2);
    let p_pt = (gx, gy);
    assert!(curve.mul_big(&BigInt::from(ell.clone()), &Some(p_pt)).is_none());
    let q_pt = curve
        .mul_u64(planted_x, &Some(p_pt))
        .ok_or("planted_x produced identity")?;

    let plane = IsotropicPlane::new(ell.clone());

    // Auxiliary r = 11 torsion lives in GF((2^131)^5):
    let r = 11u64;
    let f_r = curve.reduced_division_poly(r as usize);
    let factor = smallest_irreducible_factor(&curve.k, &f_r);
    let dx = factor.len() - 1;
    let k1 = PolyExt::new(curve.k.clone(), factor);
    let c1 = curve.embed_into(k1.clone(), |e| k1.embed(e));
    let p1 = (k1.embed(&p_pt.0), k1.embed(&p_pt.1));
    let q1 = (k1.embed(&q_pt.0), k1.embed(&q_pt.1));
    let x_t = k1.gen();
    let b_lin = k1.add(&k1.mul(&c1.a1, &x_t), &c1.a3);
    let rhs = c1.rhs(&x_t);
    let y_t = k1
        .solve_quadratic(&b_lin, &rhs)
        .ok_or("expected r=11 torsion to split over degree-5 extension")?;
    let t_r = (x_t, y_t);
    assert!(c1.on_curve(&t_r));
    assert!(c1.mul_u64(r, &Some(t_r.clone())).is_none());

    let mut ctx = ProbeContext::new(c1, ell.clone(), r, p1, q1, t_r)?;

    // Check Lemma 23.1 periodicity: shifting a_0 -> a_0 + ell (and adjusting
    // nothing else) leaves H_0(z, j, k) bit-for-bit identical!
    let j = BigInt::from(7);
    let k_idx = BigInt::from(13);
    let z = [1i64, 2, 3, 4];
    let (a, b, _, _, _) = plane.ab_vectors_big(&j, &k_idx);
    let h_base = ctx.eval_h0_explicit(&a, &b, &z);

    let mut a_shift = a.clone();
    a_shift[0] += BigInt::from(ell.clone());
    let h_shift_a = ctx.eval_h0_explicit(&a_shift, &b, &z);

    let mut b_shift = b.clone();
    b_shift[2] += BigInt::from(ell.clone());
    let h_shift_b = ctx.eval_h0_explicit(&a, &b_shift, &z);

    Ok(Ecc2k130SpotCheck {
        r,
        ext_degree: dx,
        sample_nonzero: !ctx.curve.k.is_zero(&h_base),
        shift_a_invariant: h_base == h_shift_a,
        shift_b_invariant: h_base == h_shift_b,
        elapsed_ms: t0.elapsed().as_secs_f64() * 1e3,
    })
}

#[derive(Clone, Debug)]
pub struct Ecc2k130SpotCheck {
    pub r: u64,
    pub ext_degree: usize,
    pub sample_nonzero: bool,
    pub shift_a_invariant: bool,
    pub shift_b_invariant: bool,
    pub elapsed_ms: f64,
}

// ── Section 2 & Sections 4–5: Exact parameter schedule & cost model ─────────

/// Exact parameters of Kiltz Section 2 (eq. (2.1)) for bit length `n_bits` of `ell`.
#[derive(Clone, Debug)]
pub struct KiltzParams {
    pub ell_bits: u32,
    pub n: u32,
    pub a: u32,
    pub d: u32,
    pub g: u32,
    pub a_rad: u64,
    pub b: u64,
    pub log2_y: f64,
    pub h_d: u128,
    /// Leading column term `2 * log2(Y)` in eq. (1.2).
    pub log2_columns: f64,
    /// Leading row term `(d / 2) * log2(n)` in eq. (1.2).
    pub log2_rows: f64,
    /// Idealized `D* = 1` sum `2 log2(Y) + (d/2) log2(n)` (eq. (1.2)/(2.4)).
    pub log2_kiltz_d1: f64,
    /// Asymptotic `2 * sqrt(ln(ell) * ln(ln(ell))) / ln(2)` (Remark 1.3).
    pub log2_asymp_l12_2: f64,
    /// Zhang `D* = 1` benchmark `6 log2(Y_Z) + (d_Z/2) log2(n)` for comparison.
    pub log2_zhang_d1: f64,
    /// Pollard rho baseline `ell_bits / 2.0`.
    pub log2_rho: f64,
}

/// Exact Section 4–5 structural hidden constants of Kiltz `2612.03048v1`.
#[derive(Clone, Debug)]
pub struct KiltzHiddenConstants {
    pub g0: u32,
    pub level_n: u32,
    pub embedding_dim_b: u64,
    pub fiber_degree_delta: u64,
    pub triple_sum_a_star: u32,
    pub j_max: u64,
    pub m0_lower_bound: u128,
    pub log2_m0_lower_bound: f64,
    pub add_tensor_rank: u128,
    pub log2_add_tensor_rank: f64,
    pub triple_tensor_rank: f64,
    pub log2_triple_tensor_rank: f64,
}

pub fn kiltz_hidden_constants() -> KiltzHiddenConstants {
    // Section 4: g0 = 4, N = 4, b = N^{g0} = 256, delta = g0! N^{g0} = 6144.
    let g0 = 4u32;
    let level_n = 4u32;
    let b = (level_n as u64).pow(g0); // 256
    let g0_fact = 24u64;
    let delta = g0_fact * b; // 6144
    // Section 5.2: a* = 49.
    let a_star = 49u32;
    // Section 5.3, eq. (5.4): J_max = N * (delta + a* + g0 + 5), m0 > g0! * J_max^{g0}.
    let j_max = (level_n as u64) * (delta + a_star as u64 + g0 as u64 + 5);
    let m0_lb = (g0_fact as u128) * (j_max as u128).pow(g0);
    // Section 5.3 tensor ranks:
    //   add:    (2N)^{2 g0} = 8^8
    //   triple: N^{3 g0} * det((a* + 1) I_3 + 1 1^T)^{g0}
    // Note det(k I_3 + 1 1^T) = k^2 (k + 3) = 50^2 * 53 = 132500.
    let add_rank = (2u128 * level_n as u128).pow(2 * g0);
    let det_mat = 50.0_f64.powi(2) * 53.0;
    let triple_rank = (level_n as f64).powi(3 * g0 as i32) * det_mat.powi(g0 as i32);
    KiltzHiddenConstants {
        g0,
        level_n,
        embedding_dim_b: b,
        fiber_degree_delta: delta,
        triple_sum_a_star: a_star,
        j_max,
        m0_lower_bound: m0_lb,
        log2_m0_lower_bound: (m0_lb as f64).log2(),
        add_tensor_rank: add_rank,
        log2_add_tensor_rank: (add_rank as f64).log2(),
        triple_tensor_rank: triple_rank,
        log2_triple_tensor_rank: triple_rank.log2(),
    }
}

/// Compute Kiltz's exact Section 2 parameters (eq. (2.1)) and cost floor
/// (`D* = 1`) for an `ell_bits`-bit prime order `ell`.
pub fn kiltz_params(ell_bits: u32) -> KiltzParams {
    let n = 3 + ell_bits;
    let n_f = n as f64;
    let log2_n_ceil = (n_f.log2().ceil() as u32).max(1);
    let a = n_f.sqrt().ceil() as u32;
    let d = ((4.0 * n_f / log2_n_ceil as f64).sqrt().ceil() as u32).max(1);
    let g = a.div_ceil(d);
    let exp_rad = n.div_ceil(2 * a);
    let a_rad = 1u64 << exp_rad;
    let b = a_rad * a_rad + 1;
    let log2_y = (g as f64) * (b as f64).log2();
    let h_d = (d as u128) * (4 * b as u128).pow(2) / 12;
    let log2_columns = 2.0 * log2_y;
    let log2_rows = 0.5 * (d as f64) * n_f.log2();
    let log2_kiltz_d1 = log2_columns + log2_rows;

    let ln_ell = (ell_bits as f64) * std::f64::consts::LN_2;
    let log2_asymp = (2.0 * (ln_ell * ln_ell.ln()).sqrt()) / std::f64::consts::LN_2;

    // Zhang (4.1) parameter rule for matched comparison (D* = 1):
    // d_Z = ceil(sqrt(12 n / ceil(log2 n))), g_Z = ceil(a / d_Z), Y_Z = B^{g_Z}.
    let d_z = ((12.0 * n_f / log2_n_ceil as f64).sqrt().ceil() as u32).max(1);
    let g_z = a.div_ceil(d_z);
    let log2_y_z = (g_z as f64) * (b as f64).log2();
    let log2_zhang_d1 = 6.0 * log2_y_z + 0.5 * (d_z as f64) * n_f.log2();

    KiltzParams {
        ell_bits,
        n,
        a,
        d,
        g,
        a_rad,
        b,
        log2_y,
        h_d,
        log2_columns,
        log2_rows,
        log2_kiltz_d1,
        log2_asymp_l12_2: log2_asymp,
        log2_zhang_d1,
        log2_rho: ell_bits as f64 / 2.0,
    }
}

/// Verify Lemma 16.1's lattice `Lambda = {z in Z^4 : z mod ell in V_x}` for
/// small `ell` by brute-force enumerating short vectors of squared norm `ell`
/// and returning an exact orthogonal basis `M` with `M M^T = ell I_4`.
pub fn find_orthogonal_lattice_basis(plane: &IsotropicPlane, x: u64) -> Option<[[i64; 4]; 4]> {
    let ell = plane.ell.to_i64()?;
    let u = plane.u_of(&BigUint::from(x));
    let v = plane.v_of(&BigUint::from(x));
    let u64v: [i64; 4] = std::array::from_fn(|i| u[i].to_i64().unwrap());
    let v64v: [i64; 4] = std::array::from_fn(|i| v[i].to_i64().unwrap());
    let lim = (ell as f64).sqrt().floor() as i64;

    let mut cands: Vec<[i64; 4]> = Vec::new();
    for a in -lim..=lim {
        let ra = ell - a * a;
        let lb = (ra as f64).sqrt().floor() as i64;
        for b in -lb..=lb {
            let rb = ra - b * b;
            let lc = (rb as f64).sqrt().floor() as i64;
            for c in -lc..=lc {
                let rc = rb - c * c;
                let d = (rc as f64).sqrt().round() as i64;
                if d * d != rc {
                    continue;
                }
                for ds in if d == 0 { vec![0] } else { vec![-d, d] } {
                    let vec4 = [a, b, c, ds];
                    // Keep canonical sign (first nonzero > 0).
                    if vec4.iter().find(|&&t| t != 0).copied().unwrap_or(0) <= 0 {
                        continue;
                    }
                    let du: i64 = (0..4).map(|i| vec4[i] * u64v[i]).sum::<i64>().rem_euclid(ell);
                    let dv: i64 = (0..4).map(|i| vec4[i] * v64v[i]).sum::<i64>().rem_euclid(ell);
                    if du == 0 && dv == 0 {
                        cands.push(vec4);
                    }
                }
            }
        }
    }
    let dot = |x: [i64; 4], y: [i64; 4]| -> i64 { (0..4).map(|i| x[i] * y[i]).sum() };
    for i in 0..cands.len() {
        for j in (i + 1)..cands.len() {
            if dot(cands[i], cands[j]) != 0 {
                continue;
            }
            for k in (j + 1)..cands.len() {
                if dot(cands[i], cands[k]) != 0 || dot(cands[j], cands[k]) != 0 {
                    continue;
                }
                for l in (k + 1)..cands.len() {
                    if dot(cands[i], cands[l]) == 0
                        && dot(cands[j], cands[l]) == 0
                        && dot(cands[k], cands[l]) == 0
                    {
                        return Some([cands[i], cands[j], cands[k], cands[l]]);
                    }
                }
            }
        }
    }
    None
}

// ── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper: find a smooth curve `y^2 = x^3 + a x + b` over `F_p` and a
    /// point `P` of prime order `ell` (searching `b = 1..p` if needed).
    fn prime_order_point_fp(p: u64, a: u64, b_hint: u64, ell: u64) -> (ExtCurve<FpExt>, (u64, u64)) {
        let fp = Fp::new(p).unwrap();
        for offset in 0..p {
            let b = (b_hint + offset) % p;
            let Some(c) = Curve::<Fp>::short(fp, a, b) else { continue };
            let n = c.count_points();
            if n % ell != 0 {
                continue;
            }
            let cof = n / ell;
            let ec = curve_fp_ext(&c);
            for x in 0..p {
                if let Some(pt) = c.lift_x(x) {
                    if let Some(q) = ec.mul_u64(cof, &Some(pt)) {
                        assert!(ec.mul_u64(ell, &Some(q)).is_none());
                        return (ec, q);
                    }
                }
            }
        }
        panic!("no curve over F_{p} with point of order {ell} found");
    }

    #[test]
    fn isotropic_plane_both_mod4_classes_and_lattice_m() {
        for ell in [5u64, 7, 11, 13, 17, 19, 23, 29, 31, 37, 43] {
            let plane = IsotropicPlane::new(BigUint::from(ell));
            let ell_b = BigUint::from(ell);
            assert_eq!((&plane.a0 * &plane.a0 + &plane.b0 * &plane.b0) % &ell_b, &ell_b - BigUint::one());
            // Check pairwise disjointness: V_x cap V_y == {0} for x != y.
            for x in [0u64, 1, 2, ell / 2, ell - 1] {
                let u = plane.u_of(&BigUint::from(x));
                let v = plane.v_of(&BigUint::from(x));
                assert_eq!(plane.dot(&u, &u), BigUint::zero());
                assert_eq!(plane.dot(&v, &v), BigUint::zero());
                assert_eq!(plane.dot(&u, &v), BigUint::zero());
            }
            // Check Lemma 16.1 orthogonal integer basis M with M M^T = ell I_4.
            let m = find_orthogonal_lattice_basis(&plane, 3).expect("Lemma 16.1 basis must exist");
            for i in 0..4 {
                for j in 0..4 {
                    let d: i64 = (0..4).map(|t| m[i][t] * m[j][t]).sum();
                    assert_eq!(d, if i == j { ell as i64 } else { 0 });
                }
            }
        }
    }

    #[test]
    fn net3_satisfies_four_term_recurrence_and_zero_support() {
        // E: y^2 = x^3 + x + 1 over F_101 (#E = 105 = 3 * 5 * 7).
        let (ec, p) = prime_order_point_fp(101, 1, 1, 7);
        let q = ec.mul_u64(3, &Some(p)).unwrap();
        // Find a 5-torsion point in F_101 directly (#E = 105 is divisible by 5).
        let (_, r_pt) = prime_order_point_fp(101, 1, 1, 5);
        let mut net = Net3::new(ec.clone(), p, q, r_pt).unwrap();

        // Check zero support W(v) == 0 iff [v0]P + [v1]Q + [v2]R == O on [-4..4]^3.
        for a in -4i64..=4 {
            for b in -4i64..=4 {
                for c in -4i64..=4 {
                    let pt = ec.add(
                        &ec.add(&ec.mul_i64(a, &Some(p)), &ec.mul_i64(b, &Some(q))),
                        &ec.mul_i64(c, &Some(r_pt)),
                    );
                    let w = net.w((a, b, c));
                    assert_eq!(
                        w == 0,
                        pt.is_none(),
                        "zero support mismatch at ({a},{b},{c}): w={w}, pt={pt:?}"
                    );
                }
            }
        }

        // Check the 4-term elliptic-net recurrence on arbitrary larger triples.
        let triples = [
            ((5, 2, 1), (2, -1, 3), (1, 1, -1)),
            ((7, -3, 2), (4, 5, -2), (1, 0, 1)),
            ((9, 4, -5), (-3, 2, 4), (0, 1, 1)),
        ];
        for (u, v, w) in triples {
            let add3 = |x: (i64, i64, i64), y: (i64, i64, i64)| (x.0 + y.0, x.1 + y.1, x.2 + y.2);
            let sub3 = |x: (i64, i64, i64), y: (i64, i64, i64)| (x.0 - y.0, x.1 - y.1, x.2 - y.2);
            let k = &ec.k;
            let t1 = k.mul(&k.mul(&net.w(add3(u, v)), &net.w(sub3(u, v))), &k.sq(&net.w(w)));
            let t2 = k.mul(&k.mul(&net.w(add3(v, w)), &net.w(sub3(v, w))), &k.sq(&net.w(u)));
            let t3 = k.mul(&k.mul(&net.w(add3(w, u)), &net.w(sub3(w, u))), &k.sq(&net.w(v)));
            assert_eq!(k.add(&k.add(&t1, &t2), &t3), 0);
        }
    }

    #[test]
    fn lemma_23_1_h0_is_invariant_under_ell_shifts() {
        // Test on E: y^2 = x^3 + x + 1 / F_101 with ell = 7, r = 5, Q = [2]P
        // (note Q = [2]P has a small relation [2]P - Q = O, testing Net3's
        // small-relation safety too!).
        let (ec, p) = prime_order_point_fp(101, 1, 1, 7);
        let q = ec.mul_u64(2, &Some(p)).unwrap();
        let (_, t5) = prime_order_point_fp(101, 1, 1, 5);
        let ell = BigUint::from(7u64);
        let plane = IsotropicPlane::new(ell.clone());
        let mut ctx = ProbeContext::new(ec, ell.clone(), 5, p, q, t5).unwrap();

        for (j, k_idx) in [(0, 0), (1, 0), (0, 1), (2, 3), (5, 4)] {
            let (a, b, _, _, _) = plane.ab_vectors_big(&BigInt::from(j), &BigInt::from(k_idx));
            let z = [1i64, 2, 0, 4];
            let h0 = ctx.eval_h0_explicit(&a, &b, &z);
            for coord in 0..4 {
                let mut a2 = a.clone();
                a2[coord] += BigInt::from(7);
                assert_eq!(ctx.eval_h0_explicit(&a2, &b, &z), h0, "a-shift invariance failed");
                let mut b2 = b.clone();
                b2[coord] -= BigInt::from(7);
                assert_eq!(ctx.eval_h0_explicit(&a, &b2, &z), h0, "b-shift invariance failed");
            }
        }
    }

    #[test]
    fn proposition_17_1_zero_set_matches_exact_lattice_hyperplanes() {
        // E: y^2 = x^3 + x + 1 / F_101, ell = 7, x = 3, r = 5.
        let (ec, p) = prime_order_point_fp(101, 1, 1, 7);
        let x = 3u64;
        let q = ec.mul_u64(x, &Some(p)).unwrap();
        let (_, t5) = prime_order_point_fp(101, 1, 1, 5);
        let ell = BigUint::from(7u64);
        let plane = IsotropicPlane::new(ell.clone());
        let mut ctx = ProbeContext::new(ec, ell, 5, p, q, t5).unwrap();

        let zeros = ctx.zero_set_projective(&plane);
        let normals = extract_four_hyperplanes(5, &zeros).unwrap();

        // Compare extracted projective normals against Lemma 16.1's exact M mod 5!
        let m = find_orthogonal_lattice_basis(&plane, x).unwrap();
        let mut expected: Vec<[u64; 4]> = m
            .iter()
            .map(|row| {
                let rmod: [u64; 4] = std::array::from_fn(|i| row[i].rem_euclid(5) as u64);
                canonicalize_p3(rmod, 5).unwrap()
            })
            .collect();
        expected.sort();
        let mut got = normals;
        got.sort();
        assert_eq!(got, expected, "Proposition 17.1 zero-set hyperplanes must match M mod r");
    }

    #[test]
    fn end_to_end_solve_all_scalars_prime_field_ell7_and_ell11() {
        // Complete end-to-end recovery of EVERY scalar x in 0..ell on F_101 (ell = 7)
        // using strict Section 21 CRT (prod r > 2(1 + 4 ell)^4).
        let (ec, p) = prime_order_point_fp(101, 1, 1, 7);
        for x in 0..7u64 {
            let q = ec.mul_u64(x, &Some(p));
            let res = solve_prime_order(&ec, &Some(p), &q, 7, true).unwrap();
            assert_eq!(res.recovered_x, x, "failed to recover x={x} for ell=7");
            assert!(res.verified);
        }

        // Also test ell = 11 (where ell = 3 mod 4, exercising the norm-1 tower)
        // on E: y^2 = x^3 + 2x + 3 / F_67 (#E = 66 = 2 * 3 * 11).
        let (ec11, p11) = prime_order_point_fp(67, 2, 3, 11);
        for x in [0u64, 1, 2, 5, 8, 10] {
            let q11 = ec11.mul_u64(x, &Some(p11));
            let res = solve_prime_order(&ec11, &Some(p11), &q11, 11, false).unwrap();
            assert_eq!(res.recovered_x, x, "failed to recover x={x} for ell=11");
            assert!(res.verified);
        }
    }

    #[test]
    fn end_to_end_solve_binary_koblitz_curve() {
        // Koblitz curve E_0: y^2 + xy = x^3 + 1 over GF(2^5) (z^5 + z^2 + 1)
        // has #E = 44 = 4 * 11, mirroring the ECC2K-130 curve equation in char 2.
        let f = F2m::new(5, &[2, 0]);
        let c = Curve::<F2m>::koblitz(f.clone(), 0);
        let ec = curve_f2m_ext(&c);
        // Find a point of prime order ell = 11.
        let mut gen = None;
        for raw in 1u64..32 {
            let x = f.from_u64(raw);
            if let Some(pt) = c.lift_x(x) {
                if let Some(q) = ec.mul_u64(4, &Some(pt)) {
                    assert!(ec.mul_u64(11, &Some(q)).is_none());
                    gen = Some(q);
                    break;
                }
            }
        }
        let p = gen.expect("point of order 11 on E_0(GF(2^5))");
        for x in [2u64, 4, 7] {
            let q = ec.mul_u64(x, &Some(p));
            let res = solve_prime_order(&ec, &Some(p), &q, 11, false).unwrap();
            assert_eq!(res.recovered_x, x, "failed on binary Koblitz GF(2^5), x={x}");
            assert!(res.verified);
        }
    }

    #[test]
    fn ecc2k130_real_curve_coherent_sample_check() {
        let spot = ecc2k130_single_sample_check(42).expect("ECC2K-130 spot check must succeed");
        assert_eq!(spot.r, 11);
        assert_eq!(spot.ext_degree, 5);
        assert!(spot.sample_nonzero);
        assert!(spot.shift_a_invariant);
        assert!(spot.shift_b_invariant);
    }

    #[test]
    fn cost_model_and_hidden_constants_match_paper() {
        let hc = kiltz_hidden_constants();
        assert_eq!(hc.embedding_dim_b, 256);
        assert_eq!(hc.fiber_degree_delta, 6144);
        assert_eq!(hc.j_max, 24_808);
        assert_eq!(hc.m0_lower_bound, 9_090_300_805_683_707_904);
        assert_eq!(hc.add_tensor_rank, 16_777_216);
        // Remark 1.3: at 256 bits, exp(2 * sqrt(ln(2^256) * ln(ln(2^256)))) ~= 2^87.
        let p256 = kiltz_params(256);
        assert!((p256.log2_asymp_l12_2 - 87.3).abs() < 1.0);
        // Kiltz D*=1 beats Zhang D*=1 at every cryptographic size.
        assert!(p256.log2_kiltz_d1 < p256.log2_zhang_d1);
    }
}
