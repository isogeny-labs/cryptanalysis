//! Exact polynomial-basis arithmetic for catalog fields of degree two.
//!
//! The supported representation is
//!
//! ```text
//! K = GF(p)[t] / (t^2 + c1*t + c0),
//! ```
//!
//! with elements encoded in the recorded basis `(1,t)`.  This module does
//! not change basis, choose a different irreducible polynomial, or infer a
//! field from its cardinality.  It is intentionally limited to proved
//! word-sized odd primes and irreducible monic quadratics.

use super::primality::{prime_proof_status, PrimeProofStatus};
use num_bigint::BigUint;
use num_traits::ToPrimitive;
use std::fmt;

/// An element `c0 + c1*t` in an explicitly supplied quadratic basis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct QuadraticElement {
    pub c0: u64,
    pub c1: u64,
}

/// Structured failure from field validation, element validation, or
/// polynomial arithmetic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QuadraticFieldError {
    CharacteristicNotOddPrime,
    UnsupportedPrimeProof,
    ModulusCoefficientOutOfRange { index: usize },
    ReducibleModulus,
    NoncanonicalElement,
    PackedElementOutOfRange,
    EnumerationTooLarge { maximum: u64 },
    PolynomialFieldMismatch,
    NoncanonicalPolynomial,
    ZeroPolynomial,
    DivisionByZeroPolynomial,
    DivisionByZeroElement,
}

impl fmt::Display for QuadraticFieldError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CharacteristicNotOddPrime => {
                write!(
                    out,
                    "quadratic extension characteristic is not an odd prime"
                )
            }
            Self::UnsupportedPrimeProof => write!(
                out,
                "quadratic extension characteristic lacks an accepted primality proof"
            ),
            Self::ModulusCoefficientOutOfRange { index } => write!(
                out,
                "quadratic modulus coefficient {index} is not a canonical base-field residue"
            ),
            Self::ReducibleModulus => write!(out, "quadratic modulus is reducible"),
            Self::NoncanonicalElement => {
                write!(out, "quadratic extension element is not canonical")
            }
            Self::PackedElementOutOfRange => write!(
                out,
                "packed quadratic extension element is outside the catalog radix range"
            ),
            Self::EnumerationTooLarge { maximum } => write!(
                out,
                "quadratic-field enumeration exceeds the configured maximum of {maximum} elements"
            ),
            Self::PolynomialFieldMismatch => {
                write!(out, "quadratic polynomials use different recorded fields")
            }
            Self::NoncanonicalPolynomial => {
                write!(out, "quadratic polynomial is not canonically encoded")
            }
            Self::ZeroPolynomial => write!(out, "operation requires a nonzero polynomial"),
            Self::DivisionByZeroPolynomial => write!(out, "polynomial division by zero"),
            Self::DivisionByZeroElement => write!(out, "field division by zero"),
        }
    }
}

impl std::error::Error for QuadraticFieldError {}

/// `GF(p)[t]/(t^2+c1*t+c0)` in the exact catalog basis `(1,t)`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct QuadraticField {
    p: u64,
    modulus_low: [u64; 2],
}

impl QuadraticField {
    /// Validate the base prime, canonical modulus coefficients, and quadratic
    /// irreducibility without changing the supplied basis.
    pub fn try_new(p: u64, modulus_low: [u64; 2]) -> Result<Self, QuadraticFieldError> {
        if p == 2 {
            return Err(QuadraticFieldError::CharacteristicNotOddPrime);
        }
        match prime_proof_status(&BigUint::from(p)) {
            PrimeProofStatus::ProvedU64 | PrimeProofStatus::ProvedPsi13 => {}
            PrimeProofStatus::Composite => {
                return Err(QuadraticFieldError::CharacteristicNotOddPrime)
            }
            PrimeProofStatus::UnsupportedWithoutPrimalityCertificate => {
                return Err(QuadraticFieldError::UnsupportedPrimeProof)
            }
        }
        for (index, coefficient) in modulus_low.iter().enumerate() {
            if *coefficient >= p {
                return Err(QuadraticFieldError::ModulusCoefficientOutOfRange { index });
            }
        }

        // For odd p, t^2+c1*t+c0 is irreducible exactly when its
        // discriminant c1^2-4*c0 is a quadratic nonresidue.
        let discriminant = sub_mod(
            mul_mod(modulus_low[1], modulus_low[1], p),
            mul_mod(4 % p, modulus_low[0], p),
            p,
        );
        if discriminant == 0 || pow_mod(discriminant, ((p - 1) / 2) as u128, p) != p - 1 {
            return Err(QuadraticFieldError::ReducibleModulus);
        }
        Ok(Self { p, modulus_low })
    }

