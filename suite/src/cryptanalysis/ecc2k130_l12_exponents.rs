//! Section 6.2 quadratic exponent package for branch prefactor `S_eps(v)`.
//!
//! For an affine index map `v(z)`, builds exact rational quadratic forms
//! for the exponents
//!
//! ```text
//!   T(v_j) = v_j(v_j-1)/2,
//!   A_j(v) = 2v_j^2 - v_j sum_i v_i,
//!   v_i v_j,
//!   D_v - 1 = sum_j A_j(v) + sum_{i<j} v_i v_j - 1.
//! ```
//!
//! These are the quadratic exponent rows that Section 6.2 must pass to the
//! multi-axis quadratic-phase evaluator after clearing denominators.

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Zero};

use crate::cryptanalysis::ecc2k130_l12_vectors::AffineVectorMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RationalQuadratic {
    pub c0: BigRational,
    pub linear: Vec<BigRational>,
    /// Dense coefficient matrix: Q(z)=c0+lin·z+Σ_{i,j} q[i][j] z_i z_j.
    pub q: Vec<Vec<BigRational>>,
}

impl RationalQuadratic {
    pub fn zero(vars: usize) -> Self {
        Self {
            c0: BigRational::zero(),
            linear: vec![BigRational::zero(); vars],
            q: vec![vec![BigRational::zero(); vars]; vars],
        }
    }

    pub fn constant(vars: usize, c: BigRational) -> Self {
        let mut r = Self::zero(vars);
        r.c0 = c;
        r
    }

    /// Affine form `c + Σ a_i z_i` as a quadratic with zero quadratic part.
    pub fn affine(c: &BigInt, a: &[BigInt]) -> Self {
        let n = a.len();
        let mut r = Self::zero(n);
        r.c0 = BigRational::from_integer(c.clone());
        for i in 0..n {
            r.linear[i] = BigRational::from_integer(a[i].clone());
        }
        r
    }

    pub fn add(&self, other: &Self) -> Self {
        let n = self.linear.len();
        let mut r = Self::zero(n);
        r.c0 = &self.c0 + &other.c0;
        for i in 0..n {
            r.linear[i] = &self.linear[i] + &other.linear[i];
            for j in 0..n {
                r.q[i][j] = &self.q[i][j] + &other.q[i][j];
            }
        }
        r
    }

    pub fn neg(&self) -> Self {
        let n = self.linear.len();
        let mut r = Self::zero(n);
        r.c0 = -&self.c0;
        for i in 0..n {
            r.linear[i] = -&self.linear[i];
            for j in 0..n {
                r.q[i][j] = -&self.q[i][j];
            }
        }
        r
    }

    pub fn sub(&self, other: &Self) -> Self {
        self.add(&other.neg())
    }

    pub fn scale(&self, s: &BigRational) -> Self {
        let n = self.linear.len();
        let mut r = Self::zero(n);
        r.c0 = &self.c0 * s;
        for i in 0..n {
            r.linear[i] = &self.linear[i] * s;
            for j in 0..n {
                r.q[i][j] = &self.q[i][j] * s;
            }
        }
        r
    }

    /// Product of two affine forms.
    pub fn mul_affine(a_c: &BigInt, a: &[BigInt], b_c: &BigInt, b: &[BigInt]) -> Self {
        let n = a.len();
        let mut r = Self::zero(n);
        r.c0 = BigRational::from_integer(a_c * b_c);
        for i in 0..n {
            let t1 = &a[i] * b_c;
            let t2 = a_c * &b[i];
            r.linear[i] = BigRational::from_integer(t1 + t2);
            for j in 0..n {
                r.q[i][j] = BigRational::from_integer(&a[i] * &b[j]);
            }
        }
        r
    }

    pub fn eval(&self, z: &[BigInt]) -> BigRational {
        let n = self.linear.len();
        let mut acc = self.c0.clone();
        for i in 0..n {
            acc += &self.linear[i] * BigRational::from_integer(z[i].clone());
            for j in 0..n {
                acc += &self.q[i][j]
                    * BigRational::from_integer(z[i].clone())
                    * BigRational::from_integer(z[j].clone());
            }
        }
        acc
    }
}

#[derive(Clone, Debug)]
pub struct BranchExponents {
    pub t_u: Vec<RationalQuadratic>,       // T(v_j)
    pub theta_j: Vec<RationalQuadratic>,   // -A_j(v) for denominator J
    pub theta_pairs: Vec<Vec<RationalQuadratic>>, // -v_i v_j for denominator J
    pub d_v_minus_one: RationalQuadratic,  // D_v - 1 for g exponent
}

