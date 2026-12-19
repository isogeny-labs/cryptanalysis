//! Kaarelson fixed-`m = 6` short-interval affine-box Pure Index Calculus via exterior Vieta
//! quotient and degree-28 Riemann-Roch subresultant elimination.

#![allow(unused_imports)]
use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet, VecDeque};
use std::hash::{BuildHasherDefault, Hash, Hasher};
use std::time::{Duration, Instant};

use super::*;

// ============================================================================
// Section 2: Kaarelson Fixed-`m=6` Affine-Box Pure-IC & Sparse Scalar Wiedemann
// ============================================================================

/// Zero-heap stack univariate polynomial over `F_p` used by Kaarelson `m=6` Riemann-Roch elimination.
#[derive(Clone, Copy, Debug)]
struct StackPoly<const CAP: usize> {
    coeffs: [u64; CAP],
    len: usize,
}

impl<const CAP: usize> StackPoly<CAP> {
    #[inline]
    const fn zero() -> Self {
        Self {
            coeffs: [0u64; CAP],
            len: 0,
        }
    }

    #[inline]
    fn constant(c: u64, p: u64) -> Self {
        let mut out = Self::zero();
        let c = c % p;
        if c != 0 {
            out.coeffs[0] = c;
            out.len = 1;
        }
        out
    }

    #[inline]
    fn from_slice(s: &[u64], p: u64) -> Self {
        assert!(s.len() <= CAP);
        let mut out = Self::zero();
        for (i, &v) in s.iter().enumerate() {
            out.coeffs[i] = v % p;
        }
        out.len = s.len();
        out.normalize();
        out
    }

    #[inline]
    fn normalize(&mut self) {
        while self.len > 0 && self.coeffs[self.len - 1] == 0 {
            self.len -= 1;
        }
    }

    #[inline]
    fn is_zero(&self) -> bool {
        self.len == 0
    }

    #[inline]
    fn degree(&self) -> isize {
        self.len as isize - 1
    }

    #[inline]
    fn coeff(&self, i: usize) -> u64 {
        if i < self.len {
            self.coeffs[i]
        } else {
            0
        }
    }

    #[inline]
    fn eval(&self, x: u64, p: u64) -> u64 {
        if self.len == 0 {
            return 0;
        }
        if p < (1u64 << 32) {
            let fp = Barrett::new(p);
            let mut acc = self.coeffs[self.len - 1];
            for i in (0..(self.len - 1)).rev() {
                acc = addm(fp.mul(acc, x), self.coeffs[i], p);
            }
            return acc;
        }
        let mut acc = 0u64;
        for i in (0..self.len).rev() {
            acc = addm(mulm(acc, x, p), self.coeffs[i], p);
        }
        acc
    }

    #[inline]
    fn add(&self, rhs: &Self, p: u64) -> Self {
        let mut out = Self::zero();
        let m = self.len.max(rhs.len);
        for i in 0..m {
            out.coeffs[i] = addm(self.coeff(i), rhs.coeff(i), p);
        }
        out.len = m;
        out.normalize();
        out
    }

    #[inline]
    fn sub(&self, rhs: &Self, p: u64) -> Self {
        let mut out = Self::zero();
        let m = self.len.max(rhs.len);
        for i in 0..m {
            out.coeffs[i] = subm(self.coeff(i), rhs.coeff(i), p);
        }
        out.len = m;
        out.normalize();
        out
    }

    #[inline]
    fn scale(&self, c: u64, p: u64) -> Self {
        let c = c % p;
        if c == 0 || self.len == 0 {
            return Self::zero();
        }
        let mut out = Self::zero();
        if p < (1u64 << 32) {
            let fp = Barrett::new(p);
            for i in 0..self.len {
                out.coeffs[i] = fp.mul(self.coeffs[i], c);
            }
        } else {
            for i in 0..self.len {
                out.coeffs[i] = mulm(self.coeffs[i], c, p);
            }
        }
        out.len = self.len;
        out.normalize();
        out
    }

    #[inline]
    fn shift_down(&self, k: usize) -> Self {
        if self.len <= k {
            return Self::zero();
        }
        let mut out = Self::zero();
        let new_len = self.len - k;
        for i in 0..new_len {
            out.coeffs[i] = self.coeffs[i + k];
        }
        out.len = new_len;
        out.normalize();
        out
    }

    #[inline]
    fn mul(&self, rhs: &Self, p: u64) -> Self {
        if self.len == 0 || rhs.len == 0 {
            return Self::zero();
        }
        let out_len = self.len + rhs.len - 1;
        assert!(out_len <= CAP);
        let mut out = Self::zero();
        if CAP <= 64 && p < (1u64 << 29) {
            let fp = Barrett::new(p);
            let mut acc = [0u64; CAP];
            for i in 0..self.len {
                let ai = self.coeffs[i];
                if ai == 0 {
                    continue;
                }
                for j in 0..rhs.len {
                    acc[i + j] += ai * rhs.coeffs[j];
                }
            }
            for k in 0..out_len {
                out.coeffs[k] = fp.reduce(acc[k]);
            }
        } else if CAP <= 64 && p < (1u64 << 60) {
            let pm = p as u128;
            let mut acc = [0u128; CAP];
            for i in 0..self.len {
                let ai = self.coeffs[i] as u128;
                if ai == 0 {
                    continue;
                }
                for j in 0..rhs.len {
                    acc[i + j] += ai * (rhs.coeffs[j] as u128);
                }
            }
            for k in 0..out_len {
                out.coeffs[k] = (acc[k] % pm) as u64;
            }
        } else {
            for i in 0..self.len {
                let ai = self.coeffs[i];
                if ai == 0 {
                    continue;
                }
                for j in 0..rhs.len {
                    let prod = mulm(ai, rhs.coeffs[j], p);
                    out.coeffs[i + j] = addm(out.coeffs[i + j], prod, p);
                }
            }
        }
        out.len = out_len;
        out.normalize();
        out
    }

