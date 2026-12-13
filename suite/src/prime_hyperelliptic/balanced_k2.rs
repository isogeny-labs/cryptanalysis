//! Balanced divisor arithmetic for split genus-two curves over an exact
//! quadratic extension field.
//!
//! The supported model is
//!
//! ```text
//! C / K : y^2 = f(x),
//! K = GF(p)[t]/(t^2 + c1*t + c0),
//! deg(f) = 6,
//! ```
//!
//! where `p` is odd and `f` is monic and squarefree.  The two rational
//! points at infinity are labelled by `y/x^3 = +1` and `y/x^3 = -1`.
//! A canonical `(u,v,n_plus)` represents
//!
//! ```text
//! div(u,y-v)_affine
//!   + n_plus * infinity_plus
//!   + (2-deg(u)-n_plus) * infinity_minus
//!   - (infinity_plus + infinity_minus).
//! ```
//!
//! This is deliberately separate from both the prime-field balanced backend
//! and the odd-degree, one-infinity Mumford backend.  Every polynomial keeps
//! the exact recorded quadratic basis, and every checked divisor operation
//! revalidates both the field and the curve equation.  Exhaustive enumeration
//! is a toy-field reference routine restricted to characteristics five and
//! seven; failure of enumeration is not a nonexistence result.

use super::extension_field::{
    QuadraticElement, QuadraticField, QuadraticFieldError, QuadraticPoly,
};
use num_bigint::BigUint;
use std::fmt;

/// Largest field cardinality accepted by the exhaustive reference routine.
/// Arithmetic itself has no such restriction.
pub const MAX_BALANCED_K2_ENUMERATION_ORDER: u64 = 49;

/// Checked-construction or checked-arithmetic failure for the split-sextic
/// quadratic-extension model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BalancedK2Error {
    QuadraticField(QuadraticFieldError),
    CurvePolynomialFieldMismatch,
    CurvePolynomialNotCanonical,
    CurveDegreeMismatch { actual: Option<usize> },
    CurvePolynomialNotMonic,
    CurvePolynomialNotSquarefree,
    InfinityPolynomialMismatch { branch: &'static str },
    CoordinateNotCanonical { coordinate: &'static str },
    PointNotOnCurve,
    DivisorCurveMismatch,
    DivisorPolynomialFieldMismatch { component: &'static str },
    NonCanonicalPolynomial { component: &'static str },
    DivisorUIsZero,
    DivisorUNotMonic,
    DivisorDegreeTooLarge { degree: usize },
    DivisorVNotReduced { v_degree: usize, u_degree: usize },
    InfinityCountOutOfRange { degree: usize, n_plus: u32 },
    DivisorEquationMismatch,
    NonExactDivision { stage: &'static str },
    ReductionProducedZero,
    ReductionOutsideCanonicalRange { support_degree: usize, n_plus: i64 },
    EnumerationUnsupportedCharacteristic { characteristic: u64 },
}

impl fmt::Display for BalancedK2Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QuadraticField(error) => write!(out, "quadratic-field arithmetic failed: {error}"),
            Self::CurvePolynomialFieldMismatch => {
                write!(out, "curve polynomial uses a different recorded quadratic field")
            }
            Self::CurvePolynomialNotCanonical => {
                write!(out, "curve polynomial is not canonically encoded")
            }
            Self::CurveDegreeMismatch { actual } => write!(
                out,
                "split genus-two curve polynomial must have degree 6, got {actual:?}"
            ),
            Self::CurvePolynomialNotMonic => write!(out, "curve polynomial is not monic"),
            Self::CurvePolynomialNotSquarefree => {
                write!(out, "curve polynomial is not squarefree")
            }
            Self::InfinityPolynomialMismatch { branch } => write!(
                out,
                "stored polynomial part at infinity on the {branch} branch does not match the sextic"
            ),
            Self::CoordinateNotCanonical { coordinate } => {
                write!(out, "point coordinate {coordinate} is not canonical")
            }
            Self::PointNotOnCurve => write!(out, "point is not on the curve"),
            Self::DivisorCurveMismatch => write!(out, "divisor belongs to a different exact curve"),
            Self::DivisorPolynomialFieldMismatch { component } => write!(
                out,
                "divisor polynomial {component} uses a different recorded quadratic field"
            ),
            Self::NonCanonicalPolynomial { component } => {
                write!(out, "divisor polynomial {component} is not canonical")
            }
            Self::DivisorUIsZero => write!(out, "balanced divisor u polynomial is zero"),
            Self::DivisorUNotMonic => write!(out, "balanced divisor u polynomial is not monic"),
            Self::DivisorDegreeTooLarge { degree } => {
                write!(out, "balanced divisor u degree {degree} exceeds genus two")
            }
            Self::DivisorVNotReduced {
                v_degree,
                u_degree,
            } => write!(
                out,
                "balanced divisor v degree {v_degree} is not below u degree {u_degree}"
            ),
            Self::InfinityCountOutOfRange { degree, n_plus } => write!(
                out,
                "balanced infinity count {n_plus} exceeds 2 - support degree {degree}"
            ),
            Self::DivisorEquationMismatch => {
                write!(out, "balanced divisor u does not divide v^2-f")
            }
            Self::NonExactDivision { stage } => {
                write!(out, "non-exact polynomial division during {stage}")
            }
            Self::ReductionProducedZero => {
                write!(out, "balanced reduction produced zero support")
            }
            Self::ReductionOutsideCanonicalRange {
                support_degree,
                n_plus,
            } => write!(
                out,
                "balanced reduction ended at degree {support_degree}, infinity count {n_plus}"
            ),
            Self::EnumerationUnsupportedCharacteristic { characteristic } => write!(
                out,
                "balanced quadratic-field enumeration supports only p=5 or p=7, not p={characteristic}"
            ),
        }
    }
}

impl std::error::Error for BalancedK2Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::QuadraticField(error) => Some(error),
            _ => None,
        }
    }
}

