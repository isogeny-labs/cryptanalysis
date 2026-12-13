//! Fast hyperelliptic Jacobian arithmetic and smoothness tests over small
//! binary fields `F_{2^k}`, `1 ≤ k ≤ 8`, for the index-calculus walk.
//!
//! The generic engine ([`super::cantor`]) stores every coefficient as a
//! 256-bit [`Fe`] and dispatches each field operation on the field kind;
//! that is the reference path. Here a coefficient is one byte, a
//! polynomial a fixed zero-padded byte array, and every polynomial
//! operation is built from one kernel, `dst[off..] ^= c · src` (an
//! "axpy" over `F_{2^k}`): with AVX2 it multiplies 32 coefficients by
//! `c` with two `pshufb` table lookups (`c·b = c·(b & 15) + c·(b & 0xf0)`,
//! both halves linear in `b`), otherwise one 256-byte table row per `c`.
//!
//! Group law: Cantor composition (Koblitz's form, characteristic 2) and the
//! continued-fraction reduction (Tenner's form): with
//! `u₁ = (f + hv₀ + v₀²)/u₀`, `h + vᵢ₋₁ = qᵢuᵢ + vᵢ`, the next denominator
//! is `uᵢ₊₁ = uᵢ₋₁ + qᵢ(vᵢ + vᵢ₋₁)`, which replaces the division of a
//! degree-`4g` polynomial at every step by products with the short
//! quotients `qᵢ`. The `u`'s are kept exact (not monic) inside the loop so
//! the identity `uᵢ₊₁uᵢ = f + hvᵢ + vᵢ²` holds; the result is made monic at
//! the end. Reduced divisors are canonical, so results are bit-identical
//! to the generic engine (the tests check that on random curves).
//!
//! Smoothness of a monic `u` (`deg u = d`) over places of degree `≤ B`:
//! `X₁ = x^q mod u` by `k` squarings, `Xᵢ₊₁ = Xᵢ^q`, and
//! `P = ∏_{B/2 < i ≤ B} (Xᵢ + x) mod u`. Every monic irreducible of degree
//! `e ≤ B` divides `x^{q^i} − x` for some `i` in `(B/2, B]`, so a squarefree
//! `u` is `B`-smooth iff `P ≡ 0 (mod u)`. A `u` with `P ≢ 0` that is not
//! squarefree is left to the exact (generic) test.
//!
//! Characteristic 2 only: `y² + h(x)y = f(x)`, `f` monic of degree
//! `2g + 1`, `h ≠ 0`, genus `g ≤ 63`.

use super::cantor::{Divisor, HyperellipticCurve};
use super::fp::{Fe, Fp};
use super::poly::Poly;

/// Coefficient capacity of a polynomial; the last 32 bytes (`SLACK`) stay zero
/// so the vector kernel may run over whole 32-byte blocks.
pub const CAP: usize = 320;
const SLACK: usize = 32;
/// Largest genus the fixed capacity holds (`v²` has degree `≤ 4g − 2`).
pub const MAX_GENUS: usize = 63;

/// `F_{2^k}`, `1 ≤ k ≤ 8`, elements as bytes in the polynomial basis of the
/// generic field (same modulus, so bytes and [`Fe`] values agree).
#[derive(Clone)]
pub struct Gf {
    pub k: u32,
    /// Product table, `mul[(a << 8) | b]`.
    mul: Vec<u8>,
    inv: [u8; 256],
    sq: [u8; 256],
    /// `lo[c][j] = c·j`, `hi[c][j] = c·(j << 4)`, `j < 16`.
    #[cfg_attr(not(target_arch = "x86_64"), allow(dead_code))]
    lo: Vec<[u8; 16]>,
    #[cfg_attr(not(target_arch = "x86_64"), allow(dead_code))]
    hi: Vec<[u8; 16]>,
    simd: bool,
}

fn clmul_reduce(a: u32, b: u32, k: u32, modulus: u32) -> u32 {
    let mut r = 0u32;
    for i in 0..k {
        if (b >> i) & 1 == 1 {
            r ^= a << i;
        }
    }
    for i in (k..2 * k).rev() {
        if (r >> i) & 1 == 1 {
            r ^= modulus << (i - k);
        }
    }
    r
}

