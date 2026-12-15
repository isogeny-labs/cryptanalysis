//! Marked odd gradients of the independently constructed product quotient.
use super::{
    geometry, kernel, num, one, read, reduce,
    sign_audit::{base, decode, Field, F},
    z, Curve, Row, Space, N,
};
use sha2::{Digest, Sha256};
const K: [[usize; 6]; 3] = [[1, 0, 0, 0, 0, 1], [0, 1, 0, 1, 1, 0], [0, 0, 1, 1, 0, 1]];
fn sub(x: &N, y: &N, p: &N) -> N {
    (x + p - y % p) % p
}
fn add(i: usize, j: usize) -> usize {
    (i % 3 + j % 3) % 3 + 3 * ((i / 3 + j / 3) % 3)
}
fn valid(rows: &[[usize; 6]; 3]) -> bool {
    let mut set = std::collections::BTreeSet::new();
    for i in 0..27usize {
        let mut v = [0; 6];
        for (d, r) in [1, 3, 9].into_iter().zip(rows) {
            for (a, x) in v.iter_mut().zip(r) {
                *a = (*a + x * (i / d % 3)) % 3;
            }
        }
        if !set.insert(v) {
            return false;
        }
        for r in rows {
            if (0..3)
                .map(|j| v[2 * j] * r[2 * j + 1] + 2 * v[2 * j + 1] * r[2 * j])
                .sum::<usize>()
                % 3
                != 0
            {
                return false;
            }
        }
    }
    true
}
struct Model {
    field: Field,
    r: N,
}
impl Model {
    fn sum(&self, a: &Row, b: &Row) -> Row {
        let p = &self.field.p;
        if a[2] == z() {
            return b.clone();
        }
        if b[2] == z() {
            return a.clone();
        }
        let slope = if a[0] == b[0] {
            if a[1] != b[1] {
                return vec![z(), one(), z()];
            }
            sub(&(3u8 * a[0].pow(2)), &3u8.into(), p) * (2u8 * &self.r * &a[1]).modinv(p).unwrap()
                % p
        } else {
            sub(&a[1], &b[1], p) * sub(&a[0], &b[0], p).modinv(p).unwrap() % p
        };
        let x = sub(&(&self.r * slope.pow(2)), &(&a[0] + &b[0]), p);
        let y = sub(&(slope * sub(&a[0], &x, p)), &a[1], p);
        vec![x, y, one()]
    }
    fn points(&self) -> Space {
        let p = &self.field.p;
        assert_eq!(self.r.modpow(&((p - one()) >> 1), p), p - one());
        let a = vec![
            num("1758687569991944859802895851707374763474393614424456162194549815776"),
            one(),
            one(),
        ];
        let b = vec![
            num("2516625373531097568017099632483268812866273582284876867818364892596"),
            num("6969612036372497466310154386515536115724700258833715421213679970229"),
            one(),
        ];
        let multiples = |x: &Row| [vec![z(), one(), z()], x.clone(), self.sum(x, x)];
        let mut pts = vec![];
        for y in multiples(&b) {
            for x in multiples(&a) {
                let t = self.sum(&x, &y);
                let (x, y, w) = (&t[0], &t[1], &t[2]);
                assert_eq!(
                    (x.pow(3) + &self.field.b * w.pow(3)) % p,
                    (&self.r * y.pow(2) * w + 3u8 * x * w.pow(2)) % p
                );
                assert!(!pts.contains(&t));
                pts.push(t);
            }
        }
        for i in 0..9 {
            for j in 0..9 {
                assert_eq!(self.sum(&pts[i], &pts[j]), pts[add(i, j)]);
            }
        }
        pts
    }
}
fn mm(a: &Space, b: &Space, p: &N) -> Space {
    a.iter()
        .map(|r| {
            (0..3)
                .map(|j| (0..3).map(|i| &r[i] * &b[i][j]).sum::<N>() % p)
                .collect()
        })
        .collect()
}
fn translation(pts: &Space, t: usize, p: &N) -> Space {
    let mut eq = vec![];
    for i in 0..9 {
        let b = &pts[add(i, t)];
        for (j, k) in [(0, 1), (1, 2), (2, 0)] {
            let mut row = vec![z(); 9];
            for l in 0..3 {
                row[3 * j + l] = &b[k] * &pts[i][l] % p;
                row[3 * k + l] = (p - &b[j]) * &pts[i][l] % p;
            }
            eq.push(row);
        }
    }
    let sol = kernel(eq, p);
    assert_eq!(sol.len(), 1);
    let mut m: Space = sol[0].chunks(3).map(|x| x.to_vec()).collect();
    let mut inv = super::id(3);
    inv[1][1] = p - one();
    let jm = mm(&inv, &m, p);
    let e = &mm(&jm, &jm, p)[0][0];
    let d = &mm(&mm(&m, &m, p), &m, p)[0][0];
    let scale = e * d.modinv(p).unwrap() % p;
    for x in m.iter_mut().flatten() {
        *x = &*x * &scale % p;
    }
    let sq = mm(&m, &m, p);
    assert_eq!(mm(&sq, &m, p), super::id(3));
    assert_eq!(mm(&mm(&inv, &m, p), &inv, p), sq);
    m
}
fn digits(i: usize) -> [usize; 3] {
    [i % 3, i / 3 % 3, i / 9]
}
fn invariant(m: &[Space], p: &N) -> Row {
    let mut eq = vec![];
    for row in K {
        let a = [0, 2, 4].map(|j| &m[row[j] + 3 * row[j + 1]]);
        for i in 0..27 {
            let v = digits(i);
            let mut r: Row = (0..27)
                .map(|j| {
                    let u = digits(j);
                    (0..3).map(|k| &a[k][u[k]][v[k]]).product::<N>() % p
                })
                .collect();
            r[i] = sub(&r[i], &one(), p);
            eq.push(r);
        }
    }
    let mut s = kernel(eq, p);
    assert_eq!(s.len(), 1);
    s.remove(0)
}
fn calc(k: &Field, t: &Row, pts: &[Vec<F>; 3]) -> F {
    t.iter().enumerate().fold(base(z()), |s, (i, a)| {
        let term = digits(i)
            .into_iter()
            .enumerate()
            .fold(base(a.clone()), |x, (j, l)| k.mul(&x, &pts[j][l]));
        k.sum(&s, &term)
    })
}
fn gradients(model: &Model, t: &Row) -> Vec<Option<Vec<F>>> {
    let k = &model.field;
    let p = &k.p;
    let w = [z(), one(), z()];
    let v = k.frob(&w);
    let u = k.frob(&v);
    let mut out = vec![];
    for i in 0..64usize {
        let root = [0, 1, 2].map(|j| match ((i >> (j + 3)) & 1) + 2 * ((i >> j) & 1) {
            0 => Some(&u),
            1 => Some(&v),
            2 => Some(&w),
            _ => None,
        });
        let pts = root.map(|r| match r {
            Some(x) => vec![x.clone(), base(z()), base(one())],
            None => vec![base(z()), base(one()), base(z())],
        });
        let odd = ((i & 7) & (i >> 3)).count_ones() % 2 == 1;
        assert_eq!(calc(k, t, &pts) == base(z()), odd, "parity {i}");
        if !odd {
            out.push(None);
            continue;
        }
        let g: Vec<F> = (0..3)
            .map(|j| {
                let mut a = pts.clone();
                a[j] = match root[j] {
                    Some(x) => vec![
                        base(z()),
                        k.sum(&k.mul(&base(3u8.into()), &k.mul(x, x)), &base(p - 3u8)),
                        base(z()),
                    ],
                    None => vec![base(p - &model.r), base(z()), base(z())],
                };
                calc(k, t, &a)
            })
            .collect();
        assert!(g.iter().any(|x| *x != base(z())));
        out.push(Some(g));
    }
    out
}
fn equations(k: &Field, g: &[Option<Vec<F>>], labels: &[(usize, Vec<F>)]) -> Space {
    let mut rows = vec![];
    for (i, b) in labels {
        let a = g[*i].as_ref().unwrap();
        for (j, l) in [(0, 1), (1, 2), (2, 0)] {
            let mut r = vec![base(z()); 9];
            for h in 0..3 {
                r[3 * h + j] = k.mul(&a[h], &b[l]);
                r[3 * h + l] = k.mul(&base(&k.p - one()), &k.mul(&a[h], &b[j]));
            }
            for s in 0..3 {
                rows.push(r.iter().map(|x| x[s].clone()).collect());
            }
        }
    }
    rows
}
/// Compare the intrinsic gradient configuration against the pinned labeling.
///
/// # Panics
/// On invalid input, failed identities or marking mismatch.
pub fn replay() {
    pins();
    let mut bad_k = K;
    bad_k[0][1] = 1;
    bad_k[0][2] = 1;
    assert!(!valid(&bad_k));
    let (c, _) = geometry(false);
    let model = Model {
        field: Field {
            p: c.p.clone(),
            b: num("18958286285566608000408668544493926415504680968679321075787234672564"),
        },
        r: num("23262824917328850619534927041737880296449585999787473673423898970443"),
    };
    let k = &model.field;
    k.check();
    let p = &k.p;
    let pts = model.points();
    assert!(valid(&K));
    let m: Vec<_> = (0..9).map(|i| translation(&pts, i, p)).collect();
    for (a, x) in m.iter().zip(&pts) {
        generic(&model, a, x);
    }
    println!("kernel=27 generic_translations=9");
    let t = invariant(&m, p);
    for (i, x) in t.iter().enumerate() {
        if digits(i).iter().filter(|&&d| d == 1).count() % 2 == 1 {
            assert_eq!(x, &z());
        }
    }
    println!("tensor={t:?}");
    let g = gradients(&model, &t);
    let receipt = read(
        "p224_marking_descent_verification",
        "36b377107a9adf5be4d00d6e72f27832824a593e26a0de8b46c783aa41f02ca7",
    );
    let labels: Vec<_> = receipt["descended_lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| {
            let i = a["characteristic"]
                .as_array()
                .unwrap()
                .iter()
                .zip([8, 16, 32, 1, 2, 4])
                .map(|(x, d)| x.as_u64().unwrap() as usize * d)
                .sum::<usize>();
            let b = a["coefficients"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| decode(x, p))
                .collect::<Vec<F>>();
            (i, b)
        })
        .collect();
    assert_eq!(labels.len(), 28);
    assert_eq!(
        labels
            .iter()
            .map(|x| x.0)
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        28
    );
    for (_, line) in &labels {
        bitangent(k, &c, line);
    }
    println!("bitangents=28");
    let mut seen = std::collections::BTreeSet::new();
    for (_, v) in &labels {
        let h = inv(k, v.iter().find(|x| **x != zero()).unwrap());
        assert!(seen.insert(v.iter().map(|x| k.mul(x, &h)).collect::<Vec<_>>()));
    }
    for i in 0..4 {
        let v: Mat = labels
            .iter()
            .take(4)
            .enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(_, v)| v.1.clone())
            .collect();
        assert!(k.nonsingular(&v));
    }
    for d in 1..64 {
        assert!(labels
            .iter()
            .any(|(i, _)| !labels.iter().any(|(j, _)| i ^ d == *j)));
    }
    println!("distinct_lines=28 frame=true label_periods=0");
    let sol = kernel(equations(k, &g, &labels), p);
    println!("marking_dimension={}", sol.len());
    assert_eq!(sol.len(), 1);
    let matrix: Space = sol[0].chunks(3).map(|x| x.to_vec()).collect();
    assert_eq!(reduce(matrix.clone(), p).1.len(), 3);
    println!("marking={matrix:?}");
    let mut bad = labels.clone();
    bad[0].0 = labels[1].0;
    bad[1].0 = labels[0].0;
    assert!(kernel(equations(k, &g, &bad), p).is_empty());
    complexes(k, &c, &labels);
}

