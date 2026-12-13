//! 64-bit prime-field arithmetic, Barrett reduction, Tonelli-Shanks, Torus `T_2` Hilbert-90,
//! univariate `F_p[X]` root-finding, and 256-bit NIST P-256 Solinas field arithmetic.

#![allow(unused_imports)]
use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet, VecDeque};
use std::hash::{BuildHasherDefault, Hash, Hasher};
use std::time::{Duration, Instant};

use super::*;

// ============================================================================
// Basic 64-Bit Prime-Field Arithmetic, Tonelli-Shanks, Torus T_2, & UPolyFp
// ============================================================================

/// Modular addition `(a + b) mod p`.
#[inline(always)]
pub fn addm(a: u64, b: u64, p: u64) -> u64 {
    let a = a % p;
    let b = b % p;
    let s = a + b;
    if s >= p {
        s - p
    } else {
        s
    }
}

/// Modular subtraction `(a - b) mod p`.
#[inline(always)]
pub fn subm(a: u64, b: u64, p: u64) -> u64 {
    let a = a % p;
    let b = b % p;
    if a >= b {
        a - b
    } else {
        a + p - b
    }
}

/// Modular negation `(-a) mod p`.
#[inline(always)]
pub fn negm(a: u64, p: u64) -> u64 {
    let a = a % p;
    if a == 0 {
        0
    } else {
        p - a
    }
}

/// Modular multiplication `(a * b) mod p`.
#[inline(always)]
pub fn mulm(a: u64, b: u64, p: u64) -> u64 {
    ((a as u128 * b as u128) % (p as u128)) as u64
}

/// Modular exponentiation `a^e mod p`.
pub fn powm(mut a: u64, mut e: u64, p: u64) -> u64 {
    let mut r = 1u64 % p;
    a %= p;
    while e > 0 {
        if (e & 1) == 1 {
            r = mulm(r, a, p);
        }
        a = mulm(a, a, p);
        e >>= 1;
    }
    r
}

/// Multiplicative inverse `a^{-1} mod p` for prime `p` and `a != 0 mod p`.
pub fn invm(a: u64, p: u64) -> u64 {
    let a = a % p;
    assert!(a != 0, "invm(0, p={p})");
    powm(a, p - 2, p)
}

/// Maps signed `i128` into `[0, p)`.
pub fn mod_i128(x: i128, p: u64) -> u64 {
    let pm = p as i128;
    let r = x % pm;
    if r < 0 {
        (r + pm) as u64
    } else {
        r as u64
    }
}

/// Exact integer square test on `u128`.
pub fn is_perfect_square_u128(n: u128) -> bool {
    if n <= 1 {
        return true;
    }
    let mut x = (n as f64).sqrt() as u128;
    while x.saturating_mul(x) > n {
        x -= 1;
    }
    while (x + 1).saturating_mul(x + 1) <= n {
        x += 1;
    }
    x * x == n
}

/// Deterministic Miller-Rabin primality test for all 64-bit unsigned integers.
pub fn is_prime_u64(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    for sm in [2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        if n == sm {
            return true;
        }
        if n.is_multiple_of(sm) {
            return false;
        }
    }
    let mut d = n - 1;
    let s = d.trailing_zeros();
    d >>= s;
    let bases: [u64; 7] = [2, 325, 9375, 28178, 450775, 9780504, 1795265022];
    'witness: for a_raw in bases {
        let a = a_raw % n;
        if a == 0 {
            continue;
        }
        let mut x = powm(a, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }
        for _ in 1..s {
            x = mulm(x, x, n);
            if x == n - 1 {
                continue 'witness;
            }
        }
        return false;
    }
    true
}

/// Legendre symbol `(a / p)` in `{-1, 0, 1}`.
pub fn legendre(a: u64, p: u64) -> i32 {
    let a = a % p;
    if a == 0 {
        return 0;
    }
    if powm(a, (p - 1) / 2, p) == 1 {
        1
    } else {
        -1
    }
}

