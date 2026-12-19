//! Generic `ConeField` trait (`Fp64Field` / `Fp256Field`), parametric polynomial rings,
//! and `T_2`-Dickson point-decomposition tower formulations.

#![allow(unused_imports)]
use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet, VecDeque};
use std::hash::{BuildHasherDefault, Hash, Hasher};
use std::time::{Duration, Instant};

use super::*;

// ============================================================================
// Section 3: Weighted F4, T_2-Dickson Towers, Learn-Once Minimal Refutation-Cone
// Replay (`MinimalConeSLP`), Early-Abort Auditor, & Paired Pure-IC Solver
// ============================================================================

/// Generic field trait enabling `ParamPoly` and [`MinimalConeSLP`] to execute with zero dynamic
/// dispatch over both 64-bit `F_p` ([`Fp64Field`]) and 256-bit `F_{p_256}` ([`Fp256Field`]).
pub trait ConeField: Clone + Copy + Send + Sync + 'static {
    type Elem: Clone + Copy + PartialEq + Eq + std::fmt::Debug + Default + Send + Sync + 'static;

    fn zero(&self) -> Self::Elem;
    fn one(&self) -> Self::Elem;
    #[allow(clippy::wrong_self_convention)]
    fn from_u64(&self, v: u64) -> Self::Elem;
    fn is_zero(&self, a: Self::Elem) -> bool;
    fn is_one(&self, a: Self::Elem) -> bool;
    fn add(&self, a: Self::Elem, b: Self::Elem) -> Self::Elem;
    fn sub(&self, a: Self::Elem, b: Self::Elem) -> Self::Elem;
    fn neg(&self, a: Self::Elem) -> Self::Elem;
    fn mul(&self, a: Self::Elem, b: Self::Elem) -> Self::Elem;
    fn inv(&self, a: Self::Elem) -> Self::Elem;

    #[inline(always)]
    fn is_invertible(&self, a: Self::Elem) -> bool {
        !self.is_zero(a)
    }
}

/// 64-bit Barrett-backed prime field implementation of [`ConeField`].
#[derive(Clone, Copy, Debug)]
pub struct Fp64Field {
    pub p: u64,
    pub barrett: Barrett,
}

impl Fp64Field {
    pub fn new(p: u64) -> Self {
        Self {
            p,
            barrett: Barrett::new(p),
        }
    }
}

impl ConeField for Fp64Field {
    type Elem = u64;

    #[inline(always)]
    fn zero(&self) -> u64 {
        0
    }
    #[inline(always)]
    fn one(&self) -> u64 {
        1
    }
    #[inline(always)]
    fn from_u64(&self, v: u64) -> u64 {
        v % self.p
    }
    #[inline(always)]
    fn is_zero(&self, a: u64) -> bool {
        a == 0
    }
    #[inline(always)]
    fn is_one(&self, a: u64) -> bool {
        a == 1
    }
    #[inline(always)]
    fn add(&self, a: u64, b: u64) -> u64 {
        let s = a + b;
        if s >= self.p {
            s - self.p
        } else {
            s
        }
    }
    #[inline(always)]
    fn sub(&self, a: u64, b: u64) -> u64 {
        if a >= b {
            a - b
        } else {
            a + self.p - b
        }
    }
    #[inline(always)]
    fn neg(&self, a: u64) -> u64 {
        if a == 0 {
            0
        } else {
            self.p - a
        }
    }
    #[inline(always)]
    fn mul(&self, a: u64, b: u64) -> u64 {
        self.barrett.mul(a, b)
    }
    #[inline(always)]
    fn inv(&self, a: u64) -> u64 {
        self.barrett.inv(a)
    }
}

/// Real 256-bit NIST P-256 field implementation of [`ConeField`].
#[derive(Clone, Copy, Debug, Default)]
pub struct Fp256Field;

impl ConeField for Fp256Field {
    type Elem = Fp256;

    #[inline(always)]
    fn zero(&self) -> Fp256 {
        Fp256::ZERO
    }
    #[inline(always)]
    fn one(&self) -> Fp256 {
        Fp256::ONE
    }
    #[inline(always)]
    fn from_u64(&self, v: u64) -> Fp256 {
        Fp256::from_u64(v)
    }
    #[inline(always)]
    fn is_zero(&self, a: Fp256) -> bool {
        a.is_zero()
    }
    #[inline(always)]
    fn is_one(&self, a: Fp256) -> bool {
        a == Fp256::ONE
    }
    #[inline(always)]
    fn add(&self, a: Fp256, b: Fp256) -> Fp256 {
        a.add(b)
    }
    #[inline(always)]
    fn sub(&self, a: Fp256, b: Fp256) -> Fp256 {
        a.sub(b)
    }
    #[inline(always)]
    fn neg(&self, a: Fp256) -> Fp256 {
        a.neg()
    }
    #[inline(always)]
    fn mul(&self, a: Fp256, b: Fp256) -> Fp256 {
        a.mul(b)
    }
    #[inline(always)]
    fn inv(&self, a: Fp256) -> Fp256 {
        a.inv()
    }
}

/// Canonical element `P_0(z_R) + y_R * P_1(z_R)` of `F[z_R, y_R] / (y_R^2 - W(z_R))`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamPoly<E: Copy + PartialEq> {
    pub p0: Vec<E>,
    pub p1: Vec<E>,
}

impl<E: Copy + PartialEq + std::fmt::Debug + Default + Send + Sync + 'static> ParamPoly<E> {
    pub fn zero() -> Self {
        Self {
            p0: Vec::new(),
            p1: Vec::new(),
        }
    }

    pub fn trim<F: ConeField<Elem = E>>(&mut self, fld: &F) {
        while self.p0.last().is_some_and(|&c| fld.is_zero(c)) {
            self.p0.pop();
        }
        while self.p1.last().is_some_and(|&c| fld.is_zero(c)) {
            self.p1.pop();
        }
    }

    pub fn is_zero(&self) -> bool {
        self.p0.is_empty() && self.p1.is_empty()
    }

    pub fn as_const<F: ConeField<Elem = E>>(&self, fld: &F) -> Option<E> {
        if !self.p1.is_empty() || self.p0.len() > 1 {
            None
        } else if self.p0.is_empty() {
            Some(fld.zero())
        } else {
            Some(self.p0[0])
        }
    }

    pub fn max_z_deg(&self) -> usize {
        self.p0
            .len()
            .saturating_sub(1)
            .max(self.p1.len().saturating_sub(1))
    }

    pub fn constant<F: ConeField<Elem = E>>(c: E, fld: &F) -> Self {
        if fld.is_zero(c) {
            Self::zero()
        } else {
            Self {
                p0: vec![c],
                p1: Vec::new(),
            }
        }
    }

    pub fn zr<F: ConeField<Elem = E>>(fld: &F) -> Self {
        Self {
            p0: vec![fld.zero(), fld.one()],
            p1: Vec::new(),
        }
    }

    pub fn xr<F: ConeField<Elem = E>>(alpha: E, beta: E, fld: &F) -> Self {
        let mut s = Self {
            p0: vec![beta, alpha],
            p1: Vec::new(),
        };
        s.trim(fld);
        s
    }

    pub fn yr<F: ConeField<Elem = E>>(fld: &F) -> Self {
        Self {
            p0: Vec::new(),
            p1: vec![fld.one()],
        }
    }

    pub fn add<F: ConeField<Elem = E>>(&self, rhs: &Self, fld: &F) -> Self {
        let l0 = self.p0.len().max(rhs.p0.len());
        let l1 = self.p1.len().max(rhs.p1.len());
        let mut p0 = vec![fld.zero(); l0];
        let mut p1 = vec![fld.zero(); l1];
        for (i, &v) in self.p0.iter().enumerate() {
            p0[i] = fld.add(p0[i], v);
        }
        for (i, &v) in rhs.p0.iter().enumerate() {
            p0[i] = fld.add(p0[i], v);
        }
        for (i, &v) in self.p1.iter().enumerate() {
            p1[i] = fld.add(p1[i], v);
        }
        for (i, &v) in rhs.p1.iter().enumerate() {
            p1[i] = fld.add(p1[i], v);
        }
        let mut out = Self { p0, p1 };
        out.trim(fld);
        out
    }

    pub fn sub<F: ConeField<Elem = E>>(&self, rhs: &Self, fld: &F) -> Self {
        let l0 = self.p0.len().max(rhs.p0.len());
        let l1 = self.p1.len().max(rhs.p1.len());
        let mut p0 = vec![fld.zero(); l0];
        let mut p1 = vec![fld.zero(); l1];
        for (i, &v) in self.p0.iter().enumerate() {
            p0[i] = fld.add(p0[i], v);
        }
        for (i, &v) in rhs.p0.iter().enumerate() {
            p0[i] = fld.sub(p0[i], v);
        }
        for (i, &v) in self.p1.iter().enumerate() {
            p1[i] = fld.add(p1[i], v);
        }
        for (i, &v) in rhs.p1.iter().enumerate() {
            p1[i] = fld.sub(p1[i], v);
        }
        let mut out = Self { p0, p1 };
        out.trim(fld);
        out
    }

    pub fn scale<F: ConeField<Elem = E>>(&self, k: E, fld: &F) -> Self {
        if fld.is_zero(k) {
            return Self::zero();
        }
        let mut out = Self {
            p0: self.p0.iter().map(|&c| fld.mul(c, k)).collect(),
            p1: self.p1.iter().map(|&c| fld.mul(c, k)).collect(),
        };
        out.trim(fld);
        out
    }

    fn poly_mul_1d<F: ConeField<Elem = E>>(a: &[E], b: &[E], fld: &F) -> Vec<E> {
        if a.is_empty() || b.is_empty() {
            return Vec::new();
        }
        let mut out = vec![fld.zero(); a.len() + b.len() - 1];
        for (i, &va) in a.iter().enumerate() {
            if fld.is_zero(va) {
                continue;
            }
            for (j, &vb) in b.iter().enumerate() {
                if !fld.is_zero(vb) {
                    out[i + j] = fld.add(out[i + j], fld.mul(va, vb));
                }
            }
        }
        out
    }

    pub fn mul<F: ConeField<Elem = E>>(&self, rhs: &Self, w_cubic: &[E; 4], fld: &F) -> Self {
        let a0b0 = Self::poly_mul_1d(&self.p0, &rhs.p0, fld);
        let a1b1 = Self::poly_mul_1d(&self.p1, &rhs.p1, fld);
        let w_a1b1 = Self::poly_mul_1d(w_cubic, &a1b1, fld);
        let a0b1 = Self::poly_mul_1d(&self.p0, &rhs.p1, fld);
        let a1b0 = Self::poly_mul_1d(&self.p1, &rhs.p0, fld);

        let l0 = a0b0.len().max(w_a1b1.len());
        let mut p0 = vec![fld.zero(); l0];
        for (i, &v) in a0b0.iter().enumerate() {
            p0[i] = fld.add(p0[i], v);
        }
        for (i, &v) in w_a1b1.iter().enumerate() {
            p0[i] = fld.add(p0[i], v);
        }

        let l1 = a0b1.len().max(a1b0.len());
        let mut p1 = vec![fld.zero(); l1];
        for (i, &v) in a0b1.iter().enumerate() {
            p1[i] = fld.add(p1[i], v);
        }
        for (i, &v) in a1b0.iter().enumerate() {
            p1[i] = fld.add(p1[i], v);
        }

        let mut out = Self { p0, p1 };
        out.trim(fld);
        out
    }

    #[inline]
    pub fn eval_with_zpows<F: ConeField<Elem = E>>(
        &self,
        z_pows: &[E],
        yr: E,
        fld: &F,
        ops: &mut u64,
    ) -> E {
        let mut v0 = fld.zero();
        for (i, &c) in self.p0.iter().enumerate() {
            if !fld.is_zero(c) {
                if i == 0 {
                    v0 = fld.add(v0, c);
                } else {
                    *ops += 1;
                    v0 = fld.add(v0, fld.mul(c, z_pows[i]));
                }
            }
        }
        if self.p1.is_empty() {
            return v0;
        }
        let mut v1 = fld.zero();
        for (i, &c) in self.p1.iter().enumerate() {
            if !fld.is_zero(c) {
                if i == 0 {
                    v1 = fld.add(v1, c);
                } else {
                    *ops += 1;
                    v1 = fld.add(v1, fld.mul(c, z_pows[i]));
                }
            }
        }
        if !fld.is_zero(v1) {
            *ops += 1;
            v0 = fld.add(v0, fld.mul(yr, v1));
        }
        v0
    }

    pub fn map_coeffs<E2: Copy + PartialEq, G: Fn(E) -> E2>(&self, f: G) -> ParamPoly<E2> {
        ParamPoly {
            p0: self.p0.iter().map(|&c| f(c)).collect(),
            p1: self.p1.iter().map(|&c| f(c)).collect(),
        }
    }
}

