use crate::{Error, Result};
use std::collections::BTreeMap;

mod factored;
mod gaps;
mod horner;
mod packing;
mod selector;

pub use gaps::LongBatchPolicy;
pub use horner::HornerPolynomial;
pub use packing::MixedRadix;
pub use selector::EvaluationMethod;

fn multiply_mod(a: i128, b: i128, modulus: i128) -> i128 {
    multiply_reduced(a.rem_euclid(modulus), b.rem_euclid(modulus), modulus)
}

fn multiply_reduced(a: i128, b: i128, modulus: i128) -> i128 {
    let modulus = modulus as u128;
    let mut a = a as u128;
    let mut b = b as u128;
    if let Some(product) = a.checked_mul(b) {
        return (product % modulus) as i128;
    }
    let mut result = 0;
    while b != 0 {
        if b & 1 != 0 {
            result = (result + a) % modulus;
        }
        a = (a + a) % modulus;
        b >>= 1;
    }
    result as i128
}

fn add_mod(a: i128, b: i128, modulus: i128) -> i128 {
    ((a as u128 + b as u128) % modulus as u128) as i128
}

fn power_mod(mut x: i128, mut exponent: u32, modulus: i128) -> i128 {
    let mut result = 1;
    while exponent != 0 {
        if exponent & 1 != 0 {
            result = multiply_mod(result, x, modulus);
        }
        exponent >>= 1;
        x = multiply_mod(x, x, modulus);
    }
    result
}

fn inverse(x: i128, modulus: i128) -> Result<i128> {
    let (mut a, mut b) = (modulus, x.rem_euclid(modulus));
    let (mut u, mut v) = (0, 1);
    while b != 0 {
        let q = a / b;
        (a, b) = (b, a % b);
        (u, v) = (v, (u - multiply_mod(q, v, modulus)).rem_euclid(modulus));
    }
    if a != 1 {
        return Err(Error::InvalidModulus);
    }
    Ok(u)
}

/// CRT over pairwise coprime positive moduli. The product must fit in i128.
#[derive(PartialEq, Eq)]
pub struct Crt {
    moduli: Vec<i128>,
    weights: Vec<i128>,
    modulus: i128,
}

impl Crt {
    pub fn new(moduli: &[i128]) -> Result<Self> {
        if moduli.is_empty() || moduli.iter().any(|&m| m <= 1) {
            return Err(Error::InvalidModulus);
        }
        let modulus = moduli
            .iter()
            .try_fold(1i128, |acc, &m| acc.checked_mul(m).ok_or(Error::Overflow))?;
        let mut weights = Vec::with_capacity(moduli.len());
        for &m in moduli {
            let cofactor = modulus / m;
            weights.push(cofactor * inverse(cofactor, m)?);
        }
        Ok(Self {
            moduli: moduli.to_vec(),
            weights,
            modulus,
        })
    }

    pub fn modulus(&self) -> i128 {
        self.modulus
    }

    pub fn moduli(&self) -> &[i128] {
        &self.moduli
    }

    pub fn combine(&self, residues: &[i128]) -> Result<i128> {
        if residues.len() != self.moduli.len() {
            return Err(Error::Dimension);
        }
        Ok(residues.iter().zip(&self.weights).fold(0, |acc, (&r, &w)| {
            add_mod(acc, multiply_mod(r, w, self.modulus), self.modulus)
        }))
    }

    /// Recover a signed integer known to lie in [-bound, bound].
    pub fn signed(&self, residues: &[i128], bound: i128) -> Result<i128> {
        if bound < 0 || bound > (self.modulus - 1) / 2 {
            return Err(Error::InvalidBound);
        }
        let value = self.combine(residues)?;
        if value <= bound {
            Ok(value)
        } else if value >= self.modulus - bound {
            Ok(value - self.modulus)
        } else {
            Err(Error::OutOfRange)
        }
    }
}

fn radix(bound: i128) -> Result<i128> {
    if bound < 0 {
        return Err(Error::InvalidBound);
    }
    let width = bound
        .checked_mul(2)
        .and_then(|v| v.checked_add(1))
        .ok_or(Error::Overflow)?;
    Ok(width.max(2))
}

pub fn pack_signed(values: &[i128], bound: i128) -> Result<i128> {
    let radix = radix(bound)?;
    values.iter().rev().try_fold(0i128, |word, &value| {
        if !(-bound..=bound).contains(&value) {
            return Err(Error::OutOfRange);
        }
        word.checked_mul(radix)
            .and_then(|word| word.checked_add(value + bound))
            .ok_or(Error::Overflow)
    })
}

