use num_bigint::{BigInt, BigUint};
use num_traits::{Signed, ToPrimitive, Zero};
use std::ops::RangeInclusive;

/// Sparse quadratic using one coefficient per monomial. Indices start at 0.
#[derive(Clone)]
struct Form {
    constant: BigInt,
    linear: Vec<BigInt>,
    quadratic: Vec<(usize, usize, BigInt)>,
}

impl Form {
    fn valid(&self, rank: usize) -> bool {
        self.linear.len() == rank
            && self
                .quadratic
                .iter()
                .all(|(i, j, _)| *i < rank && *j < rank)
    }

    fn evaluate(&self, digits: &[i64]) -> BigInt {
        &self.constant
            + self
                .linear
                .iter()
                .zip(digits)
                .map(|(c, x)| c * *x)
                .sum::<BigInt>()
            + self
                .quadratic
                .iter()
                .map(|(i, j, c)| c * digits[*i] * digits[*j])
                .sum::<BigInt>()
    }
}

struct Node {
    bounds: Vec<RangeInclusive<i64>>,
    /// Each nonzero field base is raised to this signed exponent.
    powers: Vec<(u64, Form)>,
    windows: Vec<(Form, RangeInclusive<BigInt>)>,
    /// An out-of-range table access contributes zero.
    tables: Vec<(Form, Vec<BigUint>)>,
}

pub(super) struct PhaseRequest {
    prime: u64,
    roots: Vec<u64>,
    bounds: Vec<RangeInclusive<i64>>,
    phase: Form,
    windows: Vec<(Form, RangeInclusive<BigInt>)>,
    tables: Vec<(Form, Vec<BigUint>)>,
}

fn product(a: u64, b: u64, p: u64) -> u64 {
    ((u128::from(a) * u128::from(b)) % u128::from(p)) as u64
}

fn canonical(n: BigInt, modulus: &BigInt) -> BigInt {
    ((n % modulus) + modulus) % modulus
}

impl Node {
    fn lower(self, prime: u64, generator: u64) -> Result<PhaseRequest, &'static str> {
        if !cryptanalysis_suite::highgenus::fp::is_prime_u64(prime) || generator >= prime {
            return Err("expected an auxiliary prime and a canonical primitive root");
        }
        let rank = self.bounds.len();
        if self
            .powers
            .iter()
            .map(|(_, f)| f)
            .chain(self.windows.iter().map(|(f, _)| f))
            .chain(self.tables.iter().map(|(f, _)| f))
            .any(|form| !form.valid(rank))
        {
            return Err("form dimension differs from the query dimension");
        }

        let capacity = usize::try_from(prime - 1).map_err(|_| "root table too large")?;
        let mut roots = Vec::new();
        roots
            .try_reserve_exact(capacity)
            .map_err(|_| "root table too large")?;
        let mut current = 1;
        for _ in 0..capacity {
            if !roots.is_empty() && current == 1 {
                return Err("generator has smaller order than prime minus one");
            }
            roots.push(current);
            current = product(current, generator, prime);
            if current == 0 {
                return Err("generator is zero");
            }
        }
        if current != 1 {
            return Err("generator does not complete the multiplicative group");
        }

        let mut phase = Form {
            constant: 0.into(),
            linear: vec![0.into(); rank],
            quadratic: vec![],
        };
        let period = BigInt::from(prime - 1);
        let mut quadratic = std::collections::BTreeMap::<_, BigInt>::new();
        for (base, form) in self.powers {
            let log = roots
                .iter()
                .position(|x| *x == base)
                .ok_or("zero or noncanonical field base")?;
            let log = BigInt::from(log);
            phase.constant += &log * form.constant;
            for (coefficient, term) in phase.linear.iter_mut().zip(form.linear) {
                *coefficient += &log * term;
            }
            for (i, j, term) in form.quadratic {
                *quadratic.entry((i.min(j), i.max(j))).or_default() += &log * term;
            }
        }
        phase.constant = canonical(phase.constant, &period);
        for coefficient in &mut phase.linear {
            *coefficient = canonical(std::mem::take(coefficient), &period);
        }
        phase.quadratic = quadratic
            .into_iter()
            .filter_map(|((i, j), coefficient)| {
                let coefficient = canonical(coefficient, &period);
                (!coefficient.is_zero()).then_some((i, j, coefficient))
            })
            .collect();
        Ok(PhaseRequest {
            prime,
            roots,
            bounds: self.bounds,
            phase,
            windows: self.windows,
            tables: self.tables,
        })
    }
}

