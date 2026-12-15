// Field-generic direction panel. The pinned F13 core cannot be modified
// (every s4 suite pins it by SHA-256), so the construction is re-implemented
// self-contained, parameterized by the field prime. The F13 replay control
// must reproduce the published #2793 rows byte for byte before any F23 row is
// trusted; the F23 panel then measures widths 14-15 at all 23 fourth
// coordinates plus the two controls.
use std::collections::{BTreeMap, BTreeSet};

type E = [usize; 3];
type Poly = BTreeMap<E, i32>;
type Vector = Vec<i32>;

#[derive(Clone, Copy)]
struct Field {
    p: i32,
}

impl Field {
    fn new(p: i32) -> Self {
        Self { p }
    }
    fn m(&self, x: i32) -> i32 {
        x.rem_euclid(self.p)
    }
    fn inv(&self, x: i32) -> i32 {
        (1..self.p).find(|&i| self.m(i * x) == 1).unwrap()
    }
    fn count(&self, d: usize) -> usize {
        (d + 1) * (d + 2) * (d + 3) / 6
    }
    fn layer(&self, d: usize) -> Vec<E> {
        // Reverse tie order relative to the pinned suites.
        (0..=d)
            .rev()
            .flat_map(|i| (0..=d - i).rev().map(move |j| [i, j, d - i - j]))
            .collect()
    }
    // The a=b=1 S3 coefficient quadruple and the S4 resultant.
    fn coeff(&self, x: i32, y: i32) -> [i32; 3] {
        [
            self.m((x - y).pow(2)),
            self.m(-2 * ((x + y) * (x * y + 1) + 2)),
            self.m((x * y - 1).pow(2) - 4 * (x + y)),
        ]
    }
    fn s4(&self, x: i32, y: i32, z: i32, t: i32) -> i32 {
        let [a, b, c] = self.coeff(x, y);
        let [d, e, l] = self.coeff(z, t);
        self.m((a * l - d * c).pow(2) - (a * e - d * b) * (b * l - e * c))
    }
    fn add(&self, a: &mut Poly, e: E, c: i32) {
        let v = self.m(c + a.get(&e).copied().unwrap_or(0));
        if v == 0 {
            a.remove(&e);
        } else {
            a.insert(e, v);
        }
    }
    fn product(&self, a: &Poly, b: &Poly) -> Poly {
        let mut r = Poly::new();
        for (&e, &x) in a {
            for (&f, &y) in b {
                self.add(&mut r, std::array::from_fn(|i| e[i] + f[i]), x * y);
            }
        }
        r
    }
    // The Hasse factor at node d: mode 0 ordinary, 1 single, 2 double.
    fn factor(&self, d: i32, mode: usize) -> Poly {
        let x = self.m(d);
        let cs = [
            self.m(x.pow(3)),
            self.m(-x * x),
            self.m(x),
            self.m(-1),
        ];
        let single = [self.m(3 * x * x), self.m(-2 * x), 1, 0];
        let double = [self.m(3 * x), self.m(-1), 0, 0];
        let c = match mode {
            0 => &cs,
            1 => &single,
            _ => &double,
        };
        let mut f = Poly::new();
        for (k, &v) in c.iter().enumerate() {
            if v != 0 {
                let mut e = [0; 3];
                if k > 0 {
                    e[k - 1] = 1;
                }
                f.insert(e, v);
            }
        }
        f
    }
    fn grid(&self, w: usize) -> Vec<Poly> {
        let mut rows = Vec::new();
        for i in 0..=w {
            for j in i..=w {
                let mut g = Poly::from([([0; 3], 1)]);
                for d in 0..w {
                    let mode = usize::from(d == i) + usize::from(d == j);
                    g = self.product(&g, &self.factor(d as i32, mode));
                }
                rows.push(g);
            }
        }
        rows
    }
    // Inverse evaluation on the sorted triples of a node list (the quartic
    // interpolation of the pinned bucket_check Transform).
    fn transform(&self, xs: &[i32]) -> Transform {
        let d = xs.len();
        let cols: Vec<E> = (0..d)
            .flat_map(|i| {
                (0..=i)
                    .flat_map(move |a| {
                        (0..=i - a).map(move |b| [a, b, i - a - b])
                    })
            })
            .collect();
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
        let mut mat: Vec<Vector> = triples
            .iter()
            .enumerate()
            .map(|(pos, &[i, j, k])| {
                let x = [
                    self.m(xs[i] + xs[j] + xs[k]),
                    self.m(xs[i] * xs[j] + xs[i] * xs[k] + xs[j] * xs[k]),
                    self.m(xs[i] * xs[j] * xs[k]),
                ];
                let mut r: Vector = cols.iter().map(|&e| self.value(e, x)).collect();
                r.resize(2 * n, 0);
                r[n + pos] = 1;
                r
            })
            .collect();
        for i in 0..n {
            let k = (i..n).find(|&j| mat[j][i] != 0).unwrap();
            mat.swap(i, k);
            let scale = self.inv(mat[i][i]);
            for c in &mut mat[i][i..] {
                *c = self.m(*c * scale);
            }
            let pivot = mat[i].clone();
            for (j, r) in mat.iter_mut().enumerate() {
                if i != j && r[i] != 0 {
                    let c = r[i];
                    for (x, &y) in r[i..].iter_mut().zip(&pivot[i..]) {
                        *x = self.m(*x - c * y);
                    }
                }
            }
        }
        let inverse = mat.into_iter().map(|r| r[n..].to_vec()).collect();
        Transform {
            triples,
            cols,
            inverse,
        }
    }
    fn value(&self, e: E, x: [i32; 3]) -> i32 {
        (0..3).fold(1, |a, i| {
            (0..e[i]).fold(a, |acc, _| self.m(acc * x[i]))
        })
    }
    // The restriction line of the F13 quadratic restriction (replay only).
    fn line(&self, t: i32) -> i32 {
        let y = (0..13).find(|&a| self.m((t - 7) * (a - 7)) == 5).unwrap();
        let a = self.m((7 - y).pow(2));
        assert_eq!(self.coeff(7, y), [a, self.m(-2 * a * t), self.m(a * t * t)]);
        let [zero, b, c] = self.coeff(t, t);
        assert_eq!(zero, 0);
        assert_ne!(b, 0);
        for z in 0..13 {
            assert_eq!(
                self.s4(7, y, z, t),
                self.m(a * a * (self.m(b * z + c)).pow(2))
            );
        }
        y
    }
}