pub fn unpack_signed(mut word: i128, count: usize, bound: i128) -> Result<Vec<i128>> {
    let radix = radix(bound)?;
    if word < 0 {
        return Err(Error::OutOfRange);
    }
    let mut values = Vec::with_capacity(count);
    for _ in 0..count {
        let digit = word % radix;
        if digit - bound > bound {
            return Err(Error::OutOfRange);
        }
        values.push(digit - bound);
        word /= radix;
    }
    if word != 0 {
        return Err(Error::OutOfRange);
    }
    Ok(values)
}

/// Verify the CRT modulus covers every possible packed digit vector.
pub fn check_packed_range(crt: &Crt, count: u32, bound: i128) -> Result<()> {
    let radix = radix(bound)?;
    let width = radix.checked_pow(count).ok_or(Error::Overflow)?;
    if crt.modulus < width {
        return Err(Error::InvalidBound);
    }
    Ok(())
}

pub type Term = (Vec<u32>, i128);

/// Sparse multivariate integer polynomial, with repeated terms combined.
pub struct Polynomial {
    dimension: usize,
    terms: Vec<Term>,
}

impl Polynomial {
    pub fn new(dimension: usize, terms: Vec<Term>) -> Result<Self> {
        let mut merged = BTreeMap::new();
        for (exponents, coefficient) in terms {
            if exponents.len() != dimension {
                return Err(Error::Dimension);
            }
            let entry = merged.entry(exponents).or_insert(0i128);
            *entry = entry.checked_add(coefficient).ok_or(Error::Overflow)?;
        }
        Ok(Self {
            dimension,
            terms: merged.into_iter().filter(|(_, c)| *c != 0).collect(),
        })
    }

    pub fn evaluate(&self, point: &[i128]) -> Result<i128> {
        if point.len() != self.dimension {
            return Err(Error::Dimension);
        }
        evaluate_terms(&self.terms, point, false)
    }

    /// Prepare a gap-aware Horner plan for repeated exact evaluations.
    pub fn compile_horner(&self) -> HornerPolynomial {
        HornerPolynomial::new(self)
    }

    pub fn bound(&self, radii: &[i128]) -> Result<i128> {
        if radii.len() != self.dimension {
            return Err(Error::Dimension);
        }
        if radii.iter().any(|&r| r < 0) {
            return Err(Error::InvalidBound);
        }
        evaluate_terms(&self.terms, radii, true)
    }
}

fn evaluate_terms(terms: &[Term], point: &[i128], use_absolute: bool) -> Result<i128> {
    terms
        .iter()
        .try_fold(0i128, |acc, (exponents, coefficient)| {
            let mut term = if use_absolute {
                coefficient.checked_abs().ok_or(Error::Overflow)?
            } else {
                *coefficient
            };
            for (&x, &degree) in point.iter().zip(exponents) {
                let power = x.checked_pow(degree).ok_or(Error::Overflow)?;
                term = term.checked_mul(power).ok_or(Error::Overflow)?;
            }
            acc.checked_add(term).ok_or(Error::Overflow)
        })
}

fn binomial(n: u32, k: u32) -> Result<i128> {
    let k = k.min(n - k);
    (1..=k).try_fold(1i128, |value, i| {
        let numerator = value
            .checked_mul(i128::from(n - k + i))
            .ok_or(Error::Overflow)?;
        Ok(numerator / i128::from(i))
    })
}

fn for_orders(
    degrees: &[u32],
    remaining: u32,
    prefix: &mut Vec<u32>,
    visit: &mut impl FnMut(&[u32]) -> Result<()>,
) -> Result<()> {
    if let Some((&first, rest)) = degrees.split_first() {
        for alpha in 0..=first.min(remaining) {
            prefix.push(alpha);
            for_orders(rest, remaining - alpha, prefix, visit)?;
            prefix.pop();
        }
    } else {
        visit(prefix)?;
    }
    Ok(())
}

fn evaluate_mod(terms: &[Term], point: &[i128], modulus: i128) -> i128 {
    terms.iter().fold(0, |acc, (exponents, coefficient)| {
        let mut term = coefficient.rem_euclid(modulus);
        for (&x, &degree) in point.iter().zip(exponents) {
            term = multiply_mod(term, power_mod(x, degree, modulus), modulus);
        }
        add_mod(acc, term, modulus)
    })
}

