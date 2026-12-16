//! Normalize supplied rank-two elliptic-net entries in the Certicom fields.
//! Inputs are canonical integers or polynomial bitsets (bit i represents z^i).
//! This operation neither constructs a net from points nor checks its recurrences.

use crate::binary_ecc::{F2mElement, IrreduciblePoly};
use crate::ecc::certicom;
use num_bigint::BigUint;
use num_traits::{One, Zero};
use std::sync::LazyLock;

const DEGREE: u32 = 131;
// The SECG sect131 polynomial in IrreduciblePoly::deg_131 is different.
static BINARY: LazyLock<IrreduciblePoly> = LazyLock::new(|| {
    certicom::binary_challenge("ECC2-131")
        .unwrap()
        .0
        .irreducible
});
static PRIME: LazyLock<BigUint> =
    LazyLock::new(|| certicom::prime_challenge("ECCp-131").unwrap().0.p);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Curve {
    Ecc2k130,
    Ecc2_131,
    Eccp131,
}

impl Curve {
    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "ecc2k-130" => Some(Self::Ecc2k130),
            "ecc2-130" | "ecc2-131" => Some(Self::Ecc2_131),
            "eccp-130" | "eccp-131" => Some(Self::Eccp131),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Ecc2k130 => "ECC2K-130",
            Self::Ecc2_131 => "ECC2-131",
            Self::Eccp131 => "ECCp-131",
        }
    }

    fn contains(self, v: &BigUint) -> bool {
        match self {
            Self::Eccp131 => v < &*PRIME,
            _ => v.bits() <= u64::from(DEGREE),
        }
    }

    fn mul(self, a: &BigUint, b: &BigUint) -> BigUint {
        match self {
            Self::Eccp131 => a * b % &*PRIME,
            _ => F2mElement::from_biguint(a, DEGREE)
                .mul(&F2mElement::from_biguint(b, DEGREE), &BINARY)
                .to_biguint(),
        }
    }

    fn inverse(self, a: &BigUint) -> Option<BigUint> {
        match self {
            Self::Eccp131 => a.modinv(&PRIME),
            _ => F2mElement::from_biguint(a, DEGREE)
                .flt_inverse(&BINARY)
                .map(|v| v.to_biguint()),
        }
    }

    fn pow(self, base: &BigUint, exponent: u32) -> BigUint {
        let mut value = BigUint::one();
        for i in (0..u32::BITS - exponent.leading_zeros()).rev() {
            value = self.mul(&value, &value);
            if exponent & (1 << i) != 0 {
                value = self.mul(&value, base);
            }
        }
        value
    }
}

/// The three coefficients of a quadratic rescaling, plus the inverse
/// of the mixed coefficient for negative products of indices.
pub struct Normalizer {
    curve: Curve,
    x: BigUint,
    y: BigUint,
    mixed: BigUint,
    mixed_inv: BigUint,
}

impl Normalizer {
    /// Supply W(1,0), W(0,1), W(1,1). Zero or noncanonical anchors fail.
    pub fn new(curve: Curve, a: &BigUint, b: &BigUint, c: &BigUint) -> Option<Self> {
        if [a, b, c].iter().any(|v| v.is_zero() || !curve.contains(v)) {
            return None;
        }
        let x = curve.inverse(a)?;
        let y = curve.inverse(b)?;
        let mixed = curve.mul(&curve.mul(a, b), &curve.inverse(c)?);
        let mixed_inv = curve.mul(&curve.mul(&x, &y), c);
        Some(Self {
            curve,
            x,
            y,
            mixed,
            mixed_inv,
        })
    }

    /// Return W(m,n) x^(m²) y^(n²) mixed^(mn), including zero.
    /// A noncanonical input value returns None.
    pub fn normalize(&self, m: i8, n: i8, value: &BigUint) -> Option<BigUint> {
        let f = self.curve;
        if !f.contains(value) {
            return None;
        }
        let (m, n) = (i32::from(m), i32::from(n));
        let z = if m * n < 0 {
            &self.mixed_inv
        } else {
            &self.mixed
        };
        let v = f.mul(value, &f.pow(&self.x, (m * m) as u32));
        let v = f.mul(&v, &f.pow(&self.y, (n * n) as u32));
        Some(f.mul(&v, &f.pow(z, (m * n).unsigned_abs())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cryptanalysis::ecc2k130_index_calculus;

    const CURVES: [Curve; 3] = [Curve::Ecc2k130, Curve::Ecc2_131, Curve::Eccp131];

    #[test]
    fn field_parameters_and_aliases() {
        let k = ecc2k130_index_calculus::curve().unwrap().curve;
        assert_eq!(k.irreducible.degree, BINARY.degree);
        assert_eq!(k.irreducible.low_terms, BINARY.low_terms);
        let top = BigUint::one() << 130;
        for f in CURVES {
            assert_eq!(Curve::from_name(f.name()), Some(f));
            if f != Curve::Eccp131 {
                assert_eq!(f.mul(&top, &2u8.into()), 0x2007u32.into());
            }
        }
        assert_eq!(Curve::from_name("ECC2-130"), Some(Curve::Ecc2_131));
        assert_eq!(Curve::from_name("ECCp-130"), Some(Curve::Eccp131));
        assert_eq!(Curve::from_name("ECC2K-131"), None);
        let last = &*PRIME - 1u32;
        assert_eq!(Curve::Eccp131.mul(&last, &last), BigUint::one());
    }

    #[test]
    fn rejects_out_of_range_and_zero_anchors_but_keeps_zero_values() {
        let one = BigUint::one();
        let zero = BigUint::zero();
        for f in CURVES {
            let limit = if f == Curve::Eccp131 {
                PRIME.clone()
            } else {
                &one << 131
            };
            for bad in [&zero, &limit] {
                assert!(Normalizer::new(f, bad, &one, &one).is_none());
                assert!(Normalizer::new(f, &one, bad, &one).is_none());
                assert!(Normalizer::new(f, &one, &one, bad).is_none());
            }
            let scale = Normalizer::new(f, &one, &one, &one).unwrap();
            assert_eq!(scale.normalize(-128, 127, &limit), None);
            assert_eq!(scale.normalize(-128, 127, &zero), Some(zero.clone()));
        }
    }

    #[test]
    fn scaled_signed_entries_and_anchors() {
        let (a, b, z) = (
            (BigUint::one() << 130) + 17u32,
            (BigUint::one() << 64) + 5u32,
            7u32.into(),
        );
        for f in CURVES {
            let c = f.mul(&f.mul(&a, &b), &z);
            let scale = Normalizer::new(f, &a, &b, &c).unwrap();
            for (m, n, v) in [(1, 0, &a), (0, 1, &b), (1, 1, &c)] {
                assert_eq!(scale.normalize(m, n, v), Some(BigUint::one()));
            }
            // Undo a^4 b z^-2 at (-2,1).
            let raw = f.mul(
                &f.mul(&f.pow(&a, 4), &b),
                &f.inverse(&f.pow(&z, 2)).unwrap(),
            );
            assert_eq!(scale.normalize(-2, 1, &f.mul(&raw, &c)), Some(c.clone()));
            // For a=b and c=a^2 the mixed factor is one.
            let scale = Normalizer::new(f, &a, &a, &f.mul(&a, &a)).unwrap();
            assert_eq!(
                scale.normalize(-128, -128, &f.pow(&a, 32768)),
                Some(BigUint::one())
            );
        }
    }
}
