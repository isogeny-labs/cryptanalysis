//! Bounded rank-two elliptic-net evaluation on short Weierstrass curves.
//!
//! For two affine points P and Q with distinct x coordinates, the normalized
//! seeds are W(1,0) = W(0,1) = W(1,1) = 1, W(2,0) = 2y(P), and
//! W(0,2) = 2y(Q). Along a row the coordinate identity is
//! W(a+1,b)W(a-1,b) = (x(P)-x(aP+bQ))W(a,b)^2. Columns use Q.
//! A zero divisor can leave subsequent entries unresolved.

use super::{field::FieldElement, CurveParams, Point};
use num_bigint::BigUint;

/// Rows indexed by b and columns indexed by a. Some(0) is a known zero.
/// None means the coordinate recurrence could not determine the entry.
pub struct PrimeNet {
    rows: Vec<Vec<Option<BigUint>>>,
}

impl PrimeNet {
    pub fn get(&self, a: usize, b: usize) -> Option<&BigUint> {
        self.rows.get(b)?.get(a)?.as_ref()
    }
}

fn step(
    base_x: &FieldElement,
    center: &Point,
    next: &Point,
    previous: Option<&FieldElement>,
    current: Option<&FieldElement>,
) -> Option<FieldElement> {
    if matches!(next, Point::Infinity) {
        return Some(FieldElement::zero(base_x.modulus.clone()));
    }
    let Point::Affine { x, .. } = center else {
        return None;
    };
    let current = current?;
    let previous = previous?;
    // The operands have already been checked to share the curve modulus.
    let inverse = previous.value.modinv(&base_x.modulus)?;
    let inverse = FieldElement::new(inverse, base_x.modulus.clone());
    Some(base_x.sub(x).mul(&current.mul(current)).mul(&inverse))
}

fn multiples(point: &Point, coefficient: &FieldElement, end: usize) -> Vec<Point> {
    let mut out = Vec::with_capacity(end + 1);
    out.push(Point::Infinity);
    for i in 0..end {
        out.push(out[i].add_vartime(point, coefficient));
    }
    out
}

// Store the even division polynomials with their factor of 2y removed.
// This form computes the axes without a division, including at torsion points.
fn axis(curve: &CurveParams, x: &FieldElement, y: &FieldElement, end: usize) -> Vec<FieldElement> {
    let c = |n: u8| curve.fe(n.into());
    let square = |v: &FieldElement| v.mul(v);
    let cube = |v: &FieldElement| v.mul(&square(v));
    let a = curve.a_fe();
    let b = curve.fe(curve.b.clone());
    let x2 = square(x);
    let x3 = x.mul(&x2);
    let x4 = square(&x2);
    let a2 = square(&a);
    let psi3 = c(3)
        .mul(&x4)
        .add(&c(6).mul(&a).mul(&x2))
        .add(&c(12).mul(&b).mul(x))
        .sub(&a2);
    let psi4_reduced = c(2).mul(
        &square(&x3)
            .add(&c(5).mul(&a).mul(&x4))
            .add(&c(20).mul(&b).mul(&x3))
            .sub(&c(5).mul(&a2).mul(&x2))
            .sub(&c(4).mul(&a).mul(&b).mul(x))
            .sub(&c(8).mul(&square(&b)))
            .sub(&a.mul(&a2)),
    );
    let psi2 = y.add(y);
    let psi2_fourth = square(&square(&psi2));
    let mut w = vec![c(0), c(1), c(1), psi3, psi4_reduced];
    for i in 5..=end {
        let k = i / 2;
        let value = if i % 2 == 0 {
            w[k].mul(
                &w[k + 2]
                    .mul(&square(&w[k - 1]))
                    .sub(&w[k - 2].mul(&square(&w[k + 1]))),
            )
        } else {
            let left = w[k + 2].mul(&cube(&w[k]));
            let right = w[k - 1].mul(&cube(&w[k + 1]));
            if k % 2 == 0 {
                left.mul(&psi2_fourth).sub(&right)
            } else {
                left.sub(&right.mul(&psi2_fourth))
            }
        };
        w.push(value);
    }
    w.truncate(end + 1);
    for v in w.iter_mut().step_by(2) {
        *v = v.mul(&psi2);
    }
    w
}

