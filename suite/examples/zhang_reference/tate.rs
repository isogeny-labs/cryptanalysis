//! Exact, truncated Tate lifts for the prime-field reference.
use super::{inverse, FieldElement, NetField};

#[derive(Clone, PartialEq, Debug)]
struct Series<F = FieldElement>(Vec<F>);

impl<F: NetField> Series<F> {
    fn constant(value: &F, degree: usize) -> Self {
        let mut coefficients = vec![value.cast_integer(&0u8.into()); degree + 1];
        coefficients[0] = value.clone();
        Self(coefficients)
    }

    fn integer(&self, value: i128) -> Self {
        let field = &self.0[0];
        let absolute = field.cast_integer(&value.unsigned_abs().into());
        Self::constant(
            &if value < 0 { absolute.neg() } else { absolute },
            self.0.len() - 1,
        )
    }

    fn add(&self, rhs: &Self) -> Self {
        Self(self.0.iter().zip(&rhs.0).map(|(a, b)| a.add(b)).collect())
    }

    fn sub(&self, rhs: &Self) -> Self {
        Self(self.0.iter().zip(&rhs.0).map(|(a, b)| a.sub(b)).collect())
    }

    fn mul(&self, rhs: &Self) -> Self {
        let mut result = self.integer(0);
        for (i, a) in self.0.iter().enumerate().filter(|(_, a)| !a.is_zero()) {
            for (j, b) in rhs.0.iter().take(self.0.len() - i).enumerate() {
                result.0[i + j] = result.0[i + j].add(&a.mul(b));
            }
        }
        result
    }

    fn scale(&self, n: i128) -> Self {
        let coefficient = self.integer(n).0.remove(0);
        Self(self.0.iter().map(|value| value.mul(&coefficient)).collect())
    }

    fn pow(&self, mut exponent: usize) -> Self {
        let mut value = self.integer(1);
        let mut base = self.clone();
        while exponent != 0 {
            if exponent & 1 != 0 {
                value = value.mul(&base);
            }
            exponent >>= 1;
            if exponent != 0 {
                base = base.mul(&base);
            }
        }
        value
    }

    fn inverse(&self) -> Option<Self> {
        let leading = self.0[0].inverse()?;
        let mut out = Self::constant(&leading, self.0.len() - 1);
        for k in 1..self.0.len() {
            let mut sum = self.0[0].sub(&self.0[0]);
            for i in 1..=k {
                sum = sum.add(&self.0[i].mul(&out.0[k - i]));
            }
            out.0[k] = leading.mul(&sum).neg();
        }
        Some(out)
    }
}

fn tate_coefficients<F: NetField>(t: &Series<F>) -> [Series<F>; 2] {
    let mut a4 = t.integer(0);
    let mut a6 = t.integer(0);
    // The implicit lift works with t(0)=0. Terms beyond the precision vanish.
    for a in 1..t.0.len() {
        let n = a as i128;
        let numerator = n.pow(3) * (5 + 7 * n.pow(2));
        debug_assert_eq!(numerator % 12, 0);
        let power = t.pow(a);
        let geometric = power.mul(&power.integer(1).sub(&power).inverse().unwrap());
        a4 = a4.sub(&geometric.scale(5 * n.pow(3)));
        a6 = a6.sub(&geometric.scale(numerator / 12));
    }
    [a4, a6]
}

fn tate_point<F: NetField>(u: &Series<F>, t: &Series<F>) -> Option<[Series<F>; 2]> {
    let pole = u.integer(1).sub(u).inverse()?;
    let mut x = u.mul(&pole.pow(2));
    let mut y = u.pow(2).mul(&pole.pow(3));
    let u_inv = u.inverse()?;
    for k in 1..t.0.len() {
        let power = t.pow(k);
        let geometric = power.mul(&power.integer(1).sub(&power).inverse()?);
        let pos = u.pow(k);
        let neg = u_inv.pow(k);
        let n = k as i128;
        x = x.add(&geometric.mul(&pos.add(&neg).sub(&u.integer(2))).scale(n));
        let y_term = pos
            .scale(n * (n - 1) / 2)
            .sub(&neg.scale(n * (n + 1) / 2))
            .add(&u.integer(n));
        y = y.add(&geometric.mul(&y_term));
    }
    Some([x, y])
}