impl From<QuadraticFieldError> for BalancedK2Error {
    fn from(error: QuadraticFieldError) -> Self {
        Self::QuadraticField(error)
    }
}

/// `C : y^2=f(x)` for a monic squarefree sextic over an exact `GF(p^2)`
/// polynomial basis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitHyperellipticCurveK2 {
    pub field: QuadraticField,
    pub f: QuadraticPoly,
    infinity_polynomial_plus: QuadraticPoly,
    infinity_polynomial_minus: QuadraticPoly,
}

impl SplitHyperellipticCurveK2 {
    /// Checked construction without changing the supplied field basis.
    pub fn try_new(field: QuadraticField, f: QuadraticPoly) -> Result<Self, BalancedK2Error> {
        let infinity_polynomial_plus = polynomial_part_at_infinity(&field, &f)?;
        let infinity_polynomial_minus = infinity_polynomial_plus.neg()?;
        let curve = Self {
            field,
            f,
            infinity_polynomial_plus,
            infinity_polynomial_minus,
        };
        curve.validate()?;
        Ok(curve)
    }

    /// Recheck exact field identity, smoothness, and both infinity branches.
    pub fn validate(&self) -> Result<(), BalancedK2Error> {
        if self.f.field() != &self.field {
            return Err(BalancedK2Error::CurvePolynomialFieldMismatch);
        }
        if self.f.validate().is_err() {
            return Err(BalancedK2Error::CurvePolynomialNotCanonical);
        }
        if self.f.degree() != Some(6) {
            return Err(BalancedK2Error::CurveDegreeMismatch {
                actual: self.f.degree(),
            });
        }
        if self.f.lead() != self.field.one() {
            return Err(BalancedK2Error::CurvePolynomialNotMonic);
        }
        let derivative = self.f.derivative()?;
        if self.f.gcd(&derivative)?.degree() != Some(0) {
            return Err(BalancedK2Error::CurvePolynomialNotSquarefree);
        }

        let expected_plus = polynomial_part_at_infinity(&self.field, &self.f)?;
        if self.infinity_polynomial_plus != expected_plus {
            return Err(BalancedK2Error::InfinityPolynomialMismatch { branch: "+" });
        }
        if self.infinity_polynomial_minus != expected_plus.neg()? {
            return Err(BalancedK2Error::InfinityPolynomialMismatch { branch: "-" });
        }
        Ok(())
    }

    /// Compatibility accessor for the `+` branch polynomial part.
    pub fn infinity_polynomial(&self) -> &QuadraticPoly {
        &self.infinity_polynomial_plus
    }

    /// The unique monic cubic `G_+` with `deg(f-G_+^2)<=2`.
    pub fn infinity_polynomial_plus(&self) -> &QuadraticPoly {
        &self.infinity_polynomial_plus
    }

    /// `G_-=-G_+`, the polynomial part on the other infinity branch.
    pub fn infinity_polynomial_minus(&self) -> &QuadraticPoly {
        &self.infinity_polynomial_minus
    }

