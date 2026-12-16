//! Section 4.1/5.1 normalized Weierstrass form for the ECC2K-130 Koblitz
//! family `y^2 + xy = x^3 + a x^2 + 1`, sending a point `P=(u0,v0)` to
//! `(0,0)` and producing the shifted coefficients `r0`, `s` used by the
//! branch series construction:
//!
//! ```text
//!   x' = x + u0,
//!   y' = y + v0 + ell*(x + u0),
//!   y'^2 + r0 x' y' = x'^3 + s x'^2,
//!   r0 = a1 + 2 ell = 1,   s = a2 + u0 + ell*(1 + ell),
//!   ell = (u0^2 + v0) / u0    (characteristic two).
//! ```

use crate::binary_ecc::f2m::F2mElement;
use crate::cryptanalysis::ecc2k130_l12::F2Ctx;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NormalizedKoblitz {
    pub a2: F2mElement,
    pub b: F2mElement,
    pub r0: F2mElement,
    pub s: F2mElement,
    pub u0: F2mElement,
    pub v0: F2mElement,
    pub ell: F2mElement,
}

impl NormalizedKoblitz {
    /// Build from the curve `y^2 + xy = x^3 + a2 x^2 + b` and a point
    /// `P=(u0,v0)` with `2P != O` (so `u0 != 0` in characteristic two).
    pub fn new(ctx: F2Ctx<'_>, a2: F2mElement, b: F2mElement, u0: F2mElement, v0: F2mElement) -> Result<Self, String> {
        if u0.is_zero() {
            return Err("P has x=0, so 2P=O; normalization requires u0 != 0".into());
        }
        let u02 = ctx.square(&u0);
        // ell = (3u0^2 + 2a2 u0 + a4 - v0)/u0; char 2 with a4=0: (u0^2 + v0)/u0.
        let num = ctx.add(&u02, &v0);
        let ell = ctx.mul(&num, &ctx.inv(&u0));
        let one = ctx.one();
        let r0 = one.clone();
        // s = a2 + 3u0 - ell*(1+ell) = a2 + u0 + ell*(1+ell).
        let one_plus_ell = ctx.add(&one, &ell);
        let s = ctx.add(
            &ctx.add(&a2, &u0),
            &ctx.mul(&ell, &one_plus_ell),
        );
        Ok(Self { a2, b, r0, s, u0, v0, ell })
    }

    /// Map an affine point `(x,y)` into normalized coordinates.
    pub fn map_point(&self, ctx: F2Ctx<'_>, x: &F2mElement, y: &F2mElement) -> (F2mElement, F2mElement) {
        let xp = ctx.add(x, &self.u0);
        let yp = ctx.add(
            &ctx.add(y, &self.v0),
            &ctx.mul(&self.ell, &xp),
        );
        (xp, yp)
    }

    /// Equation check in normalized coordinates:
    /// `y'^2 + r0*x'*y' = x'^3 + s*x'^2`.
    pub fn satisfies_normalized(&self, ctx: F2Ctx<'_>, xp: &F2mElement, yp: &F2mElement) -> bool {
        let lhs = ctx.add(&ctx.square(yp), &ctx.mul(&self.r0, &ctx.mul(xp, yp)));
        let xp2 = ctx.square(xp);
        let rhs = ctx.add(&ctx.mul(&xp2, xp), &ctx.mul(&self.s, &xp2));
        lhs == rhs
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::binary_ecc::f2m::IrreduciblePoly;

    #[test]
    fn normalizes_point_on_koblitz_curve_over_f256() {
        let irr = IrreduciblePoly::deg_8();
        let ctx = F2Ctx { irr: &irr, m: 8 };
        let a2 = F2mElement::zero(8);
        let b = F2mElement::one(8);
        // Find a point with u0 != 0 on y^2+xy=x^3+1.
        let mut found = None;
        for xi in 1u64..256 {
            let x = F2mElement::from_biguint(&num_bigint::BigUint::from(xi), 8);
            for yi in 0u64..256 {
                let y = F2mElement::from_biguint(&num_bigint::BigUint::from(yi), 8);
                let lhs = ctx.add(&ctx.square(&y), &ctx.mul(&x, &y));
                let x3 = ctx.mul(&ctx.square(&x), &x);
                let rhs = ctx.add(&x3, &b);
                if lhs == rhs {
                    found = Some((x, y));
                    break;
                }
            }
            if found.is_some() { break; }
        }
        let (u0, v0) = found.unwrap();
        let norm = NormalizedKoblitz::new(ctx, a2.clone(), b.clone(), u0.clone(), v0.clone()).unwrap();
        let (xp, yp) = norm.map_point(ctx, &u0, &v0);
        assert!(xp.is_zero() && yp.is_zero(), "P maps to (0,0)");
        // Choose another point Q on original curve and check transformed equation.
        let xq = ctx.add(&u0, &ctx.one());
        let mut qy = None;
        for yi in 0u64..256 {
            let y = F2mElement::from_biguint(&num_bigint::BigUint::from(yi), 8);
            let lhs = ctx.add(&ctx.square(&y), &ctx.mul(&xq, &y));
            let rhs = ctx.add(&ctx.mul(&ctx.square(&xq), &xq), &b);
            if lhs == rhs { qy = Some(y); break; }
        }
        if let Some(yq) = qy {
            let (xqp, yqp) = norm.map_point(ctx, &xq, &yq);
            assert!(norm.satisfies_normalized(ctx, &xqp, &yqp));
        }
    }
}