type TableData = (Vec<Vec<u32>>, Vec<Vec<i128>>);

fn scalar_tables(
    polynomial: &Polynomial,
    bases: &[usize],
    sizes: &[usize],
    moduli: &[i128],
    precision: u32,
) -> Result<TableData> {
    let mut derivatives: BTreeMap<Vec<u32>, Vec<Term>> = BTreeMap::new();
    for (exponents, coefficient) in &polynomial.terms {
        for_orders(exponents, precision - 1, &mut Vec::new(), &mut |alpha| {
            let mut factor = *coefficient;
            let mut reduced = Vec::with_capacity(exponents.len());
            for (&degree, &order) in exponents.iter().zip(alpha) {
                factor = factor
                    .checked_mul(binomial(degree, order)?)
                    .ok_or(Error::Overflow)?;
                reduced.push(degree - order);
            }
            derivatives
                .entry(alpha.to_vec())
                .or_default()
                .push((reduced, factor));
            Ok(())
        })?;
    }
    let mut tables = Vec::with_capacity(bases.len());
    for ((&base, &size), &modulus) in bases.iter().zip(sizes).zip(moduli) {
        let slots = size.checked_mul(derivatives.len()).ok_or(Error::Overflow)?;
        let mut table = Vec::new();
        table
            .try_reserve_exact(slots)
            .map_err(|_| Error::CenterBudget)?;
        for mut index in 0..size {
            let mut center = vec![0; polynomial.dimension];
            for x in center.iter_mut().rev() {
                *x = (index % base) as i128;
                index /= base;
            }
            table.extend(
                derivatives
                    .values()
                    .map(|terms| evaluate_mod(terms, &center, modulus)),
            );
        }
        tables.push(table);
    }
    Ok((derivatives.into_keys().collect(), tables))
}

#[derive(Debug, PartialEq, Eq)]
pub struct TableSize {
    pub precision: u32,
    pub centers: usize,
    pub orders: usize,
    pub coefficient_slots: usize,
    /// Bytes in a fixed-width model including dimension, bases, precision,
    /// radii, derivative orders, and residues. Centers use implicit indexes.
    pub model_bytes: usize,
}

/// Full residue-class tables of truncated Hasse coefficients for one box.
#[derive(PartialEq, Eq)]
pub struct TaylorTable {
    radii: Vec<i128>,
    bases: Vec<usize>,
    bound: i128,
    crt: Crt,
    precision: u32,
    orders: Vec<Vec<u32>>,
    power_lengths: Vec<usize>,
    tables: Vec<Vec<i128>>,
}

impl TaylorTable {
    pub fn new(
        polynomial: &Polynomial,
        radii: &[i128],
        bases: &[usize],
        center_budget: usize,
    ) -> Result<Self> {
        Self::build(polynomial, radii, bases, center_budget, None)
    }

    /// Construct the same table by successively contracting coefficient axes.
    /// The scratch budget counts temporary coefficient and kernel slots.
    pub fn new_factored(
        polynomial: &Polynomial,
        radii: &[i128],
        bases: &[usize],
        center_budget: usize,
        scratch_budget: usize,
    ) -> Result<Self> {
        Self::build(
            polynomial,
            radii,
            bases,
            center_budget,
            Some(scratch_budget),
        )
    }

    fn build(
        polynomial: &Polynomial,
        radii: &[i128],
        bases: &[usize],
        center_budget: usize,
        scratch_budget: Option<usize>,
    ) -> Result<Self> {
        let bound = polynomial.bound(radii)?;
        let raw_bases: Vec<_> = bases.iter().map(|&base| base as i128).collect();
        let base_product = Crt::new(&raw_bases)?.modulus();
        let dimension = u32::try_from(radii.len()).map_err(|_| Error::Overflow)?;
        let sizes: Vec<_> = bases
            .iter()
            .map(|base| base.checked_pow(dimension).ok_or(Error::CenterBudget))
            .collect::<Result<_>>()?;
        let centers = sizes.iter().try_fold(0usize, |acc, &size| {
            acc.checked_add(size).ok_or(Error::CenterBudget)
        })?;
        if centers > center_budget {
            return Err(Error::CenterBudget);
        }
        let mut precision = 1;
        let mut modulus = base_product;
        while bound > (modulus - 1) / 2 {
            precision += 1;
            modulus = modulus.checked_mul(base_product).ok_or(Error::Overflow)?;
        }
        let moduli: Vec<_> = raw_bases.iter().map(|base| base.pow(precision)).collect();
        let crt = Crt::new(&moduli)?;

        let (orders, tables) = if let Some(budget) = scratch_budget {
            factored::build_tables(polynomial, bases, &sizes, &moduli, precision, budget)?
        } else {
            scalar_tables(polynomial, bases, &sizes, &moduli, precision)?
        };
        let mut power_lengths = vec![1; radii.len()];
        for alpha in &orders {
            for (length, &exponent) in power_lengths.iter_mut().zip(alpha) {
                *length = (*length).max(exponent as usize + 1);
            }
        }
        Ok(Self {
            radii: radii.to_vec(),
            bases: bases.to_vec(),
            bound,
            crt,
            precision,
            orders,
            power_lengths,
            tables,
        })
    }