/// Canonical modular square root `y in [0, (p - 1)/2]` with `y^2 == a (mod p)` via Tonelli-Shanks.
pub fn sqrtm(a: u64, p: u64) -> Option<u64> {
    let a = a % p;
    if a == 0 {
        return Some(0);
    }
    if legendre(a, p) != 1 {
        return None;
    }
    if p % 4 == 3 {
        let r = powm(a, (p + 1) / 4, p);
        return Some(r.min(p - r));
    }
    let mut q = p - 1;
    let s = q.trailing_zeros();
    q >>= s;
    let mut z = 2u64;
    while legendre(z, p) != -1 {
        z += 1;
    }
    let mut m = s;
    let mut c = powm(z, q, p);
    let mut t = powm(a, q, p);
    let mut r = powm(a, q.div_ceil(2), p);
    while t != 1 {
        let mut i = 0u32;
        let mut tt = t;
        while tt != 1 {
            tt = mulm(tt, tt, p);
            i += 1;
        }
        let b = powm(c, 1u64 << (m - i - 1), p);
        m = i;
        c = mulm(b, b, p);
        t = mulm(t, c, p);
        r = mulm(r, b, p);
    }
    Some(r.min(p - r))
}

/// Fast Barrett reducer for primes `3 <= p < 2^32`.
#[derive(Clone, Copy, Debug)]
pub struct Barrett {
    pub p: u64,
    pub m: u64,
}

impl Barrett {
    pub fn new(p: u64) -> Self {
        assert!(
            (3..(1u64 << 32)).contains(&p),
            "Barrett requires 3 <= p < 2^32, got {p}"
        );
        Self {
            p,
            m: ((1u128 << 64) / (p as u128)) as u64,
        }
    }

    #[inline(always)]
    pub fn reduce(self, x: u64) -> u64 {
        let q = (((x as u128) * (self.m as u128)) >> 64) as u64;
        let r = x.wrapping_sub(q.wrapping_mul(self.p));
        if r >= self.p {
            r - self.p
        } else {
            r
        }
    }

    #[inline(always)]
    pub fn mul(self, a: u64, b: u64) -> u64 {
        self.reduce(a * b)
    }

    #[inline(always)]
    pub fn inv(self, a: u64) -> u64 {
        invm(a, self.p)
    }
}

/// Deterministic `SplitMix64` PRNG for reproducible Pure-IC experiments and unit tests.
#[derive(Clone, Debug)]
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Deterministic integer in `[lo, hi)` (`lo < hi`).
    #[inline]
    pub fn range(&mut self, lo: u64, hi: u64) -> u64 {
        assert!(lo < hi);
        lo + (self.next_u64() % (hi - lo))
    }

    /// Rejection-sampled uniform integer in `[0, bound)`.
    #[inline]
    pub fn uniform(&mut self, bound: u64) -> u64 {
        assert!(bound > 0);
        let threshold = bound.wrapping_neg() % bound;
        loop {
            let r = self.next_u64();
            if r >= threshold {
                return r % bound;
            }
        }
    }

    /// Rejection-sampled uniform integer in `[1, bound)`.
    #[inline]
    pub fn uniform_nonzero(&mut self, bound: u64) -> u64 {
        assert!(bound > 1);
        1 + self.uniform(bound - 1)
    }
}

/// Quadratic extension `F_{p^2} = F_p[i] / (i^2 + 1)` when `p == 3 (mod 4)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fp2 {
    pub u: u64,
    pub v: u64,
}

impl Fp2 {
    pub const ONE: Fp2 = Fp2 { u: 1, v: 0 };

    pub fn new(u: u64, v: u64, p: u64) -> Self {
        Self { u: u % p, v: v % p }
    }

    pub fn mul(self, rhs: Self, p: u64) -> Self {
        Self {
            u: subm(mulm(self.u, rhs.u, p), mulm(self.v, rhs.v, p), p),
            v: addm(mulm(self.u, rhs.v, p), mulm(self.v, rhs.u, p), p),
        }
    }

    pub fn sqr(self, p: u64) -> Self {
        self.mul(self, p)
    }

    pub fn norm(self, p: u64) -> u64 {
        addm(mulm(self.u, self.u, p), mulm(self.v, self.v, p), p)
    }

    pub fn trace_t2(self, p: u64) -> u64 {
        addm(self.u, self.u, p)
    }

    pub fn pow(mut self, mut e: u64, p: u64) -> Self {
        let mut r = Self::ONE;
        while e > 0 {
            if (e & 1) == 1 {
                r = r.mul(self, p);
            }
            self = self.sqr(p);
            e >>= 1;
        }
        r
    }
}

