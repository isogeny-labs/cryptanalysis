//! Local equations at the rational bitangent.
use super::{
    basis, geometry, one, reduce,
    restriction::families,
    translation::{coord, lines},
    triples::{det, extend},
    unit, z, Curve, Row, Space, N,
};
type S = [N; 4];
fn constant(x: N) -> S {
    [x, z(), z(), z()]
}
fn add(a: &S, b: &S, p: &N) -> S {
    std::array::from_fn(|i| (&a[i] + &b[i]) % p)
}
fn sub(a: &S, b: &S, p: &N) -> S {
    std::array::from_fn(|i| (&a[i] + p - &b[i]) % p)
}
fn mul(a: &S, b: &S, p: &N) -> S {
    std::array::from_fn(|i| (0..=i).map(|j| &a[j] * &b[i - j]).sum::<N>() % p)
}
fn pow(a: &S, n: usize, p: &N) -> S {
    (0..n).fold(constant(one()), |r, _| mul(&r, a, p))
}
fn inv(a: &S, p: &N) -> S {
    let mut b = constant(a[0].modinv(p).unwrap());
    for i in 1..4 {
        b[i] = (p - &mul(a, &b, p)[i]) * &b[0] % p;
    }
    assert_eq!(mul(a, &b, p), constant(one()));
    b
}
fn eval(c: &Curve, x: &S, y: &S) -> S {
    let p = &c.p;
    c.terms.iter().fold(constant(z()), |r, (i, j, k)| {
        add(
            &r,
            &mul(
                &constant(k.clone()),
                &mul(&pow(x, *i, p), &pow(y, *j, p), p),
                p,
            ),
            p,
        )
    })
}
fn local(c: &Curve, a: &N, b: &N, dx: bool) -> (S, S) {
    let p = &c.p;
    let mut x = constant(a.clone());
    let mut y = constant(b.clone());
    let dep = if dx { &mut y } else { &mut x };
    dep[1] = one();
    let scale = eval(c, &x, &y)[1].modinv(p).unwrap();
    x[1] = if dx { one() } else { z() };
    y[1] = if dx { z() } else { one() };
    for i in 1..4 {
        let d = (p - &eval(c, &x, &y)[i]) * &scale % p;
        if dx {
            y[i] = d;
        } else {
            x[i] = d;
        }
    }
    assert_eq!(eval(c, &x, &y), constant(z()));
    (x, y)
}
fn entries(c: &Curve, u: &[Space], h: &Space, y0: &N, x: &S, y: &S) -> Vec<[S; 4]> {
    let p = &c.p;
    let line = sub(y, &constant(y0.clone()), p);
    let form = |d, v: &Row| {
        basis(d)
            .iter()
            .zip(v)
            .fold(constant(z()), |s, (&(i, j), k)| {
                add(
                    &s,
                    &mul(
                        &constant(k.clone()),
                        &mul(&pow(x, i, p), &pow(y, j, p), p),
                        p,
                    ),
                    p,
                )
            })
    };
    let mut out = vec![[
        line.clone(),
        mul(&line, x, p),
        mul(&line, y, p),
        constant(one()),
    ]];
    for (v, w) in u.iter().zip(h) {
        let f = form(3, &v[0]);
        let g = form(3, &v[1]);
        out.push([
            mul(&line, &f, p),
            mul(&line, &g, p),
            form(4, w),
            pow(&inv(&f, p), 2, p),
        ]);
    }
    out
}
fn product(a: &[S; 4], b: &[S; 4], c: &[S; 4], p: &N) -> S {
    let mut d = constant(z());
    for (i, entry) in a.iter().take(3).enumerate() {
        let j = (i + 1) % 3;
        let k = (i + 2) % 3;
        let t = sub(&mul(&b[j], &c[k], p), &mul(&b[k], &c[j], p), p);
        d = add(&d, &mul(entry, &t, p), p);
    }
    mul(&pow(&d, 3, p), &mul(&mul(&a[3], &b[3], p), &c[3], p), p)
}
fn jets(c: &Curve, points: &[(S, S); 3], y0: &N) -> Space {
    let p = &c.p;
    let u = families(p);
    let h: Space = u
        .iter()
        .map(|v| extend(c, v, &points[2].0[0], y0))
        .collect();
    let t = points.each_ref().map(|(x, y)| entries(c, &u, &h, y0, x, y));
    let mut equations = vec![];
    for (i, j) in basis(3) {
        let mut row: Row = basis(3)
            .iter()
            .map(|&(a, b)| N::from(i.pow(a as u32) * j.pow(b as u32)))
            .collect();
        let scale = |r: &[S; 4], k: usize| {
            r.each_ref()
                .map(|v| std::array::from_fn(|n| (&v[n] * k.pow(n as u32)) % p))
        };
        for l in 0..27 {
            row.extend(product(
                &t[0][l],
                &scale(&t[1][l], i),
                &scale(&t[2][l], j),
                p,
            ));
        }
        equations.push(row);
    }
    let (r, piv) = reduce(equations, p);
    assert_eq!(piv, (0..10).collect::<Vec<_>>());
    (0..27)
        .map(|l| {
            let mut v = vec![];
            for n in 0..4 {
                for (k, (i, j)) in basis(3).into_iter().enumerate() {
                    let x = &r[k][10 + 4 * l + n];
                    if i + j <= n {
                        v.push(x.clone());
                    } else {
                        assert_eq!(x, &z());
                    }
                }
            }
            v
        })
        .collect()
}
fn combine(v: &Row, t: &Space, p: &N) -> Row {
    (0..20)
        .map(|j| v.iter().zip(t).map(|(x, r)| x * &r[j]).sum::<N>() % p)
        .collect()
}
fn order(v: &Row) -> usize {
    [1, 4, 10, 20]
        .into_iter()
        .position(|n| v[..n].iter().any(|x| x != &z()))
        .unwrap_or(4)
}
/// Evaluate all quotient sections through degree three.
///
/// # Panics
/// On invalid local coordinates, failed interpolation or mutation controls.
pub fn replay() {
    let (c, [a, b]) = geometry(false);
    let p = &c.p;
    let (x, y) = coord(
        include_str!("../../../../research/p224_quotient_20261213/triples.txt")
            .lines()
            .next()
            .unwrap(),
    );
    assert_ne!(a, b);
    for ordinate in [&a, &b] {
        let mut yy = constant(ordinate.clone());
        yy[1] = one();
        let contact = eval(&c, &constant(z()), &yy);
        assert_eq!(contact[0], z());
        assert_eq!(contact[1], z());
        assert_ne!(contact[2], z());
    }
    assert_ne!(x, z());
    assert_ne!(a, y);
    assert_ne!(b, y);
    let pts = [
        local(&c, &z(), &a, false),
        local(&c, &z(), &b, false),
        local(&c, &x, &y, false),
    ];
    let m = pts
        .each_ref()
        .map(|(x, y)| vec![one(), x[0].clone(), y[0].clone()]);
    assert_ne!(det(&m[0], &m[1], &m[2], p), z());
    let t = jets(&c, &pts, &y);
    assert_eq!(order(&t[0]), 3);
    assert_eq!(combine(&unit(27, 0), &t, p), t[0]);
    let chars = lines();
    let mut alt = pts.clone();
    alt[2] = local(&c, &x, &y, true);
    let t2 = jets(&c, &alt, &y);
    let mut grad = vec![];
    for (i, v) in chars.iter().enumerate() {
        let r = combine(v, &t, p);
        let n = order(&r);
        assert_eq!(order(&combine(v, &t2, p)), n);
        if n == 1 {
            grad.push(r[1..4].to_vec());
        }
        if n == 3 {
            assert_eq!(i, 5);
        }
        println!("character={i} order={n}");
        if n > 0 {
            println!("jet={r:?}");
            let mut bad = v.clone();
            bad[1] = (&bad[1] + one()) % p;
            assert_eq!(order(&combine(&bad, &t, p)), 0);
        }
    }
    assert_eq!(grad.len(), 6);
    let mut gs: Space = grad
        .into_iter()
        .map(|v| reduce(vec![v], p).0.remove(0))
        .collect();
    gs.sort();
    assert!(gs[0] == gs[1] && gs[2] == gs[3] && gs[4] == gs[5]);
    gs.dedup();
    assert_eq!(reduce(gs.clone(), p).1.len(), 3);
    let jet = combine(&chars[5], &t, p);
    assert_eq!(order(&jet), 3);
    let mut prod = vec![z(); 10];
    for i in 0..3 {
        for j in 0..3 {
            for k in 0..3 {
                let a = [i, j, k];
                let idx = basis(3)
                    .iter()
                    .position(|&(l, h)| {
                        l == a.iter().filter(|&&v| v == 2).count()
                            && h == a.iter().filter(|&&v| v == 1).count()
                    })
                    .unwrap();
                prod[idx] = (&prod[idx] + &gs[0][i] * &gs[1][j] * &gs[2][k]) % p;
            }
        }
    }
    assert_eq!(reduce(vec![prod, jet[10..].to_vec()], p).1.len(), 1);
    println!("planes={gs:?}");
    check_order(&c, &a, &b, &x, &y, &chars[5]);
}
use super::{id, kernel, num, params, translation::evaluate, triples::dot};
fn auxiliary(c: &Curve, a: &N, b: &N, x: &N, y: &N) -> Space {
    let p = &c.p;
    let mut f = vec![z(); 5];
    for (i, j, k) in &c.terms {
        f[*i] = (&f[*i] + k * y.pow(*j as u32)) % p;
    }
    let mut q = vec![z(); 4];
    q[3] = one();
    for i in (0..3).rev() {
        q[i] = (&f[i + 1] + &q[i + 1] * x) % p;
    }
    assert_eq!((&q[0] * x) % p, (p - &f[0]) % p);
    let mut rows = vec![vec![z(); 22]; 5];
    for (l, (i, j)) in basis(6).into_iter().enumerate() {
        if i == 0 {
            rows[0][l] = a.pow(j as u32) % p;
            rows[1][l] = b.pow(j as u32) % p;
        }
        let t = y.pow(j as u32) % p;
        if i < 3 {
            rows[2 + i][l] = t;
        } else {
            for h in 0..3 {
                rows[2 + h][l] = (&q[h] * (p - &t)) % p;
            }
        }
    }
    let s = kernel(rows, p);
    assert_eq!(s.len(), 17);
    s
}
fn residual(c: &Curve, w: &Space, aux: &Space) -> (Row, Row) {
    let p = &c.p;
    let u = c.quotient(&id(22), c.span(w, aux, 33), 9);
    let b = basis(6);
    let index = |m| b.iter().position(|&t| t == m).unwrap();
    let sub: Space = basis(4).iter().map(|&m| unit(22, index(m))).collect();
    let mut sum = u.clone();
    sum.extend(sub);
    assert_eq!(reduce(sum, p).1.len(), 22);
    let rows: Space = kernel(u.clone(), p)
        .iter()
        .map(|r| basis(4).iter().map(|&m| r[index(m)].clone()).collect())
        .collect();
    let k = kernel(rows, p);
    assert_eq!(k.len(), 1);
    let mut f = vec![z(); 22];
    for (i, m) in basis(4).into_iter().enumerate() {
        f[index(m)] = k[0][i].clone();
    }
    let wb = c.quotient(&u, c.span(&vec![f], &id(22), 22), 11);
    let rows: Space = wb
        .iter()
        .map(|r| basis(4).iter().map(|&m| r[index(m)].clone()).collect())
        .collect();
    let dual = kernel(rows, p);
    assert_eq!(dual.len(), 3);
    let ix = |m| basis(4).iter().position(|&v| v == m).unwrap();
    let mat: Space = dual
        .iter()
        .map(|r| {
            [(0, 0), (1, 0), (2, 0), (3, 0), (0, 1)]
                .map(|m| r[ix(m)].clone())
                .to_vec()
        })
        .collect();
    let (r, piv) = reduce(mat, p);
    assert_eq!(piv, vec![0, 1, 2]);
    let mut q: Row = r.iter().map(|a| (p - &a[3]) % p).collect();
    q.push(one());
    let y: Row = r.iter().map(|a| a[4].clone()).collect();
    (q, y)
}
fn check_order(c: &Curve, a: &N, b: &N, x: &N, y: &N, v: &Row) {
    let p = &c.p;
    let (_, n) = params(false);
    let m = (p + one()) * 2u8 - &n;
    let q = num("177594041488131583478651368420021457");
    prime_proof(&q);
    assert_eq!(&m % &q, z());
    assert!(q.pow(2) > 16u8 * p);
    let d = c.witness(z(), a.clone(), b.clone());
    let t = c.multiple(&d, &(&m / &q));
    assert!(!c.trivial(&t));
    assert!(c.principal(&t, &q));
    let aux = auxiliary(c, a, b, x, y);
    let u = families(p);
    let h: Space = u.iter().map(|v| extend(c, v, x, y)).collect();
    for w in [t.clone(), c.flip_sum(&t, &c.zero())] {
        let (poly, r) = residual(c, &w, &aux);
        println!("poly={poly:?} y={r:?}");
        let row = evaluate(c, &u, &h, y, poly, r);
        let value = dot(&row, v, p);
        assert_ne!(row[0], z());
        println!("value={value}");
        assert_ne!(value, z());
    }
    let s = &m - (p + one());
    assert!(s.pow(2) <= 4u8 * p);
    let coeff = polynomial(p, &s);
    assert_eq!(coeff.iter().sum::<N>(), m.pow(3));
    println!("p={p} q={q} m={m} trace=-{s}");
    println!("L={coeff:?}");
}
fn prime_proof(q: &N) {
    let mut r = N::from(97911833u32);
    assert!((2..=10000u32).all(|i| &r % i != z()));
    for n in [
        num("3644673204770657"),
        num("203790284848123205080543111"),
        q.clone(),
    ] {
        let k = &n - one();
        assert_eq!(&k % &r, z());
        assert!(r.pow(2) > n);
        let a = N::from(2u8);
        assert_eq!(a.modpow(&k, &n), one());
        assert!((a.modpow(&(&k / &r), &n) + &n - one()).modinv(&n).is_some());
        r = n;
    }
}
fn polynomial(p: &N, s: &N) -> Row {
    let mut v = vec![one()];
    for _ in 0..3 {
        let mut next = vec![z(); v.len() + 2];
        for (i, a) in v.iter().enumerate() {
            next[i] += a;
            next[i + 1] += a * s;
            next[i + 2] += a * p;
        }
        v = next;
    }
    let explicit = vec![
        one(),
        3u8 * s,
        3u8 * (p + s.pow(2)),
        s.pow(3) + 6u8 * s * p,
        3u8 * p * (p + s.pow(2)),
        3u8 * s * p.pow(2),
        p.pow(3),
    ];
    assert_eq!(v, explicit);
    v
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn truncated_inverse() {
        let p = 7u8.into();
        let x = [one(), one(), z(), z()];
        assert_eq!(inv(&x, &p), [one(), 6u8.into(), one(), 6u8.into()]);
    }
    #[test]
    fn small_cube() {
        assert_eq!(
            polynomial(&5u8.into(), &2u8.into()),
            [1u8, 6, 27, 68, 135, 150, 125].map(N::from).to_vec()
        );
    }
    #[test]
    #[should_panic]
    fn altered_prime() {
        prime_proof(&num("177594041488131583478651368420021458"));
    }
}