impl PhaseRequest {
    pub(super) fn prime(&self) -> u64 {
        self.prime
    }

    pub(super) fn request_json(&self) -> serde_json::Value {
        use serde_json::json;
        let encode_form = |form: &Form| {
            json!({
                "constant": form.constant.to_string(),
                "linear": form.linear.iter().map(ToString::to_string).collect::<Vec<_>>(),
                "quadratic": form.quadratic.iter().map(|(i, j, c)| (i, j, c.to_string())).collect::<Vec<_>>(),
            })
        };
        json!({
            "format": "zhang-scalar-phase-v1",
            "prime": self.prime.to_string(),
            "roots": self.roots.iter().map(ToString::to_string).collect::<Vec<_>>(),
            "bounds_inclusive": self.bounds.iter().map(|range| [range.start().to_string(), range.end().to_string()]).collect::<Vec<_>>(),
            "phase": encode_form(&self.phase),
            "windows_inclusive": self.windows.iter().map(|(form, range)| {
                json!({"form": encode_form(form), "lo": range.start().to_string(), "hi": range.end().to_string()})
            }).collect::<Vec<_>>(),
            "tables": self.tables.iter().map(|(form, table)| {
                json!({"form": encode_form(form), "values": table.iter().map(ToString::to_string).collect::<Vec<_>>()})
            }).collect::<Vec<_>>(),
        })
    }

