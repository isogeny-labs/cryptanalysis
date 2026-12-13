//! Checked degree-two cover transfer over an exact quadratic extension field.
//!
//! For a recorded polynomial-basis field
//!
//! ```text
//! K = GF(p)[t] / (t^2 + m1*t + m0),
//! ```
//!
//! a nonsingular short-Weierstrass curve and a shift `c` with nonzero
//! right-hand side define
//!
//! ```text
//! E : y^2 = x^3 + A*x + B,
//! C : v^2 = (u^2+c)^3 + A*(u^2+c) + B,
//! pi(u,v) = (u^2+c,v).
//! ```
//!
//! The monic sextic source has two labelled rational points at infinity, and
//! both map to the elliptic identity. With balanced divisor classes,
//! `pi_* pi^* = [2]` on `E(K)` and `pi^* pi_* = 1 + deck_*` on
//! `Jac(C)(K)`, where `deck(u,v)=(-u,v)`.
//!
//! The field basis is never changed or inferred. These identities certify
//! the maps, but do not prove a declared subgroup order, a cryptanalytic
//! speedup, or the existence of a general index-calculus solver.

use super::balanced_k2::{BalancedDivisorK2, BalancedK2Error, SplitHyperellipticCurveK2};
use super::extension_field::{
    QuadraticElement, QuadraticField, QuadraticFieldError, QuadraticPoly,
};
use num_bigint::BigUint;
use num_traits::{One, Zero};
use std::fmt;

/// A checked affine point or the identity on the short-Weierstrass target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QuadraticEllipticPointK2 {
    Infinity,
    Affine {
        x: QuadraticElement,
        y: QuadraticElement,
    },
}

/// Checked failure from cover construction, target arithmetic, or a map.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QuadraticCoverK2Error {
    UnsupportedCharacteristic,
    NonCanonicalCoefficient { coefficient: &'static str },
    SingularTarget,
    BranchValueZero,
    PointCoordinateOutOfRange { coordinate: &'static str },
    PointNotOnTarget,
    SourcePointNotOnCurve,
    Field(QuadraticFieldError),
    Balanced(BalancedK2Error),
    NonInvertibleDenominator { stage: &'static str },
    InvalidSubgroupOrder,
    CompositionIdentityMismatch { identity: &'static str },
}

impl fmt::Display for QuadraticCoverK2Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedCharacteristic => write!(
                out,
                "quadratic cover transfer requires characteristic greater than 3"
            ),
            Self::NonCanonicalCoefficient { coefficient } => write!(
                out,
                "target coefficient {coefficient} is not canonical in the recorded basis"
            ),
            Self::SingularTarget => write!(out, "short-Weierstrass target is singular"),
            Self::BranchValueZero => write!(
                out,
                "chosen quadratic shift has zero elliptic right-hand side"
            ),
            Self::PointCoordinateOutOfRange { coordinate } => write!(
                out,
                "target point coordinate {coordinate} is not canonical in the recorded basis"
            ),
            Self::PointNotOnTarget => write!(out, "point is not on the target elliptic curve"),
            Self::SourcePointNotOnCurve => write!(out, "point is not on the source curve"),
            Self::Field(error) => write!(out, "quadratic-field error: {error}"),
            Self::Balanced(error) => write!(out, "balanced source error: {error}"),
            Self::NonInvertibleDenominator { stage } => {
                write!(out, "noninvertible denominator during {stage}")
            }
            Self::InvalidSubgroupOrder => write!(out, "subgroup order must be positive"),
            Self::CompositionIdentityMismatch { identity } => {
                write!(out, "induced-map composition identity failed: {identity}")
            }
        }
    }
}

impl std::error::Error for QuadraticCoverK2Error {}

impl From<QuadraticFieldError> for QuadraticCoverK2Error {
    fn from(error: QuadraticFieldError) -> Self {
        Self::Field(error)
    }
}

impl From<BalancedK2Error> for QuadraticCoverK2Error {
    fn from(error: BalancedK2Error) -> Self {
        Self::Balanced(error)
    }
}

/// Replayable certificate for `pi_* pi^* = [2]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuadraticPullPushCertificateK2 {
    pub input: QuadraticEllipticPointK2,
    pub pullback: BalancedDivisorK2,
    pub pushforward: QuadraticEllipticPointK2,
    pub twice_input: QuadraticEllipticPointK2,
    pub identity_holds: bool,
}