/// Hilbert-90 parameterization `(1 - g^2)/(1 + g^2) + (2g/(1 + g^2)) i` of `T_2(F_p)` (`p == 3 mod 4`).
pub fn hilbert90_t2(g: u64, p: u64) -> Option<Fp2> {
    if p % 4 != 3 {
        return None;
    }
    let g = g % p;
    let g2 = mulm(g, g, p);
    let den = addm(1, g2, p);
    if den == 0 {
        return None;
    }
    let inv_d = invm(den, p);
    let z = Fp2 {
        u: mulm(subm(1, g2, p), inv_d, p),
        v: mulm(addm(g, g, p), inv_d, p),
    };
    debug_assert_eq!(z.norm(p), 1);
    Some(z)
}

/// Deterministic primitive `2^s`-th root of unity in `T_2(F_p)` (`2^s | (p + 1)`).
pub fn t2_primitive_2pow_root(p: u64, s: usize) -> Result<Fp2, String> {
    if p % 4 != 3 || !(p + 1).is_multiple_of(1u64 << s) {
        return Err(format!("2^{s} does not divide p+1 for p={p}"));
    }
    let exp = (p + 1) >> s;
    let minus_one = Fp2::new(p - 1, 0, p);
    for g in 1..p {
        let Some(tau) = hilbert90_t2(g, p) else {
            continue;
        };
        let z = tau.pow(exp, p);
        let half = z.pow(1u64 << (s - 1), p);
        if half == minus_one {
            return Ok(z);
        }
    }
    Err(format!("failed to find primitive 2^{s} root in T_2(F_{p})"))
}

/// Deterministic primitive `2^s`-th root of unity in `F_p^*` (`2^s | (p - 1)`).
pub fn gm_primitive_2pow_root(p: u64, s: usize) -> Result<u64, String> {
    if !(p - 1).is_multiple_of(1u64 << s) {
        return Err(format!("2^{s} does not divide p-1 for p={p}"));
    }
    let exp = (p - 1) >> s;
    for h in 2..p {
        let z = powm(h, exp, p);
        if powm(z, 1u64 << (s - 1), p) == p - 1 {
            return Ok(z);
        }
    }
    Err(format!("failed to find primitive 2^{s} root in F_{p}^*"))
}

/// Univariate polynomial helpers and counted Cantor-Zassenhaus root finder over `F_p`.
#[derive(Clone, Debug)]
pub struct UPolyFp {
    pub p: u64,
    pub c: Vec<u64>,
}

impl UPolyFp {
    pub fn zero(p: u64) -> Self {
        Self { p, c: Vec::new() }
    }

    pub fn constant(p: u64, v: u64) -> Self {
        let mut f = Self { p, c: vec![v % p] };
        f.trim();
        f
    }

    pub fn x(p: u64) -> Self {
        Self { p, c: vec![0, 1] }
    }

    pub fn from_roots(roots: &[u64], p: u64) -> Self {
        let mut acc = Self::constant(p, 1);
        let mut dummy = 0u64;
        for &r in roots {
            let lin = Self {
                p,
                c: vec![negm(r, p), 1],
            };
            acc = acc.mul(&lin, &mut dummy);
        }
        acc
    }

    pub fn trim(&mut self) {
        while self.c.last() == Some(&0) {
            self.c.pop();
        }
    }

    pub fn deg(&self) -> isize {
        self.c.len() as isize - 1
    }

    pub fn eval(&self, x: u64) -> u64 {
        let mut acc = 0u64;
        for &ci in self.c.iter().rev() {
            acc = addm(mulm(acc, x, self.p), ci, self.p);
        }
        acc
    }

    pub fn sub(&self, o: &Self, ops: &mut u64) -> Self {
        let n = self.c.len().max(o.c.len());
        let mut c = vec![0u64; n];
        for (i, slot) in c.iter_mut().enumerate() {
            let a = self.c.get(i).copied().unwrap_or(0);
            let b = o.c.get(i).copied().unwrap_or(0);
            *ops += 1;
            *slot = subm(a, b, self.p);
        }
        let mut f = Self { p: self.p, c };
        f.trim();
        f
    }

