//! Principal-divisor checks for fixed plane quartics, via section spaces.
use num_bigint::BigUint as N;
use serde_json::Value;
use sha2::{Digest, Sha256};
type Row = Vec<N>;
type Space = Vec<Row>;
fn z() -> N {
    N::default()
}
fn one() -> N {
    N::from(1u8)
}
fn num(s: &str) -> N {
    if let Some(v) = s.strip_prefix("0x") {
        N::parse_bytes(v.as_bytes(), 16).unwrap()
    } else {
        s.parse().unwrap()
    }
}
fn unit(n: usize, i: usize) -> Row {
    let mut a = vec![z(); n];
    a[i] = one();
    a
}
fn id(n: usize) -> Space {
    (0..n).map(|i| unit(n, i)).collect()
}
fn mons(d: usize) -> Vec<(usize, usize)> {
    (0..=d)
        .flat_map(|i| (0..=d - i).map(move |j| (i, j)))
        .collect()
}
fn basis(d: usize) -> Vec<(usize, usize)> {
    mons(d).into_iter().filter(|(i, _)| *i < 4).collect()
}
fn reduce(mut rows: Space, p: &N) -> (Space, Vec<usize>) {
    let mut piv = vec![];
    let width = rows[0].len();
    for j in 0..width {
        let k = piv.len();
        let Some(i) = (k..rows.len()).find(|&i| rows[i][j] != z()) else {
            continue;
        };
        rows.swap(i, k);
        let inv = rows[k][j].modinv(p).unwrap();
        for x in &mut rows[k][j..] {
            *x = (&*x * &inv) % p;
        }
        let pivot = rows[k].clone();
        for (i, row) in rows.iter_mut().enumerate() {
            if i == k || row[j] == z() {
                continue;
            }
            let factor = p - &row[j];
            for (v, b) in row[j..].iter_mut().zip(&pivot[j..]) {
                if *b != z() {
                    *v = (&*v + &factor * b) % p;
                }
            }
        }
        piv.push(j);
        if piv.len() == rows.len() {
            break;
        }
    }
    rows.truncate(piv.len());
    (rows, piv)
}
fn kernel(rows: Space, p: &N) -> Space {
    let n = rows[0].len();
    let (a, piv) = reduce(rows, p);
    (0..n)
        .filter(|j| !piv.contains(j))
        .map(|j| {
            let mut v = unit(n, j);
            for (i, &k) in piv.iter().enumerate() {
                v[k] = (p - &a[i][j]) % p;
            }
            v
        })
        .collect()
}
type Terms = Vec<(usize, usize, N)>;
struct Curve {
    alternate: bool,
    p: N,
    terms: Terms,
    products: Vec<Vec<Vec<(usize, N)>>>,
}
impl Curve {
    fn new(p: N, terms: Terms) -> Self {
        assert!(terms
            .iter()
            .any(|(i, j, c)| (*i, *j) == (4, 0) && *c == one()));
        assert!(terms.iter().all(|(i, j, c)| i + j <= 4 && c < &p));
        let mut c = Self {
            p,
            terms,
            products: vec![],
            alternate: false,
        };
        c.smooth();
        let b = basis(6);
        c.products = b
            .iter()
            .map(|&(i, j)| b.iter().map(|&(k, l)| c.monomial(i + k, j + l)).collect())
            .collect();
        c
    }
    fn smooth(&self) {
        let b = mons(7);
        let mut rows = vec![];
        for axis in 0..3 {
            for (u, v) in mons(4) {
                let mut row = vec![z(); b.len()];
                for (i, j, c) in &self.terms {
                    let e = [*i, *j, 4 - i - j][axis];
                    if e == 0 {
                        continue;
                    }
                    let m = (
                        i + u - usize::from(axis == 0),
                        j + v - usize::from(axis == 1),
                    );
                    let h = b.iter().position(|&x| x == m).unwrap();
                    row[h] = (&row[h] + c * e) % &self.p;
                }
                rows.push(row);
            }
        }
        assert_eq!(reduce(rows, &self.p).1.len(), 36, "singular quartic");
    }
    // Reduce powers of X using the monic equation. Z exponents are implicit.
    fn monomial(&self, x: usize, y: usize) -> Vec<(usize, N)> {
        let mut a = vec![vec![z(); 13]; 13];
        a[x][y] = one();
        for i in (4..=x).rev() {
            for j in 0..=12 - i {
                if a[i][j] == z() {
                    continue;
                }
                let f = &self.p - &a[i][j];
                for (u, v, c) in &self.terms {
                    if *u < 4 {
                        let r = &mut a[i - 4 + u][j + v];
                        *r = (&*r + c * &f) % &self.p;
                    }
                }
            }
        }
        basis(12)
            .iter()
            .enumerate()
            .filter(|&(_, &(i, j))| a[i][j] != z())
            .map(|(h, &(i, j))| (h, a[i][j].clone()))
            .collect()
    }
    fn product(&self, a: &Row, b: &Row) -> Row {
        let mut r = vec![z(); 46];
        for (i, x) in a.iter().enumerate().filter(|(_, x)| **x != z()) {
            for (j, y) in b.iter().enumerate().filter(|(_, y)| **y != z()) {
                let f = x * y;
                for (k, c) in &self.products[i][j] {
                    r[*k] += &f * c;
                }
            }
        }
        for x in &mut r {
            *x %= &self.p;
        }
        r
    }
    fn span(&self, a: &Space, b: &Space, n: usize) -> Space {
        let mut rows = vec![];
        for x in a {
            for y in b {
                rows.push(self.product(x, y));
            }
            rows = reduce(rows, &self.p).0;
            if rows.len() == n {
                return rows;
            }
        }
        panic!("expected dimension {n}, got {}", rows.len())
    }
    // Stop as soon as the geometric lower bound on kernel dimension is reached.
    fn quotient(&self, b: &Space, w: Space, n: usize) -> Space {
        let normals = kernel(w, &self.p);
        let mut rows = vec![];
        for y in b {
            let products: Space = id(22).iter().map(|x| self.product(x, y)).collect();
            for f in &normals {
                rows.push(
                    products
                        .iter()
                        .map(|r| {
                            r.iter()
                                .zip(f)
                                .filter(|(u, v)| **u != z() && **v != z())
                                .map(|(u, v)| u * v)
                                .sum::<N>()
                                % &self.p
                        })
                        .collect(),
                );
            }
            rows = reduce(rows, &self.p).0;
            assert!(rows.len() <= 22 - n);
            if rows.len() == 22 - n {
                break;
            }
        }
        let k = kernel(rows, &self.p);
        if n != 0 {
            assert_eq!(k.len(), n);
        }
        k
    }
    fn flip_sum(&self, a: &Space, b: &Space) -> Space {
        let prod = self.span(a, b, 30);
        let d = self.quotient(&id(22), prod, 6);
        let w = self.span(
            &vec![d[if self.alternate { 5 } else { 0 }].clone()],
            &id(22),
            22,
        );
        self.quotient(&d, w, 14)
    }
    fn zero(&self) -> Space {
        // Z² times the degree-four basis
        basis(4)
            .iter()
            .map(|m| unit(22, basis(6).iter().position(|x| x == m).unwrap()))
            .collect()
    }
    fn trivial(&self, a: &Space) -> bool {
        let w = self.span(&vec![a[0].clone()], &self.zero(), 14);
        !self.quotient(a, w, 0).is_empty()
    }

