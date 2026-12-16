//! Section 5.2 truncated formal power series over `F_{2^131}`-style binary
//! fields for the formal ECCSolve construction.
//!
//! Implements the characteristic-two arithmetic of the truncated series ring
//! `K[[T]]/(T^L)` together with the finite theta, lambda, chi and Jacobi
//! product rows used by the formal paper's branch construction.  Sign
//! factors disappear in characteristic two; all sums are truncated at the
//! requested length.

use crate::binary_ecc::f2m::F2mElement;
use crate::cryptanalysis::ecc2k130_l12::F2Ctx;

#[derive(Clone, Debug)]
pub struct F2Series<'a> {
    pub ctx: F2Ctx<'a>,
    pub coeff: Vec<F2mElement>,
}

impl<'a> F2Series<'a> {
    pub fn zero(ctx: F2Ctx<'a>, len: usize) -> Self {
        Self {
            ctx,
            coeff: vec![ctx.zero(); len],
        }
    }

    pub fn one(ctx: F2Ctx<'a>, len: usize) -> Self {
        let mut s = Self::zero(ctx, len);
        if len > 0 {
            s.coeff[0] = ctx.one();
        }
        s
    }

    pub fn constant(ctx: F2Ctx<'a>, len: usize, value: &F2mElement) -> Self {
        let mut s = Self::zero(ctx, len);
        if len > 0 {
            s.coeff[0] = value.clone();
        }
        s
    }

    pub fn from_coeffs(ctx: F2Ctx<'a>, coeff: Vec<F2mElement>) -> Self {
        Self { ctx, coeff }
    }

    pub fn len(&self) -> usize {
        self.coeff.len()
    }

    pub fn is_empty(&self) -> bool {
        self.coeff.is_empty()
    }

    pub fn is_zero(&self) -> bool {
        self.coeff.iter().all(F2mElement::is_zero)
    }

    pub fn add(&self, other: &Self) -> Self {
        debug_assert_eq!(self.coeff.len(), other.coeff.len());
        let coeff = self
            .coeff
            .iter()
            .zip(&other.coeff)
            .map(|(a, b)| self.ctx.add(a, b))
            .collect();
        Self {
            ctx: self.ctx,
            coeff,
        }
    }

    /// Characteristic two: subtraction is addition.
    pub fn sub(&self, other: &Self) -> Self {
        self.add(other)
    }

    pub fn mul(&self, other: &Self) -> Self {
        debug_assert_eq!(self.coeff.len(), other.coeff.len());
        let len = self.len();
        let mut out = vec![self.ctx.zero(); len];
        for i in 0..len {
            if self.coeff[i].is_zero() {
                continue;
            }
            for j in 0..(len - i) {
                if other.coeff[j].is_zero() {
                    continue;
                }
                let term = self.ctx.mul(&self.coeff[i], &other.coeff[j]);
                out[i + j] = self.ctx.add(&out[i + j], &term);
            }
        }
        Self {
            ctx: self.ctx,
            coeff: out,
        }
    }

    pub fn neg(&self) -> Self {
        // -1 = 1 in characteristic two.
        self.clone()
    }

    /// Inverse of a unit series by the finite geometric expansion
    /// `v0^{-1} sum_{j=0}^{L-1} (1 - V/v0)^j`.
    pub fn inv_unit(&self) -> Self {
        let len = self.len();
        assert!(len > 0, "cannot invert an empty series");
        assert!(!self.coeff[0].is_zero(), "series constant term is not a unit");
        let inv0 = self.ctx.inv(&self.coeff[0]);
        let one = Self::one(self.ctx, len);
        // w = 1 + V/v0 has zero constant term in characteristic two.
        let mut scaled = self.clone();
        for c in &mut scaled.coeff {
            *c = self.ctx.mul(c, &inv0);
        }
        let w = one.add(&scaled);
        let mut sum = Self::one(self.ctx, len);
        let mut wpow = Self::one(self.ctx, len);
        for _ in 0..len {
            wpow = wpow.mul(&w);
            sum = sum.add(&wpow);
        }
        for c in &mut sum.coeff {
            *c = self.ctx.mul(c, &inv0);
        }
        sum
    }

    pub fn pow_u64(&self, mut e: u64) -> Self {
        let len = self.len();
        let mut acc = Self::one(self.ctx, len);
        let mut base = self.clone();
        while e > 0 {
            if e & 1 == 1 {
                acc = acc.mul(&base);
            }
            base = base.mul(&base);
            e >>= 1;
        }
        acc
    }

    pub fn pow_i64(&self, e: i64) -> Self {
        if e >= 0 {
            self.pow_u64(e as u64)
        } else {
            let inv = self.inv_unit();
            inv.pow_u64(e.unsigned_abs())
        }
    }

    pub fn scale(&self, field_element: &F2mElement) -> Self {
        let coeff = self
            .coeff
            .iter()
            .map(|c| self.ctx.mul(c, field_element))
            .collect();
        Self {
            ctx: self.ctx,
            coeff,
        }
    }

    pub fn coefficient(&self, i: usize) -> Option<&F2mElement> {
        self.coeff.get(i)
    }
}

fn t_power_terms<'a>(t: &F2Series<'a>, max_exponent: usize) -> Vec<F2Series<'a>> {
    let len = t.len();
    let mut out = Vec::with_capacity(max_exponent + 1);
    out.push(F2Series::one(t.ctx, len));
    for i in 1..=max_exponent {
        let next = out[i - 1].mul(t);
        out.push(next);
    }
    out
}