    pub fn monic(&self, ops: &mut u64) -> Self {
        if self.c.is_empty() {
            return self.clone();
        }
        let lc = *self.c.last().unwrap();
        if lc == 1 {
            return self.clone();
        }
        *ops += 32;
        let inv = invm(lc, self.p);
        let c: Vec<u64> = self
            .c
            .iter()
            .map(|&v| {
                *ops += 1;
                mulm(v, inv, self.p)
            })
            .collect();
        let mut f = Self { p: self.p, c };
        f.trim();
        f
    }

    pub fn mul(&self, o: &Self, ops: &mut u64) -> Self {
        if self.c.is_empty() || o.c.is_empty() {
            return Self::zero(self.p);
        }
        let mut c = vec![0u64; self.c.len() + o.c.len() - 1];
        for (i, &a) in self.c.iter().enumerate() {
            if a == 0 {
                continue;
            }
            for (j, &b) in o.c.iter().enumerate() {
                if b != 0 {
                    *ops += 1;
                    c[i + j] = addm(c[i + j], mulm(a, b, self.p), self.p);
                }
            }
        }
        let mut f = Self { p: self.p, c };
        f.trim();
        f
    }

    pub fn div_rem(&self, d: &Self, ops: &mut u64) -> (Self, Self) {
        assert!(!d.c.is_empty(), "UPolyFp div by zero");
        let mut r = self.clone();
        r.trim();
        if r.c.len() < d.c.len() {
            return (Self::zero(self.p), r);
        }
        *ops += 32;
        let inv_lc = invm(*d.c.last().unwrap(), self.p);
        let d_deg = d.c.len() - 1;
        let mut q = vec![0u64; r.c.len() - d_deg];
        while r.c.len() >= d.c.len() && !r.c.is_empty() {
            let shift = r.c.len() - d.c.len();
            *ops += 1;
            let coef = mulm(*r.c.last().unwrap(), inv_lc, self.p);
            q[shift] = coef;
            for (i, &dc) in d.c.iter().enumerate() {
                if dc != 0 {
                    *ops += 1;
                    r.c[shift + i] = subm(r.c[shift + i], mulm(coef, dc, self.p), self.p);
                }
            }
            r.trim();
        }
        let mut qf = Self { p: self.p, c: q };
        qf.trim();
        (qf, r)
    }

    pub fn gcd(mut a: Self, mut b: Self, ops: &mut u64) -> Self {
        a.trim();
        b.trim();
        while !b.c.is_empty() {
            let (_, r) = a.div_rem(&b, ops);
            a = b;
            b = r;
        }
        a.monic(ops)
    }

    pub fn pow_mod(&self, mut e: u64, m: &Self, ops: &mut u64) -> Self {
        let mut res = Self::constant(self.p, 1);
        let (_, mut base) = self.div_rem(m, ops);
        while e > 0 {
            if (e & 1) == 1 {
                let prod = res.mul(&base, ops);
                let (_, r) = prod.div_rem(m, ops);
                res = r;
            }
            e >>= 1;
            if e > 0 {
                let b2 = base.mul(&base, ops);
                let (_, r2) = b2.div_rem(m, ops);
                base = r2;
            }
        }
        res
    }

