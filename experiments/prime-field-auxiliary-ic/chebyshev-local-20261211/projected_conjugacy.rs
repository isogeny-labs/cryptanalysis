//! Conjugate basis images directly. Field and image helpers follow diagonal_conjugacy.rs.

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

// Recover the vertex action from the induced permutation of edges.
// For a lift squaring to one the stored permutation equals its inverse.
fn projection(x: Images) -> Vector {
    x.map(|(i, _)| i)
}

fn orbit_ids(
    q: usize,
    lifts: &BTreeSet<Images>,
    maps: &[(Images, Images)],
) -> BTreeMap<Images, Images> {
    let mut ids = BTreeMap::new();
    for &x in lifts {
        if ids.contains_key(&x) {
            continue;
        }
        for &(e, inv) in maps {
            let y = compose(q, compose(q, e, x), inv);
            assert!(lifts.contains(&y));
            if let Some(old) = ids.insert(y, x) {
                assert_eq!(old, x);
            }
        }
    }
    assert_eq!(ids.len(), lifts.len());
    ids
}

fn main() {
    for q in [2usize, 3, 4, 5, 7, 9] {
        let t = q - 1;
        let g = if t & 1 == 0 { 2 } else { 1 };
        let eye = images(q, Elem { s: ID, d: ONE });
        for (group, name) in ["Klein", "matching", "full"].into_iter().enumerate() {
            let mut maps = Vec::new();
            let mut diagonals = Vec::new();
            let mut vertices = Vec::new();
            let mut lifts = BTreeSet::new();
            let mut vertex_twos = BTreeSet::new();
            for s in permutations(group) {
                for code in 0..t.pow(4) {
                    let d = digits(code, t).map(|v| v + 1);
                    let x = images(q, Elem { s, d });
                    let inv = inverse(q, x);
                    assert_eq!(compose(q, x, inv), eye);
                    maps.push((x, inv));
                    if s == ID {
                        diagonals.push((x, inv));
                    }
                    if d == ONE {
                        vertices.push((x, inv));
                    }
                    if projection(x) != projection(eye) && compose(q, x, x) == eye {
                        assert!(lifts.insert(x));
                        if d == ONE {
                            vertex_twos.insert(x);
                        }
                    }
                }
            }

            let full = orbit_ids(q, &lifts, &maps);
            let diag = orbit_ids(q, &lifts, &diagonals);
            let base = orbit_ids(q, &vertex_twos, &vertices);
            let mut above = BTreeMap::<Images, BTreeSet<Images>>::new();
            let mut transports = 0;
            for &x in &lifts {
                let px = x.map(|(i, _)| (i, 1));
                above.entry(base[&px]).or_default().insert(full[&x]);

                // Every vertex conjugator into the same projection gives
                // the same diagonal class, including the original projection.
                let mut targets = BTreeMap::new();
                for &(e, inv) in &vertices {
                    let y = compose(q, compose(q, e, x), inv);
                    assert_eq!(full[&x], full[&y]);
                    if let Some(old) = targets.insert(projection(y), diag[&y]) {
                        assert_eq!(old, diag[&y]);
                    }
                    transports += 1;
                }
                assert_eq!(targets[&projection(x)], diag[&x]);
                // Test the complete criterion for every ordered pair.
                for &y in &lifts {
                    let predicted = targets.get(&projection(y)) == Some(&diag[&y]);
                    assert_eq!(predicted, full[&x] == full[&y]);
                }
            }
            let classes = full.values().collect::<BTreeSet<_>>().len();
            assert_eq!(above.len(), [3, 3, 2][group]);
            assert!(above.values().all(|a| a.len() == g * g));
            assert_eq!(classes, above.len() * g * g);
            println!(
                "Q={q} {name} lifts={} transports={transports} pairs={} base={} classes={classes}",
                lifts.len(),
                lifts.len().pow(2),
                above.len()
            );
        }
    }
}
