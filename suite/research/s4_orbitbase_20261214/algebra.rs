// Field elements are base-p digits in the power basis, low coefficient first.
use std::collections::{BTreeMap, BTreeSet};
type V = Vec<u8>;
type M = Vec<V>;
type E = [usize; 3];
type Poly = BTreeMap<E, u8>;
const ONE: E = [0; 3];
const X: E = [1, 0, 0];
const Y: E = [0, 1, 0];
const Z: E = [0, 0, 1];
const PERMS: [E; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];
fn plus(x: E, y: E) -> E {
    std::array::from_fn(|i| x[i] + y[i])
}
fn unit(n: usize, i: usize) -> V {
    let mut v = vec![0; n];
    v[i] = 1;
    v
}
fn elementary() -> [Poly; 3] {
    [
        Poly::from([(X, 1), (Y, 1), (Z, 1)]),
        Poly::from([(plus(X, Y), 1), (plus(X, Z), 1), (plus(Y, Z), 1)]),
        Poly::from([([1; 3], 1)]),
    ]
}

struct Field {
    q: usize,
    add: M,
    mul: M,
    neg: V,
    inv: V,
}
impl Field {
    fn new(p: usize, modulus: &[usize]) -> Self {
        let d = modulus.len();
        assert!((2..=256).contains(&p) && (2..p).all(|i| p % i != 0));
        assert!((1..=8).contains(&d) && modulus.iter().all(|&a| a < p));
        let q = p
            .checked_pow(d as u32)
            .expect("field order exceeds byte encoding");
        assert!(q <= 256);
        let digits = |x: usize| (0..d).map(|i| x / p.pow(i as u32) % p).collect::<Vec<_>>();
        let encode = |a: &[usize]| a.iter().rev().fold(0, |z, &x| z * p + x % p) as u8;
        let mut add = vec![vec![0; q]; q];
        let mut mul = add.clone();
        for i in 0..q {
            for j in 0..q {
                let (x, y) = (digits(i), digits(j));
                let mut z = vec![0; 2 * d - 1];
                add[i][j] = encode(&(0..d).map(|k| x[k] + y[k]).collect::<Vec<_>>());
                for a in 0..d {
                    for b in 0..d {
                        z[a + b] += x[a] * y[b]
                    }
                }
                for k in (d..z.len()).rev() {
                    for a in 0..d {
                        z[k - d + a] = (z[k - d + a] + p - z[k] * modulus[a] % p) % p
                    }
                }
                mul[i][j] = encode(&z[..d]);
            }
        }
        let neg = add
            .iter()
            .map(|r| r.iter().position(|&a| a == 0).unwrap() as u8)
            .collect();
        let mut inv = vec![0; q];
        for x in 1..q {
            inv[x] = mul[x]
                .iter()
                .position(|&a| a == 1)
                .expect("reducible modulus") as u8
        }
        Self {
            q,
            add,
            mul,
            neg,
            inv,
        }
    }
    fn a(&self, x: u8, y: u8) -> u8 {
        self.add[x as usize][y as usize]
    }
    fn m(&self, x: u8, y: u8) -> u8 {
        self.mul[x as usize][y as usize]
    }
    fn minus(&self, x: u8) -> u8 {
        self.neg[x as usize]
    }
    fn axpy(&self, dst: &mut [u8], x: u8, src: &[u8]) {
        if x == 0 {
            return;
        }
        assert_eq!(dst.len(), src.len());
        let row = &self.mul[x as usize];
        for (z, &y) in dst.iter_mut().zip(src) {
            if y != 0 {
                *z = self.a(*z, row[y as usize])
            }
        }
    }
    fn apply(&self, r: &[u8], mat: &M) -> V {
        let mut v = vec![0; mat[0].len()];
        for (&c, b) in r.iter().zip(mat) {
            self.axpy(&mut v, c, b)
        }
        v
    }
    fn factor(&self, xs: &[u8]) -> V {
        let mut h = vec![1];
        for &x in xs {
            let mut g = vec![0];
            g.extend(&h);
            self.axpy(&mut g[..h.len()], self.minus(x), &h);
            h = g
        }
        assert_eq!(h.pop(), Some(1));
        h
    }
    // Project coefficients to nonpivot columns modulo the supplied row space.
    fn quotient(&self, mut a: M) -> (Vec<usize>, M) {
        let d = a.len();
        let mut pivots = vec![];
        let mut free = vec![];
        for j in 0..d {
            let k = pivots.len();
            if let Some(i) = (k..d).find(|&i| a[i][j] != 0) {
                a.swap(k, i);
                let p = &mut a[k];
                let b = self.inv[p[j] as usize];
                for z in &mut p[j..] {
                    *z = self.m(b, *z)
                }
                let row = p.clone();
                for (i, r) in a.iter_mut().enumerate() {
                    if i != k {
                        let x = self.minus(r[j]);
                        self.axpy(&mut r[j..], x, &row[j..])
                    }
                }
                pivots.push(j)
            } else {
                free.push(j)
            }
        }
        let mut nf = vec![vec![0; free.len()]; d];
        for (k, &i) in free.iter().enumerate() {
            nf[i][k] = 1
        }
        for (&i, r) in pivots.iter().zip(a) {
            for (k, &j) in free.iter().enumerate() {
                nf[i][k] = self.minus(r[j])
            }
        }
        (free, nf)
    }
}

