//! Check normal forms against diagonal orbits. Image helpers follow diagonal_conjugacy.rs.

use std::collections::BTreeMap;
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

const SINGLE: Perm = [0, 2, 1, 3];
const DOUBLE: Perm = [3, 2, 1, 0];

fn div(q: usize, x: usize, y: usize) -> usize {
    (1..q).find(|&z| mul(q, y, z) == x).unwrap()
}

// The new vertex i reads old vertex p[i]. Renormalize at vertex zero.
fn relabel(q: usize, d: Diag, p: Perm) -> Diag {
    let v = vertices(d);
    let z = v[p[0]];
    [
        mul(q, d[0], mul(q, z, z)),
        div(q, v[p[1]], z),
        div(q, v[p[2]], z),
        div(q, v[p[3]], z),
    ]
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Label {
    Identity(Diag),
    Single(usize, usize),
    Double(usize, usize),
}

fn label(q: usize, r: Perm, d: Diag) -> Label {
    let [u, _, _, c] = d;
    match r {
        ID => Label::Identity(d),
        SINGLE => Label::Single(u, c),
        DOUBLE => {
            // Use the least encoded element of each multiplicative square class.
            let m = (1..q).map(|z| mul(q, c, mul(q, z, z))).min().unwrap();
            Label::Double(mul(q, u, c), m)
        }
        _ => unreachable!(),
    }
}

fn representative(q: usize, l: Label) -> Diag {
    match l {
        Label::Identity(d) => d,
        Label::Single(u, c) => [u, 1, 1, c],
        Label::Double(sign, c) => [div(q, sign, c), 1, c, c],
    }
}

fn witness(q: usize, r: Perm, x: Diag, y: Diag) -> Diag {
    match r {
        ID => ONE,
        SINGLE => [1, y[1], x[1], 1],
        DOUBLE => {
            let z = (1..q)
                .find(|&z| mul(q, x[3], mul(q, z, z)) == y[3])
                .unwrap();
            [1, y[1], mul(q, x[1], z), z]
        }
        _ => unreachable!(),
    }
}

fn main() {
    let all = permutations(2);
    for q in [2usize, 3, 4, 5, 7, 9] {
        let t = q - 1;
        let g = if t & 1 == 0 { 2usize } else { 1 };
        let eye = images(q, Elem { s: ID, d: ONE });
        let diagonals: Vec<_> = (0..t.pow(4))
            .map(|code| {
                let d = digits(code, t).map(|v| v + 1);
                let e = images(q, Elem { s: ID, d });
                let inv = e.map(|(i, v)| (i, div(q, 1, v)));
                assert_eq!(compose(q, e, inv), eye);
                (e, inv)
            })
            .collect();
        for (group, name) in ["Klein", "matching", "full"].into_iter().enumerate() {
            let (mut lifts, mut classes, mut pairs, mut witnesses) = (0, 0, 0, 0);
            for s in permutations(group) {
                let mut fiber = BTreeMap::new();
                for code in 0..t.pow(4) {
                    let d = digits(code, t).map(|v| v + 1);
                    let x = images(q, Elem { s, d });
                    if compose(q, x, x) == eye {
                        assert!(fiber.insert(x, d).is_none());
                    }
                }
                if (0..4).any(|i| s[s[i]] != i) {
                    assert!(fiber.is_empty());
                    continue;
                }
                let r = if s == ID {
                    ID
                } else if (0..4).any(|i| s[i] == i) {
                    SINGLE
                } else {
                    DOUBLE
                };
                // Choose p with s p = p r. It need not be in the subgroup.
                let p = if s == r {
                    ID
                } else {
                    *all.iter()
                        .find(|p| (0..4).all(|i| s[p[i]] == p[r[i]]))
                        .unwrap()
                };
                let back = ID.map(|i| p.iter().position(|&j| j == i).unwrap());
                let mut orbits = BTreeMap::new();
                let mut labels = BTreeMap::new();
                for (&x, &d) in &fiber {
                    let a = relabel(q, d, p);
                    assert_eq!(relabel(q, a, back), d);
                    let l = label(q, r, a);
                    let b = representative(q, l);
                    let rep = images(
                        q,
                        Elem {
                            s,
                            d: relabel(q, b, back),
                        },
                    );
                    assert!(fiber.contains_key(&rep));
                    assert_eq!(label(q, r, b), l);
                    let e = images(
                        q,
                        Elem {
                            s: ID,
                            d: relabel(q, witness(q, r, a, b), back),
                        },
                    );
                    assert_eq!(compose(q, e, x), compose(q, rep, e));
                    labels.insert(l, rep);
                    if orbits.contains_key(&x) {
                        continue;
                    }

                    for &(e, inv) in &diagonals {
                        let y = compose(q, compose(q, e, x), inv);
                        assert!(fiber.contains_key(&y));

                        if let Some(old) = orbits.insert(y, x) {
                            assert_eq!(old, x);
                        }
                    }
                }
                assert_eq!(orbits.len(), fiber.len());
                assert_eq!(labels.len(), if r == ID { g.pow(4) } else { g * g });
                classes += labels.len();
                lifts += fiber.len();
                for (&x, &dx) in &fiber {
                    let a = relabel(q, dx, p);
                    for (&y, &dy) in &fiber {
                        pairs += 1;
                        let b = relabel(q, dy, p);
                        let same = label(q, r, a) == label(q, r, b);
                        assert_eq!(same, orbits[&x] == orbits[&y]);
                        if same {
                            let e = images(
                                q,
                                Elem {
                                    s: ID,
                                    d: relabel(q, witness(q, r, a, b), back),
                                },
                            );
                            assert_eq!(compose(q, e, x), compose(q, y, e));
                            witnesses += 1;
                        }
                    }
                }
            }
            println!(
                "Q={q} {name} lifts={lifts} classes={classes} pairs={pairs} witnesses={witnesses}"
            );
        }
    }
}
