//! Cube and conjugate basis images directly. Helpers follow order_three_classes.rs.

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

fn predicts_inversion(q: usize, s: Perm, d: Diag, perms: &[Perm]) -> bool {
    let v = vertices(d);
    if s == ID {
        let colors = v.map(|a| div(q, a, d[0]));
        return perms
            .iter()
            .any(|w| (0..4).all(|i| mul(q, colors[i], colors[w[i]]) == 1));
    }
    // A nonidentity projection has one fixed vertex and inverse s squared.
    let f = (0..4).find(|&j| s[j] == j).unwrap();
    let label = mul(q, d[0], mul(q, v[f], v[f]));
    label == 1 && perms.iter().any(|w| (0..4).all(|i| w[s[i]] == s[s[w[i]]]))
}

fn main() {
    for q in [2usize, 3, 4, 5, 7, 9] {
        let t = q - 1;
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
            let mut threes = BTreeMap::new();
            let mut subgroups = BTreeSet::new();
            for &s in &perms {
                for code in 0..t.pow(4) {
                    let d = digits(code, t).map(|v| v + 1);
                    let x = images(q, Elem { s, d });
                    let inv = inverse(q, x);
                    assert_eq!(compose(q, x, inv), eye);
                    maps.push((x, inv));
                    let square = compose(q, x, x);
                    if x == eye || compose(q, square, x) != eye {
                        continue;
                    }
                    assert_eq!(square, inv);
                    let mut subgroup = [eye, x, square];
                    subgroup.sort();
                    assert!(subgroup.windows(2).all(|p| p[0] != p[1]));
                    for &a in &subgroup {
                        for &b in &subgroup {
                            assert!(subgroup.contains(&compose(q, a, b)));
                        }
                    }
                    subgroups.insert(subgroup);
                    assert!(threes
                        .insert(x, predicts_inversion(q, s, d, &perms))
                        .is_none());
                }
            }
            let groups = subgroups.len();
            assert_eq!(groups * 2, threes.len());
            let mut stable = 0;
            let mut classes = 0;
            let mut element_class = BTreeMap::new();
            while let Some((&x, _)) = threes.first_key_value() {
                let orbit: BTreeSet<_> = maps
                    .iter()
                    .map(|&(e, i)| compose(q, compose(q, e, x), i))
                    .collect();
                let real = orbit.contains(&inverse(q, x));
                stable += usize::from(real);
                for y in orbit {
                    assert_eq!(threes.remove(&y), Some(real));
                    assert!(element_class.insert(y, classes).is_none());
                }
                classes += 1;
            }
            // Independently conjugate all three members. Compare the resulting
            // partition with unordered pairs of generator class indices.
            let mut pairs = BTreeSet::new();
            let mut subgroup_classes = 0;
            let pair = |a: [Images; 3]| {
                let mut ids: Vec<_> = a
                    .into_iter()
                    .filter(|x| *x != eye)
                    .map(|x| element_class[&x])
                    .collect();
                ids.sort();
                [ids[0], ids[1]]
            };
            while let Some(&a) = subgroups.first() {
                let orbit: BTreeSet<_> = maps
                    .iter()
                    .map(|&(e, i)| {
                        let mut b = a.map(|x| compose(q, compose(q, e, x), i));
                        b.sort();
                        b
                    })
                    .collect();
                let key = pair(a);
                assert!(pairs.insert(key));
                for b in orbit {
                    assert_eq!(pair(b), key);
                    assert!(subgroups.remove(&b));
                }
                subgroup_classes += 1;
            }
            assert_eq!(2 * subgroup_classes, classes + stable);
            assert_eq!(
                (stable, subgroup_classes),
                if t % 3 == 0 {
                    [(6, 16), (4, 12), (3, 10), (0, 19)][group]
                } else {
                    [(0, 0), (0, 0), (1, 1), (0, 1)][group]
                }
            );
            println!("Q={q} {name} maps={} groups={groups} element_classes={classes} stable={stable} subgroup_classes={subgroup_classes}",maps.len());
        }
    }
}
