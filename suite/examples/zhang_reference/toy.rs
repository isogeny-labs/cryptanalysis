//! Coordinate-only interface to the exhaustive odd-block reference.
use super::{inverse, prime, square, witness, BigUint, CurveParams, FieldElement, Net, Point};
use cryptanalysis_suite::cryptanalysis::{
    ai_schoof::count_points_small, pohlig_hellman::crt_combine,
};
use cryptanalysis_suite::highgenus::fp::is_prime_u64;
use num_traits::ToPrimitive;

const MAX_ANNIHILATOR: u64 = 2_048;

fn least_order(curve: &CurveParams, p: &Point, mut multiple: u64) -> u64 {
    let mut factor = 2;
    let mut unfactored = multiple;
    while factor * factor <= unfactored {
        if unfactored.is_multiple_of(factor) {
            while unfactored.is_multiple_of(factor) {
                unfactored /= factor;
            }
            while multiple.is_multiple_of(factor)
                && p.scalar_mul(&(multiple / factor).into(), &curve.a_fe()) == Point::Infinity
            {
                multiple /= factor;
            }
        }
        factor += 1;
    }
    while unfactored > 1
        && multiple.is_multiple_of(unfactored)
        && p.scalar_mul(&(multiple / unfactored).into(), &curve.a_fe()) == Point::Infinity
    {
        multiple /= unfactored;
    }
    multiple
}

fn search_interval(net: &mut Net, cuts: &[BigUint], y: i128, lo: u64, hi: u64) -> Option<u64> {
    if hi < lo {
        return None;
    }
    let mut powers = Vec::new();
    let mut width = 1i128;
    while width <= i128::from(hi - lo) {
        powers.push(width);
        width *= 3;
    }
    let (lo, hi) = (i128::from(lo), i128::from(hi));
    let center = (lo + hi) / 2;
    let zero = net.row0[0].clone();
    let mut weights = |index| {
        if (lo..=hi).contains(&index) {
            net.small_weight(index, y, cuts)
        } else {
            zero.clone()
        }
    };
    (0..=powers.len() as u32)
        .find_map(|norm| witness(&mut weights, &zero, &powers, center, norm))
        .map(|index| index as u64)
}

fn solve_odd(
    curve: &CurveParams,
    p: &Point,
    target: &Point,
    annihilator: u64,
) -> Result<(u64, Option<u64>), &'static str> {
    if annihilator == 0
        || annihilator > MAX_ANNIHILATOR
        || annihilator.is_multiple_of(2)
        || BigUint::from(annihilator) % &curve.p == BigUint::from(0u8)
    {
        return Err("M must be odd, coprime to p and at most 2048 for this exhaustive reference");
    }
    let a = curve.a_fe();
    if !curve.is_on_curve(p) || !curve.is_on_curve(target) {
        return Err("point is off the curve");
    }
    if p.scalar_mul(&annihilator.into(), &a) != Point::Infinity {
        return Err("M does not annihilate the base");
    }
    if *p == Point::Infinity {
        return Ok((1, (*target == Point::Infinity).then_some(0)));
    }
    let twice = p.double(&a);
    if twice == p.neg() {
        return Ok((
            3,
            [(0, Point::Infinity), (1, p.clone()), (2, twice)]
                .into_iter()
                .find_map(|(k, point)| (point == *target).then_some(k)),
        ));
    }
    let mut order_net = prime::chart(curve, p, &twice).ok_or("base cannot seed the net chart")?;
    let cuts = [0u8.into(), annihilator.into()];
    // Multiple periods may cancel on a sphere, so split the interval until
    // a query has a witness. The single-element interval {M} has nonzero weight.
    let period = find_period(&mut order_net, &cuts, 1, annihilator)
        .ok_or("the annihilator has no nonzero order weight")?;
    if p.scalar_mul(&period.into(), &a) != Point::Infinity {
        return Err("order weight produced a point that is not infinity");
    }
    let order = least_order(curve, p, period);

    if target.scalar_mul(&annihilator.into(), &a) != Point::Infinity {
        return Ok((order, None));
    }
    let log = if *target == Point::Infinity {
        Some(0)
    } else if target == p {
        Some(1)
    } else if *target == p.neg() {
        Some(order - 1)
    } else {
        let mut net = prime::chart(curve, p, target).ok_or("target cannot seed the net chart")?;
        search_interval(&mut net, &cuts, -1, 0, order - 1)
    };
    if log.is_some_and(|k| p.scalar_mul(&k.into(), &a) != *target) {
        return Err("sphere witness failed the curve-group check");
    }
    Ok((order, log))
}

