//! Cube and conjugate basis images directly. Helpers follow strong_reality and projected_threes.rs.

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

// Close each subgroup under adjoining each remaining permutation.
// Every subgroup has a finite generating list, so this reaches all of them.
fn all_subgroups() -> Vec<Vec<Perm>> {
    let full = permutations(2);
    let mut groups = vec![vec![ID]];
    let mut pos = 0;
    while pos < groups.len() {
        let h = groups[pos].clone();
        pos += 1;
        for &s in &full {
            if h.contains(&s) {
                continue;
            }
            let mut gens = h.clone();
            gens.push(s);
            let mut next = gens.clone();
            let mut index = 0;
            while index < next.len() {
                let x = next[index];
                index += 1;
                for &y in &gens {
                    let z = y.map(|i| x[i]);
                    if !next.contains(&z) {
                        next.push(z);
                    }
                }
            }
            next.sort();
            if !groups.contains(&next) {
                groups.push(next);
            }
        }
    }
    assert_eq!(groups.len(), 30);
    groups
}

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

// On the normalized model, weights on edges avoiding the fixed vertex
// are u and the three incident weights are u*a, since a² = 1.
fn signs(q: usize, f: usize, z: Images) -> (usize, usize) {
    let mut weights = [0; 2];
    for (k, (i, j)) in EDGES.into_iter().enumerate() {
        let index = usize::from(i == f || j == f);
        let c = z[k].1;
        assert_eq!(mul(q, c, c), 1);
        assert!(weights[index] == 0 || weights[index] == c);
        weights[index] = c;
    }
    (weights[0], div(q, weights[1], weights[0]))
}

fn main() {
    let groups = all_subgroups();
    for q in [2usize, 3, 4, 5, 7, 9] {
        let t = q - 1;
        let eye = images(q, Elem { s: ID, d: ONE });
        let roots: Vec<_> = (1..q).filter(|&r| mul(q, r, r) == 1).collect();
        let mut totals = [0usize; 6];
        for h in &groups {
            let mut maps = Vec::new();
            let mut lifts = Vec::new();
            for &s in h {
                for code in 0..t.pow(4) {
                    let d = digits(code, t).map(|v| v + 1);
                    let x = images(q, Elem { s, d });
                    let i = inverse(q, x);
                    assert_eq!(compose(q, x, i), eye);
                    maps.push((x, i));
                    if s != ID && compose(q, x, x) == i {
                        let (r, b) = coordinates(q, s, d);
                        lifts.push((x, i, s, r, b));
                    }
                }
            }
            totals[0] += maps.len();
            totals[1] += lifts.len();
            for (x, y, s, r, b) in lifts {
                let mut center = Vec::new();
                let mut inverters = BTreeSet::new();
                for &(z, i) in &maps {
                    let image = compose(q, compose(q, z, x), i);
                    if image == x {
                        center.push((z, i));
                    }
                    if z == i && image == y {
                        assert!(inverters.insert(z));
                    }
                }
                let rev: Vec<_> = h
                    .iter()
                    .copied()
                    .filter(|w| (0..4).all(|j| w[s[j]] == s[s[w[j]]]))
                    .collect();
                if rev.is_empty() {
                    totals[2] += 1;
                }
                if r != 1 || rev.is_empty() {
                    assert!(inverters.is_empty());
                    continue;
                }
                totals[3] += 1;
                totals[4] += inverters.len();
                assert_eq!(rev.len(), 3);
                let f = (0..4).find(|&j| s[j] == j).unwrap();
                let e = witness(q, s, b);
                let ei = inverse(q, e);
                assert_eq!(
                    compose(q, compose(q, ei, x), e),
                    images(q, Elem { s, d: ONE })
                );
                let mut predicted = BTreeMap::new();
                for &u in &roots {
                    for &a in &roots {
                        for &w in &rev {
                            let v = ID.map(|j| if j == f { 1 } else { a });
                            let mut z = images(q, Elem { s: w, d: ONE });
                            for entry in &mut z {
                                let (i, j) = EDGES[entry.0];
                                entry.1 = mul(q, u, mul(q, v[i], v[j]));
                            }
                            let lift = compose(q, compose(q, e, z), ei);
                            assert!(predicted.insert(lift, (u, a)).is_none());
                        }
                    }
                }
                assert_eq!(inverters, predicted.keys().copied().collect());
                let mut labels = BTreeSet::new();
                while let Some(&z) = inverters.first() {
                    let orbit: BTreeSet<_> = center
                        .iter()
                        .map(|&(c, i)| compose(q, compose(q, c, z), i))
                        .collect();
                    assert_eq!(orbit.len(), 3);
                    let label = predicted[&z];
                    assert!(labels.insert(label));
                    for v in orbit {
                        assert_eq!(predicted[&v], label);
                        assert_eq!(signs(q, f, compose(q, compose(q, ei, v), e)), label);
                        assert!(inverters.remove(&v));
                    }
                }
                assert_eq!(labels.len(), roots.len().pow(2));
                totals[5] += labels.len();
            }
        }
        let [maps, lifts, separate, eligible, inverters, orbits] = totals;
        assert!(separate > 0 && eligible > 0);
        assert_eq!(orbits, eligible * roots.len().pow(2));
        assert_eq!(inverters, 3 * orbits);
        println!("Q={q} maps={maps} lifts={lifts} separate={separate} eligible={eligible} inverters={inverters} orbits={orbits}");
    }
}