    /// Checked affine membership in this exact coefficient representation.
    pub fn checked_is_on_curve(
        &self,
        x: &QuadraticElement,
        y: &QuadraticElement,
    ) -> Result<bool, BalancedK2Error> {
        self.validate()?;
        self.field
            .validate_element(*x)
            .map_err(|_| BalancedK2Error::CoordinateNotCanonical { coordinate: "x" })?;
        self.field
            .validate_element(*y)
            .map_err(|_| BalancedK2Error::CoordinateNotCanonical { coordinate: "y" })?;
        Ok(self.field.square(*y)? == self.f.eval(*x)?)
    }

    /// Enumerate every canonical balanced class over `GF(5^2)` or `GF(7^2)`.
    /// This is a deterministic reference routine, not a scalable order
    /// algorithm.
    pub fn enumerate_reduced_divisors(&self) -> Result<Vec<BalancedDivisorK2>, BalancedK2Error> {
        self.validate()?;
        let characteristic = self.field.characteristic();
        if characteristic != 5 && characteristic != 7 {
            return Err(BalancedK2Error::EnumerationUnsupportedCharacteristic { characteristic });
        }
        let elements = self
            .field
            .enumerate_bounded(MAX_BALANCED_K2_ENUMERATION_ORDER)?;
        let one = self.field.one();
        let two = self.field.from_base(2);
        let mut classes = Vec::new();

        for n_plus in 0..=2 {
            classes.push(BalancedDivisorK2::try_from_polynomials(
                self,
                QuadraticPoly::one(self.field.clone()),
                QuadraticPoly::zero(self.field.clone()),
                n_plus,
            )?);
        }

        // For u=x+u0, the divisor equation is f(-u0)=v0^2.  The accepted
        // triples are still passed through the general checked constructor.
        for u0 in elements.iter().copied() {
            let root = self.field.neg(u0)?;
            let f_at_root = self.f.eval(root)?;
            let u = self.poly(vec![u0, one])?;
            for v0 in elements.iter().copied() {
                if self.field.square(v0)? != f_at_root {
                    continue;
                }
                let v = self.poly(vec![v0])?;
                for n_plus in 0..=1 {
                    classes.push(BalancedDivisorK2::try_from_polynomials(
                        self,
                        u.clone(),
                        v.clone(),
                        n_plus,
                    )?);
                }
            }
        }

        // For u=x^2+u1*x+u0 and v=v0+v1*x, reduce v^2 with
        // x^2=-u1*x-u0.  This avoids millions of temporary polynomials for
        // the p=7 reference run; the general constructor independently
        // verifies every accepted triple by polynomial division.
        for u0 in elements.iter().copied() {
            for u1 in elements.iter().copied() {
                let u = self.poly(vec![u0, u1, one])?;
                let f_remainder = self.f.rem(&u)?;
                for v0 in elements.iter().copied() {
                    let v0_squared = self.field.square(v0)?;
                    for v1 in elements.iter().copied() {
                        let v1_squared = self.field.square(v1)?;
                        let constant = self
                            .field
                            .sub(v0_squared, self.field.mul(u0, v1_squared)?)?;
                        let linear = self.field.sub(
                            self.field.mul(two, self.field.mul(v0, v1)?)?,
                            self.field.mul(u1, v1_squared)?,
                        )?;
                        if f_remainder.coeff(0) != constant || f_remainder.coeff(1) != linear {
                            continue;
                        }
                        classes.push(BalancedDivisorK2::try_from_polynomials(
                            self,
                            u.clone(),
                            self.poly(vec![v0, v1])?,
                            0,
                        )?);
                    }
                }
            }
        }
        Ok(classes)
    }

    fn poly(&self, coefficients: Vec<QuadraticElement>) -> Result<QuadraticPoly, BalancedK2Error> {
        Ok(QuadraticPoly::from_coeffs(
            coefficients,
            self.field.clone(),
        )?)
    }

    fn exact_divide(
        &self,
        numerator: &QuadraticPoly,
        denominator: &QuadraticPoly,
        stage: &'static str,
    ) -> Result<QuadraticPoly, BalancedK2Error> {
        let (quotient, remainder) = numerator.divrem(denominator)?;
        if !remainder.is_zero() {
            return Err(BalancedK2Error::NonExactDivision { stage });
        }
        Ok(quotient)
    }