type V = Vec<F>;
type Mat = Vec<V>;
fn zero() -> F {
    base(z())
}
fn neg(k: &Field, x: &F) -> F {
    x.each_ref().map(|a| (&k.p - a) % &k.p)
}
fn diff(k: &Field, x: &F, y: &F) -> F {
    k.sum(x, &neg(k, y))
}
fn inv(k: &Field, x: &F) -> F {
    let y = k.frob(x);
    let n = k.mul(&y, &k.frob(&y));
    let d = k.mul(&n, x);
    assert_eq!(d, base(d[0].clone()));
    k.mul(&n, &base(d[0].modinv(&k.p).unwrap()))
}
fn mon(k: &Field, x: &F, n: usize) -> F {
    (0..n).fold(base(one()), |a, _| k.mul(&a, x))
}
fn echelon(k: &Field, mut a: Mat) -> (Mat, Vec<usize>) {
    let mut piv = vec![];
    for j in 0..a[0].len() {
        let t = piv.len();
        let Some(i) = (t..a.len()).find(|&l| a[l][j] != zero()) else {
            continue;
        };
        a.swap(t, i);
        let b = inv(k, &a[t][j]);
        for x in &mut a[t] {
            *x = k.mul(x, &b);
        }
        let row = a[t].clone();
        for (i, r) in a.iter_mut().enumerate() {
            if i == t || r[j] == zero() {
                continue;
            }
            let f = r[j].clone();
            for (x, y) in r.iter_mut().zip(&row) {
                *x = diff(k, x, &k.mul(&f, y));
            }
        }
        piv.push(j);
    }
    a.truncate(piv.len());
    (a, piv)
}
fn multiply(k: &Field, a: &V, b: &V) -> V {
    let mut v = vec![zero(); a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            v[i + j] = k.sum(&v[i + j], &k.mul(x, y));
        }
    }
    v
}
fn bitangent(k: &Field, c: &Curve, l: &V) {
    let i = l.iter().position(|v| *v != zero()).unwrap();
    let j = (i + 1) % 3;
    let h = (i + 2) % 3;
    let mut r = [vec![], vec![], vec![]];
    r[i] = vec![neg(k, &l[j]), neg(k, &l[h])];
    r[j] = vec![l[i].clone(), zero()];
    r[h] = vec![zero(), l[i].clone()];
    let mut v = vec![zero(); 5];
    for (a, b, x) in &c.terms {
        let mut term = vec![base(x.clone())];
        for (m, n) in r.iter().zip([*a, *b, 4 - a - b]) {
            for _ in 0..n {
                term = multiply(k, &term, m);
            }
        }
        for (u, w) in v.iter_mut().zip(term) {
            *u = k.sum(u, &w);
        }
    }
    if v[0] == zero() {
        v.reverse();
    }
    assert_ne!(v[0], zero());
    let d = inv(k, &v[0]);
    for x in &mut v {
        *x = k.mul(x, &d);
    }
    let half = base((&k.p + one()) / 2u8);
    let a = k.mul(&half, &v[1]);
    let b = k.mul(&half, &diff(k, &v[2], &k.mul(&a, &a)));
    let square = vec![base(one()), a, b];
    assert_eq!(v, multiply(k, &square, &square));
}
const SIX: [(usize, usize); 6] = [(0, 0), (1, 1), (2, 2), (0, 1), (0, 2), (1, 2)];
fn pair(k: &Field, x: &V, y: &V) -> V {
    SIX.iter()
        .map(|&(i, j)| {
            let a = k.mul(&x[i], &y[j]);
            if i == j {
                a
            } else {
                k.sum(&a, &k.mul(&x[j], &y[i]))
            }
        })
        .collect()
}
fn det3(k: &Field, x: &V, y: &V, w: &V) -> F {
    let mut v = zero();
    for (i, entry) in x.iter().enumerate() {
        let j = (i + 1) % 3;
        let h = (i + 2) % 3;
        v = k.sum(
            &v,
            &k.mul(entry, &diff(k, &k.mul(&y[j], &w[h]), &k.mul(&y[h], &w[j]))),
        );
    }
    v
}
fn complexes(k: &Field, c: &Curve, labels: &[(usize, V)]) {
    let mut seen = std::collections::BTreeSet::new();
    for d in 1..64 {
        let mut products = vec![];
        for (i, x) in labels {
            for (j, y) in labels {
                if i < j && i ^ j == d {
                    products.push(pair(k, x, y));
                }
            }
        }
        assert_eq!(products.len(), 6);
        let (net, piv) = echelon(k, products.clone());
        assert_eq!(piv.len(), 3);
        let pts: Mat = products
            .iter()
            .map(|v| piv.iter().map(|&j| v[j].clone()).collect())
            .collect();
        let (eq, q) = echelon(k, pts.iter().map(|v| pair(k, v, v)).collect());
        assert_eq!(q.len(), 5);
        reconstruct(k, c, &net, &eq, &q);
        let mut sig = vec![];
        for i in 0..6 {
            for j in i + 1..6 {
                let r: Vec<_> = (0..6).filter(|&a| a != i && a != j).collect();
                let bracket = |a: usize, b: usize| det3(k, &pts[i], &pts[r[a]], &pts[r[b]]);
                let a = k.mul(&bracket(0, 2), &bracket(1, 3));
                let b = k.mul(&bracket(0, 3), &bracket(1, 2));
                let c = diff(k, &a, &b);
                let num = mon(k, &k.sum(&k.mul(&a, &c), &k.mul(&b, &b)), 3);
                let den = mon(k, &k.mul(&a, &k.mul(&b, &c)), 2);
                sig.push(k.mul(&num, &inv(k, &den)));
            }
        }
        sig.sort();
        assert!(seen.insert(sig), "repeated complex invariant");
    }
    println!("distinct_complex_signatures={}", seen.len());
}