struct Family<F = FieldElement> {
    coefficients: [Series<F>; 5],
    gamma: Series<F>,
    w: Series<F>,
    r: Series<F>,
    z: Series<F>,
    t: Series<F>,
}

impl<F: NetField + PartialEq> Family<F> {
    fn residual(&self) -> [Series<F>; 5] {
        let [a1, a2, a3, a4, a6] = &self.coefficients;
        let Self {
            gamma, w, r, z, t, ..
        } = self;
        let [t4, t6] = tate_coefficients(t);
        [
            a1.add(&w.scale(2)).sub(gamma),
            a2.sub(&w.mul(a1)).add(&r.scale(3)).sub(&w.pow(2)),
            a3.add(&r.mul(a1)).add(&z.scale(2)),
            a4.sub(&w.mul(a3))
                .add(&r.mul(a2).scale(2))
                .sub(&z.add(&r.mul(w)).mul(a1))
                .add(&r.pow(2).scale(3))
                .sub(&w.mul(z).scale(2))
                .sub(&gamma.pow(4).mul(&t4)),
            a6.add(&r.mul(a4))
                .add(&r.pow(2).mul(a2))
                .add(&r.pow(3))
                .sub(&z.mul(a3))
                .sub(&r.mul(z).mul(a1))
                .sub(&z.pow(2))
                .sub(&gamma.pow(6).mul(&t6)),
        ]
    }

    fn lift(input: &[F; 5], degree: usize) -> Self {
        let zero = Series::constant(&input[0].cast_integer(&0u8.into()), degree);
        let mut family = Self {
            coefficients: std::array::from_fn(|_| zero.clone()),
            gamma: zero.integer(1),
            w: zero.clone(),
            r: zero.clone(),
            z: zero.clone(),
            t: zero,
        };
        let one = family.gamma.0[0].clone();
        family.coefficients[0].0[0] = one.clone();
        if degree > 0 {
            family.coefficients[0].0[1] = input[0].sub(&one);
            for (series, value) in family.coefficients[1..4].iter_mut().zip(&input[1..4]) {
                series.0[1] = value.clone();
            }
            family.coefficients[4].0[1] = one.clone();
        }
        if degree > 1 {
            family.coefficients[4].0[2] = input[4].sub(&one);
        }

        // At S=0 the Jacobian is upper triangular with diagonal ±1.
        let c = |n: u8| one.cast_integer(&n.into());
        for k in 1..=degree {
            let [e0, e1, e2, e3, e4] = family.residual().map(|s| s.0[k].clone());
            let t = e4.neg();
            let z = e3.add(&c(5).mul(&t));
            let r = e2.add(&c(2).mul(&z)).neg();
            let w = e1.add(&c(3).mul(&r));
            let gamma = e0.add(&c(2).mul(&w));
            family.t.0[k] = t;
            family.z.0[k] = z;
            family.r.0[k] = r;
            family.w.0[k] = w;
            family.gamma.0[k] = gamma;
        }
        family
    }

    fn branch(&self, input_x: &F, nodal_u: &F) -> Option<[Series<F>; 3]> {
        let degree = self.t.0.len() - 1;
        let one = nodal_u.cast_integer(&1u8.into());
        let delta = one.sub(nodal_u);
        let nodal_x = nodal_u.mul(&delta.mul(&delta).inverse()?);
        let jacobian = one.add(nodal_u).mul(&delta.pow(&3u8.into()).inverse()?);
        let jacobian_inv = jacobian.inverse()?;
        let mut x = Series::constant(&nodal_x, degree);
        if degree > 0 {
            x.0[1] = input_x.sub(&nodal_x);
        }
        let mut u = Series::constant(nodal_u, degree);
        for k in 1..=degree {
            let [tx, _] = tate_point(&u, &self.t)?;
            let actual = self.gamma.pow(2).mul(&tx).add(&self.r);
            u.0[k] = x.0[k].sub(&actual.0[k]).mul(&jacobian_inv);
        }
        let [tx, ty] = tate_point(&u, &self.t)?;
        let scaled_x = self.gamma.pow(2).mul(&tx);
        let actual_x = scaled_x.add(&self.r);
        let actual_y = self
            .gamma
            .pow(3)
            .mul(&ty)
            .add(&self.w.mul(&scaled_x))
            .add(&self.z);
        debug_assert!(x == actual_x);
        Some([actual_x, actual_y, u])
    }
}