fn find_period(net: &mut Net, cuts: &[BigUint], lo: u64, hi: u64) -> Option<u64> {
    if let Some(period) = search_interval(net, cuts, 0, lo, hi) {
        return Some(period);
    }
    if lo == hi {
        return None;
    }
    let midpoint = lo + (hi - lo) / 2;
    find_period(net, cuts, lo, midpoint).or_else(|| find_period(net, cuts, midpoint + 1, hi))
}

fn walk_primary(curve: &CurveParams, p: &Point, q: &Point, block: u64) -> (u64, Option<u64>) {
    let mut current = Point::Infinity;
    let mut hit = None;
    let coefficient = curve.a_fe();
    for k in 0..block {
        if current == *q && hit.is_none() {
            hit = Some(k);
        }
        current = current.add_vartime(p, &coefficient);
        if current == Point::Infinity {
            return (k + 1, hit);
        }
    }
    unreachable!("the group cardinality annihilates each primary component")
}

/// Coefficient of w in a Miller function at infinity, with leading monomial
/// removed. The local parameter is w=x/y on the short equation.
fn slope_coefficient(curve: &CurveParams, left: &Point, right: &Point) -> Option<FieldElement> {
    let (Point::Affine { x, y }, Point::Affine { x: u, y: v }) = (left, right) else {
        return Some(curve.fe(0u8.into()));
    };
    if x == u {
        if y != v || y.is_zero() {
            return Some(curve.fe(0u8.into()));
        }
        let numerator = curve.fe(3u8.into()).mul(&square(x)).add(&curve.a_fe());
        Some(numerator.mul(&inverse(&y.add(y))?).neg())
    } else {
        Some(v.sub(y).mul(&inverse(&u.sub(x))?).neg())
    }
}

fn differential(curve: &CurveParams, point: &Point) -> Option<FieldElement> {
    let mut coefficient = curve.fe(0u8.into());
    let a = curve.a_fe();
    let mut multiple = Point::Infinity;
    for bit in (0..curve.p.bits()).rev() {
        coefficient = coefficient
            .add(&coefficient)
            .add(&slope_coefficient(curve, &multiple, &multiple)?);
        multiple = multiple.double(&a);
        if curve.p.bit(bit) {
            coefficient = coefficient.add(&slope_coefficient(curve, &multiple, point)?);
            multiple = multiple.add_vartime(point, &a);
        }
    }
    (multiple == Point::Infinity).then_some(coefficient)
}

fn characteristic_component(
    curve: &CurveParams,
    base: &Point,
    target: &Point,
    p: u64,
) -> Result<(u64, Option<u64>), &'static str> {
    if *base == Point::Infinity {
        return Ok((1, (*target == Point::Infinity).then_some(0)));
    }
    let denominator = differential(curve, base)
        .and_then(|value| inverse(&value))
        .ok_or("nonzero base must have an invertible differential coefficient")?;
    let Some(value) = differential(curve, target) else {
        return Ok((p, None));
    };
    let residue = value.mul(&denominator).value;
    if base.scalar_mul(&residue, &curve.a_fe()) != *target {
        return Ok((p, None));
    }
    Ok((p, residue.to_u64()))
}

fn solve_toy(curve: &CurveParams, target: &Point) -> Result<(u64, Option<u64>), &'static str> {
    let p = curve
        .p
        .to_u64()
        .ok_or("toy point count requires p at most 2048")?;
    if p > MAX_ANNIHILATOR {
        return Err("toy point count requires p at most 2048");
    }
    let base = curve.generator();
    if !curve.is_on_curve(&base) || !curve.is_on_curve(target) {
        return Err("point is off the curve");
    }
    let a = curve.a.to_u64().ok_or("noncanonical a")?;
    let b = curve.b.to_u64().ok_or("noncanonical b")?;
    let cardinality = count_points_small(p, a, b);
    let mut odd = cardinality;
    let mut components = Vec::new();
    for prime in [2, p] {
        let mut block = 1;
        while odd.is_multiple_of(prime) {
            odd /= prime;
            block *= prime;
        }
        if block > 1 {
            components.push((block, prime));
        }
    }
    if odd > 1 {
        components.push((odd, 0));
    }
    let coefficient = curve.a_fe();
    let mut combined_order = 1;
    let mut residues = Vec::new();
    let mut found = true;
    for (block, primary) in components {
        let projection = BigUint::from(cardinality / block);
        let projected_base = base.scalar_mul(&projection, &coefficient);
        let projected_target = target.scalar_mul(&projection, &coefficient);
        let (order, result) = match primary {
            0 => solve_odd(curve, &projected_base, &projected_target, block)?,
            characteristic if characteristic == p && block == p => {
                characteristic_component(curve, &projected_base, &projected_target, p)?
            }
            _ => walk_primary(curve, &projected_base, &projected_target, block),
        };
        combined_order *= order;
        if let Some(k) = result {
            if order > 1 {
                residues.push((BigUint::from(order), BigUint::from(k)));
            }
        } else {
            found = false;
        }
    }
    if !found {
        return Ok((combined_order, None));
    }
    let log = if residues.is_empty() {
        0
    } else {
        crt_combine(&residues)
            .and_then(|n| n.to_u64())
            .ok_or("CRT failed")?
            % combined_order
    };
    if base.scalar_mul(&log.into(), &coefficient) != *target {
        return Err("combined logarithm failed the curve-group check");
    }
    Ok((combined_order, Some(log)))
}