fn pins() {
    for (path, hash) in [
        (
            "handoff/nist_333_kernel_input.m",
            "48c4eb76510092f7a634adefe3744cc58df4f2fbfd0cbdf45e2379137fd695b4",
        ),
        (
            "src/finite_field_theta.py",
            "bf5566e3ccce6ea7667f0e2ea3f95021f49f096ed1b387bb2800fc5a5bf60df4",
        ),
    ] {
        let data = std::fs::read(format!(
            "{}/../experiments/nist-333-transfer-20261120/{path}",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        assert_eq!(format!("{:x}", Sha256::digest(data)), hash);
    }
}
// Expand a homogeneous cubic and the chord determinant as polynomials.
fn generic(model: &Model, m: &Space, t: &Row) {
    let p = &model.field.p;
    let mut f = vec![z(); 27];
    let mut g = vec![z(); 27];
    let idx = |i: usize, j: usize, k: usize| [i, j, k].iter().map(|&a| [1, 4, 0][a]).sum::<usize>();
    for i in 0..3 {
        for j in 0..3 {
            for k in 0..3 {
                let s = idx(i, j, k);
                g[s] += &m[0][i] * &m[0][j] * &m[0][k]
                    + &model.field.b * &m[2][i] * &m[2][j] * &m[2][k]
                    + (p - 3u8) * &m[0][i] * &m[2][j] * &m[2][k]
                    + (p - &model.r) * &m[1][i] * &m[1][j] * &m[2][k];
            }
        }
    }
    f[idx(0, 0, 0)] = one();
    f[idx(0, 2, 2)] = p - 3u8;
    f[0] = model.field.b.clone();
    f[idx(1, 1, 2)] = p - &model.r;
    let scale = &g[3] % p;
    assert_ne!(scale, z());
    for (x, y) in f.iter().zip(g) {
        assert_eq!(x * &scale % p, y % p);
    }
    if t[2] == z() {
        assert_eq!(m, &super::id(3));
        return;
    }
    let mut h = vec![z(); 27];
    for i in 0..3 {
        let j = (i + 1) % 3;
        let l = (i + 2) % 3;
        for s in 0..3 {
            let signed = |r: usize| {
                if r == 1 {
                    p - &m[r][s]
                } else {
                    m[r][s].clone()
                }
            };
            h[idx(i, s, 2)] += &t[j] * signed(l) + (p - &t[l]) * signed(j);
        }
    }
    assert!(h.iter().all(|x| x % p == z()));
}
fn reconstruct(k: &Field, c: &Curve, net: &Mat, eq: &Mat, piv: &[usize]) {
    let free = (0..6).find(|j| !piv.contains(j)).unwrap();
    let mut b = vec![vec![zero(); 3]; 3];
    for (l, &(i, j)) in SIX.iter().enumerate() {
        let x = if l == free {
            base(one())
        } else {
            neg(k, &eq[piv.iter().position(|&v| v == l).unwrap()][free])
        };
        b[i][j] = x.clone();
        b[j][i] = x;
    }
    assert!(k.nonsingular(&b));
    let mut quartic = vec![zero(); 25];
    for i in 0..3 {
        for j in 0..3 {
            let a = (i + 1) % 3;
            let d = (i + 2) % 3;
            let e = (j + 1) % 3;
            let f = (j + 2) % 3;
            let co = diff(k, &k.mul(&b[a][e], &b[d][f]), &k.mul(&b[a][f], &b[d][e]));
            for (l, &(s, t)) in SIX.iter().enumerate() {
                for (r, &(u, v)) in SIX.iter().enumerate() {
                    let ix = [s, t, u, v].iter().map(|&a| [1, 5, 0][a]).sum::<usize>();
                    quartic[ix] = k.sum(&quartic[ix], &k.mul(&co, &k.mul(&net[i][l], &net[j][r])));
                }
            }
        }
    }
    assert_ne!(quartic[4], zero());
    for (i, j, x) in &c.terms {
        assert_eq!(quartic[i + 5 * j], k.mul(&quartic[4], &base(x.clone())));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn isotropy_and_rank() {
        assert!(valid(&K));
        let mut dependent = K;
        dependent[2] = K[1];
        assert!(!valid(&dependent));
        let mut wrong = K;
        wrong[0][2] = 1;
        assert!(!valid(&wrong));
    }
    #[test]
    fn inversion() {
        let k = Field {
            p: 7u8.into(),
            b: one(),
        };
        k.check();
        for a in 0..7u8 {
            let x = [a.into(), one(), one()];
            assert_eq!(k.mul(&x, &inv(&k, &x)), base(one()));
        }
    }
}