/// Multivariate polynomial in `n` variables whose coefficients live in [`ParamPoly`].
#[derive(Clone, Debug)]
pub struct ParamMPoly<E: Copy + PartialEq> {
    pub n: usize,
    pub terms: BTreeMap<Vec<u16>, ParamPoly<E>>,
}

impl<E: Copy + PartialEq + std::fmt::Debug + Default + Send + Sync + 'static> ParamMPoly<E> {
    pub fn zero(n: usize) -> Self {
        Self {
            n,
            terms: BTreeMap::new(),
        }
    }

    pub fn is_zero(&self) -> bool {
        self.terms.is_empty()
    }

    pub fn map_coeffs<E2: Copy + PartialEq, G: Fn(E) -> E2 + Copy>(&self, f: G) -> ParamMPoly<E2> {
        ParamMPoly {
            n: self.n,
            terms: self
                .terms
                .iter()
                .map(|(k, pp)| (k.clone(), pp.map_coeffs(f)))
                .collect(),
        }
    }

    pub fn from_param(n: usize, c: ParamPoly<E>) -> Self {
        let mut f = Self::zero(n);
        if !c.is_zero() {
            f.terms.insert(vec![0u16; n], c);
        }
        f
    }

    pub fn constant<F: ConeField<Elem = E>>(n: usize, c: E, fld: &F) -> Self {
        Self::from_param(n, ParamPoly::constant(c, fld))
    }

    pub fn var<F: ConeField<Elem = E>>(n: usize, idx: usize, fld: &F) -> Self {
        let mut f = Self::zero(n);
        let mut e = vec![0u16; n];
        e[idx] = 1;
        f.terms.insert(e, ParamPoly::constant(fld.one(), fld));
        f
    }

    pub fn degree(&self) -> u32 {
        self.terms
            .keys()
            .map(|e| e.iter().map(|&x| x as u32).sum())
            .max()
            .unwrap_or(0)
    }

    pub fn add<F: ConeField<Elem = E>>(&self, rhs: &Self, fld: &F) -> Self {
        assert_eq!(self.n, rhs.n);
        let mut f = self.clone();
        for (e, c) in &rhs.terms {
            let nv = match f.terms.get(e) {
                Some(cur) => cur.add(c, fld),
                None => c.clone(),
            };
            if nv.is_zero() {
                f.terms.remove(e);
            } else {
                f.terms.insert(e.clone(), nv);
            }
        }
        f
    }

    pub fn sub<F: ConeField<Elem = E>>(&self, rhs: &Self, fld: &F) -> Self {
        assert_eq!(self.n, rhs.n);
        let mut f = self.clone();
        for (e, c) in &rhs.terms {
            let nv = match f.terms.get(e) {
                Some(cur) => cur.sub(c, fld),
                None => ParamPoly::zero().sub(c, fld),
            };
            if nv.is_zero() {
                f.terms.remove(e);
            } else {
                f.terms.insert(e.clone(), nv);
            }
        }
        f
    }

    pub fn scale_const<F: ConeField<Elem = E>>(&self, k: E, fld: &F) -> Self {
        if fld.is_zero(k) {
            return Self::zero(self.n);
        }
        let mut f = Self::zero(self.n);
        for (e, c) in &self.terms {
            let v = c.scale(k, fld);
            if !v.is_zero() {
                f.terms.insert(e.clone(), v);
            }
        }
        f
    }

    pub fn scale_param<F: ConeField<Elem = E>>(
        &self,
        k: &ParamPoly<E>,
        w_cubic: &[E; 4],
        fld: &F,
    ) -> Self {
        if k.is_zero() {
            return Self::zero(self.n);
        }
        let mut f = Self::zero(self.n);
        for (e, c) in &self.terms {
            let v = c.mul(k, w_cubic, fld);
            if !v.is_zero() {
                f.terms.insert(e.clone(), v);
            }
        }
        f
    }

    pub fn mul<F: ConeField<Elem = E>>(&self, rhs: &Self, w_cubic: &[E; 4], fld: &F) -> Self {
        assert_eq!(self.n, rhs.n);
        if self.is_zero() || rhs.is_zero() {
            return Self::zero(self.n);
        }
        let mut f = Self::zero(self.n);
        for (ea, ca) in &self.terms {
            for (eb, cb) in &rhs.terms {
                let prod = ca.mul(cb, w_cubic, fld);
                if prod.is_zero() {
                    continue;
                }
                let e: Vec<u16> = ea.iter().zip(eb).map(|(&a, &b)| a + b).collect();
                let nv = match f.terms.get(&e) {
                    Some(cur) => cur.add(&prod, fld),
                    None => prod,
                };
                if nv.is_zero() {
                    f.terms.remove(&e);
                } else {
                    f.terms.insert(e, nv);
                }
            }
        }
        f
    }

    pub fn remap(&self, n2: usize, new_pos_of_old: &[usize]) -> Self {
        assert_eq!(new_pos_of_old.len(), self.n);
        let mut out = Self::zero(n2);
        for (e, c) in &self.terms {
            let mut e2 = vec![0u16; n2];
            for (i, &k) in e.iter().enumerate() {
                if k > 0 {
                    e2[new_pos_of_old[i]] += k;
                }
            }
            out.terms.insert(e2, c.clone());
        }
        out
    }
}

/// Multivariate polynomial over `F_p` shared across weighted F4 and standard `grevlex` F4.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MPoly {
    pub n_vars: usize,
    pub terms: BTreeMap<Vec<u16>, u64>,
}

impl MPoly {
    pub fn zero(n_vars: usize) -> Self {
        Self {
            n_vars,
            terms: BTreeMap::new(),
        }
    }

