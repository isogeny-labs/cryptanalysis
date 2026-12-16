//! Exact finite-field reference for the weight and sphere queries in Zhang's
//! December 15 preprint. Exhaustive enumeration serves as a reference oracle.
//! Run with cargo run --release --example zhang_reference.
use cryptanalysis_suite::ecc::{field::FieldElement, CurveParams, Point};
use num_bigint::{BigInt, BigUint};
use num_traits::{Signed, ToPrimitive, Zero};
use std::collections::BTreeMap;
mod binary;
mod confluent;
mod gaussian;
mod interpolate;
mod precision;
mod prime;
#[allow(
    dead_code,
    reason = "the sibling example also exposes the standalone node and wire fixtures"
)]
#[path = "../zhang_query/node.rs"]
mod query_node;
mod scalar_node;
mod shells;
mod tate;
mod toy;

type Index = (BigInt, BigInt);

fn square(value: &FieldElement) -> FieldElement {
    value.mul(value)
}

fn inverse(value: &FieldElement) -> Option<FieldElement> {
    let residue = value.value.modinv(&value.modulus)?;
    Some(FieldElement::new(residue, value.modulus.clone()))
}

trait NetField: Clone {
    fn cast_integer(&self, n: &BigUint) -> Self;
    fn add(&self, rhs: &Self) -> Self;
    fn sub(&self, rhs: &Self) -> Self;
    fn mul(&self, rhs: &Self) -> Self;
    fn neg(&self) -> Self;
    fn inverse(&self) -> Option<Self>;
    fn pow(&self, exponent: &BigUint) -> Self;
    fn is_zero(&self) -> bool;
}

impl NetField for FieldElement {
    fn cast_integer(&self, n: &BigUint) -> Self {
        Self::new(n.clone(), self.modulus.clone())
    }
    fn add(&self, rhs: &Self) -> Self {
        self.add(rhs)
    }
    fn sub(&self, rhs: &Self) -> Self {
        self.sub(rhs)
    }
    fn mul(&self, rhs: &Self) -> Self {
        self.mul(rhs)
    }
    fn neg(&self) -> Self {
        self.neg()
    }
    fn inverse(&self) -> Option<Self> {
        inverse(self)
    }
    fn pow(&self, exponent: &BigUint) -> Self {
        Self::new(
            self.value.modpow(exponent, &self.modulus),
            self.modulus.clone(),
        )
    }
    fn is_zero(&self) -> bool {
        self.is_zero()
    }
}

fn net_square<F: NetField>(value: &F) -> F {
    value.mul(value)
}

/// A normalized chart y² + (r*x + a)*y = x³ + s*x² with P=(0,0).
/// The recurrence uses only denominators from the seed rows.
struct Net<F = FieldElement> {
    row0: [F; 5],
    row1: [F; 5],
    cache: BTreeMap<Index, F>,
}

impl<F: NetField> Net<F> {
    fn new(r: &F, s: &F, a: &F, x: &F, y: &F) -> Option<Self> {
        let zero = a.cast_integer(&0u8.into());
        let one = a.cast_integer(&1u8.into());
        if a.is_zero() || x.is_zero() {
            return None;
        }
        let y_negative = y.add(&r.mul(x)).add(a).neg();
        Some(Self {
            row0: [
                zero,
                one.clone(),
                a.clone(),
                s.mul(&net_square(a)),
                net_square(&net_square(a)).mul(&r.mul(s).sub(a)),
            ],
            row1: [
                a.mul(&y_negative),
                x.neg(),
                one.clone(),
                one,
                a.mul(y).mul(&net_square(x).inverse()?),
            ],
            cache: BTreeMap::new(),
        })
    }

    fn entry(&mut self, (m, n): Index) -> F {
        if n.is_negative() || (n.is_zero() && m.is_negative()) {
            return self.entry((-m, -n)).neg();
        }
        if n.is_zero() {
            if let Some(seed) = m.to_usize().and_then(|i| self.row0.get(i)) {
                return seed.clone();
            }
        }
        if n == BigInt::from(1) {
            if let Some(seed) = (&m + 2u8).to_usize().and_then(|i| self.row1.get(i)) {
                return seed.clone();
            }
        }
        let index = (m.clone(), n.clone());
        if let Some(value) = self.cache.get(&index) {
            return value.clone();
        }
        let b: BigInt = (&n + 1u8) >> 1;
        let a: BigInt = if (&n % 2u8).is_zero() {
            (&m >> 1) + 1u8
        } else {
            &m / 2u8
        };
        let (c, d) = (&m - &a, &n - &b);
        let left = self
            .entry((&a + 1u8, b.clone()))
            .mul(&self.entry((&a - 1u8, b.clone())))
            .mul(&net_square(&self.entry((c.clone(), d.clone()))));
        let right = self
            .entry((&c + 1u8, d.clone()))
            .mul(&self.entry((&c - 1u8, d.clone())))
            .mul(&net_square(&self.entry((a.clone(), b.clone()))));
        let denominator = self.entry((a - c, b - d));
        let value = left.sub(&right).mul(
            &denominator
                .inverse()
                .expect("the split has a nonzero seed denominator"),
        );
        self.cache.insert(index, value.clone());
        value
    }

