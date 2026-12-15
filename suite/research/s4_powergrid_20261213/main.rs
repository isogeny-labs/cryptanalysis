// Direct construction from a node polynomial and resultant over F13.
use std::{collections::BTreeMap, env, fs, io::Write};
type E = [usize; 3];
type Poly = BTreeMap<E, u8>;
type V = Vec<u8>;
type Matrix = Vec<V>;
const INV: [u8; 13] = [0, 1, 7, 9, 10, 8, 11, 2, 5, 3, 4, 6, 12];
const ONE: E = [0; 3];
const X: E = [1, 0, 0];
const Y: E = [0, 1, 0];
const Z: E = [0, 0, 1];
fn plus(a: E, b: E) -> E {
    std::array::from_fn(|i| a[i] + b[i])
}
fn unit(d: usize, j: usize) -> V {
    let mut a = vec![0; d];
    a[j] = 1;
    a
}

#[derive(Default)]
struct Cost {
    mul: u64,
    add: u64,
    inv: u64,
}
impl Cost {
    fn times(&mut self, a: u8, b: u8) -> u8 {
        self.mul += 1;
        a * b % 13
    }
    fn add(&mut self, a: u8, b: u8) -> u8 {
        self.add += 1;
        (a + b) % 13
    }
    fn sub(&mut self, a: u8, b: u8) -> u8 {
        self.add += 1;
        (13 + a - b) % 13
    }
    fn stage(&mut self, s: &str) {
        println!("{s},{},{},{}", self.mul, self.add, self.inv);
        *self = Self::default()
    }
    fn axpy(&mut self, v: &mut [u8], x: u8, y: &[u8], minus: bool) {
        assert_eq!(v.len(), y.len());
        if x == 0 {
            return;
        }
        for (z, &a) in v.iter_mut().zip(y) {
            if a == 0 {
                continue;
            }
            let p = self.times(x, a);
            *z = if minus {
                self.sub(*z, p)
            } else {
                self.add(*z, p)
            };
        }
    }
    fn scale(&mut self, x: u8, v: &mut [u8]) {
        assert_ne!(x, 0);
        self.inv += 1;
        for z in v {
            if *z != 0 {
                *z = self.times(*z, INV[x as usize])
            }
        }
    }
    fn apply(&mut self, r: &[u8], m: &Matrix) -> V {
        assert_eq!(r.len(), m.len());
        let mut v = vec![0; m[0].len()];
        for (&x, y) in r.iter().zip(m) {
            self.axpy(&mut v, x, y, false)
        }
        v
    }
    fn product(&mut self, a: &Poly, b: &Poly) -> Poly {
        let mut p = Poly::new();
        for (&i, &x) in a {
            for (&j, &y) in b {
                let z = p.entry(plus(i, j)).or_default();
                let v = self.times(x, y);
                *z = self.add(*z, v)
            }
        }
        p.retain(|_, v| *v != 0);
        p
    }
    fn combine(&mut self, a: &Poly, b: &Poly, minus: bool) -> Poly {
        let mut p = a.clone();
        for (&e, &x) in b {
            let z = p.entry(e).or_default();
            *z = if minus {
                self.sub(*z, x)
            } else {
                self.add(*z, x)
            }
        }
        p.retain(|_, v| *v != 0);
        p
    }
    fn quad(&mut self, x: Poly, y: Poly) -> [Poly; 3] {
        let one = Poly::from([(ONE, 1)]);
        let four = Poly::from([(ONE, 4)]);
        let s = self.combine(&x, &y, false);
        let d = self.combine(&x, &y, true);
        let p = self.product(&x, &y);
        let m = self.combine(&p, &one, true);
        let l = self.combine(&p, &one, false);
        let a = self.product(&d, &d);
        let sl = self.product(&s, &l);
        let b0 = self.product(&sl, &Poly::from([(ONE, 11)]));
        let b = self.combine(&b0, &four, true);
        let m2 = self.product(&m, &m);
        let fs = self.product(&four, &s);
        [a, b, self.combine(&m2, &fs, true)]
    }
    fn minor(&mut self, a: &Poly, b: &Poly, c: &Poly, d: &Poly) -> Poly {
        let ab = self.product(a, b);
        let cd = self.product(c, d);
        self.combine(&ab, &cd, true)
    }
    fn quartic(&mut self, t: u8) -> Poly {
        let [a, b, c] = self.quad(Poly::from([(X, 1)]), Poly::from([(Y, 1)]));
        let [d, e, f] = self.quad(
            Poly::from([(Z, 1)]),
            if t == 0 {
                Poly::new()
            } else {
                Poly::from([(ONE, t)])
            },
        );
        let p = self.minor(&a, &f, &c, &d);
        let q = self.minor(&a, &e, &b, &d);
        let r = self.minor(&b, &f, &c, &e);
        self.minor(&p, &p, &q, &r)
    }
    fn node(&mut self, mask: usize) -> V {
        let mut h = vec![1];
        for x in 0..13 {
            if mask & (1 << x) != 0 {
                let mut v = vec![0];
                v.extend(&h);
                for (j, &y) in h.iter().enumerate() {
                    if x != 0 && y != 0 {
                        let p = self.times(x, y);
                        v[j] = self.sub(v[j], p)
                    }
                }
                h = v;
            }
        }
        assert_eq!(h.pop(), Some(1));
        h
    }
}