    /// Semireduced affine Cantor composition.  The caller applies the
    /// infinity counter adjustment before reduction.
    fn compose_affine(
        &self,
        left: &BalancedDivisorK2,
        right: &BalancedDivisorK2,
    ) -> Result<(QuadraticPoly, QuadraticPoly, usize), BalancedK2Error> {
        let (d1, e1, e2) = left.u.ext_gcd(&right.u)?;
        let v_sum = left.v.add(&right.v)?;
        let (d, c1, c2) = d1.ext_gcd(&v_sum)?;
        let u_product = left.u.mul(&right.u)?;
        let d_squared = d.mul(&d)?;
        let u = self.exact_divide(
            &u_product,
            &d_squared,
            "balanced K2 Cantor composition u1*u2/d^2",
        )?;

        let term_one = c1.mul(&e1)?.mul(&left.u)?.mul(&right.v)?;
        let term_two = c1.mul(&e2)?.mul(&right.u)?.mul(&left.v)?;
        let vv_plus_f = left.v.mul(&right.v)?.add(&self.f)?;
        let term_three = c2.mul(&vv_plus_f)?;
        let numerator = term_one.add(&term_two)?.add(&term_three)?;
        let divided = self.exact_divide(
            &numerator,
            &d,
            "balanced K2 Cantor composition v numerator/d",
        )?;
        let v = divided.rem(&u)?;
        Ok((u, v, d.degree().unwrap_or(0)))
    }

    fn reduce_semireduced(
        &self,
        u: QuadraticPoly,
        v: QuadraticPoly,
        n_plus: i64,
    ) -> Result<BalancedDivisorK2, BalancedK2Error> {
        let degree = u.degree().ok_or(BalancedK2Error::ReductionProducedZero)?;
        if degree <= 2 && n_plus >= 0 && n_plus <= 2 - degree as i64 {
            return BalancedDivisorK2::try_from_polynomials(self, u, v, n_plus as u32);
        }
        if degree > 4 {
            return Err(BalancedK2Error::ReductionOutsideCanonicalRange {
                support_degree: degree,
                n_plus,
            });
        }

        let line = if degree == 4 {
            v
        } else {
            let branch = if n_plus >= 0 {
                &self.infinity_polynomial_plus
            } else {
                &self.infinity_polynomial_minus
            };
            let correction = v.sub(branch)?.rem(&u)?;
            branch.add(&correction)?
        };
        let line_squared = line.mul(&line)?;
        let numerator = self.f.sub(&line_squared)?;
        let total_degree = numerator
            .degree()
            .ok_or(BalancedK2Error::ReductionProducedZero)?;
        let raw = self.exact_divide(
            &numerator,
            &u,
            "balanced K2 composition and reduction at infinity",
        )?;
        if raw.is_zero() {
            return Err(BalancedK2Error::ReductionProducedZero);
        }
        let next_u = raw.monic()?;
        let next_degree = next_u
            .degree()
            .ok_or(BalancedK2Error::ReductionProducedZero)?;

        let valuation_at_plus = if line.coeff(3) == self.field.one() {
            3 - total_degree as i64
        } else {
            -3
        };
        let next_n_plus = n_plus - valuation_at_plus - next_degree as i64;
        if next_degree > 2 || next_n_plus < 0 || next_n_plus > 2 - next_degree as i64 {
            return Err(BalancedK2Error::ReductionOutsideCanonicalRange {
                support_degree: next_degree,
                n_plus: next_n_plus,
            });
        }
        let next_v = line.neg()?.rem(&next_u)?;
        BalancedDivisorK2::try_from_polynomials(self, next_u, next_v, next_n_plus as u32)
    }
}

/// Canonical balanced genus-two divisor `(u,v,n_plus)` over an exact
/// quadratic field and curve equation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BalancedDivisorK2 {
    curve_field: QuadraticField,
    curve_f: QuadraticPoly,
    pub u: QuadraticPoly,
    pub v: QuadraticPoly,
    pub n_plus: u32,
}

impl BalancedDivisorK2 {
    pub fn try_from_polynomials(
        curve: &SplitHyperellipticCurveK2,
        u: QuadraticPoly,
        v: QuadraticPoly,
        n_plus: u32,
    ) -> Result<Self, BalancedK2Error> {
        let divisor = Self {
            curve_field: curve.field.clone(),
            curve_f: curve.f.clone(),
            u,
            v,
            n_plus,
        };
        divisor.validate(curve)?;
        Ok(divisor)
    }

    /// The identity `(1,0,1)`.
    pub fn try_identity(curve: &SplitHyperellipticCurveK2) -> Result<Self, BalancedK2Error> {
        Self::try_from_polynomials(
            curve,
            QuadraticPoly::one(curve.field.clone()),
            QuadraticPoly::zero(curve.field.clone()),
            1,
        )
    }

    /// The class `infinity_plus-infinity_minus`, represented by `(1,0,2)`.
    pub fn try_infinity_difference(
        curve: &SplitHyperellipticCurveK2,
    ) -> Result<Self, BalancedK2Error> {
        Self::try_from_polynomials(
            curve,
            QuadraticPoly::one(curve.field.clone()),
            QuadraticPoly::zero(curve.field.clone()),
            2,
        )
    }