impl Gf {
    /// The field of a generic [`Fp`] of characteristic 2 and degree `≤ 8`.
    pub fn from_field(field: &Fp) -> Option<Gf> {
        if !field.char_two() {
            return None;
        }
        let k = field.degree();
        if !(1..=8).contains(&k) {
            return None;
        }
        // Monic modulus bits, t^k included (F_2: t, i.e. reduce nothing).
        let modulus: u32 = if k == 1 {
            0b10
        } else {
            field
                .modulus_coeffs()
                .iter()
                .enumerate()
                .map(|(i, &c)| ((c & 1) as u32) << i)
                .fold(0, |a, b| a | b)
        };
        let q = 1usize << k;
        let mut mul = vec![0u8; 1 << 16];
        for a in 0..q {
            for b in 0..q {
                mul[(a << 8) | b] = clmul_reduce(a as u32, b as u32, k, modulus) as u8;
            }
        }
        let mut inv = [0u8; 256];
        let mut sq = [0u8; 256];
        for a in 1..q {
            sq[a] = mul[(a << 8) | a];
            for b in 1..q {
                if mul[(a << 8) | b] == 1 {
                    inv[a] = b as u8;
                }
            }
        }
        let mut lo = vec![[0u8; 16]; 256];
        let mut hi = vec![[0u8; 16]; 256];
        for c in 0..q {
            for j in 0..16 {
                if j < q {
                    lo[c][j] = mul[(c << 8) | j];
                }
                if (j << 4) < q {
                    hi[c][j] = mul[(c << 8) | (j << 4)];
                }
            }
        }
        #[cfg(target_arch = "x86_64")]
        let simd = std::is_x86_feature_detected!("avx2")
            && std::env::var_os("HG_BINFAST_SCALAR").is_none();
        #[cfg(not(target_arch = "x86_64"))]
        let simd = false;
        Some(Gf {
            k,
            mul,
            inv,
            sq,
            lo,
            hi,
            simd,
        })
    }

    #[inline(always)]
    pub fn fmul(&self, a: u8, b: u8) -> u8 {
        self.mul[((a as usize) << 8) | b as usize]
    }

    #[inline(always)]
    pub fn finv(&self, a: u8) -> u8 {
        self.inv[a as usize]
    }

    /// Whether the vector kernel is in use.
    pub fn uses_simd(&self) -> bool {
        self.simd
    }