    /// Decode a backend's certified enclosure at a common positive denominator.
    /// The backend is responsible for proving that its rectangle contains the
    /// exact sum. That sum is a nonnegative integer by construction.
    pub(super) fn rounded_residue(
        &self,
        real: &BigInt,
        imag: &BigInt,
        error: &BigInt,
        denominator: &BigInt,
    ) -> Result<u64, &'static str> {
        if denominator <= &BigInt::zero() || error.is_negative() || error * 4u8 > *denominator {
            return Err("enclosure must certify absolute error at most one quarter");
        }
        if imag.abs() > *error {
            return Err("imaginary enclosure excludes zero");
        }
        let magnitude = (real.abs() + denominator / 2u8) / denominator;
        let rounded = if real.is_negative() {
            -magnitude
        } else {
            magnitude
        };
        if rounded.is_negative() || (real - &rounded * denominator).abs() > *error {
            return Err("real enclosure excludes the nearest nonnegative integer");
        }
        (rounded % self.prime).to_u64().ok_or("residue exceeds u64")
    }

    /// Evaluate a bounded request with interval-valued Gaussian selectors.
    /// This conformance backend still visits every digit vector to form
    /// its coefficient. It is deliberately independent of the exact sum.
    pub(super) fn certified_residue(&self) -> Result<u64, &'static str> {
        if self.bounds.iter().any(RangeInclusive::is_empty) {
            return Ok(0);
        }
        let mut axes = Vec::new();
        let mut cached = std::collections::BTreeMap::new();
        let mut volume = BigUint::from(1u8);
        for bound in &self.bounds {
            let diameter = i128::from(*bound.end()) - i128::from(*bound.start());
            let center = i128::from(*bound.start()) + diameter / 2;
            let radius = u32::try_from((diameter + 1) / 2).map_err(|_| "Gaussian box too wide")?;
            volume *= BigUint::from((diameter + 1) as u128);
            axes.push((center, radius));
        }
        let mut weight_bound = volume * self.prime;
        for (_, values) in &self.tables {
            let Some(maximum) = values.iter().max() else {
                return Ok(0);
            };
            weight_bound *= maximum;
        }
        if weight_bound.is_zero() {
            return Ok(0);
        }
        let bits = u32::try_from(weight_bound.bits().saturating_add(24))
            .map_err(|_| "Gaussian precision bound too large")?;
        for &(_, radius) in &axes {
            if let std::collections::btree_map::Entry::Vacant(entry) = cached.entry(radius) {
                entry.insert(
                    super::precision::gaussian_selectors(radius, bits)
                        .ok_or("Gaussian box or precision exceeds the conformance backend")?,
                );
            }
        }
        let centers: Vec<_> = axes.iter().map(|&(center, _)| center).collect();
        let selectors: Vec<_> = axes.iter().map(|&(_, radius)| &cached[&radius]).collect();
        let mut sum = if let Some(first) = selectors.first() {
            first.sum()
        } else {
            // The zero-dimensional query contains exactly one digit vector.
            return Ok((self.coefficient(&[])? % self.prime).to_u64().unwrap());
        };
        self.visit(&mut Vec::new(), &mut |digits| {
            let coefficient = self.coefficient(digits)?;
            if !coefficient.is_zero() {
                let offsets: Vec<_> = digits
                    .iter()
                    .zip(&centers)
                    .map(|(&x, &center)| (i128::from(x) - center).unsigned_abs() as usize)
                    .collect();
                sum.add(&selectors, &offsets, coefficient)
                    .ok_or("invalid Gaussian selector")?;
            }
            Ok(())
        })?;
        let (real, error, denominator) = sum.enclosure();
        self.rounded_residue(&real, &0u8.into(), &error, &denominator)
    }

    /// Exact control for the handoff.
    pub(super) fn replay(&self) -> Result<u64, &'static str> {
        let mut sum = BigUint::zero();
        self.visit(&mut Vec::new(), &mut |digits| {
            sum += self.coefficient(digits)?;
            Ok(())
        })?;
        (sum % self.prime).to_u64().ok_or("residue exceeds u64")
    }

    fn visit(
        &self,
        digits: &mut Vec<i64>,
        consume: &mut impl FnMut(&[i64]) -> Result<(), &'static str>,
    ) -> Result<(), &'static str> {
        if let Some(bound) = self.bounds.get(digits.len()) {
            for x in bound.clone() {
                digits.push(x);
                self.visit(digits, consume)?;
                digits.pop();
            }
            Ok(())
        } else {
            consume(digits)
        }
    }

    fn coefficient(&self, digits: &[i64]) -> Result<BigUint, &'static str> {
        if self
            .windows
            .iter()
            .any(|(f, range)| !range.contains(&f.evaluate(digits)))
        {
            return Ok(BigUint::zero());
        }
        let mut weight = BigUint::from(1u8);
        for (form, table) in &self.tables {
            let Some(value) = form.evaluate(digits).to_usize().and_then(|i| table.get(i)) else {
                return Ok(BigUint::zero());
            };
            weight *= value;
        }
        let phase = canonical(self.phase.evaluate(digits), &BigInt::from(self.roots.len()));
        let index = phase.to_usize().ok_or("phase index is out of range")?;
        Ok(weight * self.roots[index])
    }
}

/// Feed an explicit range of field weights into the certified scalar backend.
#[allow(
    dead_code,
    reason = "the sibling sphere recovery example uses this adapter"
)]
pub(super) fn certify_weights(prime: u64, weights: Vec<BigUint>) -> Result<u64, &'static str> {
    if weights.is_empty() {
        return Ok(0);
    }
    let last = i64::try_from(weights.len() - 1).map_err(|_| "weight range too wide")?;
    // The phase is constant 0 in this special case. No primitive-root
    // construction is needed to select the multiplicative identity.
    PhaseRequest {
        prime,
        roots: vec![1],
        bounds: vec![0..=last],
        phase: Form {
            constant: 0.into(),
            linear: vec![0.into()],
            quadratic: vec![],
        },
        windows: vec![],
        tables: vec![(
            Form {
                constant: 0.into(),
                linear: vec![1.into()],
                quadratic: vec![],
            },
            weights,
        )],
    }
    .certified_residue()
}

