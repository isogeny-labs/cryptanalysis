//! Fixed F7 curve only. Coefficients are ascending. The field, polynomial,
//! rational, inert divisor and balanced-pair routines adapt crypto #5302
//! (dbe5280f, research/chained_cubic_coordinate_20261127 and its inputs).
//! No point enumeration is used to infer the rational function.
mod divisor_a;
mod elliptic_a;
mod field49_a;
mod field_d;
mod kernel;
mod poly_d;
mod rational;

use crate::prime_hyperelliptic::FpPoly;
use divisor_a::{cantor, gamma, neg, pull1, pull2, scalar, Div, H};
use elliptic_a::{add_base, mul_base, EP};
use field49_a::{Quadratic, K};
use field_d::{add, inv, mul};
use poly_d::{addp, bezout, derivative, divrem, evaluate, pow, scale, subp, times};
use rational::{exact, PointFn, Rat};
use serde_json::{json, Value};

const F: [u8; 4] = [1, 3, 1, 1];
const G: [u8; 4] = [1, 4, 1, 6];

fn original() -> PointFn {
    PointFn {
        x: Rat::new(vec![3, 1, 5, 1], G.to_vec()),
        r: Rat::new(vec![2, 1, 0, 2], pow(&G, 2)),
    }
}

fn complement() -> PointFn {
    let p = PointFn {
        x: Rat::new(vec![1], vec![0, 0, 1]),
        r: Rat::new(vec![1], vec![0, 0, 0, 1]),
    };
    let h = original();
    p.doubled().added(&p).added(&h.frobenius().added(&h))
}

fn poly(a: &[u8]) -> FpPoly {
    FpPoly::from_coeffs(a.iter().copied().map(Into::into).collect(), 7u8.into())
}

// Independent suite polynomial operations check the normalized target identity.
fn target(n: &[u8], r: &[u8]) -> bool {
    let (x, y, f, g) = (poly(n), poly(r), poly(&F), poly(&G));
    let f2 = f.mul(&f);
    x.mul(&x)
        .mul(&x)
        .add(&x.mul(&f2).scalar_mul(&2u8.into()))
        .add(&f.mul(&f2).scalar_mul(&6u8.into()))
        .eq_poly(&g.mul(&y).mul(&y))
}

fn fibre(k: &PointFn, p: EP) -> Div {
    let Some((x, y)) = p else {
        return Div {
            u: F.to_vec(),
            v: vec![],
        };
    };
    let u0 = subp(&k.x.n, &scale(&F, x));
    assert_eq!(u0.len(), 4);
    let u = scale(&u0, inv(u0[3]));
    let (g, i, _) = bezout(&k.r.n, &u);
    assert_eq!(g, vec![1]);
    let v = divrem(&scale(&times(&k.r.d, &i), y), &u).1;
    assert!(divrem(&subp(&H, &pow(&v, 2)), &u).1.is_empty());
    Div { u, v }
}

// Since div(F)=2 D_F - 3 D_infinity, compose the two effective
// degree-three fibres and reduce with equal weights at infinity.
fn balanced_pair(a: &Div, b: &Div) -> Div {
    for p in [a, b] {
        assert_eq!(p.u.len(), 4);
        assert_eq!(p.u.last(), Some(&1));
        assert!(p.v.len() < p.u.len());
        assert!(divrem(&subp(&H, &pow(&p.v, 2)), &p.u).1.is_empty());
    }
    let (d1, e1, e2) = bezout(&a.u, &b.u);
    let (d, c1, c2) = bezout(&d1, &addp(&a.v, &b.v));
    let (s1, s2, s3) = (times(&c1, &e1), times(&c1, &e2), c2);
    let mut u = exact(&times(&a.u, &b.u), &pow(&d, 2));
    let numerator = addp(
        &addp(
            &times(&times(&s1, &a.u), &b.v),
            &times(&times(&s2, &b.u), &a.v),
        ),
        &times(&s3, &addp(&times(&a.v, &b.v), &H)),
    );
    let mut v = divrem(&exact(&numerator, &d), &u).1;
    assert!([1, 3, 5, 7].contains(&u.len()));
    while u.len() > 3 {
        let next = exact(&subp(&H, &pow(&v, 2)), &u);
        assert!(!next.is_empty() && next.len() < u.len());
        assert!([1, 3, 5].contains(&next.len()));
        u = scale(&next, inv(*next.last().unwrap()));
        v = divrem(&scale(&v, 6), &u).1;
    }
    let result = Div { u, v };
    assert!(divisor_a::valid(&result));
    result
}

fn pull(k: &PointFn, p: EP) -> Div {
    balanced_pair(&fibre(k, p), &fibre(k, None))
}

fn push(k: &PointFn, a: &Div) -> EP {
    let packet = divisor_a::push(a);
    if a == &divisor_a::identity() {
        return None;
    }
    let q = packet.field;
    let mut sum = None;
    for w in packet.roots {
        let eval = |p: &[u8]| -> K {
            p.iter()
                .rev()
                .fold(q.base(0), |b, &c| q.add(q.mul(b, w), q.base(c)))
        };
        let ratio = |z: &Rat| q.mul(eval(&z.n), q.inv(eval(&z.d)));
        let point = Some((ratio(&k.x), q.mul(eval(&a.v), ratio(&k.r))));
        sum = elliptic_a::add(q, sum, point);
    }
    elliptic_a::descend(sum)
}