pub(super) fn run(args: &[String]) -> Result<(), &'static str> {
    let values: Vec<u64> = args
        .iter()
        .map(|arg| arg.parse())
        .collect::<Result<_, _>>()
        .map_err(|_| "expected decimal integers")?;
    let [p, a, b, px, py, qx, qy, optional @ ..] = values.as_slice() else {
        return Err("usage: zhang_reference P A B PX PY QX QY [M]");
    };
    if optional.len() > 1 {
        return Err("usage: zhang_reference P A B PX PY QX QY [M]");
    }
    let (p, a, b, px, py, qx, qy) = (*p, *a, *b, *px, *py, *qx, *qy);
    if p <= 3 || !is_prime_u64(p) || values[1..7].iter().any(|&v| v >= p) {
        return Err("P must be a prime above three and all coordinates and coefficients canonical");
    }
    let curve = CurveParams {
        name: "toy input",
        p: p.into(),
        a: a.into(),
        b: b.into(),
        gx: px.into(),
        gy: py.into(),
        n: optional.first().copied().unwrap_or(0).into(),
        h: 1,
    };
    let field_a = curve.a_fe();
    if curve
        .fe(4u8.into())
        .mul(&square(&field_a).mul(&field_a))
        .add(
            &curve
                .fe(27u8.into())
                .mul(&square(&curve.fe(curve.b.clone()))),
        )
        .is_zero()
    {
        return Err("curve discriminant is zero");
    }
    let q = Point::Affine {
        x: curve.fe(qx.into()),
        y: curve.fe(qy.into()),
    };
    let (order, log) = match optional {
        [m] => solve_odd(&curve, &curve.generator(), &q, *m)?,
        _ => solve_toy(&curve, &q)?,
    };
    match log {
        Some(k) => println!("order {order}, logarithm {k}"),
        None => println!("order {order}, no logarithm"),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovers_order_and_log_from_f47_coordinates() {
        let (_, curve, q) = super::super::fixture();
        assert_eq!(
            solve_odd(&curve, &curve.generator(), &q, 53),
            Ok((53, Some(17)))
        );
        assert_eq!(
            solve_odd(&curve, &curve.generator(), &q, 159),
            Ok((53, Some(17)))
        );
        assert_eq!(
            solve_odd(&curve, &curve.generator(), &q.neg(), 53),
            Ok((53, Some(36)))
        );
        assert_eq!(
            solve_odd(&curve, &curve.generator(), &q, 55),
            Err("M does not annihilate the base")
        );
    }

    #[test]
    fn counts_points_and_reassembles_primary_components() {
        let curve = CurveParams {
            name: "toy mixed order",
            p: 97u8.into(),
            a: 2u8.into(),
            b: 3u8.into(),
            gx: 0u8.into(),
            gy: 10u8.into(),
            n: 0u8.into(),
            h: 1,
        };
        let q = curve.generator().scalar_mul(&17u8.into(), &curve.a_fe());
        assert_eq!(solve_toy(&curve, &q), Ok((50, Some(17))));
        let mut anomalous = curve.clone();
        anomalous.p = 5u8.into();
        anomalous.a = 3u8.into();
        anomalous.b = 2u8.into();
        anomalous.gx = 1u8.into();
        anomalous.gy = 1u8.into();
        let q = anomalous
            .generator()
            .scalar_mul(&3u8.into(), &anomalous.a_fe());
        assert_eq!(solve_toy(&anomalous, &q), Ok((5, Some(3))));
    }

    #[test]
    fn reports_absence_in_the_same_odd_torsion() {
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
        let q = Point::Affine {
            x: curve.fe(qx.into()),
            y: curve.fe(qy.into()),
        };
        assert_eq!(solve_odd(&curve, &curve.generator(), &q, 7), Ok((7, None)));
    }
}
