//! Cubed evaluation determinants on triples of rational points.
use super::{
    basis, geometry, kernel, one, rank::fiber, reduce, restriction::families, z, Curve, Row, Space,
    N,
};
fn eval(v: &Row, x: &N, p: &N) -> N {
    v.iter().rev().fold(z(), |a, b| (a * x + b) % p)
}
pub(super) fn values(x: &N, y: &N, p: &N) -> Row {
    basis(3)
        .iter()
        .map(|&(i, j)| x.pow(i as u32) * y.pow(j as u32) % p)
        .collect()
}
pub(super) fn dot(v: &Row, w: &Row, p: &N) -> N {
    assert_eq!(v.len(), w.len());
    v.iter().zip(w).map(|(a, b)| a * b).sum::<N>() % p
}
// Find h in H^0(L+R) via the quartic V=f²h(Y−y_R Z).
// Both V and its multiples by g/f and (g/f)^2 are quartic
// sections vanishing on the residual three points of the line.
pub(super) fn extend(c: &Curve, u: &Space, x: &N, y: &N) -> Row {
    let p = &c.p;
    let mut f = vec![z(); 5];
    for (i, j, a) in &c.terms {
        f[*i] = (&f[*i] + a * y.pow(*j as u32)) % p;
    }
    assert_eq!(eval(&f, x, p), z());
    let mut q = vec![z(); 4];
    q[3] = one();
    for i in (0..3).rev() {
        q[i] = (&f[i + 1] + &q[i + 1] * x) % p;
    }
    assert_ne!(eval(&q, x, p), z());
    let b = basis(4);
    let n = b.len();
    let mut rows = vec![vec![z(); 3 * n]; 2 * 46 + 9];
    for (k, &(i, j)) in b.iter().enumerate() {
        for t in 0..3 {
            let a = y.pow(j as u32) % p;
            if i < 3 {
                rows[92 + t * 3 + i][t * n + k] = a;
            } else {
                for h in 0..3 {
                    rows[92 + t * 3 + h][t * n + k] = (&q[h] * (p - &a)) % p;
                }
            }
        }
        for (s, &(l, h)) in basis(3).iter().enumerate() {
            for (r, a) in c.monomial(i + l, j + h) {
                for t in 0..2 {
                    let row = &mut rows[46 * t + r];
                    row[t * n + k] = (&row[t * n + k] + &a * &u[1][s]) % p;
                    row[(t + 1) * n + k] = (&row[(t + 1) * n + k] + &a * (p - &u[0][s])) % p;
                }
            }
        }
    }
    let sol = kernel(rows, p);
    assert_eq!(sol.len(), 3, "triple dimension");
    let at: Row = b
        .iter()
        .map(|&(i, j)| x.pow(i as u32) * y.pow(j as u32) % p)
        .collect();
    sol.into_iter()
        .map(|a| a[..n].to_vec())
        .find(|a| dot(a, &at, p) != z())
        .expect("pole at R")
}
pub(super) fn det(a: &Row, b: &Row, d: &Row, p: &N) -> N {
    (&a[0] * &b[1] * &d[2]
        + &a[1] * &b[2] * &d[0]
        + &a[2] * &b[0] * &d[1]
        + (p - &a[0]) * &b[2] * &d[1]
        + (p - &a[1]) * &b[0] * &d[2]
        + (p - &a[2]) * &b[1] * &d[0])
        % p
}
/// Check full rank on triples.
///
/// # Panics
/// On invalid dimensions, points, inputs or insufficient evaluation rank.
pub fn replay() {
    let (c, _) = geometry(false);
    let p = &c.p;
    let u = families(p);
    let line = include_str!("../../../../research/p224_contact_20261213/expected.txt")
        .lines()
        .next()
        .unwrap();
    let (x, y) = line.split_once(" x=").unwrap().1.split_once(" y=").unwrap();
    let (x, y) = (x.parse::<N>().unwrap(), y.parse::<N>().unwrap());
    let h: Space = u.iter().map(|v| extend(&c, v, &x, &y)).collect();
    println!("extended={} x={x} y={y}", h.len());
    let mut pts = vec![];
    'outer: for j in 0u32..256 {
        let b = N::from(j);
        if b == y {
            continue;
        }
        for a in fiber(&c, &b) {
            let m = values(&a, &b, p);
            let t: Row = basis(4)
                .iter()
                .map(|&(i, k)| a.pow(i as u32) * b.pow(k as u32) % p)
                .collect();
            let mut row = vec![vec![one(), a.clone(), b.clone(), one()]];
            for (v, w) in u.iter().zip(&h) {
                let f = dot(&v[0], &m, p);
                if f == z() {
                    break;
                }
                let g = dot(&v[1], &m, p);
                let l = (&b + p - &y) % p;
                row.push(vec![&f * &l % p, g * &l % p, dot(w, &t, p), f]);
            }
            if row.len() == 27 {
                println!("point={} x={a} y={b}", pts.len());
                pts.push(row);
                if pts.len() == 12 {
                    break 'outer;
                }
            }
        }
    }
    assert_eq!(pts.len(), 12);
    let mut rows = vec![];
    let mut labels = vec![];
    for i in 0..12 {
        for j in i + 1..12 {
            for k in j + 1..12 {
                let mut row = vec![];
                for l in 0..27 {
                    let (a, b, d) = (&pts[i][l], &pts[j][l], &pts[k][l]);
                    let s = det(a, b, d, p);
                    let scale = (&a[3] * &b[3] * &d[3]) % p;
                    let line = if l == 0 {
                        [i, j, k]
                            .iter()
                            .map(|&r| (&pts[r][0][2] + p - &y) % p)
                            .product::<N>()
                            % p
                    } else {
                        one()
                    };
                    row.push((s * line).pow(3) * scale.modinv(p).unwrap().pow(2) % p);
                }
                rows.push(row);
                labels.push((i, j, k));
            }
        }
    }
    let tr = (0..27)
        .map(|j| rows.iter().map(|r| r[j].clone()).collect())
        .collect();
    let piv = reduce(tr, p).1;
    println!("rank={}", piv.len());
    for i in &piv {
        println!("triple={:?} values={:?}", labels[*i], rows[*i]);
    }
    assert_eq!(piv.len(), 27);
}