/// Replayable certificate for `pi^* pi_* = 1 + deck_*`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuadraticPushPullCertificateK2 {
    pub input: BalancedDivisorK2,
    pub pushforward: QuadraticEllipticPointK2,
    pub pullback: BalancedDivisorK2,
    pub deck_transform: BalancedDivisorK2,
    pub input_plus_deck: BalancedDivisorK2,
    pub identity_holds: bool,
}

/// Consequence of the degree-two identity for a declared subgroup order.
/// Exactness of the order remains an external premise.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QuadraticSubgroupTransferStatusK2 {
    InjectiveIfExactSubgroupOrder {
        order: BigUint,
        degree_inverse_mod_order: BigUint,
    },
    KernelIntersectionUnresolved {
        order: BigUint,
        common_factor: u32,
    },
}

/// Checked direct short-Weierstrass cover over an exact quadratic field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuadraticCoverK2 {
    field: QuadraticField,
    target_a: QuadraticElement,
    target_b: QuadraticElement,
    shift: QuadraticElement,
    source: SplitHyperellipticCurveK2,
}

impl QuadraticCoverK2 {
    /// Check the target discriminant, branch fiber, source equation,
    /// smoothness, genus, and split infinity model.
    pub fn try_new(
        field: QuadraticField,
        target_a: QuadraticElement,
        target_b: QuadraticElement,
        shift: QuadraticElement,
    ) -> Result<Self, QuadraticCoverK2Error> {
        Self::build(field, target_a, target_b, shift)
    }

    fn build(
        field: QuadraticField,
        target_a: QuadraticElement,
        target_b: QuadraticElement,
        shift: QuadraticElement,
    ) -> Result<Self, QuadraticCoverK2Error> {
        if field.characteristic() <= 3 {
            return Err(QuadraticCoverK2Error::UnsupportedCharacteristic);
        }
        for (coefficient, value) in [("a", target_a), ("b", target_b), ("c", shift)] {
            if field.validate_element(value).is_err() {
                return Err(QuadraticCoverK2Error::NonCanonicalCoefficient { coefficient });
            }
        }

        let four_a_cubed = field.mul(
            field.from_base(4),
            field.mul(field.square(target_a)?, target_a)?,
        )?;
        let twenty_seven_b_squared = field.mul(field.from_base(27), field.square(target_b)?)?;
        if field.add(four_a_cubed, twenty_seven_b_squared)? == field.zero() {
            return Err(QuadraticCoverK2Error::SingularTarget);
        }
        if target_rhs(&field, shift, target_a, target_b)? == field.zero() {
            return Err(QuadraticCoverK2Error::BranchValueZero);
        }

        let coordinate_map =
            QuadraticPoly::from_coeffs(vec![shift, field.zero(), field.one()], field.clone())?;
        let source_f = coordinate_map
            .mul(&coordinate_map)?
            .mul(&coordinate_map)?
            .add(&coordinate_map.scalar_mul(target_a)?)?
            .add(&QuadraticPoly::constant(target_b, field.clone())?)?;
        let source = SplitHyperellipticCurveK2::try_new(field.clone(), source_f)?;

        Ok(Self {
            field,
            target_a,
            target_b,
            shift,
            source,
        })
    }

    pub fn field(&self) -> &QuadraticField {
        &self.field
    }

    pub fn target_a(&self) -> QuadraticElement {
        self.target_a
    }

    pub fn target_b(&self) -> QuadraticElement {
        self.target_b
    }

    pub fn shift(&self) -> QuadraticElement {
        self.shift
    }

    pub fn source_curve(&self) -> &SplitHyperellipticCurveK2 {
        &self.source
    }

    pub fn degree(&self) -> u32 {
        2
    }

    /// Recheck every construction invariant from the exact recorded data.
    pub fn validate(&self) -> Result<(), QuadraticCoverK2Error> {
        let rebuilt = Self::build(self.field.clone(), self.target_a, self.target_b, self.shift)?;
        if rebuilt != *self {
            return Err(QuadraticCoverK2Error::CompositionIdentityMismatch {
                identity: "cover reconstruction",
            });
        }
        Ok(())
    }

    /// Recheck canonical coordinates and target membership.
    pub fn validate_target_point(
        &self,
        point: &QuadraticEllipticPointK2,
    ) -> Result<(), QuadraticCoverK2Error> {
        let QuadraticEllipticPointK2::Affine { x, y } = point else {
            return Ok(());
        };
        if self.field.validate_element(*x).is_err() {
            return Err(QuadraticCoverK2Error::PointCoordinateOutOfRange { coordinate: "x" });
        }
        if self.field.validate_element(*y).is_err() {
            return Err(QuadraticCoverK2Error::PointCoordinateOutOfRange { coordinate: "y" });
        }
        if self.field.square(*y)? != target_rhs(&self.field, *x, self.target_a, self.target_b)? {
            return Err(QuadraticCoverK2Error::PointNotOnTarget);
        }
        Ok(())
    }