    fn weight(&mut self, (x, y): Index, cuts: &[BigUint]) -> F {
        let shifted = |step: &BigUint, offset: i8| {
            let t = BigInt::from(step.clone());
            (&t * &x + offset, &t * &y)
        };
        let center = self.entry((x.clone(), y.clone()));
        let center_inverse = center.inverse();
        let regular_x = self
            .entry((&x + 1u8, y.clone()))
            .mul(&self.entry((&x - 1u8, y.clone())))
            .neg();
        let squares: Vec<_> = cuts
            .iter()
            .map(|cut| net_square(&self.entry(shifted(cut, 1))))
            .collect();
        cuts.windows(2)
            .enumerate()
            .fold(self.row0[0].clone(), |sum, (j, ends)| {
                let (u, v) = (&ends[0], &ends[1]);
                let step = v - u;
                let quotient = match &center_inverse {
                    Some(inv) => self.entry(shifted(&step, 0)).mul(inv),
                    None => {
                        let coefficient = center.cast_integer(&step);
                        let degree = (&step * &step - 1u8) >> 1;
                        coefficient.mul(&regular_x.pow(&degree))
                    }
                };
                let product = squares
                    .iter()
                    .enumerate()
                    .filter(|(h, _)| *h != j && *h != j + 1)
                    .fold(self.entry(shifted(&(u + v), 2)), |product, (_, factor)| {
                        product.mul(factor)
                    });
                sum.add(&quotient.mul(&product))
            })
    }

    fn small_weight(&mut self, x: i128, y: i128, cuts: &[BigUint]) -> F {
        self.weight((x.into(), y.into()), cuts)
    }
}

/// Visit every representation at the exact remaining squared norm.
fn visit_sphere(powers: &[i128], center: i128, norm: u32, visit: &mut impl FnMut(i128)) {
    if let Some((&power, remaining)) = powers.split_last() {
        let radius = i128::from(norm.isqrt());
        for digit in -radius..=radius {
            visit_sphere(
                remaining,
                center + power * digit,
                norm - (digit * digit) as u32,
                visit,
            );
        }
    } else if norm == 0 {
        visit(center);
    }
}

fn sphere_sum<F: NetField>(
    weights: &mut impl FnMut(i128) -> F,
    zero: &F,
    powers: &[i128],
    center: i128,
    norm: u32,
) -> F {
    let mut sum = zero.clone();
    visit_sphere(powers, center, norm, &mut |i| sum = sum.add(&weights(i)));
    sum
}

fn witness_by<E>(
    query_is_nonzero: &mut impl FnMut(&[i128], i128, u32) -> Result<bool, E>,
    powers: &[i128],
    mut center: i128,
    mut norm: u32,
) -> Result<Option<i128>, E> {
    if !query_is_nonzero(powers, center, norm)? {
        return Ok(None);
    }
    for i in (0..powers.len()).rev() {
        let radius = i128::from(norm.isqrt());
        let mut branch = None;
        for digit in -radius..=radius {
            let next = center + powers[i] * digit;
            let next_norm = norm - (digit * digit) as u32;
            if query_is_nonzero(&powers[..i], next, next_norm)? {
                branch = Some((next, next_norm));
                break;
            }
        }
        let Some((next, next_norm)) = branch else {
            return Ok(None);
        };
        center = next;
        norm = next_norm;
    }
    Ok(Some(center))
}

fn witness<F: NetField>(
    weights: &mut impl FnMut(i128) -> F,
    zero: &F,
    powers: &[i128],
    center: i128,
    norm: u32,
) -> Option<i128> {
    witness_by(
        &mut |d, c, j| {
            Ok::<_, std::convert::Infallible>(!sphere_sum(weights, zero, d, c, j).is_zero())
        },
        powers,
        center,
        norm,
    )
    .unwrap()
}