pub(super) fn fixture() -> Result<(PhaseRequest, u64), &'static str> {
    let form = |constant: i64, x: i64, y: i64, terms: &[(usize, usize, i64)]| Form {
        constant: constant.into(),
        linear: vec![x.into(), y.into()],
        quadratic: terms.iter().map(|&(i, j, c)| (i, j, c.into())).collect(),
    };
    let request = Node {
        bounds: vec![-2..=2, -2..=2],
        powers: vec![
            (5, form(-1, 1, 0, &[(1, 0, 2)])),
            (7, form(0, 0, -1, &[(0, 0, 1)])),
        ],
        windows: vec![(form(0, 1, -1, &[]), 0.into()..=2.into())],
        tables: vec![(
            form(0, 0, 0, &[(0, 0, 1), (1, 1, 1)]),
            [0u8, 4, 3, 0, 2, 1].map(BigUint::from).to_vec(),
        )],
    }
    .lower(17, 3)?;
    let mod_pow = |base: u8, exponent: i64| {
        BigUint::from(base)
            .modpow(&BigUint::from(exponent.rem_euclid(16) as u64), &17u8.into())
            .to_u64()
            .unwrap()
    };
    let mut expected = 0;
    for x in -2..=2 {
        for y in -2..=2 {
            if !(0..=2).contains(&(x - y)) {
                continue;
            }
            if let Some(&weight) = [0, 4, 3, 0, 2, 1].get((x * x + y * y) as usize) {
                expected = (expected
                    + weight * mod_pow(5, -1 + x + 2 * x * y) * mod_pow(7, x * x - y))
                    % 17;
            }
        }
    }
    Ok((request, expected))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowered_node_matches_direct_products_with_signed_exponents_and_shell_weights() {
        let (request, expected) = fixture().unwrap();
        assert_eq!(request.replay(), Ok(expected));
        assert_eq!(request.certified_residue(), Ok(expected));
        assert_ne!(expected, 0);
        let json = request.request_json();
        assert_eq!(json["format"], "zhang-scalar-phase-v1");
        assert_eq!(json["roots"].as_array().unwrap().len(), 16);
        assert_eq!(
            json["phase"]["constant"],
            request.phase.constant.to_string()
        );
        assert_eq!(json["bounds_inclusive"][0][0], "-2");
    }

    #[test]
    fn accepts_only_enclosures_consistent_with_exact_integer_rounding() {
        let (request, expected) = fixture().unwrap();
        let numerator = BigInt::from(expected + 17) * 16 + 1;
        assert_eq!(
            request.rounded_residue(&numerator, &1i8.into(), &1i8.into(), &16i8.into()),
            Ok(expected),
        );
        assert!(request
            .rounded_residue(&numerator, &2i8.into(), &1i8.into(), &16i8.into())
            .is_err());
        assert!(request
            .rounded_residue(&numerator, &0i8.into(), &5i8.into(), &16i8.into())
            .is_err());
        assert!(request
            .rounded_residue(&7i8.into(), &0i8.into(), &1i8.into(), &16i8.into())
            .is_err());
        assert_eq!(
            request.rounded_residue(&(-1).into(), &0i8.into(), &1i8.into(), &16i8.into()),
            Ok(0)
        );
    }

    #[test]
    fn gaussian_enclosure_preserves_modular_cancellation_and_multiplicity() {
        assert_eq!(
            certify_weights(47, vec![46u8.into(), 1u8.into(), 0u8.into()]),
            Ok(0)
        );
        assert_eq!(
            certify_weights(47, vec![46u8.into(), 46u8.into(), 1u8.into()]),
            Ok(46)
        );
        assert_eq!(certify_weights(47, vec![]), Ok(0));
    }

    #[test]
    fn rejects_invalid_group_and_zero_base() {
        let request = || Node {
            bounds: vec![],
            powers: vec![(
                0,
                Form {
                    constant: 0.into(),
                    linear: vec![],
                    quadratic: vec![],
                },
            )],
            windows: vec![],
            tables: vec![],
        };
        assert!(request().lower(17, 4).is_err());
        assert!(request().lower(17, 3).is_err());
        assert!(request().lower(15, 2).is_err());
    }
}
