//! Section 5.1 affine index-vector maps built from shifted columns.
//!
//! For raw coefficient vector `w(z) = w0 + sum_k z_k w_k`, the shifted column
//! matrix uses columns `t_j = t_j^orig + h_j e_1`.  The compensating map
//! subtracts `sum_j h_j w_j(z)` from coordinate `o=0`, so that
//!
//! ```text
//!   sum_j alpha_j(z) t_j = sum_j w_j(z) t_j^orig
//! ```
//!
//! and `alpha` is integral affine in the digit variables `z`.

use num_bigint::BigInt;
use num_traits::{Signed, Zero};

use crate::cryptanalysis::ecc2k130_l12_columns::ShiftedColumns;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AffineVectorMap {
    pub constant: Vec<BigInt>,
    pub linear: Vec<Vec<BigInt>>,
}

impl AffineVectorMap {
    pub fn new(constant: Vec<BigInt>, linear: Vec<Vec<BigInt>>) -> Result<Self, String> {
        let dim = constant.len();
        if linear.iter().any(|row| row.len() != dim) {
            return Err("affine linear map dimension mismatch".into());
        }
        Ok(Self { constant, linear })
    }

    pub fn dim(&self) -> usize {
        self.constant.len()
    }

    pub fn vars(&self) -> usize {
        self.linear.len()
    }

    pub fn eval(&self, z: &[BigInt]) -> Result<Vec<BigInt>, String> {
        if z.len() != self.vars() {
            return Err("digit vector length mismatch".into());
        }
        let mut out = self.constant.clone();
        for (k, zk) in z.iter().enumerate() {
            for (j, c) in self.linear[k].iter().enumerate() {
                out[j] += zk * c;
            }
        }
        Ok(out)
    }

    pub fn l1_bound(&self) -> BigInt {
        let mut max = self
            .constant
            .iter()
            .map(|x| x.abs())
            .fold(BigInt::zero(), |a, b| if b > a { b } else { a });
        let var_sum: BigInt = self
            .linear
            .iter()
            .map(|row| row.iter().map(|x| x.abs()).fold(BigInt::zero(), |a, b| a + b))
            .fold(BigInt::zero(), |a, b| a + b);
        max += var_sum;
        max
    }
}

/// Apply the Section 5.1 shift compensation to a raw affine map.
pub fn compensate_column_shifts(
    columns: &ShiftedColumns,
    raw: &AffineVectorMap,
) -> Result<AffineVectorMap, String> {
    if raw.dim() != columns.columns.len() {
        return Err("raw map dimension does not match column count".into());
    }
    let s = columns.columns.len();
    let vars = raw.vars();
    let shifts: Vec<BigInt> = columns.columns.iter().map(|c| BigInt::from(c.shift)).collect();

    let mut comp_const = BigInt::zero();
    for j in 0..s {
        comp_const += &shifts[j] * &raw.constant[j];
    }
    let mut constant = raw.constant.clone();
    constant[0] -= comp_const;

    let mut linear = raw.linear.clone();
    for k in 0..vars {
        let mut comp = BigInt::zero();
        for j in 0..s {
            comp += &shifts[j] * &raw.linear[k][j];
        }
        linear[k][0] -= comp;
    }
    Ok(AffineVectorMap { constant, linear })
}

/// Column matrix multiplication with the shifted (representative) columns.
pub fn multiply_shifted_columns(columns: &ShiftedColumns, coeffs: &[BigInt]) -> Result<(BigInt, BigInt), String> {
    if coeffs.len() != columns.columns.len() {
        return Err("coefficient vector length mismatch".into());
    }
    let mut a = BigInt::zero();
    let mut b = BigInt::zero();
    for (c, v) in columns.columns.iter().zip(coeffs) {
        a += v * &c.shifted.0;
        b += v * &c.shifted.1;
    }
    Ok((a, b))
}

/// Column matrix multiplication with the *unshifted* original columns.
pub fn multiply_original_columns(columns: &ShiftedColumns, coeffs: &[BigInt]) -> Result<(BigInt, BigInt), String> {
    if coeffs.len() != columns.columns.len() {
        return Err("coefficient vector length mismatch".into());
    }
    let mut a = BigInt::zero();
    let mut b = BigInt::zero();
    for (c, v) in columns.columns.iter().zip(coeffs) {
        a += v * &c.original.0;
        b += v * &c.original.1;
    }
    Ok((a, b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::binary_ecc::f2m::{F2mElement, IrreduciblePoly};
    use crate::cryptanalysis::ecc2k130_l12_columns::build_shifted_columns;
    use crate::cryptanalysis::ecc2k130_l12_real_columns::build_ecc2k130_real_columns;

    #[test]
    fn compensation_identity_on_real_ecc2k130_columns() {
        let cols = build_ecc2k130_real_columns().unwrap();
        let s = cols.s0;
        // Raw affine map: constant plus two digit variables with small
        // coefficients on each column.
        let constant: Vec<BigInt> = (0..s).map(|j| BigInt::from((j as i64) - 3)).collect();
        let lin0: Vec<BigInt> = (0..s).map(|j| BigInt::from(((j * 7 + 1) % 5) as i64 - 2)).collect();
        let lin1: Vec<BigInt> = (0..s).map(|j| BigInt::from(((j * 3 + 2) % 4) as i64 - 1)).collect();
        let raw = AffineVectorMap::new(constant, vec![lin0, lin1]).unwrap();
        let alpha = compensate_column_shifts(&cols, &raw).unwrap();
        for z in [vec![BigInt::from(1), BigInt::from(-2)], vec![BigInt::from(0), BigInt::from(3)]] {
            let w = raw.eval(&z).unwrap();
            let a = alpha.eval(&z).unwrap();
            let lhs = multiply_shifted_columns(&cols, &a).unwrap();
            let rhs = multiply_original_columns(&cols, &w).unwrap();
            assert_eq!(lhs, rhs);
        }
        assert!(alpha.l1_bound() >= BigInt::from(0));
    }

    #[test]
    fn compensation_on_small_synthetic_columns() {
        let irr = IrreduciblePoly::deg_8();
        let _ = F2CtxProbe { irr: &irr, m: 8 };
        let mut ctr = 1u64;
        let image = |a: &BigInt, b: &BigInt| -> Option<F2mElement> {
            if a.is_zero() && b.is_zero() { return None; }
            let x = F2mElement::from_biguint(&num_bigint::BigUint::from(ctr), 8);
            ctr = (ctr + 1) % 250 + 1;
            Some(x)
        };
        let cols = build_shifted_columns(3, 5, image).unwrap();
        let s = cols.s0;
        let raw = AffineVectorMap::new(
            (0..s).map(|j| BigInt::from((j + 1) as i64)).collect(),
            vec![(0..s).map(|j| BigInt::from((j % 3) as i64)).collect()],
        )
        .unwrap();
        let alpha = compensate_column_shifts(&cols, &raw).unwrap();
        let z = vec![BigInt::from(4u8)];
        let lhs = multiply_shifted_columns(&cols, &alpha.eval(&z).unwrap()).unwrap();
        let rhs = multiply_original_columns(&cols, &raw.eval(&z).unwrap()).unwrap();
        assert_eq!(lhs, rhs);
    }

    struct F2CtxProbe<'a> {
        irr: &'a IrreduciblePoly,
        m: u32,
    }
}