struct Tensor<'a> {
    f: &'a Field,
    h: [V; 3],
    orbits: Vec<BTreeSet<E>>,
}
impl<'a> Tensor<'a> {
    fn new(f: &'a Field, key: &[V; 3]) -> Self {
        let h = std::array::from_fn(|i| f.factor(&key[i]));
        let mut orbits = vec![];
        for i in 0..h[0].len() {
            for j in 0..h[1].len() {
                for k in 0..h[2].len() {
                    let e = [i, j, k];
                    let orbit: BTreeSet<_> = PERMS
                        .iter()
                        .filter(|p| (0..3).all(|b| key[b] == key[p[b]]))
                        .map(|p| p.map(|b| e[b]))
                        .collect();
                    if orbit.first() == Some(&e) {
                        orbits.push(orbit)
                    }
                }
            }
        }
        assert!(orbits.len() <= 12);
        Self { f, h, orbits }
    }
    fn rem(&self, mut p: Poly) -> Poly {
        let mut out = Poly::new();
        while let Some((mut e, c)) = p.pop_last() {
            if c == 0 {
                continue;
            }
            if let Some(k) = (0..3).find(|&i| e[i] >= self.h[i].len()) {
                let lo = e[k] - self.h[k].len();
                for (j, &v) in self.h[k].iter().enumerate() {
                    if v != 0 {
                        e[k] = lo + j;
                        let z = p.entry(e).or_default();
                        *z = self.f.a(*z, self.f.m(self.f.minus(c), v))
                    }
                }
            } else {
                out.insert(e, c);
            }
        }
        out
    }
    // Multiply by the sum of DISTINCT monomials, then read ONE coefficient per orbit.
    fn row(&self, i: usize, b: &Poly) -> V {
        let mut p = Poly::new();
        for &e in &self.orbits[i] {
            for (&m, &x) in b {
                let v = p.entry(plus(e, m)).or_default();
                *v = self.f.a(*v, x)
            }
        }
        let r = self.rem(p);
        self.orbits
            .iter()
            .map(|o| {
                let x = *r.get(o.first().unwrap()).unwrap_or(&0);
                assert!(o.iter().all(|e| *r.get(e).unwrap_or(&0) == x));
                x
            })
            .collect()
    }
    fn solve(&self, q: &Poly) -> Part {
        let b = self.rem(q.clone());
        let (free, nf) = self
            .f
            .quotient((0..self.orbits.len()).map(|i| self.row(i, &b)).collect());
        let act = elementary().map(|g| {
            free.iter()
                .map(|&i| self.f.apply(&self.row(i, &g), &nf))
                .collect()
        });
        Part {
            one: nf[0].clone(),
            act,
        }
    }
}
struct Part {
    one: V,
    act: [M; 3],
}
struct Family<'a> {
    f: &'a Field,
    q: Poly,
    cache: BTreeMap<[V; 3], Part>,
}
impl<'a> Family<'a> {
    fn new(f: &'a Field, q: Poly) -> Self {
        for (&e, &x) in &q {
            assert!((x as usize) < f.q && x != 0);
            assert!(
                PERMS.iter().all(|p| q.get(&p.map(|i| e[i])) == Some(&x)),
                "expected a symmetric polynomial"
            )
        }
        Self {
            f,
            q,
            cache: BTreeMap::new(),
        }
    }
    fn construct(&mut self, mut xs: V) -> Table {
        xs.sort_unstable();
        assert!(
            !xs.is_empty()
                && xs.windows(2).all(|p| p[0] < p[1])
                && (*xs.last().unwrap() as usize) < self.f.q
        );
        let mut g: Vec<V> = xs.chunks(2).map(|x| x.to_vec()).collect();
        if g.len() > 1 && g.last().unwrap().len() == 1 {
            let v = g.pop().unwrap();
            g.last_mut().unwrap().extend(v)
        }
        let mut keys = vec![];
        for i in 0..g.len() {
            for j in i..g.len() {
                for k in j..g.len() {
                    let key = [g[i].clone(), g[j].clone(), g[k].clone()];
                    self.cache
                        .entry(key.clone())
                        .or_insert_with(|| Tensor::new(self.f, &key).solve(&self.q));
                    keys.push(key)
                }
            }
        }
        let parts: Vec<_> = keys
            .iter()
            .map(|k| &self.cache[k])
            .filter(|p| !p.one.is_empty())
            .collect();
        emit(self.f, &parts)
    }
}