    pub fn is_zero(&self) -> bool {
        self.terms.is_empty()
    }

    pub fn constant(n_vars: usize, c: u64, p: u64) -> Self {
        let mut f = Self::zero(n_vars);
        let c = c % p;
        if c != 0 {
            f.terms.insert(vec![0u16; n_vars], c);
        }
        f
    }

    pub fn var(n_vars: usize, idx: usize) -> Self {
        let mut e = vec![0u16; n_vars];
        e[idx] = 1;
        let mut f = Self::zero(n_vars);
        f.terms.insert(e, 1);
        f
    }

    pub fn add(&self, o: &Self, p: u64) -> Self {
        assert_eq!(self.n_vars, o.n_vars);
        let mut f = self.clone();
        for (e, &c) in &o.terms {
            let slot = f.terms.entry(e.clone()).or_insert(0);
            *slot = addm(*slot, c, p);
        }
        f.terms.retain(|_, &mut c| c != 0);
        f
    }

    pub fn scale(&self, k: u64, p: u64) -> Self {
        let k = k % p;
        if k == 0 {
            return Self::zero(self.n_vars);
        }
        let mut f = Self::zero(self.n_vars);
        for (e, &c) in &self.terms {
            let v = mulm(c, k, p);
            if v != 0 {
                f.terms.insert(e.clone(), v);
            }
        }
        f
    }

    pub fn sub(&self, o: &Self, p: u64) -> Self {
        self.add(&o.scale(p - 1, p), p)
    }

    pub fn mul(&self, o: &Self, p: u64) -> Self {
        assert_eq!(self.n_vars, o.n_vars);
        let mut f = Self::zero(self.n_vars);
        for (e1, &c1) in &self.terms {
            for (e2, &c2) in &o.terms {
                let e: Vec<u16> = e1.iter().zip(e2).map(|(&a, &b)| a + b).collect();
                let slot = f.terms.entry(e).or_insert(0);
                *slot = addm(*slot, mulm(c1, c2, p), p);
            }
        }
        f.terms.retain(|_, &mut c| c != 0);
        f
    }

    pub fn degree(&self) -> u32 {
        self.terms
            .keys()
            .map(|e| e.iter().map(|&x| x as u32).sum::<u32>())
            .max()
            .unwrap_or(0)
    }

    pub fn eval(&self, vals: &[u64], p: u64) -> u64 {
        let mut acc = 0u64;
        for (e, &c) in &self.terms {
            let mut t = c % p;
            for (i, &ei) in e.iter().enumerate() {
                if ei == 1 {
                    t = mulm(t, vals[i], p);
                } else if ei > 1 {
                    t = mulm(t, powm(vals[i], ei as u64, p), p);
                }
            }
            acc = addm(acc, t, p);
        }
        acc
    }
}

/// Computes the zero-dimensional quotient staircase dimension up to `cap` (`None` if `> cap`).
pub fn compute_staircase_qdim(leaders: &[Vec<u16>], n_vars: usize, cap: usize) -> Option<usize> {
    if leaders.iter().any(|l| l.iter().all(|&x| x == 0)) {
        return Some(0);
    }
    let zero = vec![0u16; n_vars];
    let mut visited: HashSet<Vec<u16>> = HashSet::new();
    let mut dq: VecDeque<Vec<u16>> = VecDeque::new();
    visited.insert(zero.clone());
    dq.push_back(zero);
    while let Some(cur) = dq.pop_front() {
        if visited.len() > cap {
            return None;
        }
        for j in 0..n_vars {
            let mut nxt = cur.clone();
            nxt[j] += 1;
            if visited.contains(&nxt) {
                continue;
            }
            let divisible = leaders
                .iter()
                .any(|la| la.iter().zip(&nxt).all(|(&a, &b)| a <= b));
            if divisible {
                continue;
            }
            visited.insert(nxt.clone());
            dq.push_back(nxt);
        }
    }
    Some(visited.len())
}

// ── T_2-Dickson Abscissa Tower (`z_{l+1} = z_l^2 - 2`) ──

/// Evaluates the monic Chebyshev/Dickson polynomial `D_{2^t}(z) mod p` via `t` steps of `z -> z^2 - 2`.
#[inline]
pub fn eval_dickson_2pow(mut z: u64, t: usize, p: u64) -> u64 {
    z %= p;
    let two = 2 % p;
    for _ in 0..t {
        z = subm(mulm(z, z, p), two, p);
    }
    z
}

/// `F_p`-splitting norm-one torus `T_2(F_p)` Dickson tower `z_{l+1} = z_l^2 - 2`, `x = alpha z_0 + beta`.
#[derive(Clone, Debug)]
pub struct DicksonT2Tower {
    pub p: u64,
    pub t: usize,
    pub alpha: u64,
    pub beta: u64,
    pub gamma0: Fp2,
    pub omega_t: Fp2,
    pub c_top: u64,
    pub z0_roots: Vec<u64>,
    pub x_set: Vec<u64>,
}

impl DicksonT2Tower {
    pub fn build(p: u64, t: usize, gamma0: Fp2, alpha: u64, beta: u64) -> Result<Self, String> {
        if p % 12 != 7 || (p - 1).is_multiple_of(4) {
            return Err(format!(
                "p={p} must satisfy p == 7 (mod 12) and v_2(p-1) == 1"
            ));
        }
        if t == 0 || t >= 60 || !(p + 1).is_multiple_of(1u64 << (t + 2)) {
            return Err(format!("2^{} must divide p + 1 = {}", t + 2, p + 1));
        }
        let alpha = alpha % p;
        let beta = beta % p;
        if alpha == 0 || gamma0.norm(p) != 1 {
            return Err("invalid alpha or gamma0 norm".into());
        }
        let omega_t = t2_primitive_2pow_root(p, t)?;
        let top_torus = gamma0.pow(1u64 << t, p);
        if top_torus == Fp2::ONE || top_torus == Fp2::new(p - 1, 0, p) {
            return Err("ramified T_2-Dickson fiber: gamma0^{2^t} == +-1".into());
        }
        let c_top = top_torus.trace_t2(p);

        let n_roots = 1usize << t;
        let mut z0_roots = Vec::with_capacity(n_roots);
        let mut x_set = Vec::with_capacity(n_roots);
        let mut cur = gamma0;
        for _ in 0..n_roots {
            let z0 = cur.trace_t2(p);
            let x = addm(mulm(alpha, z0, p), beta, p);
            z0_roots.push(z0);
            x_set.push(x);
            cur = cur.mul(omega_t, p);
        }
        z0_roots.sort_unstable();
        z0_roots.dedup();
        x_set.sort_unstable();
        x_set.dedup();
        if z0_roots.len() != n_roots || x_set.len() != n_roots {
            return Err("T_2-Dickson fiber collapsed".into());
        }
        let alpha_inv = invm(alpha, p);
        for &x in &x_set {
            let z0 = mulm(subm(x, beta, p), alpha_inv, p);
            if eval_dickson_2pow(z0, t, p) != c_top {
                return Err("T_2-Dickson polynomial evaluation check failed".into());
            }
        }

        Ok(Self {
            p,
            t,
            alpha,
            beta,
            gamma0,
            omega_t,
            c_top,
            z0_roots,
            x_set,
        })
    }

    pub fn factor_base_lifts(&self, curve: &CurveFp) -> Vec<AffinePt> {
        curve.assert_rules();
        assert_eq!(curve.p, self.p);
        let mut pts: Vec<AffinePt> = self
            .x_set
            .iter()
            .filter_map(|&x| curve.lift_x(x))
            .filter(|pt| !pt.infinity && pt.y != 0)
            .collect();
        pts.sort();
        pts
    }
}

/// Builds nested `T_2`-Dickson towers for `t = 2..=t_max` on `curve`.
pub fn build_nested_dickson_t2_towers(
    curve: &CurveFp,
    t_max: usize,
) -> Result<BTreeMap<usize, DicksonT2Tower>, String> {
    curve.assert_rules();
    let p = curve.p;
    let mut best_params: Option<(Fp2, u64, u64)> = None;
    let mut best_l3 = 0usize;

    'outer: for g_seed in 1..64u64 {
        let Some(gamma0) = hilbert90_t2(g_seed, p) else {
            continue;
        };
        let top = gamma0.pow(1u64 << t_max, p);
        if top == Fp2::ONE || top == Fp2::new(p - 1, 0, p) || top.u == 0 {
            continue;
        }
        for alpha in [1u64, 2, 3, 5, 7] {
            if alpha >= p {
                continue;
            }
            for beta in 0..p.min(256) {
                let Ok(dt2) = DicksonT2Tower::build(p, 2, gamma0, alpha, beta) else {
                    continue;
                };
                let l2 = dt2.factor_base_lifts(curve).len();
                if l2 < 4 {
                    continue;
                }
                let t3 = 3.min(t_max);
                let Ok(dt3) = DicksonT2Tower::build(p, t3, gamma0, alpha, beta) else {
                    continue;
                };
                let l3 = dt3.factor_base_lifts(curve).len();
                if l3 > best_l3 {
                    best_l3 = l3;
                    best_params = Some((gamma0, alpha, beta));
                }
                if (t_max >= 3 && l3 == 8) || (t_max == 2 && l2 == 4) {
                    break 'outer;
                }
            }
        }
    }

    let (gamma0, alpha, beta) =
        best_params.ok_or_else(|| format!("no suitable T_2-Dickson parameters over F_{p}"))?;
    let mut map = BTreeMap::new();
    for t in 2..=t_max {
        map.insert(t, DicksonT2Tower::build(p, t, gamma0, alpha, beta)?);
    }
    Ok(map)
}