    /// Evaluate `(u,v) -> (u^2+c,v)` after checking source membership.
    pub fn checked_map_affine_source_point(
        &self,
        u: QuadraticElement,
        v: QuadraticElement,
    ) -> Result<QuadraticEllipticPointK2, QuadraticCoverK2Error> {
        if !self.source.checked_is_on_curve(&u, &v)? {
            return Err(QuadraticCoverK2Error::SourcePointNotOnCurve);
        }
        let point = QuadraticEllipticPointK2::Affine {
            x: self.field.add(self.field.square(u)?, self.shift)?,
            y: v,
        };
        self.validate_target_point(&point)?;
        Ok(point)
    }

    /// Checked target negation.
    pub fn checked_target_neg(
        &self,
        point: &QuadraticEllipticPointK2,
    ) -> Result<QuadraticEllipticPointK2, QuadraticCoverK2Error> {
        self.validate_target_point(point)?;
        Ok(match point {
            QuadraticEllipticPointK2::Infinity => QuadraticEllipticPointK2::Infinity,
            QuadraticEllipticPointK2::Affine { x, y } => QuadraticEllipticPointK2::Affine {
                x: *x,
                y: self.field.neg(*y)?,
            },
        })
    }

    /// Checked affine short-Weierstrass addition, including identity,
    /// opposite-point, doubling, and rational two-torsion branches.
    pub fn checked_target_add(
        &self,
        left: &QuadraticEllipticPointK2,
        right: &QuadraticEllipticPointK2,
    ) -> Result<QuadraticEllipticPointK2, QuadraticCoverK2Error> {
        self.validate_target_point(left)?;
        self.validate_target_point(right)?;
        let (x1, y1, x2, y2) = match (left, right) {
            (QuadraticEllipticPointK2::Infinity, _) => return Ok(right.clone()),
            (_, QuadraticEllipticPointK2::Infinity) => return Ok(left.clone()),
            (
                QuadraticEllipticPointK2::Affine { x: x1, y: y1 },
                QuadraticEllipticPointK2::Affine { x: x2, y: y2 },
            ) => (*x1, *y1, *x2, *y2),
        };

        let lambda = if x1 == x2 {
            if self.field.add(y1, y2)? == self.field.zero() {
                return Ok(QuadraticEllipticPointK2::Infinity);
            }
            let numerator = self.field.add(
                self.field
                    .mul(self.field.from_base(3), self.field.square(x1)?)?,
                self.target_a,
            )?;
            let denominator = self.field.mul(self.field.from_base(2), y1)?;
            let inverse = self.field.inverse(denominator)?.ok_or(
                QuadraticCoverK2Error::NonInvertibleDenominator {
                    stage: "target doubling",
                },
            )?;
            self.field.mul(numerator, inverse)?
        } else {
            let numerator = self.field.sub(y2, y1)?;
            let denominator = self.field.sub(x2, x1)?;
            let inverse = self.field.inverse(denominator)?.ok_or(
                QuadraticCoverK2Error::NonInvertibleDenominator {
                    stage: "target addition",
                },
            )?;
            self.field.mul(numerator, inverse)?
        };
        let x3 = self
            .field
            .sub(self.field.sub(self.field.square(lambda)?, x1)?, x2)?;
        let y3 = self
            .field
            .sub(self.field.mul(lambda, self.field.sub(x1, x3)?)?, y1)?;
        let result = QuadraticEllipticPointK2::Affine { x: x3, y: y3 };
        self.validate_target_point(&result)?;
        Ok(result)
    }

    /// Variable-time scalar multiplication for public mathematical fixtures.
    pub fn checked_target_scalar_mul(
        &self,
        point: &QuadraticEllipticPointK2,
        scalar: &BigUint,
    ) -> Result<QuadraticEllipticPointK2, QuadraticCoverK2Error> {
        self.validate_target_point(point)?;
        let mut accumulator = QuadraticEllipticPointK2::Infinity;
        let mut addend = point.clone();
        for bit in 0..scalar.bits() {
            if scalar.bit(bit) {
                accumulator = self.checked_target_add(&accumulator, &addend)?;
            }
            if bit + 1 < scalar.bits() {
                addend = self.checked_target_add(&addend, &addend)?;
            }
        }
        Ok(accumulator)
    }