fn signed_pow<F: NetField>(base: &Series<F>, exponent: i64) -> Option<Series<F>> {
    let magnitude = usize::try_from(exponent.unsigned_abs()).ok()?;
    if exponent < 0 {
        Some(base.inverse()?.pow(magnitude))
    } else {
        Some(base.pow(magnitude))
    }
}

/// The unit product in the Jacobi triple product, with the factor 1-Z
/// removed. All factors have constant coefficient one.
fn theta_unit<F: NetField>(z: &Series<F>, t: &Series<F>) -> Option<Series<F>> {
    let mut result = z.integer(1);
    let z_inv = z.inverse()?;
    for a in 1..t.0.len() {
        let power = t.pow(a);
        result = result
            .mul(&z.integer(1).sub(&power))
            .mul(&z.integer(1).sub(&power.mul(z)))
            .mul(&z.integer(1).sub(&power.mul(&z_inv)));
    }
    Some(result)
}

fn theta<F: NetField>(z: &Series<F>, t: &Series<F>) -> Option<Series<F>> {
    Some(z.integer(1).sub(z).mul(&theta_unit(z, t)?))
}

/// Evaluate Θ(Z^b,t)/Θ(Z,t) by cancelling the linear factor symbolically.
/// This stays defined even at Z=1.
fn theta_ratio<F: NetField>(z: &Series<F>, t: &Series<F>, b: usize) -> Option<Series<F>> {
    let mut geometric = z.integer(0);
    for _ in 0..b {
        geometric = geometric.mul(z).add(&z.integer(1));
    }
    Some(
        geometric
            .mul(&theta_unit(&z.pow(b), t)?)
            .mul(&theta_unit(z, t)?.inverse()?),
    )
}

/// Compute the unique nonzero piece of the telescoping slope partition.
/// Endpoints are compared as integers so equality has the paper's convention.
fn cone_piece(nu: i64, k: i64, radix: i64, levels: u32, precision: i64) -> Option<(u32, i128)> {
    if precision <= 0 || radix <= 1 || (nu >= 0) == (k < 0) {
        return None;
    }
    let scale = 8 * i128::from(precision) * i128::from(nu);
    let boundary = 2 * i128::from(k) + 1;
    let base = i128::from(radix);
    let mut power = 1i128;
    let mut previous = nu >= 0;
    for j in 0..=levels {
        let next = scale >= power.checked_mul(boundary)?;
        if previous != next {
            return Some((j, i128::from(previous) - i128::from(next)));
        }
        previous = next;
        if j < levels {
            power = power.checked_mul(base)?.checked_mul(base)?;
        }
    }
    let last = k < 0;
    (previous != last).then_some((levels + 1, i128::from(previous) - i128::from(last)))
}