    /// `dst[off + i] ^= c · src[i]` for `i < n`; may touch (with zeros)
    /// up to the next multiple of 32 past `n`.
    #[inline]
    fn axpy(&self, dst: &mut [u8; CAP], off: usize, c: u8, src: &[u8; CAP], n: usize) {
        if c == 0 || n == 0 {
            return;
        }
        debug_assert!(off + n.div_ceil(32) * 32 <= CAP);
        #[cfg(target_arch = "x86_64")]
        {
            if self.simd {
                // SAFETY: AVX2 was detected; off + round32(n) <= CAP and
                // both arrays hold CAP bytes.
                unsafe {
                    axpy_avx2(
                        dst.as_mut_ptr().add(off),
                        src.as_ptr(),
                        n,
                        &self.lo[c as usize],
                        &self.hi[c as usize],
                        c == 1,
                    );
                }
                return;
            }
        }
        if c == 1 {
            for i in 0..n {
                dst[off + i] ^= src[i];
            }
            return;
        }
        let row = &self.mul[(c as usize) << 8..((c as usize) << 8) + 256];
        for i in 0..n {
            dst[off + i] ^= row[src[i] as usize];
        }
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn axpy_avx2(
    dst: *mut u8,
    src: *const u8,
    n: usize,
    lo: &[u8; 16],
    hi: &[u8; 16],
    one: bool,
) {
    use std::arch::x86_64::*;
    let blocks = n.div_ceil(32);
    if one {
        for b in 0..blocks {
            let s = _mm256_loadu_si256(src.add(32 * b) as *const __m256i);
            let d = _mm256_loadu_si256(dst.add(32 * b) as *const __m256i);
            _mm256_storeu_si256(dst.add(32 * b) as *mut __m256i, _mm256_xor_si256(d, s));
        }
        return;
    }
    let tlo = _mm256_broadcastsi128_si256(_mm_loadu_si128(lo.as_ptr() as *const __m128i));
    let thi = _mm256_broadcastsi128_si256(_mm_loadu_si128(hi.as_ptr() as *const __m128i));
    let mask = _mm256_set1_epi8(0x0f);
    for b in 0..blocks {
        let s = _mm256_loadu_si256(src.add(32 * b) as *const __m256i);
        let l = _mm256_and_si256(s, mask);
        let h = _mm256_and_si256(_mm256_srli_epi16(s, 4), mask);
        let p = _mm256_xor_si256(_mm256_shuffle_epi8(tlo, l), _mm256_shuffle_epi8(thi, h));
        let d = _mm256_loadu_si256(dst.add(32 * b) as *const __m256i);
        _mm256_storeu_si256(dst.add(32 * b) as *mut __m256i, _mm256_xor_si256(d, p));
    }
}

/// A polynomial over `F_{2^k}`: `n` coefficients (no trailing zero; `n = 0`
/// is the zero polynomial), every byte at index `≥ n` zero.
#[derive(Clone, Copy)]
pub struct BP {
    pub n: usize,
    pub c: [u8; CAP],
}

impl BP {
    pub const ZERO: BP = BP { n: 0, c: [0; CAP] };

    pub fn one() -> BP {
        let mut p = BP::ZERO;
        p.c[0] = 1;
        p.n = 1;
        p
    }

    pub fn x() -> BP {
        let mut p = BP::ZERO;
        p.c[1] = 1;
        p.n = 2;
        p
    }

    /// Degree, `-1` for zero.
    #[inline]
    pub fn deg(&self) -> isize {
        self.n as isize - 1
    }

    #[inline]
    pub fn is_zero(&self) -> bool {
        self.n == 0
    }

    #[inline]
    pub fn is_one(&self) -> bool {
        self.n == 1 && self.c[0] == 1
    }

    #[inline]
    fn trim(&mut self) {
        while self.n > 0 && self.c[self.n - 1] == 0 {
            self.n -= 1;
        }
    }

    #[inline]
    pub fn lead(&self) -> u8 {
        if self.n == 0 {
            0
        } else {
            self.c[self.n - 1]
        }
    }

    pub fn from_bytes(v: &[u8]) -> BP {
        assert!(
            v.len() <= CAP - SLACK,
            "polynomial too long for the fast engine"
        );
        let mut p = BP::ZERO;
        p.c[..v.len()].copy_from_slice(v);
        p.n = v.len();
        p.trim();
        p
    }

    pub fn coeffs(&self) -> &[u8] {
        &self.c[..self.n]
    }

    /// Generic polynomial to bytes (each coefficient below 256).
    pub fn from_poly(p: &Poly) -> BP {
        let v: Vec<u8> = p.c.iter().map(|c| c.lo() as u8).collect();
        BP::from_bytes(&v)
    }

    pub fn to_poly(&self, field: &Fp) -> Poly {
        Poly::from_fe(
            self.coeffs()
                .iter()
                .map(|&c| Fe::from_u64(c as u64))
                .collect(),
            field,
        )
    }
}

impl PartialEq for BP {
    fn eq(&self, o: &BP) -> bool {
        self.n == o.n && self.c[..self.n] == o.c[..o.n]
    }
}
impl Eq for BP {}

impl std::fmt::Debug for BP {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "BP{:?}", self.coeffs())
    }
}

// ── polynomial arithmetic ───────────────────────────────────────────────

impl Gf {
    pub fn add(&self, a: &BP, b: &BP) -> BP {
        let mut r = *a;
        self.axpy(&mut r.c, 0, 1, &b.c, b.n);
        r.n = a.n.max(b.n);
        r.trim();
        r
    }

    fn add_assign(&self, a: &mut BP, b: &BP) {
        self.axpy(&mut a.c, 0, 1, &b.c, b.n);
        a.n = a.n.max(b.n);
        a.trim();
    }

    pub fn mul(&self, a: &BP, b: &BP) -> BP {
        if a.n == 0 || b.n == 0 {
            return BP::ZERO;
        }
        let (s, l) = if a.n <= b.n { (a, b) } else { (b, a) };
        assert!(
            s.n + l.n <= CAP - SLACK,
            "product too long for the fast engine"
        );
        let mut r = BP::ZERO;
        for i in 0..s.n {
            self.axpy(&mut r.c, i, s.c[i], &l.c, l.n);
        }
        r.n = s.n + l.n - 1;
        r.trim();
        r
    }

    pub fn scale(&self, a: &BP, c: u8) -> BP {
        let mut r = BP::ZERO;
        self.axpy(&mut r.c, 0, c, &a.c, a.n);
        r.n = if c == 0 { 0 } else { a.n };
        r
    }

    pub fn monic(&self, a: &BP) -> BP {
        let l = a.lead();
        if l <= 1 {
            return *a;
        }
        self.scale(a, self.finv(l))
    }

