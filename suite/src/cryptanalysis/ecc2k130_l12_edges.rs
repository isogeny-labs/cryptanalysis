//! Section 5.1/5.3 affine edge terms built from the real ECC2K-130
//! shifted columns and odd-digit chain.
//!
//! Each index `mu*v + delta*e` (with `v = i e1 + u`, `u in {0,-e2}`) is
//! encoded as the raw column convolution of the base-`B` digits of `mu` with
//! the free digit variables `z_0..z_{d-1}`, plus the vector for `mu*u`, then
//! shift-compensated to the integral affine map `alpha(z)`.

use num_bigint::BigInt;
use num_traits::{One, Signed, Zero};

use crate::cryptanalysis::ecc2k130_l12_columns::ShiftedColumns;
use crate::cryptanalysis::ecc2k130_l12_digits::{split_odd_digit_chain, DigitStep};
use crate::cryptanalysis::ecc2k130_l12_vectors::{
    compensate_column_shifts, multiply_shifted_columns, AffineVectorMap,
};

#[derive(Clone, Debug)]
pub struct AffineEdgeTerm {
    pub ordinary: Vec<AffineVectorMap>,
    pub quotients: Vec<(u64, AffineVectorMap)>,
}

fn base_rep(columns: &ShiftedColumns) -> BigInt {
    BigInt::from(columns.b)
}

fn low_digits(mu: &BigInt, d: u64, b: &BigInt) -> (Vec<BigInt>, BigInt) {
    let mut work = mu.clone();
    let mut digits = Vec::with_capacity(d as usize);
    for _ in 0..d {
        let q = &work / b;
        let r = &work - &q * b;
        digits.push(r);
        work = q;
    }
    (digits, work) // remainder is floor(mu / B^d)
}

/// Build the raw affine vector map for the lattice index `mu*v + delta*e`,
/// where `v = i*e1 + u`, `i = sum_{k<d} z_k B^k`.
pub fn build_raw_index_map(
    columns: &ShiftedColumns,
    d: u64,
    mu: &BigInt,
    delta: &BigInt,
    search_u_minus_e2: bool,
) -> Result<AffineVectorMap, String> {
    let s = columns.columns.len();
    let b = base_rep(columns);
    let (mut digits, quotient) = low_digits(mu, d, &b);
    // Absorb floor(mu / B^d) into the last digit: adding q*B to digit d-1
    // multiplies by B^{d-1} -> q*B^d.
    if !quotient.is_zero() {
        digits[(d - 1) as usize] += &quotient * &b;
    }
    let vars = d as usize;
    let mut constant = vec![BigInt::zero(); s];
    let mut linear = vec![vec![BigInt::zero(); s]; vars];

    // First coordinate: sum_h (sum_{j+k=h} mu_j z_k) B^h + delta.
    for h in 0..(2 * d as usize - 1) {
        for k in 0..vars {
            if h >= k && (h - k) < d as usize {
                let j = h - k;
                linear[k][h] = digits[j].clone();
            }
        }
    }
    constant[0] = delta.clone();

    // Second block encodes mu*u; u=-e2 gives -mu*e2.
    if search_u_minus_e2 {
        for j in 0..d as usize {
            constant[2 * d as usize - 1 + j] = -digits[j].clone();
        }
    }
    AffineVectorMap::new(constant, linear)
}