    // D = (Z=0) + (Y=qZ) - Q + P. P and Q are affine, Q=(0,q).
    // Restrict a quintic to Y=qZ and require divisibility by F(X,q,1)/X.
    fn witness(&self, x: N, y: N, q: N) -> Space {
        let p = &self.p;
        assert_ne!(y, q);
        let val = |a: &N, b: &N| {
            self.terms
                .iter()
                .map(|(i, j, c)| c * a.pow(*i as u32) * b.pow(*j as u32))
                .sum::<N>()
                % p
        };
        assert_eq!(val(&x, &y), z(), "point off curve");
        assert_eq!(val(&z(), &q), z(), "point off curve");
        let mut g = vec![z(); 4];
        for (i, j, c) in &self.terms {
            if *i != 0 {
                g[i - 1] = (&g[i - 1] + c * q.pow(*j as u32)) % p;
            }
        }
        assert_eq!(g[3], one());
        let b = basis(5);
        let mut rows = vec![vec![z(); b.len()]; 4];
        for (h, &(i, j)) in b.iter().enumerate() {
            let a = q.modpow(&N::from(j), p);
            if i < 3 {
                rows[i][h] = a;
            } else {
                for k in 0..3 {
                    rows[k][h] = (&g[k] * (p - &a)) % p;
                }
            }
            rows[3][h] = (x.pow(i as u32) * y.pow(j as u32)) % p;
        }
        let space: Space = kernel(rows, p)
            .iter()
            .map(|v| {
                let mut r = vec![z(); 22];
                for (j, m) in b.iter().enumerate() {
                    r[basis(6).iter().position(|a| a == m).unwrap()] = v[j].clone();
                }
                r
            })
            .collect();
        assert_eq!(space.len(), 14);
        assert!(!self.trivial(&space));
        space
    }
    // Each flip represents minus the sum. Track the sign of the running
    // prefix, using the opposite input for the optional second flip.
    fn multiple(&self, d: &Space, n: &N) -> Space {
        assert!(n.bits() > 0);
        let neg = self.flip_sum(d, &self.zero());
        let mut r = d.clone();
        let mut positive = true;
        for j in (0..n.bits() - 1).rev() {
            r = self.flip_sum(&r, &r);
            positive = !positive;
            if n.bit(j) {
                r = self.flip_sum(&r, if positive { d } else { &neg });
                positive = !positive;
            }
        }
        if positive {
            r
        } else {
            self.flip_sum(&r, &self.zero())
        }
    }
    fn principal(&self, d: &Space, n: &N) -> bool {
        self.trivial(&self.multiple(d, n))
    }
}
fn read(name: &str, digest: &str) -> Value {
    let data = std::fs::read(format!(
        "{}/../experiments/nist-333-transfer-20261120/artifacts/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    assert_eq!(format!("{:x}", Sha256::digest(&data)), digest);
    serde_json::from_slice(&data).unwrap()
}
fn params(large: bool) -> (N, N) {
    if large {
        (
            num("0xFFFFFFFF00000001000000000000000000000000FFFFFFFFFFFFFFFFFFFFFFFF"),
            num("0xFFFFFFFF00000000FFFFFFFFFFFFFFFFBCE6FAADA7179E84F3B9CAC2FC632551"),
        )
    } else {
        (
            num("0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF000000000000000000000001"),
            num("0xFFFFFFFFFFFFFFFFFFFFFFFFFFFF16A2E0B8F03E13DD29455C5C2A3D"),
        )
    }
}
fn check(large: bool) {
    let (p, n) = params(large);
    if !large {
        let prediction = read(
            "p224_frobenius_certificate",
            "14079b86d9ca33af19ea7ff6d58e87406dcb53c234d0494be659c1ab964c45ec",
        );
        assert_eq!(num(prediction["elliptic_curve"]["p"].as_str().unwrap()), p);
        assert_eq!(
            num(prediction["elliptic_curve"]["group_order"]
                .as_str()
                .unwrap()),
            n
        );
        let expected = &prediction["expected_jacobian"];
        assert_eq!(
            num(expected["predicted_jacobian_order_Fp"].as_str().unwrap()),
            n.pow(3)
        );
        let coefficients = expected["l_polynomial_coefficients_low_to_high"]
            .as_array()
            .unwrap();
        assert_eq!(coefficients.len(), 7);
        let value = coefficients
            .iter()
            .map(|v| v.as_str().unwrap().parse::<num_bigint::BigInt>().unwrap())
            .sum::<num_bigint::BigInt>();
        assert_eq!(value, num_bigint::BigInt::from(n.pow(3)));
    }
    let m = (&p + one()) * 2u8 - &n;
    let opposite = m.pow(3);
    assert!(n.bit(0) && opposite.modinv(&n).is_some());
    println!("{}: opposite order mod n = {}", p.bits(), &opposite % &n);
    let (mut c, points) = geometry(large);
    let point = |i: usize| points[i].clone();
    for i in 0..2 {
        c.alternate = i == 1;
        let d = c.witness(z(), point(i), point(1 - i));
        for (label, order) in [("n", n.clone()), ("m", m.clone()), ("n^3", n.pow(3))] {
            println!(
                "P-{} pair {i} {label} principal = {}",
                c.p.bits(),
                c.principal(&d, &order)
            );
        }
    }
}
fn geometry(large: bool) -> (Curve, [N; 2]) {
    let (p, _) = params(large);
    let (data, pts) = if large {
        (
            read(
                "p256_full_bitangents",
                "a4b4acc2f93d32d1fd81d4b1cb230e1a1e15edb7d42aeb7d287ef87b130c3ec6",
            ),
            read(
                "p256_jacobian_prerequisites",
                "7e76516f04338e526335aef8ea182e869f951a21a03b9e2c3edfc486a8783689",
            ),
        )
    } else {
        (
            read(
                "p224_descended_quartic",
                "9443194d25b7090998946b1486276ba245b88c254668e1a04cb701d7dcad1365",
            ),
            read(
                "p224_jacobian_prerequisites",
                "23eb32da9768c8b34ca936f4b9e7544762a1056824d8cc4b0b6214c3de3616f6",
            ),
        )
    };
    assert_eq!(num(pts["field_prime"].as_str().unwrap()), p);
    let terms = if large {
        &data["frobenius_descent"]["hilbert_90_descent"]["base_field_quartic"]
    } else {
        &data["terms"]
    };
    let c = Curve::new(
        p,
        terms
            .as_array()
            .unwrap()
            .iter()
            .map(|t| {
                let [i, j, k]: [usize; 3] =
                    serde_json::from_value(t["exponents_xyz"].clone()).unwrap();
                assert_eq!(i + j + k, 4);
                (i, j, num(t["coefficient"].as_str().unwrap()))
            })
            .collect(),
    );
    let point = |i: usize| {
        let v = &pts["points"][i]["projective_xyz"];
        assert_eq!(num(v[0].as_str().unwrap()), z());
        assert_eq!(num(v[2].as_str().unwrap()), one());
        num(v[1].as_str().unwrap())
    };
    (c, [point(0), point(1)])
}
pub mod contact;
pub mod factor;
pub mod gradient;
pub mod jets;
pub mod rank;
pub mod residual;
pub mod sign_audit;
pub mod restriction;
pub mod translation;
pub mod triples;
/// Check both fixed fixtures. A false result at n alone is inconclusive.
///
/// # Panics
/// On invalid inputs or violated geometric rank conditions.
pub fn replay() {
    for large in [false, true] {
        check(large);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn small(p: u8, a: u8) -> Curve {
        Curve::new(
            p.into(),
            vec![(4, 0, one()), (0, 4, one()), (0, 0, a.into())],
        )
    }
    #[test]
    fn opposite_sign() {
        let c = Curve::new(
            5u8.into(),
            vec![
                (4, 0, one()),
                (3, 0, 4u8.into()),
                (2, 0, one()),
                (1, 0, 4u8.into()),
                (0, 4, one()),
                (0, 0, 4u8.into()),
            ],
        );
        let d = c.witness(one(), 2u8.into(), one());
        assert!(c.principal(&d, &800u32.into()));
        assert!(!c.principal(&d, &16u32.into()));
    }
    #[test]
    fn counted_rows() {
        // #2754, F3 a=2: [1,0,9,0,27,0,27], F5 a=4: [1,2,11,12,55,50,125].
        for (p, a, order) in [(3, 2, 64u32), (5, 4, 256u32)] {
            let c = small(p, a);
            let d = c.witness(one(), z(), one());
            assert!(c.principal(&d, &order.into()));
            assert!(!c.principal(&d, &(order + 1).into()));
        }
    }
    #[test]
    #[should_panic(expected = "point off curve")]
    fn changed_point() {
        small(5, 4).witness(z(), z(), one());
    }
    #[test]
    #[should_panic(expected = "point off curve")]
    fn changed_equation() {
        small(5, 3).witness(one(), z(), one());
    }
}
