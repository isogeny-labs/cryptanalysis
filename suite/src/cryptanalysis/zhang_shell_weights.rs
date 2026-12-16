//! Exact Weil/shell-weight construction and denominator census (Lemma 6.1).
//!
//! For even `A>=2`, `B=A^2+1`, and `H=floor(h*(4B)^2/12)`, enumerate the
//! one-coordinate polynomials `V_b` with coefficient `X^R` counted by pairs
//! `v+A*w=b (mod B)` and `R=v^2+w^2`. Products over a residue label give the
//! representation counts `a_j(z)`. Exact Gaussian elimination then finds the
//! rational weights satisfying `sum_j c_j*a_j(z)=1` for every label.
//!
//! This is a finite exact construction, not a performance measurement or the
//! analytic sphere evaluator. Its denominator is one component of `D*`.

use num_bigint::{BigInt, BigUint};
use num_rational::BigRational;
use num_traits::{One, Zero};

/// Exact shell weights and the positive common denominator of one level.
#[derive(Clone, Debug)]
pub struct ShellWeightSystem {
    pub a: u64,
    pub h: usize,
    pub b: u64,
    pub h_max: usize,
    pub weights: Vec<BigRational>,
    pub common_denominator: BigUint,
    pub representation_counts: Vec<Vec<BigInt>>,
    pub pivot_columns: Vec<usize>,
}

fn q(value: impl Into<BigInt>) -> BigRational {
    BigRational::from_integer(value.into())
}

fn ceil_sqrt_u64(n: u64) -> u64 {
    let mut x = 0u64;
    while (x + 1).saturating_mul(x + 1) <= n {
        x += 1;
    }
    x
}

/// `V_b=sum_{v+A*w=b mod B} X^(v^2+w^2)` through degree `h_max`.
pub fn one_coordinate_polynomial(a: u64, residue: u64, h_max: usize) -> Vec<BigInt> {
    let b = a * a + 1;
    let bound = ceil_sqrt_u64(h_max as u64) as i64;
    let mut poly = vec![BigInt::zero(); h_max + 1];
    for v in -bound..=bound {
        for w in -bound..=bound {
            if (v + a as i64 * w).rem_euclid(b as i64) as u64 != residue {
                continue;
            }
            let degree = (v * v + w * w) as usize;
            if degree > h_max {
                continue;
            }
            poly[degree] += 1;
        }
    }
    poly
}

fn multiply_truncated(left: &[BigInt], right: &[BigInt]) -> Vec<BigInt> {
    let mut out = vec![BigInt::zero(); left.len()];
    for (i, left_value) in left.iter().enumerate() {
        if left_value.is_zero() {
            continue;
        }
        for (j, right_value) in right.iter().enumerate().take(left.len() - i) {
            if right_value.is_zero() {
                continue;
            }
            out[i + j] += left_value * right_value;
        }
    }
    out
}

fn labels(b: u64, h: usize) -> Vec<Vec<u64>> {
    if h == 0 {
        return vec![Vec::new()];
    }
    let mut out = Vec::new();
    for prefix in labels(b, h - 1) {
        for residue in 0..b {
            let mut label = prefix.clone();
            label.push(residue);
            out.push(label);
        }
    }
    out
}