    /// Squaring is additive in characteristic 2: `Σ cᵢ² x^{2i}`.
    pub fn sqr(&self, a: &BP) -> BP {
        if a.n == 0 {
            return BP::ZERO;
        }
        assert!(
            2 * a.n <= CAP - SLACK,
            "square too long for the fast engine"
        );
        let mut r = BP::ZERO;
        for i in 0..a.n {
            r.c[2 * i] = self.sq[a.c[i] as usize];
        }
        r.n = 2 * a.n - 1;
        r
    }

    /// Reduce `a` modulo `m ≠ 0` in place; the quotient into `q` when given.
    fn rem_in_place(&self, a: &mut BP, m: &BP, mut q: Option<&mut BP>) {
        debug_assert!(m.n > 0);
        let dm = m.n - 1;
        if let Some(q) = q.as_deref_mut() {
            q.c[..q.n].fill(0);
            q.n = 0;
        }
        if a.n <= dm {
            return;
        }
        let li = self.finv(m.lead());
        let monic = m.lead() == 1;
        let top = a.n;
        for i in (dm..top).rev() {
            let mut t = a.c[i];
            if t == 0 {
                continue;
            }
            if !monic {
                t = self.fmul(t, li);
            }
            self.axpy(&mut a.c, i - dm, t, &m.c, m.n);
            if let Some(q) = q.as_deref_mut() {
                q.c[i - dm] = t;
            }
        }
        if let Some(q) = q {
            q.n = top - dm;
            q.trim();
        }
        a.n = dm.min(a.n);
        a.trim();
    }

    pub fn rem(&self, a: &BP, m: &BP) -> BP {
        let mut r = *a;
        self.rem_in_place(&mut r, m, None);
        r
    }

    pub fn divrem(&self, a: &BP, m: &BP) -> (BP, BP) {
        let mut r = *a;
        let mut q = BP::ZERO;
        self.rem_in_place(&mut r, m, Some(&mut q));
        (q, r)
    }

    pub fn mulmod(&self, a: &BP, b: &BP, m: &BP) -> BP {
        let mut r = self.mul(a, b);
        self.rem_in_place(&mut r, m, None);
        r
    }

    pub fn sqrmod(&self, a: &BP, m: &BP) -> BP {
        let mut r = self.sqr(a);
        self.rem_in_place(&mut r, m, None);
        r
    }

    /// `r0 ← r0 mod r1` and `s0 ← s0 + q·s1` for the quotient `q`, fused
    /// (no quotient buffer).
    #[inline]
    fn euclid_step(&self, r0: &mut BP, r1: &BP, s0: Option<(&mut BP, &BP)>) {
        let dm = r1.n - 1;
        if r0.n <= dm {
            return;
        }
        let li = self.finv(r1.lead());
        let monic = r1.lead() == 1;
        let top = r0.n;
        match s0 {
            Some((s0, s1)) => {
                for i in (dm..top).rev() {
                    let mut t = r0.c[i];
                    if t == 0 {
                        continue;
                    }
                    if !monic {
                        t = self.fmul(t, li);
                    }
                    self.axpy(&mut r0.c, i - dm, t, &r1.c, r1.n);
                    if s1.n > 0 {
                        self.axpy(&mut s0.c, i - dm, t, &s1.c, s1.n);
                        s0.n = s0.n.max(i - dm + s1.n);
                    }
                }
                s0.trim();
            }
            None => {
                for i in (dm..top).rev() {
                    let mut t = r0.c[i];
                    if t == 0 {
                        continue;
                    }
                    if !monic {
                        t = self.fmul(t, li);
                    }
                    self.axpy(&mut r0.c, i - dm, t, &r1.c, r1.n);
                }
            }
        }
        r0.n = dm;
        r0.trim();
    }

    /// `(d, s)` with `d = gcd(a, b)` monic and `s·a ≡ d (mod b)`.
    pub fn xgcd_left(&self, a: &BP, b: &BP) -> (BP, BP) {
        let (mut ra, mut rb) = (*a, *b);
        let (mut sa, mut sb) = (BP::one(), BP::ZERO);
        let (mut r0, mut r1) = (&mut ra, &mut rb);
        let (mut s0, mut s1) = (&mut sa, &mut sb);
        while !r1.is_zero() {
            self.euclid_step(r0, r1, Some((s0, s1)));
            std::mem::swap(&mut r0, &mut r1);
            std::mem::swap(&mut s0, &mut s1);
        }
        let l = r0.lead();
        if l > 1 {
            let li = self.finv(l);
            (self.scale(r0, li), self.scale(s0, li))
        } else {
            (*r0, *s0)
        }
    }