    pub fn characteristic(&self) -> u64 {
        self.p
    }

    pub fn modulus_low(&self) -> [u64; 2] {
        self.modulus_low
    }

    pub fn order(&self) -> u128 {
        self.p as u128 * self.p as u128
    }

    pub fn zero(&self) -> QuadraticElement {
        QuadraticElement { c0: 0, c1: 0 }
    }

    pub fn one(&self) -> QuadraticElement {
        QuadraticElement { c0: 1, c1: 0 }
    }

    /// Embed an integer in the prime subfield.
    #[allow(clippy::wrong_self_convention)]
    pub fn from_base(&self, value: u64) -> QuadraticElement {
        QuadraticElement {
            c0: value % self.p,
            c1: 0,
        }
    }

    /// Construct a canonical element in the recorded basis.
    pub fn element(&self, c0: u64, c1: u64) -> Result<QuadraticElement, QuadraticFieldError> {
        let value = QuadraticElement { c0, c1 };
        self.validate_element(value)?;
        Ok(value)
    }

    pub fn validate_element(&self, value: QuadraticElement) -> Result<(), QuadraticFieldError> {
        if value.c0 >= self.p || value.c1 >= self.p {
            return Err(QuadraticFieldError::NoncanonicalElement);
        }
        Ok(())
    }

    pub fn add(
        &self,
        left: QuadraticElement,
        right: QuadraticElement,
    ) -> Result<QuadraticElement, QuadraticFieldError> {
        self.validate_element(left)?;
        self.validate_element(right)?;
        Ok(self.add_unchecked(left, right))
    }

    pub fn neg(&self, value: QuadraticElement) -> Result<QuadraticElement, QuadraticFieldError> {
        self.validate_element(value)?;
        Ok(QuadraticElement {
            c0: neg_mod(value.c0, self.p),
            c1: neg_mod(value.c1, self.p),
        })
    }

    pub fn sub(
        &self,
        left: QuadraticElement,
        right: QuadraticElement,
    ) -> Result<QuadraticElement, QuadraticFieldError> {
        self.validate_element(left)?;
        self.validate_element(right)?;
        Ok(QuadraticElement {
            c0: sub_mod(left.c0, right.c0, self.p),
            c1: sub_mod(left.c1, right.c1, self.p),
        })
    }

    pub fn mul(
        &self,
        left: QuadraticElement,
        right: QuadraticElement,
    ) -> Result<QuadraticElement, QuadraticFieldError> {
        self.validate_element(left)?;
        self.validate_element(right)?;
        Ok(self.mul_unchecked(left, right))
    }

    pub fn square(&self, value: QuadraticElement) -> Result<QuadraticElement, QuadraticFieldError> {
        self.mul(value, value)
    }

    /// Public-exponent binary powering in the recorded field.
    pub fn pow(
        &self,
        value: QuadraticElement,
        exponent: u128,
    ) -> Result<QuadraticElement, QuadraticFieldError> {
        self.validate_element(value)?;
        Ok(self.pow_unchecked(value, exponent))
    }