/// Build all Section 5.1 edge terms for one odd-digit chain.
pub fn build_edge_terms(
    columns: &ShiftedColumns,
    d: u64,
    chain: &[DigitStep],
    search_u_minus_e2: bool,
) -> Result<Vec<AffineEdgeTerm>, String> {
    let l = chain.len();
    if l == 0 {
        return Ok(Vec::new());
    }
    let mut endpoints: Vec<BigInt> = Vec::with_capacity(l + 1);
    endpoints.push(BigInt::zero());
    for step in chain {
        endpoints.push(BigInt::from_biguint(num_bigint::Sign::Plus, step.endpoint.clone()));
    }
    let mut terms = Vec::with_capacity(l);
    let two = BigInt::from(2u8);
    let one = BigInt::from(1u8);
    let b_big = BigInt::from(columns.b);

    for nu in 0..l {
        let mut ordinary = Vec::new();
        // W((a_{nu+1}+a_nu) v + 2e)
        let mu_sum = &endpoints[nu] + &endpoints[nu + 1];
        let raw0 = build_raw_index_map(columns, d, &mu_sum, &two, search_u_minus_e2)?;
        ordinary.push(compensate_column_shifts(columns, &raw0)?);
        // W(a_h v + e)^2 for endpoints h not nu,nu+1.
        for h in 0..=l {
            if h == nu || h == nu + 1 { continue; }
            let raw = build_raw_index_map(columns, d, &endpoints[h], &one, search_u_minus_e2)?;
            let alpha = compensate_column_shifts(columns, &raw)?;
            ordinary.push(alpha.clone());
            ordinary.push(alpha);
        }
        let mut quotients = Vec::new();
        // C_{b B^h}(v) = C_b(B^h v) prod_{j<h} C_B(B^j v).
        let step = &chain[nu];
        let mu_h = b_big.pow(step.place);
        let raw_h = build_raw_index_map(columns, d, &mu_h, &BigInt::zero(), search_u_minus_e2)?;
        quotients.push((step.odd_digit, compensate_column_shifts(columns, &raw_h)?));
        for j in 0..step.place {
            let mu_j = b_big.pow(j);
            let raw_j = build_raw_index_map(columns, d, &mu_j, &BigInt::zero(), search_u_minus_e2)?;
            quotients.push((columns.b, compensate_column_shifts(columns, &raw_j)?));
        }
        terms.push(AffineEdgeTerm { ordinary, quotients });
    }
    Ok(terms)
}

/// Convenience: split the odd ECC2K-130 subgroup order into the chain and
/// build all edge terms using the real column family.
pub fn build_ecc2k130_real_edge_terms(
    columns: &ShiftedColumns,
    order: &BigInt,
    search_u_minus_e2: bool,
) -> Result<Vec<AffineEdgeTerm>, String> {
    let d = columns.d;
    let chain = split_odd_digit_chain(&order.magnitude(), columns.b);
    build_edge_terms(columns, d, &chain, search_u_minus_e2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cryptanalysis::ecc2k130_l12_real_columns::build_ecc2k130_real_columns;

    #[test]
    fn builds_real_ecc2k130_edge_terms_and_checks_index_identity() {
        let cols = build_ecc2k130_real_columns().unwrap();
        let order = num_bigint::BigUint::parse_bytes(
            b"680564733841876926932320129493409985129",
            10,
        )
        .unwrap();
        let order_int = BigInt::from_biguint(num_bigint::Sign::Plus, order.clone());
        let terms = build_ecc2k130_real_edge_terms(&cols, &order_int, true).unwrap();
        assert!(!terms.is_empty());
        // Pick an edge and digit sample; verify the compensated map realizes
        // the target index in the shifted-column matrix.
        let d = cols.d;
        let b = BigInt::from(cols.b);
        let sample_z: Vec<BigInt> = (0..d as usize)
            .map(|k| BigInt::from((k as i64) * 2 + 1))
            .collect();
        let term = &terms[0];
        let map = &term.ordinary[0];
        let alpha = map.eval(&sample_z).unwrap();
        let (a_img, b_img) = multiply_shifted_columns(&cols, &alpha).unwrap();
        // Recompute expected target from the formula: mu = a0+a1.
        let chain = split_odd_digit_chain(&order, cols.b);
        let mu = BigInt::from_biguint(num_bigint::Sign::Plus, chain[0].endpoint.clone());
        let i_val: BigInt = sample_z
            .iter()
            .enumerate()
            .fold(BigInt::zero(), |acc, (k, z)| {
                acc + z * b.pow(k as u32)
            });
        assert_eq!(a_img, &mu * i_val + BigInt::from(2u8));
        assert_eq!(b_img, -&mu);
    }

}