#[cfg(test)]
mod tests {
    use super::*;
    // Independent fraction-free elimination with exact field divisions.
    fn determinant(mut a: Space, p: &N) -> N {
        let n = a.len();
        assert!(n > 0 && a.iter().all(|r| r.len() == n));
        let mut prev = one();
        let mut neg = false;
        for k in 0..n - 1 {
            let Some(i) = (k..n).find(|&i| a[i][k] != z()) else {
                return z();
            };
            if i != k {
                a.swap(i, k);
                neg = !neg;
            }
            let inv = prev.modinv(p).unwrap();
            let pivot = a[k].clone();
            for r in a.iter_mut().skip(k + 1) {
                for j in k + 1..n {
                    r[j] = (&r[j] * &pivot[k] + (p - &r[k]) * &pivot[j]) * &inv % p;
                }
            }
            prev = pivot[k].clone();
        }
        let d = &a[n - 1][n - 1];
        if neg {
            (p - d) % p
        } else {
            d.clone()
        }
    }
    #[test]
    fn retained_minor() {
        let (c, _) = geometry(false);
        let data = include_str!("../../../../research/p224_quotient_20261213/triples.txt");
        let mut rows: Space = data
            .lines()
            .filter_map(|l| l.split_once(" values="))
            .map(|(_, r)| {
                r.trim_matches(&['[', ']'][..])
                    .split(", ")
                    .map(|v| v.parse::<N>().unwrap())
                    .collect()
            })
            .collect();
        assert_eq!(rows.len(), 27);
        let d = determinant(rows.clone(), &c.p);
        println!("minor={d}");
        assert_ne!(d, z());
        rows[1] = rows[0].clone();
        assert_eq!(determinant(rows, &c.p), z());
    }
}
