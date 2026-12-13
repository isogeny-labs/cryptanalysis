//! Rational three-torsion contact pencils on the pinned quartic.
use super::{
    basis, kernel, reduce,
    residual::{combine, inputs224},
    unit, z, Curve, Row, Space, N,
};
fn indices(d: usize) -> Vec<usize> {
    basis(d)
        .iter()
        .map(|m| basis(6).iter().position(|x| x == m).unwrap())
        .collect()
}
fn lift(v: &Row) -> Row {
    let mut a = vec![z(); 22];
    for (i, x) in indices(3).into_iter().zip(v) {
        a[i] = x.clone();
    }
    a
}
fn pencil(c: &Curve, w: Space) -> Space {
    let equations = kernel(w, &c.p);
    let idx = indices(3);
    let rows = equations
        .iter()
        .map(|r| idx.iter().map(|&i| r[i].clone()).collect())
        .collect();
    let v = kernel(rows, &c.p);
    assert_eq!(v.len(), 2, "pencil dimension");
    v.iter().map(lift).collect()
}
fn validate(c: &Curve, u: &Space) {
    assert_eq!(reduce(u.clone(), &c.p).1.len(), 4, "dependent cubics");
    for i in 0..2 {
        for j in i + 1..3 {
            assert_eq!(
                c.product(&u[i], &u[j + 1]),
                c.product(&u[i + 1], &u[j]),
                "cubic identity"
            );
        }
    }
}
fn cubics(c: &Curve, v: &Space) -> Space {
    let mut rows = vec![vec![z(); 40]; 3 * 46];
    for (j, k) in indices(3).into_iter().enumerate() {
        let x = unit(22, k);
        let f = c.product(&x, &v[0]);
        let g = c.product(&x, &v[1]);
        for i in 0..3 {
            for h in 0..46 {
                rows[i * 46 + h][i * 10 + j] = g[h].clone();
                rows[i * 46 + h][(i + 1) * 10 + j] = (&c.p - &f[h]) % &c.p;
            }
        }
    }
    let sol = kernel(rows, &c.p);
    println!("dimension={}", sol.len());
    assert_eq!(sol.len(), 1);
    let u: Space = (0..4)
        .map(|i| lift(&sol[0][i * 10..i * 10 + 10].to_vec()))
        .collect();
    validate(c, &u);
    u
}
fn digits(i: u32) -> Row {
    [i % 3, i / 3 % 3, i / 9].map(N::from).to_vec()
}
/// Recover intrinsic contact cubics.
///
/// # Panics
/// On failed torsion, dimension or section identities.
pub fn replay() {
    let (c, m, inputs) = inputs224();
    let mut v = vec![];
    for x in &inputs[1..] {
        let d = c.multiple(x, &(&m / 3u8));
        assert!(c.principal(&d, &3u8.into()));
        println!("torsion={}", v.len());
        v.push(d);
    }
    let mut all = vec![];
    for i in 1..27 {
        let a = combine(&c, &v, &digits(i));
        assert!(!c.trivial(&a));
        let s = pencil(&c, a);
        let u = cubics(&c, &s);
        let out: Space = u
            .iter()
            .map(|r| indices(3).iter().map(|&j| r[j].clone()).collect())
            .collect();
        println!("index={i} sections={out:?}");
        all.push(s);
    }
    for i in 1..27 {
        let j = (3 - i % 3) % 3 + 3 * ((3 - i / 3 % 3) % 3) + 9 * ((3 - i / 9) % 3);
        if i >= j {
            continue;
        }
        let mut prod = vec![];
        for a in &all[i - 1] {
            for b in &all[j - 1] {
                prod.push(c.product(a, b));
            }
        }
        let rank = reduce(prod, &c.p).1.len();
        println!("pair={i},{j} product_rank={rank}");
        assert_eq!(rank, 4);
    }
}

#[cfg(test)]
mod tests {
    use super::super::one;
    use super::*;
    fn small() -> Curve {
        Curve::new(
            5u8.into(),
            vec![(4, 0, one()), (0, 4, one()), (0, 0, 4u8.into())],
        )
    }
    fn veronese() -> Space {
        [0, 4, 7, 9].map(|i| lift(&unit(10, i))).to_vec()
    }
    #[test]
    fn monomial_identity() {
        validate(&small(), &veronese());
    }
    #[test]
    #[should_panic(expected = "dependent cubics")]
    fn duplicate() {
        let mut v = veronese();
        v[2] = v[1].clone();
        validate(&small(), &v);
    }
    #[test]
    #[should_panic(expected = "cubic identity")]
    fn mutate() {
        let mut v = veronese();
        v[2] = lift(&unit(10, 1));
        validate(&small(), &v);
    }
}

#[cfg(test)]
mod direct {
    use super::super::{geometry, one};
    use super::*;
    // Compare a*b with d*e modulo F by division in X in Fp[Y,Z][X].
    fn identity(c: &Curve, a: &Row, b: &Row, d: &Row, e: &Row) -> bool {
        let p = &c.p;
        let mut poly = vec![vec![z(); 7]; 7];
        let mons = basis(3);
        for (i, &(x, y)) in mons.iter().enumerate() {
            for (j, &(s, t)) in mons.iter().enumerate() {
                poly[x + s][y + t] += &a[i] * &b[j] + (p - &d[i]) * &e[j];
            }
        }
        for x in (4..=6).rev() {
            for y in 0..=6 - x {
                let scale = p - (&poly[x][y] % p);
                for (i, j, k) in &c.terms {
                    poly[x - 4 + i][y + j] += &scale * k;
                }
            }
        }
        poly.iter().flatten().all(|n| n % p == z())
    }
    fn valid(c: &Curve, u: &Space) -> bool {
        (0..2).all(|i| (i + 1..3).all(|j| identity(c, &u[i], &u[j + 1], &u[i + 1], &u[j])))
    }
    #[test]
    fn retained_cubics() {
        let (c, _) = geometry(false);
        let data = include_str!("../../../../research/p224_contact_20261213/expected.txt");
        let mut seen = std::collections::BTreeSet::new();
        for line in data.lines().filter(|s| s.starts_with("index=")) {
            let (id, values) = line.split_once(" sections=").unwrap();
            assert_eq!(id, format!("index={}", seen.len() + 1));
            let mut u: Space = values
                .trim_matches(&['[', ']'][..])
                .split("], [")
                .map(|v| v.split(", ").map(|s| s.parse::<N>().unwrap()).collect())
                .collect();
            assert_eq!(u.len(), 4);
            assert!(u
                .iter()
                .all(|v| v.len() == 10 && v.iter().all(|x| x < &c.p)));
            let (r, piv) = reduce(u.clone(), &c.p);
            assert_eq!(piv.len(), 4);
            assert!(seen.insert(r));
            assert!(valid(&c, &u));
            u[0][0] = (&u[0][0] + one()) % &c.p;
            assert!(!valid(&c, &u));
        }
        assert_eq!(seen.len(), 26);
    }
}