    #[inline]
    fn taylor_shift(&self, x0: u64, p: u64) -> Self {
        if self.len <= 1 || x0 == 0 {
            return *self;
        }
        let mut a = *self;
        let n = a.len - 1;
        if p < (1u64 << 32) {
            let fp = Barrett::new(p);
            for k in 0..n {
                for i in (k..n).rev() {
                    a.coeffs[i] = addm(a.coeffs[i], fp.mul(x0, a.coeffs[i + 1]), p);
                }
            }
        } else {
            for k in 0..n {
                for i in (k..n).rev() {
                    a.coeffs[i] = addm(a.coeffs[i], mulm(x0, a.coeffs[i + 1], p), p);
                }
            }
        }
        a.normalize();
        a
    }

    #[inline]
    fn div_rem(&self, divisor: &Self, p: u64) -> (Self, Self) {
        assert!(divisor.len > 0);
        if self.len < divisor.len {
            return (Self::zero(), *self);
        }
        let mut rem = *self;
        let mut quo = Self::zero();
        let d_deg = divisor.len - 1;
        let inv_lc = invm(divisor.coeffs[d_deg], p);
        quo.len = self.len - d_deg;
        if p < (1u64 << 32) {
            let fp = Barrett::new(p);
            while rem.len >= divisor.len {
                let shift = rem.len - divisor.len;
                let coef = fp.mul(rem.coeffs[rem.len - 1], inv_lc);
                quo.coeffs[shift] = coef;
                rem.coeffs[rem.len - 1] = 0;
                for j in 0..d_deg {
                    let sub = fp.mul(coef, divisor.coeffs[j]);
                    rem.coeffs[shift + j] = subm(rem.coeffs[shift + j], sub, p);
                }
                rem.normalize();
            }
        } else {
            while rem.len >= divisor.len {
                let shift = rem.len - divisor.len;
                let coef = mulm(rem.coeffs[rem.len - 1], inv_lc, p);
                quo.coeffs[shift] = coef;
                rem.coeffs[rem.len - 1] = 0;
                for j in 0..d_deg {
                    let sub = mulm(coef, divisor.coeffs[j], p);
                    rem.coeffs[shift + j] = subm(rem.coeffs[shift + j], sub, p);
                }
                rem.normalize();
            }
        }
        quo.normalize();
        (quo, rem)
    }

    #[inline]
    fn make_monic(&mut self, p: u64) {
        if self.len == 0 {
            return;
        }
        let lc = self.coeffs[self.len - 1];
        if lc == 1 {
            return;
        }
        let inv = invm(lc, p);
        if p < (1u64 << 32) {
            let fp = Barrett::new(p);
            for i in 0..(self.len - 1) {
                self.coeffs[i] = fp.mul(self.coeffs[i], inv);
            }
        } else {
            for i in 0..(self.len - 1) {
                self.coeffs[i] = mulm(self.coeffs[i], inv, p);
            }
        }
        self.coeffs[self.len - 1] = 1;
    }

    #[inline]
    fn pseudo_rem_assign(&mut self, divisor: &Self, p: u64) {
        if self.len < divisor.len {
            return;
        }
        let d_deg = divisor.len - 1;
        let b_lc = divisor.coeffs[d_deg];
        if p < (1u64 << 31) {
            let fp = Barrett::new(p);
            while self.len >= divisor.len {
                let shift = self.len - divisor.len;
                let a_lc = self.coeffs[self.len - 1];
                let neg_a_lc = p - a_lc;
                self.coeffs[self.len - 1] = 0;
                for i in 0..shift {
                    let ci = self.coeffs[i];
                    if ci != 0 {
                        self.coeffs[i] = fp.mul(ci, b_lc);
                    }
                }
                for j in 0..d_deg {
                    self.coeffs[shift + j] =
                        fp.reduce(self.coeffs[shift + j] * b_lc + neg_a_lc * divisor.coeffs[j]);
                }
                self.normalize();
            }
        } else {
            while self.len >= divisor.len {
                let shift = self.len - divisor.len;
                let a_lc = self.coeffs[self.len - 1];
                self.coeffs[self.len - 1] = 0;
                for i in 0..shift {
                    if self.coeffs[i] != 0 {
                        self.coeffs[i] = mulm(self.coeffs[i], b_lc, p);
                    }
                }
                for j in 0..d_deg {
                    let lhs = mulm(self.coeffs[shift + j], b_lc, p);
                    let rhs = mulm(a_lc, divisor.coeffs[j], p);
                    self.coeffs[shift + j] = subm(lhs, rhs, p);
                }
                self.normalize();
            }
        }
    }

    #[inline]
    fn gcd(&self, rhs: &Self, p: u64, steps_counter: &mut u64) -> Self {
        let mut a = *self;
        let mut b = *rhs;
        while b.len > 0 {
            *steps_counter += 1;
            a.pseudo_rem_assign(&b, p);
            std::mem::swap(&mut a, &mut b);
        }
        a.make_monic(p);
        a
    }

    fn roots_fp(&self, p: u64) -> Vec<u64> {
        if self.len <= 1 {
            return Vec::new();
        }
        if self.len == 2 {
            let c0 = self.coeffs[0];
            let c1 = self.coeffs[1];
            let root = if c0 == 0 {
                0
            } else {
                mulm(p - c0, invm(c1, p), p)
            };
            return vec![root];
        }
        if self.len == 3 {
            let c0 = self.coeffs[0];
            let c1 = self.coeffs[1];
            let c2 = self.coeffs[2];
            let disc = subm(mulm(c1, c1, p), mulm(4 % p, mulm(c2, c0, p), p), p);
            let Some(s) = sqrtm(disc, p) else {
                return Vec::new();
            };
            let inv_2a = invm(addm(c2, c2, p), p);
            let neg_b = negm(c1, p);
            let r0 = mulm(addm(neg_b, s, p), inv_2a, p);
            if s == 0 {
                return vec![r0];
            }
            let r1 = mulm(subm(neg_b, s, p), inv_2a, p);
            return if r0 <= r1 { vec![r0, r1] } else { vec![r1, r0] };
        }
        let up = UPolyFp {
            p,
            c: self.coeffs[..self.len].to_vec(),
        };
        let mut dummy = 0u64;
        up.roots_fp_counted(&mut dummy)
    }
}