/// Deterministically samples planted decomposable SAT targets and random `[k]G` query targets.
pub fn sample_planted_and_random_targets(
    curve: &CurveFp,
    gen_g: AffinePt,
    tower: &DicksonT2Tower,
    m: usize,
    n_planted: usize,
    n_random: usize,
    seed: u64,
) -> (Vec<AffinePt>, Vec<AffinePt>) {
    curve.assert_rules();
    let lifts = tower.factor_base_lifts(curve);
    let mut rng = SplitMix64::new(seed ^ ((m as u64) << 40) ^ ((tower.t as u64) << 16) ^ curve.p);
    let mut planted_out = Vec::with_capacity(n_planted);

    if lifts.len() >= m {
        let mut attempts = 0usize;
        while planted_out.len() < n_planted && attempts < n_planted * 128 + 512 {
            attempts += 1;
            let mut idxs: Vec<usize> = (0..lifts.len()).collect();
            for i in (1..idxs.len()).rev() {
                let j = rng.range(0, (i + 1) as u64) as usize;
                idxs.swap(i, j);
            }
            let mut sum_pt = AffinePt::INFINITY;
            let mut nondeg = true;
            for &id in &idxs[..m] {
                let mut pt = lifts[id];
                if (rng.next_u64() & 1) == 1 {
                    pt = curve.neg(pt);
                }
                if !sum_pt.infinity && sum_pt.x == pt.x && sum_pt.y != pt.y {
                    nondeg = false;
                    break;
                }
                sum_pt = curve.add(sum_pt, pt);
                if sum_pt.infinity {
                    nondeg = false;
                    break;
                }
            }
            if nondeg
                && !sum_pt.infinity
                && sum_pt.y != 0
                && tower.x_set.binary_search(&sum_pt.x).is_err()
            {
                planted_out.push(sum_pt);
            }
        }
    }

    let mut random_out = Vec::with_capacity(n_random);
    while random_out.len() < n_random {
        let k = rng.range(2, curve.order_n - 1);
        let pt = curve.mul(gen_g, k);
        if !pt.infinity && pt.y != 0 && tower.x_set.binary_search(&pt.x).is_err() {
            random_out.push(pt);
        }
    }
    (planted_out, random_out)
}

// ── Parametric T_2-Dickson Point-Decomposition Formulations ──

/// Algebraic point-decomposition formulation over `T_2`-Dickson towers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormulationKind {
    DicksonT2RRPoleTowerExact,
    DicksonT2BALRootSlopeQuad,
    FlatUnivariateRRUnweighted,
    DicksonT2RRUnweighted,
}

impl FormulationKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::DicksonT2RRPoleTowerExact => "Dickson_T2_RR_PoleTower_Exact",
            Self::DicksonT2BALRootSlopeQuad => "Dickson_T2_BAL_RootSlopeQuad",
            Self::FlatUnivariateRRUnweighted => "Flat_Univariate_RR_Unweighted",
            Self::DicksonT2RRUnweighted => "Dickson_T2_RR_Unweighted",
        }
    }
}

/// Structural variable role for quasihomogeneous pole-tower weight assignment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VarRole {
    CoreA(usize),
    CoreB(usize),
    DivisorM(usize),
    RemP(usize, usize),
    QuotQ(usize, usize),
    CarryH(usize, usize),
    BalSlopeLambda,
    BalInternalU(usize),
    BalTowerZ(usize, usize),
}

pub fn weights_for_roles(formulation: FormulationKind, m: usize, roles: &[VarRole]) -> Vec<u32> {
    match formulation {
        FormulationKind::FlatUnivariateRRUnweighted | FormulationKind::DicksonT2RRUnweighted => {
            vec![1u32; roles.len()]
        }
        FormulationKind::DicksonT2BALRootSlopeQuad => roles
            .iter()
            .map(|r| match *r {
                VarRole::BalTowerZ(_, l) => 1u32 << l,
                _ => 1u32,
            })
            .collect(),
        FormulationKind::DicksonT2RRPoleTowerExact => roles
            .iter()
            .map(|role| match *role {
                VarRole::CoreA(i) => {
                    if m % 2 == 1 {
                        let d = m.div_ceil(2);
                        (2 * (d - i)) as u32
                    } else {
                        let d = m / 2;
                        (2 * (d - i) + 1) as u32
                    }
                }
                VarRole::CoreB(j) => {
                    if m % 2 == 1 {
                        let d = m.div_ceil(2);
                        (2 * (d - 1 - j) - 1) as u32
                    } else {
                        let d = m / 2;
                        (2 * (d - 1 - j)) as u32
                    }
                }
                VarRole::DivisorM(r) => (2 * (m - r)) as u32,
                VarRole::RemP(l, r) => ((1i64 << (l + 1)) - 2 * (r as i64)).max(1) as u32,
                VarRole::QuotQ(l, j_idx) => {
                    ((1i64 << (l + 2)) - 2 * (m as i64) - 2 * (j_idx as i64)).max(2) as u32
                }
                VarRole::CarryH(j, deg_d) => ((1i64 << (j + 1)) - 2 * (deg_d as i64)).max(2) as u32,
                _ => 1u32,
            })
            .collect(),
    }
}

/// Parametric polynomial template over `F[z_R, y_R] / (y_R^2 - W(z_R))` for fixed `(E, B_t, m)`.
#[derive(Clone, Debug)]
pub struct ParametricSystem<F: ConeField> {
    pub fld: F,
    pub curve_a: F::Elem,
    pub curve_b: F::Elem,
    pub alpha: F::Elem,
    pub alpha_inv: F::Elem,
    pub beta: F::Elem,
    pub c_top: F::Elem,
    pub w_cubic: [F::Elem; 4],
    pub m: usize,
    pub t: usize,
    pub formulation: FormulationKind,
    pub n_vars: usize,
    pub var_names: Vec<String>,
    pub var_roles: Vec<VarRole>,
    pub weights: Vec<u32>,
    pub c_var_indices: Vec<usize>,
    pub bal_z0_indices: Vec<usize>,
    pub eqs: Vec<ParamMPoly<F::Elem>>,
    pub max_z_deg: usize,
}

impl<F: ConeField> ParametricSystem<F> {
    pub fn instantiate_at_target(
        &self,
        x_r: F::Elem,
        y_r: F::Elem,
        ops: &mut u64,
    ) -> Vec<Vec<(Vec<u16>, F::Elem)>> {
        let fld = &self.fld;
        *ops += 1;
        let zr = fld.mul(fld.sub(x_r, self.beta), self.alpha_inv);
        let mut z_pows = Vec::with_capacity(self.max_z_deg + 1);
        z_pows.push(fld.one());
        for d in 1..=self.max_z_deg {
            *ops += 1;
            let nxt = fld.mul(z_pows[d - 1], zr);
            z_pows.push(nxt);
        }

        let mut out = Vec::with_capacity(self.eqs.len());
        for f in &self.eqs {
            let mut terms = Vec::with_capacity(f.terms.len());
            for (e, pp) in &f.terms {
                let val = pp.eval_with_zpows(&z_pows, y_r, fld, ops);
                if !fld.is_zero(val) {
                    terms.push((e.clone(), val));
                }
            }
            if !terms.is_empty() {
                out.push(terms);
            }
        }
        out
    }

    pub fn is_generic_training_target(&self, x_r: F::Elem, y_r: F::Elem) -> bool {
        let fld = &self.fld;
        let zr = fld.mul(fld.sub(x_r, self.beta), self.alpha_inv);
        let mut z_pows = Vec::with_capacity(self.max_z_deg + 1);
        z_pows.push(fld.one());
        for d in 1..=self.max_z_deg {
            z_pows.push(fld.mul(z_pows[d - 1], zr));
        }
        let mut dummy = 0u64;
        for f in &self.eqs {
            for pp in f.terms.values() {
                if !pp.is_zero() {
                    let val = pp.eval_with_zpows(&z_pows, y_r, fld, &mut dummy);
                    if !fld.is_invertible(val) {
                        return false;
                    }
                }
            }
        }
        true
    }
}

fn transformed_cubic_generic<F: ConeField>(
    fld: &F,
    curve_a: F::Elem,
    curve_b: F::Elem,
    alpha: F::Elem,
    beta: F::Elem,
) -> [F::Elem; 4] {
    let three = fld.from_u64(3);
    let a2 = fld.mul(alpha, alpha);
    let a3 = fld.mul(a2, alpha);
    let b2 = fld.mul(beta, beta);
    let b3 = fld.mul(b2, beta);
    let c3 = a3;
    let c2 = fld.mul(three, fld.mul(a2, beta));
    let c1 = fld.add(fld.mul(three, fld.mul(alpha, b2)), fld.mul(curve_a, alpha));
    let c0 = fld.add(fld.add(b3, fld.mul(curve_a, beta)), curve_b);
    [c0, c1, c2, c3]
}