// Integral signed-cone expansion of Λ(t)Θ(Z^b,t)/Θ(Z,t).
// Independent enumeration keeps the ν=0 reflection paired before evaluating Z.
fn cone_ratio<F: NetField>(z: &Series<F>, t: &Series<F>, b: i64) -> Option<Series<F>> {
    let precision = i64::try_from(t.0.len() - 1).ok()?;
    let triangular = |i: i64| i * (i - 1) / 2;
    let mut result = z.integer(0);
    let mut accumulate = |l: i64, nu: i64, k: i64, sign: i128| -> Option<()> {
        let degree = triangular(l) + triangular(nu + 1) + nu * k;
        if degree > precision {
            return Some(());
        }
        let parity = if (l + nu).rem_euclid(2) == 0 { 1 } else { -1 };
        let term = t.pow(degree as usize).mul(&signed_pow(z, b * l + k)?);
        result = result.add(&term.scale(sign * parity));
        Some(())
    };

    for j in 0..=precision + 1 {
        if triangular(-j) > precision {
            break;
        }
        for k in 0..b * (2 * j + 1) {
            accumulate(-j, 0, k, 1)?;
        }
    }
    for l in -(precision + 1)..=precision + 1 {
        let exponent_l = triangular(l);
        if exponent_l > precision {
            continue;
        }
        for nu in -(precision + 1)..=precision + 1 {
            if nu == 0 {
                continue;
            }
            let remaining = precision - exponent_l - triangular(nu + 1);
            if remaining < 0 {
                continue;
            }
            if nu > 0 {
                for k in 0..=remaining / nu {
                    let (_, sign) = cone_piece(nu, k, 5, 2, precision)?;
                    accumulate(l, nu, k, sign)?;
                }
            } else {
                for k_abs in 1..=remaining / -nu {
                    let (_, sign) = cone_piece(nu, -k_abs, 5, 2, precision)?;
                    accumulate(l, nu, -k_abs, sign)?;
                }
            }
        }
    }
    Some(result)
}

struct TateNet<'a, F> {
    u: &'a Series<F>,
    v: &'a Series<F>,
    t: &'a Series<F>,
    scale: Series<F>,
    anchor_u: Series<F>,
    anchor_v: Series<F>,
    anchor_uv: Series<F>,
}

impl<'a, F: NetField> TateNet<'a, F> {
    fn new(u: &'a Series<F>, v: &'a Series<F>, family: &'a Family<F>) -> Option<Self> {
        let t = &family.t;
        let mut lambda = t.integer(1);
        for a in 1..t.0.len() {
            lambda = lambda.mul(&t.integer(1).sub(&t.pow(a)).pow(3));
        }
        Some(Self {
            u,
            v,
            t,
            scale: family.gamma.mul(&lambda),
            anchor_u: theta(u, t)?,
            anchor_v: theta(v, t)?,
            anchor_uv: theta(&u.mul(v), t)?,
        })
    }

    fn factors(&self, i: i64, j: i64) -> Option<(Series<F>, Series<F>)> {
        let z = signed_pow(self.u, i)?.mul(&signed_pow(self.v, j)?);
        let d = i * i + j * j - i * j;
        let factor = signed_pow(&self.scale, d - 1)?
            .mul(&signed_pow(self.u, i * (i - 1) / 2)?)
            .mul(&signed_pow(self.v, j * (j - 1) / 2)?)
            .mul(&signed_pow(&self.anchor_u, -(i * i - i * j))?)
            .mul(&signed_pow(&self.anchor_v, -(j * j - i * j))?)
            .mul(&signed_pow(&self.anchor_uv, -(i * j))?);
        Some((z, factor))
    }

    fn entry(&self, i: i64, j: i64) -> Option<Series<F>> {
        let (z, factor) = self.factors(i, j)?;
        Some(factor.mul(&theta(&z, self.t)?))
    }

    fn quotient(&self, i: i64, j: i64, b: usize) -> Option<Series<F>> {
        let index = i64::try_from(b).ok()?;
        let (z, factor) = self.factors(i, j)?;
        let (_, multiple) = self.factors(i.checked_mul(index)?, j.checked_mul(index)?)?;
        Some(
            multiple
                .mul(&factor.inverse()?)
                .mul(&theta_ratio(&z, self.t, b)?),
        )
    }
}