#[derive(Clone, Copy)]
struct BivA2 {
    c: [StackPoly<40>; 5],
}

impl BivA2 {
    #[inline]
    fn zero() -> Self {
        Self {
            c: [StackPoly::<40>::zero(); 5],
        }
    }

    #[inline]
    fn add(&self, rhs: &Self, p: u64) -> Self {
        let mut out = Self::zero();
        for i in 0..5 {
            out.c[i] = self.c[i].add(&rhs.c[i], p);
        }
        out
    }

    #[inline]
    fn sub(&self, rhs: &Self, p: u64) -> Self {
        let mut out = Self::zero();
        for i in 0..5 {
            out.c[i] = self.c[i].sub(&rhs.c[i], p);
        }
        out
    }

    #[inline]
    fn scale_poly(&self, s: &StackPoly<40>, p: u64) -> Self {
        let mut out = Self::zero();
        for i in 0..5 {
            out.c[i] = self.c[i].mul(s, p);
        }
        out
    }

    #[inline]
    fn scale_const(&self, s: u64, p: u64) -> Self {
        let mut out = Self::zero();
        for i in 0..5 {
            out.c[i] = self.c[i].scale(s, p);
        }
        out
    }

    #[inline]
    fn mul_trunc(&self, rhs: &Self, p: u64) -> Self {
        let mut out = Self::zero();
        for i in 0..5 {
            if self.c[i].is_zero() {
                continue;
            }
            for j in 0..(5 - i) {
                if rhs.c[j].is_zero() {
                    continue;
                }
                let pr = self.c[i].mul(&rhs.c[j], p);
                out.c[i + j] = out.c[i + j].add(&pr, p);
            }
        }
        out
    }
}

/// Short-interval affine-box factor base `B_u = {P in E_u(F_p) : 1 <= x(P) <= X, y(P) <= (p-1)/2}`.
#[derive(Clone, Debug)]
pub struct ShortIntervalFactorBase {
    pub x_bound: u64,
    pub points: Vec<AffinePt>,
    pub xs: Vec<u64>,
    pub vanishing_poly: UPolyFp,
    pub fb_over_sqrt_n: f64,
}

impl ShortIntervalFactorBase {
    pub fn enumerate(dc: &DilatedCurveFp, x_bound: u64) -> Result<Self, String> {
        let c = &dc.curve;
        if x_bound == 0 || x_bound >= c.p {
            return Err("invalid x_bound".into());
        }
        let mut points = Vec::new();
        let mut xs = Vec::new();
        for x in 1..=x_bound {
            if let Some(pt) = c.lift_x(x) {
                if pt.y != 0 {
                    points.push(pt);
                    xs.push(x);
                }
            }
        }
        let signed_len = 2 * points.len();
        let sqrt_n = (c.order_n as f64).sqrt();
        let ratio = (signed_len as f64) / sqrt_n;
        if ratio >= 0.45 {
            return Err(format!(
                "signed factor base 2|B_u|={signed_len} >= 0.45*sqrt({})",
                c.order_n
            ));
        }
        let vanishing_poly = UPolyFp::from_roots(&xs, c.p);
        Ok(Self {
            x_bound,
            points,
            xs,
            vanishing_poly,
            fb_over_sqrt_n: ratio,
        })
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.points.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }
}

/// Exterior Vieta quotient basis of monic degree-6 polynomial divisors `U_6(X) | H_B(X)`.
#[derive(Clone, Debug)]
pub struct ExteriorVietaQuotient6 {
    divisors: Vec<(StackPoly<8>, [u16; 6])>,
}

