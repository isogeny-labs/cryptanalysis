// Field-generic Hasse grid cap. PR #2812 measured the F13 cap: the nodes
// repeat residues mod 13 and the span collapses from width 14. This suite
// re-implements the grid construction self-contained, parameterized by the
// field prime, reproduces the F13 numbers as an independent control, then
// measures F17: the span holds up to the field prime (widths 14-15 become
// reachable), the deficiency past the cap follows deficit(p+r) = sum_{j=1..r}
// (p+j), and the r=1 duplicate-node decomposition is exact.
use std::collections::{BTreeMap, BTreeSet};

type E = [usize; 3];
type Poly = BTreeMap<E, i32>;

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
    // The Hasse factor at node d: mode 0 ordinary, 1 single and 2 double
    // modification, over the monomial basis [1, u, v, r].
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
    // Echelon rank of the generators over the monomials of degree <= w,
    // pivots from the last nonzero coordinate, as in the pinned suites.
    fn rank(&self, w: usize) -> usize {
        let mut exps = Vec::new();
        for d in 0..=w {
            for i in 0..=d {
                for j in 0..=d - i {
                    exps.push([i, j, d - i - j]);
                }
            }
        }
        let ids: BTreeMap<E, usize> =
            exps.iter().enumerate().map(|(i, &e)| (e, i)).collect();
        let mut rows: Vec<Vec<i32>> = vec![Vec::new(); exps.len()];
        let mut rank = 0;
        for f in self.grid(w) {
            let mut v = vec![0; exps.len()];
            for (e, &x) in &f {
                v[ids[e]] = x;
            }
            for i in (0..v.len()).rev() {
                if v[i] == 0 {
                    continue;
                }
                if rows[i].is_empty() {
                    let a = self.inv(v[i]);
                    v.truncate(i + 1);
                    for x in &mut v {
                        if *x != 0 {
                            *x = self.m(*x * a);
                        }
                    }
                    rows[i] = v;
                    rank += 1;
                    break;
                }
                let a = v[i];
                for (x, &y) in v.iter_mut().zip(&rows[i]) {
                    if y != 0 {
                        *x = self.m(*x - a * y);
                    }
                }
            }
        }
        rank
    }
    fn divisible_by_r(&self, f: &Poly) -> bool {
        !f.is_empty() && f.keys().all(|e| e[2] >= 1)
    }
    fn divide_by_r(&self, f: &Poly) -> Poly {
        f.iter()
            .map(|(&e, &x)| {
                let mut g = e;
                g[2] -= 1;
                (g, x)
            })
            .collect()
    }
    fn negate(&self, f: &Poly) -> Poly {
        f.iter().map(|(&e, &x)| (e, self.m(-x))).collect()
    }
}

// dim R_w = C(w+2, 2) for three variables.
fn dim_r(w: usize) -> usize {
    (w + 1) * (w + 2) / 2
}

fn measure(p: i32) {
    let f = Field::new(p);
    let cap = p as usize;
    let mut deficits = Vec::new();
    for w in 9..=cap + 3 {
        let gens = f.grid(w);
        let n = gens.len();
        let rank = f.rank(w);
        let dim = dim_r(w);
        if w <= cap {
            assert_eq!(rank, dim, "spanning must hold at p={p}, w={w}");
        } else {
            deficits.push((w - cap, dim - rank));
        }
        println!("{p},{w},{n},{dim},{rank},{}", dim - rank);
    }
    // The duplicate nodes: F_p = F_0 = -r and F_{p+1} = F_1.
    assert_eq!(f.factor(p, 0), f.factor(0, 0));
    assert_eq!(f.factor(p, 0), Poly::from([([0, 0, 1], f.m(-1))]));
    assert_eq!(f.factor(p + 1, 0), f.factor(1, 0));
    // The r=1 decomposition at width p+1: exactly one generator escapes the
    // factor r, the carrying generators divided by r are the negations of the
    // width-p grid, and the rank is dim R_p + 1.
    let w = cap + 1;
    let gens = f.grid(w);
    assert_eq!(gens.len(), dim_r(w));
    let mut escaped = Vec::new();
    let mut carrying = Vec::new();
    let mut k = 0;
    for i in 0..=w {
        for j in i..=w {
            if f.divisible_by_r(&gens[k]) {
                if cap != i && cap != j {
                    carrying.push(f.divide_by_r(&gens[k]));
                }
            } else {
                escaped.push((i, j));
            }
            k += 1;
        }
    }
    assert_eq!(escaped, vec![(0, cap)]);
    let mut expected = Poly::from([([0; 3], 1)]);
    for d in 1..cap {
        expected = f.product(&expected, &f.factor(d as i32, 0));
    }
    let mut form = Poly::new();
    for (&e, &x) in &expected {
        let mut g = e;
        g[1] += 2;
        form.insert(g, x);
    }
    // The enumeration is (i, j >= i), so G_{0,p} sits at index p.
    assert_eq!(gens[cap], form);
    let width_p: BTreeSet<Poly> = f
        .grid(cap)
        .into_iter()
        .map(|g| f.negate(&g))
        .collect();
    let divided: BTreeSet<Poly> = carrying.into_iter().collect();
    assert_eq!(divided.len(), dim_r(cap));
    assert_eq!(divided, width_p);
    assert_eq!(f.rank(w), dim_r(cap) + 1);
    // The growth formula: deficit(p+r) = sum_{j=1..r} (p+j).
    for (r, deficit) in deficits {
        let predicted: i64 = (1..=r as i64).map(|j| p as i64 + j).sum();
        assert_eq!(deficit as i64, predicted, "growth formula at p={p}, r={r}");
    }
}

fn main() {
    println!("p,width,n,dim,rank,deficiency");
    measure(13);
    measure(17);
}

#[test]
fn fieldcap() {
    println!("p,width,n,dim,rank,deficiency");
    measure(13);
    measure(17);
}