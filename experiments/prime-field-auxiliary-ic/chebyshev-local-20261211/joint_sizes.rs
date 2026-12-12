//! Exhaust the original 24*(Q-1)^5 tuples from one representative per orbit.
//! Field arithmetic and vertex indexing follow all_orbits.rs.
use std::collections::BTreeSet;

const EDGES: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];
type Vector = [usize; 6];
type Shape = [usize; 4];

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
        2 | 3 | 5 | 7 | 11 => x * y % q,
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

fn encode(v: Vector, q: usize) -> usize {
    v.into_iter().rev().fold(0, |n, x| n * q + x)
}

fn edge_perms() -> Vec<Vector> {
    let mut perms = Vec::new();
    for code in 0..256 {
        let s = digits::<4>(code, 4);
        let mut sorted = s;
        sorted.sort_unstable();
        if sorted != [0, 1, 2, 3] {
            continue;
        }
        perms.push(EDGES.map(|(i, j)| {
            let (a, b) = (s[i], s[j]);
            EDGES
                .iter()
                .position(|&e| e == (a.min(b), a.max(b)))
                .unwrap()
        }));
    }
    assert_eq!(perms.len(), 24);
    perms
}

// Intentionally keep one entry per tuple, even for identical actions.
fn multipliers(q: usize) -> Vec<Vector> {
    let t = q - 1;
    (0..t.pow(5))
        .map(|code| {
            let [u, a, b, c, d] = digits(code, t).map(|x| x + 1);
            let v = [a, b, c, d];
            EDGES.map(|(i, j)| mul(q, u, mul(q, v[i], v[j])))
        })
        .collect()
}

fn degrees(v: Vector) -> Shape {
    let mut deg = [0; 4];
    for ((i, j), x) in EDGES.into_iter().zip(v) {
        if x != 0 {
            deg[i] += 1;
            deg[j] += 1;
        }
    }
    deg.sort_unstable();
    deg
}

fn labelled(tag: Shape) -> usize {
    match tag {
        [0, 0, 0, 0] | [3, 3, 3, 3] => 1,
        [0, 0, 1, 1] | [2, 2, 3, 3] => 6,
        [0, 1, 1, 2] | [1, 1, 2, 2] | [1, 2, 2, 3] => 12,
        [1, 1, 1, 1] | [2, 2, 2, 2] => 3,
        [1, 1, 1, 3] | [0, 2, 2, 2] => 4,
        _ => unreachable!(),
    }
}

// Compute the prediction directly from the unordered products.
fn predicted(q: usize, v: Vector, inv: &[usize]) -> usize {
    let t = q - 1;
    let m = labelled(degrees(v));
    let n = v.iter().filter(|&&x| x != 0).count() as u32;
    let mut products = [0, 1, 2].map(|i| mul(q, v[i], v[5 - i]));
    products.sort_unstable();
    let [a, b, c] = products;
    if b == 0 {
        return m * t.pow(n);
    }
    if a == 0 {
        let width = if mul(q, b, b) == mul(q, c, c) { 1 } else { 2 };
        return m * t.pow(n - 1) * width;
    }
    let mut labels = BTreeSet::new();
    for [x, y, z] in [
        [a, b, c],
        [a, c, b],
        [b, a, c],
        [b, c, a],
        [c, a, b],
        [c, b, a],
    ] {
        labels.insert((mul(q, x, inv[y]), mul(q, z, inv[y])));
    }
    t.pow(4) * labels.len()
}

fn check(q: usize, perms: &[Vector]) {
    let t = q - 1;
    let mut inv = vec![0; q];
    for (i, x) in inv.iter_mut().enumerate().skip(1) {
        *x = (1..q).find(|&y| mul(q, i, y) == 1).unwrap();
    }
    let scales = multipliers(q);
    let tuples = 24 * t.pow(5);
    assert_eq!(perms.len() * scales.len(), tuples);
    let mut visited = vec![false; q.pow(6)];
    let mut hits = vec![0usize; q.pow(6)];
    let mut orbits = 0;
    let mut classes = BTreeSet::new();
    let mut min_fixed = tuples;
    for rep in 0..visited.len() {
        if visited[rep] {
            continue;
        }
        let v = digits::<6>(rep, q);
        let mut targets = Vec::new();
        for p in perms {
            let image = p.map(|j| v[j]);
            for w in &scales {
                let result = std::array::from_fn(|i| mul(q, w[i], image[i]));
                let id = encode(result, q);
                assert!(!visited[id]);
                if hits[id] == 0 {
                    targets.push(id);
                }
                hits[id] += 1;
            }
        }
        let fixed = hits[rep];
        let size = targets.len();
        assert!(fixed > 0);
        assert_eq!(fixed * size, tuples);
        min_fixed = min_fixed.min(fixed);
        let mut masks = BTreeSet::new();
        for id in targets {
            assert_eq!(hits[id], fixed);
            let r = digits::<6>(id, q);
            assert_eq!(degrees(v), degrees(r));
            assert_eq!(predicted(q, r, &inv), size);
            masks.insert(r.map(|x| x != 0));
            visited[id] = true;
        }
        assert_eq!(masks.len(), labelled(degrees(v)));
        classes.insert(degrees(v));
        orbits += 1;
    }
    assert_eq!(classes.len(), 11);
    assert!(visited.iter().all(|&x| x));
    assert_eq!(hits[0], tuples);
    assert_eq!(hits.iter().sum::<usize>(), tuples * orbits);
    println!(
        "{q} {} {orbits} {tuples} {min_fixed} {}",
        visited.len(),
        hits[0]
    );
}

fn main() {
    println!("Q vectors orbits tuples_per_orbit min_fixed max_fixed");
    let perms = edge_perms();
    for q in [2, 3, 4, 5, 7, 9, 11] {
        check(q, &perms);
    }
}