struct Transform {
    triples: Vec<[usize; 3]>,
    cols: Vec<E>,
    inverse: Vec<Vector>,
}

impl Transform {
    fn convert(&self, f: Field, val: impl Fn([usize; 3]) -> i32) -> Poly {
        let data: Vector = self.triples.iter().copied().map(val).collect();
        let mut q = Poly::new();
        for (&e, row) in self.cols.iter().zip(&self.inverse) {
            let c = f.m(row.iter().zip(&data).map(|(x, y)| x * y).sum());
            if c != 0 {
                q.insert(e, c);
            }
        }
        q
    }
}

#[derive(Default, Clone, Copy)]
struct Cost {
    mul: usize,
    sub: usize,
    inv: usize,
}
impl Cost {
    fn csv(self) -> String {
        format!("{},{},{}", self.mul, self.sub, self.inv)
    }
}

struct Matrix {
    rows: Vec<Vector>,
    rank: usize,
    cost: Cost,
    f: Field,
}
impl Matrix {
    fn new(n: usize, f: Field) -> Self {
        Self {
            rows: vec![vec![]; n],
            rank: 0,
            cost: Cost::default(),
            f,
        }
    }
    fn insert(&mut self, mut v: Vector) {
        assert_eq!(self.rows.len(), v.len());
        for i in (0..v.len()).rev() {
            if v[i] == 0 {
                continue;
            }
            if self.rows[i].is_empty() {
                let a = self.f.inv(v[i]);
                self.cost.inv += 1;
                v.truncate(i + 1);
                for x in &mut v {
                    if *x != 0 {
                        *x = self.f.m(*x * a);
                        self.cost.mul += 1;
                    }
                }
                self.rows[i] = v;
                self.rank += 1;
                return;
            }
            subtract(self.f, &mut v, &self.rows[i], i, &mut self.cost);
        }
    }
}
fn subtract(f: Field, v: &mut [i32], pivot: &[i32], i: usize, cost: &mut Cost) {
    assert_eq!(pivot[i], 1);
    let a = v[i];
    for (x, &y) in v.iter_mut().zip(pivot) {
        if y != 0 {
            *x = f.m(*x - a * y);
            cost.mul += 1;
            cost.sub += 1;
        }
    }
}

