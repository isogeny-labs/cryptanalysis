// Fixed F_13 coefficient comparison. Exponents are u, v, r, label.
mod verify;
use std::collections::BTreeMap;
const P: i32 = 13;
type E = [usize; 4];
type Poly = BTreeMap<E, i32>;
type Uni = Vec<i32>;
fn m(x: i32) -> i32 {
    x.rem_euclid(P)
}
fn inv(x: i32) -> i32 {
    (1..P).find(|&i| m(i * x) == 1).unwrap()
}
fn pow(x: i32, n: usize) -> i32 {
    (0..n).fold(1, |a, _| m(a * x))
}
fn deg(e: E) -> usize {
    e.iter().sum()
}
fn term(e: E) -> Poly {
    Poly::from([(e, 1)])
}
fn add(a: &mut Poly, e: E, c: i32) {
    let v = m(c + a.get(&e).copied().unwrap_or(0));
    if v == 0 {
        a.remove(&e);
    } else {
        a.insert(e, v);
    }
}
fn axpy(a: &mut Poly, c: i32, b: &Poly) {
    if c != 0 {
        for (&e, &x) in b {
            add(a, e, x * c)
        }
    }
}
fn shift(a: &Poly, i: usize) -> Poly {
    a.iter()
        .map(|(&e, &x)| {
            let mut f = e;
            f[i] += 1;
            (f, x)
        })
        .collect()
}
fn product(a: &Poly, b: &Poly) -> Poly {
    let mut r = Poly::new();
    for (&e, &x) in a {
        for (&f, &y) in b {
            add(&mut r, std::array::from_fn(|i| e[i] + f[i]), x * y);
        }
    }
    r
}
fn trim(mut a: Uni) -> Uni {
    while a.last() == Some(&0) {
        a.pop();
    }
    a
}
fn mul(a: &[i32], b: &[i32]) -> Uni {
    let mut c = vec![0; a.len() + b.len()];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            c[i + j] = m(c[i + j] + x * y);
        }
    }
    trim(c)
}
fn div(mut a: Uni, b: &[i32]) -> (Uni, Uni) {
    let mut q = vec![0; a.len()];
    let d = inv(*b.last().unwrap());
    while a.len() >= b.len() {
        let k = a.len() - b.len();
        q[k] = m(a.last().unwrap() * d);
        for (j, &x) in b.iter().enumerate() {
            a[k + j] = m(a[k + j] - q[k] * x);
        }
        a = trim(a);
    }
    (trim(q), a)
}
fn node(xs: &[i32]) -> Uni {
    xs.iter().fold(vec![1], |a, &x| mul(&a, &[-x, 1]))
}
fn eval(a: &[i32], x: i32) -> i32 {
    a.iter().rev().fold(0, |r, c| m(r * x + c))
}
fn lag(xs: &[i32], x: i32) -> Uni {
    let l = node(&xs.iter().copied().filter(|&y| y != x).collect::<Vec<_>>());
    mul(&l, &[inv(eval(&l, x))])
}
fn coeff(x: i32, y: i32) -> [i32; 3] {
    [
        (x - y).pow(2),
        -2 * ((x + y) * (x * y + 1) + 2),
        (x * y - 1).pow(2) - 4 * (x + y),
    ]
    .map(m)
}
fn s4(x: i32, y: i32, z: i32, t: i32) -> i32 {
    let [a, b, c] = coeff(x, y);
    let [d, e, l] = coeff(z, t);
    m((a * l - d * c).pow(2) - (a * e - d * b) * (b * l - e * c))
}
fn fiber(x: i32, y: i32, t: i32) -> Uni {
    let mut f = vec![0; 5];
    for z in 0..5 {
        for (i, a) in lag(&[0, 1, 2, 3, 4], z).into_iter().enumerate() {
            f[i] = m(f[i] + a * s4(x, y, z, t));
        }
    }
    trim(f)
}
fn mons(d: usize, n: usize) -> Vec<E> {
    let mut v = Vec::new();
    for i in 0..=d {
        for j in 0..=d - i {
            for k in 0..=d - i - j {
                let l = d - i - j - k;
                if n == 4 || l == 0 {
                    v.push([i, j, k, l]);
                }
            }
        }
    }
    v
}
fn roots(x: i32, y: i32, z: i32) -> [i32; 4] {
    [m(x + y + z), m(x * y + x * z + y * z), m(x * y * z), 0]
}
fn value(e: E, x: [i32; 4]) -> i32 {
    (0..4).fold(1, |a, i| m(a * pow(x[i], e[i])))
}