    /// Return `None` for zero and the unique multiplicative inverse otherwise.
    pub fn inverse(
        &self,
        value: QuadraticElement,
    ) -> Result<Option<QuadraticElement>, QuadraticFieldError> {
        self.validate_element(value)?;
        if value == self.zero() {
            return Ok(None);
        }
        Ok(Some(self.pow_unchecked(value, self.order() - 2)))
    }

    pub fn divide(
        &self,
        numerator: QuadraticElement,
        denominator: QuadraticElement,
    ) -> Result<QuadraticElement, QuadraticFieldError> {
        self.validate_element(numerator)?;
        let inverse = self
            .inverse(denominator)?
            .ok_or(QuadraticFieldError::DivisionByZeroElement)?;
        Ok(self.mul_unchecked(numerator, inverse))
    }

    /// Catalog radix encoding `c0 + p*c1`.
    pub fn pack(&self, value: QuadraticElement) -> Result<BigUint, QuadraticFieldError> {
        self.validate_element(value)?;
        Ok(BigUint::from(value.c0) + BigUint::from(self.p) * BigUint::from(value.c1))
    }

    /// Decode the catalog radix encoding without reducing malformed inputs.
    pub fn unpack(&self, value: &BigUint) -> Result<QuadraticElement, QuadraticFieldError> {
        let p = BigUint::from(self.p);
        if value >= &(&p * &p) {
            return Err(QuadraticFieldError::PackedElementOutOfRange);
        }
        let c0 = (value % &p)
            .to_u64()
            .ok_or(QuadraticFieldError::PackedElementOutOfRange)?;
        let c1 = (value / &p)
            .to_u64()
            .ok_or(QuadraticFieldError::PackedElementOutOfRange)?;
        self.element(c0, c1)
    }

    /// Enumerate the complete field only when its cardinality is explicitly
    /// below the caller's toy-field limit.
    pub fn enumerate_bounded(
        &self,
        maximum: u64,
    ) -> Result<Vec<QuadraticElement>, QuadraticFieldError> {
        if self.order() > maximum as u128 {
            return Err(QuadraticFieldError::EnumerationTooLarge { maximum });
        }
        let mut elements = Vec::with_capacity(self.order() as usize);
        // `c0` is the least-significant catalog digit, so this traversal is
        // also increasing order under `pack`.
        for c1 in 0..self.p {
            for c0 in 0..self.p {
                elements.push(QuadraticElement { c0, c1 });
            }
        }
        Ok(elements)
    }

    fn add_unchecked(&self, left: QuadraticElement, right: QuadraticElement) -> QuadraticElement {
        QuadraticElement {
            c0: add_mod(left.c0, right.c0, self.p),
            c1: add_mod(left.c1, right.c1, self.p),
        }
    }

    fn mul_unchecked(&self, left: QuadraticElement, right: QuadraticElement) -> QuadraticElement {
        let product_t2 = mul_mod(left.c1, right.c1, self.p);
        QuadraticElement {
            c0: sub_mod(
                mul_mod(left.c0, right.c0, self.p),
                mul_mod(self.modulus_low[0], product_t2, self.p),
                self.p,
            ),
            c1: sub_mod(
                add_mod(
                    mul_mod(left.c0, right.c1, self.p),
                    mul_mod(left.c1, right.c0, self.p),
                    self.p,
                ),
                mul_mod(self.modulus_low[1], product_t2, self.p),
                self.p,
            ),
        }
    }

    fn pow_unchecked(&self, mut value: QuadraticElement, mut exponent: u128) -> QuadraticElement {
        let mut accumulator = self.one();
        while exponent != 0 {
            if exponent & 1 == 1 {
                accumulator = self.mul_unchecked(accumulator, value);
            }
            exponent >>= 1;
            if exponent != 0 {
                value = self.mul_unchecked(value, value);
            }
        }
        accumulator
    }
}

/// A canonical polynomial over an exact [`QuadraticField`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuadraticPoly {
    field: QuadraticField,
    coeffs: Vec<QuadraticElement>,
}

