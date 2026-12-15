// Fixed F13 panel. Direct verification uses the earlier sparse elimination code.
#[allow(dead_code)]
mod direct {
    include!("../s4_row_span_20261213/main.rs");

    pub(super) fn equations(w: usize, t: i32) -> Vec<Poly> {
        source::inputs(w, t).0
    }

    pub(super) fn evaluation(points: &[[i32; 3]], w: usize) -> Vec<usize> {
        let mut b = Basis::new(points.len());
        let mut result = Vec::new();
        for d in 0..=w {
            let mut gain = 0;
            for i in 0..=d {
                for j in 0..=d - i {
                    let mut row = Vec::new();
                    for (idx, x) in points.iter().enumerate() {
                        let mut value = 1;
                        for (a, n) in x.iter().zip([i, j, d - i - j]) {
                            for _ in 0..n {
                                value = value * a % 13;
                            }
                        }
                        if value != 0 {
                            row.push((idx, value));
                        }
                    }
                    if b.insert(&row, None).is_some() {
                        gain += 1;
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

    pub(super) fn check(raw: &[Poly], w: usize, profiles: &[Vec<usize>]) -> Vec<[usize; 3]> {
        let c = Columns::new(3, 2 * w - 1);
        let mut basis = Basis::new(c.exps.len());
        let mut charges = Vec::new();
        for (k, expected) in profiles.iter().enumerate() {
            for shift in &c.exps[c.starts[k]..c.starts[k + 1]] {
                for f in raw {
                    let mut row: Row = f
                        .iter()
                        .map(|(e, &v)| {
                            let x = std::array::from_fn(|j| e[j] + shift[j]);
                            (c.ids[&x], v)
                        })
                        .collect();
                    row.sort_unstable();
                    basis.insert(&row, None);
                }
            }
            let out = basis.nonzero();
            assert_eq!(&ranks(&out, &c, 3), expected, "full expansion k={k}");
            charges.push([basis.counts.mul, basis.counts.sub, basis.counts.inv]);
        }
        charges
    }
}
use std::collections::{BTreeMap, BTreeSet};
type E = [usize; 4];
type Poly = BTreeMap<E, i32>;
type Vector = Vec<i32>;

fn deg(e: E) -> usize {
    e.iter().sum()
}
fn layer(d: usize) -> Vec<E> {
    // Reverse tie order relative to the direct comparison.
    (0..=d)
        .rev()
        .flat_map(|i| (0..=d - i).rev().map(move |j| [i, j, d - i - j, 0]))
        .collect()
}
fn count(d: usize) -> usize {
    (d + 1) * (d + 2) * (d + 3) / 6
}
fn mod13(x: i32) -> i32 {
    x.rem_euclid(13)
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
}
impl Matrix {
    fn new(n: usize) -> Self {
        Self {
            rows: vec![vec![]; n],
            rank: 0,
            cost: Cost::default(),
        }
    }
    fn insert(&mut self, mut v: Vector) {
        assert_eq!(self.rows.len(), v.len());
        for i in (0..v.len()).rev() {
            if v[i] == 0 {
                continue;
            }
            if self.rows[i].is_empty() {
                let a = (1..13).find(|x| v[i] * x % 13 == 1).unwrap();
                self.cost.inv += 1;
                v.truncate(i + 1);
                for x in &mut v {
                    if *x != 0 {
                        *x = *x * a % 13;
                        self.cost.mul += 1;
                    }
                }
                self.rows[i] = v;
                self.rank += 1;
                return;
            }
            subtract(&mut v, &self.rows[i], i, &mut self.cost);
        }
    }
}
fn subtract(v: &mut [i32], pivot: &[i32], i: usize, cost: &mut Cost) {
    assert_eq!(pivot[i], 1);
    let a = v[i];
    for (x, &y) in v.iter_mut().zip(pivot) {
        if y != 0 {
            *x = mod13(*x - a * y);
            cost.mul += 1;
            cost.sub += 1;
        }
    }
}

struct Grid {
    w: usize,
    n: usize,
    exps: Vec<E>,
    ids: BTreeMap<E, usize>,
    grid: Matrix,
}
impl Grid {
    fn new(w: usize, raw: &[Poly]) -> Self {
        let exps: Vec<_> = (0..=w).flat_map(layer).collect();
        let ids = exps.iter().enumerate().map(|(i, &e)| (e, i)).collect();
        let mut g = Self {
            w,
            n: count(w - 1),
            exps,
            ids,
            grid: Matrix::new(count(w)),
        };
        for f in raw {
            g.grid.insert(g.encode(f));
        }
        assert_eq!(g.grid.rank, count(w) - g.n);
        assert!(g.grid.rows[g.n..].iter().all(|r| !r.is_empty()));
        g
    }
    fn encode(&self, f: &Poly) -> Vector {
        let mut v = vec![0; self.exps.len()];
        for (e, &x) in f {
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
                subtract(&mut a, &self.grid.rows[i], i, cost);
            }
        }
        a.truncate(self.n);
        a
    }
    // Rebuild every homogeneous Macaulay block directly from the current
    // filtered heads. All degree-w terms are already covered by the grid.
    fn profile(&self, span: &Matrix) -> (Vec<usize>, Cost) {
        let mut gaps = Vec::new();
        let mut cost = Cost::default();
        for d in 0..self.w {
            let start = count(d) - layer(d).len();
            let mut block = Matrix::new(count(d) - start);
            for (i, r) in span.rows.iter().enumerate() {
                if r.is_empty() {
                    continue;
                }
                let e = deg(self.exps[i]);
                if e > d {
                    continue;
                }
                for s in layer(d - e) {
                    let mut a = vec![0; block.rows.len()];
                    for (j, &x) in r.iter().enumerate() {
                        if x != 0 && deg(self.exps[j]) == e {
                            let f = std::array::from_fn(|k| self.exps[j][k] + s[k]);
                            a[self.ids[&f] - start] = x;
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

// Alternative S3 identity for a=b=1. Recover coefficients from 0,1,-1.
fn quadratic(x: i32, y: i32) -> [i32; 3] {
    let f = |z: i32| mod13((x * y + x * z + y * z - 1).pow(2) - 4 * (x + y + z) * (x * y * z + 1));
    [
        mod13(7 * (f(1) + f(-1)) - f(0)),
        mod13(7 * (f(1) - f(-1))),
        f(0),
    ]
}
fn solutions(w: usize, t: i32) -> Vec<[i32; 3]> {
    let mut pts = BTreeSet::new();
    for x in 0..w as i32 {
        for y in x..w as i32 {
            for z in y..w as i32 {
                let [a, b, c] = quadratic(x, y);
                let [d, e, f] = quadratic(z, t);
                if mod13((a * f - d * c).pow(2) - (a * e - d * b) * (b * f - e * c)) == 0 {
                    pts.insert([
                        mod13(x + y + z),
                        mod13(x * y + x * z + y * z),
                        mod13(x * y * z),
                    ]);
                }
            }
        }
    }
    pts.into_iter().collect()
}
fn endpoint(points: &[[i32; 3]], w: usize) -> Vec<usize> {
    // Independent column elimination on evaluated functions, via sparse verifier.
    direct::evaluation(points, w)
}
fn list(v: &[usize]) -> String {
    v.iter().map(usize::to_string).collect::<Vec<_>>().join(":")
}
fn run() {
    println!("width,t,k,regularity,optimum,s,rank,remainder_rows,remainder_cols,raw_rows,raw_cols,grid_mul,grid_sub,grid_inv,nf_mul,nf_sub,nf_inv,filter_mul,filter_sub,filter_inv,heads_mul,heads_sub,heads_inv,raw_mul,raw_sub,raw_inv,deficits");
    for w in [5, 7, 9] {
        for t in [0, 3] {
            let mut raw = direct::equations(w, t);
            let q = raw.pop().unwrap();
            let g = Grid::new(w, &raw);
            let points = solutions(w, t);
            let goal = endpoint(&points, w);
            let mut span = Matrix::new(g.n);
            let mut remainders: BTreeMap<E, Vector> = BTreeMap::new();
            let mut profiles: Vec<Vec<usize>> = vec![];
            let mut costs = vec![];
            let mut reduction = Cost::default();
            for k in 0..w {
                for e in layer(k) {
                    let r = if k == 0 {
                        g.encode(&q)[..g.n].to_vec()
                    } else {
                        let i = e.iter().position(|&x| x > 0).unwrap();
                        let mut prev = e;
                        prev[i] -= 1;
                        g.step(&remainders[&prev], i, &mut reduction)
                    };
                    span.insert(r.clone());
                    remainders.insert(e, r);
                }
                let (profile, heads) = g.profile(&span);
                if let Some(last) = profiles.last() {
                    assert!(profile.len() <= last.len());
                    assert!(profile.iter().zip(last).all(|(a, b)| a <= b));
                }
                assert!(profile.len() >= goal.len());
                if k + 4 < w {
                    assert_eq!(profile.len(), w + 1);
                }
                if k <= 1 {
                    let old = include_str!("../s4_one_round_20261213/results.csv")
                        .lines()
                        .find(|s| s.starts_with(&format!("{w},{t},3,")))
                        .unwrap();

                    let expected = if k == 0 {
                        include_str!("../s4_row_span_20261213/results.csv")
                            .lines()
                            .find(|s| s.starts_with(&format!("{w},{t},3,")))
                            .unwrap()
                            .split(',')
                            .nth(16)
                            .unwrap()
                    } else {
                        old.split(',').nth(23).unwrap()
                    };
                    assert_eq!(list(&profile), expected);
                }
                profiles.push(profile);
                costs.push((span.rank, reduction, span.cost, heads));
            }
            assert_eq!(span.rank + points.len(), g.n);
            assert_eq!(profiles.last().unwrap(), &goal);
            raw.push(q);
            let charges = direct::check(&raw, w, &profiles);
            for (k, profile) in profiles.iter().enumerate() {
                let (rank, nf, filter, heads) = costs[k];
                let [a, b, c] = charges[k];
                println!(
                    "{w},{t},{k},{},{},{},{rank},{},{},{},{},{},{},{},{},{a},{b},{c},{}",
                    profile.len() - 1,
                    goal.len() - 1,
                    points.len(),
                    count(k),
                    g.n,
                    raw.len() * count(k),
                    count(w + k),
                    g.grid.cost.csv(),
                    nf.csv(),
                    filter.csv(),
                    heads.csv(),
                    list(profile)
                );
            }
        }
    }
}
fn main() {
    run()
}
#[test]
fn threshold_profiles() {
    run()
}
