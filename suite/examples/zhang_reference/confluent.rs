//! Direct evaluation of a bounded signed elliptic-net index by the confluent
//! determinant in Section 3 of the original preprint. It provides an
//! independent check of the faster two-row Ward recurrence.

use super::{BigUint, NetField};

type Affine<F> = (F, F);

struct Equation<F> {
    a1: F,
    a2: F,
    a3: F,
    a4: F,
    a6: F,
}

fn multiply<F: NetField>(lhs: &[F], rhs: &[F], zero: &F) -> Vec<F> {
    let mut result = vec![zero.clone(); lhs.len()];
    for (i, x) in lhs.iter().enumerate() {
        for (j, y) in rhs.iter().take(lhs.len() - i).enumerate() {
            result[i + j] = result[i + j].add(&x.mul(y));
        }
    }
    result
}

fn determinant<F: NetField>(mut matrix: Vec<Vec<F>>, anchor: &F) -> Option<F> {
    let mut product = anchor.cast_integer(&1u8.into());
    let zero = anchor.cast_integer(&0u8.into());
    for i in 0..matrix.len() {
        let Some(pivot) = (i..matrix.len()).find(|&j| !matrix[j][i].is_zero()) else {
            return Some(zero);
        };
        if pivot != i {
            matrix.swap(i, pivot);
            product = product.neg();
        }
        let scale = matrix[i][i].inverse()?;
        product = product.mul(&matrix[i][i]);
        let row = matrix[i].clone();
        for target in &mut matrix[i + 1..] {
            let multiplier = target[i].mul(&scale);
            for (entry, coefficient) in target[i + 1..].iter_mut().zip(&row[i + 1..]) {
                *entry = entry.sub(&coefficient.mul(&multiplier));
            }
        }
    }
    Some(product)
}

/// Return the first `count` coefficients of the ordinate at either lift
/// above X=x+w, along with the ordinate derivative at the chosen point.
fn jets<F: NetField>(
    equation: &Equation<F>,
    point: &Affine<F>,
    positive: bool,
    count: usize,
) -> Option<(Vec<F>, F)> {
    let (x, y) = point;
    let c = |n: u8| x.cast_integer(&n.into());
    let Equation { a1, a2, a3, a4, a6 } = equation;
    let x2 = x.mul(x);
    let l = a1.mul(x).add(a3);
    let rhs = x2.mul(x).add(&a2.mul(&x2)).add(&a4.mul(x)).add(a6);
    if !y.mul(&y.add(&l)).sub(&rhs).is_zero() {
        return None;
    }
    let y0 = if positive { y.clone() } else { y.add(&l).neg() };
    let z = c(2).mul(&y0).add(&l);
    let inverse_z = z.inverse()?;
    let rhs = [
        c(0),
        c(3).mul(&x2).add(&c(2).mul(&a2.mul(x))).add(a4),
        c(3).mul(x).add(a2),
        c(1),
    ];
    let mut result = vec![y0];
    for k in 1..count {
        let mut value = rhs.get(k).cloned().unwrap_or_else(|| c(0));
        value = value.sub(&a1.mul(&result[k - 1]));
        for j in 1..k {
            value = value.sub(&result[j].mul(&result[k - j]));
        }
        result.push(value.mul(&inverse_z));
    }
    Some((result, z))
}