impl QuadraticPoly {
    pub fn zero(field: QuadraticField) -> Self {
        Self {
            field,
            coeffs: Vec::new(),
        }
    }

    pub fn one(field: QuadraticField) -> Self {
        let one = field.one();
        Self {
            field,
            coeffs: vec![one],
        }
    }

    pub fn x(field: QuadraticField) -> Self {
        let zero = field.zero();
        let one = field.one();
        Self {
            field,
            coeffs: vec![zero, one],
        }
    }

    pub fn constant(
        value: QuadraticElement,
        field: QuadraticField,
    ) -> Result<Self, QuadraticFieldError> {
        Self::from_coeffs(vec![value], field)
    }

    pub fn from_coeffs(
        coeffs: Vec<QuadraticElement>,
        field: QuadraticField,
    ) -> Result<Self, QuadraticFieldError> {
        for coefficient in &coeffs {
            field.validate_element(*coefficient)?;
        }
        let mut polynomial = Self { field, coeffs };
        polynomial.trim();
        Ok(polynomial)
    }

    pub fn field(&self) -> &QuadraticField {
        &self.field
    }

    pub fn coefficients(&self) -> &[QuadraticElement] {
        &self.coeffs
    }

    pub fn validate(&self) -> Result<(), QuadraticFieldError> {
        for coefficient in &self.coeffs {
            self.field.validate_element(*coefficient)?;
        }
        if self.coeffs.last() == Some(&self.field.zero()) {
            return Err(QuadraticFieldError::NoncanonicalPolynomial);
        }
        Ok(())
    }

    pub fn is_zero(&self) -> bool {
        self.coeffs.is_empty()
    }

    pub fn degree(&self) -> Option<usize> {
        self.coeffs.len().checked_sub(1)
    }

    pub fn lead(&self) -> QuadraticElement {
        self.coeffs
            .last()
            .copied()
            .unwrap_or_else(|| self.field.zero())
    }

    pub fn coeff(&self, index: usize) -> QuadraticElement {
        self.coeffs
            .get(index)
            .copied()
            .unwrap_or_else(|| self.field.zero())
    }

    pub fn add(&self, other: &Self) -> Result<Self, QuadraticFieldError> {
        self.check_binary(other)?;
        let mut coeffs = Vec::with_capacity(self.coeffs.len().max(other.coeffs.len()));
        for index in 0..self.coeffs.len().max(other.coeffs.len()) {
            coeffs.push(self.field.add(self.coeff(index), other.coeff(index))?);
        }
        Self::from_coeffs(coeffs, self.field.clone())
    }

    pub fn sub(&self, other: &Self) -> Result<Self, QuadraticFieldError> {
        self.check_binary(other)?;
        let mut coeffs = Vec::with_capacity(self.coeffs.len().max(other.coeffs.len()));
        for index in 0..self.coeffs.len().max(other.coeffs.len()) {
            coeffs.push(self.field.sub(self.coeff(index), other.coeff(index))?);
        }
        Self::from_coeffs(coeffs, self.field.clone())
    }

    pub fn neg(&self) -> Result<Self, QuadraticFieldError> {
        self.validate()?;
        let coeffs = self
            .coeffs
            .iter()
            .map(|coefficient| self.field.neg(*coefficient))
            .collect::<Result<Vec<_>, _>>()?;
        Self::from_coeffs(coeffs, self.field.clone())
    }

    pub fn mul(&self, other: &Self) -> Result<Self, QuadraticFieldError> {
        self.check_binary(other)?;
        if self.is_zero() || other.is_zero() {
            return Ok(Self::zero(self.field.clone()));
        }
        let mut coeffs = vec![self.field.zero(); self.coeffs.len() + other.coeffs.len() - 1];
        for (left_index, left) in self.coeffs.iter().enumerate() {
            for (right_index, right) in other.coeffs.iter().enumerate() {
                let product = self.field.mul(*left, *right)?;
                coeffs[left_index + right_index] =
                    self.field.add(coeffs[left_index + right_index], product)?;
            }
        }
        Self::from_coeffs(coeffs, self.field.clone())
    }