struct Table {
    n: usize,
    k: usize,
    basis: Vec<E>, // first k selected from 1,u,v,r, then auxiliary monomials
    map: M,        // old slots in new coordinates
    rhs: M,        // unordered products, constant excluded
}
struct Span<'a> {
    f: &'a Field,
    piv: Vec<Option<(V, V)>>,
}
impl Span<'_> {
    fn express(&self, mut v: V) -> (V, V) {
        let mut coords = vec![0; v.len()];
        for (j, p) in self.piv.iter().enumerate() {
            if v[j] != 0 {
                if let Some((row, c)) = p {
                    let x = v[j];
                    self.f.axpy(&mut v[j..], self.f.minus(x), &row[j..]);
                    self.f.axpy(&mut coords, x, c);
                }
            }
        }
        (v, coords)
    }
    fn insert(&mut self, v: V, index: usize) -> bool {
        let (mut rest, mut coord) = self.express(v);
        let Some(j) = rest.iter().position(|&x| x != 0) else {
            return false;
        };
        let scale = self.f.inv[rest[j] as usize];
        for y in &mut rest {
            *y = self.f.m(*y, scale)
        }
        for y in &mut coord {
            *y = self.f.m(self.f.minus(*y), scale)
        }
        coord[index] = scale;
        assert!(self.piv[j].replace((rest, coord)).is_none());
        true
    }
    fn convert(&self, v: V) -> V {
        let (rest, coord) = self.express(v);
        assert!(rest.iter().all(|&x| x == 0));
        coord
    }
}
fn step(f: &Field, parts: &[&Part], v: &V, k: usize) -> V {
    let mut out = vec![];
    let mut offset = 0;
    for p in parts {
        let end = offset + p.one.len();
        out.extend(f.apply(&v[offset..end], &p.act[k]));
        offset = end
    }
    assert_eq!(offset, v.len());
    out
}
fn emit(f: &Field, parts: &[&Part]) -> Table {
    let one: V = parts.iter().flat_map(|p| p.one.iter().copied()).collect();
    let n = one.len();
    if n == 0 {
        return Table {
            n,
            k: 0,
            basis: vec![],
            map: (0..4).map(|i| unit(4, i)).collect(),
            rhs: vec![
                unit(4, 2),
                vec![0; 4],
                vec![0; 4],
                unit(4, 0),
                vec![0; 4],
                unit(4, 0),
            ],
        };
    }
    let mut span = Span {
        f,
        piv: vec![None; n],
    };
    let mut basis = vec![];
    let mut powers = vec![];
    let mut parent = vec![];
    let mut original = vec![];
    for (i, e) in [ONE, X, Y, Z].into_iter().enumerate() {
        let v = if i == 0 {
            one.clone()
        } else {
            step(f, parts, &one, i - 1)
        };
        let keep = span.insert(v.clone(), basis.len());
        original.push((v.clone(), keep));
        if keep {
            basis.push(e);
            powers.push(v);
            parent.push((0, i.saturating_sub(1)))
        }
    }
    let k = basis.len();
    let mut head = 1;
    while basis.len() < n {
        assert!(head < basis.len(), "elementary span did not grow");
        for (j, e) in [X, Y, Z].into_iter().enumerate() {
            let v = step(f, parts, &powers[head], j);
            if span.insert(v.clone(), basis.len()) {
                basis.push(plus(basis[head], e));
                powers.push(v);
                parent.push((head, j))
            }
            if basis.len() == n {
                break;
            }
        }
        head += 1
    }
    let s = n + 4 - k;
    let mut map = vec![];
    let mut residual = n;
    for (v, keep) in original {
        let mut row = span.convert(v);
        row.resize(s, 0);
        if !keep {
            row[residual] = 1;
            residual += 1
        }
        map.push(row)
    }
    for slot in k..n {
        map.push(unit(s, slot))
    }
    assert_eq!(residual, s);
    let mut rhs = vec![];
    // Multiply the retained left factor by all basis elements via the parent tree.
    for i in 1..s {
        let mut product = if i < n {
            vec![powers[i].clone()]
        } else {
            vec![]
        };
        if i < n {
            for &(prev, j) in parent.iter().skip(1) {
                let v = step(f, parts, &product[prev], j);
                product.push(v)
            }
        }
        for j in i..s {
            let mut row = vec![0; s];
            if j < n {
                row[..n].copy_from_slice(&span.convert(product[j].clone()));
                if s == n + 1 && i == 1 && j == 1 {
                    row[n] = f.a(1, f.minus(row[0]))
                }
            } else if i == j {
                row[if i + 1 == s { n } else { i + 1 }] = 1
            }
            rhs.push(row)
        }
    }
    Table {
        n,
        k,
        basis,
        map,
        rhs,
    }
}
