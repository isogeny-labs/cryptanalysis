//! Intrinsic translation scalars via rational residual algebras.
use super::{
    basis, geometry, kernel, mons, one, reduce,
    restriction::families,
    triples::{det, dot, extend, values},
    unit, z, Curve, Row, Space, N,
};
pub(super) fn coord(line: &str) -> (N, N) {
    let (x, y) = line.split_once(" x=").unwrap().1.split_once(" y=").unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}
fn fiber(c: &Curve, u: &Space, x: &N, y: &N) -> (Row, Row) {
    let p = &c.p;
    let at = values(x, y, p);
    let f = dot(&u[0], &at, p);
    let g = dot(&u[1], &at, p);
    assert_ne!(f, z());
    let b = mons(7);
    let index = |i, j| b.iter().position(|&t| t == (i, j)).unwrap();
    let mut rows = vec![];
    for (a, d) in mons(3) {
        let mut r = vec![z(); b.len()];
        for (i, j, k) in &c.terms {
            r[index(i + a, j + d)] = k.clone();
        }
        rows.push(r);
    }
    for l in 0..3 {
        for (a, d) in mons(4) {
            let mut r = vec![z(); b.len()];
            for (s, (i, j)) in basis(3).into_iter().enumerate() {
                r[index(i + a, j + d)] = (&f * &u[l + 1][s] + (p - &g) * &u[l][s]) % p;
            }
            rows.push(r);
        }
    }
    let dual = kernel(rows, p);
    assert_eq!(dual.len(), 4, "fiber dimension");
    let a: Space = dual
        .iter()
        .map(|r| {
            [
                index(0, 0),
                index(1, 0),
                index(2, 0),
                index(3, 0),
                index(4, 0),
                index(0, 1),
            ]
            .map(|i| r[i].clone())
            .to_vec()
        })
        .collect();
    let (v, piv) = reduce(a, p);
    assert_eq!(piv, vec![0, 1, 2, 3]);
    let mut q = vec![z(); 4];
    q[3] = one();
    for i in (0..3).rev() {
        q[i] = (&q[i + 1] * x + p - &v[i + 1][4]) % p;
    }
    assert_eq!((&q[0] * x) % p, v[0][4]);
    assert_ne!(q.iter().rev().fold(z(), |a, b| (a * x + b) % p), z());
    assert_eq!(v.iter().rev().fold(z(), |a, b| (a * x + &b[5]) % p), *y);
    let r = (0..3)
        .map(|i| (&v[i][5] + (p - &v[3][5]) * &q[i]) % p)
        .collect();
    (q, r)
}
struct Algebra<'a> {
    p: &'a N,
    q: Row,
}
impl Algebra<'_> {
    fn mul(&self, a: &Row, b: &Row) -> Row {
        let mut r = vec![z(); 5];
        for i in 0..3 {
            for j in 0..3 {
                r[i + j] += &a[i] * &b[j];
            }
        }
        for i in (3..=4).rev() {
            let k = self.p - &r[i] % self.p;
            for j in 0..3 {
                r[i - 3 + j] += &k * &self.q[j];
            }
        }
        r[..3].iter().map(|x| x % self.p).collect()
    }
    fn norm(&self, a: &Row) -> N {
        det(
            a,
            &self.mul(a, &unit(3, 1)),
            &self.mul(a, &unit(3, 2)),
            self.p,
        )
    }
    fn lin(&self, v: &Row, b: &Space) -> Row {
        assert_eq!(v.len(), b.len());
        (0..3)
            .map(|i| v.iter().zip(b).map(|(x, r)| x * &r[i]).sum::<N>() % self.p)
            .collect()
    }
    fn table(&self, y: &Row, n: usize) -> Space {
        basis(n)
            .iter()
            .map(|&(i, j)| {
                let mut a = unit(3, 0);
                for _ in 0..i {
                    a = self.mul(&a, &unit(3, 1));
                }
                for _ in 0..j {
                    a = self.mul(&a, y);
                }
                a
            })
            .collect()
    }
}
fn check_fiber(c: &Curve, v: &Space, x: &N, y: &N, q: &Row, r: &Row) {
    check_curve(c, q, r);
    let p = &c.p;
    let alg = Algebra { p, q: q.clone() };
    check_ratio(v, x, y, r, &alg);
}
fn check_curve(c: &Curve, q: &Row, r: &Row) {
    let p = &c.p;
    let alg = Algebra { p, q: q.clone() };
    let mut val = vec![z(); 3];
    for (i, j, k) in &c.terms {
        let mut mon = unit(3, 0);
        for _ in 0..*i {
            mon = alg.mul(&mon, &unit(3, 1));
        }
        for _ in 0..*j {
            mon = alg.mul(&mon, r);
        }
        for (a, b) in val.iter_mut().zip(mon) {
            *a = (&*a + k * b) % p;
        }
    }
    assert_eq!(val, vec![z(); 3]);
}
fn check_ratio(v: &Space, x: &N, y: &N, r: &Row, alg: &Algebra<'_>) {
    let p = alg.p;
    let at = values(x, y, p);
    let f = dot(&v[0], &at, p);
    let g = dot(&v[1], &at, p);
    let h: Row = v[0]
        .iter()
        .zip(&v[1])
        .map(|(a, b)| (&f * b + (p - &g) * a) % p)
        .collect();
    let table = alg.table(r, 3);
    assert_eq!(alg.lin(&h, &table), vec![z(); 3]);
    assert_ne!(alg.norm(&alg.lin(&v[0], &table)), z());
}
pub(super) fn evaluate(c: &Curve, u: &[Space], h: &Space, y0: &N, q: Row, y: Row) -> Row {
    check_curve(c, &q, &y);
    let p = &c.p;
    let alg = Algebra { p, q };
    assert_ne!(
        alg.norm(&vec![alg.q[1].clone(), &alg.q[2] * 2u8 % p, 3u8.into()]),
        z()
    );
    let mut line = y.clone();
    line[0] = (&line[0] + p - y0) % p;
    let norm = alg.norm(&line);
    assert_ne!(norm, z());
    let mut row = vec![(det(&unit(3, 0), &unit(3, 1), &y, p) * norm).pow(3) % p];
    let t = alg.table(&y, 3);
    let w = alg.table(&y, 4);
    for (v, b) in u.iter().zip(h) {
        let f = alg.lin(&v[0], &t);
        let g = alg.lin(&v[1], &t);
        let s = det(&alg.mul(&f, &line), &alg.mul(&g, &line), &alg.lin(b, &w), p);
        row.push(s.pow(3) * alg.norm(&f).modinv(p).unwrap().pow(2) % p);
    }
    row
}
fn plus(i: usize, a: usize) -> usize {
    [1, 3, 9]
        .into_iter()
        .map(|d| d * ((i / d % 3 + a / d % 3) % 3))
        .sum()
}
fn scalars(rows: &[Space], a: usize, p: &N) -> Row {
    let mut out = vec![z(); 27];
    for table in rows {
        for e in 1..27 {
            let b = plus(e, a);
            if b == 0 {
                continue;
            }
            let x = &table[e];
            let y = &table[b];
            for j in 0..27 {
                let k = plus(j, 2 * a);
                if j == b {
                    continue;
                }
                let s = &y[j] * &x[2 * a] * (&y[0] * &x[k]).modinv(p).unwrap() % p;
                if out[j] == z() {
                    out[j] = s.clone();
                }
                assert_eq!(out[j], s, "scalar mismatch");
            }
        }
    }
    assert!(out.iter().all(|x| *x != z()));
    out
}
fn verify(v: &Space, p: &N) {
    for (i, a) in [1, 3, 9].into_iter().enumerate() {
        let r = &v[i];
        for j in 0..27 {
            assert_eq!(
                &r[j] * &r[plus(j, a)] * &r[plus(j, 2 * a)] % p,
                &r[0] * &r[a] * &r[2 * a] % p,
                "order"
            );
            for (k, b) in [1, 3, 9].into_iter().enumerate() {
                assert_eq!(
                    &r[j] * &v[k][plus(j, 2 * a)] % p,
                    &v[k][j] * &r[plus(j, 2 * b)] % p,
                    "commute"
                );
            }
        }
    }
}
/// Verify the three projective translations.
///
/// # Panics
/// On degenerate residual algebras or inconsistent coordinates.
pub fn replay() {
    let _ = lines();
}
pub(super) fn lines() -> Space {
    let (c, _) = geometry(false);
    let p = &c.p;
    let u = families(p);
    let mut data = include_str!("../../../../research/p224_quotient_20261213/triples.txt").lines();
    let (x, y) = coord(data.next().unwrap());
    let h: Space = u.iter().map(|v| extend(&c, v, &x, &y)).collect();
    let mut rows = vec![];
    for line in data.take(3) {
        let (a, b) = coord(line);
        let mut table = vec![vec![]];
        for (i, v) in u.iter().enumerate() {
            let (q, r) = fiber(&c, v, &a, &b);
            check_fiber(&c, v, &a, &b, &q, &r);
            let row = evaluate(&c, &u, &h, &y, q, r);
            let zeros: Vec<_> = (0..27).filter(|&j| row[j] == z()).collect();
            assert_eq!(zeros, vec![i + 1], "zero pattern");
            table.push(row);
        }
        println!("point={} fibers=26", rows.len());
        rows.push(table);
    }
    let v: Space = [1, 3, 9]
        .into_iter()
        .map(|a| scalars(&rows, a, p))
        .collect();
    verify(&v, p);
    let basis = characters(&v, p);
    println!("fixed={:?}", basis[0]);
    for (a, r) in [1, 3, 9].into_iter().zip(v) {
        println!("generator={a} scales={r:?}");
    }
    basis
}
fn characters(v: &Space, p: &N) -> Space {
    let m = (p - one()) / 3u8;
    assert_eq!(&m * 3u8, p - one());
    let inv = N::from(3u8).modinv(&m).unwrap();
    let w = (2u8..=128)
        .map(|x| N::from(x).modpow(&m, p))
        .find(|x| x != &one())
        .unwrap();
    assert_eq!(w.pow(3) % p, one());
    let mut roots = vec![];
    for (a, r) in [1, 3, 9].into_iter().zip(v) {
        let d = &r[0] * &r[a] * &r[2 * a] % p;
        let b = d.modpow(&inv, p);
        assert_eq!(b.pow(3) % p, d);
        roots.push(b);
    }
    println!("roots={roots:?} omega={w}");
    let mut out = vec![];
    for t in 0..27usize {
        let mut equations = vec![];
        for (i, a) in [1, 3, 9].into_iter().enumerate() {
            let eig = &roots[i] * w.pow((t / a % 3) as u32) % p;
            for j in 0..27 {
                let mut row = vec![z(); 27];
                row[j] = p - &eig;
                row[plus(j, a)] = v[i][plus(j, a)].clone();
                equations.push(row);
            }
        }
        let mut sol = kernel(equations, p);
        assert_eq!(sol.len(), 1);
        let mut r = sol.pop().unwrap();
        let b = r[0].modinv(p).unwrap();
        for x in &mut r {
            assert_ne!(*x, z());
            *x = &*x * &b % p;
        }
        out.push(r);
    }
    assert_eq!(reduce(out.clone(), p).1.len(), 27);
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[should_panic(expected = "commute")]
    fn altered_scalar() {
        let mut v = vec![vec![one(); 27]; 3];
        let p = N::from(7u8);
        verify(&v, &p);
        v[0][1] = 2u8.into();
        verify(&v, &p);
    }
    #[test]
    fn cubic_reduction() {
        let p = 7u8.into();
        let a = Algebra {
            p: &p,
            q: vec![6u8.into(), z(), z(), one()],
        };
        let t = a.table(&unit(3, 2), 3);
        assert_eq!(t[9], unit(3, 0));
        assert_eq!(a.norm(&unit(3, 1)), one());
    }
}
