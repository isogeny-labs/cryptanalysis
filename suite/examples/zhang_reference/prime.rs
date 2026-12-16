//! Short-Weierstrass specialization for the published ECCp-130 field.
use super::{inverse, square, CurveParams, FieldElement, Net, Point};
use cryptanalysis_suite::ecc::certicom;

pub(super) fn chart(curve: &CurveParams, base: &Point, target: &Point) -> Option<Net> {
    let (Point::Affine { x, y }, Point::Affine { x: qx, y: qy }) = (base, target) else {
        return None;
    };
    let f = |n: u8| curve.fe(n.into());
    let a = f(2).mul(y);
    let denominator = inverse(&a)?;
    let tangent = f(3).mul(&square(x)).add(&curve.a_fe()).mul(&denominator);
    let r = f(2).mul(&tangent);
    let s = f(3).mul(x).sub(&square(&tangent));
    let dx = qx.sub(x);
    let dy = qy.sub(y).sub(&tangent.mul(&dx));
    Net::new(&r, &s, &a, &dx, &dy)
}

pub(super) fn check_public_field() -> bool {
    let Some((curve, _)) = certicom::prime_challenge("ECCp-130") else {
        return false;
    };
    let base = curve.generator();
    let target = base.double(&curve.a_fe());
    let Some(mut net): Option<Net<FieldElement>> = chart(&curve, &base, &target) else {
        return false;
    };
    let cuts = [0u8.into(), curve.n];
    !net.small_weight(2, -1, &cuts).is_zero() && net.small_weight(3, -1, &cuts).is_zero()
}

#[cfg(test)]
mod tests {
    #[test]
    fn evaluates_a_regularized_relation_on_the_prime_challenge_field() {
        assert!(super::check_public_field());
    }
}
