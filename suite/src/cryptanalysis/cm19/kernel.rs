//! Check ker(H3*, K*) over F_(7^4) by actual principal divisors.
//! No use of inert-infinity reduction over this split field.
use super::field49_a::{BASE, K};
use super::rational::PointFn;
use serde_json::{json, Value};
use std::ops::{Add, Mul, Sub};

// i² = -1, z² = 2+i. Norm(2+i)=5 is nonsquare in F7.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct T(K, K);
const ZERO: T = T(K([0, 0]), K([0, 0]));
const ONE: T = T(K([1, 0]), K([0, 0]));
const D: K = K([2, 1]);
impl Add for T {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self(BASE.add(self.0, b.0), BASE.add(self.1, b.1))
    }
}
impl Sub for T {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self(BASE.sub(self.0, b.0), BASE.sub(self.1, b.1))
    }
}
impl Mul for T {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        Self(
            BASE.add(BASE.mul(self.0, b.0), BASE.mul(D, BASE.mul(self.1, b.1))),
            BASE.add(BASE.mul(self.0, b.1), BASE.mul(self.1, b.0)),
        )
    }
}
fn fp(x: u8) -> T {
    T(BASE.base(x), ZERO.1)
}
impl T {
    fn sq(self) -> Self {
        self * self
    }
    fn frob(self) -> Self {
        self.sq().sq() * self.sq() * self
    }
    fn inverse(self) -> Self {
        assert_ne!(self, ZERO);
        let norm = BASE.sub(
            BASE.mul(self.0, self.0),
            BASE.mul(D, BASE.mul(self.1, self.1)),
        );
        let a = BASE.inv(norm);
        let inverse = Self(BASE.mul(self.0, a), BASE.mul(BASE.neg(self.1), a));
        assert_eq!(self * inverse, ONE);
        inverse
    }
    fn digits(self) -> [u8; 4] {
        let Self(K([a, b]), K([c, d])) = self;
        [a, b, c, d]
    }
}

type Point = Option<(T, T)>;
fn plus(a: Point, b: Point) -> Point {
    let (Some((x, y)), Some((u, v))) = (a, b) else {
        return a.or(b);
    };
    if x == u && y + v == ZERO {
        return None;
    }
    let m = if x == u {
        (fp(3) * x.sq() + fp(2)) * (y + y).inverse()
    } else {
        (v - y) * (u - x).inverse()
    };
    let s = m.sq() - x - u;
    let t = m * (x - s) - y;
    assert_eq!(t.sq(), s.sq() * s + fp(2) * s + fp(6));
    Some((s, t))
}
fn torsion() -> Vec<Point> {
    BASE.validate();
    assert_eq!(BASE.pow(D, 24), BASE.base(6));
    let field: Vec<_> = (0..2401u16)
        .map(|n| {
            let digit = |m: u16| u8::try_from((n / m) % 7).unwrap();
            T(K([digit(1), digit(7)]), K([digit(49), digit(343)]))
        })
        .collect();
    let mut pts = vec![None];
    for &x in &field {
        // 3-division polynomial, then an actual tripling check.
        if fp(3) * x.sq().sq() + fp(5) * x.sq() + fp(2) * x + fp(3) != ZERO {
            continue;
        }
        for &y in &field {
            if y.sq() != x.sq() * x + fp(2) * x + fp(6) {
                continue;
            }
            let p = Some((x, y));
            assert_eq!(plus(plus(p, p), p), None);
            assert_eq!((x.frob().frob(), y.frob().frob()), (x, ZERO - y));
            pts.push(p);
        }
    }
    assert_eq!(pts.len(), 9);
    pts
}

type Cubic = [T; 4];
fn coeffs(a: &[u8]) -> Cubic {
    assert!(a.len() <= 4);
    std::array::from_fn(|i| fp(a.get(i).copied().unwrap_or(0)))
}
fn product(a: Cubic, b: Cubic) -> [T; 7] {
    let mut c = [ZERO; 7];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            c[i + j] = c[i + j] + *x * *y;
        }
    }
    c
}
fn reduce(mut a: [T; 7], u: Cubic) -> [T; 3] {
    assert_eq!(u[3], ONE);
    for i in (3..7).rev() {
        let lead = a[i];
        for j in 0..=3 {
            a[i - 3 + j] = a[i - 3 + j] - lead * u[j]
        }
    }
    [a[0], a[1], a[2]]
}