// Inverse evaluation on triples of a list of distinct nodes. A symmetric
// polynomial of individual degree < size has coefficient degree < size.
struct Transform {
    triples: Vec<[usize; 3]>,
    cols: Vec<E>,
    inverse: Vec<Uni>,
}
impl Transform {
    fn new(xs: &[i32]) -> Self {
        let d = xs.len();
        let cols: Vec<_> = (0..d).flat_map(|i| mons(i, 3)).collect();
        let n = cols.len();
        let mut triples = Vec::new();
        for i in 0..d {
            for j in i..d {
                for k in j..d {
                    triples.push([i, j, k]);
                }
            }
        }
        assert_eq!(triples.len(), n);
        let mut mat: Vec<Uni> = triples
            .iter()
            .enumerate()
            .map(|(pos, &[i, j, k])| {
                let x = roots(xs[i], xs[j], xs[k]);
                let mut r: Uni = cols.iter().map(|&e| value(e, x)).collect();
                r.resize(2 * n, 0);
                r[n + pos] = 1;
                r
            })
            .collect();
        for i in 0..n {
            let k = (i..n).find(|&j| mat[j][i] != 0).unwrap();
            mat.swap(i, k);
            let scale = inv(mat[i][i]);
            for c in &mut mat[i][i..] {
                *c = m(*c * scale);
            }
            let pivot = mat[i].clone();
            for (j, r) in mat.iter_mut().enumerate() {
                if i != j && r[i] != 0 {
                    let c = r[i];
                    for (x, &y) in r[i..].iter_mut().zip(&pivot[i..]) {
                        *x = m(*x - c * y);
                    }
                }
            }
        }
        let inverse = mat.into_iter().map(|r| r[n..].to_vec()).collect();
        Self {
            triples,
            cols,
            inverse,
        }
    }
    fn convert(&self, f: impl Fn([usize; 3]) -> i32) -> Poly {
        let data: Uni = self.triples.iter().copied().map(f).collect();
        self.cols
            .iter()
            .zip(&self.inverse)
            .filter_map(|(&e, row)| {
                let c = m(row.iter().zip(&data).map(|(x, y)| x * y).sum());
                (c != 0).then_some((e, c))
            })
            .collect()
    }
}

fn reduce(mut f: Poly, q: &Poly) -> Poly {
    while let Some((&e, &c)) = f.iter().find(|(e, _)| e[2] >= 4) {
        for (&u, &v) in q {
            let mut w = std::array::from_fn(|i| e[i] + u[i]);
            w[2] -= 4;
            add(&mut f, w, -c * v);
        }
    }
    f
}
fn grid(w: usize) -> Vec<Poly> {
    let mut rows = Vec::new();
    for i in 0..=w {
        for j in i..=w {
            let mut g = term([0; 4]);
            for d in 0..w {
                let x = d as i32;
                let cs = match usize::from(d == i) + usize::from(d == j) {
                    0 => [x * x * x, -x * x, x, -1],
                    1 => [3 * x * x, -2 * x, 1, 0],
                    _ => [3 * x, -1, 0, 0],
                };
                let mut factor = Poly::new();
                for (k, c) in cs.into_iter().enumerate() {
                    let mut e = [0; 4];
                    if k > 0 {
                        e[k - 1] = 1;
                    }
                    add(&mut factor, e, c);
                }
                g = product(&g, &factor);
            }
            rows.push(g);
        }
    }
    rows
}