    pub fn bound(&self) -> i128 {
        self.bound
    }

    pub fn moduli(&self) -> &[i128] {
        self.crt.moduli()
    }

    pub fn size(&self) -> TableSize {
        let centers = self
            .bases
            .iter()
            .map(|base| base.pow(self.radii.len() as u32))
            .sum();
        let coefficient_slots = self.tables.iter().map(Vec::len).sum();
        let model_bytes = 3 * 8
            + 4
            + 16
            + 8 * self.bases.len()
            + 16 * self.radii.len()
            + 4 * self.orders.len() * self.radii.len()
            + 16 * coefficient_slots;
        TableSize {
            precision: self.precision,
            centers,
            orders: self.orders.len(),
            coefficient_slots,
            model_bytes,
        }
    }

    pub fn residues(&self, point: &[i128]) -> Result<Vec<i128>> {
        if point.len() != self.radii.len() {
            return Err(Error::Dimension);
        }
        if point
            .iter()
            .zip(&self.radii)
            .any(|(&x, &r)| !(-r..=r).contains(&x))
        {
            return Err(Error::OutOfRange);
        }
        let mut residues = Vec::with_capacity(self.tables.len());
        let mut powers: Vec<_> = self
            .power_lengths
            .iter()
            .map(|&length| vec![1; length])
            .collect();
        for ((&base, table), &modulus) in self.bases.iter().zip(&self.tables).zip(self.crt.moduli())
        {
            let mut index = 0;
            for (&x, coordinate_powers) in point.iter().zip(&mut powers) {
                let coordinate = x.rem_euclid(base as i128);
                index = index * base + coordinate as usize;
                // Only the residue of the increment is needed.
                let h = (x.rem_euclid(modulus) - coordinate).rem_euclid(modulus);
                for i in 1..coordinate_powers.len() {
                    coordinate_powers[i] = multiply_mod(coordinate_powers[i - 1], h, modulus);
                }
            }
            let start = index * self.orders.len();
            let entries = &table[start..start + self.orders.len()];
            let value = entries
                .iter()
                .zip(&self.orders)
                .fold(0, |acc, (&entry, order)| {
                    let term = powers.iter().zip(order).fold(
                        entry,
                        |term, (coordinate_powers, &exponent)| {
                            multiply_mod(term, coordinate_powers[exponent as usize], modulus)
                        },
                    );
                    add_mod(acc, term, modulus)
                });
            residues.push(value);
        }
        Ok(residues)
    }