struct Grid {
    f: Field,
    w: usize,
    n: usize,
    exps: Vec<E>,
    ids: BTreeMap<E, usize>,
    grid: Matrix,
}
impl Grid {
    fn new(f: Field, w: usize, raw: &[Poly]) -> Self {
        let exps: Vec<_> = (0..=w).flat_map(|d| f.layer(d)).collect();
        let ids = exps.iter().enumerate().map(|(i, &e)| (e, i)).collect();
        let mut g = Self {
            f,
            w,
            n: f.count(w - 1),
            exps,
            ids,
            grid: Matrix::new(f.count(w), f),
        };
        for poly in raw {
            g.grid.insert(g.encode(poly));
        }
        assert_eq!(g.grid.rank, f.count(w) - g.n);
        assert!(g.grid.rows[g.n..].iter().all(|r| !r.is_empty()));
        g
    }
    fn encode(&self, poly: &Poly) -> Vector {
        let mut v = vec![0; self.exps.len()];
        for (e, &x) in poly {
            v[self.ids[e]] = x;
        }
        v
    }
    // A single multiplication of a normal form reaches at most degree w.
    fn step(&self, r: &[i32], var: usize, cost: &mut Cost) -> Vector {
        let mut a = vec![0; self.exps.len()];
        for (i, &x) in r.iter().enumerate() {
            if x != 0 {
                let mut e = self.exps[i];
                e[var] += 1;
                a[self.ids[&e]] = x;
            }
        }
        for i in (self.n..a.len()).rev() {
            if a[i] != 0 {
                subtract(self.f, &mut a, &self.grid.rows[i], i, cost);
            }
        }
        a.truncate(self.n);
        a
    }
    // Rebuild every homogeneous Macaulay block from the current filtered heads.
    fn profile(&self, span: &Matrix) -> (Vec<usize>, Cost) {
        let mut gaps = Vec::new();
        let mut cost = Cost::default();
        for d in 0..self.w {
            let start = self.f.count(d) - self.f.layer(d).len();
            let mut block = Matrix::new(self.f.count(d) - start, self.f);
            for (i, r) in span.rows.iter().enumerate() {
                if r.is_empty() {
                    continue;
                }
                let e = deg(self.exps[i]);
                if e > d {
                    continue;
                }
                for s in self.f.layer(d - e) {
                    let mut a = vec![0; block.rows.len()];
                    for (j, &x) in r.iter().enumerate() {
                        if x != 0 && deg(self.exps[j]) == e {
                            let ff = std::array::from_fn(|k| self.exps[j][k] + s[k]);
                            a[self.ids[&ff] - start] = x;
                        }
                    }
                    block.insert(a);
                }
            }
            cost.mul += block.cost.mul;
            cost.sub += block.cost.sub;
            cost.inv += block.cost.inv;
            gaps.push(block.rows.len() - block.rank);
            if gaps.last() == Some(&0) {
                return (gaps, cost);
            }
        }
        gaps.push(0);
        (gaps, cost)
    }
}
fn deg(e: E) -> usize {
    e.iter().sum()
}
fn list(v: &[usize]) -> String {
    v.iter().map(usize::to_string).collect::<Vec<_>>().join(":")
}

// The S3 coefficient quadruple reconstructed from the values at 0, 1, -1.
fn quadratic(f: Field, x: i32, y: i32) -> [i32; 3] {
    let fv = |z: i32| {
        f.m((x * y + x * z + y * z - 1).pow(2) - 4 * (x + y + z) * (x * y * z + 1))
    };
    let inv2 = f.inv(2);
    let f0 = fv(0);
    let f1 = fv(1);
    let fm1 = fv(-1);
    [
        f.m(inv2 * (f1 + fm1) - f0),
        f.m(inv2 * (f1 - fm1)),
        f0,
    ]
}