fn certified_weight_query(
    net: &mut Net,
    cuts: &[BigUint],
    prime: u64,
    powers: &[i128],
    center: i128,
    norm: u32,
) -> Result<u64, &'static str> {
    let mut weights = Vec::new();
    visit_sphere(powers, center, norm, &mut |i| {
        let w = net.small_weight(i, -1, cuts);
        if !w.is_zero() {
            weights.push(w.value);
        }
    });
    if weights.is_empty() {
        return query_node::certify_weights(prime, weights);
    }
    // Chunking limits the selector box, while retaining repeated terms
    // when distinct digit vectors represent the same scalar.
    weights.chunks(5).try_fold(0, |sum, block| {
        let residue = query_node::certify_weights(prime, block.to_vec())?;
        Ok(((u128::from(sum) + u128::from(residue)) % u128::from(prime)) as u64)
    })
}

fn certified_demo() -> Result<(BigUint, usize), &'static str> {
    let (mut net, curve, target) = fixture();
    let cuts = [0u8, 3, 28, 53].map(BigUint::from);
    let mut queries = 0;
    let mut query = |powers: &[i128], center, norm| {
        queries += 1;
        Ok::<_, &'static str>(
            certified_weight_query(&mut net, &cuts, 47, powers, center, norm)? != 0,
        )
    };
    for norm in 0..=12 {
        if let Some(witness) = witness_by(&mut query, &[1, 5, 25], 0, norm)? {
            let log = BigUint::from(witness.rem_euclid(53) as u32);
            if curve.generator().scalar_mul(&log, &curve.a_fe()) != target {
                return Err("certified sphere witness failed the curve-group check");
            }
            return Ok((log, queries));
        }
    }
    Err("certified queries found no witness")
}

fn fixture() -> (Net, CurveParams, Point) {
    // The upstream F47 fixture in Examples.lean and check_examples.py.
    let prime = BigUint::from(47u8);
    let f = |n: u8| FieldElement::new(n.into(), prime.clone());
    let (r, s, a, x, y) = (f(44), f(33), f(28), f(26), f(43));
    let net = Net::new(&r, &s, &a, &x, &y).unwrap();
    // Complete the square and translate x to independently check [k]P=Q.
    let half = inverse(&f(2)).unwrap();
    let quadratic = s.add(&square(&r.mul(&half)));
    let linear = r.mul(&a).mul(&half);
    let constant = square(&a.mul(&half));
    let translate = quadratic.mul(&inverse(&f(3)).unwrap());
    let curve = CurveParams {
        name: "Zhang F47",
        p: prime.clone(),
        a: linear.sub(&f(3).mul(&square(&translate))).value,
        b: constant
            .sub(&linear.mul(&translate))
            .add(&f(2).mul(&square(&translate)).mul(&translate))
            .value,
        gx: translate.value.clone(),
        gy: a.mul(&half).value,
        n: BigUint::from(53u8),
        h: 1,
    };
    let target = Point::Affine {
        x: x.add(&translate),
        y: y.add(&r.mul(&x).add(&a).mul(&half)),
    };
    (net, curve, target)
}

fn main() -> Result<(), &'static str> {
    let values: Vec<_> = std::env::args().skip(1).collect();
    if values == ["--certified-recovery"] {
        let (log, queries) = certified_demo()?;
        println!("F47 recovered k={log} with {queries} certified sphere queries");
        return Ok(());
    }
    if values == ["--analytic-shell"] {
        return match precision::analytic_shell() {
            Some(true) => {
                println!("Certified Fourier and Gaussian replay contains the exact shell sum √2");
                Ok(())
            }
            _ => Err("quadratic Gaussian oracle did not certify the analytic shell at the requested precision"),
        };
    }
    if !values.is_empty() {
        return toy::run(&values);
    }
    demo()
}