struct Grid {
    h: V,
    basis: Vec<E>,
    id: BTreeMap<E, usize>,
}
impl Grid {
    fn new(h: V) -> Self {
        let mut basis = vec![];
        let w = h.len();
        for i in 0..w {
            for j in i..w {
                for k in j..w {
                    basis.push([i, j, k])
                }
            }
        }
        basis.reverse();
        let id = basis.iter().enumerate().map(|(i, &e)| (e, i)).collect();
        Self { h, basis, id }
    }
    // Multiply an unsymmetrized representative, reduce, then apply the Reynolds average.
    fn row(&self, m: E, p: &Poly, c: &mut Cost) -> V {
        let mut terms: Poly = p.iter().map(|(&e, &v)| (plus(m, e), v)).collect();
        let mut out = vec![0; self.basis.len()];
        let w = self.h.len();
        while let Some((mut e, x)) = terms.pop_last() {
            if x == 0 {
                continue;
            }
            if let Some(i) = e.iter().position(|&v| v >= w) {
                let low = e[i] - w;
                for (j, &y) in self.h.iter().enumerate() {
                    if y != 0 {
                        e[i] = low + j;
                        let z = terms.entry(e).or_default();
                        let a = c.times(x, y);
                        *z = c.sub(*z, a)
                    }
                }
            } else {
                e.sort_unstable();
                let z = &mut out[self.id[&e]];
                *z = c.add(*z, x)
            }
        }
        out
    }
}

// Return free orbit indices and every orbit's coordinates modulo the image.
fn reduce(a: &Matrix, c: &mut Cost) -> (Vec<usize>, Matrix) {
    let d = a.len();
    let mut piv: Vec<Option<V>> = vec![None; d];
    for row in a {
        let mut v = row.clone();
        for i in 0..d {
            let x = v[i];
            if x == 0 {
                continue;
            }
            if let Some(y) = &piv[i] {
                c.axpy(&mut v[i + 1..], x, y, true)
            } else {
                let mut tail = v.split_off(i + 1);
                c.scale(x, &mut tail);
                piv[i] = Some(tail);
                break;
            }
        }
    }
    let free: Vec<_> = (0..d).filter(|&i| piv[i].is_none()).collect();
    let n = free.len();
    assert!(n <= 57);
    let mut nf = vec![vec![0; n]; d];
    for (j, &i) in free.iter().enumerate() {
        nf[i][j] = 1
    }
    if n != 0 {
        for i in (0..d).rev() {
            if let Some(row) = &piv[i] {
                let mut r = vec![0; n];
                for (&x, v) in row.iter().zip(&nf[i + 1..]) {
                    c.axpy(&mut r, x, v, true)
                }
                nf[i] = r;
            }
        }
    }
    (free, nf)
}