impl ExteriorVietaQuotient6 {
    pub fn build(fb: &ShortIntervalFactorBase, p: u64) -> Self {
        let f = fb.len();
        if f < 6 {
            return Self {
                divisors: Vec::new(),
            };
        }
        let mut divisors = Vec::new();
        let mut idx = [0usize, 1, 2, 3, 4, 5];
        loop {
            let mut cols = [0u16; 6];
            let mut u = StackPoly::<8>::constant(1, p);
            for k in 0..6 {
                cols[k] = idx[k] as u16;
                let lin = StackPoly::<8>::from_slice(&[negm(fb.xs[idx[k]], p), 1], p);
                u = u.mul(&lin, p);
            }
            divisors.push((u, cols));
            let mut pos = 6;
            while pos > 0 {
                pos -= 1;
                if idx[pos] + (6 - pos) < f {
                    idx[pos] += 1;
                    for j in (pos + 1)..6 {
                        idx[j] = idx[j - 1] + 1;
                    }
                    break;
                }
                if pos == 0 {
                    return Self { divisors };
                }
            }
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.divisors.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.divisors.is_empty()
    }
}

fn verify_and_extract_m6_section(
    curve: &CurveFp,
    fb: &ShortIntervalFactorBase,
    xr: u64,
    yr: u64,
    u6: &StackPoly<8>,
    cols: &[u16; 6],
    a3_val: u64,
    a2_val: u64,
    u_tay: &[u64; 6],
    w1: u64,
    w2: u64,
    inv2: u64,
) -> Option<[(usize, i64); 6]> {
    let p = curve.p;
    let yr2 = mulm(yr, yr, p);
    let a3_sq = mulm(a3_val, a3_val, p);
    let b1_val = mulm(subm(addm(a3_sq, u_tay[5], p), w2, p), inv2, p);

    let two_a3_a2 = mulm(2 % p, mulm(a3_val, a2_val, p), p);
    let two_w2_b1 = mulm(2 % p, mulm(w2, b1_val, p), p);
    let b1_sq = mulm(b1_val, b1_val, p);
    let b0_num = subm(
        subm(subm(addm(two_a3_a2, u_tay[4], p), w1, p), two_w2_b1, p),
        b1_sq,
        p,
    );
    let b0_val = mulm(b0_num, inv2, p);

    let a1_val = if a3_val != 0 {
        let mut rhs = mulm(w2, b1_sq, p);
        rhs = addm(rhs, yr2, p);
        rhs = subm(rhs, mulm(a2_val, a2_val, p), p);
        rhs = addm(rhs, mulm(2 % p, mulm(w1, b1_val, p), p), p);
        rhs = addm(rhs, mulm(2 % p, mulm(w2, b0_val, p), p), p);
        rhs = addm(rhs, mulm(2 % p, mulm(b1_val, b0_val, p), p), p);
        rhs = subm(rhs, u_tay[3], p);
        let den_raw = mulm(2 % p, a3_val, p);
        if den_raw == 0 {
            return None;
        }
        mulm(rhs, invm(den_raw, p), p)
    } else if b0_val != 0 {
        let b0_sq = mulm(b0_val, b0_val, p);
        let rhs = subm(
            addm(
                mulm(2 % p, mulm(yr2, mulm(b1_val, b0_val, p), p), p),
                mulm(w1, b0_sq, p),
                p,
            ),
            u_tay[0],
            p,
        );
        let den_raw = mulm(2 % p, mulm(yr, b0_val, p), p);
        if den_raw == 0 {
            return None;
        }
        mulm(rhs, invm(den_raw, p), p)
    } else {
        return None;
    };

    let a0_val = mulm(yr, b0_val, p);
    let neg_xr = negm(xr, p);
    let a_tay = StackPoly::<8>::from_slice(&[a0_val, a1_val, a2_val, a3_val], p);
    let b_tay = StackPoly::<8>::from_slice(&[b0_val, b1_val, 1], p);
    let a_x = a_tay.taylor_shift(neg_xr, p);
    let b_x = b_tay.taylor_shift(neg_xr, p);

    // Polynomial norm certificate: W_u(X) B_2(X)^2 - A_3(X)^2 == (X - x_R) U_6(X)
    let w_x = StackPoly::<8>::from_slice(&[curve.b, curve.a, 0, 1], p);
    let b_x2 = b_x.mul(&b_x, p);
    let w_b2 = StackPoly::<16>::from_slice(&w_x.coeffs[..w_x.len], p)
        .mul(&StackPoly::<16>::from_slice(&b_x2.coeffs[..b_x2.len], p), p);
    let a_x16 = StackPoly::<16>::from_slice(&a_x.coeffs[..a_x.len], p);
    let a_x2 = a_x16.mul(&a_x16, p);
    let lhs = w_b2.sub(&a_x2, p);

    let x_minus_xr = StackPoly::<16>::from_slice(&[neg_xr, 1], p);
    let u6_16 = StackPoly::<16>::from_slice(&u6.coeffs[..u6.len], p);
    let rhs = x_minus_xr.mul(&u6_16, p);
    if lhs.len != rhs.len || lhs.coeffs[..lhs.len] != rhs.coeffs[..rhs.len] {
        return None;
    }

    // Vieta divisibility certificate: U_6(X) | H_B(X)
    let u6_up = UPolyFp {
        p,
        c: u6.coeffs[..u6.len].to_vec(),
    };
    let mut dummy = 0u64;
    if !fb.vanishing_poly.div_rem(&u6_up, &mut dummy).1.c.is_empty() {
        return None;
    }

    // Algebraic sign extraction via y_k = -A_3(x_k) / B_2(x_k)
    let mut out = [(0usize, 1i64); 6];
    for idx in 0..6 {
        let col = cols[idx] as usize;
        let pt_can = fb.points[col];
        let ax = a_x.eval(pt_can.x, p);
        let bx = b_x.eval(pt_can.x, p);
        if bx == 0 {
            return None;
        }
        let y_sec = negm(mulm(ax, invm(bx, p), p), p);
        let sign = if y_sec == pt_can.y {
            1i64
        } else if y_sec == negm(pt_can.y, p) {
            -1i64
        } else {
            return None;
        };
        out[idx] = (col, sign);
    }
    Some(out)
}

#[inline]
fn taylor_shift_monic_deg6(u6: &StackPoly<8>, xr_pows: &[u64; 7], p: u64) -> Option<[u64; 6]> {
    debug_assert_eq!(u6.len, 7);
    debug_assert_eq!(u6.coeffs[6], 1);
    let c0 = u6.coeffs[0];
    let c1 = u6.coeffs[1];
    let c2 = u6.coeffs[2];
    let c3 = u6.coeffs[3];
    let c4 = u6.coeffs[4];
    let c5 = u6.coeffs[5];
    let x1 = xr_pows[1];
    let x2 = xr_pows[2];
    let x3 = xr_pows[3];
    let x4 = xr_pows[4];
    let x5 = xr_pows[5];
    let x6 = xr_pows[6];

    if p < (1u64 << 28) {
        let fp = Barrett::new(p);
        let u0 = fp.reduce(c0 + c1 * x1 + c2 * x2 + c3 * x3 + c4 * x4 + c5 * x5 + x6);
        if u0 == 0 {
            return None;
        }
        let u1 = fp.reduce(c1 + 2 * c2 * x1 + 3 * c3 * x2 + 4 * c4 * x3 + 5 * c5 * x4 + 6 * x5);
        let u2 = fp.reduce(c2 + 3 * c3 * x1 + 6 * c4 * x2 + 10 * c5 * x3 + 15 * x4);
        let u3 = fp.reduce(c3 + 4 * c4 * x1 + 10 * c5 * x2 + 20 * x3);
        let u4 = fp.reduce(c4 + 5 * c5 * x1 + 15 * x2);
        let u5 = fp.reduce(c5 + 6 * x1);
        Some([u0, u1, u2, u3, u4, u5])
    } else {
        let u_shift = u6.taylor_shift(x1, p);
        let u0 = u_shift.coeff(0);
        if u0 == 0 {
            return None;
        }
        Some([
            u0,
            u_shift.coeff(1),
            u_shift.coeff(2),
            u_shift.coeff(3),
            u_shift.coeff(4),
            u_shift.coeff(5),
        ])
    }
}

#[allow(clippy::too_many_arguments)]
fn solve_rr_m6_divisor(
    curve: &CurveFp,
    fb: &ShortIntervalFactorBase,
    xr: u64,
    yr: u64,
    xr_pows: &[u64; 7],
    w1: u64,
    w2: u64,
    yr2: u64,
    inv2: u64,
    u6: &StackPoly<8>,
    cols: &[u16; 6],
    gcd_steps_counter: &mut u64,
) -> Option<[(usize, i64); 6]> {
    let p = curve.p;
    let u = taylor_shift_monic_deg6(u6, xr_pows, p)?;

    // Boundary root a3 == 0 check
    {
        let b1_0 = mulm(subm(u[5], w2, p), inv2, p);
        let b1_0_sq = mulm(b1_0, b1_0, p);
        let b0_0 = mulm(
            subm(
                subm(subm(u[4], w1, p), mulm(2 % p, mulm(w2, b1_0, p), p), p),
                b1_0_sq,
                p,
            ),
            inv2,
            p,
        );
        if b0_0 != 0 {
            let b0_sq = mulm(b0_0, b0_0, p);
            let a1_num = subm(
                addm(
                    mulm(2 % p, mulm(yr2, mulm(b1_0, b0_0, p), p), p),
                    mulm(w1, b0_sq, p),
                    p,
                ),
                u[0],
                p,
            );
            let den_raw = mulm(2 % p, mulm(yr, b0_0, p), p);
            if den_raw != 0 {
                let den = invm(den_raw, p);
                let a1_0 = mulm(a1_num, den, p);
                let mut a2_num = mulm(yr2, b1_0_sq, p);
                a2_num = addm(a2_num, mulm(2 % p, mulm(yr2, b0_0, p), p), p);
                a2_num = addm(a2_num, mulm(2 % p, mulm(w1, mulm(b1_0, b0_0, p), p), p), p);
                a2_num = addm(a2_num, mulm(w2, b0_sq, p), p);
                a2_num = subm(a2_num, mulm(a1_0, a1_0, p), p);
                a2_num = subm(a2_num, u[1], p);
                let a2_0 = mulm(a2_num, den, p);
                if let Some(sol) = verify_and_extract_m6_section(
                    curve, fb, xr, yr, u6, cols, 0, a2_0, &u, w1, w2, inv2,
                ) {
                    return Some(sol);
                }
            }
        }
    }

    let b1 = StackPoly::<40>::from_slice(&[mulm(subm(u[5], w2, p), inv2, p), 0, inv2], p);
    let b1_sq = b1.mul(&b1, p);
    let mut beta00 = StackPoly::<40>::constant(subm(u[4], w1, p), p);
    beta00 = beta00.sub(&b1.scale(mulm(2 % p, w2, p), p), p);
    beta00 = beta00.sub(&b1_sq, p);
    beta00 = beta00.scale(inv2, p);
    let a3_poly = StackPoly::<40>::from_slice(&[0, 1], p);

    let mut b0 = BivA2::zero();
    b0.c[0] = beta00;
    b0.c[1] = a3_poly;

    let w2_plus_b1 = b1.add(&StackPoly::<40>::constant(w2, p), p);
    let mut alpha10 = b1_sq.scale(w2, p);
    alpha10 = alpha10.add(&StackPoly::<40>::constant(yr2, p), p);
    alpha10 = alpha10.add(&b1.scale(mulm(2 % p, w1, p), p), p);
    alpha10 = alpha10.add(&w2_plus_b1.mul(&beta00, p).scale(2 % p, p), p);
    alpha10 = alpha10.sub(&StackPoly::<40>::constant(u[3], p), p);
    let alpha11 = w2_plus_b1.mul(&a3_poly, p).scale(2 % p, p);

    let mut big_a1 = BivA2::zero();
    big_a1.c[0] = alpha10;
    big_a1.c[1] = alpha11;
    big_a1.c[2] = StackPoly::<40>::constant(negm(1, p), p);

    let b0_sq = b0.mul_trunc(&b0, p);
    let two_a3 = a3_poly.scale(2 % p, p);
    let four_a3_sq = a3_poly.mul(&a3_poly, p).scale(4 % p, p);

    let mut eq3_inner = b0_sq;
    let b0_lin_coef = b1
        .scale(mulm(2 % p, w2, p), p)
        .add(&StackPoly::<40>::constant(mulm(2 % p, w1, p), p), p)
        .sub(&a3_poly.scale(mulm(2 % p, yr, p), p), p);
    eq3_inner = eq3_inner.add(&b0.scale_poly(&b0_lin_coef, p), p);
    let eq3_const = b1
        .scale(mulm(2 % p, yr2, p), p)
        .add(&b1_sq.scale(w1, p), p)
        .sub(&StackPoly::<40>::constant(u[2], p), p);
    eq3_inner.c[0] = eq3_inner.c[0].add(&eq3_const, p);
    let mut two_a2_a1 = BivA2::zero();
    for k in 0..3 {
        two_a2_a1.c[k + 1] = big_a1.c[k].scale(2 % p, p);
    }
    let eq3 = eq3_inner.scale_poly(&two_a3, p).sub(&two_a2_a1, p);

    let mut eq1_inner = b0_sq.scale_const(w1, p);
    eq1_inner = eq1_inner.add(&b0.scale_poly(&b1.scale(mulm(2 % p, yr2, p), p), p), p);
    eq1_inner.c[0] = eq1_inner.c[0].sub(&StackPoly::<40>::constant(u[0], p), p);
    let two_yr_b0 = b0.scale_const(mulm(2 % p, yr, p), p);
    let eq1 = eq1_inner
        .scale_poly(&two_a3, p)
        .sub(&two_yr_b0.mul_trunc(&big_a1, p), p);

    let yr_a3 = a3_poly.scale(yr, p);
    let q2 = eq3.scale_poly(&yr_a3, p).sub(&eq1, p);
    let c2 = q2.c[2];
    if c2.is_zero() {
        if q2.c[1].is_zero() {
            return None;
        }
        let l1 = q2.c[1];
        let l0 = q2.c[0];
        let l1_2 = l1.mul(&l1, p);
        let l1_3 = l1_2.mul(&l1, p);
        let neg_l0 = l0.scale(negm(1, p), p);
        let neg_l0_2 = neg_l0.mul(&neg_l0, p);
        let neg_l0_3 = neg_l0_2.mul(&neg_l0, p);
        let r = eq3.c[3]
            .mul(&neg_l0_3, p)
            .add(&eq3.c[2].mul(&neg_l0_2, p).mul(&l1, p), p)
            .add(&eq3.c[1].mul(&neg_l0, p).mul(&l1_2, p), p)
            .add(&eq3.c[0].mul(&l1_3, p), p);
        for a3_cand in r.roots_fp(p) {
            let l1v = l1.eval(a3_cand, p);
            if l1v != 0 {
                let a2_cand = negm(mulm(l0.eval(a3_cand, p), invm(l1v, p), p), p);
                if let Some(sol) = verify_and_extract_m6_section(
                    curve, fb, xr, yr, u6, cols, a3_cand, a2_cand, &u, w1, w2, inv2,
                ) {
                    return Some(sol);
                }
            }
        }
        return None;
    }

    let e3_3 = eq3.c[3];
    let rem1_2 = c2.mul(&eq3.c[2], p).sub(&e3_3.mul(&q2.c[1], p), p);
    let rem1_1_a = c2.mul(&eq3.c[1], p).sub(&e3_3.mul(&q2.c[0], p), p);
    let rem1_0_a = c2.mul(&eq3.c[0], p);
    let l1 = c2.mul(&rem1_1_a, p).sub(&rem1_2.mul(&q2.c[1], p), p);
    let l0 = c2.mul(&rem1_0_a, p).sub(&rem1_2.mul(&q2.c[0], p), p);

    let mut eq2_inner = b0_sq.scale_const(w2, p);
    let eq2_b0_coef = b1
        .scale(mulm(2 % p, w1, p), p)
        .add(&StackPoly::<40>::constant(mulm(2 % p, yr2, p), p), p);
    eq2_inner = eq2_inner.add(&b0.scale_poly(&eq2_b0_coef, p), p);
    let two_yr = mulm(2 % p, yr, p);
    eq2_inner.c[1] = eq2_inner.c[1].sub(&b0.c[0].scale(two_yr, p), p);
    eq2_inner.c[2] = eq2_inner.c[2].sub(&b0.c[1].scale(two_yr, p), p);
    let eq2_const = b1_sq
        .scale(yr2, p)
        .sub(&StackPoly::<40>::constant(u[1], p), p);
    eq2_inner.c[0] = eq2_inner.c[0].add(&eq2_const, p);
    let eq2 = eq2_inner
        .scale_poly(&four_a3_sq, p)
        .sub(&big_a1.mul_trunc(&big_a1, p), p);

    let m3 = c2.mul(&eq2.c[3], p).sub(&eq2.c[4].mul(&q2.c[1], p), p);
    let m2_a = c2.mul(&eq2.c[2], p).sub(&eq2.c[4].mul(&q2.c[0], p), p);
    let m1_a = c2.mul(&eq2.c[1], p);
    let m0_a = c2.mul(&eq2.c[0], p);
    let m2_b = c2.mul(&m2_a, p).sub(&m3.mul(&q2.c[1], p), p);
    let m1_b = c2.mul(&m1_a, p).sub(&m3.mul(&q2.c[0], p), p);
    let m0_b = c2.mul(&m0_a, p);
    let m1 = c2.mul(&m1_b, p).sub(&m2_b.mul(&q2.c[1], p), p);
    let m0 = c2.mul(&m0_b, p).sub(&m2_b.mul(&q2.c[0], p), p);

    let l0_sq = l0.mul(&l0, p);
    let l1_sq = l1.mul(&l1, p);
    let l0_l1 = l0.mul(&l1, p);
    let num1 = c2
        .mul(&l0_sq, p)
        .sub(&q2.c[1].mul(&l0_l1, p), p)
        .add(&q2.c[0].mul(&l1_sq, p), p);
    let num2 = l1.mul(&m0, p).sub(&l0.mul(&m1, p), p);

    let r1 = num1.shift_down(2);
    let r2 = num2.shift_down(2);
    if r1.is_zero() && r2.is_zero() {
        return None;
    }

    let g = r1.gcd(&r2, p, gcd_steps_counter);
    let c2_deg2 = 2 * c2.degree();
    if g.degree() <= c2_deg2 {
        return None;
    }

    let c2_sq = c2.mul(&c2, p);
    let g_extraneous = g.gcd(&c2_sq, p, gcd_steps_counter);
    let (g_clean, _) = g.div_rem(&g_extraneous, p);
    if g_clean.len <= 1 {
        return None;
    }

    for a3_cand in g_clean.roots_fp(p) {
        if a3_cand == 0 {
            continue;
        }
        let l1v = l1.eval(a3_cand, p);
        if l1v != 0 {
            let l0v = l0.eval(a3_cand, p);
            let a2_cand = negm(mulm(l0v, invm(l1v, p), p), p);
            if let Some(sol) = verify_and_extract_m6_section(
                curve, fb, xr, yr, u6, cols, a3_cand, a2_cand, &u, w1, w2, inv2,
            ) {
                return Some(sol);
            }
        } else {
            let qa = q2.c[2].eval(a3_cand, p);
            let qb = q2.c[1].eval(a3_cand, p);
            let qc = q2.c[0].eval(a3_cand, p);
            let qpoly = StackPoly::<8>::from_slice(&[qc, qb, qa], p);
            for a2_cand in qpoly.roots_fp(p) {
                if let Some(sol) = verify_and_extract_m6_section(
                    curve, fb, xr, yr, u6, cols, a3_cand, a2_cand, &u, w1, w2, inv2,
                ) {
                    return Some(sol);
                }
            }
        }
    }
    None
}

/// Decomposes `target` into `m = 6` signed short-interval factor-base points purely via
/// exterior Vieta quotient + degree-28 Riemann-Roch subresultant elimination (zero BSGS / MITM).
pub fn decompose_kaarelson_m6_rr_vieta(
    curve: &CurveFp,
    fb: &ShortIntervalFactorBase,
    vieta6: &ExteriorVietaQuotient6,
    target: AffinePt,
    subres_checks: &mut u64,
    gcd_steps: &mut u64,
) -> Option<Vec<(usize, i64)>> {
    if target.infinity || target.y == 0 || vieta6.is_empty() {
        return None;
    }
    let p = curve.p;
    let xr = target.x % p;
    let yr = target.y % p;
    if yr == 0 {
        return None;
    }
    let mut xr_pows = [1u64; 7];
    for i in 1..=6 {
        xr_pows[i] = mulm(xr_pows[i - 1], xr, p);
    }
    let w1 = addm(mulm(3 % p, xr_pows[2], p), curve.a, p);
    let w2 = mulm(3 % p, xr, p);
    let yr2 = mulm(yr, yr, p);
    let inv2 = (p + 1) >> 1;

    for (u6, cols) in &vieta6.divisors {
        *subres_checks += 1;
        if let Some(sol) = solve_rr_m6_divisor(
            curve, fb, xr, yr, &xr_pows, w1, w2, yr2, inv2, u6, cols, gcd_steps,
        ) {
            return Some(sol.to_vec());
        }
    }
    None
}

/// Receipt for an end-to-end cold Kaarelson fixed-`m=6` Pure-IC solve.
#[derive(Clone, Debug)]
pub struct KaarelsonM6PureIcReceipt {
    pub p: u64,
    pub order_n: u64,
    pub j_invariant: u64,
    pub arity_m: usize,
    pub dilation_u: u64,
    pub x_bound: u64,
    pub fb_size: usize,
    pub signed_fb_over_sqrt_n: f64,
    pub vieta_quotient_dim: usize,
    pub planted_shift_nu: u64,
    pub matrix_nnz: usize,
    pub oracle_queries: u64,
    pub subresultant_checks: u64,
    pub poly_gcd_steps: u64,
    pub wiedemann_matvecs: u64,
    pub wiedemann_attempts: u32,
    pub recovered_x: u64,
    pub verified_xg_eq_q: bool,
    pub total_cold_ms: f64,
}

/// Solves `Q = [x]G` on ordinary prime-order `curve` using Kaarelson's fixed-`m=6` dilated
/// short-interval Pure Index Calculus (`T' - nu I` planted-diagonal matrix + low-memory two-pass
/// sparse scalar Wiedemann + Berlekamp-Massey over `F_n` + `[x]G == Q` verification).
pub fn solve_kaarelson_m6_pure_ic(
    curve: &CurveFp,
    g_orig: AffinePt,
    q_orig: AffinePt,
    x_bound: u64,
    seed: u64,
) -> Result<KaarelsonM6PureIcReceipt, String> {
    let t0 = Instant::now();
    curve.assert_rules();
    if g_orig.infinity || !curve.is_on_curve(g_orig) {
        return Err("generator G must be finite on curve".into());
    }
    if q_orig.infinity || !curve.is_on_curve(q_orig) {
        return Err("target Q must be finite on curve".into());
    }
    let n = curve.order_n;
    let mut rng = SplitMix64::new(seed);

    for _outer in 0..16 {
        let mut dc_fb_opt = None;
        for _ in 0..128 {
            let u = rng.uniform_nonzero(curve.p);
            let dc = curve.dilate(u);
            if let Ok(fb) = ShortIntervalFactorBase::enumerate(&dc, x_bound) {
                let f = fb.len();
                let min_fb = 7usize.max((x_bound.div_ceil(2)) as usize);
                if f >= min_fb && (n as u128) > 4u128 * (f as u128) * (f as u128) {
                    dc_fb_opt = Some((dc, fb));
                    break;
                }
            }
        }
        let (dc, fb) =
            dc_fb_opt.ok_or_else(|| "no valid short-interval dilation found".to_string())?;
        let f = fb.len();
        let g_u = dc.map_to_dilated(g_orig);
        let q_u = dc.map_to_dilated(q_orig);
        let vieta6 = ExteriorVietaQuotient6::build(&fb, dc.curve.p);
        let nu = rng.uniform_nonzero(n);

        let mut planted_rows: Vec<Vec<(usize, i64)>> = Vec::with_capacity(f);
        let mut alphas = Vec::with_capacity(f);
        let mut betas = Vec::with_capacity(f);
        let mut oracle_queries = 0u64;
        let mut subres_checks = 0u64;
        let mut gcd_steps = 0u64;

        for r_idx in 0..f {
            let shift_pt = dc.curve.mul(fb.points[r_idx], nu);
            loop {
                oracle_queries += 1;
                if oracle_queries > 200_000 {
                    return Err("Kaarelson m=6 relation collection exceeded query cap".into());
                }
                let alpha = rng.uniform(n);
                let beta = rng.uniform(n);
                let comb = dc
                    .curve
                    .add(dc.curve.mul(g_u, alpha), dc.curve.mul(q_u, beta));
                let target_r = dc.curve.add(shift_pt, comb);
                if let Some(mut terms) = decompose_kaarelson_m6_rr_vieta(
                    &dc.curve,
                    &fb,
                    &vieta6,
                    target_r,
                    &mut subres_checks,
                    &mut gcd_steps,
                ) {
                    terms.push((r_idx, -(nu as i64)));
                    planted_rows.push(terms);
                    alphas.push(alpha);
                    betas.push(beta);
                    break;
                }
            }
        }

        // Target descent row
        let (alpha_tgt, beta_tgt, tgt_terms) = loop {
            oracle_queries += 1;
            if oracle_queries > 250_000 {
                return Err("Kaarelson m=6 target descent exceeded query cap".into());
            }
            let alpha = rng.uniform(n);
            let beta = rng.uniform_nonzero(n);
            let target_r = dc
                .curve
                .add(dc.curve.mul(g_u, alpha), dc.curve.mul(q_u, beta));
            if let Some(terms) = decompose_kaarelson_m6_rr_vieta(
                &dc.curve,
                &fb,
                &vieta6,
                target_r,
                &mut subres_checks,
                &mut gcd_steps,
            ) {
                break (alpha, beta, terms);
            }
        };

        // Build transpose CSR for low-memory two-pass scalar Wiedemann `M^T * w == v_rhs (mod n)`
        let mut cols_csr: Vec<Vec<(usize, u64)>> = vec![Vec::new(); f];
        let mut matrix_nnz = 0usize;
        for (r, entries) in planted_rows.iter().enumerate() {
            let mut merged: Vec<(usize, i64)> = Vec::new();
            for &(c, val) in entries {
                if let Some(pos) = merged.iter().position(|x| x.0 == c) {
                    merged[pos].1 += val;
                } else {
                    merged.push((c, val));
                }
            }
            for (c, val) in merged {
                let v_mod = mod_i128(val as i128, n);
                if v_mod != 0 {
                    cols_csr[c].push((r, v_mod));
                    matrix_nnz += 1;
                }
            }
        }

        let mut v_rhs = vec![0u64; f];
        for (c, sgn) in tgt_terms {
            v_rhs[c] = addm(v_rhs[c], mod_i128(sgn as i128, n), n);
        }

        let nm = n as u128;
        let apply_mt_into = |x: &[u64], out: &mut [u64], mv: &mut u64| {
            *mv += 1;
            for c in 0..f {
                let mut acc = 0u128;
                for &(r, val) in &cols_csr[c] {
                    acc += (val as u128) * (x[r] as u128);
                }
                out[c] = (acc % nm) as u64;
            }
        };

        let mut matvecs = 0u64;
        let mut attempts_used = 0u32;
        let mut w_opt = None;
        if v_rhs.iter().all(|&v| v == 0) {
            attempts_used = 1;
            w_opt = Some(vec![0u64; f]);
        } else {
            let mut bm_ops = 0u64;
            let mut cur = vec![0u64; f];
            let mut nxt = vec![0u64; f];
            let mut seq = Vec::with_capacity(2 * f);
            for attempt in 1..=16u32 {
                attempts_used = attempt;
                let u_vec: Vec<u64> = (0..f).map(|_| rng.uniform(n)).collect();
                cur.copy_from_slice(&v_rhs);
                seq.clear();
                for _ in 0..(2 * f) {
                    let mut dot = 0u128;
                    for i in 0..f {
                        dot += (u_vec[i] as u128) * (cur[i] as u128);
                    }
                    seq.push((dot % nm) as u64);
                    apply_mt_into(&cur, &mut nxt, &mut matvecs);
                    std::mem::swap(&mut cur, &mut nxt);
                }
                let c_poly = berlekamp_massey_mod_n(&seq, n, &mut bm_ops);
                let l = c_poly.len() - 1;
                if l == 0 || c_poly[l] == 0 {
                    continue;
                }
                let mut acc = vec![0u128; f];
                cur.copy_from_slice(&v_rhs);
                for k in 0..l {
                    let coef = c_poly[l - 1 - k] as u128;
                    if coef != 0 {
                        for i in 0..f {
                            acc[i] += coef * (cur[i] as u128);
                        }
                    }
                    if k + 1 < l {
                        apply_mt_into(&cur, &mut nxt, &mut matvecs);
                        std::mem::swap(&mut cur, &mut nxt);
                    }
                }
                let neg_inv = negm(invm(c_poly[l], n), n) as u128;
                let cand: Vec<u64> = acc
                    .into_iter()
                    .map(|v| (((v % nm) * neg_inv) % nm) as u64)
                    .collect();
                apply_mt_into(&cand, &mut nxt, &mut matvecs);
                if nxt == v_rhs {
                    w_opt = Some(cand);
                    break;
                }
            }
        }

        let Some(w_vec) = w_opt else {
            continue;
        };

        let mut w_dot_alpha = 0u64;
        let mut w_dot_beta = 0u64;
        for i in 0..f {
            w_dot_alpha = addm(w_dot_alpha, mulm(w_vec[i], alphas[i], n), n);
            w_dot_beta = addm(w_dot_beta, mulm(w_vec[i], betas[i], n), n);
        }
        let delta_beta = subm(beta_tgt, w_dot_beta, n);
        if delta_beta == 0 {
            continue;
        }
        let recovered_x = mulm(subm(w_dot_alpha, alpha_tgt, n), invm(delta_beta, n), n);
        let verified = curve.mul(g_orig, recovered_x) == q_orig;
        if verified {
            return Ok(KaarelsonM6PureIcReceipt {
                p: curve.p,
                order_n: n,
                j_invariant: curve.j_invariant,
                arity_m: 6,
                dilation_u: dc.u,
                x_bound,
                fb_size: f,
                signed_fb_over_sqrt_n: fb.fb_over_sqrt_n,
                vieta_quotient_dim: vieta6.len(),
                planted_shift_nu: nu,
                matrix_nnz,
                oracle_queries,
                subresultant_checks: subres_checks,
                poly_gcd_steps: gcd_steps,
                wiedemann_matvecs: matvecs,
                wiedemann_attempts: attempts_used,
                recovered_x,
                verified_xg_eq_q: true,
                total_cold_ms: t0.elapsed().as_secs_f64() * 1e3,
            });
        }
    }
    Err("Kaarelson m=6 Pure-IC failed after 16 Las Vegas outer retries".into())
}