fn demo() -> Result<(), &'static str> {
    let (mut net, curve, target) = fixture();
    let zero = curve.fe(0u8.into());
    let cuts = [0u8, 3, 28, 53].map(BigUint::from);
    let mut weights = |i| net.small_weight(i, -1, &cuts);
    let result = (0..=12)
        .find_map(|norm| witness(&mut weights, &zero, &[1, 5, 25], 0, norm))
        .ok_or("no nonzero sphere in the balanced radix-5 search range")?;
    let log: BigUint = (result.rem_euclid(53) as u32).into();
    if !curve.is_on_curve(&target) || curve.generator().scalar_mul(&log, &curve.a_fe()) != target {
        return Err("sphere witness failed the curve-group check");
    }
    println!("F47 exhaustive sphere oracle recovered and checked k={log}");
    if !binary::check_public_fields() || !prime::check_public_field() || !binary::check_binary_toy()
    {
        return Err("Certicom field point relation check failed");
    }
    if !tate::check_fixture()
        || !interpolate::check_fixture()
        || !shells::check_fixture()
        || !scalar_node::check_fixture()
        || !gaussian::check_fixture()
        || !precision::check_fixture()
        || !precision::check_doubling_fixture()
        || !precision::check_damped_filter()
        || !precision::check_window_reciprocal()
        || !confluent::check_fixture()
    {
        return Err("Tate, interpolation, shell, scalar-node or Gaussian check failed");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_all_published_target_weights() {
        let (mut net, curve, target) = fixture();
        assert!(curve.is_on_curve(&curve.generator()));
        assert!(curve.is_on_curve(&target));
        let cuts = [0u8, 3, 28, 53].map(BigUint::from);
        let hits: Vec<_> = (0..53)
            .filter_map(|i| {
                let v = net.small_weight(i, -1, &cuts);
                (!v.is_zero()).then_some((i, v.value))
            })
            .collect();
        assert_eq!(hits, vec![(17, 9u8.into())]);

        let periods: Vec<_> = (0..=53)
            .filter(|&i| !net.small_weight(i, 0, &cuts).is_zero())
            .collect();
        assert_eq!(periods, [0, 53]);
    }

    #[test]
    fn weight_support_matches_every_eligible_target_in_f47() {
        let (_, curve, _) = fixture();
        let p = curve.generator();
        let Point::Affine { x: px, y: py } = &p else {
            unreachable!()
        };
        let f = |n: u8| curve.fe(n.into());
        let r = f(44);
        let half = inverse(&f(2)).unwrap();
        let tangent = r.mul(&half);
        let cuts = [0u8, 3, 28, 53].map(BigUint::from);
        let mut target = p.clone();
        for k in 2..52 {
            target = target.add_vartime(&p, &curve.a_fe());
            let Point::Affine { x, y } = &target else {
                panic!("unexpected infinity")
            };
            let dx = x.sub(px);
            let dy = y.sub(py).sub(&tangent.mul(&dx));
            let mut net = Net::new(&r, &f(33), &f(28), &dx, &dy).unwrap();
            let hits: Vec<_> = (0..53)
                .filter(|&i| !net.small_weight(i, -1, &cuts).is_zero())
                .collect();
            assert_eq!(hits, [k]);
        }
    }

    #[test]
    fn regularized_x_can_vanish_away_from_the_relation() {
        let (mut net, _, _) = fixture();
        let e = BigInt::from(1);
        let w = net.entry((-&e, 0.into()));
        let regular_x = net
            .entry((0.into(), 0.into()))
            .mul(&net.entry(((-2).into(), 0.into())))
            .neg();
        let cuts = [0u8, 3, 28, 53].map(BigUint::from);
        assert!(!w.is_zero());
        assert!(regular_x.is_zero());
        assert!(net.small_weight(-1, 0, &cuts).is_zero());
    }

    #[test]
    fn certified_queries_drive_every_recovery_branch() {
        let (log, queries) = certified_demo().unwrap();
        assert_eq!(log, 17u8.into());
        assert!(queries > 3);
    }

    #[test]
    fn certified_queries_find_no_solution_in_independent_torsion() {
        let (a, b, (px, py), (qx, qy)) =
            cryptanalysis_suite::cryptanalysis::eds_net::find_full_torsion(1009, 7).unwrap();
        let curve = CurveParams {
            name: "full 7-torsion",
            p: 1009u16.into(),
            a: a.into(),
            b: b.into(),
            gx: px.into(),
            gy: py.into(),
            n: 7u8.into(),
            h: 1,
        };
        let base = curve.generator();
        let target = Point::Affine {
            x: curve.fe(qx.into()),
            y: curve.fe(qy.into()),
        };
        assert!((0u8..7).all(|i| base.scalar_mul(&i.into(), &curve.a_fe()) != target));
        let mut net = prime::chart(&curve, &base, &target).unwrap();
        let cuts = [0u8, 7].map(BigUint::from);
        let mut query = |powers: &[i128], center, norm| {
            Ok::<_, &'static str>(
                certified_weight_query(&mut net, &cuts, 1009, powers, center, norm)? != 0,
            )
        };
        // The balanced radix-3 two-digit box centered at 3 covers 0..6.
        for norm in 0..=2 {
            assert_eq!(witness_by(&mut query, &[1, 3], 3, norm), Ok(None));
        }
    }

    #[test]
    fn sphere_backtracking_checks_group_membership() {
        demo().unwrap();
    }
}
