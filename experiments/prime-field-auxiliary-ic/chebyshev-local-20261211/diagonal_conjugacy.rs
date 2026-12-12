//! Enumerate conjugates by all diagonal maps using the basis images from effective_involutions.rs.

use std::collections::BTreeSet;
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

fn main() {
    for q in [2usize, 3, 4, 5, 7, 9] {
        let t = q - 1;
        let g = if t & 1 == 0 { 2usize } else { 1 };
        let eye = images(q, Elem { s: ID, d: ONE });
        let diag: Vec<_> = (0..t.pow(4))
            .map(|code| {
                let d = digits(code, t).map(|v| v + 1);
                let e = images(q, Elem { s: ID, d });
                let inv = e.map(|(i, v)| (i, (1..q).find(|&r| mul(q, v, r) == 1).unwrap()));
                assert_eq!(compose(q, e, inv), eye);
                (e, inv)
            })
            .collect();
        for (group, name) in ["Klein", "matching", "full"].into_iter().enumerate() {
            let mut total = 0;
            let mut conjugations = 0usize;
            let mut lifts = 0usize;
            for s in permutations(group) {
                let mut fiber = BTreeSet::new();
                for code in 0..t.pow(4) {
                    let d = digits(code, t).map(|v| v + 1);
                    let m = images(q, Elem { s, d });
                    if compose(q, m, m) == eye {
                        assert!(fiber.insert(m));
                    }
                }
                lifts += fiber.len();
                // The action on diagonal edge weights permutes the six entries.
                let p = permute(s);
                let (size, classes) = if s == ID {
                    (1, g.pow(4))
                } else if (0..4).any(|i| s[s[i]] != i) {
                    (0, 0)
                } else if (0..4).any(|i| s[i] == i) {
                    (t, g * g)
                } else {
                    (t * t / g, g * g)
                };
                // Use direct composition on every diagonal and every lift.
                // Compare with the ratios of original and permuted weights.
                for &m in &fiber {
                    for &(e, inv) in &diag {
                        let c = compose(q, compose(q, e, m), inv);
                        let ratios: Vector = std::array::from_fn(|i| mul(q, e[i].1, inv[p[i]].1));
                        assert_eq!(c, m.map(|(i, v)| (i, mul(q, v, ratios[i]))));
                        assert_eq!(c == m, (0..6).all(|i| e[i].1 == e[p[i]].1));
                        conjugations += 1;
                    }
                }
                // Partition by independent orbit traversal, one representative at a time.
                let mut n = 0;
                while let Some(&m) = fiber.iter().next() {
                    let mut orbit = BTreeSet::new();
                    let mut stabilizer = 0;
                    for &(e, inv) in &diag {
                        let c = compose(q, compose(q, e, m), inv);
                        if c == m {
                            stabilizer += 1;
                        }
                        orbit.insert(c);
                    }
                    assert_eq!(orbit.len(), size);
                    assert_eq!(stabilizer * size, diag.len());
                    for x in orbit {
                        assert!(fiber.remove(&x));
                    }
                    if m != eye {
                        total += 1;
                    }
                    n += 1;
                }
                assert_eq!(n, classes, "Q={q}, {name}, s={s:?}");
            }
            assert_eq!(total, g.pow(4) + (3 + [0, 2, 6][group]) * g * g - 1);
            println!(
                "Q={q} {name} lifts={lifts} conjugations={conjugations} order_two_classes={total}"
            );
        }
    }
}
