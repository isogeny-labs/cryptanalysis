//! Enumerate all involution classes. Image and orbit helpers follow projected_conjugacy.rs.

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

// An order-two diagonal has unit entries with square one.
// Record the common sign separately from the vertex signs.
fn equivalent(a: Diag, b: Diag, perms: &[Perm]) -> bool {
    let va = vertices(a).map(|x| x != 1);
    let vb = vertices(b).map(|x| x != 1);
    a[0] == b[0]
        && perms.iter().any(|p| {
            [false, true]
                .into_iter()
                .any(|reverse| (0..4).all(|i| vb[i] == (va[p[i]] ^ reverse)))
        })
}

fn main() {
    for q in [2usize, 3, 4, 5, 7, 9] {
        let t = q - 1;
        let even = q & 1 == 0;
        let eye = images(q, Elem { s: ID, d: ONE });
        for (group, name) in ["Klein", "matching", "full"].into_iter().enumerate() {
            let perms = permutations(group);
            let mut maps = Vec::new();
            let mut involutions = BTreeSet::new();
            let mut kernel = BTreeMap::new();
            for &s in &perms {
                for code in 0..t.pow(4) {
                    let d = digits(code, t).map(|v| v + 1);
                    let x = images(q, Elem { s, d });
                    let inv = inverse(q, x);
                    assert_eq!(compose(q, x, inv), eye);
                    maps.push((x, inv));
                    if x == eye || compose(q, x, x) != eye {
                        continue;
                    }
                    assert!(involutions.insert(x));
                    if projection(x) == projection(eye) {
                        assert_eq!(s, ID);
                        assert!(d.iter().all(|&v| mul(q, v, v) == 1));
                        assert!(kernel.insert(x, d).is_none());
                    }
                }
            }
            assert_eq!(kernel.len(), if even { 0 } else { 15 });
            // Form full orbits before separating by projection.
            let ids = orbit_ids(q, &involutions, &maps);
            let mut diagonal = BTreeSet::new();
            let mut other = BTreeSet::new();
            for (&x, &id) in &ids {
                if kernel.contains_key(&x) {
                    diagonal.insert(id);
                } else {
                    other.insert(id);
                }
            }
            assert!(diagonal.is_disjoint(&other));
            let all = ids.values().collect::<BTreeSet<_>>().len();
            assert_eq!(diagonal.len() + other.len(), all);
            for (&x, &a) in &kernel {
                for (&y, &b) in &kernel {
                    assert_eq!(ids[&x] == ids[&y], equivalent(a, b, &perms));
                }
            }
            assert_eq!(diagonal.len(), if even { 0 } else { [9, 7, 5][group] });
            assert_eq!(
                other.len(),
                if even {
                    [3, 3, 2][group]
                } else {
                    [12, 12, 8][group]
                }
            );
            assert_eq!(
                all,
                if even {
                    [3, 3, 2][group]
                } else {
                    [21, 19, 13][group]
                }
            );
            println!("Q={q} {name} maps={} involutions={} kernel_pairs={} kernel_classes={} other_classes={} all_classes={all}",maps.len(),ids.len(),kernel.len().pow(2),diagonal.len(),other.len());
        }
    }
}