fn evaluate<F: NetField>(equation: &Equation<F>, points: &[Affine<F>], index: &[i32]) -> Option<F> {
    if points.len() != index.len() {
        return None;
    }
    let degree: usize = index
        .iter()
        .try_fold(0usize, |sum, n| sum.checked_add(n.unsigned_abs() as usize))?;
    // Large indices should use recurrence or Tate formulas. This reference
    // materializes the square matrix and is bounded for quick conformance tests.
    if degree == 0 {
        return Some(equation.a1.cast_integer(&0u8.into()));
    }
    if degree > 128 {
        return None;
    }
    let zero = equation.a1.cast_integer(&0u8.into());
    let one = equation.a1.cast_integer(&1u8.into());
    let mut prefactor = one.clone();
    let mut denominator = one.clone();
    let mut matrix = Vec::with_capacity(degree);
    for (i, ((x, y), &n)) in points.iter().zip(index).enumerate() {
        if n == 0 {
            continue;
        }
        let count = n.unsigned_abs() as usize;
        let (ordinate, z) = jets(equation, &(x.clone(), y.clone()), n > 0, count)?;
        let mut abscissa = vec![zero.clone(); count];
        abscissa[0] = x.clone();
        if count > 1 {
            abscissa[1] = one.clone();
        }
        let mut power = vec![zero.clone(); count];
        power[0] = one.clone();
        let mut columns = Vec::with_capacity(degree);
        columns.push(power.clone());
        for k in 1..degree {
            if k % 2 == 1 {
                power = multiply(&power, &abscissa, &zero);
                columns.push(power.clone());
            } else {
                // k=2 corresponds to the monomial y, k=4 to xy.
                let x_power = if k == 2 { 0 } else { k - 3 };
                columns.push(multiply(&columns[x_power], &ordinate, &zero));
            }
        }
        matrix.extend((0..count).map(|h| columns.iter().map(|column| column[h].clone()).collect()));
        let mut later = 0;
        for j in i + 1..points.len() {
            let next = index[j];
            if next == 0 {
                continue;
            }
            let cross = points[j].0.sub(x);
            if cross.is_zero() {
                return None;
            }
            let size = next.unsigned_abs() as usize;
            later += size;
            if next.signum() == n.signum() {
                denominator = denominator.mul(&cross.pow(&BigUint::from(count * size)));
            }
        }
        let h = count * (count - 1) / 2;
        let signed_vertical = z.neg();
        prefactor = prefactor.mul(&signed_vertical.pow(&BigUint::from(h)));
        if (h + usize::from(n < 0) * count * (degree + later)) % 2 == 1 {
            prefactor = prefactor.neg();
        }
    }
    Some(
        determinant(matrix, &one)?
            .mul(&prefactor)
            .mul(&denominator.inverse()?),
    )
}

pub(super) fn check_fixture() -> bool {
    let (mut ward, curve, q) = super::fixture();
    let p = curve.generator();
    let coefficient = curve.a_fe();
    let (p, q) = match (p, q) {
        (super::Point::Affine { x, y }, super::Point::Affine { x: u, y: v }) => ((x, y), (u, v)),
        _ => return false,
    };
    // The short chart and the translated tangent chart use the same net
    // gauge, because translation and tangent subtraction have scale one.
    let equation = Equation {
        a1: curve.fe(0u8.into()),
        a2: curve.fe(0u8.into()),
        a3: curve.fe(0u8.into()),
        a4: coefficient.clone(),
        a6: curve.fe(curve.b.clone()),
    };
    let points = [p.clone(), q];
    for i in -3..=3 {
        for j in -3..=3 {
            if evaluate(&equation, &points, &[i, j]) != Some(ward.entry((i.into(), j.into()))) {
                return false;
            }
        }
    }

    let p_point = super::Point::Affine {
        x: p.0.clone(),
        y: p.1.clone(),
    };
    let twice = p_point.double(&coefficient);
    let three = twice.add_vartime(&p_point, &coefficient);
    let (super::Point::Affine { x: x2, y: y2 }, super::Point::Affine { x: x3, y: y3 }) =
        (twice, three)
    else {
        return false;
    };
    let points = [p, (x2, y2), (x3, y3)];
    evaluate(&equation, &points, &[1, 1, -1]).is_some_and(|w| w.is_zero())
        && evaluate(&equation, &points, &[1, 1, 1]).is_some_and(|w| !w.is_zero())
}

#[cfg(test)]
mod tests {
    #[test]
    fn works_through_zeros_and_matches_the_ward_gauge() {
        assert!(super::check_fixture());
    }
}