/// Build the Section 6.2 exponent forms for a branch index map `v(z)`.
pub fn build_branch_exponents(v: &AffineVectorMap) -> Result<BranchExponents, String> {
    let d = v.dim();
    let vars = v.vars();
    if vars == 0 {
        return Err("affine map must have at least one variable".into());
    }
    // Affine forms for each vector coordinate v_j(z).
    let mut v_forms: Vec<RationalQuadratic> = Vec::with_capacity(d);
    for j in 0..d {
        let a: Vec<BigInt> = v.linear.iter().map(|row| row[j].clone()).collect();
        v_forms.push(RationalQuadratic::affine(&v.constant[j], &a));
    }
    let mut sum_v = RationalQuadratic::zero(vars);
    for f in &v_forms {
        sum_v = sum_v.add(f);
    }
    let one = RationalQuadratic::constant(vars, BigRational::one());
    let two = BigRational::from_integer(BigInt::from(2u8));
    let half = BigRational::new(BigInt::from(1u8), BigInt::from(2u8));

    let mut t_u = Vec::with_capacity(d);
    let mut theta_j = Vec::with_capacity(d);
    for j in 0..d {
        let cj = &v.constant[j];
        let aj: Vec<BigInt> = v.linear.iter().map(|row| row[j].clone()).collect();
        // v_j^2
        let vj2 = RationalQuadratic::mul_affine(cj, &aj, cj, &aj);
        // T(v_j) = (v_j^2 - v_j)/2
        t_u.push(vj2.sub(&v_forms[j]).scale(&half));
        // A_j = 2 v_j^2 - v_j * sum_i v_i
        let vj_sum = rational_mul(&v_forms[j], &sum_v)?;
        let a_j = vj2.scale(&two).sub(&vj_sum);
        theta_j.push(a_j.neg()); // denominator exponent -A_j
    }
    let mut theta_pairs = Vec::with_capacity(d);
    let mut d_v = RationalQuadratic::zero(vars);
    for j in 0..d {
        // d_v accumulates A_j.
        let cj = &v.constant[j];
        let aj: Vec<BigInt> = v.linear.iter().map(|row| row[j].clone()).collect();
        let vj2 = RationalQuadratic::mul_affine(cj, &aj, cj, &aj);
        let vj_sum = rational_mul(&v_forms[j], &sum_v)?;
        let a_j = vj2.scale(&two).sub(&vj_sum);
        d_v = d_v.add(&a_j);
    }
    for i in 0..d {
        let mut row = Vec::with_capacity(i);
        for j in 0..i {
            let prod = rational_mul(&v_forms[i], &v_forms[j])?;
            d_v = d_v.add(&prod);
            row.push(prod.neg()); // denominator exponent -v_i v_j
        }
        theta_pairs.push(row);
    }
    let d_v_minus_one = d_v.sub(&one);
    Ok(BranchExponents {
        t_u,
        theta_j,
        theta_pairs,
        d_v_minus_one,
    })
}

/// Multiply two general rational quadratics, truncated at degree two (all
/// our uses are products of affine forms, where this is exact).
fn rational_mul(a: &RationalQuadratic, b: &RationalQuadratic) -> Result<RationalQuadratic, String> {
    let n = a.linear.len();
    if b.linear.len() != n {
        return Err("quadratic form dimension mismatch".into());
    }
    let mut r = RationalQuadratic::zero(n);
    r.c0 = &a.c0 * &b.c0;
    for i in 0..n {
        r.linear[i] = &a.linear[i] * &b.c0 + &a.c0 * &b.linear[i];
        for j in 0..n {
            // Degree-2 part includes a.q * b.c0 + a.c0 * b.q + linear*linear;
            // affine factors have q=0, but include the full formula for safety.
            r.q[i][j] = &a.q[i][j] * &b.c0
                + &a.c0 * &b.q[i][j]
                + &a.linear[i] * &b.linear[j];
        }
    }
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cryptanalysis::ecc2k130_l12_columns::build_shifted_columns;
    use crate::cryptanalysis::ecc2k130_l12_digits::split_odd_digit_chain;
    use crate::cryptanalysis::ecc2k130_l12_edges::build_edge_terms;
    use crate::cryptanalysis::ecc2k130_l12_real_columns::build_ecc2k130_real_columns;
    use crate::binary_ecc::f2m::F2mElement;

    #[test]
    fn builds_exponents_for_real_ecc2k130_edge_map() {
        let cols = build_ecc2k130_real_columns().unwrap();
        let order = num_bigint::BigUint::parse_bytes(
            b"680564733841876926932320129493409985129",
            10,
        )
        .unwrap();
        let order_int = BigInt::from_biguint(num_bigint::Sign::Plus, order.clone());
        let terms = crate::cryptanalysis::ecc2k130_l12_edges::build_ecc2k130_real_edge_terms(
            &cols, &order_int, true,
        )
        .unwrap();
        let map = &terms[0].ordinary[0];
        let exps = build_branch_exponents(map).unwrap();
        let z: Vec<BigInt> = (0..map.vars() as i64).map(|k| BigInt::from(k + 1)).collect();
        // Verify exponent values against direct integer formulas using v(z).
        let v_eval = map.eval(&z).unwrap();
        let sum_v: BigInt = v_eval.iter().sum();
        let d = v_eval.len();
        for j in 0..d {
            let vj = &v_eval[j];
            let direct_t = vj * (vj - BigInt::from(1u8)) / BigInt::from(2u8);
            assert_eq!(exps.t_u[j].eval(&z), BigRational::from_integer(direct_t));
            let direct_a = BigInt::from(2u8) * vj * vj - vj * &sum_v;
            assert_eq!(exps.theta_j[j].eval(&z), BigRational::from_integer(-direct_a));
        }
        let mut d_v_direct = BigInt::zero();
        for j in 0..d {
            let vj = &v_eval[j];
            d_v_direct += BigInt::from(2u8) * vj * vj - vj * &sum_v;
        }
        for i in 0..d {
            for j in 0..i {
                d_v_direct += &v_eval[i] * &v_eval[j];
            }
        }
        assert_eq!(
            exps.d_v_minus_one.eval(&z),
            BigRational::from_integer(d_v_direct - BigInt::from(1u8))
        );
        let _ = F2mElement::zero(8);
    }
}
