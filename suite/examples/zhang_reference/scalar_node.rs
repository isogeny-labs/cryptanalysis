//! Exhaustive scalar-node oracle for the integer sum in Section 7.2.
//! It checks the finite constraints and phase encoding before numerical
//! Gaussian acceleration is introduced.
use num_bigint::{BigInt, BigUint};
use num_traits::{ToPrimitive, Zero};
use std::ops::RangeInclusive;

#[derive(Clone)]
struct Quadratic {
    constant: BigInt,
    linear: Vec<BigInt>,
    // Store only nonzero monomials; each pair occurs once.
    terms: Vec<(usize, usize, BigInt)>,
}

impl Quadratic {
    fn evaluate(&self, z: &[i64]) -> BigInt {
        let linear = self
            .linear
            .iter()
            .zip(z)
            .map(|(a, &b)| a * b)
            .sum::<BigInt>();
        let quadratic = self
            .terms
            .iter()
            .map(|(i, j, a)| a * z[*i] * z[*j])
            .sum::<BigInt>();
        &self.constant + linear + quadratic
    }
}

struct IntegerSum {
    bounds: Vec<RangeInclusive<i64>>,
    phase: Quadratic,
    intervals: Vec<(Quadratic, RangeInclusive<BigInt>)>,
    tables: Vec<(Quadratic, Vec<BigUint>)>,
}

fn roots_of_generator(prime: u64, generator: u64) -> Option<Vec<BigUint>> {
    if !cryptanalysis_suite::highgenus::fp::is_prime_u64(prime) || generator >= prime {
        return None;
    }
    let count = usize::try_from(prime - 1).ok()?;
    let mut powers = Vec::with_capacity(count);
    let mut current = 1;
    for i in 0..count {
        if i != 0 && current == 1 {
            return None;
        }
        powers.push(BigUint::from(current));
        current = (u128::from(current) * u128::from(generator) % u128::from(prime)) as u64;
    }
    (current == 1).then_some(powers)
}

impl IntegerSum {
    fn evaluate(&self, roots: &[BigUint]) -> Option<BigUint> {
        if roots.is_empty()
            || std::iter::once(&self.phase)
                .chain(self.intervals.iter().map(|(form, _)| form))
                .chain(self.tables.iter().map(|(form, _)| form))
                .any(|form| {
                    form.linear.len() != self.bounds.len()
                        || form
                            .terms
                            .iter()
                            .any(|&(i, j, _)| i >= form.linear.len() || j >= form.linear.len())
                })
        {
            return None;
        }
        let modulus = BigInt::from(roots.len());
        self.enumerate(roots, &modulus, &mut Vec::new())
    }

    fn enumerate(
        &self,
        roots: &[BigUint],
        modulus: &BigInt,
        point: &mut Vec<i64>,
    ) -> Option<BigUint> {
        if let Some(bounds) = self.bounds.get(point.len()) {
            let mut sum = BigUint::zero();
            for digit in bounds.clone() {
                point.push(digit);
                sum += self.enumerate(roots, modulus, point)?;
                point.pop();
            }
            return Some(sum);
        }

        if self
            .intervals
            .iter()
            .any(|(form, range)| !range.contains(&form.evaluate(point)))
        {
            return Some(BigUint::zero());
        }
        let mut weight = BigUint::from(1u8);
        for (form, table) in &self.tables {
            let Some(entry) = form.evaluate(point).to_usize().and_then(|j| table.get(j)) else {
                return Some(BigUint::zero());
            };
            weight *= entry;
        }
        let index = ((self.phase.evaluate(point) % modulus + modulus) % modulus).to_usize()?;
        Some(&roots[index] * weight)
    }
}