    /// Construct a degree-one class from an affine point.  `n_plus` selects
    /// which infinity point completes the balanced effective divisor.
    pub fn try_from_point(
        curve: &SplitHyperellipticCurveK2,
        x: &QuadraticElement,
        y: &QuadraticElement,
        n_plus: u32,
    ) -> Result<Self, BalancedK2Error> {
        if !curve.checked_is_on_curve(x, y)? {
            return Err(BalancedK2Error::PointNotOnCurve);
        }
        let constant = curve.field.neg(*x)?;
        Self::try_from_polynomials(
            curve,
            QuadraticPoly::from_coeffs(vec![constant, curve.field.one()], curve.field.clone())?,
            QuadraticPoly::constant(*y, curve.field.clone())?,
            n_plus,
        )
    }

    /// Revalidate exact curve binding, canonicality, infinity accounting,
    /// and the Mumford divisibility equation.
    pub fn validate(&self, curve: &SplitHyperellipticCurveK2) -> Result<(), BalancedK2Error> {
        curve.validate()?;
        if self.curve_field != curve.field || self.curve_f != curve.f {
            return Err(BalancedK2Error::DivisorCurveMismatch);
        }
        for (component, polynomial) in [("u", &self.u), ("v", &self.v)] {
            if polynomial.field() != &curve.field {
                return Err(BalancedK2Error::DivisorPolynomialFieldMismatch { component });
            }
            if polynomial.validate().is_err() {
                return Err(BalancedK2Error::NonCanonicalPolynomial { component });
            }
        }
        let degree = self.u.degree().ok_or(BalancedK2Error::DivisorUIsZero)?;
        if self.u.lead() != curve.field.one() {
            return Err(BalancedK2Error::DivisorUNotMonic);
        }
        if degree > 2 {
            return Err(BalancedK2Error::DivisorDegreeTooLarge { degree });
        }
        if let Some(v_degree) = self.v.degree() {
            if degree == 0 || v_degree >= degree {
                return Err(BalancedK2Error::DivisorVNotReduced {
                    v_degree,
                    u_degree: degree,
                });
            }
        }
        if usize::try_from(self.n_plus).unwrap_or(usize::MAX) + degree > 2 {
            return Err(BalancedK2Error::InfinityCountOutOfRange {
                degree,
                n_plus: self.n_plus,
            });
        }
        let v_squared = self.v.mul(&self.v)?;
        if !curve.f.sub(&v_squared)?.rem(&self.u)?.is_zero() {
            return Err(BalancedK2Error::DivisorEquationMismatch);
        }
        Ok(())
    }

    pub fn is_identity(&self) -> bool {
        self.u == QuadraticPoly::one(self.curve_field.clone())
            && self.v.is_zero()
            && self.n_plus == 1
    }

    pub fn checked_eq(
        &self,
        other: &Self,
        curve: &SplitHyperellipticCurveK2,
    ) -> Result<bool, BalancedK2Error> {
        self.validate(curve)?;
        other.validate(curve)?;
        Ok(self == other)
    }

    pub fn checked_neg(&self, curve: &SplitHyperellipticCurveK2) -> Result<Self, BalancedK2Error> {
        self.validate(curve)?;
        let degree = self.u.degree().expect("validated nonzero u");
        Self::try_from_polynomials(
            curve,
            self.u.clone(),
            self.v.neg()?.rem(&self.u)?,
            (2 - degree) as u32 - self.n_plus,
        )
    }

    pub fn checked_add(
        &self,
        other: &Self,
        curve: &SplitHyperellipticCurveK2,
    ) -> Result<Self, BalancedK2Error> {
        self.validate(curve)?;
        other.validate(curve)?;
        let (u, v, removed_degree) = curve.compose_affine(self, other)?;
        let n_plus = i64::from(self.n_plus) + i64::from(other.n_plus) + removed_degree as i64 - 1;
        curve.reduce_semireduced(u, v, n_plus)
    }

    pub fn checked_scalar_mul(
        &self,
        scalar: &BigUint,
        curve: &SplitHyperellipticCurveK2,
    ) -> Result<Self, BalancedK2Error> {
        self.validate(curve)?;
        let mut accumulator = Self::try_identity(curve)?;
        let mut addend = self.clone();
        for bit in 0..scalar.bits() {
            if scalar.bit(bit) {
                accumulator = accumulator.checked_add(&addend, curve)?;
            }
            if bit + 1 < scalar.bits() {
                addend = addend.checked_add(&addend, curve)?;
            }
        }
        Ok(accumulator)
    }
}