    pub fn evaluate(&self, point: &[i128]) -> Result<i128> {
        self.crt.signed(&self.residues(point)?, self.bound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crt_rejects_equal_signed_width_and_detects_invalid_lifts() {
        let small = Crt::new(&[2, 5]).unwrap();
        assert_eq!(small.signed(&[5, 5], 5), Err(Error::InvalidBound));
        let crt = Crt::new(&[3, 4]).unwrap();
        for value in -5..=5 {
            assert_eq!(crt.signed(&[value, value], 5), Ok(value));
        }
        assert_eq!(crt.signed(&[6, 6], 5), Err(Error::OutOfRange));
        assert!(matches!(Crt::new(&[4, 6]), Err(Error::InvalidModulus)));
    }

    #[test]
    fn full_packed_width_is_charged() {
        let small = Crt::new(&[3, 5]).unwrap();
        assert_eq!(pack_signed(&[-3, -3], 3), Ok(0));
        assert_eq!(pack_signed(&[-2, -1], 3), Ok(15));
        assert_eq!(check_packed_range(&small, 2, 3), Err(Error::InvalidBound));
        let crt = Crt::new(&[7, 8]).unwrap();
        check_packed_range(&crt, 2, 3).unwrap();
        for a in -3..=3 {
            for b in -3..=3 {
                let word = pack_signed(&[a, b], 3).unwrap();
                assert_eq!(
                    unpack_signed(crt.combine(&[word, word]).unwrap(), 2, 3),
                    Ok(vec![a, b])
                );
            }
        }
        assert_eq!(unpack_signed(1, 1, 0), Err(Error::OutOfRange));
    }

    #[test]
    fn composite_base_and_boundary_points() {
        let p = Polynomial::new(
            2,
            vec![(vec![0, 0], -12), (vec![1, 2], 3), (vec![3, 0], -2)],
        )
        .unwrap();
        let table = TaylorTable::new(&p, &[3, 4], &[4, 5], 41).unwrap();
        for x in -3..=3 {
            for y in -4..=4 {
                assert_eq!(table.evaluate(&[x, y]), p.evaluate(&[x, y]));
            }
        }
        assert_eq!(table.evaluate(&[4, 0]), Err(Error::OutOfRange));
        assert!(matches!(
            TaylorTable::new(&p, &[3, 4], &[4, 5], 40),
            Err(Error::CenterBudget)
        ));
    }

    #[test]
    fn factored_layout_matches_scalar_on_sparse_rectangular_input() {
        let p = Polynomial::new(
            3,
            vec![(vec![3, 0, 1], -7), (vec![0, 5, 0], 9), (vec![0, 0, 0], -2)],
        )
        .unwrap();
        let radii = [3, 2, 1];
        let baseline = TaylorTable::new(&p, &radii, &[4, 3, 5], 216).unwrap();
        let candidate = TaylorTable::new_factored(&p, &radii, &[4, 3, 5], 216, 1024).unwrap();
        assert!(baseline == candidate);
        for point in [[-3, 2, 1], [1, -2, -1], [0, 0, 0]] {
            assert_eq!(candidate.evaluate(&point), p.evaluate(&point));
        }
        assert!(matches!(
            TaylorTable::new_factored(&p, &radii, &[4, 3, 5], 216, 10),
            Err(Error::TensorBudget)
        ));
    }

    #[test]
    fn zero_polynomial_and_checked_overflow() {
        let p = Polynomial::new(1, vec![(vec![3], 1), (vec![3], -1)]).unwrap();
        let table = TaylorTable::new(&p, &[9], &[2, 3], 5).unwrap();
        assert!(table == TaylorTable::new_factored(&p, &[9], &[2, 3], 5, 0).unwrap());
        assert_eq!(table.evaluate(&[-9]), Ok(0));
        assert_eq!(table.size().coefficient_slots, 0);
        let p = Polynomial::new(1, vec![(vec![2], 1)]).unwrap();
        assert_eq!(p.evaluate(&[i128::MAX]), Err(Error::Overflow));
        assert_eq!(pack_signed(&[0], i128::MAX), Err(Error::Overflow));
    }

    #[test]
    fn horner_preserves_sparse_gaps_and_checks_invalid_queries() {
        let p =
            Polynomial::new(2, vec![(vec![0, 3], -7), (vec![9, 0], 2), (vec![19, 8], 4)]).unwrap();
        let horner = p.compile_horner();
        for point in [[0, 1], [0, 0], [2, -3], [-2, 1], [1, 0]] {
            assert_eq!(horner.evaluate(&point), p.evaluate(&point));
        }
        assert_eq!(horner.evaluate(&[1]), Err(Error::Dimension));
        assert_eq!(horner.evaluate(&[i128::MAX, 1]), Err(Error::Overflow));
        let constant = Polynomial::new(0, vec![(vec![], -25)]).unwrap();
        assert_eq!(constant.compile_horner().evaluate(&[]), Ok(-25));
        let zero = Polynomial::new(2, vec![]).unwrap();
        assert_eq!(zero.compile_horner().evaluate(&[0, i128::MIN]), Ok(0));
    }

    #[test]
    fn crt_products_carry_wider_than_the_integer_type() {
        let m = (1i128 << 100) - 3;
        let crt = Crt::new(&[m, 5]).unwrap();
        let value = (1i128 << 102) - 9;
        assert_eq!(crt.combine(&[value % m, value % 5]), Ok(value));
    }
}