/// Exercise the auxiliary-prime path on a weighted polynomial without
/// giving the reconstruction code its coefficients.
fn check_node_reconstruction() -> Option<bool> {
    let primes = [17u64, 19, 23];
    let mut samples = [vec![], vec![], vec![]];
    for prime in primes {
        let roots = (2..prime).find_map(|rho| roots_of_generator(prime, rho))?;
        let logarithm = |value| roots.iter().position(|r| r == &BigUint::from(value));
        let mut nodes = Vec::new();
        for x in 1..prime {
            let a = (3 + 2 * x) % prime;
            let b = (1 + x) % prime;
            if a == 0 || b == 0 {
                continue;
            }
            let a_log = BigInt::from(logarithm(a)?);
            let b_log = BigInt::from(logarithm(b)?);
            let first = 2u8 * &a_log;
            // (0,0) gives a², (1,0) gives -b, (0,1) gives 2a.
            let request = IntegerSum {
                bounds: vec![0..=1, 0..=1],
                phase: Quadratic {
                    constant: first.clone(),
                    linear: vec![
                        b_log + BigInt::from((prime - 1) / 2) - &first,
                        a_log - first,
                    ],
                    terms: Vec::new(),
                },
                intervals: vec![(
                    Quadratic {
                        constant: 0.into(),
                        linear: vec![1.into(), 1.into()],
                        terms: Vec::new(),
                    },
                    0.into()..=1.into(),
                )],
                tables: vec![(
                    Quadratic {
                        constant: 0.into(),
                        linear: vec![0.into(), 1.into()],
                        terms: Vec::new(),
                    },
                    vec![1u8.into(), 2u8.into()],
                )],
            };
            let value = request.evaluate(&roots)? % prime;
            nodes.push((BigUint::from(x), value));
            if nodes.len() == samples.len() {
                break;
            }
        }
        let modulus = BigUint::from(prime);
        for (target, coefficient) in samples
            .iter_mut()
            .zip(super::interpolate::interpolate(&nodes, &modulus).ok()?)
        {
            target.push((coefficient, modulus.clone()));
        }
    }
    let expected = [14, 15, 4].map(BigInt::from);
    Some(samples.iter().zip(expected).all(|(residues, coefficient)| {
        super::interpolate::reconstruct_signed(residues, &15u8.into())
            .is_ok_and(|actual| actual == coefficient)
    }))
}

pub(super) fn check_fixture() -> bool {
    let phase = Quadratic {
        constant: (-1).into(),
        linear: [2, -1].map(BigInt::from).to_vec(),
        terms: vec![(0, 0, 1.into()), (0, 1, 2.into())],
    };
    let norm = Quadratic {
        constant: 0.into(),
        linear: vec![0.into(); 2],
        terms: vec![(0, 0, 1.into()), (1, 1, 1.into())],
    };
    let slope = Quadratic {
        constant: 0.into(),
        linear: [1, -1].map(BigInt::from).to_vec(),
        terms: vec![],
    };
    let table = [0u8, 4, 0, 2, 1, 0].map(BigUint::from).to_vec();
    let request = IntegerSum {
        bounds: vec![-3..=3, -3..=3],
        phase,
        intervals: vec![(slope, 0.into()..=2.into())],
        tables: vec![(norm, table.clone())],
    };
    let Some(roots) = roots_of_generator(17, 3) else {
        return false;
    };
    let expected: u64 = (-3i64..=3)
        .flat_map(|x| (-3i64..=3).map(move |y| (x, y)))
        .filter(|&(x, y)| (0..=2).contains(&(x - y)))
        .filter_map(|(x, y)| {
            let weight = table.get((x * x + y * y) as usize)?.to_u64()?;
            let exponent = (x * x + 2 * x * y + 2 * x - y - 1).rem_euclid(16) as u32;
            Some((3u64.pow(exponent) % 17) * weight)
        })
        .sum();
    request.evaluate(&roots) == Some(expected.into()) && check_node_reconstruction() == Some(true)
}

#[cfg(test)]
mod tests {
    #[test]
    fn reproduces_finite_sum_with_signed_phases_and_mixed_constraints() {
        assert!(super::check_fixture());
    }
}