/// Evaluate the rectangle [0,a_max] × [0,b_max].
///
/// The caller supplies a nonsingular curve over a prime field of
/// characteristic greater than three. Points must be affine, use that field,
/// lie on the curve and have distinct x coordinates.
pub fn evaluate(
    curve: &CurveParams,
    p: &Point,
    q: &Point,
    a_max: usize,
    b_max: usize,
) -> Result<PrimeNet, &'static str> {
    let columns = a_max.checked_add(1).ok_or("rectangle size overflow")?;
    let rows = b_max.checked_add(1).ok_or("rectangle size overflow")?;
    columns.checked_mul(rows).ok_or("rectangle size overflow")?;
    let Point::Affine { x: px, y: py } = p else {
        return Err("P must be affine");
    };
    let Point::Affine { x: qx, y: qy } = q else {
        return Err("Q must be affine");
    };
    if curve.p <= BigUint::from(3u8)
        || [px, py, qx, qy]
            .iter()
            .any(|c| c.modulus != curve.p || c.value >= curve.p)
        || !curve.is_on_curve(p)
        || !curve.is_on_curve(q)
        || px == qx
    {
        return Err("expected two curve points with distinct x coordinates");
    }

    let one = FieldElement::one(curve.p.clone());
    let coefficient = curve.a_fe();
    let ap = multiples(p, &coefficient, a_max);
    let bq = multiples(q, &coefficient, b_max);
    let mut w = vec![vec![None; columns]; rows];
    for (a, value) in axis(curve, px, py, a_max).into_iter().enumerate() {
        w[0][a] = Some(value);
    }
    for (b, value) in axis(curve, qx, qy, b_max).into_iter().enumerate() {
        w[b][0] = Some(value);
    }

    if a_max >= 1 && b_max >= 1 {
        w[1][1] = Some(one);
        let column: Vec<_> = bq.iter().map(|b| p.add_vartime(b, &coefficient)).collect();
        for b in 1..b_max {
            w[b + 1][1] = step(
                qx,
                &column[b],
                &column[b + 1],
                w[b - 1][1].as_ref(),
                w[b][1].as_ref(),
            );
        }
        for (b, row) in w.iter_mut().enumerate().skip(1) {
            let mut center = column[b].clone();
            for a in 1..a_max {
                let next = ap[a + 1].add_vartime(&bq[b], &coefficient);
                row[a + 1] = step(px, &center, &next, row[a - 1].as_ref(), row[a].as_ref());
                center = next;
            }
        }
    }
    Ok(PrimeNet {
        rows: w
            .into_iter()
            .map(|row| row.into_iter().map(|v| v.map(|f| f.value)).collect())
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ecc::certicom::prime_challenge;

    #[test]
    fn eccp130_public_points_satisfy_net_identity() {
        let (curve, q) = prime_challenge("ECCp-130").unwrap();
        let p = curve.generator();
        let net = evaluate(&curve, &p, &q, 5, 5).unwrap();
        let one = BigUint::from(1u8);
        for (a, b) in [(1, 0), (0, 1), (1, 1)] {
            assert_eq!(net.get(a, b), Some(&one));
        }
        let Point::Affine { y, .. } = &p else {
            unreachable!()
        };
        assert_eq!(net.get(2, 0), Some(&y.add(y).value));

        let w = |a, b| curve.fe(net.get(a, b).unwrap().clone());
        // The quartic recurrence with p=(2,1), q=(1,1), and r=(1,0).
        let lhs = w(3, 2).mul(&w(1, 0)).mul(&w(1, 0).pow(&2u8.into()));
        let rhs = w(3, 1)
            .mul(&w(1, 1))
            .mul(&w(1, 1).pow(&2u8.into()))
            .sub(&w(2, 1).mul(&w(0, 1)).mul(&w(2, 1).pow(&2u8.into())));
        assert_eq!(lhs, rhs);
    }

    #[test]
    fn axes_continue_after_a_torsion_zero() {
        let curve = CurveParams {
            name: "toy order-five point",
            p: 97u8.into(),
            a: 2u8.into(),
            b: 3u8.into(),
            gx: 3u8.into(),
            gy: 6u8.into(),
            n: 5u8.into(),
            h: 20,
        };
        let q = Point::Affine {
            x: curve.fe(80u8.into()),
            y: curve.fe(10u8.into()),
        };
        let net = evaluate(&curve, &curve.generator(), &q, 9, 9).unwrap();
        for (a, b) in [(5, 0), (0, 5)] {
            assert_eq!(net.get(a, b), Some(&0u8.into()));
        }
        assert_eq!(net.get(0, 6), Some(&8u8.into()));
    }

    #[test]
    fn distinguishes_zero_from_unresolved_entry() {
        let (curve, _) = prime_challenge("ECCp-130").unwrap();
        let p = curve.generator();
        let q = p.double(&curve.a_fe()).neg();
        let net = evaluate(&curve, &p, &q, 5, 1).unwrap();
        assert_eq!(net.get(2, 1), Some(&0u8.into()));
        assert_eq!(net.get(4, 1), None);
        assert!(evaluate(&curve, &p, &p.neg(), 5, 1).is_err());
    }
}