    /// Pull a rational target point class back to its complete degree-two
    /// fiber. A ramified fiber remains valid repeated support.
    pub fn pullback_point_class(
        &self,
        point: &QuadraticEllipticPointK2,
    ) -> Result<BalancedDivisorK2, QuadraticCoverK2Error> {
        self.validate_target_point(point)?;
        match point {
            QuadraticEllipticPointK2::Infinity => {
                BalancedDivisorK2::try_identity(&self.source).map_err(Into::into)
            }
            QuadraticEllipticPointK2::Affine { x, y } => {
                let u = QuadraticPoly::from_coeffs(
                    vec![
                        self.field.sub(self.shift, *x)?,
                        self.field.zero(),
                        self.field.one(),
                    ],
                    self.field.clone(),
                )?;
                let v = QuadraticPoly::constant(*y, self.field.clone())?;
                BalancedDivisorK2::try_from_polynomials(&self.source, u, v, 0).map_err(Into::into)
            }
        }
    }

    /// Push an arbitrary canonical balanced genus-two class to the target.
    ///
    /// For `U=T^2+sT+t`, `V=alpha*T+beta`, symmetric formulas sum the two
    /// geometric images over `K` without factoring `U` or choosing a larger
    /// field.
    pub fn pushforward_arbitrary_balanced_class(
        &self,
        divisor: &BalancedDivisorK2,
    ) -> Result<QuadraticEllipticPointK2, QuadraticCoverK2Error> {
        divisor.validate(&self.source)?;
        let degree = divisor.u.degree().expect("validated nonzero u");
        let result = match degree {
            0 => QuadraticEllipticPointK2::Infinity,
            1 => {
                let root = self.field.neg(divisor.u.coeff(0))?;
                QuadraticEllipticPointK2::Affine {
                    x: self.field.add(self.field.square(root)?, self.shift)?,
                    y: divisor.v.coeff(0),
                }
            }
            2 => {
                let t = divisor.u.coeff(0);
                let s = divisor.u.coeff(1);
                let beta = divisor.v.coeff(0);
                let alpha = divisor.v.coeff(1);
                if s != self.field.zero() {
                    let s_inverse = self.field.inverse(s)?.ok_or(
                        QuadraticCoverK2Error::NonInvertibleDenominator {
                            stage: "quadratic-support norm",
                        },
                    )?;
                    let lambda = self.field.neg(self.field.mul(alpha, s_inverse)?)?;
                    let roots_x_sum = self.field.add(
                        self.field.sub(
                            self.field.square(s)?,
                            self.field.mul(self.field.from_base(2), t)?,
                        )?,
                        self.field.mul(self.field.from_base(2), self.shift)?,
                    )?;
                    let x = self.field.sub(self.field.square(lambda)?, roots_x_sum)?;
                    let y = self.field.add(
                        self.field.neg(beta)?,
                        self.field
                            .mul(lambda, self.field.sub(self.field.sub(self.shift, t)?, x)?)?,
                    )?;
                    QuadraticEllipticPointK2::Affine { x, y }
                } else if alpha != self.field.zero() {
                    // Divisibility of V^2-f by U forces beta=0. Opposite
                    // support roots have inverse elliptic images.
                    QuadraticEllipticPointK2::Infinity
                } else {
                    let point = QuadraticEllipticPointK2::Affine {
                        x: self.field.sub(self.shift, t)?,
                        y: beta,
                    };
                    self.checked_target_add(&point, &point)?
                }
            }
            _ => unreachable!("balanced validation restricts support degree to two"),
        };
        self.validate_target_point(&result)?;
        Ok(result)
    }

    /// Apply the non-hyperelliptic deck involution `(u,v)->(-u,v)`. It swaps
    /// the two labelled infinity branches.
    pub fn deck_transform(
        &self,
        divisor: &BalancedDivisorK2,
    ) -> Result<BalancedDivisorK2, QuadraticCoverK2Error> {
        divisor.validate(&self.source)?;
        let degree = divisor.u.degree().expect("validated nonzero u");
        let u = QuadraticPoly::from_coeffs(
            (0..=degree)
                .map(|index| {
                    let coefficient = divisor.u.coeff(index);
                    if (degree + index).is_multiple_of(2) {
                        Ok(coefficient)
                    } else {
                        self.field.neg(coefficient)
                    }
                })
                .collect::<Result<Vec<_>, QuadraticFieldError>>()?,
            self.field.clone(),
        )?;
        let v_coefficients = match divisor.v.degree() {
            None => Vec::new(),
            Some(v_degree) => (0..=v_degree)
                .map(|index| {
                    let coefficient = divisor.v.coeff(index);
                    if index % 2 == 0 {
                        Ok(coefficient)
                    } else {
                        self.field.neg(coefficient)
                    }
                })
                .collect::<Result<Vec<_>, QuadraticFieldError>>()?,
        };
        let v = QuadraticPoly::from_coeffs(v_coefficients, self.field.clone())?;
        let n_plus = (2 - degree) as u32 - divisor.n_plus;
        BalancedDivisorK2::try_from_polynomials(&self.source, u, v, n_plus).map_err(Into::into)
    }

