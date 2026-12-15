//! Generic nonzero three-torsion. All symbolic operations are over F7.
//! Neither the coordinate list nor witness records enter construct().
use super::{check_records, parse_points, poly_d as p, Table, F, K};
use serde_json::json;
use std::ops::{Add, Mul, Sub};

const MODULUS: [u8; 5] = [1, 3, 4, 0, 1];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct B([u8; 4]);
const fn base(x: u8) -> B {
    B([x, 0, 0, 0])
}
const X: B = B([0, 1, 0, 0]);
const ZERO: B = base(0);
const ONE: B = base(1);

impl B {
    fn reduce(a: &[u8]) -> B {
        let r = p::divrem(a, &MODULUS).1;
        B(std::array::from_fn(|i| r.get(i).copied().unwrap_or(0)))
    }
    fn unit(self) -> Option<B> {
        let (g, r, _) = p::bezout(&self.0, &MODULUS);
        if g != [1] {
            return None;
        }
        let v = B::reduce(&r);
        assert_eq!(self * v, ONE);
        Some(v)
    }
    fn inverse(self) -> B {
        self.unit().unwrap_or_else(|| panic!("nonunit {self:?}"))
    }
    fn pow(self, n: usize) -> B {
        B::reduce(&p::pow(&self.0, n))
    }
    fn at(self, x: K) -> K {
        self.0
            .iter()
            .rev()
            .fold(F.base(0), |a, &b| F.add(F.mul(a, x), F.base(b)))
    }
}
impl Add for B {
    type Output = B;
    fn add(self, r: B) -> B {
        B::reduce(&p::addp(&self.0, &r.0))
    }
}
impl Sub for B {
    type Output = B;
    fn sub(self, r: B) -> B {
        B::reduce(&p::subp(&self.0, &r.0))
    }
}
impl Mul for B {
    type Output = B;
    fn mul(self, r: B) -> B {
        B::reduce(&p::times(&self.0, &r.0))
    }
}

type Poly = [B; 4];
type Row = [B; 5];

fn product(a: Poly, b: Poly) -> [B; 7] {
    let mut c = [ZERO; 7];
    for (i, x) in a.into_iter().enumerate() {
        for (j, y) in b.into_iter().enumerate() {
            c[i + j] = c[i + j] + x * y;
        }
    }
    c
}

fn rows(x: B, y_over_y: B, n: [u8; 4], d: [u8; 4], r: [u8; 4]) -> (Poly, [Row; 3]) {
    let den = d.map(base);
    let raw: Poly = std::array::from_fn(|i| base(n[i]) - x * den[i]);
    let scale = raw[3].inverse();
    let u = raw.map(|v| scale * v);
    let mut rows = [[ZERO; 5]; 3];
    for j in 0..5 {
        let mut a = if j == 4 {
            product(den, den).map(|v| v * y_over_y)
        } else {
            let mut e = [ZERO; 4];
            e[j] = ONE;
            product(e, r.map(base))
        };
        for k in (3..7).rev() {
            for i in 0..3 {
                a[k - 3 + i] = a[k - 3 + i] - a[k] * u[i];
            }
        }
        for i in 0..3 {
            rows[i][j] = a[i];
        }
    }
    (u, rows)
}

fn solve(mut matrix: [Row; 6]) -> Poly {
    for col in 0..4 {
        let (j, scale) = (col..6)
            .find_map(|i| matrix[i][col].unit().map(|z| (i, z)))
            .unwrap_or_else(|| panic!("no unit pivot {col} in {matrix:?}"));
        matrix.swap(j, col);
        let pivot = matrix[col].map(|v| scale * v);
        matrix[col] = pivot;
        for (k, row) in matrix.iter_mut().enumerate() {
            if k == col {
                continue;
            }
            let factor = row[col];
            for (v, w) in row.iter_mut().zip(pivot) {
                *v = *v - factor * w;
            }
        }
    }
    assert_eq!(matrix[4..], [[ZERO; 5]; 2]);
    std::array::from_fn(|i| matrix[i][4])
}

fn satisfies(rows: &[Row], t: Poly) -> bool {
    rows.iter()
        .all(|r| r.iter().zip(t).fold(ZERO, |s, (&a, b)| s + a * b) == r[4])
}