fn triangular(j: usize) -> usize {
    j * (j + 1) / 2
}

/// `Theta_t(U) = sum_{j>=0} (-1)^j t^{j(j+1)/2}(U^{-j} - U^{j+1})`
/// truncated in characteristic two (signs are 1).
pub fn theta_t<'a>(t: &F2Series<'a>, u: &F2Series<'a>) -> F2Series<'a> {
    let len = t.len();
    let ctx = t.ctx;
    let u_inv = u.inv_unit();
    let mut out = F2Series::zero(ctx, len);
    let mut max_j = 0usize;
    while triangular(max_j) < len {
        max_j += 1;
    }
    let tpowers = t_power_terms(t, len.saturating_sub(1));
    let mut u_pos = u.clone(); // U^1 initially (j=0 -> U^{j+1})
    let mut u_neg = F2Series::one(ctx, len); // U^{-0}
    for j in 0..=max_j {
        let e = triangular(j);
        if e >= len {
            break;
        }
        let bracket = u_neg.add(&u_pos);
        let term = tpowers[e].mul(&bracket);
        out = out.add(&term);
        // Advance U^{-j} -> U^{-(j+1)} and U^{j+1} -> U^{j+2}.
        u_neg = u_neg.mul(&u_inv);
        u_pos = u_pos.mul(u);
    }
    out
}

/// `lambda_t = sum_{j>=0} (2j+1) (-1)^j t^{j(j+1)/2}`; in characteristic
/// two every odd coefficient reduces to one.
pub fn lambda_t<'a>(t: &F2Series<'a>) -> F2Series<'a> {
    let len = t.len();
    let ctx = t.ctx;
    let tpowers = t_power_terms(t, len.saturating_sub(1));
    let mut out = F2Series::zero(ctx, len);
    let mut j = 0usize;
    loop {
        let e = triangular(j);
        if e >= len {
            break;
        }
        out = out.add(&tpowers[e]);
        j += 1;
    }
    out
}

/// `chi_t(U) = chi(U) + sum_{a,b>=1} b t^{ab}(U^b + U^{-b} - 2)`,
/// truncated.  In characteristic two `-2 = 0`; only odd `b` contribute.
pub fn chi_t<'a>(t: &F2Series<'a>, u: &F2Series<'a>) -> F2Series<'a> {
    let len = t.len();
    let ctx = t.ctx;
    let one = F2Series::one(ctx, len);
    let denom = one.add(u);
    let inv_denom = denom.inv_unit();
    let chi0 = u.mul(&inv_denom).mul(&inv_denom);
    let mut out = chi0;
    let tpowers = t_power_terms(t, len.saturating_sub(1));
    let u_inv = u.inv_unit();
    let mut u_pos = u.clone();
    let mut u_neg = u_inv.clone();
    for b in 1..len {
        let bracket = u_pos.add(&u_neg);
        if b % 2 == 1 {
            for a in 1..len {
                let e = a * b;
                if e >= len {
                    break;
                }
                let term = tpowers[e].mul(&bracket);
                out = out.add(&term);
            }
        }
        u_pos = u_pos.mul(u);
        u_neg = u_neg.mul(&u_inv);
    }
    out
}

/// Finite Jacobi product row `G_1(U) = prod_{j=1}^{K}(1 - t^j)(1 - t^j U)(1 - t^j U^{-1})`
/// in characteristic two, with `K = len-1`.
pub fn jacobi_g1<'a>(t: &F2Series<'a>, u: &F2Series<'a>) -> F2Series<'a> {
    let len = t.len();
    let ctx = t.ctx;
    let one = F2Series::one(ctx, len);
    let u_inv = u.inv_unit();
    let tpowers = t_power_terms(t, len.saturating_sub(1));
    let mut out = one.clone();
    for j in 1..len {
        let tj = &tpowers[j];
        let factor0 = one.add(tj);
        let factor1 = one.add(&tj.mul(u));
        let factor2 = one.add(&tj.mul(&u_inv));
        out = out.mul(&factor0).mul(&factor1).mul(&factor2);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::binary_ecc::f2m::IrreduciblePoly;

    #[test]
    fn series_inverse_and_theta_specialize_at_t_zero() {
        let irr = IrreduciblePoly::deg_8();
        let ctx = F2Ctx {
            irr: &irr,
            m: 8,
        };
        let len = 6;
        let z = F2mElement::z(8);
        let u = F2Series::constant(ctx, len, &z);
        let inv = u.inv_unit();
        assert!(u.mul(&inv).coeff[0] == ctx.one());
        for i in 1..len {
            assert!(u.mul(&inv).coeff[i].is_zero());
        }

        let mut t = F2Series::zero(ctx, len);
        t.coeff[1] = ctx.one();
        let theta = theta_t(&t, &u);
        // At T=0, theta_t(U) = 1 + U.
        assert!(theta.coeff[0] == ctx.one().add(&z));
        let lam = lambda_t(&t);
        assert!(lam.coeff[0] == ctx.one());
        let chi = chi_t(&t, &u);
        let one_plus_u = F2Series::one(ctx, len).add(&u);
        let expected0 = u
            .mul(&one_plus_u.inv_unit())
            .mul(&one_plus_u.inv_unit());
        assert!(chi.coeff[0] == expected0.coeff[0]);
    }
}
