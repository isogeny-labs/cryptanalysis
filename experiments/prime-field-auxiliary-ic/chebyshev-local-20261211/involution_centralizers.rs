//! Check class sizes and centralizer orders directly. Helpers follow projected_conjugacy.rs.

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
fn predicted(q: usize, group: usize, x: Elem) -> (usize, usize) {
    let t = q - 1;
    let g = if t & 1 == 0 { 2 } else { 1 };
    if x.s == ID {
        assert_eq!(g, 2);
        let neg = vertices(x.d).map(|v| v != 1);
        let n = match neg.iter().filter(|&&b| b).count() {
            0 => 1,
            1 | 3 => 4,
            2 => match group {
                0 => 1,
                1 if neg[0] == neg[1] => 1,
                1 => 2,
                _ => 3,
            },
            _ => unreachable!(),
        };
        return (n, [4, 8, 24][group] * t.pow(4) / n);
    }
    if (0..4).any(|i| x.s[i] == i) {
        let a = match group {
            1 => 2,
            2 => 6,
            _ => unreachable!(),
        };
        return (a * t, 4 * t.pow(3));
    }
    let (a, b) = match group {
        0 => (1, 4),
        1 if x.s == [1, 0, 3, 2] => (1, 8),
        1 => (2, 4),
        _ => (3, 8),
    };
    (a * (t * t / g), b * t * t * g)
}

fn main() {
    for q in [2usize, 3, 4, 5, 7, 9] {
        let t = q - 1;
        let eye = images(q, Elem { s: ID, d: ONE });
        for (group, name) in ["Klein", "matching", "full"].into_iter().enumerate() {
            let mut maps = Vec::new();
            let mut lifts = BTreeMap::new();
            for s in permutations(group) {
                for code in 0..t.pow(4) {
                    let d = digits(code, t).map(|v| v + 1);
                    let tuple = Elem { s, d };
                    let x = images(q, tuple);
                    let inv = inverse(q, x);
                    assert_eq!(compose(q, x, inv), eye);
                    maps.push((x, inv));
                    if x != eye && compose(q, x, x) == eye {
                        assert!(lifts.insert(x, tuple).is_none());
                    }
                }
            }

            let n = lifts.len();
            let mut histogram = BTreeMap::new();
            while let Some(&x) = lifts.keys().next() {
                let mut orbit = BTreeSet::new();
                for &(e, inv) in &maps {
                    orbit.insert(compose(q, compose(q, e, x), inv));
                }
                let size = orbit.len();
                *histogram.entry(size).or_insert(0usize) += 1;
                for y in orbit {
                    let tuple = lifts.remove(&y).unwrap();
                    // Count commutants separately for every member, without division.
                    let commuting = maps
                        .iter()
                        .filter(|&&(e, _)| compose(q, e, y) == compose(q, y, e))
                        .count();
                    assert_eq!(
                        (size, commuting),
                        predicted(q, group, tuple),
                        "Q={q} {name} {tuple:?}"
                    );
                    assert_eq!(size * commuting, maps.len());
                }
            }
            let classes = histogram.values().sum::<usize>();
            assert_eq!(
                classes,
                if q & 1 == 0 {
                    [3, 3, 2][group]
                } else {
                    [21, 19, 13][group]
                }
            );
            assert_eq!(histogram.iter().map(|(s, m)| s * m).sum::<usize>(), n);
            println!(
                "Q={q} {name} involutions={n} pairs={} sizes={histogram:?}",
                n * maps.len()
            );
        }
    }
}