fn polynomial_part_at_infinity(
    field: &QuadraticField,
    f: &QuadraticPoly,
) -> Result<QuadraticPoly, BalancedK2Error> {
    if f.field() != field {
        return Err(BalancedK2Error::CurvePolynomialFieldMismatch);
    }
    if f.validate().is_err() {
        return Err(BalancedK2Error::CurvePolynomialNotCanonical);
    }
    if f.degree() != Some(6) {
        return Err(BalancedK2Error::CurveDegreeMismatch { actual: f.degree() });
    }
    if f.lead() != field.one() {
        return Err(BalancedK2Error::CurvePolynomialNotMonic);
    }

    let inverse_two = field
        .inverse(field.from_base(2))?
        .ok_or(BalancedK2Error::InfinityPolynomialMismatch { branch: "+" })?;
    let c2 = field.mul(f.coeff(5), inverse_two)?;
    let c1 = field.mul(field.sub(f.coeff(4), field.square(c2)?)?, inverse_two)?;
    let twice_c2_c1 = field.mul(field.from_base(2), field.mul(c2, c1)?)?;
    let c0 = field.mul(field.sub(f.coeff(3), twice_c2_c1)?, inverse_two)?;
    let polynomial = QuadraticPoly::from_coeffs(vec![c0, c1, c2, field.one()], field.clone())?;
    let difference = f.sub(&polynomial.mul(&polynomial)?)?;
    if difference.degree().is_some_and(|degree| degree > 2) {
        return Err(BalancedK2Error::InfinityPolynomialMismatch { branch: "+" });
    }
    Ok(polynomial)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn poly(field: &QuadraticField, coefficients: Vec<QuadraticElement>) -> QuadraticPoly {
        QuadraticPoly::from_coeffs(coefficients, field.clone()).unwrap()
    }

    fn simple_sextic(field: &QuadraticField) -> QuadraticPoly {
        let mut coefficients = vec![field.zero(); 7];
        coefficients[0] = field.one();
        coefficients[6] = field.one();
        poly(field, coefficients)
    }

    fn generic_f5_curve() -> SplitHyperellipticCurveK2 {
        let field = QuadraticField::try_new(5, [2, 0]).unwrap();
        // x^6+x^5+x^4+2*x^3+x.  It is squarefree and has a nontrivial
        // polynomial part at both infinities.
        let coefficients = [0, 1, 0, 2, 1, 1, 1]
            .into_iter()
            .map(|value| field.from_base(value))
            .collect();
        SplitHyperellipticCurveK2::try_new(field.clone(), poly(&field, coefficients)).unwrap()
    }

    fn f7_curve() -> SplitHyperellipticCurveK2 {
        let field = QuadraticField::try_new(7, [1, 0]).unwrap();
        SplitHyperellipticCurveK2::try_new(field.clone(), simple_sextic(&field)).unwrap()
    }

    fn key(divisor: &BalancedDivisorK2) -> (Vec<QuadraticElement>, Vec<QuadraticElement>, u32) {
        (
            divisor.u.coefficients().to_vec(),
            divisor.v.coefficients().to_vec(),
            divisor.n_plus,
        )
    }

    /// Independent order control for fixtures whose coefficients lie in the
    /// prime subfield.  Point counts over F_p and F_{p^2} determine the
    /// genus-two L-polynomial over F_p, from which this computes L_2(1).
    fn jacobian_order_from_point_counts(curve: &SplitHyperellipticCurveK2) -> usize {
        let p = curve.field.characteristic() as i128;
        let base_elements = (0..curve.field.characteristic())
            .map(|value| curve.field.from_base(value))
            .collect::<Vec<_>>();
        let extension_elements = curve
            .field
            .enumerate_bounded(MAX_BALANCED_K2_ENUMERATION_ORDER)
            .unwrap();
        let count = |elements: &[QuadraticElement]| -> i128 {
            2 + elements
                .iter()
                .flat_map(|x| elements.iter().map(move |y| (*x, *y)))
                .filter(|(x, y)| curve.field.square(*y).unwrap() == curve.f.eval(*x).unwrap())
                .count() as i128
        };
        let n1 = count(&base_elements);
        let n2 = count(&extension_elements);
        let trace = p + 1 - n1;
        let e2 = (n2 - p * p - 1 + trace * trace) / 2;
        let trace_squared_frobenius = trace * trace - 2 * e2;
        let e2_squared_frobenius = e2 * e2 - 2 * p * trace * trace + 2 * p * p;
        let q = p * p;
        (1 - trace_squared_frobenius + e2_squared_frobenius - q * trace_squared_frobenius + q * q)
            as usize
    }

    #[test]
    fn gf25_enumeration_is_closed_under_every_pair_sum_and_inverse() {
        let curve = generic_f5_curve();
        assert_eq!(
            curve.infinity_polynomial_plus().neg().unwrap(),
            *curve.infinity_polynomial_minus()
        );
        let remainder = curve
            .f
            .sub(
                &curve
                    .infinity_polynomial_plus()
                    .mul(curve.infinity_polynomial_plus())
                    .unwrap(),
            )
            .unwrap();
        assert!(remainder.degree().is_none_or(|degree| degree <= 2));

        let classes = curve.enumerate_reduced_divisors().unwrap();
        // Independent point counts and the genus-two L-polynomial give 640.
        assert_eq!(jacobian_order_from_point_counts(&curve), 640);
        assert_eq!(classes.len(), 640);
        let keys = classes.iter().map(key).collect::<BTreeSet<_>>();
        assert_eq!(keys.len(), classes.len());
        let identity = BalancedDivisorK2::try_identity(&curve).unwrap();

        for left in &classes {
            left.validate(&curve).unwrap();
            let inverse = left.checked_neg(&curve).unwrap();
            assert!(keys.contains(&key(&inverse)));
            assert_eq!(left.checked_add(&inverse, &curve).unwrap(), identity);
            for right in &classes {
                let sum = left.checked_add(right, &curve).unwrap();
                assert!(keys.contains(&key(&sum)));
            }
        }
    }

    #[test]
    fn gf25_shared_repeated_ramified_infinity_and_associativity_cases() {
        let curve = generic_f5_curve();
        let classes = curve.enumerate_reduced_divisors().unwrap();
        let identity = BalancedDivisorK2::try_identity(&curve).unwrap();
        let delta = BalancedDivisorK2::try_infinity_difference(&curve).unwrap();
        assert_ne!(delta, identity);
        delta
            .checked_add(&delta.checked_neg(&curve).unwrap(), &curve)
            .unwrap()
            .validate(&curve)
            .unwrap();

        let mut shared = None;
        for (index, left) in classes.iter().enumerate() {
            for right in &classes[index + 1..] {
                if left.u == right.u {
                    shared = Some((left, right));
                    break;
                }
            }
            if shared.is_some() {
                break;
            }
        }
        let (left, right) = shared.expect("GF(25) fixture has shared support classes");
        left.checked_add(right, &curve)
            .unwrap()
            .validate(&curve)
            .unwrap();

        // f(0)=0 on the generic fixture, so (0,0) is ramified.  Doubling it
        // exercises repeated support and the non-coprime Cantor branch.
        let ramified =
            BalancedDivisorK2::try_from_point(&curve, &curve.field.zero(), &curve.field.zero(), 0)
                .unwrap();
        ramified
            .checked_add(&ramified, &curve)
            .unwrap()
            .validate(&curve)
            .unwrap();

        for (index, a) in classes.iter().enumerate() {
            let b = &classes[(17 * index + 9) % classes.len()];
            let c = &classes[(31 * index + 11) % classes.len()];
            assert_eq!(
                a.checked_add(b, &curve)
                    .unwrap()
                    .checked_add(c, &curve)
                    .unwrap(),
                a.checked_add(&b.checked_add(c, &curve).unwrap(), &curve)
                    .unwrap()
            );
            let triple = a
                .checked_add(a, &curve)
                .unwrap()
                .checked_add(a, &curve)
                .unwrap();
            assert_eq!(
                a.checked_scalar_mul(&BigUint::from(3u32), &curve).unwrap(),
                triple
            );
        }
    }

    #[test]
    fn gf49_exhaustive_enumeration_and_sampled_group_law() {
        let curve = f7_curve();
        let classes = curve.enumerate_reduced_divisors().unwrap();
        assert_eq!(jacobian_order_from_point_counts(&curve), 2_304);
        assert_eq!(classes.len(), 2_304);
        let keys = classes.iter().map(key).collect::<BTreeSet<_>>();
        assert_eq!(keys.len(), classes.len());
        let identity = BalancedDivisorK2::try_identity(&curve).unwrap();
        for (index, left) in classes.iter().enumerate() {
            let inverse = left.checked_neg(&curve).unwrap();
            assert!(keys.contains(&key(&inverse)));
            assert_eq!(left.checked_add(&inverse, &curve).unwrap(), identity);

            for multiplier in [1usize, 13, 71] {
                let right = &classes[(multiplier * index + 5) % classes.len()];
                let sum = left.checked_add(right, &curve).unwrap();
                assert!(keys.contains(&key(&sum)));
            }
            let b = &classes[(19 * index + 3) % classes.len()];
            let c = &classes[(43 * index + 7) % classes.len()];
            assert_eq!(
                left.checked_add(b, &curve)
                    .unwrap()
                    .checked_add(c, &curve)
                    .unwrap(),
                left.checked_add(&b.checked_add(c, &curve).unwrap(), &curve)
                    .unwrap()
            );
        }
    }

    #[test]
    fn malformed_and_foreign_inputs_fail_closed() {
        let curve = generic_f5_curve();
        let field = curve.field.clone();
        let foreign_field = QuadraticField::try_new(5, [1, 1]).unwrap();
        assert_eq!(
            SplitHyperellipticCurveK2::try_new(field.clone(), simple_sextic(&foreign_field),)
                .unwrap_err(),
            BalancedK2Error::CurvePolynomialFieldMismatch
        );

        let mut nonmonic_coefficients = vec![field.zero(); 7];
        nonmonic_coefficients[0] = field.one();
        nonmonic_coefficients[6] = field.element(0, 1).unwrap();
        assert_eq!(
            SplitHyperellipticCurveK2::try_new(field.clone(), poly(&field, nonmonic_coefficients),)
                .unwrap_err(),
            BalancedK2Error::CurvePolynomialNotMonic
        );

        let repeated = poly(
            &field,
            vec![field.one(), field.zero(), field.zero(), field.one()],
        );
        let repeated_square = repeated.mul(&repeated).unwrap();
        assert_eq!(
            SplitHyperellipticCurveK2::try_new(field.clone(), repeated_square).unwrap_err(),
            BalancedK2Error::CurvePolynomialNotSquarefree
        );

        assert!(BalancedDivisorK2::try_from_polynomials(
            &curve,
            QuadraticPoly::one(field.clone()),
            QuadraticPoly::zero(field.clone()),
            3,
        )
        .is_err());
        assert_eq!(
            BalancedDivisorK2::try_from_point(&curve, &field.zero(), &field.one(), 0,).unwrap_err(),
            BalancedK2Error::PointNotOnCurve
        );
        assert_eq!(
            curve
                .checked_is_on_curve(&QuadraticElement { c0: 5, c1: 0 }, &field.zero(),)
                .unwrap_err(),
            BalancedK2Error::CoordinateNotCanonical { coordinate: "x" }
        );

        let foreign_curve = SplitHyperellipticCurveK2::try_new(
            foreign_field.clone(),
            simple_sextic(&foreign_field),
        )
        .unwrap();
        let foreign_identity = BalancedDivisorK2::try_identity(&foreign_curve).unwrap();
        assert_eq!(
            foreign_identity.validate(&curve),
            Err(BalancedK2Error::DivisorCurveMismatch)
        );
        let same_field_foreign_curve =
            SplitHyperellipticCurveK2::try_new(field.clone(), simple_sextic(&field)).unwrap();
        assert_eq!(
            BalancedDivisorK2::try_identity(&same_field_foreign_curve)
                .unwrap()
                .validate(&curve),
            Err(BalancedK2Error::DivisorCurveMismatch)
        );
        assert_eq!(
            BalancedDivisorK2::try_from_polynomials(
                &curve,
                QuadraticPoly::one(foreign_field.clone()),
                QuadraticPoly::zero(foreign_field.clone()),
                1,
            )
            .unwrap_err(),
            BalancedK2Error::DivisorPolynomialFieldMismatch { component: "u" }
        );

        let p11 = QuadraticField::try_new(11, [1, 0]).unwrap();
        let p11_curve =
            SplitHyperellipticCurveK2::try_new(p11.clone(), simple_sextic(&p11)).unwrap();
        assert_eq!(
            p11_curve.enumerate_reduced_divisors().unwrap_err(),
            BalancedK2Error::EnumerationUnsupportedCharacteristic { characteristic: 11 }
        );
    }

    #[test]
    fn live_nonzero_linear_large_field_constructs_without_basis_change() {
        let field = QuadraticField::try_new(2_147_483_647, [996_971_330, 270_963_791]).unwrap();
        let curve =
            SplitHyperellipticCurveK2::try_new(field.clone(), simple_sextic(&field)).unwrap();
        assert_eq!(curve.field.modulus_low(), [996_971_330, 270_963_791]);
        assert!(curve
            .checked_is_on_curve(&field.zero(), &field.one())
            .unwrap());
        let point =
            BalancedDivisorK2::try_from_point(&curve, &field.zero(), &field.one(), 0).unwrap();
        point.validate(&curve).unwrap();
        BalancedDivisorK2::try_identity(&curve)
            .unwrap()
            .validate(&curve)
            .unwrap();
    }
}