    pub fn gcd(&self, a: &BP, b: &BP) -> BP {
        let (mut ra, mut rb) = (*a, *b);
        let (mut r0, mut r1) = (&mut ra, &mut rb);
        while !r1.is_zero() {
            self.euclid_step(r0, r1, None);
            std::mem::swap(&mut r0, &mut r1);
        }
        self.monic(r0)
    }

    /// Exact quotient `a / b` (debug-checked).
    fn div_exact(&self, a: &BP, b: &BP) -> BP {
        let (q, r) = self.divrem(a, b);
        debug_assert!(r.is_zero(), "inexact division in the fast engine");
        q
    }

    /// Formal derivative (characteristic 2: the odd-degree terms drop by one).
    pub fn derivative(&self, a: &BP) -> BP {
        let mut r = BP::ZERO;
        let mut i = 1;
        while i < a.n {
            r.c[i - 1] = a.c[i];
            i += 2;
        }
        r.n = a.n.saturating_sub(1);
        r.trim();
        r
    }
}

// ── the Jacobian ────────────────────────────────────────────────────────

/// A reduced divisor `(u, v)`, `u` monic, `deg v < deg u ≤ g`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BD {
    pub u: BP,
    pub v: BP,
}

impl BD {
    pub fn identity() -> BD {
        BD {
            u: BP::one(),
            v: BP::ZERO,
        }
    }

    pub fn is_identity(&self) -> bool {
        self.u.is_one()
    }

    /// A 64-bit hash of `(u, v)` (FNV-style over the bytes).
    pub fn hash64(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64 ^ (self.u.n as u64) << 32 ^ self.v.n as u64;
        for &b in self.u.coeffs().iter().chain(self.v.coeffs()) {
            h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
        h ^ (h >> 29)
    }
}

/// `y² + h(x) y = f(x)` over `F_{2^k}` in the fast representation.
#[derive(Clone)]
pub struct BinCurve {
    pub gf: Gf,
    pub g: usize,
    pub f: BP,
    pub h: BP,
    field: Fp,
}

impl BinCurve {
    /// The fast form of a generic curve, when it qualifies.
    pub fn from_curve(c: &HyperellipticCurve) -> Option<BinCurve> {
        let gf = Gf::from_field(&c.field)?;
        let g = c.genus as usize;
        if g == 0 || g > MAX_GENUS || c.h.is_zero() {
            return None;
        }
        Some(BinCurve {
            gf,
            g,
            f: BP::from_poly(&c.f),
            h: BP::from_poly(&c.h),
            field: c.field,
        })
    }

    pub fn field(&self) -> &Fp {
        &self.field
    }

    pub fn from_divisor(&self, d: &Divisor) -> BD {
        BD {
            u: BP::from_poly(&d.u),
            v: BP::from_poly(&d.v),
        }
    }

    pub fn to_divisor(&self, d: &BD) -> Divisor {
        Divisor {
            u: d.u.to_poly(&self.field),
            v: d.v.to_poly(&self.field),
        }
    }

    pub fn neg(&self, a: &BD) -> BD {
        // (u, h + v mod u) in characteristic 2.
        let v = self.gf.rem(&self.gf.add(&a.v, &self.h), &a.u);
        BD { u: a.u, v }
    }

    /// Cantor composition and reduction.
    pub fn add(&self, a: &BD, b: &BD) -> BD {
        if a.is_identity() {
            return *b;
        }
        if b.is_identity() {
            return *a;
        }
        let k = &self.gf;
        let (d1, e1) = k.xgcd_left(&a.u, &b.u);
        if d1.is_one() {
            // u = u₁u₂, v = v₁ + u₁·(e₁(v₂ − v₁) mod u₂).
            let diff = k.add(&b.v, &a.v);
            let t = k.mulmod(&e1, &diff, &b.u);
            let u = k.mul(&a.u, &b.u);
            let v = k.add(&a.v, &k.mul(&a.u, &t));
            return self.reduce(u, v);
        }
        // General case: d₁ = e₁u₁ + e₂u₂, d = gcd(d₁, v₁ + v₂ + h) = c₁d₁ + c₂(…).
        let e2 = k.div_exact(&k.add(&d1, &k.mul(&e1, &a.u)), &b.u);
        let vsum = k.add(&k.add(&a.v, &b.v), &self.h);
        let (d, c1) = k.xgcd_left(&d1, &vsum);
        // c₂ = (d − c₁d₁)/vsum (vsum ≠ 0 unless d = d₁).
        let c2 = if vsum.is_zero() {
            BP::ZERO
        } else {
            k.div_exact(&k.add(&d, &k.mul(&c1, &d1)), &vsum)
        };
        let s1 = k.mul(&c1, &e1);
        let s2 = k.mul(&c1, &e2);
        let dd = k.sqr(&d);
        let u = k.div_exact(&k.mul(&a.u, &b.u), &dd);
        let t1 = k.mul(&k.mul(&s1, &a.u), &b.v);
        let t2 = k.mul(&k.mul(&s2, &b.u), &a.v);
        let t3 = k.mul(&c2, &k.add(&k.mul(&a.v, &b.v), &self.f));
        let num = k.add(&k.add(&t1, &t2), &t3);
        let v = k.rem(&k.div_exact(&num, &d), &u);
        self.reduce(u, v)
    }