struct Local {
    xs: Uni,
    size: usize,
    g: Uni,
    lag: Vec<Vec<(usize, i32)>>,
    fibers: Vec<Uni>,
    tr: Transform,
    indicator: Uni,
}
impl Local {
    fn new(mut xs: Uni, t: i32, indicator: Uni) -> Self {
        let size = xs.len();
        let g = node(&xs);
        let basis: Vec<_> = xs.iter().map(|&x| lag(&xs, x)).collect();
        let mut fibers = Vec::new();
        for &x in &xs {
            for &y in &xs {
                fibers.push(fiber(x, y, t));
            }
        }
        for x in 0..P {
            if xs.len() < size + 4 && !xs.contains(&x) {
                xs.push(x);
            }
        }
        assert_eq!(xs.len(), size + 4);
        let lag = xs
            .iter()
            .map(|&x| {
                basis
                    .iter()
                    .enumerate()
                    .filter_map(|(i, l)| {
                        let c = eval(l, x);
                        (c != 0).then_some((i, c))
                    })
                    .collect()
            })
            .collect();
        let tr = Transform::new(&xs);
        Self {
            xs,
            size,
            g,
            lag,
            fibers,
            tr,
            indicator,
        }
    }
    fn compress(&self, e: E, q: &Poly) -> Poly {
        let mut r = Vec::new();
        let mut correction = Vec::new();
        for &x in &self.xs[..self.size] {
            for &y in &self.xs[..self.size] {
                let mut p = vec![1];
                for (n, base) in [
                    (e[0], [x + y, 1]),
                    (e[1], [x * y, x + y]),
                    (e[2], [0, x * y]),
                ] {
                    for _ in 0..n {
                        p = mul(&p, &base);
                    }
                }
                let (quot, rem) = div(p, &self.g);
                let (_, tail) = div(quot, &self.fibers[r.len()]);
                r.push(self.xs.iter().map(|&z| eval(&rem, z)).collect::<Uni>());
                correction.push(
                    self.xs
                        .iter()
                        .map(|&z| m(eval(&self.g, z) * eval(&tail, z)))
                        .collect::<Uni>(),
                );
            }
        }
        let at = |table: &[Uni], i: usize, j: usize, k: usize| {
            let mut s = 0;
            for &(a, x) in &self.lag[i] {
                for &(b, y) in &self.lag[j] {
                    s += x * y * table[a * self.size + b][k];
                }
            }
            m(s)
        };
        let result = self.tr.convert(|[i, j, k]| {
            m(at(&r, i, j, k)
                + at(&correction, i, j, k)
                + at(&correction, j, k, i)
                + at(&correction, k, i, j))
        });
        reduce(result, q)
    }
}
fn build(w: usize, t: i32) -> (Vec<Poly>, Vec<Poly>, usize) {
    let xs: Uni = (0..w as i32).collect();
    let q = Transform::new(&xs[..5]).convert(|[i, j, k]| s4(i as i32, j as i32, k as i32, t));
    assert_eq!(q.get(&[0, 0, 4, 0]), Some(&1));
    let mut base = grid(w);
    let b = (1..=w).find(|&b| w.div_ceil(b).pow(2) <= b).unwrap();
    let buckets: Vec<_> = xs.chunks(b).collect();
    let mut locals = Vec::new();
    let mut codes = BTreeMap::new();
    for (i, &left) in buckets.iter().enumerate() {
        for (j, &right) in buckets.iter().enumerate().skip(i) {
            let mut union = left.to_vec();
            if i != j {
                union.extend_from_slice(right);
            }
            let code = locals.len() as i32;
            codes.insert((i, j), code);
            locals.push(Local::new(union, t, lag(&xs[..b], code)));
        }
    }
    let label = Transform::new(&xs).convert(|[i, j, _]| codes[&(i / b, j / b)]);
    let mut cache = BTreeMap::new();
    let mut compress = |mut e: E| {
        let power = e[3];
        e[3] = 0;
        let parts = cache
            .entry(e)
            .or_insert_with(|| locals.iter().map(|l| l.compress(e, &q)).collect::<Vec<_>>());
        let mut result = Poly::new();
        for (code, (l, part)) in locals.iter().zip(parts).enumerate() {
            let scale = pow(code as i32, power);
            for (k, &c) in l.indicator.iter().enumerate() {
                if c * scale != 0 {
                    for (&a, &v) in part.iter() {
                        let mut f = a;
                        f[3] = k;
                        add(&mut result, f, scale * c * v);
                    }
                }
            }
        }
        result
    };
    let digit: Poly = node(&xs[..b])
        .into_iter()
        .enumerate()
        .filter_map(|(i, c)| (c != 0).then_some(([0, 0, 0, i], c)))
        .collect();
    let mut rows = vec![q.clone(), digit];
    let mut images = BTreeMap::new();
    for e in (0..=w).flat_map(|d| mons(d, 3)).filter(|e| e[2] < 4) {
        let p = compress(e);
        let mut relation = p.clone();
        if let Some(i) = e.iter().position(|&n| n != 0) {
            let mut prev = e;
            prev[i] -= 1;
            axpy(&mut relation, -1, &shift(&images[&prev], i));
        } else {
            add(&mut relation, [0; 4], -1);
        }
        images.insert(e, p);
        rows.push(relation);
    }
    let substitute = |f: Poly| {
        let mut result = Poly::new();
        for (e, c) in reduce(f, &q) {
            axpy(&mut result, c, &images[&e]);
        }
        result
    };
    rows.extend(base.iter().cloned().map(substitute));
    let mut graph = term([0, 0, 0, 1]);
    axpy(&mut graph, -1, &substitute(label));
    rows.push(graph);
    let d = 3 * b + 3;
    for e in mons(d, 4).into_iter().filter(|e| e[2] < 4 && e[3] < b) {
        let mut r = term(e);
        let c = compress(e);
        assert!(c.keys().all(|&x| deg(x) < d));
        axpy(&mut r, -1, &c);
        rows.push(r);
    }
    base.push(q);
    rows.retain(|r| !r.is_empty());
    (base, rows, b)
}
fn main() {
    println!("width,t,variables,dimension,dreg,rows,terms,max_degree,dense_slots");
    for w in [5, 7, 9] {
        for t in [0, 3] {
            let (base, rows, b) = build(w, t);
            verify::check(&base, w, t, 3, b);
            verify::check(&rows, w, t, 4, b);
        }
    }
}
