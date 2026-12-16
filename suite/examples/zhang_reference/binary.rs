//! Characteristic-two specialization of the chart on the Certicom field.
use super::{BigUint, Net, NetField};
use cryptanalysis_suite::binary_ecc::{
    curve::{point_double, point_neg, scalar_mul, BinaryCurve, BinaryPoint},
    F2mElement, IrreduciblePoly,
};
use cryptanalysis_suite::cryptanalysis::ecc2k130_index_calculus;
use cryptanalysis_suite::ecc::certicom;

#[derive(Clone)]
struct Element<'a> {
    value: F2mElement,
    polynomial: &'a IrreduciblePoly,
}

impl PartialEq for Element<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
            && self.polynomial.degree == other.polynomial.degree
            && self.polynomial.low_terms == other.polynomial.low_terms
    }
}

impl NetField for Element<'_> {
    fn cast_integer(&self, n: &BigUint) -> Self {
        let m = self.polynomial.degree;
        let value = if !n.bit(0) {
            F2mElement::zero(m)
        } else {
            F2mElement::one(m)
        };
        Self {
            value,
            polynomial: self.polynomial,
        }
    }

    fn add(&self, rhs: &Self) -> Self {
        Self {
            value: self.value.add(&rhs.value),
            polynomial: self.polynomial,
        }
    }

    fn sub(&self, rhs: &Self) -> Self {
        self.add(rhs)
    }

    fn mul(&self, rhs: &Self) -> Self {
        Self {
            value: self.value.mul(&rhs.value, self.polynomial),
            polynomial: self.polynomial,
        }
    }

    fn neg(&self) -> Self {
        self.clone()
    }

    fn inverse(&self) -> Option<Self> {
        Some(Self {
            value: self.value.flt_inverse(self.polynomial)?,
            polynomial: self.polynomial,
        })
    }

    fn pow(&self, exponent: &BigUint) -> Self {
        let mut accumulator = self.cast_integer(&1u8.into());
        for bit in (0..exponent.bits()).rev() {
            accumulator.value = accumulator.value.square(self.polynomial);
            if exponent.bit(bit) {
                accumulator = accumulator.mul(self);
            }
        }
        accumulator
    }

    fn is_zero(&self) -> bool {
        self.value.is_zero()
    }
}

fn chart<'a>(curve: &'a BinaryCurve, target: &BinaryPoint) -> Option<Net<Element<'a>>> {
    let BinaryPoint::Affine { x, y } = &curve.generator else {
        return None;
    };
    let BinaryPoint::Affine {
        x: target_x,
        y: target_y,
    } = target
    else {
        return None;
    };
    if x.is_zero() || x == target_x || !curve.is_on_curve(target) {
        return None;
    }
    let wrap = |value: &F2mElement| Element {
        value: value.clone(),
        polynomial: &curve.irreducible,
    };
    let (x, y) = (wrap(x), wrap(y));
    // Translate P to the origin and subtract the tangent slope. In
    // characteristic two, a1=1, a3=0 and the vertical derivative is x(P).
    let slope = x.add(&y.mul(&x.inverse()?));
    let s = wrap(&curve.a)
        .add(&x)
        .add(&slope.mul(&slope.add(&slope.cast_integer(&1u8.into()))));
    let dx = wrap(target_x).sub(&x);
    let dy = wrap(target_y).sub(&y).sub(&slope.mul(&dx));
    Net::new(&x.cast_integer(&1u8.into()), &s, &x, &dx, &dy)
}

