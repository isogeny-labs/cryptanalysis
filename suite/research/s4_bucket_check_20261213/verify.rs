use super::*;
use std::collections::{BTreeSet, VecDeque};

// Test oracle uses the expanded quadratic resultant on every ordered triple.
// Labels use a triangular index rather than the builder's dictionary.
fn solutions(w: usize, t: i32, b: usize) -> BTreeSet<E> {
    let mut out = BTreeSet::new();
    for x in 0..w as i32 {
        for y in 0..w as i32 {
            for z in 0..w as i32 {
                let [a, c, d] = coeff(x, y);
                let [e, f, g] = coeff(z, t);
                let resultant = a * a * g * g - 2 * a * d * e * g + e * e * d * d - a * c * f * g
                    + a * d * f * f
                    + e * c * c * g
                    - e * c * d * f;
                if m(resultant) != 0 {
                    continue;
                }
                let mut sorted = [x as usize, y as usize, z as usize];
                sorted.sort();
                let (i, j) = (sorted[0] / b, sorted[1] / b);
                let label = (0..i).map(|k| w.div_ceil(b) - k).sum::<usize>() + j - i;
                out.insert([
                    m(x + y + z) as usize,
                    m(x * y + y * z + x * z) as usize,
                    m(x * y * z) as usize,
                    label,
                ]);
            }
        }
    }
    out
}

type Sparse = Vec<(usize, i32)>;
struct Space {
    exps: Vec<E>,
    index: BTreeMap<E, usize>,
    shifts: Vec<[usize; 4]>,
    pivot: Vec<Sparse>,
    queue: VecDeque<usize>,
    rank: usize,
    n: usize,
}
impl Space {
    fn new(n: usize, d: usize) -> Self {
        let mut exps: Vec<_> = (0..=d).flat_map(|k| mons(k, n)).collect();
        exps.sort_by_key(|&e| (deg(e), e[2], e[3], e[0], e[1]));
        let index: BTreeMap<_, _> = exps.iter().enumerate().map(|(i, &e)| (e, i)).collect();
        let shifts = exps
            .iter()
            .map(|&e| {
                std::array::from_fn(|k| {
                    let mut f = e;
                    f[k] += 1;
                    index.get(&f).copied().unwrap_or(usize::MAX)
                })
            })
            .collect();
        let pivot = vec![Vec::new(); exps.len()];
        Self {
            exps,
            index,
            shifts,
            pivot,
            queue: VecDeque::new(),
            rank: 0,
            n,
        }
    }
    // Entries need only be reduced modulo 13 when read as a pivot. Each
    // column is touched by at most one subtraction per higher pivot.
    fn insert(&mut self, row: &Sparse) {
        let Some(last) = row.iter().map(|x| x.0).max() else {
            return;
        };
        let mut a = vec![0; last + 1];
        for &(i, c) in row {
            a[i] = c;
        }
        for i in (0..=last).rev() {
            let c = m(a[i]);
            if c == 0 {
                continue;
            }
            if self.pivot[i].is_empty() {
                let scale = inv(c);
                self.pivot[i] = (0..=i)
                    .filter_map(|j| {
                        let v = m(a[j] * scale);
                        (v != 0).then_some((j, v))
                    })
                    .collect();
                self.queue.push_back(i);
                self.rank += 1;
                return;
            }
            for &(j, v) in &self.pivot[i] {
                a[j] -= c * v;
            }
        }
    }
    fn input(&mut self, row: &Poly, top: bool) {
        let d = row.keys().map(|&x| deg(x)).max().unwrap();
        let r: Sparse = row
            .iter()
            .filter(|(e, _)| !top || deg(**e) == d)
            .map(|(e, &c)| (self.index[e], c))
            .collect();
        self.insert(&r);
    }
    fn close(&mut self, stop: usize) {
        while let Some(i) = self.queue.pop_front() {
            if self.rank == stop {
                return;
            }
            if self.shifts[i][0] == usize::MAX {
                continue;
            }
            for k in 0..self.n {
                let next: Sparse = self.pivot[i]
                    .iter()
                    .map(|&(j, c)| (self.shifts[j][k], c))
                    .collect();
                self.insert(&next);
            }
        }
    }
    fn first_full(&self) -> usize {
        (0..=deg(*self.exps.last().unwrap()))
            .find(|&d| {
                self.exps
                    .iter()
                    .enumerate()
                    .all(|(i, &e)| deg(e) != d || !self.pivot[i].is_empty())
            })
            .expect("degree bound failed")
    }
}

pub fn check(rows: &[Poly], w: usize, t: i32, n: usize, b: usize) {
    let expected = solutions(w, t, b);
    let d = rows
        .iter()
        .flat_map(|r| r.keys())
        .map(|&e| deg(e))
        .max()
        .unwrap();
    for r in rows {
        for x in &expected {
            let val = r
                .iter()
                .map(|(&e, &v)| v * value(e, x.map(|i| i as i32)))
                .sum::<i32>();
            assert_eq!(m(val), 0, "bad equation at {x:?}");
        }
    }
    let mut homogeneous = Space::new(n, d);
    for r in rows {
        homogeneous.input(r, true);
    }
    homogeneous.close(usize::MAX);
    let reg = homogeneous.first_full();
    if n == 3 {
        assert_eq!(reg, w);
    }
    let slots = homogeneous.exps.len();
    drop(homogeneous);
    let mut affine = Space::new(n, d);
    for r in rows {
        affine.input(r, false);
    }
    affine.close(slots - expected.len());
    assert_eq!(slots - affine.rank, expected.len(), "dimension mismatch");
    assert!(affine.first_full() <= d);
    let terms: usize = rows.iter().map(|r| r.len()).sum();
    println!(
        "{w},{t},{n},{},{reg},{},{terms},{d},{}",
        slots - affine.rank,
        rows.len(),
        rows.len() * slots
    );
}

#[test]
fn paired_ideals() {
    for w in [5, 7, 9] {
        for t in [0, 3] {
            let (base, rows, b) = build(w, t);
            check(&base, w, t, 3, b);
            check(&rows, w, t, 4, b);
        }
    }
}