fn check_net_formula<F: NetField + PartialEq>(
    family: &Family<F>,
    u: &Series<F>,
    v: &Series<F>,
) -> Option<bool> {
    let net = TateNet::new(u, v, family)?;
    let one = u.integer(1);
    let w = |i, j| net.entry(i, j);
    let quotient = net.quotient(1, -1, 3)?;
    let mut lambda = family.t.integer(1);
    for n in 1..family.t.0.len() {
        lambda = lambda.mul(&family.t.integer(1).sub(&family.t.pow(n)).pow(3));
    }
    // Compare the signed form against the triple product for an ordinary
    // argument and at Z=1, where a raw theta quotient would divide by zero.
    for z in [u.mul(&v.inverse()?), one.clone()] {
        if cone_ratio(&z, &family.t, 3)? != lambda.mul(&theta_ratio(&z, &family.t, 3)?) {
            return Some(false);
        }
    }
    // A Ward identity, with normalized anchors at (1,0), (0,1), (1,1).
    let lhs = w(3, 2)?.mul(&w(1, 0)?).mul(&w(1, 0)?.pow(2));
    let rhs = w(3, 1)?
        .mul(&w(1, 1)?)
        .mul(&w(1, 1)?.pow(2))
        .sub(&w(2, 1)?.mul(&w(0, 1)?).mul(&w(2, 1)?.pow(2)));
    Some(
        w(1, 0)? == one
            && w(0, 1)? == one
            && w(1, 1)? == one
            && lhs == rhs
            && w(1, -1)?.mul(&quotient) == w(3, -3)?
            && net.quotient(0, 0, 3)? == u.integer(3),
    )
}

/// Assemble one rank-two value over the four branch choices. The caller
/// supplies a denominator-clearing series and the branch evaluator.
fn assemble(
    branches: &[[[Series; 3]; 2]; 2],
    ordinates: &[FieldElement; 2],
    clear_denominators: &Series,
    mut evaluate: impl FnMut(&Series, &Series) -> Option<Series>,
) -> Option<Series> {
    let mut projections = Vec::with_capacity(2);
    for (options, ordinate) in branches.iter().zip(ordinates) {
        let constant = Series::constant(ordinate, clear_denominators.0.len() - 1);
        let forward = options[0][1].sub(&options[1][1]).inverse()?;
        let first = constant.sub(&options[1][1]).mul(&forward);
        let second = constant.sub(&options[0][1]).mul(&forward).scale(-1);
        projections.push([first, second]);
    }
    let mut out = clear_denominators.integer(0);
    for p in 0..2 {
        for q in 0..2 {
            let product = clear_denominators
                .mul(&projections[0][p])
                .mul(&projections[1][q]);
            out = out.add(&product.mul(&evaluate(&branches[0][p][2], &branches[1][q][2])?));
        }
    }
    Some(out)
}

fn check_specialization(family: &Family) -> Option<bool> {
    let f = |n: u8| FieldElement::new(n.into(), family.t.0[0].modulus.clone());
    let branches = |x: u8, u: u8| -> Option<_> {
        let u = f(u);
        Some([
            family.branch(&f(x), &u)?,
            family.branch(&f(x), &inverse(&u)?)?,
        ])
    };
    let branches = [branches(0, 3)?, branches(26, 2)?];
    let ordinates = [f(0), f(43)];
    let one = family.t.integer(1);
    let eval_at_one = |series: Series| {
        series
            .0
            .iter()
            .fold(f(0), |sum, coefficient| sum.add(coefficient))
    };

    // Both entries are polynomial in the curve coefficients and ordinates
    // after the tangent-coordinate change. The degree-six series contains
    // all coefficients for these two input polynomials.
    let first = assemble(&branches, &ordinates, &one, |u, v| {
        TateNet::new(u, v, family)?.entry(2, 0)
    })?;
    let second = assemble(&branches, &ordinates, &one, |u, v| {
        TateNet::new(u, v, family)?.entry(-2, 1)
    })?;
    let expected = f(28).mul(&f(43).add(&f(44).mul(&f(26))).add(&f(28))).neg();
    Some(eval_at_one(first) == f(28) && eval_at_one(second) == expected)
}