fn dickson_2pow_poly_generic<F: ConeField>(fld: &F, l: usize) -> Vec<F::Elem> {
    let mut poly = vec![fld.zero(), fld.one()];
    let two = fld.from_u64(2);
    for _ in 0..l {
        let mut sq = vec![fld.zero(); poly.len() * 2 - 1];
        for (i, &va) in poly.iter().enumerate() {
            if fld.is_zero(va) {
                continue;
            }
            for (j, &vb) in poly.iter().enumerate() {
                if !fld.is_zero(vb) {
                    sq[i + j] = fld.add(sq[i + j], fld.mul(va, vb));
                }
            }
        }
        sq[0] = fld.sub(sq[0], two);
        while sq.last().is_some_and(|&c| fld.is_zero(c)) {
            sq.pop();
        }
        poly = sq;
    }
    poly
}

fn p_spx_trim<E: Copy + PartialEq + std::fmt::Debug + Default + Send + Sync + 'static>(
    a: &mut Vec<ParamMPoly<E>>,
) {
    while a.last().is_some_and(ParamMPoly::is_zero) {
        a.pop();
    }
}

fn p_spx_coeff<E: Copy + PartialEq + std::fmt::Debug + Default + Send + Sync + 'static>(
    a: &[ParamMPoly<E>],
    idx: usize,
    n_vars: usize,
) -> ParamMPoly<E> {
    a.get(idx)
        .cloned()
        .unwrap_or_else(|| ParamMPoly::zero(n_vars))
}

fn p_spx_sub<F: ConeField>(
    a: &[ParamMPoly<F::Elem>],
    b: &[ParamMPoly<F::Elem>],
    n_vars: usize,
    fld: &F,
) -> Vec<ParamMPoly<F::Elem>> {
    let len = a.len().max(b.len());
    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        out.push(p_spx_coeff(a, i, n_vars).sub(&p_spx_coeff(b, i, n_vars), fld));
    }
    p_spx_trim(&mut out);
    out
}

fn p_spx_mul<F: ConeField>(
    a: &[ParamMPoly<F::Elem>],
    b: &[ParamMPoly<F::Elem>],
    n_vars: usize,
    w_cubic: &[F::Elem; 4],
    fld: &F,
) -> Vec<ParamMPoly<F::Elem>> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut out = vec![ParamMPoly::zero(n_vars); a.len() + b.len() - 1];
    for (i, ca) in a.iter().enumerate() {
        if ca.is_zero() {
            continue;
        }
        for (j, cb) in b.iter().enumerate() {
            if !cb.is_zero() {
                let prod = ca.mul(cb, w_cubic, fld);
                out[i + j] = out[i + j].add(&prod, fld);
            }
        }
    }
    p_spx_trim(&mut out);
    out
}

fn build_parametric_rr_mc<F: ConeField>(
    fld: &F,
    w_cubic: &[F::Elem; 4],
    m: usize,
    c_base: usize,
    init_vars: usize,
) -> Vec<ParamMPoly<F::Elem>> {
    let zr_pp = ParamPoly::zr(fld);
    let yr_pp = ParamPoly::yr(fld);

    let (mut a_sym, b_sym) = if m % 2 == 1 {
        let d = m.div_ceil(2);
        let mut a = vec![ParamMPoly::zero(init_vars); d + 1];
        a[d] = ParamMPoly::constant(init_vars, fld.one(), fld);
        for i in 1..d {
            a[i] = ParamMPoly::var(init_vars, c_base + (i - 1), fld);
        }
        let mut b = Vec::new();
        if d >= 2 {
            b.resize(d - 1, ParamMPoly::zero(init_vars));
            for j in 0..(d - 1) {
                b[j] = ParamMPoly::var(init_vars, c_base + (d - 1) + j, fld);
            }
        }
        (a, b)
    } else {
        let d = m / 2;
        let mut a = vec![ParamMPoly::zero(init_vars); d + 1];
        for i in 1..=d {
            a[i] = ParamMPoly::var(init_vars, c_base + (i - 1), fld);
        }
        let mut b = vec![ParamMPoly::zero(init_vars); d];
        b[d - 1] = ParamMPoly::constant(init_vars, fld.one(), fld);
        for j in 0..(d - 1) {
            b[j] = ParamMPoly::var(init_vars, c_base + d + j, fld);
        }
        (a, b)
    };

    let eval_at_zr = |poly: &[ParamMPoly<F::Elem>]| -> ParamMPoly<F::Elem> {
        let mut acc = ParamMPoly::zero(init_vars);
        for c in poly.iter().rev() {
            acc = acc.scale_param(&zr_pp, w_cubic, fld).add(c, fld);
        }
        acc
    };

    let a_tilde = eval_at_zr(&a_sym);
    let b_at_r = eval_at_zr(&b_sym);
    a_sym[0] = b_at_r.scale_param(&yr_pp, w_cubic, fld).sub(&a_tilde, fld);

    let w_sym = vec![
        ParamMPoly::constant(init_vars, w_cubic[0], fld),
        ParamMPoly::constant(init_vars, w_cubic[1], fld),
        ParamMPoly::constant(init_vars, w_cubic[2], fld),
        ParamMPoly::constant(init_vars, w_cubic[3], fld),
    ];

    let a2 = p_spx_mul(&a_sym, &a_sym, init_vars, w_cubic, fld);
    let b2 = p_spx_mul(&b_sym, &b_sym, init_vars, w_cubic, fld);
    let wb2 = p_spx_mul(&w_sym, &b2, init_vars, w_cubic, fld);

    let numer = if m % 2 == 1 {
        p_spx_sub(&a2, &wb2, init_vars, fld)
    } else {
        let raw = p_spx_sub(&wb2, &a2, init_vars, fld);
        let inv_w3 = fld.inv(w_cubic[3]);
        raw.into_iter()
            .map(|f| f.scale_const(inv_w3, fld))
            .collect()
    };

    let deg = numer.len() - 1;
    let mut quot = vec![ParamMPoly::zero(init_vars); deg];
    let mut carry = numer[deg].clone();
    for i in (0..deg).rev() {
        quot[i] = carry.clone();
        carry = numer[i].add(&carry.scale_param(&zr_pp, w_cubic, fld), fld);
    }
    assert!(
        carry.is_zero(),
        "parametric RR division had non-zero remainder"
    );
    quot
}

fn make_c_names_and_roles(m: usize) -> (Vec<String>, Vec<VarRole>) {
    let mut names = Vec::with_capacity(m - 1);
    let mut roles = Vec::with_capacity(m - 1);
    if m % 2 == 1 {
        let d = m.div_ceil(2);
        for i in 1..d {
            names.push(format!("a{i}"));
            roles.push(VarRole::CoreA(i));
        }
        for j in 0..(d.saturating_sub(1)) {
            names.push(format!("b{j}"));
            roles.push(VarRole::CoreB(j));
        }
    } else {
        let d = m / 2;
        for i in 1..=d {
            names.push(format!("a{i}"));
            roles.push(VarRole::CoreA(i));
        }
        for j in 0..(d - 1) {
            names.push(format!("b{j}"));
            roles.push(VarRole::CoreB(j));
        }
    }
    (names, roles)
}

/// Builds a parametric `T_2`-Dickson decomposition template over any [`ConeField`].
pub fn build_parametric_system<F: ConeField>(
    fld: F,
    curve_a: F::Elem,
    curve_b: F::Elem,
    alpha: F::Elem,
    beta: F::Elem,
    c_top: F::Elem,
    m: usize,
    t: usize,
    formulation: FormulationKind,
) -> Result<ParametricSystem<F>, String> {
    if m < 2 {
        return Err("m must be >= 2".into());
    }
    let alpha_inv = fld.inv(alpha);
    let w_cubic = transformed_cubic_generic(&fld, curve_a, curve_b, alpha, beta);
    match formulation {
        FormulationKind::DicksonT2RRPoleTowerExact | FormulationKind::DicksonT2RRUnweighted => {
            build_param_dickson_rr(
                fld,
                curve_a,
                curve_b,
                alpha,
                alpha_inv,
                beta,
                c_top,
                w_cubic,
                m,
                t,
                formulation,
            )
        }
        FormulationKind::FlatUnivariateRRUnweighted => build_param_flat_univariate_rr(
            fld, curve_a, curve_b, alpha, alpha_inv, beta, c_top, w_cubic, m, t,
        ),
        FormulationKind::DicksonT2BALRootSlopeQuad => build_param_bal_rootslope_quad(
            fld, curve_a, curve_b, alpha, alpha_inv, beta, c_top, w_cubic, m, t,
        ),
    }
}