    pub fn pull_push_composition_certificate(
        &self,
        point: &QuadraticEllipticPointK2,
    ) -> Result<QuadraticPullPushCertificateK2, QuadraticCoverK2Error> {
        let pullback = self.pullback_point_class(point)?;
        let pushforward = self.pushforward_arbitrary_balanced_class(&pullback)?;
        let twice_input = self.checked_target_add(point, point)?;
        let identity_holds = pushforward == twice_input;
        if !identity_holds {
            return Err(QuadraticCoverK2Error::CompositionIdentityMismatch {
                identity: "pi_* pi^* = [2]",
            });
        }
        Ok(QuadraticPullPushCertificateK2 {
            input: point.clone(),
            pullback,
            pushforward,
            twice_input,
            identity_holds,
        })
    }

    pub fn push_pull_composition_certificate(
        &self,
        divisor: &BalancedDivisorK2,
    ) -> Result<QuadraticPushPullCertificateK2, QuadraticCoverK2Error> {
        divisor.validate(&self.source)?;
        let pushforward = self.pushforward_arbitrary_balanced_class(divisor)?;
        let pullback = self.pullback_point_class(&pushforward)?;
        let deck_transform = self.deck_transform(divisor)?;
        let input_plus_deck = divisor.checked_add(&deck_transform, &self.source)?;
        let identity_holds = pullback.checked_eq(&input_plus_deck, &self.source)?;
        if !identity_holds {
            return Err(QuadraticCoverK2Error::CompositionIdentityMismatch {
                identity: "pi^* pi_* = 1 + deck_*",
            });
        }
        Ok(QuadraticPushPullCertificateK2 {
            input: divisor.clone(),
            pushforward,
            pullback,
            deck_transform,
            input_plus_deck,
            identity_holds,
        })
    }

    /// Classify `gcd(2,r)` for a declared subgroup order `r`. This does not
    /// establish that the declared order is exact.
    pub fn subgroup_transfer_status(
        &self,
        order: &BigUint,
    ) -> Result<QuadraticSubgroupTransferStatusK2, QuadraticCoverK2Error> {
        if order.is_zero() {
            return Err(QuadraticCoverK2Error::InvalidSubgroupOrder);
        }
        if order.bit(0) {
            let inverse = (order + BigUint::one()) / 2u32;
            debug_assert_eq!((&inverse * 2u32) % order, BigUint::one() % order);
            Ok(
                QuadraticSubgroupTransferStatusK2::InjectiveIfExactSubgroupOrder {
                    order: order.clone(),
                    degree_inverse_mod_order: inverse,
                },
            )
        } else {
            Ok(
                QuadraticSubgroupTransferStatusK2::KernelIntersectionUnresolved {
                    order: order.clone(),
                    common_factor: 2,
                },
            )
        }
    }
}