fn curve(x: B) -> B {
    x.pow(3) + base(2) * x + base(6)
}
fn construct() -> (B, B, Poly) {
    assert_eq!(p::scale(&MODULUS, 3), [3, 2, 5, 0, 3]);
    assert_eq!(p::bezout(&MODULUS, &p::derivative(&MODULUS)).0, [1]);
    assert!((0..7).all(|x| p::evaluate(&MODULUS, x) != 0));
    let f = curve(X);
    f.inverse();
    // P = pi(Q) + (-Q). The secant slope is Y*s.
    let u = X.pow(7);
    let s = (f.pow(3) + ONE) * (u - X).inverse();
    let l = f * s * s - u - X;
    let m = ONE + s * (X - l);
    assert_eq!(f * m * m, curve(l));
    m.inverse();
    let (a, first) = rows(l, m, [3, 1, 5, 1], [1, 4, 1, 6], [2, 1, 0, 2]);
    let (b, second) = rows(X, ONE, [5, 0, 0, 6], [1, 3, 1, 1], [1, 6, 1, 2]);
    let mut system = [[ZERO; 5]; 6];
    system[..3].copy_from_slice(&first);
    system[3..].copy_from_slice(&second);
    let t = solve(system);
    assert!(satisfies(&system, t));
    let h = [1, 0, 0, 0, 2, 0, 6].map(base);
    let sq = product(t, t);
    let scale = f * sq[6] - h[6];
    scale.inverse();
    assert_eq!(
        std::array::from_fn::<_, 7, _>(|i| f * sq[i] - h[i]),
        product(a, b).map(|v| scale * v)
    );
    let mut bad = t;
    bad[0] = bad[0] + ONE;
    assert!(!satisfies(&system, bad));
    let (_, changed) = rows(l, m + ONE, [3, 1, 5, 1], [1, 4, 1, 6], [2, 1, 0, 2]);
    assert!(!satisfies(&changed, t));
    // Auxiliary certificates for independent polynomial checking. Use the
    // original moduli before monic normalization.
    let quotient = |x: B, y: B, n: [u8; 4], d: [u8; 4], r: [u8; 4]| {
        let den = d.map(base);
        let raw: Poly = std::array::from_fn(|i| base(n[i]) - x * den[i]);
        let target = product(den, den);
        let mut a = product(t, r.map(base));
        for (v, w) in a.iter_mut().zip(target) {
            *v = *v - y * w;
        }
        let mut q = [ZERO; 4];
        for i in (0..4).rev() {
            q[i] = a[i + 3] * raw[3].inverse();
            for j in 0..4 {
                a[i + j] = a[i + j] - q[i] * raw[j];
            }
        }
        assert_eq!(a, [ZERO; 7]);
        q.map(|v| v.0)
    };
    let q1 = quotient(l, m, [3, 1, 5, 1], [1, 4, 1, 6], [2, 1, 0, 2]);
    let q2 = quotient(X, ONE, [5, 0, 0, 6], [1, 3, 1, 1], [1, 6, 1, 2]);
    let units = [f, u - X, ONE - base(6) * l, base(6) - X, scale, m];
    println!(
        "{}",
        json!({"first":q1,"second":q2,"s":s.0,"inverses":units.map(|v|v.inverse().0)})
    );
    println!(
        "{}",
        json!({"L":l.0,"M":m.0,"T":t.map(|x|x.0),"scale":scale.0,"modulus":MODULUS})
    );
    (l, m, t)
}

#[test]
fn cm19_generic_graph_certificate() {
    let (l, m, t) = construct();
    let data = serde_json::from_str(include_str!(
        "../../../research/cm19_complement_20261215/qualification/cli.stdout"
    ))
    .unwrap();
    let points = parse_points(&data);
    let mut table: Table = [Some(None); 81];
    table[0] = Some(Some([F.base(0); 4]));
    for (j, q) in points.iter().enumerate().skip(1) {
        let (x, y) = q.unwrap();
        assert_eq!(
            MODULUS
                .iter()
                .rev()
                .fold(F.base(0), |a, &b| F.add(F.mul(a, x), F.base(b))),
            F.base(0)
        );
        let p = Some((l.at(x), F.mul(y, m.at(x))));
        let i = points.iter().position(|&r| r == p).unwrap();
        table[9 * j + i] = Some(Some(t.map(|c| F.mul(y, c.at(x)))));
    }
    check_records(&data, table);
}