fn actions(grid: &Grid, free: &[usize], nf: &Matrix, c: &mut Cost) -> Vec<Matrix> {
    let polys = [
        Poly::from([(X, 1), (Y, 1), (Z, 1)]),
        Poly::from([(plus(X, Y), 1), (plus(X, Z), 1), (plus(Y, Z), 1)]),
        Poly::from([([1, 1, 1], 1)]),
    ];
    polys
        .iter()
        .map(|p| {
            free.iter()
                .map(|&i| {
                    let r = grid.row(grid.basis[i], p, c);
                    c.apply(&r, nf)
                })
                .collect()
        })
        .collect()
}
fn powers(one: &V, actions: &[Matrix], c: &mut Cost) -> BTreeMap<E, V> {
    let mut out = BTreeMap::from([(ONE, one.clone())]);
    for d in 1..=16 {
        for a in 0..=d {
            for b in 0..=d - a {
                let e = [a, b, d - a - b];
                let mut parent = e;
                let k = e.iter().position(|&v| v != 0).unwrap();
                parent[k] -= 1;
                let v = c.apply(&out[&parent], &actions[k]);
                out.insert(e, v);
            }
        }
    }
    out
}
// Greedily retain slots, in the same order as reverse affine pivots in #2844.
fn change(slots: &Matrix, n: usize, c: &mut Cost) -> (Vec<usize>, Matrix, Matrix) {
    let mut basis = vec![];
    let mut piv: Vec<Option<V>> = vec![None; n];
    for (k, s) in slots.iter().enumerate() {
        if basis.len() == n {
            break;
        }
        let mut v = s.clone();
        v.extend(unit(n, basis.len()));
        for i in 0..n {
            let x = v[i];
            if x == 0 {
                continue;
            }
            if let Some(r) = &piv[i] {
                c.axpy(&mut v[i + 1..], x, &r[i + 1..], true)
            } else {
                c.scale(x, &mut v[i + 1..]);
                v[i] = 1;
                piv[i] = Some(v);
                basis.push(k);
                break;
            }
        }
    }
    assert_eq!(basis.len(), n);
    assert_eq!(basis[0], 0);
    let mut inv = vec![vec![0; n]; n];
    for i in (0..n).rev() {
        let r = piv[i].as_ref().unwrap();
        let mut v = r[n..].to_vec();
        for j in i + 1..n {
            c.axpy(&mut v, r[j], &inv[j], true)
        }
        inv[i] = v;
    }
    let mut map = vec![];
    let mut next = n;
    for (k, s) in slots.iter().enumerate() {
        if let Some(j) = basis.iter().position(|&i| i == k) {
            map.push(unit(57, j))
        } else {
            let mut r = c.apply(s, &inv);
            r.resize(57, 0);
            r[next] = 1;
            next += 1;
            map.push(r)
        }
    }
    (basis, map, inv)
}
fn block() -> Vec<Poly> {
    include_str!("../s4_homogeneous_20261213/block.txt")
        .lines()
        .map(|line| {
            line.split_whitespace()
                .map(|s| {
                    let (e, v) = s.split_once(':').unwrap();
                    let m = std::array::from_fn(|i| (e.as_bytes()[i] - b'0') as usize);
                    (m, v.parse().unwrap())
                })
                .collect()
        })
        .collect()
}
fn main() {
    let a: Vec<_> = env::args().collect();
    assert!(a.len() == 4 || a.len() == 5);
    let mask: usize = a[1].parse().unwrap();
    let t: u8 = a[2].parse().unwrap();
    assert!((1..8192).contains(&mask) && t < 13);
    let mut c = Cost::default();
    let grid = Grid::new(c.node(mask));
    c.stage("node");
    let q = c.quartic(t);
    c.stage("quartic");
    let image: Matrix = grid
        .basis
        .iter()
        .map(|&m| grid.row(m, &q, &mut c))
        .collect();
    c.stage("image");
    let (free, nf) = reduce(&image, &mut c);
    let n = free.len();
    c.stage("reduce");
    let act = actions(&grid, &free, &nf, &mut c);
    c.stage("actions");
    let mut table: Matrix = vec![];
    if n == 0 {
        for i in 0..57 {
            table.push(unit(57, i))
        }
        for i in 1..57 {
            for j in i..57 {
                table.push(if i != j {
                    vec![0; 57]
                } else {
                    unit(57, if i == 1 { 2 } else { 0 })
                })
            }
        }
        for s in ["powers", "basis", "emit"] {
            c.stage(s)
        }
    } else {
        let power = powers(nf.last().unwrap(), &act, &mut c);
        c.stage("powers");
        let block = block();
        assert_eq!(block.len(), 57);
        let slots = block
            .iter()
            .map(|p| {
                let mut v = vec![0; n];
                for (e, &x) in p {
                    c.axpy(&mut v, x, &power[e], false)
                }
                v
            })
            .collect();
        let (sel, map, inv) = change(&slots, n, &mut c);
        c.stage("basis");
        table.extend(map);
        for i in 1..57 {
            for j in i..57 {
                let mut row = vec![0; 57];
                if j < n {
                    let mut v = vec![0; n];
                    for (&e, &x) in &block[sel[i]] {
                        for (&f, &y) in &block[sel[j]] {
                            let xy = c.times(x, y);
                            c.axpy(&mut v, xy, &power[&plus(e, f)], false)
                        }
                    }
                    row[..n].copy_from_slice(&c.apply(&v, &inv));
                    if n == 56 && i == 1 && j == 1 {
                        row[n] = c.sub(1, row[0])
                    }
                } else if i == j {
                    row[if i == 56 { n } else { i + 1 }] = 1
                }
                table.push(row);
            }
        }
        c.stage("emit");
    }
    println!("dimension,{n}");
    assert_eq!(table.len(), 1653);
    let mut out = std::io::BufWriter::new(fs::File::create(&a[3]).unwrap());
    for r in table {
        out.write_all(&r).unwrap()
    }
    out.flush().unwrap();
    if a.len() == 5 {
        let mut cert = fs::File::create(&a[4]).unwrap();
        cert.write_all(&grid.h).unwrap();
        for r in image.iter().chain(&nf).chain(act.iter().flatten()) {
            cert.write_all(r).unwrap()
        }
    }
}