    pub fn scalar_mul(&self, scalar: QuadraticElement) -> Result<Self, QuadraticFieldError> {
        self.validate()?;
        self.field.validate_element(scalar)?;
        if scalar == self.field.zero() {
            return Ok(Self::zero(self.field.clone()));
        }
        let coeffs = self
            .coeffs
            .iter()
            .map(|coefficient| self.field.mul(*coefficient, scalar))
            .collect::<Result<Vec<_>, _>>()?;
        Self::from_coeffs(coeffs, self.field.clone())
    }

    pub fn monic(&self) -> Result<Self, QuadraticFieldError> {
        self.validate()?;
        let lead = self.lead();
        let inverse = self
            .field
            .inverse(lead)?
            .ok_or(QuadraticFieldError::ZeroPolynomial)?;
        self.scalar_mul(inverse)
    }

    pub fn divrem(&self, divisor: &Self) -> Result<(Self, Self), QuadraticFieldError> {
        self.check_binary(divisor)?;
        if divisor.is_zero() {
            return Err(QuadraticFieldError::DivisionByZeroPolynomial);
        }
        let divisor_degree = divisor.degree().expect("checked nonzero divisor");
        let divisor_lead_inverse = self
            .field
            .inverse(divisor.lead())?
            .ok_or(QuadraticFieldError::DivisionByZeroPolynomial)?;
        let mut remainder = self.clone();
        let mut quotient = Self::zero(self.field.clone());
        while let Some(remainder_degree) = remainder.degree() {
            if remainder_degree < divisor_degree {
                break;
            }
            let shift = remainder_degree - divisor_degree;
            let factor = self
                .field
                .mul(remainder.coeff(remainder_degree), divisor_lead_inverse)?;
            if quotient.coeffs.len() <= shift {
                quotient.coeffs.resize(shift + 1, self.field.zero());
            }
            quotient.coeffs[shift] = self.field.add(quotient.coeffs[shift], factor)?;
            let mut subtract = vec![self.field.zero(); shift + divisor.coeffs.len()];
            for (index, coefficient) in divisor.coeffs.iter().enumerate() {
                subtract[shift + index] = self.field.mul(factor, *coefficient)?;
            }
            remainder = remainder.sub(&Self::from_coeffs(subtract, self.field.clone())?)?;
        }
        quotient.trim();
        remainder.trim();
        Ok((quotient, remainder))
    }

    pub fn rem(&self, divisor: &Self) -> Result<Self, QuadraticFieldError> {
        Ok(self.divrem(divisor)?.1)
    }

    pub fn gcd(&self, other: &Self) -> Result<Self, QuadraticFieldError> {
        self.check_binary(other)?;
        let mut left = self.clone();
        let mut right = other.clone();
        while !right.is_zero() {
            let remainder = left.divrem(&right)?.1;
            left = right;
            right = remainder;
        }
        if left.is_zero() {
            Ok(left)
        } else {
            left.monic()
        }
    }

    /// Return `(g,s,t)` with `s*self+t*other=g` and monic `g`.
    pub fn ext_gcd(&self, other: &Self) -> Result<(Self, Self, Self), QuadraticFieldError> {
        self.check_binary(other)?;
        let field = self.field.clone();
        let mut old_r = self.clone();
        let mut r = other.clone();
        let mut old_s = Self::one(field.clone());
        let mut s = Self::zero(field.clone());
        let mut old_t = Self::zero(field.clone());
        let mut t = Self::one(field.clone());
        while !r.is_zero() {
            let quotient = old_r.divrem(&r)?.0;
            let next_r = old_r.sub(&quotient.mul(&r)?)?;
            old_r = r;
            r = next_r;
            let next_s = old_s.sub(&quotient.mul(&s)?)?;
            old_s = s;
            s = next_s;
            let next_t = old_t.sub(&quotient.mul(&t)?)?;
            old_t = t;
            t = next_t;
        }
        if old_r.is_zero() {
            return Ok((old_r, old_s, old_t));
        }
        let inverse = field
            .inverse(old_r.lead())?
            .ok_or(QuadraticFieldError::ZeroPolynomial)?;
        Ok((
            old_r.scalar_mul(inverse)?,
            old_s.scalar_mul(inverse)?,
            old_t.scalar_mul(inverse)?,
        ))
    }

