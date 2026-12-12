//! Checked parameter accounting and toy controls for smaller-box prime-field IC.
//!
//! This module does not implement an ECDLP solver and does not prove the
//! asymptotic coverage or decomposition hypotheses.  It makes the proposed
//! balance explicit and supplies exact, reproducible finite controls.

use std::collections::HashMap;

/// A reduced nonnegative rational number.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ratio {
    pub numerator: u128,
    pub denominator: u128,
}

impl Ratio {
    pub fn new(numerator: u128, denominator: u128) -> Option<Self> {
        if denominator == 0 {
            return None;
        }
        let g = gcd(numerator, denominator);
        Some(Self {
            numerator: numerator / g,
            denominator: denominator / g,
        })
    }

    pub fn checked_add(self, other: Self) -> Option<Self> {
        let g = gcd(self.denominator, other.denominator);
        let left_factor = other.denominator / g;
        let right_factor = self.denominator / g;
        let numerator = self
            .numerator
            .checked_mul(left_factor)?
            .checked_add(other.numerator.checked_mul(right_factor)?)?;
        let denominator = self.denominator.checked_mul(left_factor)?;
        Self::new(numerator, denominator)
    }

    pub fn checked_mul(self, other: Self) -> Option<Self> {
        let g1 = gcd(self.numerator, other.denominator);
        let g2 = gcd(other.numerator, self.denominator);
        let numerator = (self.numerator / g1).checked_mul(other.numerator / g2)?;
        let denominator = (self.denominator / g2).checked_mul(other.denominator / g1)?;
        Self::new(numerator, denominator)
    }

    pub fn checked_le(self, other: Self) -> Option<bool> {
        Some(
            self.numerator.checked_mul(other.denominator)?
                <= other.numerator.checked_mul(self.denominator)?,
        )
    }

    pub fn ceil(self) -> u128 {
        self.numerator / self.denominator
            + u128::from(!self.numerator.is_multiple_of(self.denominator))
    }
}

const fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    if a == 0 { 1 } else { a }
}

pub fn checked_pow(mut base: u128, mut exponent: u32) -> Option<u128> {
    let mut result = 1u128;
    while exponent != 0 {
        if exponent & 1 == 1 {
            result = result.checked_mul(base)?;
        }
        exponent >>= 1;
        if exponent != 0 {
            base = base.checked_mul(base)?;
        }
    }
    Some(result)
}

