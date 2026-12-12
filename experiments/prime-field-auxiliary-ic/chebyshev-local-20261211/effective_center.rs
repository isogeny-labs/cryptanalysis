//! Check centrality on basis images. Field and image helpers follow effective_group.rs.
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

fn predicted(q: usize, group: usize, x: Elem) -> bool {
    if q == 2 {
        return match group {
            0 => true,
            1 => x.s == ID || x.s == [1, 0, 3, 2],
            _ => x.s == ID,
        };
    }
    let [_, a, b, c] = x.d;
    let sign = |z| mul(q, z, z) == 1;
    x.s == ID
        && match group {
            0 => sign(a) && sign(b) && c == mul(q, a, b),
            1 => a == 1 && sign(b) && c == b,
            _ => a == 1 && b == 1 && c == 1,
        }
}

fn check(q: usize, group: usize) {
    let name = ["klein", "matching", "full"][group];
    let t = q - 1;
    let perms = permutations(group);
    let pure: Vec<_> = perms
        .iter()
        .map(|&s| images(q, Elem { s, d: ONE }))
        .collect();
    let mut diag = Vec::new();
    for i in 0..4 {
        for a in 2..q {
            let mut d = ONE;
            d[i] = a;
            diag.push(images(q, Elem { s: ID, d }));
        }
    }
    let mut seen = HashSet::new();
    let mut center = 0;
    let mut centralizer = 0;
    for &s in &perms {
        for code in 0..t.pow(4) {
            let x = Elem {
                s,
                d: digits(code, t).map(|a| a + 1),
            };
            let m = images(q, x);
            assert!(seen.insert(m));
            let commutes = |&g: &Images| compose(q, m, g) == compose(q, g, m);
            let fixes_diag = diag.iter().all(commutes);
            assert_eq!(fixes_diag, q == 2 || s == ID);
            let central = fixes_diag && pure.iter().all(commutes);
            assert_eq!(central, predicted(q, group, x));
            center += usize::from(central);
            centralizer += usize::from(fixes_diag);
        }
    }
    let g = if t & 1 == 0 { 2usize } else { 1usize };
    let expected = if q == 2 {
        [4, 2, 1][group]
    } else {
        [t * g * g, t * g, t][group]
    };
    assert_eq!(seen.len(), perms.len() * t.pow(4));
    assert_eq!(center, expected);
    assert_eq!(centralizer, if q == 2 { perms.len() } else { t.pow(4) });
    println!(
        "Q={q} {name} maps={} centralizer={centralizer} center={center}",
        seen.len()
    );
}

fn main() {
    for q in [2, 3, 4, 5, 7, 9] {
        for group in 0..3 {
            check(q, group);
        }
    }
}