    /// Cantor-Zassenhaus distinct `F_p` root extraction with field-operation accounting.
    pub fn roots_fp_counted(&self, ops: &mut u64) -> Vec<u64> {
        let p = self.p;
        let mut f = self.monic(ops);
        if f.c.len() <= 1 {
            return Vec::new();
        }
        let mut roots = Vec::new();
        if f.c[0] == 0 {
            roots.push(0);
            while !f.c.is_empty() && f.c[0] == 0 {
                f.c.remove(0);
            }
        }
        if f.c.len() <= 1 {
            return roots;
        }
        if f.c.len() == 2 {
            roots.push(negm(f.c[0], p));
            roots.sort_unstable();
            roots.dedup();
            return roots;
        }
        if f.c.len() == 3 {
            // Monic quadratic X^2 + b X + c == 0 (mod p)
            let b = f.c[1];
            let c = f.c[0];
            *ops += 4;
            let disc = subm(mulm(b, b, p), mulm(4 % p, c, p), p);
            if let Some(sd) = sqrtm(disc, p) {
                let inv2 = (p + 1) >> 1;
                let neg_b = negm(b, p);
                roots.push(mulm(addm(neg_b, sd, p), inv2, p));
                if sd != 0 {
                    roots.push(mulm(subm(neg_b, sd, p), inv2, p));
                }
            }
            roots.sort_unstable();
            roots.dedup();
            return roots;
        }
        let x = Self::x(p);
        let xp = x.pow_mod(p, &f, ops);
        let g = Self::gcd(f, xp.sub(&x, ops), ops);
        let mut rng = SplitMix64::new(0xCA57_0A22_5E44_BEEF ^ p);
        fn split(poly: UPolyFp, roots: &mut Vec<u64>, rng: &mut SplitMix64, ops: &mut u64) {
            let d = poly.deg();
            if d <= 0 {
                return;
            }
            if d == 1 {
                *ops += 32;
                let r = mulm(negm(poly.c[0], poly.p), invm(poly.c[1], poly.p), poly.p);
                roots.push(r);
                return;
            }
            let p = poly.p;
            loop {
                let a = rng.range(0, p);
                let lin = UPolyFp { p, c: vec![a, 1] };
                let h = lin
                    .pow_mod((p - 1) / 2, &poly, ops)
                    .sub(&UPolyFp::constant(p, 1), ops);
                let factor = UPolyFp::gcd(poly.clone(), h, ops);
                if factor.deg() > 0 && factor.deg() < d {
                    let (other, _) = poly.div_rem(&factor, ops);
                    let other_m = other.monic(ops);
                    split(factor, roots, rng, ops);
                    split(other_m, roots, rng, ops);
                    return;
                }
            }
        }
        split(g, &mut roots, &mut rng, ops);
        roots.sort_unstable();
        roots.dedup();
        roots
    }
}

/// Simultaneous Montgomery batch inversion modulo prime `p`: writes `out[i] = vals[i]^{-1} mod p`
/// (and `0` wherever `vals[i] % p == 0`), using at most **1** modular inversion and `3(k - 1)`
/// multiplications across all non-zero entries.
pub fn montgomery_batch_inv_u64(
    vals: &[u64],
    out: &mut [u64],
    p: u64,
    pref_scratch: &mut Vec<u64>,
) {
    assert_eq!(vals.len(), out.len());
    let k = vals.len();
    if k == 0 {
        return;
    }
    if pref_scratch.len() < k {
        pref_scratch.resize(k, 0);
    }
    if p < (1u64 << 32) {
        let fp = Barrett::new(p);
        let mut running = 1u64;
        let mut any_nz = false;
        for i in 0..k {
            let v = vals[i] % p;
            pref_scratch[i] = running;
            if v != 0 {
                running = fp.mul(running, v);
                any_nz = true;
            }
        }
        if !any_nz {
            out.fill(0);
            return;
        }
        let mut inv_acc = invm(running, p);
        for i in (0..k).rev() {
            let v = vals[i] % p;
            if v == 0 {
                out[i] = 0;
            } else {
                out[i] = fp.mul(inv_acc, pref_scratch[i]);
                inv_acc = fp.mul(inv_acc, v);
            }
        }
    } else {
        let mut running = 1u64;
        let mut any_nz = false;
        for i in 0..k {
            let v = vals[i] % p;
            pref_scratch[i] = running;
            if v != 0 {
                running = mulm(running, v, p);
                any_nz = true;
            }
        }
        if !any_nz {
            out.fill(0);
            return;
        }
        let mut inv_acc = invm(running, p);
        for i in (0..k).rev() {
            let v = vals[i] % p;
            if v == 0 {
                out[i] = 0;
            } else {
                out[i] = mulm(inv_acc, pref_scratch[i], p);
                inv_acc = mulm(inv_acc, v, p);
            }
        }
    }
}

// ── 256-Bit NIST P-256 (`secp256r1`) Field & Programmatic Ordinary Guard ──

pub const P256_LIMBS: [u64; 4] = [
    0xFFFF_FFFF_FFFF_FFFF,
    0x0000_0000_FFFF_FFFF,
    0x0000_0000_0000_0000,
    0xFFFF_FFFF_0000_0001,
];

pub const B256_LIMBS: [u64; 4] = [
    0x3BCE_3C3E_27D2_604B,
    0x651D_06B0_CC53_B0F6,
    0xB3EB_BD55_7698_86BC,
    0x5AC6_35D8_AA3A_93E7,
];

pub const R256_LIMBS: [u64; 4] = [
    0xF3B9_CAC2_FC63_2551,
    0xBCE6_FAAD_A717_9E84,
    0xFFFF_FFFF_FFFF_FFFF,
    0xFFFF_FFFF_0000_0000,
];