/// Returns the least `r` such that `r^k >= n`, or `None` for `k = 0`.
/// The implementation never evaluates a power beyond the cutoff `n`.
pub fn checked_ceil_root(n: u128, k: u32) -> Option<u128> {
    if k == 0 {
        return None;
    }
    if n == 0 {
        return Some(0);
    }
    let mut lo = 0u128;
    let mut hi = n;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if power_reaches_cutoff(mid, k, n) {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    Some(lo)
}

fn power_reaches_cutoff(base: u128, exponent: u32, cutoff: u128) -> bool {
    if cutoff <= 1 {
        return base >= cutoff;
    }
    let mut value = 1u128;
    for _ in 0..exponent {
        match value.checked_mul(base) {
            Some(product) if product < cutoff => value = product,
            _ => return true,
        }
    }
    false
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IntervalError {
    FieldTooSmall,
    ZeroBound,
    BoundExceedsField,
    SquareSideConditionFails,
}

/// Checks the generic Lean side conditions for every integer `0 <= x < X`.
/// Since the left-hand side is monotone, this is `(X - 1)^2 <= p` for `X > 0`.
pub fn validate_strict_interval(p: u128, x_bound: u128) -> Result<(), IntervalError> {
    if p <= 1 {
        return Err(IntervalError::FieldTooSmall);
    }
    if x_bound == 0 {
        return Err(IntervalError::ZeroBound);
    }
    if x_bound > p {
        return Err(IntervalError::BoundExceedsField);
    }
    if checked_pow(x_bound - 1, 2).is_none_or(|square| square > p) {
        return Err(IntervalError::SquareSideConditionFails);
    }
    Ok(())
}

/// Checks the corresponding condition for the existing Rust enumeration
/// `1..=X`: every included positive integer has square at most `p`.
pub fn validate_inclusive_positive_interval(p: u128, x_bound: u128) -> Result<(), IntervalError> {
    if p <= 1 {
        return Err(IntervalError::FieldTooSmall);
    }
    if x_bound == 0 {
        return Err(IntervalError::ZeroBound);
    }
    if x_bound > p {
        return Err(IntervalError::BoundExceedsField);
    }
    if checked_pow(x_bound, 2).is_none_or(|square| square > p) {
        return Err(IntervalError::SquareSideConditionFails);
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CostExponents {
    /// Logarithm of factor-base size divided by `log p`.
    pub factor_base: Ratio,
    /// Exponent for relation generation when decomposition is `p^o(1)`.
    pub relation_generation: Ratio,
    /// Exponent for sparse linear algebra with `O(X^2)` work.
    pub linear_algebra: Ratio,
    pub total_time: Ratio,
    pub space: Ratio,
}

/// Candidate smaller-box balance at arity `m >= 2`.
pub fn smaller_box_balance(m: u32) -> Option<CostExponents> {
    if m < 2 {
        return None;
    }
    let denominator = m.checked_add(1)?;
    let factor_base = Ratio::new(1, u128::from(denominator))?;
    let total_time = Ratio::new(2, u128::from(denominator))?;
    Some(CostExponents {
        factor_base,
        relation_generation: total_time,
        linear_algebra: total_time,
        total_time,
        space: factor_base,
    })
}

/// Published fixed-arity comparison: arity `r` has `X = p^(1/r)` and
/// total expected time `p^(2/r + o(1))`, under its own prerequisites.
pub fn fixed_arity_balance(r: u32) -> Option<CostExponents> {
    if r < 2 {
        return None;
    }
    let factor_base = Ratio::new(1, u128::from(r))?;
    let total_time = Ratio::new(2, u128::from(r))?;
    Some(CostExponents {
        factor_base,
        relation_generation: total_time,
        linear_algebra: total_time,
        total_time,
        space: factor_base,
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BalancedParameters {
    pub p: u128,
    pub arity: u32,
    pub x_bound: u128,
    pub exponents: CostExponents,
}

/// Selects `X = ceil(p^(1/(m+1)))` and checks the strict interval conditions.
/// Primality is deliberately not inferred from this arithmetic helper.
pub fn select_balanced_parameters(p: u128, m: u32) -> Result<BalancedParameters, IntervalError> {
    if p <= 1 {
        return Err(IntervalError::FieldTooSmall);
    }
    let exponents = smaller_box_balance(m).ok_or(IntervalError::ZeroBound)?;
    let root_degree = m.checked_add(1).ok_or(IntervalError::ZeroBound)?;
    let x_bound = checked_ceil_root(p, root_degree).ok_or(IntervalError::ZeroBound)?;
    validate_strict_interval(p, x_bound)?;
    Ok(BalancedParameters {
        p,
        arity: m,
        x_bound,
        exponents,
    })
}

/// Exact value of
/// `Theta_m X^m + 2 * 4^m * D'_{2m} * X^(2m) / (p - 1)`,
/// where `Theta_m = (2m - 1)!! * 4^m`.
pub fn averaged_energy_upper_bound(p: u128, x_bound: u128, m: u32, d_prime: u128) -> Option<Ratio> {
    if p <= 1 || m == 0 {
        return None;
    }
    let four_to_m = checked_pow(4, m)?;
    let theta =
        checked_double_factorial(m.checked_mul(2)?.checked_sub(1)?)?.checked_mul(four_to_m)?;
    let diagonal = Ratio::new(theta.checked_mul(checked_pow(x_bound, m)?)?, 1)?;
    let cross_numerator = 2u128
        .checked_mul(four_to_m)?
        .checked_mul(d_prime)?
        .checked_mul(checked_pow(x_bound, m.checked_mul(2)?)?)?;
    let cross = Ratio::new(cross_numerator, p - 1)?;
    diagonal.checked_add(cross)
}

fn checked_double_factorial(mut n: u32) -> Option<u128> {
    if n.is_multiple_of(2) {
        return None;
    }
    let mut result = 1u128;
    while n > 1 {
        result = result.checked_mul(u128::from(n))?;
        n -= 2;
    }
    Some(result)
}

/// Cauchy--Schwarz lower bound on the number of distinct `m`-fold sums:
/// `|F|^(2m) / E_m(F)`. Empty factor bases return `None` explicitly.
pub fn cauchy_support_lower_bound(factor_base_size: u128, energy: u128, m: u32) -> Option<Ratio> {
    if factor_base_size == 0 || energy == 0 {
        return None;
    }
    Ratio::new(checked_pow(factor_base_size, m.checked_mul(2)?)?, energy)
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ToyAffine {
    pub x: u64,
    pub y: u64,
}

type ToyPoint = Option<ToyAffine>;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ToyDilationRow {
    pub dilation: u64,
    pub factor_base_size: usize,
    pub energy: u128,
    pub sum_support: usize,
    pub support_fraction: Ratio,
    pub cauchy_lower_bound: Option<Ratio>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ToyEnergyReport {
    pub p: u64,
    pub a: i64,
    pub b: i64,
    pub x_bound: u64,
    pub arity: u32,
    pub group_order: u64,
    pub rows: Vec<ToyDilationRow>,
    pub average_energy: Ratio,
    pub upper_bound: Ratio,
    pub upper_bound_holds: bool,
}

/// Exhaustively checks every nonzero dilation on a small prime-field curve.
/// The factor base contains both `y` signs for integer abscissae `1..=X`.
/// `d_prime` is an explicit input, not a fitted or inferred constant.
///
/// This finite computation is a sanity control only; it does not discharge
/// the asymptotic averaged-energy hypothesis.
pub fn toy_averaged_energy(
    p: u64,
    a: i64,
    b: i64,
    x_bound: u64,
    m: u32,
    d_prime: u128,
) -> Result<ToyEnergyReport, String> {
    if p <= 3 || p > 257 || !is_prime_u64(p) {
        return Err("toy control requires an odd prime p with 5 <= p <= 257".into());
    }
    if x_bound == 0 || x_bound >= p {
        return Err("require 1 <= X < p so integer abscissae are distinct".into());
    }
    if m == 0 || m > 4 {
        return Err("toy control supports summand counts 1..=4".into());
    }
    let a_mod = signed_mod(a, p);
    let b_mod = signed_mod(b, p);
    let a_cubed = mul_mod(mul_mod(a_mod, a_mod, p), a_mod, p);
    let discriminant = add_mod(
        mul_mod(4, a_cubed, p),
        mul_mod(27, mul_mod(b_mod, b_mod, p), p),
        p,
    );
    if discriminant == 0 {
        return Err("singular toy curve".into());
    }
    let group_order = toy_group_order(p, a_mod, b_mod)?;
    let upper_bound = averaged_energy_upper_bound(u128::from(p), u128::from(x_bound), m, d_prime)
        .ok_or("energy-bound arithmetic overflow")?;
    let mut rows = Vec::with_capacity((p - 1) as usize);
    let mut energy_sum = 0u128;
    for dilation in 1..p {
        let row = toy_dilation_row(p, a_mod, b_mod, dilation, x_bound, m, group_order)?;
        energy_sum = energy_sum
            .checked_add(row.energy)
            .ok_or("total energy overflow")?;
        rows.push(row);
    }
    let average_energy = Ratio::new(energy_sum, u128::from(p - 1)).ok_or("invalid average")?;
    let upper_bound_holds = average_energy
        .checked_le(upper_bound)
        .ok_or("energy comparison overflow")?;
    Ok(ToyEnergyReport {
        p,
        a,
        b,
        x_bound,
        arity: m,
        group_order,
        rows,
        average_energy,
        upper_bound,
        upper_bound_holds,
    })
}

fn toy_dilation_row(
    p: u64,
    a: u64,
    b: u64,
    dilation: u64,
    x_bound: u64,
    m: u32,
    group_order: u64,
) -> Result<ToyDilationRow, String> {
    let u2 = mul_mod(dilation, dilation, p);
    let u4 = mul_mod(u2, u2, p);
    let u6 = mul_mod(u4, u2, p);
    let dilated_a = mul_mod(u4, a, p);
    let dilated_b = mul_mod(u6, b, p);
    let mut factor_base = Vec::new();
    for x in 1..=x_bound {
        let rhs = add_mod(
            add_mod(mul_mod(mul_mod(x, x, p), x, p), mul_mod(dilated_a, x, p), p),
            dilated_b,
            p,
        );
        for y in 0..p {
            if mul_mod(y, y, p) == rhs {
                factor_base.push(ToyAffine { x, y });
            }
        }
    }
    if factor_base.is_empty() {
        return Ok(ToyDilationRow {
            dilation,
            factor_base_size: 0,
            energy: 0,
            sum_support: 0,
            support_fraction: Ratio::new(0, 1).ok_or("invalid zero ratio")?,
            cauchy_lower_bound: None,
        });
    }
    let mut counts = HashMap::<ToyPoint, u128>::new();
    counts.insert(None, 1);
    for _ in 0..m {
        let mut next = HashMap::<ToyPoint, u128>::new();
        for (partial, count) in &counts {
            for point in &factor_base {
                let sum = toy_add(*partial, Some(*point), dilated_a, p)?;
                let entry = next.entry(sum).or_insert(0);
                *entry = entry.checked_add(*count).ok_or("sum-count overflow")?;
            }
        }
        counts = next;
    }
    let mut energy = 0u128;
    for count in counts.values() {
        energy = energy
            .checked_add(count.checked_mul(*count).ok_or("energy overflow")?)
            .ok_or("energy overflow")?;
    }
    let factor_base_size = factor_base.len();
    let sum_support = counts.len();
    let cauchy_lower_bound = cauchy_support_lower_bound(factor_base_size as u128, energy, m);
    if let Some(bound) = cauchy_lower_bound
        && bound.ceil() as usize > sum_support
    {
        return Err("internal Cauchy--Schwarz control failed".into());
    }
    Ok(ToyDilationRow {
        dilation,
        factor_base_size,
        energy,
        sum_support,
        support_fraction: Ratio::new(sum_support as u128, u128::from(group_order))
            .ok_or("invalid support fraction")?,
        cauchy_lower_bound,
    })
}

fn toy_group_order(p: u64, a: u64, b: u64) -> Result<u64, String> {
    let mut order = 1u64;
    for x in 0..p {
        let rhs = add_mod(
            add_mod(mul_mod(mul_mod(x, x, p), x, p), mul_mod(a, x, p), p),
            b,
            p,
        );
        let roots = (0..p).filter(|&y| mul_mod(y, y, p) == rhs).count() as u64;
        order = order.checked_add(roots).ok_or("group-order overflow")?;
    }
    Ok(order)
}

fn toy_add(left: ToyPoint, right: ToyPoint, a: u64, p: u64) -> Result<ToyPoint, String> {
    let (Some(p1), Some(p2)) = (left, right) else {
        return Ok(left.or(right));
    };
    if p1.x == p2.x && add_mod(p1.y, p2.y, p) == 0 {
        return Ok(None);
    }
    let slope = if p1 == p2 {
        if p1.y == 0 {
            return Ok(None);
        }
        let numerator = add_mod(mul_mod(3, mul_mod(p1.x, p1.x, p), p), a, p);
        let denominator = mul_mod(2, p1.y, p);
        mul_mod(numerator, inverse_prime(denominator, p)?, p)
    } else {
        let numerator = sub_mod(p2.y, p1.y, p);
        let denominator = sub_mod(p2.x, p1.x, p);
        mul_mod(numerator, inverse_prime(denominator, p)?, p)
    };
    let x3 = sub_mod(sub_mod(mul_mod(slope, slope, p), p1.x, p), p2.x, p);
    let y3 = sub_mod(mul_mod(slope, sub_mod(p1.x, x3, p), p), p1.y, p);
    Ok(Some(ToyAffine { x: x3, y: y3 }))
}

fn inverse_prime(value: u64, p: u64) -> Result<u64, String> {
    if value.is_multiple_of(p) {
        return Err("division by zero in toy group arithmetic".into());
    }
    let mut result = 1u64;
    let mut base = value;
    let mut exponent = p - 2;
    while exponent != 0 {
        if exponent & 1 == 1 {
            result = mul_mod(result, base, p);
        }
        exponent >>= 1;
        if exponent != 0 {
            base = mul_mod(base, base, p);
        }
    }
    Ok(result)
}

fn signed_mod(value: i64, p: u64) -> u64 {
    let modulus = i128::from(p);
    (i128::from(value).rem_euclid(modulus)) as u64
}

const fn add_mod(a: u64, b: u64, p: u64) -> u64 {
    (((a as u128) + (b as u128)) % (p as u128)) as u64
}

const fn sub_mod(a: u64, b: u64, p: u64) -> u64 {
    (((a as u128) + (p as u128) - (b as u128)) % (p as u128)) as u64
}

const fn mul_mod(a: u64, b: u64, p: u64) -> u64 {
    (((a as u128) * (b as u128)) % (p as u128)) as u64
}

fn is_prime_u64(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    if n.is_multiple_of(2) {
        return n == 2;
    }
    let mut divisor = 3u64;
    while u128::from(divisor) * u128::from(divisor) <= u128::from(n) {
        if n.is_multiple_of(divisor) {
            return false;
        }
        divisor += 2;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ratio(numerator: u128, denominator: u128) -> Ratio {
        Ratio::new(numerator, denominator).unwrap()
    }

    #[test]
    fn integer_ceiling_roots_include_boundaries_and_overflow_cutoffs() {
        assert_eq!(checked_ceil_root(0, 7), Some(0));
        assert_eq!(checked_ceil_root(1, 7), Some(1));
        assert_eq!(checked_ceil_root(64, 3), Some(4));
        assert_eq!(checked_ceil_root(65, 3), Some(5));
        assert_eq!(checked_ceil_root(1_000_003, 6), Some(11));
        assert_eq!(checked_ceil_root(u128::MAX, 1), Some(u128::MAX));
        assert_eq!(checked_ceil_root(u128::MAX, 2), Some(1u128 << 64));
        assert_eq!(checked_ceil_root(123, 0), None);
    }

    #[test]
    fn strict_and_inclusive_intervals_are_not_conflated() {
        assert_eq!(validate_strict_interval(101, 11), Ok(()));
        assert_eq!(
            validate_strict_interval(101, 12),
            Err(IntervalError::SquareSideConditionFails)
        );
        assert_eq!(validate_inclusive_positive_interval(101, 10), Ok(()));
        assert_eq!(
            validate_inclusive_positive_interval(101, 11),
            Err(IntervalError::SquareSideConditionFails)
        );
        assert_eq!(
            validate_strict_interval(101, 0),
            Err(IntervalError::ZeroBound)
        );
        assert_eq!(
            validate_strict_interval(101, 102),
            Err(IntervalError::BoundExceedsField)
        );
    }

    #[test]
    fn five_summand_candidate_reproduces_six_summand_cube_root_exponent() {
        let candidate = smaller_box_balance(5).unwrap();
        let original = fixed_arity_balance(6).unwrap();
        assert_eq!(candidate.factor_base, ratio(1, 6));
        assert_eq!(candidate.relation_generation, ratio(1, 3));
        assert_eq!(candidate.linear_algebra, ratio(1, 3));
        assert_eq!(candidate.total_time, ratio(1, 3));
        assert_eq!(candidate.space, ratio(1, 6));
        assert_eq!(candidate.total_time, original.total_time);
        assert_eq!(candidate.space, original.space);
        assert_ne!(
            smaller_box_balance(6).unwrap().total_time,
            original.total_time
        );
    }

    #[test]
    fn balanced_parameter_selection_checks_integer_side_conditions() {
        let selected = select_balanced_parameters(1_000_003, 5).unwrap();
        assert_eq!(selected.x_bound, 11);
        assert_eq!(selected.exponents.total_time, ratio(1, 3));
        assert!(select_balanced_parameters(1, 5).is_err());
        assert!(select_balanced_parameters(101, 1).is_err());
    }

    #[test]
    fn exact_energy_bound_matches_hand_computed_rational() {
        // Theta_5 = 9!! * 4^5 = 967680.  At p=101, X=2, D'=1:
        // diagonal = 30965760 and cross = 2097152/100.
        assert_eq!(
            averaged_energy_upper_bound(101, 2, 5, 1),
            Some(ratio(774_668_288, 25))
        );
        assert_eq!(averaged_energy_upper_bound(1, 2, 5, 1), None);
        assert_eq!(averaged_energy_upper_bound(101, 2, 0, 1), None);
        assert_eq!(averaged_energy_upper_bound(101, 2, 5, u128::MAX), None);
    }

    #[test]
    fn pair_sum_histogram_matches_direct_enumeration() {
        let p = 5;
        let a = 1;
        let b = 1;
        let mut factor_base = Vec::new();
        let mut all_points = vec![None];
        for x in 0..p {
            let rhs = add_mod(
                add_mod(mul_mod(mul_mod(x, x, p), x, p), mul_mod(a, x, p), p),
                b,
                p,
            );
            for y in 0..p {
                if mul_mod(y, y, p) == rhs {
                    let point = ToyAffine { x, y };
                    all_points.push(Some(point));
                    if x != 0 {
                        factor_base.push(point);
                    }
                }
            }
        }
        for target in all_points {
            let mut count = 0u128;
            for left in &factor_base {
                for right in &factor_base {
                    if toy_add(Some(*left), Some(*right), a, p).unwrap() == target {
                        count += 1;
                    }
                }
            }
            let expected = match target {
                None => 6,
                Some(ToyAffine { x: 0, .. }) => 5,
                Some(ToyAffine { x: 2 | 3, .. }) => 3,
                Some(ToyAffine { x: 4, .. }) => 4,
                _ => unreachable!(),
            };
            assert_eq!(count, expected);
        }
    }

    #[test]
    fn positive_x_toy_factor_base_has_exact_second_moment_and_coverage() {
        // E: y^2 = x^3 + x + 1 over F_5 has nine points.  At X=4 the
        // positive-x factor base omits (0,1), (0,4) and infinity, leaving
        // six points.  Pair-sum counts are 6 at infinity, 5 at each x=0
        // point, 3 at each x=2 or x=3 point, and 4 at each x=4 point.
        // Thus E_2 = 36 + 2*25 + 4*9 + 2*16 = 154.
        let report = toy_averaged_energy(5, 1, 1, 4, 2, 0).unwrap();
        assert_eq!(report.group_order, 9);
        assert_eq!(report.rows.len(), 4);
        assert_eq!(report.average_energy, ratio(154, 1));
        assert_eq!(report.upper_bound, ratio(768, 1));
        assert!(report.upper_bound_holds);
        for row in report.rows {
            assert_eq!(row.factor_base_size, 6);
            assert_eq!(row.energy, 154);
            assert_eq!(row.sum_support, 9);
            assert_eq!(row.support_fraction, ratio(1, 1));
            assert_eq!(row.cauchy_lower_bound, Some(ratio(648, 77)));
            assert_eq!(row.cauchy_lower_bound.unwrap().ceil(), 9);
        }
    }

    #[test]
    fn empty_toy_factor_base_is_retained_as_a_negative_control() {
        // At dilation 1 and X=1, x^3+x+1 = 3 is a nonresidue modulo 5.
        let report = toy_averaged_energy(5, 1, 1, 1, 2, 0).unwrap();
        let first = &report.rows[0];
        assert_eq!(first.factor_base_size, 0);
        assert_eq!(first.energy, 0);
        assert_eq!(first.sum_support, 0);
        assert_eq!(first.support_fraction, ratio(0, 1));
        assert_eq!(first.cauchy_lower_bound, None);
    }

    #[test]
    fn toy_controls_reject_invalid_inputs_without_inventing_results() {
        assert!(toy_averaged_energy(1, 1, 1, 1, 2, 0).is_err());
        assert!(toy_averaged_energy(15, 1, 1, 1, 2, 0).is_err());
        assert!(toy_averaged_energy(5, 0, 0, 1, 2, 0).is_err());
        assert!(toy_averaged_energy(5, 1, 1, 0, 2, 0).is_err());
        assert!(toy_averaged_energy(5, 1, 1, 1, 0, 0).is_err());
        assert!(toy_averaged_energy(5, 1, 1, 1, 5, 0).is_err());
    }

    #[test]
    fn rational_arithmetic_reduces_and_propagates_overflow() {
        assert_eq!(ratio(6, 9), ratio(2, 3));
        assert_eq!(ratio(1, 6).checked_add(ratio(1, 6)), Some(ratio(1, 3)));
        assert_eq!(ratio(2, 3).checked_mul(ratio(9, 4)), Some(ratio(3, 2)));
        assert_eq!(ratio(3, 2).ceil(), 2);
        assert_eq!(Ratio::new(1, 0), None);
        assert_eq!(
            Ratio::new(u128::MAX, 1).unwrap().checked_add(ratio(1, 1)),
            None
        );
    }
}