    pub fn eval(&self, value: QuadraticElement) -> Result<QuadraticElement, QuadraticFieldError> {
        self.validate()?;
        self.field.validate_element(value)?;
        let mut accumulator = self.field.zero();
        for coefficient in self.coeffs.iter().rev() {
            accumulator = self
                .field
                .add(self.field.mul(accumulator, value)?, *coefficient)?;
        }
        Ok(accumulator)
    }

    pub fn derivative(&self) -> Result<Self, QuadraticFieldError> {
        self.validate()?;
        if self.coeffs.len() <= 1 {
            return Ok(Self::zero(self.field.clone()));
        }
        let mut coeffs = Vec::with_capacity(self.coeffs.len() - 1);
        for (degree, coefficient) in self.coeffs.iter().copied().enumerate().skip(1) {
            coeffs.push(
                self.field
                    .mul(coefficient, self.field.from_base(degree as u64))?,
            );
        }
        Self::from_coeffs(coeffs, self.field.clone())
    }

    fn trim(&mut self) {
        while self.coeffs.last() == Some(&self.field.zero()) {
            self.coeffs.pop();
        }
    }

    fn check_binary(&self, other: &Self) -> Result<(), QuadraticFieldError> {
        self.validate()?;
        other.validate()?;
        if self.field != other.field {
            return Err(QuadraticFieldError::PolynomialFieldMismatch);
        }
        Ok(())
    }
}

fn add_mod(left: u64, right: u64, modulus: u64) -> u64 {
    ((left as u128 + right as u128) % modulus as u128) as u64
}

fn sub_mod(left: u64, right: u64, modulus: u64) -> u64 {
    ((left as u128 + modulus as u128 - right as u128) % modulus as u128) as u64
}

fn neg_mod(value: u64, modulus: u64) -> u64 {
    if value == 0 {
        0
    } else {
        modulus - value
    }
}

fn mul_mod(left: u64, right: u64, modulus: u64) -> u64 {
    (left as u128 * right as u128 % modulus as u128) as u64
}

fn pow_mod(mut value: u64, mut exponent: u128, modulus: u64) -> u64 {
    let mut accumulator = 1 % modulus;
    while exponent != 0 {
        if exponent & 1 == 1 {
            accumulator = mul_mod(accumulator, value, modulus);
        }
        exponent >>= 1;
        if exponent != 0 {
            value = mul_mod(value, value, modulus);
        }
    }
    accumulator
}

#[cfg(test)]
mod tests {
    use super::*;

    fn relation_holds(field: &QuadraticField) {
        let t = field.element(0, 1).unwrap();
        let t_squared = field.square(t).unwrap();
        let [c0, c1] = field.modulus_low();
        assert_eq!(
            t_squared,
            field
                .element(neg_mod(c0, field.p), neg_mod(c1, field.p))
                .unwrap()
        );
    }

    #[test]
    fn small_fields_are_exact_and_closed() {
        for field in [
            QuadraticField::try_new(5, [2, 0]).unwrap(),
            QuadraticField::try_new(7, [1, 0]).unwrap(),
        ] {
            relation_holds(&field);
            let elements = field.enumerate_bounded(49).unwrap();
            assert_eq!(elements.len() as u128, field.order());
            assert!(elements
                .windows(2)
                .all(|pair| field.pack(pair[0]).unwrap() < field.pack(pair[1]).unwrap()));
            for left in &elements {
                assert_eq!(field.unpack(&field.pack(*left).unwrap()).unwrap(), *left);
                if *left != field.zero() {
                    let inverse = field.inverse(*left).unwrap().unwrap();
                    assert_eq!(field.mul(*left, inverse).unwrap(), field.one());
                }
                for right in &elements {
                    field.add(*left, *right).unwrap();
                    field.mul(*left, *right).unwrap();
                }
            }
        }
    }