/// Construct the exact shell-weight system for a small `(A,h)` panel.
pub fn shell_weight_system(a: u64, h: usize) -> ShellWeightSystem {
    assert!(
        a >= 2 && a.is_multiple_of(2) && h >= 1,
        "A must be even >=2 and h>=1"
    );
    let b = a * a + 1;
    let n0 = 4 * b;
    let h_max = (h as u128 * n0 as u128 * n0 as u128 / 12) as usize;
    let one_coordinate: Vec<Vec<BigInt>> = (0..b)
        .map(|residue| one_coordinate_polynomial(a, residue, h_max))
        .collect();

    let mut matrix = Vec::new();
    let mut representation_counts = Vec::new();
    for label in labels(b, h) {
        let mut product = vec![BigInt::one()];
        product.resize(h_max + 1, BigInt::zero());
        product[0] = BigInt::one();
        for &residue in &label {
            product = multiply_truncated(&product, &one_coordinate[residue as usize]);
        }
        representation_counts.push(product.clone());
        let mut row: Vec<BigRational> = product.iter().map(|v| q(v.clone())).collect();
        row.push(BigRational::one());
        matrix.push(row);
    }

    // Reduced rational row echelon form with a deterministic pivot order.
    let rows = matrix.len();
    let columns = h_max + 1;
    let mut pivot_columns = Vec::new();
    let mut rank = 0usize;
    for column in 0..columns {
        let Some(pivot) = (rank..rows).find(|&r| !matrix[r][column].is_zero()) else {
            continue;
        };
        matrix.swap(rank, pivot);
        let pivot_value = matrix[rank][column].clone();
        for value in &mut matrix[rank] {
            *value /= &pivot_value;
        }
        let pivot_row = matrix[rank].clone();
        for r in 0..rows {
            if r == rank || matrix[r][column].is_zero() {
                continue;
            }
            let factor = matrix[r][column].clone();
            for c in column..=columns {
                matrix[r][c] -= &factor * &pivot_row[c];
            }
        }
        pivot_columns.push(column);
        rank += 1;
        if rank == rows {
            break;
        }
    }
    assert!(rank > 0, "shell representation system must have a solution");

    let mut weights = vec![BigRational::zero(); columns];
    let mut denominator = BigUint::one();
    for (row, &column) in pivot_columns.iter().enumerate() {
        let weight = matrix[row][columns].clone();
        let denom = weight
            .denom()
            .to_biguint()
            .expect("rational denominators are positive");
        denominator = num_integer::Integer::lcm(&denominator, &denom);
        weights[column] = weight;
    }
    ShellWeightSystem {
        a,
        h,
        b,
        h_max,
        weights,
        common_denominator: denominator,
        representation_counts,
        pivot_columns,
    }
}

impl ShellWeightSystem {
    /// `e=v_2(D_w)` and the lifted modulus `M_0=2^(e+1)`.
    pub fn denominator_census(&self) -> (u64, BigUint) {
        let e = self.common_denominator.trailing_zeros().unwrap_or(0);
        (e, BigUint::one() << (e + 1))
    }

    /// Verify every label's weighted representation sum is exactly one.
    pub fn verify(&self) -> bool {
        self.verify_with(&self.weights)
    }

    /// Verify an arbitrary weight vector against the same representation rows.
    pub fn verify_with(&self, weights: &[BigRational]) -> bool {
        self.representation_counts.iter().all(|counts| {
            let mut sum = BigRational::zero();
            for (count, weight) in counts.iter().zip(weights) {
                if !count.is_zero() && !weight.is_zero() {
                    sum += weight * q(count.clone());
                }
            }
            sum == BigRational::one()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worked_a2_h2_weights_and_denominator() {
        let system = shell_weight_system(2, 2);
        assert_eq!(system.b, 5);
        assert_eq!(system.h_max, 66);
        assert!(system.verify());
        assert_eq!(system.common_denominator, BigUint::one());
        // The published sparse solution is valid, but not unique. The solver
        // finds the integral solution c0=c2=1, hence a smaller denominator.
        let mut published = vec![BigRational::zero(); system.weights.len()];
        published[0] = BigRational::one();
        published[2] = q(-15);
        published[66] = BigRational::new(BigInt::one(), BigInt::from(3));
        assert!(system.verify_with(&published));
        assert!(system.verify_with(&{
            let mut integral = vec![BigRational::zero(); system.weights.len()];
            integral[0] = BigRational::one();
            integral[2] = BigRational::one();
            integral
        }));
        let zero = &system.representation_counts[0];
        assert_eq!(zero[0], BigInt::one());
        assert!(zero[2].is_zero() && zero[66].is_zero());
        for counts in &system.representation_counts[1..] {
            assert!(counts[0].is_zero());
            assert_eq!(counts[2], BigInt::one());
            assert_eq!(counts[66], BigInt::from(48u8));
        }
        assert_eq!(system.denominator_census(), (0, BigUint::from(2u8)));
    }

    #[test]
    fn small_panel_verifies_and_records_denominators() {
        for h in 1..=2 {
            let system = shell_weight_system(2, h);
            assert!(system.verify());
            let (e, m0) = system.denominator_census();
            assert!(!system.common_denominator.is_zero());
            assert_eq!(m0, BigUint::one() << (e + 1));
        }
    }
}