fn solutions(f: Field, w: usize, t: i32) -> Vec<[i32; 3]> {
    let mut pts = BTreeSet::new();
    for x in 0..w as i32 {
        for y in x..w as i32 {
            for z in y..w as i32 {
                let [a, b, c] = quadratic(f, x, y);
                let [d, e, g] = quadratic(f, z, t);
                if f.m((a * g - d * c).pow(2) - (a * e - d * b) * (b * g - e * c)) == 0 {
                    pts.insert([
                        f.m(x + y + z),
                        f.m(x * y + x * z + y * z),
                        f.m(x * y * z),
                    ]);
                }
            }
        }
    }
    pts.into_iter().collect()
}

fn controls(f: Field, w: usize, plus: bool) -> Vec<[i32; 3]> {
    let mut pts = BTreeSet::new();
    for x in 0..w as i32 {
        for y in x..w as i32 {
            for z in y..w as i32 {
                let p = [
                    f.m(x + y + z),
                    f.m(x * y + x * z + y * z),
                    f.m(x * y * z),
                ];
                if f.m(p[2].pow(4) + if plus { p[0] } else { 0 }) == 0 {
                    pts.insert(p);
                }
            }
        }
    }
    pts.into_iter().collect()
}

// Independent evaluation profile on the survivor set.
fn endpoint(f: Field, points: &[[i32; 3]], w: usize) -> Vec<usize> {
    let mut rows: Vec<Vector> = vec![Vec::new(); points.len()];
    let mut result = Vec::new();
    for d in 0..=w {
        let mut gain = 0;
        for i in 0..=d {
            for j in 0..=d - i {
                let mut row = vec![0; points.len()];
                for (idx, pt) in points.iter().enumerate() {
                    let mut value = 1;
                    for (a, n) in pt.iter().zip([i, j, d - i - j]) {
                        for _ in 0..n {
                            value = f.m(value * *a);
                        }
                    }
                    row[idx] = value;
                }
                for c in (0..row.len()).rev() {
                    if row[c] == 0 {
                        continue;
                    }
                    if rows[c].is_empty() {
                        let a = f.inv(row[c]);
                        row.truncate(c + 1);
                        for x in &mut row {
                            if *x != 0 {
                                *x = f.m(*x * a);
                            }
                        }
                        rows[c] = row;
                        gain += 1;
                        break;
                    }
                    let a = row[c];
                    for (x, &y) in row.iter_mut().zip(&rows[c]) {
                        if y != 0 {
                            *x = f.m(*x - a * y);
                        }
                    }
                }
            }
        }
        result.push(gain);
        if gain == 0 {
            break;
        }
    }
    assert_eq!(result.iter().sum::<usize>(), points.len());
    assert_eq!(result.last(), Some(&0));
    result
}

fn dot(f: Field, v: &[i32], u: &[i32]) -> i32 {
    f.m(v.iter().zip(u).map(|(x, y)| x * y).sum())
}
fn eval(f: Field, p: [i32; 3], e: E) -> i32 {
    (0..3).fold(1, |a, i| (0..e[i]).fold(a, |acc, _| f.m(acc * p[i])))
}
fn projective(f: Field) -> Vec<[i32; 3]> {
    let mut pts = vec![[0, 0, 1]];
    for i in 0..f.p {
        pts.push([0, 1, i]);
        for j in 0..f.p {
            pts.push([1, i, j]);
        }
    }
    pts
}

// The degree-(w-1) block of monomial multiples of the filtered heads.
fn block(f: Field, g: &Grid, span: &Matrix) -> Matrix {
    let start = f.count(g.w - 2);
    let mut m = Matrix::new(g.n - start, f);
    for (i, r) in span.rows.iter().enumerate().filter(|(_, r)| !r.is_empty()) {
        let d = deg(g.exps[i]);
        for s in f.layer(g.w - 1 - d) {
            let mut row = vec![0; g.n - start];
            for (j, &a) in r
                .iter()
                .enumerate()
                .rev()
                .take_while(|(j, _)| deg(g.exps[*j]) == d)
            {
                if a != 0 {
                    let e = std::array::from_fn(|k| g.exps[j][k] + s[k]);
                    row[g.ids[&e] - start] = a;
                }
            }
            m.insert(row);
        }
    }
    m
}