/// Coordinate-only evaluation on the fixed curve (p,a,b,order).
pub fn eval_point(e: [u8; 4], g: EP, q: EP) -> Result<(Div, Div), &'static str> {
    let valid = |p: EP| {
        p.is_none_or(|(x, y)| {
            x < 7 && y < 7 && mul(y, y) == add(add(mul(mul(x, x), x), mul(2, x)), 6)
        })
    };
    if e != [7, 2, 6, 11] || g.is_none() || !valid(g) || !valid(q) {
        return Err("invalid CM19 input");
    }
    let k = complement();
    Ok((pull(&k, g), pull(&k, q)))
}

/// Verify the polynomial identities and exhaust the two rational factors.
pub fn check() -> Value {
    let k = complement();
    let h = original();
    let (n, r) = (&k.x.n, &k.r.n);
    assert_eq!(times(&F, &G), H);
    assert_eq!(k.x.d, F);
    assert_eq!(k.r.d, pow(&F, 2));
    assert!(target(n, r));
    for a in [&F, &G] {
        assert!((0..7).all(|x| evaluate(a, x) != 0))
    }
    for a in [n.as_slice(), r.as_slice(), &G] {
        assert_eq!(bezout(a, &F).0, vec![1]);
    }
    let mut bad = n.clone();
    bad[0] = add(bad[0], 1);
    assert!(!target(&bad, r));
    let mut bad_r = r.clone();
    bad_r[0] = add(bad_r[0], 1);
    assert!(!target(n, &bad_r));
    let diff = exact(
        &subp(&times(&derivative(n), &F), &times(n, &derivative(&F))),
        r,
    );
    assert_eq!(diff, [6, 3]);
    assert_eq!(n.as_slice(), [5, 0, 0, 6]);
    assert_eq!(r.as_slice(), [1, 6, 1, 2]);
    assert_eq!((n.len(), r.len()), (4, 4));
    let field = Quadratic { u0: 1, u1: 0 };
    field.validate();
    let infinity = Some((field.base(n[3]), K([0, r[3]])));
    assert!(elliptic_a::valid(field, infinity));
    let opposite = Some((field.base(n[3]), field.neg(K([0, r[3]]))));
    assert_eq!(elliptic_a::add(field, infinity, opposite), None);
    // The second cubic shares the two branch values with H3, but its
    // ramification points have W=5. Require full multiplicity at each.
    for (y, v) in [(2, 6), (5, 1)] {
        assert_eq!(mul(y, y), evaluate(&H, 5));
        let ramified = fibre(&k, Some((4, v)));
        assert_eq!(ramified.u, times(&pow(&[2, 1], 2), &[1, 1]));
        assert_eq!(evaluate(&ramified.v, 5), y);
    }
    let points = elliptic_a::points();
    assert_eq!(points.len(), 11);
    let mut fibres = Vec::new();
    let mut classes = std::collections::BTreeSet::new();
    let mut rows = Vec::new();
    for &q in &points {
        let (base, d) = eval_point([7, 2, 6, 11], Some((1, 3)), q).unwrap();
        assert_eq!(base, pull(&k, Some((1, 3))));
        assert_eq!(
            d,
            cantor(&scalar(&pull2(q), 3), &neg(&gamma(mul_base(q, 3))))
        );
        assert_eq!(divisor_a::push(&d).pair, (mul_base(q, 8), q));
        assert_eq!(push(&h, &d), None);
        assert_eq!(push(&k, &gamma(q)), None);
        let a = fibre(&k, q);
        fibres.push(json!({"q":q,"u":a.u,"v":a.v,"repeated":bezout(&a.u,&derivative(&a.u)).0,"delta":[d.u,d.v]}));
        for &p in &points {
            let z = cantor(&gamma(p), &d);
            let packet = divisor_a::push(&z);
            let (x, y) = packet.pair;
            let kp = push(&k, &z);
            let hp = push(&h, &z);
            assert_eq!(kp, mul_base(q, 3));
            assert_eq!(hp, mul_base(p, 3));
            assert_eq!(kp, add_base(x, mul_base(y, 6)));
            assert_eq!(cantor(&pull1(x), &pull2(y)), scalar(&z, 2));
            assert_eq!(pull(&k, add_base(p, q)), cantor(&pull(&k, p), &d));
            rows.push(json!([p, q, z.u, z.v, x, y, hp, kp, packet.kind]));
            assert!(classes.insert(z));
        }
    }
    assert_eq!(classes.len(), 121);
    json!({"schema_version":1,"operation":"cm19-complement","status":"checks_passed",
      "kernel":kernel::check(),"curve":"EC1P3Ccm19hf49aa6b9d975","n":n,"f":F,"r":r,"differential_factor":diff,
      "infinity_x":n[3],"infinity_eta_multiplier":r[3],"fibres":fibres,
      "columns":["P","Q","u","v","p1","p2","H3","K","roots"],"classes":rows})
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_images() {
        assert_eq!(check()["classes"].as_array().unwrap().len(), 121);
    }
    #[test]
    fn reject_invalid_coordinates() {
        let t = Some((1, 3));
        for (e, g, q) in [
            ([7, 2, 6, 11], None, t),
            ([7, 2, 6, 11], t, Some((8, 3))),
            ([7, 2, 6, 11], t, Some((1, 1))),
            ([7, 2, 5, 11], t, t),
        ] {
            assert!(eval_point(e, g, q).is_err());
        }
    }
}
