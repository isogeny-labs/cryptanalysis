//! Square basis images to count elements of order two. Helpers follow effective_center.rs.

use std::collections::HashSet;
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

fn predicted(s: Perm, t: usize, g: usize) -> usize {
    if s == ID {
        g.pow(4)
    } else if (0..4).any(|i| s[s[i]] != i) {
        0
    } else if (0..4).any(|i| s[i] == i) {
        t * g * g
    } else {
        t * t * g
    }
}

fn check_representative(q: usize, s: Perm, [u, a, b, c]: Diag, squares: bool) {
    let sign = |x| mul(q, x, x) == 1;
    let expected = match s {
        ID => [u, a, b, c].into_iter().all(sign),
        [0, 2, 1, 3] => sign(u) && sign(c) && mul(q, a, b) == 1,
        [3, 2, 1, 0] => c == mul(q, a, b) && sign(mul(q, u, c)),
        _ => return,
    };
    assert_eq!(squares, expected, "Q={q} s={s:?} d={:?}", [u, a, b, c]);
}

fn main() {
    for q in [2usize, 3, 4, 5, 7, 9] {
        let t = q - 1;
        let g = if t & 1 == 0 { 2usize } else { 1 };
        let eye = images(q, Elem { s: ID, d: ONE });
        for (group, name) in ["Klein", "matching", "full"].into_iter().enumerate() {
            let mut total = 0;
            let mut count = 0;
            let mut seen = HashSet::new();
            let perms = permutations(group);
            for &s in &perms {
                let mut fiber = 0;
                for code in 0..t.pow(4) {
                    let d = digits(code, t).map(|v| v + 1);
                    let m = images(q, Elem { s, d });
                    assert!(seen.insert(m));
                    let squares = compose(q, m, m) == eye;
                    check_representative(q, s, d, squares);
                    if squares {
                        fiber += 1;
                        if m != eye {
                            count += 1;
                        }
                    }
                }
                assert_eq!(fiber, predicted(s, t, g), "Q={q} {name} s={s:?}");
                total += fiber;
            }
            assert_eq!(seen.len(), perms.len() * t.pow(4));
            let k = [0, 2, 6][group];
            assert_eq!(count, g.pow(4) + k * t * g * g + 3 * t * t * g - 1);
            assert_eq!(total, count + 1);
            println!(
                "Q={q} {name} maps={} square_one={total} order_two={count}",
                seen.len()
            );
        }
    }
}