/// A complete low-degree specialization of one term of the gate weight.
/// Taking M=3 and a rank-one index 0 or -1 reduces the polynomial degree
/// enough that no large degree bound or numerical reconstruction is needed.
fn check_order_three_gate() -> Option<bool> {
    let f = |n: u8| FieldElement::new(n.into(), 13u8.into());
    // On y²=x³+1, P=(0,1) has order three. Q=(2,3) is a second chart anchor.
    let family = Family::lift(&[f(0), f(0), f(0), f(0), f(1)], 6);
    let points = [[f(0), f(1)], [f(2), f(3)]];
    let branches = |x: &FieldElement, nodal: &FieldElement| -> Option<_> {
        Some([
            family.branch(x, nodal)?,
            family.branch(x, &inverse(nodal)?)?,
        ])
    };
    let branches = [
        branches(&points[0][0], &f(2))?,
        branches(&points[1][0], &f(3))?,
    ];
    let ordinates = [points[0][1].clone(), points[1][1].clone()];
    let gate = |i| {
        assemble(&branches, &ordinates, &family.t.integer(1), |u, v| {
            let net = TateNet::new(u, v, &family)?;
            Some(net.quotient(i, 0, 3)?.mul(&net.entry(3 * i + 2, 0)?))
        })
        .map(|series| series.0.iter().fold(f(0), |sum, c| sum.add(c)))
    };
    Some(gate(0)? == f(6) && gate(-1)?.is_zero())
}

pub(super) fn check_extension<F: NetField + PartialEq>(
    equation: &[F; 5],
    x: &F,
    y: &F,
    nodal: &F,
) -> bool {
    let family = Family::lift(equation, 4);
    let Some([_, _, u]) = family.branch(x, nodal) else {
        return false;
    };
    let Some([_, _, v]) = family.branch(y, &nodal.mul(nodal)) else {
        return false;
    };
    family
        .residual()
        .iter()
        .all(|s| s.0.iter().all(NetField::is_zero))
        && check_net_formula(&family, &u, &v) == Some(true)
}

/// Check both branches against the deformed curve equation coefficientwise.
pub(super) fn check_fixture() -> bool {
    let modulus = 47u8.into();
    let f = |n: u8| FieldElement::new(n.into(), num_bigint::BigUint::clone(&modulus));
    let input = [f(44), f(33), f(28), f(0), f(0)];
    let family = Family::lift(&input, 6);
    if family.t.0[1] != f(46)
        || family
            .residual()
            .iter()
            .any(|s| s.0.iter().any(|c| !c.is_zero()))
    {
        return false;
    }
    let u = f(2);
    let (Some([x, y, v]), Some([other_x, other_y, _])) = (
        family.branch(&f(26), &u),
        family.branch(&f(26), &inverse(&u).unwrap()),
    ) else {
        return false;
    };
    let Some([_, _, u]) = family.branch(&f(0), &f(3)) else {
        return false;
    };
    if check_net_formula(&family, &u, &v) != Some(true)
        || check_specialization(&family) != Some(true)
        || check_order_three_gate() != Some(true)
    {
        return false;
    }
    let [a1, a2, a3, a4, a6] = &family.coefficients;
    let trace = a1.mul(&x).add(a3);
    let lhs = y.pow(2).add(&trace.mul(&y));
    let rhs = x.pow(3).add(&a2.mul(&x.pow(2))).add(&a4.mul(&x)).add(a6);
    lhs == rhs && x == other_x && y != other_y && y.add(&other_y).add(&trace) == x.integer(0)
}

#[cfg(test)]
mod tests {
    #[test]
    fn slope_partition_retains_the_original_signed_support() {
        for nu in -32..=32 {
            for k in -32..=32 {
                let expected = i128::from(nu >= 0) - i128::from(k < 0);
                let piece = super::cone_piece(nu, k, 5, 3, 67);
                assert_eq!(piece.map_or(0, |(_, sign)| sign), expected);
                if nu == 0 && k >= 0 {
                    assert_eq!(piece, Some((0, 1)));
                }
            }
        }
    }

    #[test]
    fn lifts_both_tate_branches_through_degree_six() {
        assert!(super::check_fixture());
    }
}
