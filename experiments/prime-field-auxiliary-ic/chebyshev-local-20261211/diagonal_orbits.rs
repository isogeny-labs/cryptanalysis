//! Exhaustive orbit generation by all five scales, independent of the
//! construction of missing ratios in DiagonalAction.lean.
use std::collections::HashSet;

type Six = [usize; 6];
const EDGES: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];

fn digits<const N: usize>(mut code: usize, base: usize) -> [usize; N] {
    std::array::from_fn(|_| {
        let x = code % base;
        code /= base;
        x
    })
}

fn index(q: Six, base: usize) -> usize {
    q.into_iter().rev().fold(0, |acc, x| acc * base + x)
}

fn support(q: Six) -> usize {
    q.into_iter()
        .enumerate()
        .fold(0, |m, (i, x)| m | ((x != 0) as usize) << i)
}

struct Field<const Q: usize> {
    mul: [[usize; Q]; Q],
    sub: [[usize; Q]; Q],
    inv: [usize; Q],
}

impl<const Q: usize> Field<Q> {
    fn new() -> Self {
        assert!(matches!(Q, 2 | 3 | 5 | 7 | 9));
        let p = if Q == 9 { 3 } else { Q };
        // F9 uses a + 3b to represent a + bi with i^2 = -1.
        let mut mul = [[0; Q]; Q];
        let mut sub = [[0; Q]; Q];
        let mut inv = [0; Q];
        for x in 0..Q {
            let (a, b) = (x % p, x / p);
            for y in 0..Q {
                let (c, d) = (y % p, y / p);
                mul[x][y] = (a * c + p * p - b * d) % p + p * ((a * d + b * c) % p);
                sub[x][y] = (a + p - c) % p + p * ((b + p - d) % p);
            }
            if x != 0 {
                inv[x] = mul[x].iter().position(|&y| y == 1).unwrap();
            }
        }
        Self { mul, sub, inv }
    }

    fn weights(&self) -> Vec<Six> {
        (0..(Q - 1).pow(5))
            .map(|n| {
                let [u, a, b, c, d] = digits(n, Q - 1).map(|x| x + 1);
                let v = [a, b, c, d];
                EDGES.map(|(i, j)| self.mul[self.mul[u][v[i]]][v[j]])
            })
            .collect()
    }

    fn act(&self, g: Six, q: Six) -> Six {
        std::array::from_fn(|i| self.mul[g[i]][q[i]])
    }

    fn label(&self, q: Six) -> (usize, [usize; 3]) {
        let products = [
            self.mul[q[5]][q[0]],
            self.mul[q[4]][q[1]],
            self.mul[q[3]][q[2]],
        ];
        let pivot = products.into_iter().find(|&a| a != 0).unwrap_or(1);
        (support(q), products.map(|a| self.mul[a][self.inv[pivot]]))
    }

    fn swap(&self, mut q: Six) -> Six {
        let m = |a: usize, b: usize| self.mul[a][b];
        let sub = |a: usize, b: usize| self.sub[a][b];
        let (a, b, c) = (m(q[5], q[0]), m(q[4], q[1]), m(q[3], q[2]));
        let plane = sub(sub(0, b), c) == a;
        let delta = sub(sub(a, b), c);
        let singular = m(delta, delta) == m(m(2, 2), m(b, c));
        if plane == singular {
            return q;
        }
        let (u, v) = if b == 0 {
            (sub(0, a), c)
        } else if plane {
            (m(m(a, a), self.inv[b]), m(m(c, c), self.inv[b]))
        } else {
            (m(sub(sub(c, b), a), self.inv[2]), m(delta, self.inv[2]))
        };
        if q[0] != 0 {
            q[5] = m(u, self.inv[q[0]]);
        }
        if q[2] != 0 {
            q[3] = m(v, self.inv[q[2]]);
        }
        q
    }

    fn tests(&self, q: Six) -> (usize, bool) {
        // Build the middle block from monomials. For the second test
        // multiply g by itself in the square-free monomial basis.
        let mut mid = [[0; 4]; 4];
        let mut coeff = [0; 16];
        for ((i, j), x) in EDGES.into_iter().zip(q) {
            let mask = (1usize << i) | (1 << j);
            coeff[mask] = x;
            for (k, variable) in [1usize, 2, 4, 8].into_iter().enumerate() {
                if mask & variable == 0 {
                    let missing = 15 ^ mask ^ variable;
                    mid[missing.trailing_zeros() as usize][k] = x;
                }
            }
        }
        for i in 0..4 {
            coeff[15 ^ (1 << i)] = (i + 1) % Q;
        }
        coeff[15] = Q - 1;
        let mut square = [0; 16];
        for (i, &x) in coeff.iter().enumerate() {
            if x == 0 {
                continue;
            }
            for (j, &y) in coeff.iter().enumerate() {
                if i & j == 0 {
                    let product = self.mul[x][y];
                    square[i | j] = self.sub[square[i | j]][self.sub[0][product]];
                }
            }
        }
        let mut rank = 0;
        for j in 0..4 {
            let Some(i) = (rank..4).find(|&i| mid[i][j] != 0) else {
                continue;
            };
            mid.swap(i, rank);
            let pivot = mid[rank];
            for row in &mut mid[rank + 1..] {
                let factor = self.mul[row[j]][self.inv[pivot[j]]];
                for k in j..4 {
                    row[k] = self.sub[row[k]][self.mul[factor][pivot[k]]];
                }
            }
            rank += 1;
        }
        (rank, square == [0; 16])
    }
}

fn check<const Q: usize>() {
    let f = Field::<Q>::new();
    let group = f.weights();
    let mut seen = vec![None; Q.pow(6)];
    let mut labels = HashSet::new();
    let mut full_labels = HashSet::new();
    let mut supports = [false; 64];
    let mut sizes = [0; 7];
    for seed in 0..seen.len() {
        if seen[seed].is_some() {
            continue;
        }
        let q = digits(seed, Q);
        let key = f.label(q);
        // Distinct generated orbits must not collide on the proposed key.
        assert!(labels.insert(key));
        supports[key.0] = true;
        let tests = f.tests(q);
        let partner = if Q == 2 { q } else { f.swap(q) };
        let mut size = 0;
        for &g in &group {
            let r = f.act(g, q);
            let id = index(r, Q);
            if Q != 2 {
                assert_eq!(f.swap(r), f.act(g, partner));
            }
            match seen[id] {
                Some(old) => assert_eq!(old, seed),
                None => {
                    seen[id] = Some(seed);
                    size += 1;
                    assert_eq!(f.label(r), key);
                    assert_eq!(f.tests(r), tests);
                }
            }
        }
        if key.0 == 63 {
            let [a, b, c] = key.1;
            let ratio = (f.mul[a][f.inv[b]], f.mul[c][f.inv[b]]);
            assert!(full_labels.insert(ratio));
            assert_eq!(size, (Q - 1).pow(4));
        }
        sizes[key.0.count_ones() as usize] += 1;
    }
    assert!(seen.iter().all(Option::is_some));
    assert!(supports.into_iter().all(|x| x));
    assert_eq!(full_labels.len(), (Q - 1).pow(2));
    println!(
        "F{Q} vectors={} orbits={} by_support_size={sizes:?} actions={}",
        seen.len(),
        labels.len(),
        group.len() * labels.len()
    );
}

fn main() {
    check::<2>();
    check::<3>();
    check::<5>();
    check::<7>();
    check::<9>();
}
