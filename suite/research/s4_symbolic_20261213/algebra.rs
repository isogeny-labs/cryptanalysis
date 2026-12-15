// Grid and quartic input routines from s4_floor. Elimination and grid steps from s4_threshold.
#[allow(dead_code)]
mod input {
    include!("../s4_bucket_check_20261213/main.rs");
    pub(super) fn on(xs: &[i32]) -> Vec<Poly> {
        let w = xs.len();
        let mut rows = Vec::new();
        for i in 0..=w {
            for j in i..=w {
                let mut g = term([0; 4]);
                for d in 0..w {
                    let x = xs[d];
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
    pub(super) fn quartic(t: i32) -> Poly {
        Transform::new(&[0, 1, 2, 3, 4]).convert(|[i, j, k]| s4(i as i32, j as i32, k as i32, t))
    }
}
use std::collections::BTreeMap;
type E = [usize; 4];
type Poly = BTreeMap<E, i32>;
type Vector = Vec<i32>;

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
}