pub const GX256_LIMBS: [u64; 4] = [
    0xF4A1_3945_D898_C296,
    0x7703_7D81_2DEB_33A0,
    0xF8BC_E6E5_63A4_40F2,
    0x6B17_D1F2_E12C_4247,
];

pub const GY256_LIMBS: [u64; 4] = [
    0xCBB6_4068_37BF_51F5,
    0x2BCE_3357_6B31_5ECE,
    0x8EE7_EB4A_7C0F_9E16,
    0x4FE3_42E2_FE1A_7F9B,
];

/// Little-endian 256-bit unsigned integer (`[u64; 4]`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct U256(pub [u64; 4]);

impl PartialOrd for U256 {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for U256 {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        for i in (0..4).rev() {
            match self.0[i].cmp(&other.0[i]) {
                Ordering::Equal => {}
                ord => return ord,
            }
        }
        Ordering::Equal
    }
}

impl U256 {
    pub const ZERO: U256 = U256([0, 0, 0, 0]);
    pub const ONE: U256 = U256([1, 0, 0, 0]);
    pub const P: U256 = U256(P256_LIMBS);
    pub const R: U256 = U256(R256_LIMBS);

    #[inline]
    pub const fn from_u64(v: u64) -> Self {
        Self([v, 0, 0, 0])
    }

    #[inline]
    pub fn is_zero(self) -> bool {
        (self.0[0] | self.0[1] | self.0[2] | self.0[3]) == 0
    }

    #[inline]
    pub fn bit(self, idx: usize) -> bool {
        if idx >= 256 {
            false
        } else {
            ((self.0[idx >> 6] >> (idx & 63)) & 1) == 1
        }
    }

    pub fn add_raw(self, rhs: Self) -> (Self, u64) {
        let mut out = [0u64; 4];
        let mut carry = 0u128;
        for i in 0..4 {
            let s = (self.0[i] as u128) + (rhs.0[i] as u128) + carry;
            out[i] = s as u64;
            carry = s >> 64;
        }
        (Self(out), carry as u64)
    }

    pub fn sub_raw(self, rhs: Self) -> (Self, u64) {
        let mut out = [0u64; 4];
        let mut borrow = 0i128;
        for i in 0..4 {
            let d = (self.0[i] as i128) - (rhs.0[i] as i128) - borrow;
            if d < 0 {
                out[i] = (d + (1i128 << 64)) as u64;
                borrow = 1;
            } else {
                out[i] = d as u64;
                borrow = 0;
            }
        }
        (Self(out), borrow as u64)
    }

    /// Computes `(self * rhs) mod m` via bit-by-bit shift-add reduction for arbitrary 256-bit `m`.
    pub fn mul_mod(self, rhs: Self, m: Self) -> Self {
        let mut a = self;
        while a >= m {
            a = a.sub_raw(m).0;
        }
        let mut acc = Self::ZERO;
        for b in (0..256).rev() {
            let (dbl, c1) = acc.add_raw(acc);
            acc = if c1 != 0 || dbl >= m {
                dbl.sub_raw(m).0
            } else {
                dbl
            };
            if rhs.bit(b) {
                let (s, c2) = acc.add_raw(a);
                acc = if c2 != 0 || s >= m { s.sub_raw(m).0 } else { s };
            }
        }
        acc
    }

    pub fn to_hex(self) -> String {
        format!(
            "0x{:016x}{:016x}{:016x}{:016x}",
            self.0[3], self.0[2], self.0[1], self.0[0]
        )
    }
}

/// Prime-field element of `F_{p_256}` (`p_256 = 2^256 - 2^224 + 2^192 + 2^96 - 1`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Fp256(pub U256);

