//! Cube and conjugate basis images directly. Helpers follow order_three_subgroups.rs.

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

fn exceptional(q: usize, gen: Option<Perm>, s: Perm, d: Diag) -> bool {
    let Some(w) = gen else { return false };
    let c = vertices(d).map(|v| div(q, v, d[0]));
    s == ID && c[0] != 1 && (0..4).all(|i| mul(q, c[i], c[w[i]]) == 1)
}

fn main() {
    let groups = all_subgroups();
    let standard = [permutations(0), permutations(1), permutations(2)].map(|mut h| {
        h.sort();
        h
    });
    for q in [2usize, 3, 4, 5, 7, 9] {
        let t = q - 1;
        let roots = t % 3 == 0;
        let eye = images(q, Elem { s: ID, d: ONE });
        let mut totals = [0usize; 6];
        let mut special = [None; 3];
        let mut cyclic = 0;
        for h in &groups {
            let gen = h
                .iter()
                .copied()
                .find(|w| h.len() == 4 && w.map(|i| w[i]) != ID);
            let mut maps = Vec::new();
            let mut invs = Vec::new();
            let mut threes = BTreeMap::new();
            for &s in h {
                for code in 0..t.pow(4) {
                    let d = digits(code, t).map(|v| v + 1);
                    let x = images(q, Elem { s, d });
                    let inv = inverse(q, x);
                    assert_eq!(compose(q, x, inv), eye);
                    maps.push((x, inv));
                    let sq = compose(q, x, x);
                    if x == eye {
                        continue;
                    }
                    if sq == eye {
                        invs.push(x);
                    }
                    if compose(q, sq, x) == eye {
                        assert!(threes.insert(x, exceptional(q, gen, s, d)).is_none());
                    }
                }
            }
            let elements = threes.len();
            let (mut classes, mut stable, mut strong, mut weak) = (0, 0, 0, 0);
            while let Some((&x, _)) = threes.first_key_value() {
                let orbit: BTreeSet<_> = maps
                    .iter()
                    .map(|&(e, i)| compose(q, compose(q, e, x), i))
                    .collect();
                let y = inverse(q, x);
                let is_real = orbit.contains(&y);
                let is_strong = invs.iter().any(|&z| compose(q, compose(q, z, x), z) == y);
                assert!(!is_strong || is_real);
                classes += 1;
                stable += usize::from(is_real);
                strong += usize::from(is_strong);
                // Existence of an inverting involution is invariant under conjugation.
                for a in orbit {
                    let expected = threes.remove(&a).unwrap();
                    assert_eq!(is_real && !is_strong, expected);
                    weak += usize::from(expected);
                }
            }
            assert_eq!(weak, if roots && gen.is_some() { 2 } else { 0 });
            if gen.is_some() {
                cyclic += 1;
                assert_eq!((stable, strong), if roots { (3, 2) } else { (0, 0) });
            }
            if let Some(j) = standard.iter().position(|v| v == h) {
                assert_eq!(strong, if roots { [6, 4, 3][j] } else { [0, 0, 1][j] });
                assert_eq!(stable, strong);
                special[j] = Some(strong);
            }
            for (a, b) in
                totals
                    .iter_mut()
                    .zip([maps.len(), elements, classes, stable, strong, weak])
            {
                *a += b;
            }
        }
        assert_eq!(cyclic, 3);
        let [maps, elements, classes, stable, strong, weak] = totals;
        println!("Q={q} subgroups={} maps={maps} elements={elements} classes={classes} stable={stable} strong={strong} weak_elements={weak} standard={:?}",groups.len(),special.map(Option::unwrap));
    }
}