    pub fn double(&self, a: &BD) -> BD {
        self.add(a, a)
    }

    /// Reduce a semi-reduced `(u, v)` (`u | v² + hv + f`, `deg v < deg u`).
    pub fn reduce(&self, u0: BP, v0: BP) -> BD {
        let k = &self.gf;
        let g = self.g as isize;
        if u0.deg() <= g {
            return BD {
                u: k.monic(&u0),
                v: v0,
            };
        }
        // u₁ = (f + h v₀ + v₀²)/u₀, h + v₀ = q₁u₁ + v₁.
        let mut num = k.sqr(&v0);
        k.add_assign(&mut num, &k.mul(&self.h, &v0));
        k.add_assign(&mut num, &self.f);
        let mut b_u1 = BP::ZERO;
        k.rem_in_place(&mut num, &u0, Some(&mut b_u1));
        debug_assert!(num.is_zero(), "u0 must divide f + hv + v^2");
        let mut b_v1 = k.add(&self.h, &v0);
        let mut b_q1 = BP::ZERO;
        k.rem_in_place(&mut b_v1, &b_u1, Some(&mut b_q1));
        let (mut b_up, mut b_vp) = (u0, v0);
        let mut tmp = BP::ZERO;
        // Rotating buffers: (up, vp, uc, vc, qc) = (uᵢ₋₁, vᵢ₋₁, uᵢ, vᵢ, qᵢ).
        let (mut up, mut vp, mut uc, mut vc, qc) =
            (&mut b_up, &mut b_vp, &mut b_u1, &mut b_v1, &mut b_q1);
        while uc.deg() > g {
            // uᵢ₊₁ = uᵢ₋₁ + qᵢ(vᵢ + vᵢ₋₁), built in the buffer of uᵢ₋₁.
            tmp.c[..tmp.n].fill(0);
            tmp.n = 0;
            k.add_assign(&mut tmp, vc);
            k.add_assign(&mut tmp, vp);
            let top = up.n.max(qc.n + tmp.n);
            assert!(
                top + SLACK <= CAP,
                "reduction step too long for the fast engine"
            );
            for j in 0..qc.n {
                k.axpy(&mut up.c, j, qc.c[j], &tmp.c, tmp.n);
            }
            up.n = top;
            up.trim();
            // vᵢ₊₁ = (h + vᵢ) mod uᵢ₊₁ in the buffer of vᵢ₋₁, qᵢ₊₁ in that of qᵢ.
            vp.c[..vp.n].fill(0);
            vp.n = 0;
            k.add_assign(vp, &self.h);
            k.add_assign(vp, vc);
            k.rem_in_place(vp, up, Some(qc));
            // Rotate: (uᵢ, vᵢ, uᵢ₊₁, vᵢ₊₁, qᵢ₊₁).
            std::mem::swap(&mut up, &mut uc); // up = uᵢ, uc = uᵢ₊₁
            std::mem::swap(&mut vp, &mut vc); // vp = vᵢ, vc = vᵢ₊₁
        }
        BD {
            u: k.monic(uc),
            v: *vc,
        }
    }

    /// `n·a` by left-to-right double-and-add.
    pub fn scalar_mul(&self, n: &num_bigint::BigUint, a: &BD) -> BD {
        let bits = n.bits();
        let mut r = BD::identity();
        for i in (0..bits).rev() {
            r = self.double(&r);
            if n.bit(i) {
                r = self.add(&r, a);
            }
        }
        r
    }