fn build_param_dickson_rr<F: ConeField>(
    fld: F,
    curve_a: F::Elem,
    curve_b: F::Elem,
    alpha: F::Elem,
    alpha_inv: F::Elem,
    beta: F::Elem,
    c_top: F::Elem,
    w_cubic: [F::Elem; 4],
    m: usize,
    t: usize,
    formulation: FormulationKind,
) -> Result<ParametricSystem<F>, String> {
    let max_vars = MAX_WEIGHTED_VARS;
    let (c_names, c_roles) = make_c_names_and_roles(m);
    let n_c = c_names.len();
    let mut alloc_names = c_names;
    let mut alloc_roles = c_roles;
    let m_base = alloc_names.len();
    for r in 0..m {
        alloc_names.push(format!("m{r}"));
        alloc_roles.push(VarRole::DivisorM(r));
    }

    let q_div = build_parametric_rr_mc(&fld, &w_cubic, m, 0, max_vars);
    let mut raw_eqs: Vec<ParamMPoly<F::Elem>> = Vec::new();
    for (r, q_r) in q_div.iter().enumerate().take(m) {
        raw_eqs.push(ParamMPoly::var(max_vars, m_base + r, &fld).sub(q_r, &fld));
    }
    let m_vars: Vec<ParamMPoly<F::Elem>> = (0..m)
        .map(|r| ParamMPoly::var(max_vars, m_base + r, &fld))
        .collect();

    let mut cp: Vec<usize> = (1..=t).filter(|&j| (1usize << j) >= m).collect();
    if cp.is_empty() {
        cp.push(t);
    }

    let mut prev_level = 0usize;
    let mut prev_poly: Option<Vec<ParamMPoly<F::Elem>>> = None;

    for &cp_j in &cp {
        let sq: Vec<ParamMPoly<F::Elem>> = if let Some(pv) = &prev_poly {
            assert_eq!(cp_j, prev_level + 1);
            let s = p_spx_mul(pv, pv, max_vars, &w_cubic, &fld);
            let two_c = vec![ParamMPoly::constant(max_vars, fld.from_u64(2), &fld)];
            p_spx_sub(&s, &two_c, max_vars, &fld)
        } else {
            dickson_2pow_poly_generic(&fld, cp_j)
                .into_iter()
                .map(|c| ParamMPoly::constant(max_vars, c, &fld))
                .collect()
        };

        if (1usize << cp_j) == m && prev_poly.is_none() {
            let mut rem_lin: Vec<ParamMPoly<F::Elem>> = (0..m)
                .map(|i| p_spx_coeff(&sq, i, max_vars).sub(&m_vars[i], &fld))
                .collect();
            if cp_j == t {
                for (i, rl) in rem_lin.iter().enumerate().take(m) {
                    let rhs = if i == 0 {
                        ParamMPoly::constant(max_vars, c_top, &fld)
                    } else {
                        ParamMPoly::zero(max_vars)
                    };
                    raw_eqs.push(rl.sub(&rhs, &fld));
                }
            } else {
                p_spx_trim(&mut rem_lin);
                prev_poly = Some(rem_lin);
                prev_level = cp_j;
            }
            continue;
        }

        let deg_sq = sq.len().saturating_sub(1);
        let mut coeffs: Vec<ParamMPoly<F::Elem>> = (0..=deg_sq.max(m - 1))
            .map(|i| p_spx_coeff(&sq, i, max_vars))
            .collect();
        if deg_sq >= m {
            for (s_idx, deg_d) in (m..=deg_sq).rev().enumerate() {
                let top_c = coeffs.pop().unwrap();
                let mult = if top_c.degree() <= 1 {
                    top_c
                } else {
                    let h_idx = alloc_names.len();
                    if h_idx >= max_vars {
                        return Err("variable cap exceeded".into());
                    }
                    alloc_names.push(format!("h{cp_j}_{s_idx}"));
                    alloc_roles.push(VarRole::CarryH(cp_j, deg_d));
                    let hv = ParamMPoly::var(max_vars, h_idx, &fld);
                    raw_eqs.push(hv.sub(&top_c, &fld));
                    hv
                };
                let shift = deg_d - m;
                for i in 0..m {
                    let prod = mult.mul(&m_vars[i], &w_cubic, &fld);
                    coeffs[shift + i] = coeffs[shift + i].sub(&prod, &fld);
                }
            }
        }

        if cp_j == t {
            for (i, cf) in coeffs.iter().enumerate().take(m) {
                let rhs = if i == 0 {
                    ParamMPoly::constant(max_vars, c_top, &fld)
                } else {
                    ParamMPoly::zero(max_vars)
                };
                raw_eqs.push(cf.sub(&rhs, &fld));
            }
        } else {
            let mut rj_poly = Vec::with_capacity(m);
            for (i, cf) in coeffs.iter().enumerate().take(m) {
                let r_idx = alloc_names.len();
                if r_idx >= max_vars {
                    return Err("variable cap exceeded".into());
                }
                alloc_names.push(format!("r{cp_j}_{i}"));
                alloc_roles.push(VarRole::RemP(cp_j, i));
                let rv = ParamMPoly::var(max_vars, r_idx, &fld);
                raw_eqs.push(rv.sub(cf, &fld));
                rj_poly.push(rv);
            }
            prev_poly = Some(rj_poly);
            prev_level = cp_j;
        }
    }

    let used_n = alloc_names.len();
    let mut h_idxs = Vec::new();
    let mut r_idxs = Vec::new();
    for (idx, role) in alloc_roles.iter().enumerate().take(used_n).skip(n_c + m) {
        match *role {
            VarRole::CarryH(_, _) | VarRole::QuotQ(_, _) => h_idxs.push(idx),
            _ => r_idxs.push(idx),
        }
    }
    let mut ordered_old = Vec::with_capacity(used_n);
    ordered_old.extend(h_idxs);
    ordered_old.extend(r_idxs);
    ordered_old.extend(n_c..(n_c + m));
    ordered_old.extend(0..n_c);

    let mut remap = vec![0usize; max_vars];
    let mut var_names = Vec::with_capacity(used_n);
    let mut var_roles = Vec::with_capacity(used_n);
    for (new_i, &old_v) in ordered_old.iter().enumerate() {
        remap[old_v] = new_i;
        var_names.push(alloc_names[old_v].clone());
        var_roles.push(alloc_roles[old_v]);
    }
    let c_var_indices: Vec<usize> = (0..n_c).map(|v| remap[v]).collect();
    let weights = weights_for_roles(formulation, m, &var_roles);
    let eqs: Vec<ParamMPoly<F::Elem>> = raw_eqs
        .into_iter()
        .map(|f| f.remap(used_n, &remap))
        .filter(|f| !f.is_zero())
        .collect();
    let max_z_deg = eqs
        .iter()
        .flat_map(|f| f.terms.values().map(ParamPoly::max_z_deg))
        .max()
        .unwrap_or(0);

    Ok(ParametricSystem {
        fld,
        curve_a,
        curve_b,
        alpha,
        alpha_inv,
        beta,
        c_top,
        w_cubic,
        m,
        t,
        formulation,
        n_vars: used_n,
        var_names,
        var_roles,
        weights,
        c_var_indices,
        bal_z0_indices: Vec::new(),
        eqs,
        max_z_deg,
    })
}

fn build_param_flat_univariate_rr<F: ConeField>(
    fld: F,
    curve_a: F::Elem,
    curve_b: F::Elem,
    alpha: F::Elem,
    alpha_inv: F::Elem,
    beta: F::Elem,
    c_top: F::Elem,
    w_cubic: [F::Elem; 4],
    m: usize,
    t: usize,
) -> Result<ParametricSystem<F>, String> {
    let mut vanish = dickson_2pow_poly_generic(&fld, t);
    vanish[0] = fld.sub(vanish[0], c_top);
    let deg_v = vanish.len() - 1;
    let q_free = deg_v.saturating_sub(m);
    let max_vars = (m - 1) + m + q_free;
    if max_vars > MAX_WEIGHTED_VARS {
        return Err(format!(
            "Flat_Univariate_RR_Unweighted n_vars={max_vars} > {MAX_WEIGHTED_VARS}"
        ));
    }

    let (c_names, c_roles) = make_c_names_and_roles(m);
    let n_c = c_names.len();
    let mut alloc_names = c_names;
    let mut alloc_roles = c_roles;
    let m_base = alloc_names.len();
    for r in 0..m {
        alloc_names.push(format!("m{r}"));
        alloc_roles.push(VarRole::DivisorM(r));
    }
    let q_base = alloc_names.len();
    for j in 0..q_free {
        alloc_names.push(format!("q{j}"));
        alloc_roles.push(VarRole::QuotQ(t, j));
    }

    let q_div = build_parametric_rr_mc(&fld, &w_cubic, m, 0, max_vars);
    let mut raw_eqs = Vec::new();
    for (r, q_r) in q_div.iter().enumerate().take(m) {
        raw_eqs.push(ParamMPoly::var(max_vars, m_base + r, &fld).sub(q_r, &fld));
    }
    let mut m_sym: Vec<ParamMPoly<F::Elem>> = (0..m)
        .map(|r| ParamMPoly::var(max_vars, m_base + r, &fld))
        .collect();
    m_sym.push(ParamMPoly::constant(max_vars, fld.one(), &fld));

    let v_spx: Vec<ParamMPoly<F::Elem>> = vanish
        .into_iter()
        .map(|c| ParamMPoly::constant(max_vars, c, &fld))
        .collect();
    if deg_v < m {
        for r in 0..=deg_v {
            raw_eqs.push(p_spx_coeff(&v_spx, r, max_vars));
        }
    } else {
        let mut q_sym: Vec<ParamMPoly<F::Elem>> = (0..q_free)
            .map(|j| ParamMPoly::var(max_vars, q_base + j, &fld))
            .collect();
        q_sym.push(ParamMPoly::constant(max_vars, fld.one(), &fld));
        let qm = p_spx_mul(&q_sym, &m_sym, max_vars, &w_cubic, &fld);
        let diff = p_spx_sub(&v_spx, &qm, max_vars, &fld);
        for r in 0..deg_v {
            raw_eqs.push(p_spx_coeff(&diff, r, max_vars));
        }
    }

    let mut ordered_old = Vec::with_capacity(max_vars);
    ordered_old.extend(q_base..(q_base + q_free));
    ordered_old.extend(m_base..(m_base + m));
    ordered_old.extend(0..n_c);

    let mut remap = vec![0usize; max_vars];
    let mut var_names = Vec::with_capacity(max_vars);
    let mut var_roles = Vec::with_capacity(max_vars);
    for (new_i, &old_v) in ordered_old.iter().enumerate() {
        remap[old_v] = new_i;
        var_names.push(alloc_names[old_v].clone());
        var_roles.push(alloc_roles[old_v]);
    }
    let c_var_indices: Vec<usize> = (0..n_c).map(|v| remap[v]).collect();
    let weights = weights_for_roles(FormulationKind::FlatUnivariateRRUnweighted, m, &var_roles);
    let eqs: Vec<ParamMPoly<F::Elem>> = raw_eqs
        .into_iter()
        .map(|f| f.remap(max_vars, &remap))
        .filter(|f| !f.is_zero())
        .collect();
    let max_z_deg = eqs
        .iter()
        .flat_map(|f| f.terms.values().map(ParamPoly::max_z_deg))
        .max()
        .unwrap_or(0);

    Ok(ParametricSystem {
        fld,
        curve_a,
        curve_b,
        alpha,
        alpha_inv,
        beta,
        c_top,
        w_cubic,
        m,
        t,
        formulation: FormulationKind::FlatUnivariateRRUnweighted,
        n_vars: max_vars,
        var_names,
        var_roles,
        weights,
        c_var_indices,
        bal_z0_indices: Vec::new(),
        eqs,
        max_z_deg,
    })
}