// For each fibre impose A(W)R(W) = y D(W)^2 modulo U,
// i.e. Y = A(W) on the entire fibre. At O this imposes A = 0 mod D.
struct Fibre {
    u: Cubic,
    equations: [[T; 5]; 3],
}
fn fibre(map: &PointFn, point: Point) -> Fibre {
    let d = coeffs(&map.x.d);
    let n = coeffs(&map.x.n);
    let r = coeffs(&map.r.n);
    let mut u = point.map_or(d, |(x, _)| std::array::from_fn(|i| n[i] - x * d[i]));
    let scale = u[3].inverse();
    u = u.map(|c| c * scale);
    let y = point.map_or(ZERO, |p| p.1);
    let rhs = reduce(product(d, d), u);
    let mut equations = [[ZERO; 5]; 3];
    for j in 0..4 {
        let mut m = [ZERO; 4];
        m[j] = ONE;
        let col = reduce(product(m, r), u);
        for i in 0..3 {
            equations[i][j] = col[i];
            equations[i][4] = y * rhs[i];
        }
    }
    Fibre { u, equations }
}

// A vertical cubic would need identical conjugate fibres. Distinct
// monic U's exclude this (a Weierstrass pole would need even weight).
fn principal(a: &Fibre, b: &Fibre) -> Option<Cubic> {
    assert_ne!(a.u, b.u);
    let mut m = [[ZERO; 5]; 6];
    m[..3].copy_from_slice(&a.equations);
    m[3..].copy_from_slice(&b.equations);
    for j in 0..4 {
        let pivot = (j..6).find(|&i| m[i][j] != ZERO).expect("rank four");
        m.swap(j, pivot);
        let inverse = m[j][j].inverse();
        let row = m[j].map(|c| c * inverse);
        m[j] = row;
        for (i, r) in m.iter_mut().enumerate() {
            if i != j {
                let c = r[j];
                for (x, y) in r.iter_mut().zip(row) {
                    *x = *x - c * y
                }
            }
        }
    }
    if m[4][4] != ZERO || m[5][4] != ZERO {
        return None;
    }
    let v = [m[0][4], m[1][4], m[2][4], m[3][4]];
    // Replay both original congruences, independently of elimination.
    for source in [a, b] {
        for eq in source.equations {
            let lhs = eq[..4].iter().zip(v).fold(ZERO, |acc, (x, y)| acc + *x * y);
            assert_eq!(lhs, eq[4]);
        }
    }
    // Check all multiplicities, including any common support. Leading
    // coefficient zero would lose a pole at one split infinity.
    let norm = product(v, v);
    let uv = product(a.u, b.u);
    let scale = norm[6] - fp(6);
    if scale == ZERO || (0..7).any(|i| norm[i] - fp(super::H[i]) != scale * uv[i]) {
        return None;
    }
    Some(v)
}

pub(super) fn check() -> Value {
    let points = torsion();
    let h = super::original();
    let k = super::complement();
    let mut rows = vec![];
    for (j, &q) in points.iter().enumerate() {
        let pi = q.map(|(x, y)| (x.frob(), y.frob()));
        let w = plus(pi, plus(q, q));
        let second = fibre(&k, q);
        for (i, &p) in points.iter().enumerate() {
            let witness = principal(&fibre(&h, p), &second);
            assert_eq!(witness.is_some(), p == w, "P={i}, Q={j}");
            if q.is_some() {
                // Replacing pi by the identity predicts [3]Q=O.
                assert!(w.is_some());
            }
            rows.push(json!([i, j, witness.map(|v| v.map(T::digits))]));
        }
    }
    let coordinates: Vec<_> = points
        .iter()
        .map(|p| p.map(|(x, y)| [x.digits(), y.digits()]))
        .collect();
    json!({"basis":["1","i","z","iz"],"points":coordinates,"columns":["P","Q","A_or_null"],"pairs":rows})
}

#[test]
fn graph_matches_principal_divisors() {
    let data = check();
    let pairs = data["pairs"].as_array().unwrap();
    assert_eq!(pairs.len(), 81);
    assert_eq!(pairs.iter().filter(|row| !row[2].is_null()).count(), 9);
}

#[test]
fn changed_fibre_cannot_keep_the_origin_witness() {
    let a = fibre(&super::original(), None);
    let mut b = fibre(&super::complement(), None);
    assert_eq!(principal(&a, &b), Some([ZERO; 4]));
    b.equations[0][4] = ONE;
    assert_eq!(principal(&a, &b), None);
}
