//! Section 5.1 shifted columns evaluated on the actual `F_{2^131}`
//! ECC2K-130 public curve and target.

use num_bigint::{BigInt, BigUint, Sign};
use num_traits::{One, Zero};

use crate::binary_ecc::curve::{point_add, scalar_mul, BinaryCurve, BinaryPoint};
use crate::binary_ecc::f2m::{F2mElement, IrreduciblePoly};
use crate::cryptanalysis::ecc2k130_l12_columns::{build_shifted_columns, ShiftedColumns};
use crate::cryptanalysis::ecc2k130_l12_digits::ecc2k130_formal_schedule;

const GENERATOR_X: &str = "051C99BFA6F18DE467C80C23B98C7994AA";
const GENERATOR_Y: &str = "042EA2D112ECEC71FCF7E000D7EFC978BD";
const TARGET_X: &str = "06C997F3E7F2C66A4A5D2FDA13756A37B1";
const TARGET_Y: &str = "04A38D11829D32D347BD0C0F584D546E9A";

/// Public ECC2K-130 curve object `y^2 + xy = x^3 + 1` over F_2^131 with
/// the published generator and target.
pub fn public_curve_and_target() -> (BinaryCurve, BinaryPoint, BinaryPoint) {
    let irr = IrreduciblePoly {
        degree: 131,
        low_terms: vec![0, 1, 2, 13],
    };
    let p = BinaryPoint::Affine {
        x: F2mElement::from_hex(GENERATOR_X, 131),
        y: F2mElement::from_hex(GENERATOR_Y, 131),
    };
    let q = BinaryPoint::Affine {
        x: F2mElement::from_hex(TARGET_X, 131),
        y: F2mElement::from_hex(TARGET_Y, 131),
    };
    let curve = BinaryCurve {
        m: 131,
        irreducible: irr,
        a: F2mElement::zero(131),
        b: F2mElement::one(131),
        generator: p.clone(),
        order: BigUint::zero(),
        cofactor: BigUint::one(),
    };
    (curve, p, q)
}

fn signed_scalar_mul(curve: &BinaryCurve, pt: BinaryPoint, signed: &BigInt) -> BinaryPoint {
    if signed.is_zero() { return BinaryPoint::Infinity; }
    let abs: BigUint = signed.magnitude().clone();
    let r = scalar_mul(curve, &pt, &abs);
    if signed.sign() == Sign::Minus {
        crate::binary_ecc::curve::point_neg(&r)
    } else {
        r
    }
}

/// Build the actual Section 5.1 shifted column family `d=4`, `B=2^34+1`
/// using the published generator P and target Q on the real ECC2K-130 curve.
pub fn build_ecc2k130_real_columns() -> Result<ShiftedColumns, String> {
    let (curve, p, q) = public_curve_and_target();
    let sched = ecc2k130_formal_schedule();
    let image = |a: &BigInt, b: &BigInt| -> Option<F2mElement> {
        let ap = signed_scalar_mul(&curve, p.clone(), a);
        let bq = signed_scalar_mul(&curve, q.clone(), b);
        let sum = point_add(&curve, &ap, &bq);
        match sum {
            BinaryPoint::Infinity => None,
            BinaryPoint::Affine { x, .. } => Some(x),
        }
    };
    build_shifted_columns(sched.d, sched.b, image)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_real_ecc2k130_shifted_columns() {
        let cols = build_ecc2k130_real_columns().unwrap();
        assert_eq!(cols.s0, 11);
        assert_eq!(cols.columns.len(), 11);
        for i in 0..cols.columns.len() {
            for j in 0..i {
                assert_ne!(cols.columns[i].x, cols.columns[j].x, "column x collision");
            }
        }
    }
}