fn build_param_bal_rootslope_quad<F: ConeField>(
    fld: F,
    curve_a: F::Elem,
    curve_b: F::Elem,
    alpha: F::Elem,
    alpha_inv: F::Elem,
    beta: F::Elem,
    c_top: F::Elem,
    w_cubic: [F::Elem; 4],
    m: usize,
    t: usize,
) -> Result<ParametricSystem<F>, String> {
    let n_internal_u = m.saturating_sub(2);
    let n_vars = 1 + n_internal_u + m * t;
    if n_vars > MAX_WEIGHTED_VARS {
        return Err(format!(
            "BAL_RootSlopeQuad n_vars={n_vars} > {MAX_WEIGHTED_VARS}"
        ));
    }

    let mut var_names = Vec::with_capacity(n_vars);
    let mut var_roles = Vec::with_capacity(n_vars);
    var_names.push("lambda".to_string());
    var_roles.push(VarRole::BalSlopeLambda);

    for k in 0..n_internal_u {
        var_names.push(format!("u{k}"));
        var_roles.push(VarRole::BalInternalU(k));
    }

    let mut bal_z0_indices = Vec::with_capacity(m);
    for i in 0..m {
        bal_z0_indices.push(var_names.len());
        for l in 0..t {
            var_names.push(format!("z{i}_{l}"));
            var_roles.push(VarRole::BalTowerZ(i, l));
        }
    }

    let mut eqs: Vec<ParamMPoly<F::Elem>> = Vec::new();
    let two = ParamMPoly::constant(n_vars, fld.from_u64(2), &fld);
    let top_const = ParamMPoly::constant(n_vars, fld.add(fld.from_u64(2), c_top), &fld);

    let mut leaves = Vec::with_capacity(m);
    let beta_mp = ParamMPoly::constant(n_vars, beta, &fld);
    for &z0_idx in &bal_z0_indices {
        for l in 0..(t - 1) {
            let zl = ParamMPoly::var(n_vars, z0_idx + l, &fld);
            let zl1 = ParamMPoly::var(n_vars, z0_idx + l + 1, &fld);
            let zl2 = zl.mul(&zl, &w_cubic, &fld);
            eqs.push(zl2.sub(&zl1, &fld).sub(&two, &fld));
        }
        let z_last = ParamMPoly::var(n_vars, z0_idx + t - 1, &fld);
        let z_last2 = z_last.mul(&z_last, &w_cubic, &fld);
        eqs.push(z_last2.sub(&top_const, &fld));

        let z0 = ParamMPoly::var(n_vars, z0_idx, &fld);
        leaves.push(z0.scale_const(alpha, &fld).add(&beta_mp, &fld));
    }

    let emit_s3 = |u: &ParamMPoly<F::Elem>,
                   v: &ParamMPoly<F::Elem>,
                   w: &ParamMPoly<F::Elem>,
                   out_eqs: &mut Vec<ParamMPoly<F::Elem>>| {
        let u2 = u.mul(u, &w_cubic, &fld);
        let v2 = v.mul(v, &w_cubic, &fld);
        let w2 = w.mul(w, &w_cubic, &fld);
        let uv = u.mul(v, &w_cubic, &fld);
        let uw = u.mul(w, &w_cubic, &fld);
        let vw = v.mul(w, &w_cubic, &fld);
        let uvw = uv.mul(w, &w_cubic, &fld);
        let sum_uvw = u.add(v, &fld).add(w, &fld);
        let sym2 = uv.add(&uw, &fld).add(&vw, &fld);

        let t_quart = u2
            .mul(&v2, &w_cubic, &fld)
            .add(&u2.mul(&w2, &w_cubic, &fld), &fld)
            .add(&v2.mul(&w2, &w_cubic, &fld), &fld);
        let t_cubic = uvw
            .mul(&sum_uvw, &w_cubic, &fld)
            .scale_const(fld.from_u64(2), &fld);
        let two_a = fld.mul(fld.from_u64(2), curve_a);
        let four_b = fld.mul(fld.from_u64(4), curve_b);
        let a_sq = ParamMPoly::constant(n_vars, fld.mul(curve_a, curve_a), &fld);

        out_eqs.push(
            t_quart
                .sub(&t_cubic, &fld)
                .sub(&sym2.scale_const(two_a, &fld), &fld)
                .sub(&sum_uvw.scale_const(four_b, &fld), &fld)
                .add(&a_sq, &fld),
        );
    };

    fn build_subtree<F: ConeField>(
        slice: &[ParamMPoly<F::Elem>],
        next_u: &mut usize,
        n_vars: usize,
        fld: &F,
        emit_s3: &dyn Fn(
            &ParamMPoly<F::Elem>,
            &ParamMPoly<F::Elem>,
            &ParamMPoly<F::Elem>,
            &mut Vec<ParamMPoly<F::Elem>>,
        ),
        out_eqs: &mut Vec<ParamMPoly<F::Elem>>,
    ) -> ParamMPoly<F::Elem> {
        if slice.len() == 1 {
            return slice[0].clone();
        }
        let mid = slice.len().div_ceil(2);
        let left = build_subtree(&slice[..mid], next_u, n_vars, fld, emit_s3, out_eqs);
        let right = build_subtree(&slice[mid..], next_u, n_vars, fld, emit_s3, out_eqs);
        let u_var_idx = 1 + *next_u;
        *next_u += 1;
        let u_var = ParamMPoly::var(n_vars, u_var_idx, fld);
        emit_s3(&left, &right, &u_var, out_eqs);
        u_var
    }

    let mut next_u = 0usize;
    let mid = leaves.len().div_ceil(2);
    let u_left = build_subtree(
        &leaves[..mid],
        &mut next_u,
        n_vars,
        &fld,
        &emit_s3,
        &mut eqs,
    );
    let u_right = build_subtree(
        &leaves[mid..],
        &mut next_u,
        n_vars,
        &fld,
        &emit_s3,
        &mut eqs,
    );

    let xr_pp = ParamPoly::xr(alpha, beta, &fld);
    let yr_pp = ParamPoly::yr(&fld);
    let xr_mp = ParamMPoly::from_param(n_vars, xr_pp.clone());
    let lambda = ParamMPoly::var(n_vars, 0, &fld);
    let lambda2 = lambda.mul(&lambda, &w_cubic, &fld);

    let tilde_l = u_left.sub(&xr_mp, &fld);
    let tilde_r = u_right.sub(&xr_mp, &fld);
    let three_xr = ParamMPoly::from_param(n_vars, xr_pp.scale(fld.from_u64(3), &fld));
    let q1 = tilde_l
        .add(&tilde_r, &fld)
        .sub(&lambda2, &fld)
        .add(&three_xr, &fld);

    let two_yr = yr_pp.scale(fld.from_u64(2), &fld);
    let xr2 = xr_pp.mul(&xr_pp, &w_cubic, &fld);
    let a4_pp = xr2
        .scale(fld.from_u64(3), &fld)
        .add(&ParamPoly::constant(curve_a, &fld), &fld);
    let q2 = tilde_l
        .mul(&tilde_r, &w_cubic, &fld)
        .sub(&lambda.scale_param(&two_yr, &w_cubic, &fld), &fld)
        .sub(&ParamMPoly::from_param(n_vars, a4_pp), &fld);

    eqs.push(q1);
    eqs.push(q2);

    let weights = weights_for_roles(FormulationKind::DicksonT2BALRootSlopeQuad, m, &var_roles);
    let max_z_deg = eqs
        .iter()
        .flat_map(|f| f.terms.values().map(ParamPoly::max_z_deg))
        .max()
        .unwrap_or(0);

    Ok(ParametricSystem {
        fld,
        curve_a,
        curve_b,
        alpha,
        alpha_inv,
        beta,
        c_top,
        w_cubic,
        m,
        t,
        formulation: FormulationKind::DicksonT2BALRootSlopeQuad,
        n_vars,
        var_names,
        var_roles,
        weights,
        c_var_indices: Vec::new(),
        bal_z0_indices,
        eqs,
        max_z_deg,
    })
}

