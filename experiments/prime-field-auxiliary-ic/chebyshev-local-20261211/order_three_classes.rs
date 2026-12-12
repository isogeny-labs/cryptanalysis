//! Cube and conjugate basis images directly. Helpers follow projected_threes.rs.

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

fn div(q: usize, x: usize, y: usize) -> usize {
    (1..q).find(|&z| mul(q, y, z) == x).unwrap()
}

fn cube(q: usize, x: usize) -> usize {
    mul(q, mul(q, x, x), x)
}

// With c[i] = v[i]/u and u³ = 1 the edge multiplier is c[i] c[j].
// Construct the predicted diagonal map directly from these products.
fn from_colors(q: usize, c: Diag) -> Images {
    std::array::from_fn(|k| {
        let (i, j) = EDGES[k];
        (k, mul(q, c[i], c[j]))
    })
}

fn main() {
    for q in [2usize, 3, 4, 5, 7, 9] {
        let t = q - 1;
        let g = if t % 3 == 0 { 3usize } else { 1 };
        let eye = images(q, Elem { s: ID, d: ONE });
        for (group, name) in ["Klein", "matching", "full", "cyclic"]
            .into_iter()
            .enumerate()
        {
            let perms = if group == 3 {
                vec![ID, [0, 2, 3, 1], [0, 3, 1, 2]]
            } else {
                permutations(group)
            };
            let mut maps = Vec::new();
            let mut colors = BTreeMap::new();
            let mut threes = BTreeSet::new();
            for &s in &perms {
                for code in 0..t.pow(4) {
                    let d = digits(code, t).map(|v| v + 1);
                    let x = images(q, Elem { s, d });
                    let inv = inverse(q, x);
                    assert_eq!(compose(q, x, inv), eye);
                    maps.push((x, inv));
                    let cubed = compose(q, compose(q, x, x), x) == eye;
                    if s == ID {
                        assert_eq!(cubed, d.iter().all(|&z| cube(q, z) == 1));
                        if cubed {
                            let c = vertices(d).map(|a| div(q, a, d[0]));
                            assert!(c.iter().all(|&z| cube(q, z) == 1));
                            assert_eq!(x, from_colors(q, c));
                            assert!(colors.insert(x, c).is_none());
                        }
                    }
                    if x != eye && cubed {
                        assert!(threes.insert(x));
                    }
                }
            }
            assert_eq!(colors.len(), g.pow(4));
            assert_eq!(colors.remove(&eye), Some(ONE));
            for (&x, &c) in &colors {
                for &s in &perms {
                    let w = images(q, Elem { s, d: ONE });
                    let y = compose(q, compose(q, w, x), inverse(q, w));
                    assert_eq!(colors[&y], s.map(|i| c[i]));
                }
            }
            let elements = threes.len();
            let mut classes = 0;
            let mut diagonal = 0;
            while let Some(&x) = threes.first() {
                let orbit: BTreeSet<_> = maps
                    .iter()
                    .map(|&(e, inv)| compose(q, compose(q, e, x), inv))
                    .collect();
                if let Some(&c) = colors.get(&x) {
                    let predicted: BTreeSet<_> = perms
                        .iter()
                        .map(|s| from_colors(q, s.map(|i| c[i])))
                        .collect();
                    assert_eq!(orbit, predicted);
                    diagonal += 1;
                } else {
                    assert!(orbit.iter().all(|y| !colors.contains_key(y)));
                }
                for y in orbit {
                    assert!(threes.remove(&y));
                }
                classes += 1;
            }
            let expected = [
                (g.pow(4) + 3 * g * g) / 4,
                (g.pow(4) + 2 * g.pow(3) + 3 * g * g + 2 * g) / 8,
                (g + 3) * (g + 2) * (g + 1) * g / 24,
                (g.pow(4) + 2 * g * g) / 3,
            ][group]
                - 1;
            assert_eq!(diagonal, expected);
            assert_eq!(classes, expected + [0, 0, 1, 2][group] * g);
            assert_eq!(elements, g.pow(4) - 1 + [0, 0, 8, 2][group] * g * t * t);
            println!(
                "Q={q} {name} maps={} elements={elements} diagonal={diagonal} classes={classes}",
                maps.len()
            );
        }
    }
}