// The nonzero annihilator of a codimension-one block.
fn dual(f: Field, m: &Matrix) -> Vector {
    assert_eq!(m.rows.len(), m.rank + 1);
    let mut h = vec![0; m.rows.len()];
    for (i, r) in m.rows.iter().enumerate() {
        h[i] = if r.is_empty() { 1 } else { f.m(-dot(f, r, &h)) };
    }
    assert!(m.rows.iter().all(|r| dot(f, r, &h) == 0));
    h
}

// The rank-one flattening test: proportional to evaluation iff rank one.
fn flatten(f: Field, g: &Grid, h: &Vector) -> usize {
    let mut m = Matrix::new(3, f);
    for e in f.layer(g.w - 2) {
        m.insert(
            (0..3)
                .map(|j| {
                    let mut ff = e;
                    ff[j] += 1;
                    h[g.ids[&ff] - f.count(g.w - 2)]
                })
                .collect(),
        );
    }
    m.rank
}

fn quartic(f: Field, t: i32) -> Poly {
    let q = f
        .transform(&[0, 1, 2, 3, 4])
        .convert(f, |[i, j, k]| f.s4(i as i32, j as i32, k as i32, t));
    assert_eq!(q.get(&[0, 0, 4]), Some(&1));
    q
}

// One case: the full cap ladder, the direction analysis and the one-row test.
// replay gates the F13-specific published-row assertions.
fn case(f: Field, g: &Grid, t_field: &str, expect_profile: Option<&str>, replay: bool) -> String {
    let w = g.w;
    let t = t_field;
    let (q, pts) = if let Ok(a) = t.parse::<i32>() {
        (quartic(f, a), solutions(f, w, a))
    } else {
        let mut fq = Poly::from([([0, 0, 4], 1)]);
        if t == "r4+u" {
            fq.insert([1, 0, 0], 1);
        }
        (fq, controls(f, w, t == "r4+u"))
    };
    let goal = endpoint(f, &pts, w);
    let mut span = Matrix::new(g.n, f);
    let mut rem = BTreeMap::<E, Vector>::new();
    let mut cost = Cost::default();
    let mut h = vec![];
    let mut dirs = vec![];
    let mut flat = 0;
    let mut profiles = vec![];
    let mut chosen = String::from("-");
    let mut one = 0;
    let mut attempts = 0;
    let mut search = 0;
    let mut full = 0;
    let mut base = 0;
    let mut check = 0;
    let mut saved: Option<Matrix> = None;
    for k in 0..w {
        for e in f.layer(k) {
            let v = if k == 0 {
                g.encode(&q)[..g.n].to_vec()
            } else {
                let j = e.iter().position(|&a| a != 0).unwrap();
                let mut ff = e;
                ff[j] -= 1;
                g.step(&rem[&ff], j, &mut cost)
            };
            if k == w - 3 && !h.is_empty() && one == 0 {
                attempts += 1;
                if dot(f, &v[f.count(w - 2)..], &h) != 0 {
                    chosen = list(&e);
                    let mut augmented = saved.take().unwrap();
                    augmented.insert(v.clone());
                    let (p, c) = g.profile(&augmented);
                    one = p.len() - 1;
                    assert!(one < w);
                    search = cost.mul - check + attempts * h.len() + augmented.cost.mul + c.mul;
                }
            }
            span.insert(v.clone());
            rem.insert(e, v);
        }
        if k < w - 4 {
            continue;
        }
        let (p, c) = g.profile(&span);
        if k == w - 4 {
            if let Some(expected) = expect_profile {
                assert_eq!(list(&p), expected);
            }
            let m = block(f, g, &span);
            let gap = m.rows.len() - m.rank;
            assert_eq!(gap, p.get(w - 1).copied().unwrap_or(0));
            for a in projective(f) {
                let v: Vec<_> = f.layer(w - 1).into_iter().map(|e| eval(f, a, e)).collect();
                if m.rows.iter().all(|r| dot(f, r, &v) == 0) {
                    dirs.push(a);
                }
            }
            if replay {
                if let Ok(z) = t.parse::<i32>() {
                    if z != 7 {
                        let y = f.line(z);
                        let expected = if y < w as i32 {
                            vec![[1, f.m(7 + y), f.m(7 * y)]]
                        } else {
                            vec![]
                        };
                        assert_eq!(dirs, expected);
                    }
                }
            }
            if gap == 1 {
                saved = Some(Matrix {
                    rows: span.rows.clone(),
                    rank: span.rank,
                    cost: Cost::default(),
                    f,
                });
                h = dual(f, &m);
                flat = flatten(f, g, &h);
                assert_eq!(flat == 1, !dirs.is_empty());
                if replay {
                    assert!(dirs.len() <= 1);
                }
            }
            check = cost.mul;
            base = cost.mul + span.cost.mul;
        }
        if k == w - 3 {
            full = cost.mul + span.cost.mul + c.mul - base;
        }
        profiles.push(p);
    }
    assert_eq!(span.rank + pts.len(), g.n);
    assert_eq!(profiles.last().unwrap(), &goal);
    let reg: Vec<_> = profiles.iter().map(|p| p.len() - 1).collect();
    let gaps: Vec<_> = profiles
        .iter()
        .map(|p| p.get(w - 1).copied().unwrap_or(0))
        .collect();
    assert!(reg.windows(2).all(|a| a[1] <= a[0]));
    let a = dirs
        .iter()
        .map(|a| format!("{}:{}:{}", a[0], a[1], a[2]))
        .collect::<Vec<_>>()
        .join("|");
    format!(
        "{w},{t},{},{},{flat},{},{a},{},{chosen},{attempts},{one},{search},{full}",
        list(&gaps),
        list(&reg),
        dirs.len(),
        pts.len()
    )
}