fn reduce_512_p256(prod: &[u64; 8]) -> Fp256 {
    let mut c = [0i128; 16];
    for i in 0..8 {
        c[2 * i] = (prod[i] as u32) as i128;
        c[2 * i + 1] = (prod[i] >> 32) as i128;
    }
    let mut w = [0i128; 8];
    w[0] = c[0] + c[8] + c[9] - c[11] - c[12] - c[13] - c[14];
    w[1] = c[1] + c[9] + c[10] - c[12] - c[13] - c[14] - c[15];
    w[2] = c[2] + c[10] + c[11] - c[13] - c[14] - c[15];
    w[3] = c[3] + 2 * c[11] + 2 * c[12] + c[13] - c[15] - c[8] - c[9];
    w[4] = c[4] + 2 * c[12] + 2 * c[13] + c[14] - c[9] - c[10];
    w[5] = c[5] + 2 * c[13] + 2 * c[14] + c[15] - c[10] - c[11];
    w[6] = c[6] + 3 * c[14] + 2 * c[15] + c[13] - c[8] - c[9];
    w[7] = c[7] + 3 * c[15] + c[8] - c[10] - c[11] - c[12] - c[13];

    let mut carry: i128 = 0;
    for slot in &mut w {
        let v = *slot + carry;
        *slot = v & 0xFFFF_FFFF;
        carry = v >> 32;
    }
    while carry != 0 {
        w[0] += carry;
        w[3] -= carry;
        w[6] -= carry;
        w[7] += carry;
        carry = 0;
        for slot in &mut w {
            let v = *slot + carry;
            *slot = v & 0xFFFF_FFFF;
            carry = v >> 32;
        }
    }
    let mut u = U256([
        (w[0] as u64) | ((w[1] as u64) << 32),
        (w[2] as u64) | ((w[3] as u64) << 32),
        (w[4] as u64) | ((w[5] as u64) << 32),
        (w[6] as u64) | ((w[7] as u64) << 32),
    ]);
    while u >= U256::P {
        u = u.sub_raw(U256::P).0;
    }
    Fp256(u)
}

#[allow(clippy::should_implement_trait)]
impl Fp256 {
    pub const ZERO: Fp256 = Fp256(U256::ZERO);
    pub const ONE: Fp256 = Fp256(U256::ONE);

    #[inline]
    pub const fn from_u64(v: u64) -> Self {
        Self(U256::from_u64(v))
    }

    #[inline]
    pub fn is_zero(self) -> bool {
        self.0.is_zero()
    }

    #[inline]
    pub fn add(self, rhs: Self) -> Self {
        let (s, c) = self.0.add_raw(rhs.0);
        if c != 0 || s >= U256::P {
            Self(s.sub_raw(U256::P).0)
        } else {
            Self(s)
        }
    }

    #[inline]
    pub fn sub(self, rhs: Self) -> Self {
        if self.0 >= rhs.0 {
            Self(self.0.sub_raw(rhs.0).0)
        } else {
            let (d, _) = self.0.add_raw(U256::P);
            Self(d.sub_raw(rhs.0).0)
        }
    }

    #[inline]
    pub fn neg(self) -> Self {
        if self.is_zero() {
            Self::ZERO
        } else {
            Self(U256::P.sub_raw(self.0).0)
        }
    }

    #[inline]
    pub fn mul(self, rhs: Self) -> Self {
        let mut prod = [0u64; 8];
        for i in 0..4 {
            let mut carry = 0u128;
            let xi = self.0 .0[i] as u128;
            for j in 0..4 {
                let t = (prod[i + j] as u128) + xi * (rhs.0 .0[j] as u128) + carry;
                prod[i + j] = t as u64;
                carry = t >> 64;
            }
            prod[i + 4] = carry as u64;
        }
        reduce_512_p256(&prod)
    }

    #[inline]
    pub fn sqr(self) -> Self {
        self.mul(self)
    }

    pub fn pow_u256(mut self, exp: U256) -> Self {
        let mut r = Self::ONE;
        for b in 0..256 {
            if exp.bit(b) {
                r = r.mul(self);
            }
            if b < 255 {
                self = self.sqr();
            }
        }
        r
    }

    pub fn inv(self) -> Self {
        assert!(!self.is_zero(), "Fp256::inv(0)");
        let p_minus_2 = U256::P.sub_raw(U256::from_u64(2)).0;
        self.pow_u256(p_minus_2)
    }

    pub fn sqrt(self) -> Option<Self> {
        if self.is_zero() {
            return Some(Self::ZERO);
        }
        let exp = U256([
            0x0000_0000_0000_0000,
            0x0000_0000_4000_0000,
            0x4000_0000_0000_0000,
            0x3FFF_FFFF_C000_0000,
        ]);
        let r = self.pow_u256(exp);
        if r.sqr() == self {
            let rn = r.neg();
            Some(if r.0 <= rn.0 { r } else { rn })
        } else {
            None
        }
    }
}