    #[test]
    fn live_nonzero_linear_catalog_bases_are_retained() {
        let fields = [
            QuadraticField::try_new(2_147_483_647, [996_971_330, 270_963_791]).unwrap(),
            QuadraticField::try_new(34_359_738_421, [26_331_252_790, 2_511_667_419]).unwrap(),
        ];
        for field in fields {
            relation_holds(&field);
            let value = field.element(field.p - 1, field.p - 2).unwrap();
            let inverse = field.inverse(value).unwrap().unwrap();
            assert_eq!(field.mul(value, inverse).unwrap(), field.one());
            let packed = field.pack(value).unwrap();
            assert_eq!(field.unpack(&packed).unwrap(), value);
            assert!(packed.bits() > 64 || field.p == 2_147_483_647);
        }
    }

    #[test]
    fn malformed_fields_and_elements_fail_closed() {
        assert_eq!(
            QuadraticField::try_new(2, [1, 0]).unwrap_err(),
            QuadraticFieldError::CharacteristicNotOddPrime
        );
        assert_eq!(
            QuadraticField::try_new(9, [1, 0]).unwrap_err(),
            QuadraticFieldError::CharacteristicNotOddPrime
        );
        assert_eq!(
            QuadraticField::try_new(5, [5, 0]).unwrap_err(),
            QuadraticFieldError::ModulusCoefficientOutOfRange { index: 0 }
        );
        assert_eq!(
            QuadraticField::try_new(5, [1, 0]).unwrap_err(),
            QuadraticFieldError::ReducibleModulus
        );
        let field = QuadraticField::try_new(5, [2, 0]).unwrap();
        assert_eq!(
            field.element(5, 0).unwrap_err(),
            QuadraticFieldError::NoncanonicalElement
        );
        assert_eq!(
            field.unpack(&BigUint::from(25u32)).unwrap_err(),
            QuadraticFieldError::PackedElementOutOfRange
        );
        assert_eq!(
            field.divide(field.one(), field.zero()).unwrap_err(),
            QuadraticFieldError::DivisionByZeroElement
        );
    }

    #[test]
    fn polynomial_division_and_bezout_reconstruct() {
        let field = QuadraticField::try_new(5, [2, 0]).unwrap();
        let t = field.element(0, 1).unwrap();
        let one = field.one();
        let zero = field.zero();
        let left = QuadraticPoly::from_coeffs(vec![one, zero, one], field.clone()).unwrap();
        let right = QuadraticPoly::from_coeffs(vec![t, one], field.clone()).unwrap();
        let (quotient, remainder) = left.divrem(&right).unwrap();
        assert_eq!(quotient.mul(&right).unwrap().add(&remainder).unwrap(), left);

        let (gcd, s, u) = left.ext_gcd(&right).unwrap();
        assert_eq!(
            s.mul(&left).unwrap().add(&u.mul(&right).unwrap()).unwrap(),
            gcd
        );
        assert_eq!(gcd, left.gcd(&right).unwrap());
        assert_eq!(QuadraticPoly::x(field.clone()).eval(t).unwrap(), t);
        assert_eq!(left.derivative().unwrap().degree(), Some(1));
    }

    #[test]
    fn polynomial_field_mismatch_is_rejected() {
        let f5 = QuadraticField::try_new(5, [2, 0]).unwrap();
        let f7 = QuadraticField::try_new(7, [1, 0]).unwrap();
        let left = QuadraticPoly::one(f5);
        let right = QuadraticPoly::one(f7);
        assert_eq!(
            left.add(&right).unwrap_err(),
            QuadraticFieldError::PolynomialFieldMismatch
        );
    }
}
