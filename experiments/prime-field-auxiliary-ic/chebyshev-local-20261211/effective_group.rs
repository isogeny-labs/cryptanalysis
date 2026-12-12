//! Check normalized tuple laws against basis images for the full vertex group.
//! Field arithmetic and edge order follow effective_tuples.rs.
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

fn inv(q: usize, a: usize) -> usize {
    (1..q).find(|&b| mul(q, a, b) == 1).unwrap()
}
fn reverse(p: Perm) -> Perm {
    let mut r = ID;
    for (i, j) in p.into_iter().enumerate() {
        r[j] = i;
    }
    r
}

fn anchor(q: usize, u: usize, v: Perm) -> Diag {
    let c = inv(q, v[0]);
    [
        mul(q, u, mul(q, v[0], v[0])),
        mul(q, v[1], c),
        mul(q, v[2], c),
        mul(q, v[3], c),
    ]
}
fn vertices(d: Diag) -> Perm {
    [1, d[1], d[2], d[3]]
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Elem {
    // The stored permutation reads input labels. Projection is its inverse.
    s: Perm,
    d: Diag,
}

fn section(h: Perm) -> Elem {
    Elem {
        s: reverse(h),
        d: ONE,
    }
}
fn diagonal(d: Diag) -> Elem {
    Elem { s: ID, d }
}
fn transport(q: usize, h: Perm, d: Diag) -> Diag {
    let v = vertices(d);
    anchor(q, d[0], reverse(h).map(|i| v[i]))
}

fn product(q: usize, x: Elem, y: Elem) -> Elem {
    let (v, w) = (vertices(x.d), vertices(y.d));
    let z = std::array::from_fn(|i| mul(q, v[i], w[x.s[i]]));
    Elem {
        s: x.s.map(|i| y.s[i]),
        d: anchor(q, mul(q, x.d[0], y.d[0]), z),
    }
}

fn inverse(q: usize, x: Elem) -> Elem {
    let s = reverse(x.s);
    let v = vertices(x.d);
    Elem {
        s,
        d: anchor(q, inv(q, x.d[0]), s.map(|i| inv(q, v[i]))),
    }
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

fn check_pair(q: usize, x: Elem, y: Elem) {
    let z = product(q, x, y);
    assert_eq!(images(q, z), compose(q, images(q, x), images(q, y)));
    let (g, h) = (reverse(x.s), reverse(y.s));
    let moved = transport(q, g, y.d);
    let d = std::array::from_fn(|i| mul(q, x.d[i], moved[i]));
    assert_eq!(
        z,
        Elem {
            s: reverse(h.map(|i| g[i])),
            d
        }
    );
}
fn check(q: usize) {
    let mut group = Vec::new();
    let mut seen = HashSet::new();
    let id = diagonal(ONE);
    let eye = images(q, id);
    for code in 0..256 {
        let s: Perm = digits(code, 4);
        if (0..4).any(|i| s[..i].contains(&s[i])) {
            continue;
        }
        let h = reverse(s);
        for a in 0..(q - 1).pow(4) {
            let d = digits(a, q - 1).map(|v| v + 1);
            let x = Elem { s, d };
            group.push(x);
            let matrix = images(q, x);
            assert!(seen.insert(matrix));
            let y = inverse(q, x);
            assert_eq!(product(q, x, y), id);
            assert_eq!(product(q, y, x), id);
            assert_eq!(compose(q, matrix, images(q, y)), eye);
            assert_eq!(compose(q, images(q, y), matrix), eye);
            assert_eq!(product(q, diagonal(d), section(h)), x);
            let pure = images(q, section(h));
            let diag = images(q, diagonal(d));
            assert_eq!(matrix, compose(q, diag, pure));
            let conjugate = compose(q, pure, compose(q, diag, images(q, section(s))));
            assert_eq!(images(q, diagonal(transport(q, h, d))), conjugate);
        }
    }
    assert_eq!(group.len(), 24 * (q - 1).pow(4));
    let mut pairs = 0;
    if q <= 4 {
        for &x in &group {
            for &y in &group {
                check_pair(q, x, y);
                pairs += 1;
            }
        }
    } else {
        let mut gens = vec![];
        for i in 0..3 {
            let mut s = ID;
            s.swap(i, i + 1);
            gens.push(section(s));
        }
        for i in 0..4 {
            for v in 2..q {
                let mut d = ONE;
                d[i] = v;
                gens.push(diagonal(d));
            }
        }
        for &x in &group {
            for &y in &gens {
                check_pair(q, x, y);
                check_pair(q, y, x);
                pairs += 2;
            }
        }
    }
    println!("Q={q} maps={} composition_checks={pairs}", group.len());
}
fn main() {
    for q in [2, 3, 4, 5, 7, 9] {
        check(q);
    }
}
