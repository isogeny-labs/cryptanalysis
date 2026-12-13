//! Conjugate-pair witness over a quadratic extension.
use super::{basis, geometry, num, one, params, rank, z, Curve, N};
#[derive(Clone, Default, PartialEq, Eq, Debug)]
struct E(N, N);
type V = Vec<E>;
type S = Vec<V>;
fn real(x: N) -> E {
    E(x, z())
}
fn unit(n: usize, i: usize) -> V {
    let mut v = vec![E::default(); n];
    v[i] = real(one());
    v
}
fn id(n: usize) -> S {
    (0..n).map(|i| unit(n, i)).collect()
}
impl E {
    fn zero(&self) -> bool {
        self.0.bits() == 0 && self.1.bits() == 0
    }
    fn add_product(&mut self, a: &Self, b: &Self, r: &N) {
        self.0 += &a.0 * &b.0 + r * &a.1 * &b.1;
        self.1 += &a.1 * &b.0 + &a.0 * &b.1;
    }
    fn reduce(&mut self, p: &N) {
        self.0 %= p;
        self.1 %= p;
    }
    fn neg(&self, p: &N) -> Self {
        E((p - &self.0) % p, (p - &self.1) % p)
    }
    fn conj(&self, p: &N) -> Self {
        E(self.0.clone(), (p - &self.1) % p)
    }
}
struct Ext<'a> {
    c: &'a Curve,
    r: N,
}
impl<'a> Ext<'a> {
    fn new(c: &'a Curve, r: N) -> Self {
        let p = &c.p;
        assert_eq!(
            r.modpow(&((p - one()) >> 1), p),
            p - one(),
            "split extension"
        );
        Self { c, r }
    }
    fn mul(&self, x: &E, y: &E) -> E {
        let mut t = E::default();
        t.add_product(x, y, &self.r);
        t.reduce(&self.c.p);
        t
    }
    fn inv(&self, x: &E) -> E {
        let p = &self.c.p;
        let y = x.conj(p);
        let f = self.mul(x, &y).0.modinv(p).unwrap();
        self.mul(&y, &real(f))
    }
    fn reduce(&self, mut a: S) -> (S, Vec<usize>) {
        let p = &self.c.p;
        let mut piv = vec![];
        for j in 0..a[0].len() {
            let k = piv.len();
            let Some(i) = (k..a.len()).find(|i| !a[*i][j].zero()) else {
                continue;
            };
            a.swap(i, k);
            let inv = self.inv(&a[k][j]);
            for x in &mut a[k][j..] {
                if !x.zero() {
                    *x = self.mul(x, &inv);
                }
            }
            let row = a[k].clone();
            for (i, b) in a.iter_mut().enumerate() {
                if i == k || b[j].zero() {
                    continue;
                }
                let t = b[j].neg(p);
                for (x, y) in b[j..].iter_mut().zip(&row[j..]) {
                    if !y.zero() {
                        x.add_product(&t, y, &self.r);
                        x.reduce(p);
                    }
                }
            }
            piv.push(j);
            if piv.len() == a.len() {
                break;
            }
        }
        a.truncate(piv.len());
        (a, piv)
    }
    fn kernel(&self, a: S) -> S {
        let n = a[0].len();
        let (b, piv) = self.reduce(a);
        (0..n)
            .filter(|j| !piv.contains(j))
            .map(|j| {
                let mut v = unit(n, j);
                for (i, &k) in piv.iter().enumerate() {
                    v[k] = b[i][j].neg(&self.c.p);
                }
                v
            })
            .collect()
    }
    fn product(&self, a: &V, b: &V) -> V {
        let mut v = vec![E::default(); 46];
        for (i, x) in a.iter().enumerate().filter(|(_, x)| !x.zero()) {
            for (j, y) in b.iter().enumerate().filter(|(_, y)| !y.zero()) {
                let mut f = E::default();
                f.add_product(x, y, &self.r);
                for (k, c) in &self.c.products[i][j] {
                    v[*k].0 += &f.0 * c;
                    v[*k].1 += &f.1 * c;
                }
            }
        }
        for x in &mut v {
            x.reduce(&self.c.p);
        }
        v
    }
    fn span(&self, a: &[V], b: &S, n: usize) -> S {
        let mut rows = vec![];
        for x in a {
            for y in b {
                rows.push(self.product(x, y));
            }
            rows = self.reduce(rows).0;
            if rows.len() == n {
                return rows;
            }
        }
        panic!("span dimension")
    }
    fn quotient(&self, b: &S, w: S, n: usize) -> S {
        let normals = self.kernel(w);
        let mut rows = vec![];
        for y in b {
            let products: S = id(22).iter().map(|x| self.product(x, y)).collect();
            for f in &normals {
                rows.push(
                    products
                        .iter()
                        .map(|row| {
                            let mut t = E::default();
                            for (a, b) in row.iter().zip(f) {
                                if !a.zero() && !b.zero() {
                                    t.add_product(a, b, &self.r);
                                }
                            }
                            t.reduce(&self.c.p);
                            t
                        })
                        .collect(),
                );
            }
            rows = self.reduce(rows).0;
            assert!(rows.len() <= 22 - n);
            if rows.len() == 22 - n {
                break;
            }
        }
        let k = self.kernel(rows);
        if n != 0 {
            assert_eq!(k.len(), n);
        }
        k
    }
    fn flip(&self, a: &S, b: &S) -> S {
        let d = self.quotient(&id(22), self.span(a, b, 30), 6);
        self.quotient(&d, self.span(&d[..1], &id(22), 22), 14)
    }
    fn zero(&self) -> S {
        self.c
            .zero()
            .into_iter()
            .map(|v| v.into_iter().map(real).collect())
            .collect()
    }
    fn trivial(&self, a: &S) -> bool {
        !self
            .quotient(a, self.span(&a[..1], &self.zero(), 14), 0)
            .is_empty()
    }
    fn killed(&self, d: &S, n: &N) -> bool {
        assert!(n.bits() > 0);
        let neg = self.flip(d, &self.zero());
        let mut a = d.clone();
        let mut pos = true;
        for i in (0..n.bits() - 1).rev() {
            a = self.flip(&a, &a);
            pos = !pos;
            if n.bit(i) {
                a = self.flip(&a, if pos { d } else { &neg });
                pos = !pos;
            }
        }
        self.trivial(&a)
    }
    // D = H_infinity + residual of Q on Y=qZ + P
    fn point(&self, x: &E, y: &N, q: &N) -> S {
        let p = &self.c.p;
        assert_ne!(q, y);
        let mut powers = vec![real(one())];
        for i in 0..5 {
            powers.push(self.mul(&powers[i], x));
        }
        let mut g = vec![z(); 5];
        let mut val = E::default();
        for (i, j, c) in &self.c.terms {
            g[*i] = (&g[*i] + c * q.pow(*j as u32)) % p;
            val.add_product(&powers[*i], &real(c * y.pow(*j as u32)), &self.r);
        }
        val.reduce(p);
        assert!(val.zero(), "point off curve");
        assert_eq!(g[0], z());
        assert_eq!(g[4], one());
        let b = basis(5);
        let mut rows = vec![vec![E::default(); b.len()]; 4];
        for (h, &(i, j)) in b.iter().enumerate() {
            let a = q.pow(j as u32) % p;
            if i < 3 {
                rows[i][h] = real(a);
            } else {
                for k in 0..3 {
                    rows[k][h] = real((&g[k + 1] * (p - &a)) % p);
                }
            }
            rows[3][h] = self.mul(&powers[i], &real(y.pow(j as u32)));
        }
        let v = self.kernel(rows);
        assert_eq!(v.len(), 14);
        v.iter()
            .map(|w| {
                let mut row = vec![E::default(); 22];
                for (j, m) in b.iter().enumerate() {
                    row[basis(6).iter().position(|a| a == m).unwrap()] = w[j].clone();
                }
                row
            })
            .collect()
    }
    fn difference(&self, x: &E, y: &N, q: &N) -> S {
        let a = self.point(x, y, q);
        let b = self.point(&x.conj(&self.c.p), y, q);
        let d = self.flip(&b, &self.flip(&a, &self.zero()));
        assert!(!self.trivial(&d));
        d
    }
}
fn select(c: &Curve) -> (N, N, N) {
    let p = &c.p;
    for k in 0..256u32 {
        let y = N::from(k);
        if y >= *p {
            break;
        }
        let mut f = vec![z(); 5];
        for (i, j, a) in &c.terms {
            f[*i] = (&f[*i] + a * y.pow(*j as u32)) % p;
        }
        let g = rank::gcd(
            f.clone(),
            rank::minus(rank::power(vec![z(), one()], p, &f, p), 1, p),
            p,
        );
        if g.len() != 3 {
            continue;
        }
        let (h, rem) = rank::div(f, &g, p);
        assert!(rem.is_empty());
        assert_eq!(h[2], one());
        let u = (p - &h[1]) * N::from(2u8).modinv(p).unwrap() % p;
        let r = (&u * &u + p - &h[0]) % p;
        if r.modpow(&((p - one()) >> 1), p) == p - one() {
            return (y, u, r);
        }
    }
    panic!("no fiber")
}
/// Check one exact quadratic factor on the pinned quartic.
///
/// # Panics
/// On invalid geometry, a failed order check or insufficient modulus.
pub fn replay() {
    let (c, [first, base]) = geometry(false);
    let (p, n) = params(false);
    let (y, u, r) = select(&c);
    println!("y={y} u={u} r={r}");
    let e = Ext::new(&c, r);
    let d = e.difference(&E(u, one()), &y, &base);
    println!("conjugate difference nonzero");
    assert!(e.killed(&d, &n));
    println!("n kills conjugate difference");
    let m = (&p + one()) * 2u8 - &n;
    let q = num("177594041488131583478651368420021457");
    let a = c.witness(z(), first, base);
    assert_eq!(&m % &q, z());
    assert!(c.principal(&a, &m));
    assert!(!c.principal(&a, &(&m / &q)));
    let abs_t = &p + one() - &n;
    let bound = ((one() << 113usize) + &abs_t).pow(3);
    assert!(p < (one() << 224usize));
    assert!(q < n && n < bound && &q * &n > bound);
    println!("qn={} bound={bound}", &q * &n);
    println!("factor=1+{abs_t}T+{p}T^2");
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Curve {
        Curve::new(
            3u8.into(),
            vec![(4, 0, one()), (0, 4, one()), (0, 0, 2u8.into())],
        )
    }
    #[test]
    fn anti_order() {
        // #2754, Fermat quartic over F3 has L(T)=(1+3T²)^3.
        let c = fixture();
        let (y, u, r) = select(&c);
        assert_eq!((&y, &u, &r), (&z(), &z(), &N::from(2u8)));
        let e = Ext::new(&c, r);
        let d = e.difference(&E(u, one()), &y, &one());
        assert!(e.killed(&d, &64u8.into()));
        assert!(!e.killed(&d, &65u8.into()));
        for a in 0u8..3 {
            for b in 0u8..3 {
                let x = E(a.into(), b.into());
                assert_eq!(e.mul(&e.mul(&x, &x), &x), x.conj(&c.p));
                if !x.zero() {
                    assert_eq!(e.mul(&x, &e.inv(&x)), real(one()));
                }
            }
        }
    }
    #[test]
    #[should_panic(expected = "split extension")]
    fn reject_split() {
        Ext::new(&fixture(), one());
    }
    #[test]
    #[should_panic(expected = "point off curve")]
    fn reject_changed() {
        let c = fixture();
        Ext::new(&c, 2u8.into()).point(&E(one(), one()), &z(), &one());
    }
}
