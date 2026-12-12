//! Cube and conjugate basis images directly. Helpers follow projected_conjugacy.rs.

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

// The stored permutation s reads input labels. The fixed vertex is
// also fixed by the projection (the inverse of s).
fn coordinates(q: usize, s: Perm, d: Diag) -> (usize, Diag) {
    let f = (0..4).find(|&i| s[i] == i).unwrap();
    let v = vertices(d);
    let r = mul(q, d[0], mul(q, v[f], v[f]));
    (r, v.map(|a| div(q, a, v[f])))
}

fn witness(q: usize, s: Perm, b: Diag) -> Images {
    // Solve e[i] / e[s[i]] = b[i] around the moving cycle.
    let mut v = ONE;
    let mut i = (0..4).find(|&i| s[i] != i).unwrap();
    for _ in 0..2 {
        v[s[i]] = div(q, v[i], b[i]);
        i = s[i];
    }
    let mut d = v.map(|a| div(q, a, v[0]));
    d[0] = 1;
    images(q, Elem { s: ID, d })
}

fn check_orbits(
    q: usize,
    mut lifts: BTreeMap<Images, (Perm, usize)>,
    maps: &[(Images, Images)],
    expected_size: usize,
) -> usize {
    let mut n = 0;
    while let Some((&x, &(_, r))) = lifts.first_key_value() {
        let orbit: BTreeSet<_> = maps
            .iter()
            .map(|&(e, inv)| compose(q, compose(q, e, x), inv))
            .collect();
        assert_eq!(orbit.len(), expected_size);
        for y in orbit {
            let (_, label) = lifts.remove(&y).unwrap();
            assert_eq!(label, r);
        }
        n += 1;
    }
    n
}

fn main() {
    for q in [2usize, 3, 4, 5, 7, 9] {
        let t = q - 1;
        let g = if t % 3 == 0 { 3 } else { 1 };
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
            let mut diag = Vec::new();
            let mut lifts = BTreeMap::new();
            let mut bins = BTreeMap::new();
            for s in perms {
                for code in 0..t.pow(4) {
                    let d = digits(code, t).map(|v| v + 1);
                    let x = images(q, Elem { s, d });
                    let inv = inverse(q, x);
                    assert_eq!(compose(q, x, inv), eye);
                    maps.push((x, inv));
                    let cubed = compose(q, compose(q, x, x), x) == eye;
                    if s == ID {
                        assert_eq!(cubed, d.iter().all(|&a| cube(q, a) == 1));
                        diag.push((x, inv));
                        continue;
                    }
                    if (0..4).any(|i| s[s[s[i]]] != i) {
                        assert!(!cubed);
                        continue;
                    }
                    let (r, b) = coordinates(q, s, d);
                    assert_eq!(
                        cubed,
                        cube(q, r) == 1 && b.into_iter().fold(1, |a, c| mul(q, a, c)) == 1
                    );
                    if !cubed {
                        continue;
                    }
                    let e = witness(q, s, b);
                    let model = images(q, Elem { s, d: [r, 1, 1, 1] });
                    assert_eq!(compose(q, e, model), compose(q, x, e));
                    assert!(lifts.insert(x, (s, r)).is_none());
                    *bins.entry((s, r)).or_insert(0usize) += 1;
                }
            }
            let count = lifts.len();
            let projections = [0, 0, 8, 2][group];
            assert_eq!(bins.len(), projections * g);
            assert!(bins.values().all(|&n| n == t * t));
            let diagonal = check_orbits(q, lifts.clone(), &diag, t * t);
            assert_eq!(diagonal, bins.len());
            let classes = check_orbits(q, lifts, &maps, if group == 2 { 8 * t * t } else { t * t });
            assert_eq!(classes, [0, 0, 1, 2][group] * g);
            println!("Q={q} {name} maps={} projected={count} diagonal_orbits={diagonal} classes={classes}",maps.len());
        }
    }
}