    /// Whether `u` (monic) splits into irreducibles of degree `≤ bound`:
    /// `Some(answer)`, or `None` when the fast test cannot decide (`u` not
    /// squarefree and the product test failed).
    pub fn is_smooth(&self, u: &BP, bound: usize) -> Option<bool> {
        let d = u.deg();
        if d <= bound as isize {
            return Some(true);
        }
        let k = &self.gf;
        // X₁ = x^q mod u.
        let mut xi = BP::x();
        for _ in 0..k.k {
            xi = k.sqrmod(&xi, u);
        }
        let lo = bound / 2 + 1;
        let mut prod: Option<BP> = None;
        for i in 1..=bound {
            if i > 1 {
                for _ in 0..k.k {
                    xi = k.sqrmod(&xi, u);
                }
            }
            if i >= lo {
                let mut t = xi;
                t.c[1] ^= 1;
                t.n = t.n.max(2);
                t.trim();
                prod = Some(match prod {
                    None => t,
                    Some(p) => k.mulmod(&p, &t, u),
                });
                if prod.as_ref().is_some_and(BP::is_zero) {
                    return Some(true);
                }
            }
        }
        let Some(mut p) = prod else {
            return Some(false);
        };
        if p.is_zero() {
            return Some(true);
        }
        // Repeated factors: u | P^(2^e) with 2^e ≥ deg u covers every
        // multiplicity; a factor of degree > B never divides P.
        let mut e = 0;
        while (1isize << e) < d {
            e += 1;
        }
        for _ in 0..e {
            p = k.sqrmod(&p, u);
            if p.is_zero() {
                return Some(true);
            }
        }
        Some(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::highgenus::JacobianGroup;
    use num_bigint::BigUint;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn curves() -> Vec<(HyperellipticCurve, BinCurve)> {
        let mut rng = StdRng::seed_from_u64(7);
        let mut out = Vec::new();
        for &(k, g) in &[
            (2u32, 2u32),
            (2, 5),
            (3, 3),
            (4, 7),
            (4, 31),
            (5, 4),
            (5, 13),
            (7, 3),
            (8, 6),
            (1, 9),
        ] {
            let field = Fp::new_ext(&BigUint::from(2u32), k).unwrap();
            let c = HyperellipticCurve::random(field, g, &mut rng).unwrap();
            let b = BinCurve::from_curve(&c).expect("qualifies");
            out.push((c, b));
        }
        out
    }

    #[test]
    fn field_tables_match_the_generic_field() {
        for k in 1..=8u32 {
            let field = Fp::new_ext(&BigUint::from(2u32), k).unwrap();
            let gf = Gf::from_field(&field).unwrap();
            let q = 1u64 << k;
            for a in 0..q {
                for b in 0..q {
                    let want = field.mul(Fe::from_u64(a), Fe::from_u64(b)).lo();
                    assert_eq!(gf.fmul(a as u8, b as u8) as u64, want, "k={k} {a}*{b}");
                }
                if a > 0 {
                    assert_eq!(gf.fmul(a as u8, gf.finv(a as u8)), 1);
                }
            }
        }
    }

    #[test]
    fn group_law_matches_the_generic_engine() {
        let mut rng = StdRng::seed_from_u64(11);
        for (c, b) in curves() {
            let g = c.genus as usize;
            for _ in 0..40 {
                let x = c.random_element(g.min(3), &mut rng);
                let y = c.random_element(g.min(3), &mut rng);
                let (bx, by) = (b.from_divisor(&x), b.from_divisor(&y));
                assert_eq!(b.to_divisor(&b.add(&bx, &by)), c.add(&x, &y), "add {c:?}");
                assert_eq!(b.to_divisor(&b.double(&bx)), c.add(&x, &x), "double");
                let nx = b.neg(&bx);
                assert_eq!(b.to_divisor(&nx), c.neg(&x));
                assert!(b.add(&bx, &nx).is_identity());
                // Shared factors: x + (x + y) and (x + y) + y.
                let s = c.add(&x, &y);
                let bs = b.from_divisor(&s);
                assert_eq!(b.to_divisor(&b.add(&bx, &bs)), c.add(&x, &s));
                assert_eq!(b.to_divisor(&b.add(&bs, &by)), c.add(&s, &y));
            }
            let x = c.random_element(g.min(3), &mut rng);
            let n = BigUint::from(1_000_003u64);
            assert_eq!(
                b.to_divisor(&b.scalar_mul(&n, &b.from_divisor(&x))),
                c.scalar_mul(&n, &x)
            );
        }
    }

    #[test]
    fn walk_sums_match_the_generic_engine() {
        // Long chains reach divisors with repeated factors and every reduction length.
        let mut rng = StdRng::seed_from_u64(5);
        for (c, b) in curves() {
            let g = c.genus as usize;
            let steps: Vec<Divisor> = (0..4)
                .map(|_| c.random_element(g.min(3), &mut rng))
                .collect();
            let mut x = c.random_element(g.min(3), &mut rng);
            let mut bx = b.from_divisor(&x);
            for i in 0..300 {
                let j = (b.hash_index(&bx)) % steps.len();
                let _ = i;
                x = c.add(&x, &steps[j]);
                bx = b.add(&bx, &b.from_divisor(&steps[j]));
                assert_eq!(b.to_divisor(&bx), x);
            }
        }
    }

    #[test]
    fn smoothness_matches_the_generic_test() {
        let mut rng = StdRng::seed_from_u64(3);
        for (c, b) in curves() {
            let g = c.genus as usize;
            for _ in 0..60 {
                let x = c.random_element(g.min(3), &mut rng);
                let bx = b.from_divisor(&x);
                for bound in 1..=g.min(6) {
                    let want = x.u.is_smooth(bound, &c.field);
                    match b.is_smooth(&bx.u, bound) {
                        Some(got) => assert_eq!(got, want, "bound {bound} u {:?}", bx.u),
                        None => panic!("the fast test always decides"),
                    }
                }
            }
            // Repeated factors: u = π² π'.
            let field = c.field;
            let pi = Poly::random_irreducible(1, &field, &mut rng);
            let pj = Poly::random_irreducible(2, &field, &mut rng);
            let u = pi.mul(&pi, &field).mul(&pj, &field);
            let bu = BP::from_poly(&u);
            let r = b.is_smooth(&bu, 2);
            assert_eq!(r, Some(true));
        }
    }

    impl BinCurve {
        fn hash_index(&self, d: &BD) -> usize {
            d.hash64() as usize
        }
    }
}

#[cfg(test)]
mod bench {
    use super::*;
    use crate::highgenus::JacobianGroup;
    use num_bigint::BigUint;
    use rand::rngs::StdRng;
    use rand::SeedableRng;
    use std::time::Instant;

    /// `cargo test --release --lib binfast::bench -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn walk_trial_cost() {
        let mut rng = StdRng::seed_from_u64(1);
        for &(k, g, b) in &[(2u32, 31u32, 7usize), (3, 31, 5), (4, 31, 5), (5, 31, 4)] {
            let field = Fp::new_ext(&BigUint::from(2u32), k).unwrap();
            let c = HyperellipticCurve::random(field, g, &mut rng).unwrap();
            let bc = BinCurve::from_curve(&c).unwrap();
            let steps: Vec<BD> = (0..32)
                .map(|_| bc.from_divisor(&c.random_element(3, &mut rng)))
                .collect();
            let mut x = bc.from_divisor(&c.random_element(3, &mut rng));
            let n = 20_000;
            let t = Instant::now();
            let mut smooth = 0;
            for _ in 0..n {
                x = bc.add(&x, &steps[(x.hash64() % 32) as usize]);
            }
            let add_ns = t.elapsed().as_nanos() as f64 / n as f64;
            let t = Instant::now();
            for _ in 0..n {
                x = bc.add(&x, &steps[(x.hash64() % 32) as usize]);
                if bc.is_smooth(&x.u, b) != Some(false) {
                    smooth += 1;
                }
            }
            let trial_ns = t.elapsed().as_nanos() as f64 / n as f64;
            // Generic reference on a few steps.
            let gsteps: Vec<Divisor> = steps.iter().map(|s| bc.to_divisor(s)).collect();
            let mut gx = bc.to_divisor(&x);
            let m = 200;
            let t = Instant::now();
            for _ in 0..m {
                let j = (bc.from_divisor(&gx).hash64() % 32) as usize;
                gx = c.add(&gx, &gsteps[j]);
                let _ = gx.u.is_smooth(b, &field);
            }
            let generic_ns = t.elapsed().as_nanos() as f64 / m as f64;
            println!(
                "F_2^{k} g={g} B={b}: add {:.1} us, add+smooth {:.1} us (simd {}), generic add+smooth {:.1} us, smooth hits {smooth}/{n}",
                add_ns / 1e3,
                trial_ns / 1e3,
                bc.gf.uses_simd(),
                generic_ns / 1e3
            );
        }
    }
}