const HEADER: &str =
    "width,t,gaps,regs,flat,points,directions,survivors,extra,trials,one_reg,one_mul,next_mul";

fn is_wide_row(s: &str) -> bool {
    ["9,", "10,", "11,", "12,", "13,"].iter().any(|p| s.starts_with(p))
}

// The F13 replay control: every produced row must equal the published #2793.
fn replay13() {
    let f = Field::new(13);
    let pub_rows: Vec<&str> = include_str!("../s4_direction_20261213/results.csv")
        .lines()
        .filter(|s| is_wide_row(s))
        .collect();
    let coll_rows: Vec<&str> = include_str!("../s4_collision_20261213/results.csv")
        .lines()
        .filter(|s| is_wide_row(s))
        .collect();
    assert_eq!(pub_rows.len(), 75);
    assert_eq!(coll_rows.len(), 75);
    let mut pi = 0;
    let mut ci = 0;
    for w in 9..=13 {
        let prefix = format!("{w},");
        let g = Grid::new(f, w, &f.grid(w));
        while ci < coll_rows.len() && coll_rows[ci].starts_with(&prefix) {
            let fields: Vec<&str> = coll_rows[ci].split(',').collect();
            let produced =
                case(f, &g, fields[1], Some(fields[fields.len() - 1]), true);
            assert_eq!(produced, pub_rows[pi], "replay at width {w}");
            ci += 1;
            pi += 1;
        }
    }
    assert_eq!(ci, 75);
    assert_eq!(pi, 75);
}

// The F23 target panel: widths 14-15, all fourth coordinates, two controls.
fn panel23() {
    let f = Field::new(23);
    for &w in &[14usize, 15] {
        let g = Grid::new(f, w, &f.grid(w));
        for t in 0..23 {
            println!("{}", case(f, &g, &t.to_string(), None, false));
        }
        for name in ["r4", "r4+u"] {
            println!("{}", case(f, &g, name, None, false));
        }
    }
}

fn run() {
    let mode = std::env::var("PANEL").unwrap_or_else(|_| "all".into());
    if mode == "replay" || mode == "all" {
        replay13();
    }
    if mode == "wide" || mode == "all" {
        println!("{HEADER}");
        panel23();
    }
}

fn main() {
    run()
}

#[test]
fn direction23() {
    run()
}