pub(super) fn check_public_fields() -> bool {
    let Ok(koblitz) = ecc2k130_index_calculus::curve() else {
        return false;
    };
    let Some((random, _)) = certicom::binary_challenge("ECC2-130") else {
        return false;
    };
    [koblitz.curve, random].iter().all(|curve| {
        let target = point_double(curve, &curve.generator);
        let Some(mut net) = chart(curve, &target) else {
            return false;
        };

        // Q=2P gives the zero at (2,-1) and at odd multiples thereof.
        let relation = net.entry((2.into(), (-1).into()));
        let regular_x = net
            .entry((1.into(), (-1).into()))
            .mul(&net.entry((3.into(), (-1).into())))
            .neg();
        let cuts = [BigUint::from(0u8), curve.order.clone()];
        let (BinaryPoint::Affine { x: px, .. }, BinaryPoint::Affine { x: qx, .. }) =
            (&curve.generator, &target)
        else {
            return false;
        };
        let wrap = |value: F2mElement| Element {
            value,
            polynomial: &curve.irreducible,
        };
        let field = wrap(F2mElement::z(curve.m));
        let one = field.cast_integer(&1u8.into());
        let zero = field.cast_integer(&0u8.into());
        let coefficients = [
            one,
            wrap(curve.a.clone()),
            zero.clone(),
            zero,
            wrap(curve.b.clone()),
        ];
        if !super::tate::check_extension(
            &coefficients,
            &wrap(px.clone()),
            &wrap(qx.clone()),
            &field,
        ) {
            return false;
        }
        if !verify_sphere(curve, &target, &mut net, &cuts) {
            return false;
        }
        relation.is_zero()
            && net.entry((6.into(), (-3).into())).is_zero()
            && !regular_x.is_zero()
            && !net.small_weight(2, -1, &cuts).is_zero()
            && net.small_weight(3, -1, &cuts).is_zero()
    })
}

fn verify_sphere(
    curve: &BinaryCurve,
    target: &BinaryPoint,
    net: &mut Net<Element<'_>>,
    cuts: &[BigUint],
) -> bool {
    let zero = net.row0[0].clone();
    let mut consistent = true;
    let mut evaluate = |i: i128| {
        let mut point = scalar_mul(curve, &curve.generator, &BigUint::from(i.unsigned_abs()));
        if i < 0 {
            point = point_neg(&point);
        }
        let weight = net.small_weight(i, -1, cuts);
        if weight.is_zero() == (point == *target) {
            consistent = false;
        }
        weight
    };
    let hit = super::witness(&mut evaluate, &zero, &[1, 5], 0, 4);
    consistent && hit == Some(2)
}

/// End-to-end odd-block control in characteristic two. This tiny field uses
/// the same net and sphere code as the full-width weight controls.
pub(super) fn check_binary_toy() -> bool {
    let m = 5;
    let field_element = |n: u8| F2mElement::from_biguint(&BigUint::from(n), m);
    let mut curve = BinaryCurve {
        m,
        irreducible: IrreduciblePoly {
            degree: m,
            low_terms: vec![0, 2],
        },
        a: field_element(0),
        b: field_element(1),
        generator: BinaryPoint::Infinity,
        order: BigUint::from(11u8),
        cofactor: 4u8.into(),
    };
    // Koblitz a=0 over F32 has cardinality 44. The group-law check
    // confirms the chosen cofactor-cleared point has exact order eleven.
    let base = (0..32)
        .flat_map(|x| (0..32).map(move |y| (x, y)))
        .find_map(|(x, y)| {
            let candidate = BinaryPoint::Affine {
                x: field_element(x),
                y: field_element(y),
            };
            if !curve.is_on_curve(&candidate) {
                return None;
            }
            let p = scalar_mul(&curve, &candidate, &curve.cofactor);
            (p != BinaryPoint::Infinity
                && scalar_mul(&curve, &p, &curve.order) == BinaryPoint::Infinity)
                .then_some(p)
        });
    let Some(base) = base else { return false };
    curve.generator = base.clone();
    let q = scalar_mul(&curve, &base, &7u8.into());
    let Some(mut net) = chart(&curve, &q) else {
        return false;
    };
    let zero = net.row0[0].clone();
    let cuts = [0u8.into(), curve.order.clone()];
    let mut weights = |i| {
        if (0..11).contains(&i) {
            net.small_weight(i, -1, &cuts)
        } else {
            zero.clone()
        }
    };
    let hit = (0..=3).find_map(|norm| super::witness(&mut weights, &zero, &[1, 3, 9], 5, norm));
    let Some(hit) = hit else { return false };
    scalar_mul(&curve, &base, &BigUint::from(hit as u128)) == q
}

#[cfg(test)]
mod tests {
    #[test]
    fn recovers_a_discrete_log_on_the_binary_order_eleven_control() {
        assert!(super::check_binary_toy());
    }

    #[test]
    fn evaluates_a_regularized_relation_on_both_binary_challenge_fields() {
        assert!(super::check_public_fields());
    }
}