/// Concrete 64-bit instantiated `T_2`-Dickson polynomial system at a target point `R`.
#[derive(Clone, Debug)]
pub struct BuiltSystem {
    pub p: u64,
    pub curve: CurveFp,
    pub alpha: u64,
    pub beta: u64,
    pub c_top: u64,
    pub target: AffinePt,
    pub m: usize,
    pub t: usize,
    pub formulation: FormulationKind,
    pub x_set: Vec<u64>,
    pub n_vars: usize,
    pub weights: Vec<u32>,
    pub c_var_indices: Vec<usize>,
    pub bal_z0_indices: Vec<usize>,
    pub eqs: Vec<MPoly>,
    pub build_ops: u64,
}

pub fn build_parametric_for_tower_fp64(
    curve: &CurveFp,
    tower: &DicksonT2Tower,
    m: usize,
    formulation: FormulationKind,
) -> Result<ParametricSystem<Fp64Field>, String> {
    curve.assert_rules();
    if curve.p != tower.p {
        return Err("curve.p != tower.p".into());
    }
    build_parametric_system(
        Fp64Field::new(curve.p),
        curve.a,
        curve.b,
        tower.alpha,
        tower.beta,
        tower.c_top,
        m,
        tower.t,
        formulation,
    )
}

pub fn instantiate_built_system_from_param(
    param: &ParametricSystem<Fp64Field>,
    curve: &CurveFp,
    tower: &DicksonT2Tower,
    target: AffinePt,
) -> Result<BuiltSystem, String> {
    if target.infinity || !curve.is_on_curve(target) {
        return Err("target must be finite point on curve".into());
    }
    let mut build_ops = 0u64;
    let raw = param.instantiate_at_target(target.x % curve.p, target.y % curve.p, &mut build_ops);
    let mut eqs = Vec::with_capacity(raw.len());
    for poly_terms in raw {
        let mut mp = MPoly::zero(param.n_vars);
        for (e, v) in poly_terms {
            mp.terms.insert(e, v);
        }
        if !mp.is_zero() {
            eqs.push(mp);
        }
    }
    Ok(BuiltSystem {
        p: curve.p,
        curve: curve.clone(),
        alpha: tower.alpha,
        beta: tower.beta,
        c_top: tower.c_top,
        target,
        m: param.m,
        t: param.t,
        formulation: param.formulation,
        x_set: tower.x_set.clone(),
        n_vars: param.n_vars,
        weights: param.weights.clone(),
        c_var_indices: param.c_var_indices.clone(),
        bal_z0_indices: param.bal_z0_indices.clone(),
        eqs,
        build_ops,
    })
}

pub(super) fn reconstruct_abm_numerical(
    curve: &CurveFp,
    alpha: u64,
    beta: u64,
    target: AffinePt,
    m: usize,
    c_vals: &[u64],
) -> (UPolyFp, UPolyFp, UPolyFp) {
    let p = curve.p;
    let zr = mulm(subm(target.x % p, beta % p, p), invm(alpha, p), p);
    let yr = target.y % p;

    let (mut a_c, b_c) = if m % 2 == 1 {
        let d = m.div_ceil(2);
        let mut a = vec![0u64; d + 1];
        a[d] = 1;
        for i in 1..d {
            a[i] = c_vals[i - 1] % p;
        }
        let mut b = vec![0u64; d.saturating_sub(1)];
        for j in 0..(d.saturating_sub(1)) {
            b[j] = c_vals[(d - 1) + j] % p;
        }
        (a, b)
    } else {
        let d = m / 2;
        let mut a = vec![0u64; d + 1];
        for i in 1..=d {
            a[i] = c_vals[i - 1] % p;
        }
        let mut b = vec![0u64; d];
        b[d - 1] = 1;
        for j in 0..(d - 1) {
            b[j] = c_vals[d + j] % p;
        }
        (a, b)
    };

    let b_poly = UPolyFp { p, c: b_c };
    let a_tilde = UPolyFp { p, c: a_c.clone() }.eval(zr);
    let b_at_r = b_poly.eval(zr);
    a_c[0] = subm(mulm(yr, b_at_r, p), a_tilde, p);
    let a_poly = UPolyFp { p, c: a_c };

    let fld = Fp64Field::new(p);
    let [w0, w1, w2, w3] = transformed_cubic_generic(&fld, curve.a, curve.b, alpha, beta);
    let w_poly = UPolyFp {
        p,
        c: vec![w0, w1, w2, w3],
    };

    let mut dummy = 0u64;
    let a2 = a_poly.mul(&a_poly, &mut dummy);
    let b2 = b_poly.mul(&b_poly, &mut dummy);
    let wb2 = w_poly.mul(&b2, &mut dummy);
    let numer = if m % 2 == 1 {
        a2.sub(&wb2, &mut dummy)
    } else {
        let raw = wb2.sub(&a2, &mut dummy);
        let inv_w3 = invm(w3, p);
        UPolyFp {
            p,
            c: raw.c.into_iter().map(|v| mulm(v, inv_w3, p)).collect(),
        }
    };

    let lin_div = UPolyFp {
        p,
        c: vec![negm(zr, p), 1],
    };
    let (m_poly, rem) = numer.div_rem(&lin_div, &mut dummy);
    assert!(
        rem.c.is_empty(),
        "numerical RR division had non-zero remainder"
    );
    (a_poly, b_poly, m_poly)
}

impl BuiltSystem {
    pub fn extract_and_verify_curve_points(&self, sol: &[u64]) -> Result<Vec<AffinePt>, String> {
        if sol.len() != self.n_vars {
            return Err("solution length mismatch".into());
        }
        let p = self.p;
        for f in &self.eqs {
            if f.eval(sol, p) != 0 {
                return Err("generator non-zero at witness".into());
            }
        }

        if self.formulation == FormulationKind::DicksonT2BALRootSlopeQuad {
            let mut base_pts = Vec::with_capacity(self.m);
            for &z0_i in &self.bal_z0_indices {
                let zi = sol[z0_i] % p;
                if eval_dickson_2pow(zi, self.t, p) != self.c_top {
                    return Err("BAL root fails Dickson check".into());
                }
                let xi = addm(mulm(self.alpha, zi, p), self.beta, p);
                if self.x_set.binary_search(&xi).is_err() {
                    return Err("BAL abscissa not in x_set".into());
                }
                let pt = self.curve.lift_x(xi).ok_or("abscissa does not lift")?;
                base_pts.push(pt);
            }
            for mask in 0..(1u64 << self.m) {
                let mut acc = AffinePt::INFINITY;
                let mut signed = Vec::with_capacity(self.m);
                for (j, &bp) in base_pts.iter().enumerate() {
                    let pt = if ((mask >> j) & 1) == 1 {
                        self.curve.neg(bp)
                    } else {
                        bp
                    };
                    signed.push(pt);
                    acc = self.curve.add(acc, pt);
                }
                if acc == self.target {
                    signed.sort();
                    return Ok(signed);
                }
            }
            return Err("BAL witness did not sum to target".into());
        }

        let c_vals: Vec<u64> = self.c_var_indices.iter().map(|&i| sol[i] % p).collect();
        let (a_poly, b_poly, m_poly) = reconstruct_abm_numerical(
            &self.curve,
            self.alpha,
            self.beta,
            self.target,
            self.m,
            &c_vals,
        );
        let mut dummy = 0u64;
        let distinct_z = m_poly.roots_fp_counted(&mut dummy);
        if distinct_z.len() != self.m {
            return Err("M_c(Z) did not split into m distinct F_p roots".into());
        }

        let mut pts = Vec::with_capacity(self.m);
        for &zi in &distinct_z {
            if eval_dickson_2pow(zi, self.t, p) != self.c_top {
                return Err("root fails Dickson check".into());
            }
            let xi = addm(mulm(self.alpha, zi, p), self.beta, p);
            if self.x_set.binary_search(&xi).is_err() {
                return Err("abscissa not in x_set".into());
            }
            let av = a_poly.eval(zi);
            let bv = b_poly.eval(zi);
            let yi = if bv != 0 {
                mulm(negm(av, p), invm(bv, p), p)
            } else if xi == self.target.x % p {
                self.target.y % p
            } else {
                return Err("degenerate pole cancellation".into());
            };
            let pt = AffinePt::new(xi, yi);
            if !self.curve.is_on_curve(pt) {
                return Err("extracted point not on curve".into());
            }
            pts.push(pt);
        }
        let mut acc = AffinePt::INFINITY;
        for &pt in &pts {
            acc = self.curve.add(acc, pt);
        }
        if acc != self.target {
            return Err("extracted points did not sum to target R".into());
        }
        pts.sort();
        Ok(pts)
    }
}
