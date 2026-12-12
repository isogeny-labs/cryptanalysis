//! Compare per-size class counts with direct conjugation. Helpers follow projected_conjugacy.rs.

use std::collections::{BTreeMap, BTreeSet};
const EDGES: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];
type Vector = [usize; 6];

fn mul(q: usize, x: usize, y: usize) -> usize {
    match q {
        4 | 9 => {
            let p = if q == 4 { 2 } else { 3 };
            let (a, b, c, d) = (x % p, x / p, y % p, y / p);
            // i² = i + 1 in F4 and i² = -1 in F9.
            let constant = (a * c + (p - 1) * b * d) % p;
            let linear = (a * d + b * c + if p == 2 { b * d } else { 0 }) % p;
            constant + p * linear
        }
        2 | 3 | 5 | 7 => x * y % q,
        _ => unreachable!(),
    }
}

fn digits<const N: usize>(mut code: usize, q: usize) -> [usize; N] {
    std::array::from_fn(|_| {
        let a = code % q;
        code /= q;
        a
    })
}

fn permute(s: [usize; 4]) -> Vector {
    EDGES.map(|(i, j)| {
        let (a, b) = (s[i], s[j]);
        EDGES
            .iter()
            .position(|&e| e == (a.min(b), a.max(b)))
            .unwrap()
    })
}

type Perm = [usize; 4];

type Diag = [usize; 4];
const ID: Perm = [0, 1, 2, 3];
const ONE: Diag = [1; 4];

fn vertices(d: Diag) -> Perm {
    [1, d[1], d[2], d[3]]
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Elem {
    // The stored permutation reads input labels. Projection is its inverse.
    s: Perm,
    d: Diag,
}

// Each basis vector has a single nonzero image entry. Store its index and value.
type Images = [(usize, usize); 6];
fn images(q: usize, x: Elem) -> Images {
    let mut result = [(0, 0); 6];
    let v = vertices(x.d);
    for (out, src) in permute(x.s).into_iter().enumerate() {
        let (i, j) = EDGES[out];
        result[src] = (out, mul(q, x.d[0], mul(q, v[i], v[j])));
    }
    result
}
fn compose(q: usize, a: Images, b: Images) -> Images {
    b.map(|(i, c)| (a[i].0, mul(q, a[i].1, c)))
}

fn permutations(group: usize) -> Vec<Perm> {
    let mut perms = Vec::new();
    for code in 0..256 {
        let s: Perm = digits(code, 4);
        if (0..4).any(|i| s[..i].contains(&s[i])) {
            continue;
        }
        let p = permute(s);
        if group < 2 && ![0, 5].contains(&p[0]) {
            continue;
        }
        if group == 0 && ![1, 4].contains(&p[1]) {
            continue;
        }
        perms.push(s);
    }
    assert_eq!(perms.len(), [4, 8, 24][group]);
    perms
}

fn inverse(q: usize, m: Images) -> Images {
    let mut out = [(0, 0); 6];
    for (i, (j, c)) in m.into_iter().enumerate() {
        out[j] = (i, (1..q).find(|&z| mul(q, z, c) == 1).unwrap());
    }
    out
}
type Histogram = BTreeMap<usize, usize>;
fn add(hist: &mut Histogram, size: usize, count: usize) {
    *hist.entry(size).or_default() += count;
}
fn combined(kernel: &Histogram, projected: &Histogram) -> Histogram {
    let mut both = kernel.clone();
    for (&size, &count) in projected {
        add(&mut both, size, count);
    }
    both
}

fn predicted(q: usize, group: usize) -> (Histogram, Histogram, bool) {
    let t = q - 1;
    let g = if t & 1 == 0 { 2 } else { 1 };
    let d = t * t / g;
    let mut kernel = Histogram::new();
    if g == 2 {
        add(&mut kernel, 1, [7, 3, 1][group]);
        add(&mut kernel, 4, 2);
        if group == 1 {
            add(&mut kernel, 2, 2);
        }
        if group == 2 {
            add(&mut kernel, 3, 2);
        }
    }
    // Each entry is one term of the formula, even if its size repeats.
    let rows = match group {
        0 => vec![(d, 3 * g * g)],
        1 => vec![(d, g * g), (2 * d, g * g), (2 * t, g * g)],
        _ => vec![(3 * d, g * g), (6 * t, g * g)],
    };
    let terms = kernel.len() + rows.len();
    let mut projected = Histogram::new();
    for (size, count) in rows {
        add(&mut projected, size, count);
    }
    let collision = combined(&kernel, &projected).len() < terms;
    (kernel, projected, collision)
}

fn main() {
    for q in [2usize, 3, 4, 5, 7, 9] {
        let t = q - 1;
        let eye = images(q, Elem { s: ID, d: ONE });
        let diagonal = |x: Images| x.map(|(i, _)| i) == eye.map(|(i, _)| i);
        for (group, name) in ["Klein", "matching", "full"].into_iter().enumerate() {
            let mut maps = Vec::new();
            let mut lifts = BTreeSet::new();
            for s in permutations(group) {
                for code in 0..t.pow(4) {
                    let d = digits(code, t).map(|v| v + 1);
                    let x = images(q, Elem { s, d });
                    let inv = inverse(q, x);
                    assert_eq!(compose(q, x, inv), eye);
                    maps.push((x, inv));
                    if x != eye && compose(q, x, x) == eye {
                        assert!(lifts.insert(x));
                    }
                }
            }
            let n = lifts.len();
            let (mut kernel, mut projected) = (Histogram::new(), Histogram::new());
            let mut all = Histogram::new();
            while let Some(&x) = lifts.iter().next() {
                let orbit: BTreeSet<_> = maps
                    .iter()
                    .map(|&(e, inv)| compose(q, compose(q, e, x), inv))
                    .collect();
                add(&mut all, orbit.len(), 1);
                add(
                    if diagonal(x) {
                        &mut kernel
                    } else {
                        &mut projected
                    },
                    orbit.len(),
                    1,
                );
                for y in orbit {
                    assert_eq!(diagonal(x), diagonal(y));
                    assert!(lifts.remove(&y));
                }
            }
            let (k, p, collision) = predicted(q, group);
            assert_eq!(kernel, k);
            assert_eq!(projected, p);
            assert_eq!(all, combined(&k, &p));
            assert_eq!(n, all.iter().map(|(s, c)| s * c).sum::<usize>());
            assert_eq!(
                collision,
                match group {
                    0 => false,
                    1 => matches!(q, 2 | 3 | 5),
                    _ => q == 5,
                }
            );
            let classes = all.values().sum::<usize>();
            println!("Q={q} {name} classes={classes} collision={collision} sizes={all:?}");
        }
    }
}
