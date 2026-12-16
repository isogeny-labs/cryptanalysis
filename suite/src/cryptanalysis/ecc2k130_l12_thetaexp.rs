//! Section 6.2 theta-index expansion variables for ordinary branch-net
//! factors `W_eps(v) = S_eps(v) Theta_t(U(v))`.
//!
//! With `Theta_t(Z)=sum_l (-1)^l t^{T_l} Z^l` (`T_l=l(l-1)/2`), one theta
//! index `l in [-K0, K0+1]` contributes:
//! ```text
//!   t exponent:  T_l
//!   U_j exponent: l * v_j(z)   (affine in the digit variables z)
//! ```
//! The returned terms are the per-index quadratic-expansion rows that later
//! combine with the branch prefactor exponents into the plan-phase boxes.

use num_bigint::BigInt;
use num_rational::BigRational;

use crate::cryptanalysis::ecc2k130_l12_vectors::AffineVectorMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThetaIndexTerm {
    pub l: i64,
    pub t_exp: BigInt,
    /// U_j exponent `l * v_j(z)`: constant and linear rows per digit var.
    pub u_constant: Vec<BigInt>,
    pub u_linear: Vec<Vec<BigInt>>,
}

impl ThetaIndexTerm {
    pub fn eval_u_exponents(&self, z: &[BigInt]) -> Result<Vec<BigInt>, String> {
        if z.len() != self.u_linear.len() {
            return Err("theta term variable count mismatch".into());
        }
        let mut out = self.u_constant.clone();
        for (k, zk) in z.iter().enumerate() {
            for j in 0..out.len() {
                out[j] += zk * &self.u_linear[k][j];
            }
        }
        Ok(out)
    }

    /// Scalar `t`-exponent polynomial including the quadratic cross terms
    /// `l * v_j(z)` when `v` is affine: represent as a big-integer coefficient
    /// of `l` is handled in `theta_phase_coefficients`.
    pub fn t_exp_rational(&self) -> BigRational {
        BigRational::from_integer(self.t_exp.clone())
    }
}

/// Expand `Theta_t(U(v(z)))` for theta indices in `[-k0, k0+1]`.
pub fn theta_expansion_terms(
    v: &AffineVectorMap,
    k0: i64,
) -> Result<Vec<ThetaIndexTerm>, String> {
    if k0 < 0 {
        return Err("theta cutoff K0 must be nonnegative".into());
    }
    let mut out = Vec::with_capacity((2 * k0 + 2) as usize);
    for l in -k0..=(k0 + 1) {
        let l_big = BigInt::from(l);
        let t_val = l_big.clone() * (l_big.clone() - BigInt::from(1u8)) / BigInt::from(2u8);
        let u_constant: Vec<BigInt> = v
            .constant
            .iter()
            .map(|c| &l_big * c)
            .collect();
        let u_linear: Vec<Vec<BigInt>> = v
            .linear
            .iter()
            .map(|row| row.iter().map(|c| &l_big * c).collect())
            .collect();
        out.push(ThetaIndexTerm {
            l,
            t_exp: t_val,
            u_constant,
            u_linear,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cryptanalysis::ecc2k130_l12_edges::build_ecc2k130_real_edge_terms;
    use crate::cryptanalysis::ecc2k130_l12_real_columns::build_ecc2k130_real_columns;

    #[test]
    fn theta_index_expansion_matches_direct_l_times_v_on_real_map() {
        let cols = build_ecc2k130_real_columns().unwrap();
        let order = num_bigint::BigUint::parse_bytes(
            b"680564733841876926932320129493409985129",
            10,
        )
        .unwrap();
        let order_int = BigInt::from_biguint(num_bigint::Sign::Plus, order);
        let terms = build_ecc2k130_real_edge_terms(&cols, &order_int, true).unwrap();
        let map = &terms[0].ordinary[0];
        let k0 = 3i64;
        let theta_terms = theta_expansion_terms(map, k0).unwrap();
        assert_eq!(theta_terms.len(), (2 * k0 + 2) as usize);
        let z: Vec<BigInt> = (0..map.vars() as i64).map(|k| BigInt::from(k + 2)).collect();
        let v_val = map.eval(&z).unwrap();
        for term in &theta_terms {
            let l_big = BigInt::from(term.l);
            let direct_t = &l_big * (&l_big - BigInt::from(1u8)) / BigInt::from(2u8);
            assert_eq!(term.t_exp, direct_t);
            let exponents = term.eval_u_exponents(&z).unwrap();
            for j in 0..v_val.len() {
                assert_eq!(exponents[j], &l_big * &v_val[j]);
            }
        }
    }
}