fn target_rhs(
    field: &QuadraticField,
    x: QuadraticElement,
    a: QuadraticElement,
    b: QuadraticElement,
) -> Result<QuadraticElement, QuadraticFieldError> {
    field.add(
        field.add(field.mul(field.square(x)?, x)?, field.mul(a, x)?)?,
        b,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn cover_for(field: QuadraticField) -> QuadraticCoverK2 {
        QuadraticCoverK2::try_new(field.clone(), field.zero(), field.one(), field.zero()).unwrap()
    }

    fn f25_cover() -> QuadraticCoverK2 {
        cover_for(QuadraticField::try_new(5, [2, 0]).unwrap())
    }

    fn f49_cover() -> QuadraticCoverK2 {
        cover_for(QuadraticField::try_new(7, [1, 0]).unwrap())
    }

    fn target_points(cover: &QuadraticCoverK2) -> Vec<QuadraticEllipticPointK2> {
        let elements = cover.field.enumerate_bounded(49).unwrap();
        let mut points = vec![QuadraticEllipticPointK2::Infinity];
        for x in &elements {
            for y in &elements {
                let point = QuadraticEllipticPointK2::Affine { x: *x, y: *y };
                if cover.validate_target_point(&point).is_ok() {
                    points.push(point);
                }
            }
        }
        points
    }

    /// Independent reference for support that splits over K: find every root
    /// by enumeration, map each supported source point, and add on E. This
    /// does not use the production symmetric quadratic formulas.
    fn split_support_oracle(
        cover: &QuadraticCoverK2,
        divisor: &BalancedDivisorK2,
    ) -> Option<QuadraticEllipticPointK2> {
        let degree = divisor.u.degree().unwrap();
        if degree == 0 {
            return Some(QuadraticEllipticPointK2::Infinity);
        }
        let elements = cover.field.enumerate_bounded(49).unwrap();
        let mut roots = elements
            .into_iter()
            .filter(|root| divisor.u.eval(*root).unwrap() == cover.field.zero())
            .collect::<Vec<_>>();
        if degree == 2 && roots.len() == 1 {
            roots.push(roots[0]);
        }
        if roots.len() != degree {
            return None;
        }
        let mut sum = QuadraticEllipticPointK2::Infinity;
        for root in roots {
            let y = divisor.v.eval(root).unwrap();
            let image = cover.checked_map_affine_source_point(root, y).unwrap();
            sum = cover.checked_target_add(&sum, &image).unwrap();
        }
        Some(sum)
    }

    fn exercise_target_group(cover: &QuadraticCoverK2) {
        let points = target_points(cover);
        assert!(points.len() > 1);
        for point in &points {
            cover.validate_target_point(point).unwrap();
            let negative = cover.checked_target_neg(point).unwrap();
            assert_eq!(
                cover.checked_target_add(point, &negative).unwrap(),
                QuadraticEllipticPointK2::Infinity
            );
            assert_eq!(
                cover
                    .checked_target_scalar_mul(point, &BigUint::zero())
                    .unwrap(),
                QuadraticEllipticPointK2::Infinity
            );
            assert_eq!(
                cover
                    .checked_target_scalar_mul(point, &BigUint::one())
                    .unwrap(),
                *point
            );

            let mut repeated = QuadraticEllipticPointK2::Infinity;
            for scalar in 0u32..=7 {
                assert_eq!(
                    cover
                        .checked_target_scalar_mul(point, &BigUint::from(scalar))
                        .unwrap(),
                    repeated
                );
                repeated = cover.checked_target_add(&repeated, point).unwrap();
            }
            assert!(
                cover
                    .pull_push_composition_certificate(point)
                    .unwrap()
                    .identity_holds
            );
        }

        for left in &points {
            for right in &points {
                let sum = cover.checked_target_add(left, right).unwrap();
                assert!(points.contains(&sum));
                assert_eq!(sum, cover.checked_target_add(right, left).unwrap());
            }
        }

        // The fields are toy-sized, so associativity is checked on every
        // target triple rather than sampled.
        for first in &points {
            for second in &points {
                for third in &points {
                    let left = cover
                        .checked_target_add(
                            &cover.checked_target_add(first, second).unwrap(),
                            third,
                        )
                        .unwrap();
                    let right = cover
                        .checked_target_add(
                            first,
                            &cover.checked_target_add(second, third).unwrap(),
                        )
                        .unwrap();
                    assert_eq!(left, right);
                }
            }
        }
    }

    fn exercise_every_source_class(cover: &QuadraticCoverK2) {
        let classes = cover.source.enumerate_reduced_divisors().unwrap();
        assert!(classes.len() > cover.field.order() as usize);
        let mut formula_branches = BTreeSet::new();
        let mut split_oracle_checks = 0usize;
        let mut repeated_support = 0usize;
        let mut nonsplit_support = 0usize;
        let elements = cover.field.enumerate_bounded(49).unwrap();

        for divisor in &classes {
            let production = cover.pushforward_arbitrary_balanced_class(divisor).unwrap();
            if let Some(reference) = split_support_oracle(cover, divisor) {
                assert_eq!(production, reference);
                split_oracle_checks += 1;
            }

            let certificate = cover.push_pull_composition_certificate(divisor).unwrap();
            assert!(certificate.identity_holds);
            let deck_twice = cover.deck_transform(&certificate.deck_transform).unwrap();
            assert!(deck_twice.checked_eq(divisor, &cover.source).unwrap());

            if divisor.u.degree() == Some(2) {
                let s = divisor.u.coeff(1);
                let alpha = divisor.v.coeff(1);
                formula_branches.insert(if s != cover.field.zero() {
                    "s_nonzero"
                } else if alpha != cover.field.zero() {
                    "opposite_images"
                } else {
                    "equal_images"
                });
                let roots = elements
                    .iter()
                    .filter(|root| divisor.u.eval(**root).unwrap() == cover.field.zero())
                    .count();
                if roots == 1 {
                    repeated_support += 1;
                } else if roots == 0 {
                    nonsplit_support += 1;
                }
            }
        }

        assert_eq!(
            formula_branches,
            BTreeSet::from(["equal_images", "opposite_images", "s_nonzero"])
        );
        assert!(split_oracle_checks > cover.field.order() as usize);
        assert!(repeated_support > 0);
        assert!(nonsplit_support > 0);

        // Doubling a nontrivial degree-two class forces shared support in the
        // balanced composition path and independently checks functoriality.
        let shared = classes
            .iter()
            .find(|divisor| divisor.u.degree() == Some(2))
            .unwrap();
        let source_double = shared.checked_add(shared, &cover.source).unwrap();
        assert_eq!(
            cover
                .pushforward_arbitrary_balanced_class(&source_double)
                .unwrap(),
            cover
                .checked_target_add(
                    &cover.pushforward_arbitrary_balanced_class(shared).unwrap(),
                    &cover.pushforward_arbitrary_balanced_class(shared).unwrap(),
                )
                .unwrap()
        );
    }

    #[test]
    fn exhaustive_f25_target_and_source_compositions() {
        let cover = f25_cover();
        cover.validate().unwrap();
        exercise_target_group(&cover);
        exercise_every_source_class(&cover);
    }

    #[test]
    fn exhaustive_f49_target_and_source_compositions() {
        let cover = f49_cover();
        cover.validate().unwrap();
        exercise_target_group(&cover);
        exercise_every_source_class(&cover);
    }

    #[test]
    fn ramification_infinities_exceptional_norms_and_subgroups_are_explicit() {
        let cover = f25_cover();
        let branch_points = target_points(&cover)
            .into_iter()
            .filter(|point| {
                matches!(
                    point,
                    QuadraticEllipticPointK2::Affine { x, .. } if *x == cover.shift
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(branch_points.len(), 2);
        for point in branch_points {
            let pullback = cover.pullback_point_class(&point).unwrap();
            assert_eq!(pullback.u.degree(), Some(2));
            assert_eq!(pullback.u.coeff(0), cover.field.zero());
            assert_eq!(pullback.u.coeff(1), cover.field.zero());
            assert_eq!(pullback.u.coeff(2), cover.field.one());
            assert_eq!(
                cover
                    .pushforward_arbitrary_balanced_class(&pullback)
                    .unwrap(),
                cover.checked_target_add(&point, &point).unwrap()
            );
        }

        assert_eq!(
            cover
                .checked_map_affine_source_point(cover.field.zero(), cover.field.one())
                .unwrap(),
            QuadraticEllipticPointK2::Affine {
                x: cover.field.zero(),
                y: cover.field.one(),
            }
        );
        assert_eq!(
            cover
                .checked_map_affine_source_point(cover.field.zero(), cover.field.zero())
                .unwrap_err(),
            QuadraticCoverK2Error::SourcePointNotOnCurve
        );

        let infinity_difference =
            BalancedDivisorK2::try_infinity_difference(&cover.source).unwrap();
        assert_eq!(
            cover
                .pushforward_arbitrary_balanced_class(&infinity_difference)
                .unwrap(),
            QuadraticEllipticPointK2::Infinity
        );
        let negative = cover.deck_transform(&infinity_difference).unwrap();
        let identity = BalancedDivisorK2::try_identity(&cover.source).unwrap();
        assert!(infinity_difference
            .checked_add(&negative, &cover.source)
            .unwrap()
            .checked_eq(&identity, &cover.source)
            .unwrap());
        assert!(cover
            .pullback_point_class(&QuadraticEllipticPointK2::Infinity)
            .unwrap()
            .checked_eq(&identity, &cover.source)
            .unwrap());

        let classes = cover.source.enumerate_reduced_divisors().unwrap();
        let opposite_images = classes
            .iter()
            .find(|divisor| {
                divisor.u.degree() == Some(2)
                    && divisor.u.coeff(1) == cover.field.zero()
                    && divisor.v.coeff(1) != cover.field.zero()
            })
            .unwrap();
        assert_eq!(
            cover
                .pushforward_arbitrary_balanced_class(opposite_images)
                .unwrap(),
            QuadraticEllipticPointK2::Infinity
        );
        assert!(
            cover
                .push_pull_composition_certificate(opposite_images)
                .unwrap()
                .identity_holds
        );

        assert_eq!(
            cover
                .subgroup_transfer_status(&BigUint::from(3u32))
                .unwrap(),
            QuadraticSubgroupTransferStatusK2::InjectiveIfExactSubgroupOrder {
                order: BigUint::from(3u32),
                degree_inverse_mod_order: BigUint::from(2u32),
            }
        );
        assert_eq!(
            cover
                .subgroup_transfer_status(&BigUint::from(4u32))
                .unwrap(),
            QuadraticSubgroupTransferStatusK2::KernelIntersectionUnresolved {
                order: BigUint::from(4u32),
                common_factor: 2,
            }
        );
        assert_eq!(
            cover
                .subgroup_transfer_status(&BigUint::zero())
                .unwrap_err(),
            QuadraticCoverK2Error::InvalidSubgroupOrder
        );
    }

    #[test]
    fn malformed_construction_points_divisors_and_mutations_fail_closed() {
        let f9 = QuadraticField::try_new(3, [1, 0]).unwrap();
        assert_eq!(
            QuadraticCoverK2::try_new(f9.clone(), f9.zero(), f9.one(), f9.zero(),).unwrap_err(),
            QuadraticCoverK2Error::UnsupportedCharacteristic
        );

        let field = QuadraticField::try_new(5, [2, 0]).unwrap();
        assert_eq!(
            QuadraticCoverK2::try_new(field.clone(), field.zero(), field.zero(), field.one(),)
                .unwrap_err(),
            QuadraticCoverK2Error::SingularTarget
        );
        assert_eq!(
            QuadraticCoverK2::try_new(field.clone(), field.one(), field.zero(), field.zero(),)
                .unwrap_err(),
            QuadraticCoverK2Error::BranchValueZero
        );
        assert_eq!(
            QuadraticCoverK2::try_new(
                field.clone(),
                QuadraticElement { c0: 5, c1: 0 },
                field.one(),
                field.zero(),
            )
            .unwrap_err(),
            QuadraticCoverK2Error::NonCanonicalCoefficient { coefficient: "a" }
        );

        let cover = f25_cover();
        let malformed_x = QuadraticEllipticPointK2::Affine {
            x: QuadraticElement { c0: 5, c1: 0 },
            y: cover.field.one(),
        };
        assert_eq!(
            cover.validate_target_point(&malformed_x).unwrap_err(),
            QuadraticCoverK2Error::PointCoordinateOutOfRange { coordinate: "x" }
        );
        let off_curve = QuadraticEllipticPointK2::Affine {
            x: cover.field.zero(),
            y: cover.field.zero(),
        };
        assert_eq!(
            cover.pullback_point_class(&off_curve).unwrap_err(),
            QuadraticCoverK2Error::PointNotOnTarget
        );

        let mut mutated_coefficient = cover.clone();
        mutated_coefficient.target_a = QuadraticElement { c0: 5, c1: 0 };
        assert_eq!(
            mutated_coefficient.validate().unwrap_err(),
            QuadraticCoverK2Error::NonCanonicalCoefficient { coefficient: "a" }
        );
        let mut mutated_source = cover.clone();
        mutated_source.source.f = QuadraticPoly::one(cover.field.clone());
        assert_eq!(
            mutated_source.validate().unwrap_err(),
            QuadraticCoverK2Error::CompositionIdentityMismatch {
                identity: "cover reconstruction"
            }
        );

        let mut malformed_divisor = BalancedDivisorK2::try_identity(&cover.source).unwrap();
        malformed_divisor.u = QuadraticPoly::zero(cover.field.clone());
        assert!(matches!(
            cover.pushforward_arbitrary_balanced_class(&malformed_divisor),
            Err(QuadraticCoverK2Error::Balanced(_))
        ));
    }

    #[test]
    fn live_nonzero_linear_catalog_fields_construct_without_basis_change() {
        for field in [
            QuadraticField::try_new(2_147_483_647, [996_971_330, 270_963_791]).unwrap(),
            QuadraticField::try_new(34_359_738_421, [26_331_252_790, 2_511_667_419]).unwrap(),
        ] {
            assert_ne!(field.modulus_low()[1], 0);
            let cover = cover_for(field.clone());
            cover.validate().unwrap();
            assert_eq!(cover.field(), &field);
            assert_eq!(cover.degree(), 2);
            assert_eq!(cover.source.f.degree(), Some(6));
            assert_eq!(cover.source.f.coeff(0), field.one());
            assert_eq!(cover.source.f.coeff(6), field.one());
            for index in 1..6 {
                assert_eq!(cover.source.f.coeff(index), field.zero());
            }
            let point = QuadraticEllipticPointK2::Affine {
                x: field.zero(),
                y: field.one(),
            };
            assert!(
                cover
                    .pull_push_composition_certificate(&point)
                    .unwrap()
                    .identity_holds
            );
        }
    }
}
